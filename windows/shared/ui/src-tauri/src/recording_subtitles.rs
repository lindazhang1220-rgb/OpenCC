//! Paired subtitle result. The immutable recording starts at frame zero.
//! Neither preview callbacks nor a previous media clock can supply cue times.
use serde_json::{json, Value};
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom, Write},
    mem::{offset_of, size_of},
    os::windows::{
        ffi::OsStrExt,
        io::{AsRawHandle, FromRawHandle},
    },
    path::{Path, PathBuf},
};
use windows_sys::Win32::{
    Foundation::{GENERIC_READ, GENERIC_WRITE, INVALID_HANDLE_VALUE},
    Security::{GetKernelObjectSecurity, DACL_SECURITY_INFORMATION, SECURITY_ATTRIBUTES},
    Storage::FileSystem::*,
};

fn identity(file: &File) -> Result<String, ()> {
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) } == 0 {
        return Err(());
    }
    Ok(format!(
        "{}-{}-{}",
        info.dwVolumeSerialNumber, info.nFileIndexHigh, info.nFileIndexLow
    ))
}

pub(crate) struct Prepared {
    path: PathBuf,
    owner: String,
    length: u64,
    modified: std::time::SystemTime,
    srt: String,
}

#[cfg(test)]
impl Prepared {
    pub(crate) fn write(&self) -> Result<PathBuf, ()> {
        let wav = crate::worker::read_guard(&self.path).map_err(|_| ())?;
        let meta = wav.metadata().map_err(|_| ())?;
        if identity(&wav)? != self.owner
            || self.length != meta.len()
            || self.modified != meta.modified().map_err(|_| ())?
        {
            return Err(());
        }
        let target = self.path.with_extension("srt");
        publish(&wav, &target, self.srt.as_bytes())?;
        Ok(target)
    }
}

// Capture stops before the first missing packet. A disconnect is recoverable
// only if the worker finalized all previously accepted audio. Check the
// drain against the recording clock, never against a subtitle callback.
pub(crate) fn can_align(event: &Value, commits: &[(usize, u64)]) -> bool {
    match event["recordingIssue"].as_str() {
        Some("") => true,
        Some("input" | "gap") if event["event"] == "final" => {
            let (Some(frames), Some(rate), Some(sent)) = (
                event["frames"].as_u64(),
                event["sampleRate"].as_u64(),
                event["finalizedSamples16k"].as_u64(),
            ) else { return false };
            (8000..=384000).contains(&rate)
                && (1..=u32::MAX as u64).contains(&frames)
                && sent > 0
                && (frames * 16000 / rate).abs_diff(sent) <= 3
                && commits.last().is_some_and(|&(end, _)| {
                    event["text"].as_str().is_some_and(|s| s.len() == end)
                })
                && commits.iter().all(|&(_, sample)| sample <= sent)
        }
        _ => false,
    }
}

#[cfg(test)]
pub(crate) fn prepare(
    event: &Value,
    language: &str,
    commits: &[(usize, u64)],
    align: impl FnOnce(&Value) -> Result<Value, ()>,
) -> Result<Prepared, ()> {
    let path = Path::new(event["recordingPath"].as_str().ok_or(())?);
    let file = crate::worker::read_guard(path).map_err(|_| ())?;
    prepare_with_audio(&file, event, language, commits, align)
}

fn prepare_with_audio(
    wav: &File,
    event: &Value,
    language: &str,
    commits: &[(usize, u64)],
    align: impl FnOnce(&Value) -> Result<Value, ()>,
) -> Result<Prepared, ()> {
    let text = event["text"].as_str().ok_or(())?;
    if !can_align(event, commits)
        || text.trim().is_empty()
        || !event["session"].is_string()
    {
        return Err(());
    }
    let path = Path::new(event["recordingPath"].as_str().ok_or(())?);
    let owner = identity(wav)?;
    if event["recordingIdentity"] != owner {
        return Err(());
    }
    let meta = wav.metadata().map_err(|_| ())?;
    let request = json!({"path":path,"session":event["session"],"text":text,"language":language,
        "sampleRate":event["sampleRate"],"frames":event["frames"],"commits":commits});
    let result = align(&request)?;
    let srt = validated_srt(&request, &result)?;
    Ok(Prepared {
        path: path.to_owned(),
        owner,
        length: meta.len(),
        modified: meta.modified().map_err(|_| ())?,
        srt,
    })
}

#[path = "../../../../../integrations/streaming/recording_timing.rs"]
pub(crate) mod recording_timing;
use recording_timing::validated_srt;

// Create with the recording's private ACL. Verify flushed bytes and publish by
// handle with ReplaceIfExists=false, even if another file appears during alignment.
fn publish(wav: &File, target: &Path, data: &[u8]) -> Result<(), ()> {
    protected_output(wav,target,|file|{
        file.write_all(data).map_err(|_| ())?;
        file.sync_all().map_err(|_| ())?;
        file.seek(SeekFrom::Start(0)).map_err(|_| ())?;
        let mut check = Vec::new();
        file.read_to_end(&mut check).map_err(|_| ())?;
        if check != data { return Err(()); }
        rename_new(file, target)
    })
}

// Use the recording's access controls for both members. If publishing a
// companion fails, roll back only our own still-open output by handle.
fn protected_output(wav:&File,target:&Path,write:impl FnOnce(&mut File)->Result<(),()>)->Result<(),()> {
    let tmp = target.with_file_name(format!(".{}.part", uuid::Uuid::new_v4()));
    let mut file = private_file(wav,&tmp,false)?;
    let outcome = write(&mut file);
    if outcome.is_err() {
        let disposition = FILE_DISPOSITION_INFO { DeleteFile: true };
        unsafe {
            SetFileInformationByHandle(
                file.as_raw_handle(),
                FileDispositionInfo,
                (&disposition as *const FILE_DISPOSITION_INFO).cast(),
                size_of::<FILE_DISPOSITION_INFO>() as u32,
            );
        }
    }
    outcome
}

pub(crate) fn private_file(wav:&File, tmp:&Path, temporary:bool)->Result<File,()> {
    let path: Vec<u16> = tmp.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut needed = 0;
    let handle = wav.as_raw_handle();
    let file = unsafe {
        GetKernelObjectSecurity(
            handle,
            DACL_SECURITY_INFORMATION,
            std::ptr::null_mut(),
            0,
            &mut needed,
        );
        if needed == 0 || needed > 65536 {
            return Err(());
        }
        let mut sd = vec![0_u64; (needed as usize).div_ceil(8)];
        let attrs = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: sd.as_mut_ptr().cast(),
            bInheritHandle: 0,
        };
        if GetKernelObjectSecurity(
            handle,
            DACL_SECURITY_INFORMATION,
            attrs.lpSecurityDescriptor,
            needed,
            &mut needed,
        ) == 0
        {
            return Err(());
        }
        let raw = CreateFileW(
            path.as_ptr(),
            GENERIC_READ | GENERIC_WRITE | DELETE,
            if temporary {FILE_SHARE_READ} else {0},
            &attrs,
            CREATE_NEW,
            if temporary {FILE_ATTRIBUTE_TEMPORARY | FILE_FLAG_DELETE_ON_CLOSE} else {FILE_ATTRIBUTE_NORMAL},
            std::ptr::null_mut(),
        );
        if raw == INVALID_HANDLE_VALUE {
            return Err(());
        }
        File::from_raw_handle(raw)
    };
    Ok(file)
}

mod mp3;


fn rename_new(file: &File, target: &Path) -> Result<(), ()> {
    let name: Vec<u16> = target.as_os_str().encode_wide().collect();
    let len = 2 * name.len();
    let bytes = size_of::<FILE_RENAME_INFO>() + len;
    let mut buf = vec![0_u64; bytes.div_ceil(8)];
    unsafe {
        let ptr = buf.as_mut_ptr().cast::<FILE_RENAME_INFO>();
        (*ptr).FileNameLength = len as u32;
        let start = buf
            .as_mut_ptr()
            .cast::<u8>()
            .add(offset_of!(FILE_RENAME_INFO, FileName));
        std::ptr::copy_nonoverlapping(name.as_ptr().cast::<u8>(), start, len);
        if SetFileInformationByHandle(
            file.as_raw_handle(),
            FileRenameInfo,
            ptr.cast(),
            bytes as u32,
        ) == 0
        {
            return Err(());
        }
    }
    Ok(())
}

// Only a verified interrupted MP3 in the original session directory may
// lose its .part suffix. Bind the rename to the same file handle.
pub(crate) fn recover_part(path: &Path, owner: &str, id: &str) -> Option<PathBuf> {
    use std::os::windows::fs::OpenOptionsExt;
    let session = uuid::Uuid::parse_str(id).ok()?;
    if path.file_name()? != std::ffi::OsStr::new(&format!(".opencc-live-{session}.mp3.part")) {
        return None;
    }
    let file = std::fs::OpenOptions::new().access_mode(GENERIC_READ | DELETE)
        .share_mode(FILE_SHARE_READ).custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path).ok()?;
    if identity(&file).ok()? != owner { return None; }
    let dest = path.with_file_name(format!("OpenCC Live {session}.mp3"));
    rename_new(&file, &dest).ok()?;
    Some(dest)
}

mod draft;
pub(crate) use draft::{Draft, SessionFolder};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn publication_retry() {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir(&dir).unwrap();
        let wav = dir.join("OpenCC Live retry.wav");
        let target = wav.with_extension("srt");
        std::fs::write(&wav, b"identity fixture").unwrap();
        let event = json!({"session":uuid::Uuid::new_v4(),"recordingPath":wav,"recordingIssue":"",
            "recordingIdentity":identity(&File::open(&wav).unwrap()).unwrap(),
            "text":"One.","frames":48000,"sampleRate":48000});
        let task = prepare(&event, "en", &[], |req| {
            Ok(json!({"language":"en","sampleRate":48000,
            "frames":48000,"session":req["session"],"segments":[{"startFrame":4800,"endFrame":24000,
                "text":"One."}]}))
        })
        .unwrap();
        std::fs::write(&target, b"older").unwrap();
        assert!(task.write().is_err());
        assert_eq!(std::fs::read(&target).unwrap(), b"older");
        std::fs::remove_file(&target).unwrap();
        assert_eq!(task.write().unwrap(), target);
        assert_eq!(
            std::fs::read_to_string(&target).unwrap(),
            "1\n00:00:00,100 --> 00:00:00,500\nOne.\n\n"
        );
        std::fs::remove_file(&target).unwrap();
        std::fs::write(&wav, b"changed").unwrap();
        assert!(task.write().is_err());
        assert!(!target.exists());
        std::fs::remove_file(wav).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    // Opt-in integration proof. The fixture owns a new directory, a closed WAV
    // and the matching committed words. Never open an audio device from tests.
    #[test]
    #[ignore = "requires cached native aligner and isolated TaskHost"]
    fn recording_pair() {
        let dir = PathBuf::from(std::env::var_os("OPENCC_LIVE_PAIR_FIXTURE").unwrap());
        let fixture: Value =
            serde_json::from_slice(&std::fs::read(dir.join("check.json")).unwrap()).unwrap();
        let path = |key: &str| Path::new(fixture[key].as_str().unwrap());
        let wav = dir.join("OpenCC Live sample.wav");
        let mut event = json!({"session":uuid::Uuid::new_v4(),"recordingPath":wav,"recordingIssue":"",
            "text":fixture["text"],"frames":fixture["frames"],"sampleRate":fixture["sampleRate"]});
        event["recordingIdentity"] = json!(identity(&File::open(&wav).unwrap()).unwrap());
        let mut changed = event.clone();
        changed["recordingIdentity"] = json!("previous");
        assert!(prepare(&changed, "en", &[], |_| panic!("wrong owner")).is_err());
        let commits: Vec<(usize, u64)> = fixture
            .get("commits")
            .map(|v| serde_json::from_value(v.clone()).unwrap())
            .unwrap_or_default();
        let output = prepare(&event, "en", &commits, |request| {
            let result = crate::worker::run_recording_task(
                path("runner"),
                path("worker"),
                path("resources"),
                path("cache"),
                &dir,
                request,
            )?;
            let mut bad = result.clone();
            bad["session"] = json!("old");
            assert!(validated_srt(request, &bad).is_err());
            bad = result.clone();
            bad["segments"][0]["startFrame"] = json!(fixture["frames"]);
            assert!(validated_srt(request, &bad).is_err());
            bad = result.clone();
            bad["segments"].as_array_mut().unwrap().pop();
            assert!(validated_srt(request, &bad).is_err());
            std::fs::write(
                dir.join("aligned.json"),
                serde_json::to_vec_pretty(&result).unwrap(),
            )
            .unwrap();
            Ok(result)
        })
        .unwrap()
        .write()
        .unwrap();
        assert_eq!(output, wav.with_extension("srt"));
        let actual = std::fs::read_to_string(&output).unwrap();
        if let Some(expected) = fixture.get("expectedSrt") {
            assert_eq!(actual, expected.as_str().unwrap());
        } else {
            // Known speech anchors from the original short fixture, shifted only
            // by the inserted audio, never by submission or display events.
            let aligned: Value =
                serde_json::from_slice(&std::fs::read(dir.join("aligned.json")).unwrap()).unwrap();
            let got = aligned["segments"].as_array().unwrap();
            let expected = fixture["expectedSegments"].as_array().unwrap();
            assert_eq!(got.len(), expected.len());
            assert_eq!(actual.matches(" --> ").count(), expected.len());
            for (cue, reference) in got.iter().zip(expected) {
                assert_eq!(cue["text"], reference["text"]);
                for k in ["startFrame", "endFrame"] {
                    let delta = cue[k]
                        .as_u64()
                        .unwrap()
                        .abs_diff(reference[k].as_u64().unwrap());
                    assert!(
                        delta <= fixture["toleranceFrames"].as_u64().unwrap(),
                        "{k} moved {delta} frames"
                    );
                }
            }
        }
        assert!(publish(&File::open(&wav).unwrap(), &output, b"replacement").is_err());
        assert_eq!(std::fs::read_to_string(&output).unwrap(), actual);
        assert!(std::fs::read_dir(dir)
            .unwrap()
            .all(|f| f.unwrap().path().extension().unwrap() != "part"));
    }
}
