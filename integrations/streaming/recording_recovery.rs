//! Only explicitly requested recordings can have a private receipt.
//! No audio directory search and no untrusted path comes from the renderer.
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions}, io::Write, path::{Path, PathBuf},
    sync::{Arc, OnceLock}, time::{SystemTime, UNIX_EPOCH},
};
use uuid::Uuid;

static ROOT: OnceLock<PathBuf> = OnceLock::new();

pub(crate) fn initialize(local: PathBuf) {
    let _ = ROOT.set(local.join("live-unsaved-v1"));
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub(crate) struct Record {
    pub id: String,
    pub audio: PathBuf,
    pub directory: PathBuf,
    pub owner: String,
    pub frames: u64,
    pub rate: u64,
    pub bytes: u64,
    pub modified: SystemTime,
    pub finished_ms: u64,
}

fn plain_dir(path: &Path) -> bool {
    let Ok(m) = fs::symlink_metadata(path) else { return false };
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if m.file_attributes() & 0x400 != 0 { return false; }
    }
    m.is_dir()
}

fn valid_id(s: &str) -> bool {
    Uuid::parse_str(s).is_ok_and(|id| !id.is_nil() && id.to_string() == s)
}

impl Record {
    pub fn sealed(id: &str, audio: &Path, directory: &Path, owner: String, frames: u64, rate: u64) -> Option<Self> {
        let m = fs::symlink_metadata(audio).ok()?;
        let item = Self {
            id: id.into(), audio: audio.to_owned(), directory: directory.to_owned(), owner,
            frames, rate, bytes: m.len(), modified: m.modified().ok()?,
            finished_ms: SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_millis() as u64,
        };
        item.valid().then_some(item)
    }

    pub fn valid(&self) -> bool {
        #[cfg(windows)]
        if !matches!(self.audio.components().next(), Some(std::path::Component::Prefix(p))
            if matches!(p.kind(), std::path::Prefix::Disk(_) | std::path::Prefix::VerbatimDisk(_))) {
            return false;
        }
        valid_id(&self.id) && !self.audio.components().any(|c| c == std::path::Component::ParentDir)
            && self.frames > 0 && (8000..=384000).contains(&self.rate)
            && self.bytes > 80 && !self.owner.is_empty() && self.directory.is_absolute()
            && self.audio.is_absolute() && self.audio.extension().is_some_and(|ext| ext == "mp3")
            && self.audio.parent().is_some_and(plain_dir)
            && fs::symlink_metadata(&self.audio).is_ok_and(|m|
                m.is_file() && m.len() == self.bytes && m.modified().ok() == Some(self.modified))
    }

    fn register_in(&self, root: &Path) -> Option<Arc<Ticket>> {
        if !self.valid() { return None; }
        private_index(root)?;
        let path = root.join(format!("{}.json", self.id));
        // A .json file supersedes the active receipt on the next launch.
        // Never expose its name until every byte is flushed. Publish in the
        // same private directory without replacing an existing session.
        let staged = path.with_extension("sealing");
        write_new(&staged, &serde_json::to_vec(self).ok()?).ok()?;
        let published = fs::hard_link(&staged, &path);
        let _ = fs::remove_file(staged);
        published.ok()?;
        Some(Arc::new(Ticket { path, span: None, capture: None }))
    }
}

fn write_new(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut options = OpenOptions::new();
    options.create_new(true).write(true);
    #[cfg(unix)] {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    let result = file.write_all(bytes).and_then(|_| file.sync_all());
    drop(file);
    if result.is_err() { let _ = fs::remove_file(path); }
    result
}

// The timing job holds only a Weak reference. It cannot recreate a draft
// after its owner's Save, discard, or first-packet cleanup has retired it.
pub(crate) struct Ticket {
    path: PathBuf,
    span: Option<Span>,
    capture: Option<CaptureLease>,
}
fn caption_hash(id: &str, text: &str) -> String {
    format!("{:x}", Sha256::new().chain_update(id).chain_update(text).finalize())
}

impl Ticket {
    // Keep the active file locked throughout handoff. If registration
    // fails, keep the audio-only recovery route alive until Save/discard.
    // A cancelled or unrecorded shortcut never has such a lease.
    pub fn seal(record: Option<Record>, capture: Option<CaptureLease>) -> Option<Arc<Self>> {
        if let Some(ticket) = record.and_then(|r| r.register_in(ROOT.get()?)) {
            return Some(ticket);
        }
        let lease = capture?;
        Some(Arc::new(Self { path: lease.path.clone(), span: None, capture: Some(lease) }))
    }

    pub fn captions(&self, text: &str) {
        if self.path.extension().is_some_and(|ext| ext == "json") && !text.trim().is_empty() {
            // A torn write or a sidecar copied from another take must
            // never supply subtitles for this audio.
            let Some(id) = self.path.file_stem().and_then(|s| s.to_str()) else { return };
            if let Ok(bytes) = serde_json::to_vec(&(caption_hash(id, text), text)) {
                let _ = write_new(&self.path.with_extension("captions"), &bytes);
            }
        }
    }
}
impl Drop for Ticket {
    fn drop(&mut self) {
        if self.capture.is_some() { return; } // CaptureLease owns this marker.
        if self.path.extension().is_some_and(|s| s == "json") {
            let _ = fs::remove_file(self.path.with_extension("captions"));
            let _ = fs::remove_file(self.path.with_extension("active"));
        }
        let _ = fs::remove_file(&self.path);
    }
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path, limit: u64) -> Option<T> {
    let m = fs::symlink_metadata(path).ok()?;
    if !m.is_file() || m.len() > limit { return None; }
    serde_json::from_reader(std::io::BufReader::new(File::open(path).ok()?)).ok()
}

pub(crate) struct Pending {
    pub record: Record,
    span: Option<Span>,
    path: PathBuf,
}
impl Pending {
    pub fn interrupted(&self) -> bool {
        self.path.extension().is_some_and(|ext| ext == "active")
    }

    pub fn captions(&self) -> Option<String> {
        if self.interrupted() { return None; }
        let (hash, text): (String, String) = read_json(&self.path.with_extension("captions"), 64 << 20)?;
        (text.contains(" --> ") && caption_hash(&self.record.id, &text) == hash).then_some(text)
    }
    // Called only after the platform has verified the original file owner.
    pub fn claim(self) -> Arc<Ticket> {
        Arc::new(Ticket { path: self.path, span: self.span, capture: None })
    }
}

pub(crate) fn pending() -> Vec<Pending> {
    ROOT.get().map_or_else(Vec::new, |dir| pending_in(dir))
}
fn pending_in(dir: &Path) -> Vec<Pending> {
    if !plain_dir(dir) { return Vec::new(); }
    let Ok(files) = fs::read_dir(dir) else { return Vec::new() };
    let mut entries: Vec<_> = files.flatten().filter_map(|entry| {
        let path = entry.path();
        let kind = path.extension()?.to_str()?;
        let id = path.file_stem()?.to_str()?;
        if !valid_id(id) { return None; }
        let (record, span) = match kind {
            "json" => (read_json::<Record>(&path, 64 << 10)?, None),
            "active" => interrupted(&path, id)?,
            _ => return None,
        };
        if record.id != id || !record.valid() { return None; }
        Some(Pending { record, path, span })
    }).collect();
    entries.sort_by_key(|item| item.record.finished_ms);
    entries
}

#[derive(Serialize, Deserialize)]
struct InProgress {
    id: String,
    folder: PathBuf,
    folder_id: String,
    owner: String,
    directory: PathBuf,
    decoder: PathBuf,
}

// Only the archive owner holds this lease. The OS releases the file lock
// on a crash. A normal end (including cancellation) retires the marker.
pub(crate) struct CaptureLease {
    path: PathBuf,
    _lock: File,
}
impl Drop for CaptureLease {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

fn local_path(path: &Path) -> bool {
    if !path.is_absolute() || path.components().any(|p| p == std::path::Component::ParentDir) {
        return false;
    }
    #[cfg(windows)]
    if !matches!(path.components().next(), Some(std::path::Component::Prefix(p))
        if matches!(p.kind(), std::path::Prefix::Disk(_) | std::path::Prefix::VerbatimDisk(_))) {
        return false;
    }
    true
}

#[cfg(windows)]
fn object_id(path: &Path) -> Option<String> {
    use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
    use windows_sys::Win32::Storage::FileSystem::*;
    // The recording worker owns an exclusive data handle. A zero-access
    // handle can identify it without reading, moving or sharing its audio.
    let file = OpenOptions::new().access_mode(0)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path).ok()?;
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) } == 0
        || info.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 { return None; }
    Some(format!("{}-{}-{}", info.dwVolumeSerialNumber, info.nFileIndexHigh, info.nFileIndexLow))
}

#[cfg(target_os = "macos")]
fn object_id(path: &Path) -> Option<String> {
    use std::os::unix::fs::MetadataExt;
    let m = fs::symlink_metadata(path).ok()?;
    (!m.is_symlink()).then(|| format!("{}:{}", m.dev(), m.ino()))
}

fn capture_path(id: &str, folder: &Path, directory: &Path) -> Option<PathBuf> {
    if !valid_id(id) || !local_path(folder) || !local_path(directory) || !plain_dir(folder) {
        return None;
    }
    #[cfg(windows)]
    {
        if folder != directory.join(format!(".opencc-live-{id}")) { return None; }
        Some(folder.join(format!(".opencc-live-{id}.mp3.part")))
    }
    #[cfg(target_os = "macos")]
    {
        if folder.parent()? != std::env::temp_dir()
            || !valid_id(folder.file_name()?.to_str()?.strip_prefix("opencc-")?) { return None; }
        Some(folder.join("OpenCC Live.mp3"))
    }
}

pub(crate) fn track_capture(id: &str, folder: &Path, directory: &Path, decoder: &Path) -> Option<CaptureLease> {
    let root = ROOT.get()?;
    let audio = capture_path(id, folder, directory)?;
    let data = InProgress {
        id: id.to_owned(), folder: folder.to_owned(), directory: directory.to_owned(),
        folder_id: object_id(folder)?, owner: object_id(&audio)?, decoder: decoder.to_owned(),
    };
    private_index(root)?;
    let path = root.join(format!("{id}.active"));
    let mut options = OpenOptions::new();
    options.create_new(true).write(true).read(true);
    #[cfg(unix)] {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut lease = CaptureLease { _lock: options.open(&path).ok()?, path };
    lease._lock.try_lock().ok()?;
    serde_json::to_writer(&mut lease._lock, &data).ok()?;
    lease._lock.sync_all().ok()?;
    Some(lease)
}

fn private_index(root: &Path) -> Option<()> {
    let mut dirs = fs::DirBuilder::new();
    #[cfg(unix)] {
        use std::os::unix::fs::DirBuilderExt;
        dirs.mode(0o700);
    }
    dirs.recursive(true).create(root).ok()?;
    plain_dir(root).then_some(())
}

// An orphan's clock comes only from the MP3 bytes the managed decoder
// can read. Decode to a byte counter, never a second recording on disk.
pub(crate) fn playable_frames(decoder: &Path, mut audio: File, span: Option<Span>) -> Option<u64> {
    use std::io::{Read, Seek, SeekFrom};
    use std::process::{Command, Stdio};
    if !local_path(decoder) || !fs::symlink_metadata(decoder).ok()?.is_file() { return None; }
    #[cfg(windows)]
    let _pin = crate::worker::RecordingTool::checked(decoder.to_owned()).ok()?;
    #[cfg(target_os = "macos")]
    crate::worker::check_recording_tool(decoder).ok()?;
    let mut cmd = Command::new(decoder);
    #[cfg(windows)] {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let (protocol, url) = if let Some(range) = span {
        audio.seek(SeekFrom::Start(range.start)).ok()?;
        cmd.stdin(Stdio::piped());
        ("pipe", "pipe:0")
    } else {
        cmd.stdin(Stdio::from(audio.try_clone().ok()?));
        ("fd", "fd:")
    };
    let mut child = cmd.current_dir(decoder.parent()?)
        .args(["-nostdin", "-v", "error", "-xerror", "-protocol_whitelist", protocol,
               "-f", "mp3", "-i", url, "-map", "0:a:0", "-ar", "16000", "-ac", "1",
               "-f", "s16le", "pipe:1"])
        .stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let writer = if let Some(range) = span {
        let mut stdin = child.stdin.take()?;
        Some(std::thread::spawn(move || {
            std::io::copy(&mut audio.take(range.len), &mut stdin).ok() == Some(range.len)
        }))
    } else { None };
    let mut stdout = child.stdout.take()?;
    let copied = std::io::copy(&mut stdout, &mut std::io::sink());
    drop(stdout);
    let success = child.wait().ok()?.success();
    if writer.is_some_and(|w| w.join().ok() != Some(true)) || !success { return None; }
    let bytes = copied.ok()?;
    (bytes > 0 && bytes % 2 == 0).then_some(bytes / 2)
}

fn interrupted(path: &Path, id: &str) -> Option<(Record, Option<Span>)> {
    let m = fs::symlink_metadata(path).ok()?;
    if !m.is_file() || m.len() > 64 << 10 { return None; }
    let file = OpenOptions::new().read(true).write(true).open(path).ok()?;
    file.try_lock().ok()?;
    let a: InProgress = serde_json::from_reader(std::io::BufReader::new(&file)).ok()?;
    if a.id != id || path.with_extension("json").try_exists().ok()? { return None; }
    let initial = capture_path(id, &a.folder, &a.directory)?;
    if object_id(&a.folder)? != a.folder_id { return None; }
    #[cfg(target_os = "macos")]
    let audio = initial;
    #[cfg(windows)]
    let mut audio = initial;
    #[cfg(windows)]
    if !audio.try_exists().ok()? {
        // On a broken parent pipe the Worker can still seal and rename its
        // file. Search only this owned UUID staging folder, by file ID.
        audio = fs::read_dir(&a.folder).ok()?.flatten().map(|entry| entry.path())
            .find(|p| object_id(p).as_ref() == Some(&a.owner))?;
    }
    if object_id(&audio)? != a.owner { return None; }
    let before = fs::symlink_metadata(&audio).ok()?;
    if !before.is_file() || before.len() < 417 { return None; }
    let src = File::open(&audio).ok()?;
    let span = audio_span(&src)?;
    let frames = playable_frames(&a.decoder, src, span)?;
    let after = fs::symlink_metadata(&audio).ok()?;
    if object_id(&audio)? != a.owner || before.len() != after.len()
        || before.modified().ok()? != after.modified().ok()? { return None; }
    #[cfg(windows)]
    if audio.extension()? == "part" {
        audio = crate::recording_subtitles::recover_part(&audio, &a.owner, id)?;
    }
    #[cfg(windows)]
    let owner = a.owner;
    #[cfg(target_os = "macos")]
    let owner = format!("{}:{}", a.owner, crate::audio::file_sha256(&audio).ok()?);
    let mut r = Record::sealed(id, &audio, &a.directory, owner, frames, 16000)?;
    r.finished_ms = r.modified.duration_since(UNIX_EPOCH).ok()?.as_millis() as u64;
    Some((r, span))
}

// The two managed encoders write CBR MPEG-1 Layer III at 44.1 kHz / 128 kbps.
// A dead encoder may leave a short final frame and an unsealed Info seek
// table. Keep whole audio frames only, without rewriting the private source.
#[derive(Clone, Copy)]
pub(crate) struct Span {
    pub start: u64,
    pub len: u64,
}

impl Ticket {
    pub fn span(&self) -> Option<Span> { self.span }
}

fn audio_span(file: &File) -> Option<Option<Span>> {
    use std::io::{BufReader, Read, Seek, SeekFrom};
    let length = file.metadata().ok()?.len();
    let mut input = BufReader::new(file);
    let mut header = [0u8; 10];
    input.read_exact(&mut header).ok()?;
    let mut pos: u64 = 0;
    if &header[..3] == b"ID3" {
        if header[6..10].iter().any(|v| *v >= 128) { return None; }
        pos = 10 + header[6..10].iter().fold(0u64, |size, v| size * 128 + u64::from(*v));
    }
    input.seek(SeekFrom::Start(pos)).ok()?;
    let mut start = pos;
    let mut frames = 0;
    let mut sealed = false;
    let mut frame = [0u8; 418];
    while pos + 4 <= length {
        input.read_exact(&mut frame[..4]).ok()?;
        if frame[0] != 0xff || frame[1] != 0xfb || frame[2] & 0xfc != 0x90 {
            // Do not skip a damaged region and join unrelated data.
            break;
        }
        let n = 417 + usize::from((frame[2] >> 1) & 1);
        if pos + n as u64 > length { break; }
        input.read_exact(&mut frame[4..n]).ok()?;
        pos += n as u64;
        if frames == 0 {
            let info = if frame[3] >> 6 == 3 { 21 } else { 36 };
            if &frame[info..info+4] == b"Info" || &frame[info..info+4] == b"Xing" {
                let size = u32::from_be_bytes(frame[info+12..info+16].try_into().ok()?);
                sealed = frame[info+7] & 3 == 3 && start + u64::from(size) == length;
                start = pos;
            } else if frame[4..n].iter().all(|&v| v == 0) {
                start = pos;
            }
        }
        frames += 1;
    }
    input.seek(SeekFrom::Start(0)).ok()?;
    if pos < start + 2 * 417 { return None; }
    if sealed && pos == length { return Some(None); }
    Some(Some(Span { start, len: pos - start }))
}
