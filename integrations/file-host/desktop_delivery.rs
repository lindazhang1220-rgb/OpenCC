use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant, SystemTime},
};

const LIVE_FOR: Duration = Duration::from_secs(5);
const MAX_REQUEST: usize = 8 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Host {
    Aegisub,
    Vlc,
    Buzz,
    SubtitleEdit,
    AutoSubs,
    #[cfg(target_os = "macos")]
    Iina,
}

impl Host {
    fn name(self) -> &'static str {
        match self {
            Self::Aegisub => "Aegisub",
            Self::Vlc => "VLC",
            Self::Buzz => "Buzz",
            Self::SubtitleEdit => "Subtitle Edit",
            Self::AutoSubs => "AutoSubs",
            #[cfg(target_os = "macos")]
            Self::Iina => "IINA",
        }
    }

    fn root(self) -> Option<PathBuf> {
        match self {
            Self::Aegisub | Self::Vlc | Self::Buzz | Self::SubtitleEdit | Self::AutoSubs => {
                #[cfg(target_os = "windows")]
                let root = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
                #[cfg(target_os = "macos")]
                let root = PathBuf::from(std::env::var_os("HOME")?).join("Library/Application Support");
                #[cfg(not(any(target_os = "windows", target_os = "macos")))]
                let root = return None;
                Some(root.join("OpenCC/DesktopDelivery").join(self.name()))
            }
            #[cfg(target_os = "macos")]
            Self::Iina => Some(PathBuf::from(std::env::var_os("HOME")?).join(
                "Library/Application Support/com.colliderli.iina/plugins/.data/org.openstems.opencc.iina",
            )),
        }
    }
}

#[derive(Deserialize)]
struct Receiver {
    session: String,
    media: Option<PathBuf>,
    title: Option<String>,
    revision: Option<String>,
    origin: Option<String>,
    #[serde(default, rename = "opensMedia")]
    opens_media: bool,
    #[serde(default, rename = "canReplaceMedia")]
    can_replace_media: bool,
}

impl Receiver {
    fn can_replace_for(&self, host: Host) -> bool {
        self.can_replace_media && self.media.is_some() && matches!(host, Host::Aegisub | Host::Vlc)
    }

    fn replacement_source(&self, host: Host, media: &Path) -> Option<&Path> {
        self.media.as_deref().filter(|previous| {
            self.can_replace_for(host) && fs::canonicalize(previous).ok().as_deref() != Some(media)
        })
    }
}

fn valid_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn valid_revision(revision: &str) -> bool {
    !revision.is_empty() && revision.len() <= 20 && revision.bytes().all(|byte| byte.is_ascii_digit())
}

fn valid_editor_revision(revision: &str) -> bool {
    revision.split_once('-').is_some_and(|(generation, digest)| {
        valid_revision(generation) && digest.len() == 64 && digest.bytes().all(|byte| byte.is_ascii_hexdigit())
    })
}

fn read<T: serde::de::DeserializeOwned>(path: &Path) -> Option<T> {
    if !fs::symlink_metadata(path).ok()?.file_type().is_file() {
        return None;
    }
    let mut bytes = Vec::new();
    File::open(path).ok()?.take(32769).read_to_end(&mut bytes).ok()?;
    if bytes.len() > 32768 {
        return None;
    }
    serde_json::from_slice(&bytes).ok()
}

fn active(host: Host, directory: &Path, id: &str, media: &Path) -> Option<Receiver> {
    if !valid_id(id) || !fs::symlink_metadata(directory).ok()?.file_type().is_dir() {
        return None;
    }
    let record = directory.join("receiver.json");
    let age = SystemTime::now().duration_since(fs::metadata(&record).ok()?.modified().ok()?).ok()?;
    if age >= LIVE_FOR {
        return None;
    }
    let receiver: Receiver = read(&record)?;
    if receiver.session != id {
        return None;
    }
    if host == Host::Buzz {
        if receiver.media.is_some() || !media.is_file() {
            return None;
        }
    } else if receiver.opens_media {
        if receiver.media.is_some() || !media.is_file() { return None; }
    } else if !receiver.can_replace_for(host)
        && fs::canonicalize(receiver.media.as_ref()?).ok()? != media {
        return None;
    }
    Some(receiver)
}

fn list(host: Host, media: &Path, origin: Option<&str>) -> Vec<Value> {
    let Some(root) = host.root() else { return Vec::new() };
    let Ok(directories) = fs::read_dir(root) else { return Vec::new() };
    directories.flatten().filter_map(|entry| {
        let name = entry.file_name();
        let session = name.to_str()?.strip_prefix("desktop-")?;
        let receiver = active(host, &entry.path(), session, media)?;
        if host == Host::Vlc && origin.is_some() && receiver.origin.as_deref() == origin {
            return None;
        }
        let id = match host {
            Host::Aegisub | Host::Vlc => {
                let revision = receiver.revision.as_deref().filter(|value| valid_revision(value))?;
                format!("{}-{session}-{revision}", host.name().to_ascii_lowercase())
            }
            Host::Buzz => format!("buzz-{session}"),
            Host::SubtitleEdit => {
                let revision = receiver.revision.as_deref().filter(|value| valid_editor_revision(value))?;
                format!("subtitle-edit-{session}-{revision}")
            }
            Host::AutoSubs => {
                let revision = receiver.revision.as_deref().filter(|value| valid_editor_revision(value))?;
                format!("autosubs-{session}-{revision}")
            }
            #[cfg(target_os = "macos")]
            Host::Iina => session.to_owned(),
        };
        let title = receiver.title.as_deref().filter(|t| !t.is_empty())
            .or_else(|| receiver.media.as_deref()?.file_name()?.to_str())
            .unwrap_or(host.name());
        let window = if host == Host::Vlc { session } else { &session[..8] };
        let replaces_media = receiver.replacement_source(host, media);
        Some(json!({"id": id, "host": host.name(), "title": title, "window": window,
            "opensMedia": receiver.opens_media, "replacesMedia": replaces_media}))
    }).collect()
}

pub fn targets(path: &str, origin: Option<&str>) -> Vec<Value> {
    let Ok(media) = fs::canonicalize(path) else { return Vec::new() };
    let mut result = list(Host::Aegisub, &media, None);
    result.extend(list(Host::Vlc, &media, origin));
    result.extend(list(Host::Buzz, &media, None));
    result.extend(list(Host::SubtitleEdit, &media, None));
    result.extend(list(Host::AutoSubs, &media, None));
    #[cfg(target_os = "macos")]
    result.extend(list(Host::Iina, &media, None));
    #[cfg(target_os = "windows")]
    result.extend(super::potplayer::targets(Path::new(path)));
    result.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
    result
}

fn choose(target: &str) -> Option<(Host, &str, Option<&str>)> {
    if let Some(session) = target.strip_prefix("buzz-") {
        return valid_id(session).then_some((Host::Buzz, session, None));
    }
    for (prefix, host) in [("subtitle-edit-", Host::SubtitleEdit), ("autosubs-", Host::AutoSubs)] {
        if let Some(key) = target.strip_prefix(prefix) {
            let (session, revision) = key.split_once('-')?;
            return (valid_id(session) && valid_editor_revision(revision))
                .then_some((host, session, Some(revision)));
        }
    }
    for (prefix, host) in [("aegisub-", Host::Aegisub), ("vlc-", Host::Vlc)] {
        if let Some(key) = target.strip_prefix(prefix) {
            let (session, revision) = key.split_once('-')?;
            return (valid_id(session) && valid_revision(revision))
                .then_some((host, session, Some(revision)));
        }
    }
    #[cfg(target_os = "macos")]
    if valid_id(target) {
        return Some((Host::Iina, target, None));
    }
    None
}

pub struct TimedResult<'a> {
    pub confirmed_media: Option<&'a str>,
    pub transcript: &'a Value,
    pub source_sha256: Option<&'a str>,
    pub prepared_audio: Option<&'a Value>,
    pub translated: bool,
}

pub fn send_transcript(target: &str, path: &str, result: TimedResult<'_>) -> Result<Value, String> {
    if choose(target).is_some_and(|(host, _, _)| matches!(host, Host::Buzz | Host::SubtitleEdit | Host::AutoSubs)) {
        deliver(target, path, "", Some(&result))
    } else {
        deliver(target, path, &super::export::render_srt(result.transcript)?, Some(&result))
    }
}

pub fn send(target: &str, path: &str, srt: &str) -> Result<Value, String> {
    deliver(target, path, srt, None)
}

fn deliver(target: &str, path: &str, srt: &str, result: Option<&TimedResult<'_>>) -> Result<Value, String> {
    if srt.len() >= MAX_REQUEST || (srt.is_empty() && result.is_none()) {
        return Err("The subtitle result is empty or exceeds the host's size limit.".into());
    }
    let canonical = fs::canonicalize(path).map_err(|_| "The original media is unavailable.")?;
    #[cfg(target_os = "windows")]
    if target.starts_with("potplayer-") {
        return super::potplayer::send(target, Path::new(path), srt);
    }
    let (host, session, revision) = choose(target).ok_or("The receiving window identity is invalid.")?;
    let directory = host.root().ok_or("The receiving window directory is unavailable.")?.join(format!("desktop-{session}"));
    let editor = matches!(host, Host::SubtitleEdit | Host::AutoSubs);
    let source_hash = if editor {
        let sha = result.and_then(|value| value.source_sha256)
            .filter(|sha| sha.len() == 64 && sha.bytes().all(|byte| byte.is_ascii_hexdigit()))
            .ok_or("The result does not have a verified source media hash.")?;
        if host == Host::AutoSubs {
            verify_media_hash(&canonical, sha)?;
        }
        Some(sha)
    } else {
        None
    };
    let receiver = active(host, &directory, session, &canonical)
        .filter(|value| value.revision.as_deref() == revision)
        .ok_or_else(|| format!("The selected {} window closed or its media or document changed.", host.name()))?;

    let request_id = uuid::Uuid::new_v4().simple().to_string();
    let previous = receiver.media.as_deref();
    let replace = receiver.replacement_source(host, &canonical).is_some();
    let confirmed = result.and_then(|r| r.confirmed_media).map(Path::new);
    if (replace && confirmed != previous) || (!replace && confirmed.is_some()) {
        return Err("The receiving window changed. Select it again to confirm the replacement.".into());
    }
    let wait_for_receipt = if editor { Duration::from_secs(45) }
        else if replace || receiver.opens_media { Duration::from_secs(18) }
        else { LIVE_FOR };
    let expires = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH)
        .map_err(|err| err.to_string())?.as_millis() + wait_for_receipt.as_millis();
    let media = if replace { Path::new(path) } else { previous.unwrap_or(Path::new(path)) };
    let mut request = json!({"session": session, "id": request_id, "media": media, "expires": expires});
    if receiver.opens_media {
        request["openMedia"] = json!(true);
    }
    if replace {
        request["replaceMedia"] = json!(true);
        request["expectedMedia"] = json!(previous);
    }
    if host == Host::Buzz || editor {
        let result = result.ok_or("The host requires the timed OpenCC result.")?;
        request["transcript"] = result.transcript.clone();
        if host == Host::Buzz {
            request["operation"] = json!(buzz_operation(&canonical, result.transcript, result.translated)?);
            request["outputTranslated"] = json!(result.translated);
        } else {
            request["sourceSha256"] = json!(source_hash);
            if host == Host::AutoSubs && result.prepared_audio.is_some() {
                request["preparedAudio"] = json!(result.prepared_audio);
            }
        }
    } else {
        request["srt"] = json!(srt);
    }
    if let Some(revision) = revision {
        request["revision"] = json!(revision);
    }
    let bytes = serde_json::to_vec(&request).map_err(|err| err.to_string())?;
    if bytes.len() > MAX_REQUEST {
        return Err("The formatted subtitles exceed the host's size limit.".into());
    }
    let pending = directory.join(format!("request-{request_id}.part"));
    let published = directory.join(format!("request-{request_id}.json"));
    let mut file = OpenOptions::new().create_new(true).write(true).open(&pending).map_err(|err| err.to_string())?;
    let saved = file.write_all(&bytes).and_then(|_| file.sync_all());
    drop(file);
    if let Err(err) = saved.and_then(|_| fs::rename(&pending, &published)) {
        let _ = fs::remove_file(pending);
        return Err(err.to_string());
    }

    let response = directory.join(format!("receipt-{request_id}.json"));
    let mut deadline = Instant::now() + wait_for_receipt;
    // Aegisub keeps this request's staged SRT until its native media dialogs
    // close. The request expiry limits when import can start, not when it ends.
    let staged_import = (host == Host::Aegisub && (replace || receiver.opens_media))
        .then(|| directory.join(format!("import-{request_id}.srt")));
    let dialog_limit = deadline + Duration::from_secs(600);
    loop {
        if let Some(receipt) = read::<Value>(&response) {
            if receipt["id"] == request_id && receipt["session"] == session {
                let _ = fs::remove_file(response);
                if receipt["loaded"] == true {
                    if host == Host::Vlc {
                        let sidecar = super::file_host::FileHost::save_sidecar(media, srt, &request_id, false);
                        return Ok(json!({"host": host.name(), "status": "loaded", "sidecar": sidecar}));
                    }
                    return Ok(json!({"host": host.name(), "status": "loaded"}));
                }
                if editor {
                    if let Some(message) = receipt["message"].as_str().filter(|message| !message.is_empty()) {
                        return Err(message.to_owned());
                    }
                }
            }
            return Err(format!("{} could not confirm the subtitle in the selected window.", host.name()));
        }
        let now = Instant::now();
        if staged_import.as_ref().is_some_and(|file| file.is_file()) {
            if now >= dialog_limit {
                return Err("Check the Aegisub window and finish any open dialog before sending again.".into());
            }
            // The host removes the staged file immediately before publishing the receipt.
            deadline = deadline.max(now + Duration::from_secs(2));
        }
        if now >= deadline { break; }
        thread::sleep(Duration::from_millis(120));
    }
    let _ = fs::remove_file(published);
    Err(format!("{} did not confirm the subtitle. The result is still available in OpenCC.", host.name()))
}

fn verify_media_hash(media: &Path, expected: &str) -> Result<(), String> {
    use sha2::{Digest, Sha256};
    let mut source = File::open(media).map_err(|err| err.to_string())?;
    let mut hash = Sha256::new();
    std::io::copy(&mut source, &mut hash).map_err(|err| err.to_string())?;
    if !format!("{:x}", hash.finalize()).eq_ignore_ascii_case(expected) {
        return Err("The source media changed after OpenCC generated the subtitles.".into());
    }
    Ok(())
}

fn buzz_operation(media: &Path, transcript: &Value, translated: bool) -> Result<String, String> {
    use sha2::{Digest, Sha256};

    // A timeout can straddle a committed native history write. Reusing the
    // operation ID lets Buzz confirm the same save without inserting it twice.
    let mut hash = Sha256::new();
    hash.update(b"opencc/buzz/desktop/v1\0");
    hash.update(media.as_os_str().as_encoded_bytes());
    hash.update(b"\0");
    hash.update([u8::from(translated)]);
    hash.update(serde_json::to_vec(transcript).map_err(|err| err.to_string())?);
    let mut bytes = [0u8; 16];
    bytes.copy_from_slice(&hash.finalize()[..16]);
    bytes[6] = (bytes[6] & 0x0f) | 0x80; // RFC 9562 custom UUID
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    Ok(uuid::Uuid::from_bytes(bytes).simple().to_string())
}
