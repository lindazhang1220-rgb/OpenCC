//! Session-local verification of pinned Live bundles. No disk index, retained
//! handles or model preloading. Hash only newly seen or changed files.
use std::{collections::BTreeMap, fs, path::{Path, PathBuf}, sync::Mutex};

#[cfg(windows)]
#[derive(Clone, PartialEq, Eq)]
struct Stamp {
    volume: u64, id: [u8; 16], length: u64, created: i64, written: i64, changed: i64, attrs: u32,
}
#[cfg(windows)]
fn stamp(path: &Path) -> Result<Option<Stamp>, String> {
    use std::{mem::size_of, os::windows::io::AsRawHandle};
    use windows_sys::Win32::Storage::FileSystem::*;
    let file = crate::worker::read_guard(path)?;
    let mut basic = FILE_BASIC_INFO::default();
    let mut id = FILE_ID_INFO::default();
    let handle = file.as_raw_handle();
    if unsafe {
        GetFileInformationByHandleEx(handle, FileBasicInfo, (&mut basic as *mut FILE_BASIC_INFO).cast(),
            size_of::<FILE_BASIC_INFO>() as u32) == 0 ||
        GetFileInformationByHandleEx(handle, FileIdInfo, (&mut id as *mut FILE_ID_INFO).cast(),
            size_of::<FILE_ID_INFO>() as u32) == 0
    } || basic.ChangeTime <= 0 || id.FileId.Identifier == [0; 16] || id.VolumeSerialNumber == 0 {
        // Some volumes do not report a stable ID. Never cache by size alone.
        return Ok(None);
    }
    Ok(Some(Stamp {
        volume:id.VolumeSerialNumber, id:id.FileId.Identifier,
        length:file.metadata().map_err(|e| e.to_string())?.len(),
        created:basic.CreationTime, written:basic.LastWriteTime, changed:basic.ChangeTime,
        attrs:basic.FileAttributes,
    }))
}

#[cfg(unix)]
#[derive(Clone, PartialEq, Eq)]
struct Stamp {
    target: [u64; 10], link: Option<[u64; 10]>,
}
#[cfg(unix)]
fn stamp(path: &Path) -> Result<Option<Stamp>, String> {
    use std::os::unix::fs::MetadataExt;
    let identity = |m: &fs::Metadata| [m.dev(),m.ino(),m.len(),m.mtime() as u64,m.mtime_nsec() as u64,
        m.ctime() as u64,m.ctime_nsec() as u64,m.mode() as u64,m.uid() as u64,m.gid() as u64];
    let entry = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    let target = fs::metadata(path).map_err(|e| e.to_string())?;
    if !target.is_file() { return Err("live_file".into()); }
    if target.ino() == 0 || target.ctime() == 0 { return Ok(None); }
    Ok(Some(Stamp {target:identity(&target),link:entry.is_symlink().then(|| identity(&entry))}))
}

static VERIFIED: Mutex<BTreeMap<PathBuf,(String,Stamp)>> = Mutex::new(BTreeMap::new());

pub(crate) fn verify(files: &[(PathBuf,String)]) -> Result<(), String> {
    verify_with(files, crate::audio::file_sha256)
}

pub(super) fn verify_with(files: &[(PathBuf,String)], hash: impl Fn(&Path)->Result<String,String> + Sync)
    -> Result<(),String> {
    if files.is_empty() { return Err("live_files_missing".into()); }
    // NTFS can coalesce timestamps between two metadata samples. Keep
    // writes and replacement out for the entire check, including cache hits.
    // The handles drop on return so cache maintenance remains possible.
    #[cfg(windows)]
    let _guards = files.iter().map(|(path,_)|crate::worker::read_guard(path))
        .collect::<Result<Vec<_>,_>>()?;
    let before = files.iter().map(|(path,_)|stamp(path)).collect::<Result<Vec<_>,_>>()?;
    let mut pending = Vec::new();
    {
        let cached = VERIFIED.lock().map_err(|_|"live_verify")?;
        for (i,(path,expected)) in files.iter().enumerate() {
            if cached.get(path).is_some_and(|(digest,old)| digest == expected && before[i].as_ref()==Some(old)) {
                continue;
            }
            pending.push((i,fs::metadata(path).map_err(|e|e.to_string())?.len()));
        }
    }
    // Balance independent large assets across at most two threads. A
    // single checkpoint or small metadata bundle needs no extra thread.
    pending.sort_unstable_by_key(|&(_,bytes)|std::cmp::Reverse(bytes));
    let mut lanes = [Vec::new(),Vec::new()];
    let mut sizes = [0u64;2];
    for (i,bytes) in pending {
        let lane = usize::from(sizes[1] < sizes[0]);
        sizes[lane] += bytes;
        lanes[lane].push(i);
    }
    let check = |ids: &[usize]| -> Result<(),String> {
        for &i in ids {
            let (path,expected) = &files[i];
            if hash(path)? != *expected { return Err("live_digest_mismatch".into()); }
        }
        Ok(())
    };
    if sizes[1] >= 32*1024*1024 {
        std::thread::scope(|scope| {
            let task = std::thread::Builder::new().name("OpenCC verify".into()).spawn_scoped(scope,||check(&lanes[1]));
            let main=check(&lanes[0]);
            match task {
                Ok(worker) => worker.join().map_err(|_|"live_verify")??,
                Err(_) => check(&lanes[1])?,
            }
            main
        })?;
    } else {
        check(&lanes[0])?;
        check(&lanes[1])?;
    }
    for ((path,_),old) in files.iter().zip(&before) {
        if stamp(path)? != *old { return Err("live_asset_changed".into()); }
    }
    let mut cached = VERIFIED.lock().map_err(|_|"live_verify")?;
    if cached.len()+files.len()>256 { cached.clear(); }
    for ((path,digest),identity) in files.iter().zip(before) {
        if let Some(value)=identity { cached.insert(path.clone(),(digest.clone(),value)); }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn verify_invalidation() {
        let dir=std::env::temp_dir().join(format!("oc-live-{}",uuid::Uuid::new_v4()));
        fs::create_dir(&dir).unwrap();
        let path=dir.join("model");
        fs::write(&path,b"good").unwrap();
        let files=vec![(path.clone(),crate::audio::file_sha256(&path).unwrap())];
        let count=AtomicUsize::new(0);
        let digest=|file:&Path|{count.fetch_add(1,Ordering::Relaxed);crate::audio::file_sha256(file)};
        verify_with(&files,digest).unwrap();
        verify_with(&files,digest).unwrap();
        assert_eq!(count.load(Ordering::Relaxed),1);
        assert!(verify_with(&[(path.clone(),"wrong".into())],digest).is_err());
        let original=fs::metadata(&path).unwrap().modified().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        fs::write(&path,b"edit").unwrap();
        fs::OpenOptions::new().write(true).open(&path).unwrap().set_modified(original).unwrap();
        assert!(verify_with(&files,digest).is_err());
        fs::rename(&path,dir.join("old")).unwrap();
        fs::write(&path,b"fake").unwrap();
        assert!(verify_with(&files,digest).is_err());
        fs::remove_file(&path).unwrap();
        assert!(verify_with(&files,digest).is_err());
        fs::write(&path,b"good").unwrap();
        let attempt=verify_with(&files,|p|{
            let sha=crate::audio::file_sha256(p)?;
            #[cfg(windows)]
            assert!(fs::write(p,b"edit").is_err());
            #[cfg(unix)]
            fs::write(p,b"edit").unwrap();
            Ok(sha)
        });
        #[cfg(windows)]
        {
            assert!(attempt.is_ok());
            fs::write(&path,b"edit").unwrap(); // No permanent lock.
        }
        #[cfg(unix)]
        assert!(attempt.is_err());
        fs::remove_file(&path).unwrap();
        fs::remove_file(dir.join("old")).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    // The optional receipt lists only local paths, never hashes. Use the
    // same embedded pins as Live; do not load a model or start audio.
    #[test]
    fn verify_switching_bundles() {
        let Some(locations) = std::env::var_os("OPENCC_LIVE_LOCAL_BUNDLES") else { return };
        let roots:BTreeMap<String,[PathBuf;2]>=serde_json::from_slice(&fs::read(locations).unwrap()).unwrap();
        let qwen:serde_json::Value=serde_json::from_str(include_str!("qwen_resources.json")).unwrap();
        let mut bundles=Vec::new();
        for (model,src) in [
            ("qwen3-asr-0.6b",""), ("qwen3-asr-1.7b",""),
            ("nemotron",include_str!("nemotron_resources.json")),
            ("rumble",include_str!("rumble_resources.json")),
            ("orukeet",include_str!("orukeet_resources.json")),
        ] {
            let other:serde_json::Value=serde_json::from_str(if src.is_empty() {"null"}else{src}).unwrap();
            let (weights,assets)=if src.is_empty(){(&qwen["weights"][model],&qwen["controllerAssets"][model])}
                else {(&other["weights"],&other["sidecars"])};
            let [root,sidecars]=&roots[model];
            let mut files=vec![];
            let mut bytes=0u64;
            for (index,pin) in std::iter::once(weights).chain(assets.as_array().unwrap()).enumerate() {
                let path=if index==0 {root} else {sidecars}.join(pin["fileName"].as_str().unwrap());
                let expected=pin["bytes"].as_u64().unwrap();
                assert_eq!(fs::metadata(&path).unwrap_or_else(|_|panic!("Missing {}",path.display())).len(),expected);
                bytes+=expected;
                files.push((path,pin["sha256"].as_str().unwrap().to_string()));
            }
            bundles.push((model,files,bytes));
        }
        for pass in 1..=2 {
            for (model,files,bytes) in &bundles {
                let reads=AtomicUsize::new(0);
                let start=std::time::Instant::now();
                verify_with(files,|path|{
                    reads.fetch_add(1,Ordering::Relaxed);
                    crate::audio::file_sha256(path)
                }).unwrap_or_else(|err|panic!("{model}: {err}"));
                let calls=reads.load(Ordering::Relaxed);
                println!("pass={pass} model={model} bytes={bytes} files={} reads={calls} us={}",files.len(),start.elapsed().as_micros());
                assert_eq!(calls,if pass==1 {files.len()}else{0});
            }
        }
    }
}
