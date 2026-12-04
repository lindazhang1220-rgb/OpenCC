use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    fs::{self, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Request {
    host: String,
    session_id: String,
    media_path: PathBuf,
    audio_track: Option<u8>,
    direct_delivery: Option<bool>,
    receiver_id: Option<String>,
}

#[derive(Clone)]
pub struct FileHost {
    context: Value,
    directory: PathBuf,
}

impl FileHost {
    pub fn from_args() -> Option<Result<Self, String>> {
        let args: Vec<_> = std::env::args_os().skip(1).collect();
        if args.first().is_none_or(|arg| arg != "--file-host-request") {
            return None;
        }
        Some(match args.as_slice() {
            [_, path] => Self::read(Path::new(path)),
            _ => Err("Expected one OpenCC host request file".into()),
        })
    }

    #[cfg(target_os = "windows")]
    pub fn from_potplayer_uri(uri: &str) -> Result<Self, String> {
        use std::os::windows::fs::MetadataExt;

        let invalid = "This PotPlayer launch request is invalid or has expired.";
        let id = uri
            .strip_prefix("opencc-potplayer:")
            .filter(|id| {
                id.len() == 32
                    && id.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
            })
            .ok_or(invalid)?;
        let cache = std::env::var_os("LOCALAPPDATA").ok_or(invalid)?;
        let dir = PathBuf::from(cache).join("OpenCC/PotPlayer").join(id);
        let request = dir.join("request.json");
        let metadata = fs::symlink_metadata(&request).map_err(|_| invalid)?;
        let age = metadata
            .modified()
            .ok()
            .and_then(|time| SystemTime::now().duration_since(time).ok())
            .ok_or(invalid)?;
        if !metadata.is_file() || metadata.file_attributes() & 0x400 != 0 || age > Duration::from_secs(120) {
            return Err(invalid.into());
        }
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(dir.join("claimed"))
            .map_err(|_| invalid)?;
        let host = Self::read(&request)?;
        if host.context["source"] != "PotPlayer" {
            return Err(invalid.into());
        }
        fs::remove_file(request).map_err(|error| error.to_string())?;
        Ok(host)
    }

    fn read(path: &Path) -> Result<Self, String> {
        let directory = path.parent().filter(|p| p.is_absolute())
            .ok_or("Use an absolute OpenCC request path")?;
        if path.file_name().and_then(|n| n.to_str()) != Some("request.json") {
            return Err("Invalid OpenCC request name".into());
        }
        let mut bytes = Vec::new();
        fs::File::open(path).map_err(|e| e.to_string())?.take(65537)
            .read_to_end(&mut bytes).map_err(|e| e.to_string())?;
        if bytes.len() > 65536 {
            return Err("OpenCC request is too large".into());
        }
        let request: Request = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        if !matches!(request.host.as_str(), "Aegisub" | "IINA" | "VLC" | "PotPlayer")
            || request.session_id.len() != 32
            || !request.session_id.bytes().all(|b| b.is_ascii_hexdigit())
            || directory.file_name().and_then(|n| n.to_str()) != Some(&request.session_id)
            || !request.media_path.is_absolute()
            || !request.media_path.is_file()
        {
            return Err("Invalid OpenCC host, session or local media".into());
        }
        let context = json!({
            "source": request.host,
            "sessionId": request.session_id,
            "fileHost": true,
            "directDelivery": request.host == "VLC" && request.direct_delivery == Some(true),
            "receiverId": request.receiver_id.filter(|id| (request.host == "Aegisub" && id.starts_with("aegisub-")) || (request.host == "PotPlayer" && id.starts_with("potplayer-"))),
            "audioTrack": request.audio_track,
            "sourceName": request.media_path.file_name().and_then(|name| name.to_str()),
            "media": {"mode": "file", "filePath": request.media_path}
        });
        Ok(Self { context, directory: directory.to_owned() })
    }

    pub fn context(&self) -> Value {
        self.context.clone()
    }

    pub fn snapshot(&self) -> Value {
        json!({"status": "ok", "payload": {
            "sourceSessionId": self.context["sessionId"],
            "documentId": self.context["sessionId"],
            "documentRevision": "initial",
            "capabilities": {},
            "visible": {"media": self.context["media"], "subtitles": []}
        }})
    }

    pub fn save(&self, transcript: &Value, render: impl FnOnce(&Value) -> Result<String, String>) -> Result<Value, String> {
        let identity = transcript.pointer("/inputIdentity/sourceSessionId").and_then(Value::as_str);
        if identity != self.context["sessionId"].as_str() {
            return Err("Subtitle result belongs to a different media session".into());
        }
        let text = render(transcript)?;
        if let Some(receiver) = self.context["receiverId"].as_str() {
            let media = self.context.pointer("/media/filePath").and_then(Value::as_str)
                .ok_or("The original media is unavailable.")?;
            return super::desktop_delivery::send(receiver, media, &text);
        }
        let temporary = self.directory.join("result.srt.part");
        let result = self.directory.join("result.srt");
        let direct = self.context["directDelivery"] == true;
        if direct && !self.vlc_receiver_live() {
            return Err("The VLC window closed or changed media. Save the subtitles from OpenCC.".into());
        }
        if result.exists() {
            if !direct || fs::read(&result).map_err(|e| e.to_string())? != text.as_bytes() {
                return Err("Subtitles were already sent to the host".into());
            }
        } else {
            let mut file = OpenOptions::new().create_new(true).write(true)
                .open(&temporary).map_err(|e| e.to_string())?;
            let write = file.write_all(text.as_bytes()).and_then(|_| file.sync_all());
            drop(file);
            if let Err(error) = write.and_then(|_| fs::rename(&temporary, &result)) {
                let _ = fs::remove_file(&temporary);
                return Err(error.to_string());
            }
        }
        if direct {
            self.wait_for_vlc()?;
        }
        let source = self.context["source"].as_str();
        let sidecar = if matches!(source, Some("VLC" | "PotPlayer")) {
            self.context.pointer("/media/filePath").and_then(Value::as_str)
                .and_then(|media| Self::save_sidecar(Path::new(media), &text, identity?, source != Some("VLC")))
        } else {
            None
        };
        Ok(json!({"status": if direct { "loaded" } else { "saved" }, "path": result, "sidecar": sidecar}))
    }

    fn vlc_file_matches_session(&self, name: &str) -> bool {
        let path = self.directory.join(name);
        if !fs::symlink_metadata(&path).is_ok_and(|meta| meta.is_file()) {
            return false;
        }
        let mut bytes = Vec::new();
        fs::File::open(path).and_then(|file| file.take(33).read_to_end(&mut bytes)).is_ok()
            && self.context["sessionId"].as_str().is_some_and(|id| bytes == id.as_bytes())
    }

    fn vlc_receiver_live(&self) -> bool {
        let path = self.directory.join("receiver.live");
        fs::metadata(path).and_then(|meta| meta.modified()).ok()
            .and_then(|modified| modified.elapsed().ok())
            .is_some_and(|age| age < Duration::from_secs(2))
            && self.vlc_file_matches_session("receiver.live")
    }

    fn wait_for_vlc(&self) -> Result<(), String> {
        if self.vlc_file_matches_session("receipt.txt") {
            return Ok(());
        }
        let timeout = Duration::from_secs(5);
        let expiry = SystemTime::now().duration_since(UNIX_EPOCH)
            .map_err(|e| e.to_string())? + timeout;
        let marker = self.directory.join("deliver.txt");
        let staged = self.directory.join("deliver.txt.part");
        let mut file = OpenOptions::new().create_new(true).write(true)
            .open(&staged).map_err(|e| e.to_string())?;
        let write = file.write_all(expiry.as_secs().to_string().as_bytes()).and_then(|_| file.sync_all());
        drop(file);
        if let Err(error) = write.and_then(|_| fs::rename(&staged, &marker)) {
            let _ = fs::remove_file(&staged);
            return Err(error.to_string());
        }
        let limit = Instant::now() + timeout;
        while Instant::now() < limit {
            if self.vlc_file_matches_session("receipt.txt") {
                return Ok(());
            }
            thread::sleep(Duration::from_millis(90));
        }
        let _ = fs::remove_file(marker);
        Err("VLC did not confirm the new subtitle track. The result is still available in OpenCC.".into())
    }

    pub(super) fn save_sidecar(media: &Path, text: &str, session: &str, named: bool) -> Option<PathBuf> {
        let directory = fs::canonicalize(media.parent()?).ok()?;
        let stem = media.file_stem()?.to_str()?;
        let temporary = directory.join(format!(".opencc-{session}-{}.tmp", uuid::Uuid::new_v4().simple()));
        let mut staged = false;
        let names = (!named).then(|| format!("{stem}.srt")).into_iter()
            .chain(std::iter::once(format!("{stem}.opencc.srt")))
            .chain((2u64..).map(|n| format!("{stem}.opencc.{n}.srt")));
        let saved = (|| {
            for name in names {
                let path = directory.join(name);
                match fs::symlink_metadata(&path) {
                    Ok(info) => {
                        if same_subtitle(&path, &info, text) { return Some(media.with_file_name(path.file_name()?)); }
                        continue;
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
                    Err(_) => return None,
                }
                if !staged {
                    let mut f = OpenOptions::new().write(true).create_new(true).open(&temporary).ok()?;
                    staged = true;
                    f.write_all(text.as_bytes()).and_then(|_| f.sync_all()).ok()?;
                }
                match publish_new_subtitle(&temporary, &path) {
                    Ok(()) => return Some(media.with_file_name(path.file_name()?)),
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                        if fs::symlink_metadata(&path).ok().is_some_and(|m| same_subtitle(&path, &m, text)) {
                            return Some(media.with_file_name(path.file_name()?));
                        }
                    }
                    Err(_) => return None,
                }
            }
            None
        })();
        if staged { let _ = fs::remove_file(temporary); }
        saved
    }
}

fn same_subtitle(path: &Path, info: &fs::Metadata, text: &str) -> bool {
    if !info.is_file() || info.len() != text.len() as u64 { return false; }
    let mut content = Vec::new();
    fs::File::open(path).and_then(|file| file.take(info.len() + 1).read_to_end(&mut content)).is_ok()
        && content == text.as_bytes()
}

// Publish only a complete file, including on removable volumes without hard links.
#[cfg(windows)]
fn publish_new_subtitle(source: &Path, target: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    extern "system" { fn MoveFileW(existing: *const u16, new: *const u16) -> i32; }
    let wide = |p: &Path| p.as_os_str().encode_wide().chain(std::iter::once(0)).collect::<Vec<_>>();
    let (from, to) = (wide(source), wide(target));
    if unsafe { MoveFileW(from.as_ptr(), to.as_ptr()) } == 0 { Err(std::io::Error::last_os_error()) } else { Ok(()) }
}

#[cfg(target_os = "macos")]
fn publish_new_subtitle(source: &Path, target: &Path) -> std::io::Result<()> {
    use std::{ffi::CString, os::unix::ffi::OsStrExt};
    let from = CString::new(source.as_os_str().as_bytes())?;
    let to = CString::new(target.as_os_str().as_bytes())?;
    if unsafe { libc::renamex_np(from.as_ptr(), to.as_ptr(), libc::RENAME_EXCL) } == 0 { Ok(()) }
    else { Err(std::io::Error::last_os_error()) }
}

#[cfg(not(any(windows, target_os = "macos")))]
fn publish_new_subtitle(source: &Path, target: &Path) -> std::io::Result<()> {
    fs::hard_link(source, target)
}
