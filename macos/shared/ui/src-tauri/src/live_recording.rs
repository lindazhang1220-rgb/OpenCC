//! Optional recording of the same frames that went to the playback recognizer.
//! No microphone, second tap or new audio clock. Only an explicit Save publishes files.
use serde_json::{json, Value};
use std::{
    ffi::{c_char, CString},
    fs::{self, File, OpenOptions},
    io::Write,
    os::unix::{
        ffi::OsStrExt,
        fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    },
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{mpsc, Arc},
    time::{Duration, Instant},
};
use uuid::Uuid;
use crate::recording_recovery::{Pending, Record, Ticket};

// Budget on the actual private recording volume, not the eventual Save As
// destination. The 16 kHz mono alignment WAV is created after MP3 finalization.
// 4 MiB also covers a full 2^19-float queue at 8 kHz mono, the next second,
// MP3 flush and file headers. No disk queries on Core Audio's callback.
fn recording_space(free: u64, frames: u64, rate: u32) -> Result<(), &'static str> {
    let wav = frames.saturating_mul(16000 * 2).div_ceil(u64::from(rate));
    let reserve = wav.saturating_add(4 * 1024 * 1024);
    if reserve >= u64::from(u32::MAX) {
        return Err("duration");
    }
    if free < reserve {
        return Err("scratch_space");
    }
    Ok(())
}

pub(crate) fn available(path: &Path) -> Result<u64, &'static str> {
    let name = CString::new(path.as_os_str().as_bytes()).map_err(|_| "storage")?;
    let mut info = std::mem::MaybeUninit::<libc::statvfs>::uninit();
    if unsafe { libc::statvfs(name.as_ptr(), info.as_mut_ptr()) } != 0 {
        return Err("storage");
    }
    let info = unsafe { info.assume_init() };
    Ok((info.f_bavail as u64).saturating_mul(info.f_frsize as u64))
}

pub(crate) fn check_space() -> Result<(), &'static str> {
    recording_space(available(&std::env::temp_dir())?, 0, 16000)
}

struct Scratch(PathBuf);
impl Scratch {
    fn create() -> Result<Self, ()> {
        let path = std::env::temp_dir().join(format!("opencc-{}", Uuid::new_v4()));
        fs::DirBuilder::new()
            .mode(0o700)
            .create(&path)
            .map_err(|_| ())?;
        Ok(Self(path))
    }
    fn audio(&self) -> PathBuf {
        self.0.join("OpenCC Live.mp3")
    }
    fn wav(&self) -> PathBuf {
        self.0.join("OpenCC Live timing.wav")
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_file(self.wav());
        let _ = fs::remove_file(self.audio());
        let _ = fs::remove_dir(&self.0);
    }
}

struct Encoder(Child);
impl Encoder {
    fn finish(mut self, limit: Duration) -> Result<(), ()> {
        drop(self.0.stdin.take());
        let until = Instant::now() + limit;
        loop {
            match self.0.try_wait().map_err(|_| ())? {
                Some(status) => return status.success().then_some(()).ok_or(()),
                None if Instant::now() < until => std::thread::sleep(Duration::from_millis(20)),
                _ => return Err(()),
            }
        }
    }
}
impl Drop for Encoder {
    fn drop(&mut self) {
        if !matches!(self.0.try_wait(), Ok(Some(_))) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

#[derive(Default)]
pub struct Transcript {
    rolling: Option<crate::recording_timing::prefix::Rolling>,
    origin: Arc<std::sync::OnceLock<u64>>,
    committed: String,
    commits: Vec<(usize, u64)>,
    valid: Option<bool>,
    final_frames: Option<u64>,
}
impl Transcript {
    pub fn start_timing(&mut self, id:&str, sink:&Sink, cache:&Path, language:&str) {
        self.origin = sink.origin.clone();
        let cache=cache.to_owned();
        let language=language.to_owned();
        self.rolling = crate::recording_timing::prefix::Rolling::start(
            id.to_owned(), language.clone(), sink.scratch.audio(), sink.tool.clone(),
            move |request,owner| crate::worker::align_saved_recording(&cache, &language, request, Some(owner)));
    }
    pub fn take_timing(&mut self) -> Option<crate::recording_timing::prefix::Prefix> {
        self.rolling.take().map(|work|work.finish())
    }
    pub fn update(&mut self, row: &Value) {
        let Some(delta) = row["commit"].as_str().filter(|s| !s.is_empty()) else {
            return;
        };
        // Only submitted sample counts. Neither wall clock nor visible
        // previews can become subtitle times.
        let Some(end) = row["audio_end_frame"]
            .as_u64()
            .or_else(|| row["model_frames"].as_u64())
        else {
            self.valid = Some(false);
            return;
        };
        self.committed.push_str(delta);
        self.commits.push((self.committed.len(), end));
        if let (Some(work), Some(origin)) = (&mut self.rolling, self.origin.get()) {
            work.update(&self.committed, &self.commits, *origin);
        }
    }
    pub fn complete_input(&self, received: u64) -> bool {
        received > 0 && self.valid == Some(true) && self.final_frames == Some(received)
    }
    pub fn finish(&mut self, row: &Value) {
        self.final_frames = row["raw_frames"].as_u64();
        if let (Some(text), Some(end)) = (row["text"].as_str(), row["model_frames"].as_u64()) {
            if self.valid != Some(false) && text.starts_with(&self.committed) {
                if text.len() > self.committed.len() {
                    self.commits.push((text.len(), end));
                }
                self.valid = Some(true);
            }
        }
    }
}

#[cfg(test)]
#[test]
fn dictation_requires_complete_input() {
    let mut t = Transcript::default();
    t.update(&json!({"commit":"hello", "model_frames":16000}));
    assert!(!t.complete_input(44100));
    t.finish(&json!({"text":"hello world", "raw_frames":44100, "model_frames":16000}));
    assert!(t.complete_input(44100));
    assert!(!t.complete_input(48000));
    for row in [
        json!({"text":"hi", "raw_frames":44100, "model_frames":16000}),
        json!({"text":"hello", "model_frames":16000}),
        json!({"text":"hello", "raw_frames":0, "model_frames":0}),
    ] {
        let mut t = Transcript::default();
        t.update(&json!({"commit":"hello", "model_frames":16000}));
        t.finish(&row);
        assert!(!t.complete_input(44100) && !t.complete_input(0));
    }
}

// Written entirely on a separate thread. For playback only, keep half a
// second of pre-roll before the first sound and every pause thereafter.
pub struct Sink {
    origin: Arc<std::sync::OnceLock<u64>>,
    tool: PathBuf,
    scratch: Scratch,
    encoder: Option<Encoder>,
    capture: Option<crate::recording_recovery::CaptureLease>,
    rate: u32,
    channels: u32,
    sent: u64,
    skipped: u64,
    wait_for_sound: bool,
    checked_second: Option<u64>,
    pub(crate) interruption: Option<&'static str>,
    pre: std::collections::VecDeque<f32>,
}
impl Sink {
    pub fn new(tool: &Path, wait_for_sound: bool) -> Result<Self, ()> {
        crate::worker::check_recording_tool(tool)?;
        Ok(Self {
            tool: tool.into(),
            scratch: Scratch::create()?,
            origin: Default::default(),
            encoder: None,
            capture: None,
            rate: 0,
            channels: 0,
            sent: 0,
            skipped: 0,
            wait_for_sound,
            checked_second: None,
            interruption: None,
            pre: Default::default(),
        })
    }
    // The encoder creates its output asynchronously. Check on the existing
    // recording clock, never from a hardware callback or during silence.
    pub fn track_capture(&mut self, id: &str, dir: &Path) {
        if self.sent > 0 && self.capture.is_none() {
            self.capture = crate::recording_recovery::track_capture(id, &self.scratch.0, dir, &self.tool);
        }
    }
    // Stop accepting new input once, but keep feeding the already queued
    // frames to the same encoder so a low-space stop still leaves a draft.
    pub(crate) fn should_stop(&mut self, free: impl FnOnce(&Path) -> Result<u64, &'static str>) -> bool {
        if self.sent == 0 || self.interruption.is_some() {
            return false;
        }
        let second = self.sent / u64::from(self.rate);
        if self.checked_second == Some(second) {
            return false;
        }
        self.checked_second = Some(second);
        self.interruption = free(&self.scratch.0)
            .and_then(|bytes| recording_space(bytes, self.sent, self.rate)).err();
        self.interruption.is_some()
    }

    pub fn push(&mut self, data: &[f32], rate: u32, channels: u32) -> Result<u64, ()> {
        if !(8000..=192000).contains(&rate)
            || !(1..=32).contains(&channels)
            || data.is_empty()
            || data.len() % channels as usize != 0
            || (self.rate != 0 && (self.rate != rate || self.channels != channels))
        {
            return Err(());
        }
        self.rate = rate;
        self.channels = channels;
        let count = (data.len() / channels as usize) as u64;
        if self.encoder.is_none() {
            // Playback can be idle before Play. A recording starts at frame zero.
            if self.wait_for_sound && !data.iter().any(|v| v.is_finite() && v.abs() > 1.0 / 32768.0) {
                self.pre.extend(data);
                let extra = self
                    .pre
                    .len()
                    .saturating_sub((rate / 2 * channels) as usize);
                self.pre.drain(..extra);
                self.skipped += (extra / channels as usize) as u64;
                return Ok(0);
            }
            let _ = self.origin.set(self.skipped * 16000 / u64::from(self.rate));
            let child = Command::new(&self.tool)
                .args([
                    "-nostdin",
                    "-hide_banner",
                    "-loglevel",
                    "error",
                    "-n",
                    "-f",
                    "f32le",
                    "-ar",
                    &rate.to_string(),
                    "-ac",
                    &channels.to_string(),
                    "-i",
                    "pipe:0",
                    "-ar",
                    "44100",
                    "-ac",
                    if channels == 1 { "1" } else { "2" },
                    "-c:a",
                    "libmp3lame",
                    "-b:a",
                    "128k",
                    "-write_xing",
                    "1",
                    "-flush_packets",
                    "1",
                    "-f",
                    "mp3",
                ])
                .arg(self.scratch.audio())
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|_| ())?;
            self.encoder = Some(Encoder(child));
            let pre = std::mem::take(&mut self.pre);
            for slice in [pre.as_slices().0, pre.as_slices().1] {
                self.write(slice)?;
                self.sent += (slice.len() / channels as usize) as u64;
            }
        }
        self.write(data)?;
        self.sent += count;
        Ok(self.sent)
    }
    fn write(&mut self, samples: &[f32]) -> Result<(), ()> {
        // macOS arm64 uses little-endian IEEE floats.
        let bytes = unsafe {
            std::slice::from_raw_parts(
                samples.as_ptr().cast::<u8>(),
                std::mem::size_of_val(samples),
            )
        };
        self.encoder
            .as_mut()
            .and_then(|v| v.0.stdin.as_mut())
            .ok_or(())?
            .write_all(bytes)
            .map_err(|_| ())
    }
    pub fn seal(
        mut self,
        id: &str,
        dir: &Path,
        language: &str,
        cache: &Path,
        text: &str,
        transcript: &Transcript,
    ) -> Result<Option<Draft>, ()> {
        let Some(encoder) = self.encoder.take() else {
            return Ok(None);
        };
        encoder.finish(Duration::from_secs(15))?;
        let path = self.scratch.audio();
        let hash = crate::audio::file_sha256(&path).map_err(|_| ())?;
        if fs::metadata(&path).map_err(|_| ())?.len() < 128 {
            return Err(());
        }
        // Only a complete immutable transcript may be retried. Convert the
        // input origin exactly once, before releasing the capture session.
        let timing = if transcript.complete_input(self.sent + self.skipped)
            && !text.trim().is_empty()
            && transcript.commits.last().map(|row| row.0) == Some(text.len()) {
            let offset = self.skipped * 16000 / u64::from(self.rate);
            Some(PendingTiming {
                tool: self.tool,
                cache: cache.to_owned(),
                language: language.to_owned(),
                text: text.to_owned(),
                commits: transcript.commits.iter().map(|&(n,t)| (n,t.saturating_sub(offset))).collect(),
            })
        } else { None };
        // Register the sealed file before dropping the active capture lease.
        let ticket = Ticket::seal(fs::symlink_metadata(&path).ok().and_then(|meta| {
            let owner = format!("{}:{}:{}", meta.dev(), meta.ino(), hash);
            Record::sealed(id, &path, dir, owner, self.sent, self.rate.into())
        }), self.capture.take());
        Ok(Some(Draft {
            id: id.to_owned(), dir: dir.to_owned(), scratch: Arc::new(self.scratch),
            hash, frames: self.sent, rate: self.rate, srt: None, timing: timing.map(Arc::new),
            missing_sidecar: None,
            background: None, owner: Arc::new(()), ticket,
        }))
    }
}

// Native memory only. Never retain a worker, a tool lease or temporary
// hypotheses. A new attempt must use this draft’s private MP3.
struct PendingTiming {
    tool: PathBuf,
    cache: PathBuf,
    language: String,
    text: String,
    commits: Vec<(usize, u64)>,
}
impl PendingTiming {
    fn timed_text(&self, audio: &SealedAudio, prefix: Option<&crate::recording_timing::prefix::Prefix>,
                  align: impl FnOnce(&Value) -> Result<Value, ()>)
        -> Result<String, ()> {
        let wav = audio.scratch.wav();
        let result = (|| {
            // Decode the actual saved MP3 including its gapless trim. Keep the
            // short-lived alignment copy private, never in the save folder.
            // Long sessions may outlive a managed-tool lease. Recheck
            // the executable before starting a new process.
            crate::worker::check_recording_tool(&self.tool)?;
            let decoder = Command::new(&self.tool)
                .args([
                    "-nostdin",
                    "-hide_banner",
                    "-loglevel",
                    "error",
                    "-n",
                    "-f",
                    "mp3",
                    "-i",
                ])
                .arg(audio.scratch.audio())
                .args([
                    "-ac",
                    "1",
                    "-ar",
                    "16000",
                    "-c:a",
                    "pcm_s16le",
                    "-bitexact",
                    "-f",
                    "wav",
                ])
                .arg(&wav)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|_| ())?;
            Encoder(decoder).finish(Duration::from_secs(180))?;
            let frames = crate::audio::normalized_frames(&mut File::open(&wav).map_err(|_| ())?)
                .map_err(|_| ())?;
            let expected = audio.frames * 16000 / u64::from(audio.rate);
            if frames == 0 || frames.abs_diff(expected) > 3 {
                return Err(());
            }
            let request = json!({"path":wav,"session":audio.id,"language":self.language,
                "text":self.text,"sampleRate":16000,"frames":frames,"commits":self.commits});
            let reply = match prefix {
                Some(ready) => ready.align(&request, &mut File::open(&wav).map_err(|_|())?, align)?,
                None => align(&request)?,
            };
            crate::recording_timing::validated_srt(&request, &reply)
        })();
        let _ = fs::remove_file(wav);
        result
    }
}

// Immutable inputs shared with the timing worker. Discarding a take
// cannot free its private audio while the decoder is still reading it.
struct SealedAudio {
    id: String,
    scratch: Arc<Scratch>,
    frames: u64,
    rate: u32,
}

pub struct Draft {
    missing_sidecar: Option<(PathBuf, u64, u64)>,
    id: String,
    dir: PathBuf,
    scratch: Arc<Scratch>,
    hash: String,
    frames: u64,
    rate: u32,
    srt: Option<String>,
    timing: Option<Arc<PendingTiming>>,
    background: Option<mpsc::Receiver<Result<String, ()>>>,
    owner: Arc<()>,
    ticket: Option<Arc<Ticket>>,
}
#[path = "../../../../../integrations/streaming/recording_drafts.rs"]
mod recording_drafts;
static DRAFTS: recording_drafts::Drafts<Draft> = recording_drafts::Drafts::new();

pub(crate) fn restore(item: Pending, captions: Option<String>) -> bool {
    let r = &item.record;
    let Some(folder) = r.audio.parent() else { return false };
    if folder.parent() != Some(std::env::temp_dir().as_path())
        || r.audio.file_name() != Some(std::ffi::OsStr::new("OpenCC Live.mp3"))
        || !folder.file_name().and_then(|s| s.to_str()).and_then(|s| s.strip_prefix("opencc-"))
            .is_some_and(|s| Uuid::parse_str(s).is_ok_and(|id| id.to_string() == s)) {
        return false;
    }
    let Ok(meta) = fs::symlink_metadata(&r.audio) else { return false };
    let Ok(hash) = crate::audio::file_sha256(&r.audio) else { return false };
    if format!("{}:{}:{hash}", meta.dev(), meta.ino()) != r.owner || !r.valid() { return false; }
    // Only construct the owning Scratch after matching both inode and bytes.
    let dir = r.directory.clone();
    let folder = folder.to_owned();
    let (id, frames, rate) = (r.id.clone(), r.frames, r.rate as u32);
    DRAFTS.restore(&id, || Some(Draft {
        id: id.clone(), dir, scratch: Arc::new(Scratch(folder)), hash, frames, rate,
        srt: captions, timing: None, background: None, owner: Arc::new(()), ticket: Some(item.claim()),
        missing_sidecar: None,
    }))
}

pub fn begin(id: &str) {
    DRAFTS.begin(id);
}
pub fn first_audio(id: &str, frames: u64, rate: u32) {
    // Dropping an unclaimed Scratch removes just its private temporary files.
    DRAFTS.first_audio(id, frames, u64::from(rate), |_| {});
}
pub(crate) fn needs_confirmation() -> bool {
    DRAFTS.needs_confirmation()
}
pub(crate) fn discard_unsaved(id: &str) -> bool {
    DRAFTS.discard_unsaved(id, |draft| {
        let path = draft.scratch.audio();
        crate::audio::file_sha256(&path).is_ok_and(|hash| hash == draft.hash)
            && fs::remove_file(path).is_ok()
    })
}

pub fn clear() {
    DRAFTS.clear();
}
pub fn complete(
    take: Result<Option<Draft>, ()>,
    issue: &str,
    text: &str,
    delivery: Option<&str>,
) -> Value {
    match take {
        Ok(Some(d)) => {
            let timed = d.srt.is_some();
            let pending = d.background.is_some();
            let problem = if issue == "source" {
                "input"
            } else if !issue.is_empty() {
                issue
            } else if !timed && !pending && !text.trim().is_empty() {
                "recognition"
            } else {
                ""
            };
            let undelivered = recording_drafts::undelivered(delivery, text);
            let row = json!({"undelivered":undelivered, "recordingPath":d.scratch.audio(),"frames":d.frames,"sampleRate":d.rate,
                "draft":true,"hasTimedText":timed,"timingPending":pending,"retryTiming":!pending && d.timing.is_some(),"recordingIssue":problem});
            let session = d.id.clone();
            if DRAFTS.complete(&session, d, !problem.is_empty() || undelivered) {
                row
            } else {
                json!({"recordingIssue":"storage"})
            }
        }
        Ok(None) => json!({"recordingIssue":if issue.is_empty(){"empty"}else{issue}}),
        Err(()) => json!({"recordingIssue":"storage"}),
    }
}

// New-only writes on the chosen volume. A conflicting sibling or failed
// copy rolls back only files still owned by this save, never the draft.
struct Created<'a> {
    file: File,
    path: &'a Path,
    keep: bool,
}
impl<'a> Created<'a> {
    fn open(path: &'a Path) -> Result<Self, ()> {
        let file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .mode(0o600)
            .open(path)
            .map_err(|_| ())?;
        Ok(Self {
            file,
            path,
            keep: false,
        })
    }
    fn owns(&self) -> bool {
        matches!((self.file.metadata(),fs::symlink_metadata(self.path)),
            (Ok(a),Ok(b)) if a.dev()==b.dev() && a.ino()==b.ino() && b.is_file())
    }
}
impl Drop for Created<'_> {
    fn drop(&mut self) {
        if !self.keep && self.owns() {
            let _ = fs::remove_file(self.path);
        }
    }
}
pub struct TimingJob {
    pub(crate) prefix: Option<crate::recording_timing::prefix::Prefix>,
    audio: SealedAudio,
    timing: Arc<PendingTiming>,
    owner: std::sync::Weak<()>,
    ticket: std::sync::Weak<Ticket>,
    tx: mpsc::Sender<Result<String, ()>>,
}

impl TimingJob {
    pub fn run(self) -> bool {
        if self.owner.strong_count() == 0 { return false; }
        self.run_with(|req| crate::worker::align_saved_recording(&self.timing.cache, &self.timing.language, req, Some(&self.owner)))
    }

    fn run_with(&self, align: impl FnOnce(&Value) -> Result<Value, ()>) -> bool {
        let result = self.timing.timed_text(&self.audio, self.prefix.as_ref(), align);
        if let (Ok(text), Some(ticket)) = (&result, self.ticket.upgrade()) {
            ticket.captions(text);
        }
        let success = result.is_ok();
        if !success {
            DRAFTS.protect_unsaved(&self.audio.id);
        }
        self.tx.send(result).is_ok() && success
    }
}

impl Draft {
    fn audio(&self) -> SealedAudio {
        SealedAudio {
            id: self.id.clone(), scratch: self.scratch.clone(), frames: self.frames, rate: self.rate,
        }
    }

    pub fn schedule_timing(&mut self) -> Option<TimingJob> {
        if self.background.is_some() || self.srt.is_some() { return None; }
        let timing = self.timing.clone()?;
        let (tx, rx) = mpsc::channel();
        self.background = Some(rx);
        let ticket = self.ticket.as_ref().map(Arc::downgrade).unwrap_or_default();
        Some(TimingJob { audio: self.audio(), timing, tx, ticket, owner: Arc::downgrade(&self.owner), prefix: None })
    }

    // Snapshot the pending job before opening the picker, as on Windows.
    // A failure during the dialog must not cause a second alignment on
    // the same click. Cancelling never waits for or starts an alignment.
    fn poll_timing_before_picker(&mut self) {
        let Some(rx) = self.background.take() else { return };
        match rx.try_recv() {
            Ok(Ok(srt)) => {
                self.srt = Some(srt);
                self.timing = None;
            }
            Err(mpsc::TryRecvError::Empty) => self.background = Some(rx),
            Ok(Err(())) | Err(mpsc::TryRecvError::Disconnected) => {}
        }
    }

    fn receive_timing(&mut self) -> Result<(), ()> {
        let Some(rx) = self.background.take() else { return Ok(()) };
        self.srt = Some(rx.recv().map_err(|_| ())??);
        self.timing = None;
        Ok(())
    }

    fn try_timing(&mut self, align: impl FnOnce(&Value) -> Result<Value, ()>) {
        let Some(pending) = self.timing.as_ref() else { return };
        if let Ok(srt) = pending.timed_text(&self.audio(), None, align) {
            self.srt = Some(srt);
            self.timing = None;
        }
    }

    fn retry_timing(&mut self) {
        let Some(pending) = self.timing.as_ref() else { return };
        if !crate::audio::file_sha256(&self.scratch.audio()).is_ok_and(|h| h == self.hash) {
            return;
        }
        let cache = pending.cache.clone();
        let language = pending.language.clone();
        self.try_timing(|request| crate::worker::align_saved_recording(&cache, &language, request, None));
    }

    fn save_confirmed(&mut self, path: &Path) -> Result<(), &'static str> {
        self.save_with_retry(path, Self::retry_timing)
    }

    fn save_with_retry(&mut self, path: &Path, retry: impl FnOnce(&mut Self)) -> Result<(), &'static str> {
        recording_drafts::check_new_take_path(path)?;
        if self.background.is_some() {
            self.receive_timing().map_err(|_| "timing")?;
        } else {
            retry(self);
        }
        let (dev, ino) = self.write_new(path).map_err(|_| "save")?;
        self.ticket = None;
        if self.srt.is_none() && self.timing.is_some() {
            self.missing_sidecar = Some((path.to_owned(), dev, ino));
        }
        Ok(())
    }

    fn finish_sidecar(&mut self, retry: impl FnOnce(&mut Self)) -> Result<PathBuf, &'static str> {
        let (path, dev, ino) = self.missing_sidecar.clone().ok_or("save")?;
        let same_file = || fs::symlink_metadata(&path).is_ok_and(|m|
            m.is_file() && m.dev() == dev && m.ino() == ino);
        let target = path.with_extension("srt");
        if !same_file() || target.try_exists().map_err(|_| "save")? { return Err("save"); }
        // Decode only the original sealed take. A valid result can be
        // reused on a later write failure without repeating the alignment.
        if self.srt.is_none() { retry(self); }
        let text = self.srt.as_ref().ok_or("timing")?;
        if !same_file() || !crate::audio::file_sha256(&path).is_ok_and(|hash| hash == self.hash) {
            return Err("save");
        }
        let mut file = Created::open(&target).map_err(|_| "save")?;
        file.file.write_all(text.as_bytes()).and_then(|_| file.file.sync_all()).map_err(|_| "save")?;
        if !file.owns() || !same_file() { return Err("save"); }
        file.keep = true;
        self.missing_sidecar = None;
        Ok(path)
    }

    #[cfg(test)]
    fn save(&self, path: &Path) -> Result<(), ()> {
        self.write_new(path).map(|_| ())
    }

    fn write_new(&self, path: &Path) -> Result<(u64, u64), ()> {
        if !path.is_absolute()
            || !path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("mp3"))
        {
            return Err(());
        }
        let other = path.with_extension("srt");
        // Even an audio-only export must not pick up unrelated subtitles
        // with the same name. Never reserve the name with an empty SRT.
        let sibling_absent = || matches!(
            fs::symlink_metadata(&other),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound
        );
        if self.srt.is_none() && !sibling_absent() {
            return Err(());
        }
        let mut audio = Created::open(path)?;
        let mut subtitles = if let Some(body) = &self.srt {
            let mut file = Created::open(&other)?;
            file.file
                .write_all(body.as_bytes())
                .and_then(|_| file.file.sync_all())
                .map_err(|_| ())?;
            Some(file)
        } else {
            None
        };
        let mut source = File::open(self.scratch.audio()).map_err(|_| ())?;
        let expected = if let Some(span) = self.ticket.as_ref().and_then(|t| t.span()) {
            use std::io::{Read, Seek, SeekFrom};
            use sha2::{Digest, Sha256};
            if crate::audio::file_sha256(&self.scratch.audio()).map_err(|_| ())? != self.hash {
                return Err(());
            }
            source.seek(SeekFrom::Start(span.start)).map_err(|_| ())?;
            let mut input = source.take(span.len);
            let mut digest = Sha256::new();
            let mut buffer = [0u8; 16384];
            while input.limit() > 0 {
                let n = input.read(&mut buffer).map_err(|_| ())?;
                if n == 0 { return Err(()); }
                digest.update(&buffer[..n]);
                audio.file.write_all(&buffer[..n]).map_err(|_| ())?;
            }
            format!("{:x}", digest.finalize())
        } else {
            std::io::copy(&mut source, &mut audio.file).map_err(|_| ())?;
            self.hash.clone()
        };
        audio.file.sync_all().map_err(|_| ())?;
        if !audio.owns()
            || crate::audio::file_sha256(path).map_err(|_| ())? != expected
            || !subtitles.as_ref().map_or_else(sibling_absent, Created::owns)
        {
            return Err(());
        }
        let meta = audio.file.metadata().map_err(|_| ())?;
        if let Some(s) = subtitles.as_mut() {
            s.keep = true;
        }
        audio.keep = true;
        Ok((meta.dev(), meta.ino()))
    }
}

unsafe extern "C" {
    fn opencc_choose_recording(buffer: *mut u8, capacity: usize, directory: *const c_char) -> i32;
}
#[tauri::command]
pub async fn save_live_recording(
    window: tauri::WebviewWindow,
    session: String,
    request: Option<String>,
) -> Result<Option<Value>, String> {
    if !crate::workspace_entry::is_live_window(&window) {
        return Err("live".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        DRAFTS
            .save_recording(&session, |draft| {
                let confirmed = || {
                    if let Some(id) = request.as_deref().and_then(|s| Uuid::parse_str(s).ok()) {
                        use tauri::Emitter;
                        let _ = window.emit("opencc-live-microphone", json!({
                            "event":"save-confirmed","session":session,"request":id.to_string(),
                        }));
                    }
                };
                if draft.missing_sidecar.is_some() {
                    confirmed();
                    let path = draft.finish_sidecar(Draft::retry_timing)?;
                    return Ok(Some(json!({"path":path,"hasTimedText":true})));
                }
                draft.poll_timing_before_picker();
                let directory =
                    CString::new(draft.dir.as_os_str().as_bytes()).map_err(|_| "directory")?;
                let (tx, rx) = std::sync::mpsc::sync_channel(1);
                window
                    .run_on_main_thread(move || {
                        let mut path = vec![0u8; 4096];
                        let choice = unsafe {
                            opencc_choose_recording(
                                path.as_mut_ptr(),
                                path.len(),
                                directory.as_ptr(),
                            )
                        };
                        let _ = tx.send((choice, path));
                    })
                    .map_err(|_| "save")?;
                let (choice, buf) = rx.recv().map_err(|_| "save")?;
                if choice == 0 {
                    return Ok(None);
                }
                if choice != 1 {
                    return Err("save".to_string());
                }
                let end = buf.iter().position(|&c| c == 0).ok_or("save")?;
                let path = PathBuf::from(std::ffi::OsStr::from_bytes(&buf[..end]));
                // Cancelled pickers never start work or consume the draft.
                confirmed();
                draft.save_confirmed(&path)?;
                Ok(Some(json!({"path":path,"hasTimedText":draft.srt.is_some(),
                    "subtitlePending":draft.missing_sidecar.is_some()})))
            })
            .ok_or("recording")?
    })
    .await
    .map_err(|_| "save")?
}

#[cfg(test)]
#[test]
#[ignore = "needs the pinned managed media encoder"]
fn limited_space_keeps_the_accepted_audio() {
    let tool = PathBuf::from(std::env::var_os("OPENCC_TEST_ENCODER").unwrap());
    let reserve = 4 * 1024 * 1024;
    assert_eq!(recording_space(0, 0, 16000), Err("scratch_space"));
    assert_eq!(recording_space(reserve + 115_200_000, 44_100 * 3600, 44100), Ok(()));
    assert_eq!(recording_space(reserve + 115_199_999, 48_000 * 3600, 48000), Err("scratch_space"));
    assert_eq!(recording_space(u64::MAX, u32::MAX.into(), 16000), Err("duration"));
    check_space().unwrap();
    let mut sink = Sink::new(&tool, false).unwrap();
    assert!(!sink.should_stop(|_| panic!()));
    let samples = (0..48000).map(|n| (n as f32 * 0.06).sin() * 0.2).collect::<Vec<_>>();
    sink.push(&samples, 48000, 1).unwrap();
    assert!(!sink.should_stop(available));
    sink.push(&samples, 48000, 1).unwrap();
    assert!(sink.should_stop(|_| Ok(reserve + 63999)));
    assert_eq!(sink.interruption, Some("scratch_space"));
    sink.push(&samples[..4800], 48000, 1).unwrap();
    assert!(!sink.should_stop(|_| panic!()));
    let mut transcript = Transcript::default();
    transcript.finish(&json!({"text":"fixture","raw_frames":100800,"model_frames":33600}));
    let out = Scratch::create().unwrap();
    let mut draft = sink.seal("guard", &out.0, "en", &out.0, "fixture", &transcript).unwrap().unwrap();
    draft.try_timing(|req| {
        assert_eq!(req["frames"], 33600);
        let mut result = req.clone();
        result["segments"] = json!([{"text":"fixture", "startFrame":0, "endFrame":33600}]);
        Ok(result)
    });
    let file = out.0.join("guard.mp3");
    draft.save(&file).unwrap();
    assert_eq!(crate::audio::file_sha256(&file).unwrap(), draft.hash);
    assert!(fs::read_to_string(file.with_extension("srt")).unwrap().contains("00:00:02,100"));
    println!("limited space: MP3 {} bytes, 100800 accepted frames, decoded 33600, paired SRT 2.100 s",
             file.metadata().unwrap().len());
    fs::remove_file(&file).unwrap();
    fs::remove_file(file.with_extension("srt")).unwrap();
}

#[cfg(test)]
#[test]
fn interrupted_and_failed_recover_after_new_audio() {
    let out = Scratch::create().unwrap();
    let take = |id: &str, issue: &str, delivery: Option<&str>| {
        begin(id);
        first_audio(id, 441, 44100);
        let scratch = Scratch::create().unwrap();
        let audio = scratch.audio();
        fs::write(&audio, id.as_bytes()).unwrap();
        let d = Draft {
            missing_sidecar: None,
            id: id.into(),
            dir: out.0.clone(),
            scratch: Arc::new(scratch),
            background: None, owner: Arc::new(()), ticket: None,
            hash: crate::audio::file_sha256(&audio).unwrap(),
            frames: 44100,
            rate: 44100,
            timing: None,
            srt: Some(format!("1\n00:00:00,000 --> 00:00:01,000\n{id}\n")),
        };
        let row = complete(Ok(Some(d)), issue, id, delivery);
        assert_eq!(row["draft"], true);
        if delivery == Some("not-inserted") {
            assert_eq!(row["undelivered"], true);
            assert_eq!(row["recordingIssue"], "");
            assert_eq!(row["hasTimedText"], true);
        }
        audio
    };
    let save = |id: &str, name: &str| DRAFTS.save(id, |d| d.save(&out.0.join(name)).map(Some));
    let collision = out.0.join("existing.srt");
    fs::write(&collision, b"existing text").unwrap();
    let old = take("first", "", None);
    assert_eq!(save("first", "existing.mp3"), Some(Err(())));
    assert!(!out.0.join("existing.mp3").exists());
    assert_eq!(fs::read(&collision).unwrap(), b"existing text");
    let second = take("second", "input", None);
    let missed = take("missed", "", Some("not-inserted"));
    let third = take("third", "", Some("inserted"));
    begin("next");
    first_audio("third", 441, 44100);
    first_audio("next", 0, 44100);
    assert!(third.exists());
    first_audio("next", 441, 44100);
    assert!(old.exists() && second.exists() && !third.exists());
    assert!(missed.exists());
    for id in ["second", "first", "missed"] {
        assert_eq!(save(id, &format!("{id}.mp3")), Some(Ok(Some(()))));
    }
    first_audio("next", 882, 44100);
    assert!(!old.exists() && !second.exists() && !missed.exists());
    for id in ["first", "second", "missed"] {
        let path = out.0.join(format!("{id}.mp3"));
        let srt = path.with_extension("srt");
        assert_eq!(fs::read_to_string(&path).unwrap(), id);
        assert_eq!(
            fs::read_to_string(&srt).unwrap(),
            format!("1\n00:00:00,000 --> 00:00:01,000\n{id}\n")
        );
        fs::remove_file(path).unwrap();
        fs::remove_file(srt).unwrap();
    }
    fs::remove_file(collision).unwrap();
    assert!(!needs_confirmation());
    let keep = take("keep", "input", None);
    let skip = take("skip", "", None);
    assert!(needs_confirmation() && !discard_unsaved("keep"));
    assert_eq!(
        DRAFTS.save("skip", |_| {
            assert!(needs_confirmation());
            assert!(!discard_unsaved("skip"));
            Ok::<Option<()>, ()>(None)
        }),
        Some(Ok(None))
    );
    assert!(skip.exists() && keep.exists() && discard_unsaved("skip"));
    assert!(!skip.exists() && keep.exists() && needs_confirmation());
    assert_eq!(save("keep", "saved.mp3"), Some(Ok(Some(()))));
    assert!(!needs_confirmation() && !discard_unsaved("keep"));
    clear();
    assert!(!keep.exists());
    assert_eq!(fs::read(out.0.join("saved.mp3")).unwrap(), b"keep");
    assert!(out.0.join("saved.srt").is_file());
    fs::remove_file(out.0.join("saved.mp3")).unwrap();
    fs::remove_file(out.0.join("saved.srt")).unwrap();
    println!(
        "close: cancel preserved, pending write protected, discard scoped, saved pair untouched"
    );
}

#[cfg(test)]
#[test]
#[ignore = "requires the existing pinned media tool, no capture or model"]
fn retry_timing_uses_only_the_same_finalized_take() {
    let tool = PathBuf::from(std::env::var_os("OPENCC_TEST_ENCODER").unwrap());
    let root = Scratch::create().unwrap();
    let mut sink = Sink::new(&tool, true).unwrap();
    // A second of silence includes half a second outside the saved take.
    assert_eq!(sink.push(&vec![0.0;48000],48000,1).unwrap(),0);
    let samples = (0..48000).map(|i| (i as f32*0.06).sin()*0.21).collect::<Vec<_>>();
    assert_eq!(sink.push(&samples,48000,1).unwrap(),72000);
    let mut transcript = Transcript::default();
    transcript.finish(&json!({"raw_frames":96000,"text":"test","model_frames":32000}));
    let mut calls=0;
    let mut draft = sink.seal("test-session",&root.0,"en",&root.0,"test",&transcript).unwrap().unwrap();
    draft.try_timing(|req|{
        assert_eq!(req["commits"],json!([[4,24000]]));
        calls+=1;
        Err(())
    });
    assert!(draft.timing.is_some() && draft.srt.is_none());
    let hash = draft.hash.clone();
    let store = recording_drafts::Drafts::new();
    store.begin("test-session");
    assert!(store.complete("test-session",draft,true));
    // A cancelled native destination picker does no work.
    assert_eq!(store.save("test-session",|_: &mut Draft| Ok::<Option<()>,()>(None)),Some(Ok(None)));
    assert_eq!(calls,1);
    let dest=root.0.join("result.mp3");
    let srt=dest.with_extension("srt");
    let restore=store.save("test-session",|draft| {
        draft.try_timing(|req| {
            calls+=1;
            assert_eq!(req["session"],"test-session");
            assert_eq!(req["commits"],json!([[4,24000]]));
            assert_eq!(req["frames"],24000);
            let mut aligned=req.clone();
            aligned["segments"]=json!([{"startFrame":8000,"endFrame":24000,"text":"test"}]);
            Ok(aligned)
        });
        assert!(draft.timing.is_none() && draft.srt.is_some());
        fs::write(&srt,b"existing").unwrap();
        draft.save(&dest).map(Some)
    });
    assert_eq!(restore,Some(Err(())));
    assert_eq!(fs::read(&srt).unwrap(),b"existing");
    assert!(!dest.exists());
    fs::remove_file(&srt).unwrap();
    assert_eq!(store.save("test-session",|draft|{
        draft.try_timing(|_|panic!("an already recovered pair cannot be aligned twice"));
        draft.save(&dest).map(Some)
    }),Some(Ok(Some(()))));
    assert_eq!(calls,2);
    assert_eq!(crate::audio::file_sha256(&dest).unwrap(),hash);
    assert!(fs::read_to_string(&srt).unwrap().contains("00:00:00,500 --> 00:00:01,500"));
    fs::remove_file(&dest).unwrap();
    fs::remove_file(&srt).unwrap();
}

#[test]
#[ignore = "requires the pinned media encoder, no live capture"]
fn interrupted_active_mp3_reopens_without_captions() {
    use crate::recording_recovery as recover;
    if let Some(root) = std::env::var_os("OPENCC_TEST_ACTIVE").map(PathBuf::from) {
        recover::initialize(root.clone());
        let tool = PathBuf::from(std::env::var_os("OPENCC_TEST_ENCODER").unwrap());
        let mut sink = Sink::new(&tool, true).unwrap();
        let samples = (0..4800).map(|i| (i as f32*0.06).sin()*0.21).collect::<Vec<_>>();
        let id=Uuid::new_v4().to_string();
        sink.push(&[0.0;4800],48000,1).unwrap();
        sink.track_capture(&id,&root);
        assert!(sink.capture.is_none());
        for _ in 0..30 {
            sink.push(&samples,48000,1).unwrap();
            sink.track_capture(&id,&root);
        }
        assert!(sink.capture.is_some());
        assert!(recover::pending().is_empty());
        // The parent disappears while the actual encoder still has an open stdin.
        std::process::exit(74);
    }
    let root = Scratch::create().unwrap();
    recover::initialize(root.0.clone());
    let status=Command::new(std::env::current_exe().unwrap())
        .args(["interrupted_active_mp3_reopens_without_captions","--ignored","--test-threads=1"])
        .env("OPENCC_TEST_ACTIVE",&root.0).status().unwrap();
    assert_eq!(status.code(),Some(74));
    let deadline=Instant::now()+Duration::from_secs(3);
    let item=loop {
        if let Some(item)=recover::pending().pop() { break item; }
        assert!(Instant::now()<deadline,"no playable orphan");
        std::thread::sleep(Duration::from_millis(60));
    };
    let id=item.record.id.clone();
    let frames=item.record.frames;
    assert!(item.interrupted() && item.captions().is_none());
    assert!(frames>16000 && frames<=51000);
    assert!(restore(item,None));
    assert_eq!(DRAFTS.save(&id, |_|Ok::<Option<()>,()>(None)),Some(Ok(None)));
    let dest=root.0.join("partial.mp3");
    assert_eq!(DRAFTS.save(&id,|d|d.save_confirmed(&dest).map(Some)),Some(Ok(Some(()))));
    assert!(!dest.with_extension("srt").exists() && recover::pending().is_empty());
    clear();
    fs::remove_file(dest).unwrap();
    fs::remove_dir(root.0.join("live-unsaved-v1")).unwrap();
    println!("Encoder owner exited: {frames} samples at 16000 Hz. No silence-only marker, no SRT.");
}

#[test]
#[ignore = "requires the pinned media encoder, no live capture"]
fn seal_failure_preserves_recording() {
    use crate::recording_recovery as recover;
    let tool = PathBuf::from(std::env::var_os("OPENCC_TEST_ENCODER").unwrap());
    if let Some(root) = std::env::var_os("OPENCC_TEST_SEAL_FAILURE").map(PathBuf::from) {
        recover::initialize(root.clone());
        let id = Uuid::new_v4().to_string();
        let mut sink = Sink::new(&tool, false).unwrap();
        let samples = (0..48000).map(|i| (i as f32*0.06).sin()*0.21).collect::<Vec<_>>();
        sink.push(&samples,48000,1).unwrap();
        sink.track_capture(&id,&root);
        assert!(sink.capture.is_some());
        let index = root.join("live-unsaved-v1");
        let block = index.join(format!("{id}.sealing"));
        fs::create_dir(&block).unwrap();
        let draft = sink.seal(&id,&root,"en",&root,"",&Transcript::default()).unwrap().unwrap();
        assert!(draft.ticket.is_some() && block.is_dir());
        fs::remove_dir(block).unwrap();
        assert!(!index.join(format!("{id}.json")).exists());
        assert!(index.join(format!("{id}.active")).is_file());
        assert!(recover::pending().is_empty());
        std::process::exit(75);
    }
    let root=Scratch::create().unwrap();
    recover::initialize(root.0.clone());
    let status=Command::new(std::env::current_exe().unwrap())
        .args(["seal_failure_preserves_recording","--ignored","--test-threads=1"])
        .env("OPENCC_TEST_SEAL_FAILURE",&root.0).status().unwrap();
    assert_eq!(status.code(),Some(75));
    let mut rows=recover::pending();
    assert_eq!(rows.len(),1);
    let item=rows.pop().unwrap();
    assert!(item.interrupted() && item.captions().is_none());
    let frames=item.record.frames;
    let id=item.record.id.clone();
    assert!(restore(item,None));
    let dest=root.0.join("restored.mp3");
    assert_eq!(DRAFTS.save(&id,|d|d.save_confirmed(&dest).map(Some)),Some(Ok(Some(()))));
    assert_eq!(recover::playable_frames(&tool,File::open(&dest).unwrap(),None),Some(frames));
    assert!(!dest.with_extension("srt").exists() && recover::pending().is_empty());
    clear();
    fs::remove_file(dest).unwrap();
    fs::remove_dir(root.0.join("live-unsaved-v1")).unwrap();
    println!("Seal failure after encoder finish: recovered one playable MP3 ({frames} samples at 16 kHz), no invented SRT.");
}

#[test]
#[ignore = "requires the pinned media encoder, no live capture"]
fn interrupted_sealed_take_reopens_by_identity() {
    use crate::recording_recovery as recover;
    if let Some(root) = std::env::var_os("OPENCC_TEST_REOPEN").map(PathBuf::from) {
        recover::initialize(root.clone());
        let tool = PathBuf::from(std::env::var_os("OPENCC_TEST_ENCODER").unwrap());
        let mut sink = Sink::new(&tool, false).unwrap();
        let samples = (0..48000).map(|i| (i as f32 * 0.06).sin() * 0.21).collect::<Vec<_>>();
        assert_eq!(sink.push(&samples, 48000, 1).unwrap(), 48000);
        let id = Uuid::new_v4().to_string();
        let draft = sink.seal(&id, &root, "en", &root, "", &Transcript::default()).unwrap().unwrap();
        draft.ticket.as_ref().unwrap().captions("1\n00:00:00,000 --> 00:00:01,000\ntest\n");
        std::process::exit(73);
    }
    let root = Scratch::create().unwrap();
    recover::initialize(root.0.clone());
    let status = Command::new(std::env::current_exe().unwrap())
        .args(["interrupted_sealed_take_reopens_by_identity","--ignored","--test-threads=1"])
        .env("OPENCC_TEST_REOPEN",&root.0).status().unwrap();
    assert_eq!(status.code(),Some(73));
    let mut rows = recover::pending();
    assert_eq!(rows.len(),1);
    let mut item = rows.pop().unwrap();
    let id = item.record.id.clone();
    let caps = item.captions().unwrap();
    let original = item.record.id.clone();
    item.record.id = Uuid::new_v4().to_string();
    assert!(item.captions().is_none());
    item.record.id = original;
    let hash = crate::audio::file_sha256(&item.record.audio).unwrap();
    item.record.owner = "different".into();
    assert!(!restore(item,None));
    assert!(restore(recover::pending().pop().unwrap(),Some(caps.clone())));
    assert!(!restore(recover::pending().pop().unwrap(),None));
    begin("new");
    first_audio("new", 480, 48000);
    assert_eq!(DRAFTS.save(&id, |_| Ok::<Option<()>,()>(None)),Some(Ok(None)));
    assert!(needs_confirmation());
    let dest=root.0.join("restored.mp3");
    assert_eq!(DRAFTS.save(&id,|d|d.save_confirmed(&dest).map(Some)),Some(Ok(Some(()))));
    assert!(!needs_confirmation() && recover::pending().is_empty());
    assert_eq!(hash, crate::audio::file_sha256(&dest).unwrap());
    assert_eq!(fs::read_to_string(dest.with_extension("srt")).unwrap(),caps);
    clear();
    fs::remove_file(dest.with_extension("srt")).unwrap();
    fs::remove_file(dest).unwrap();
    fs::remove_dir(root.0.join("live-unsaved-v1")).unwrap();
    println!("Unclean exit: mismatched owner rejected, re-opened once, cancelled, saved original MP3 and SRT.");
}

#[test]
#[ignore = "requires the pinned media encoder, no live capture"]
fn recover_missing_sidecar_only() {
    let tool = PathBuf::from(std::env::var_os("OPENCC_TEST_ENCODER").unwrap());
    let root = Scratch::create().unwrap();
    let mut sink = Sink::new(&tool, false).unwrap();
    let samples = (0..48000).map(|i| (i as f32 * 0.06).sin() * 0.21).collect::<Vec<_>>();
    sink.push(&samples, 48000, 1).unwrap();
    let mut transcript = Transcript::default();
    transcript.finish(&json!({"raw_frames":48000,"text":"test","model_frames":16000}));
    let mut draft = sink.seal("sidecar", &root.0, "en", &root.0, "test", &transcript).unwrap().unwrap();
    let audio = root.0.join("meeting.mp3");
    let sub = audio.with_extension("srt");
    draft.save_with_retry(&audio, |d| d.try_timing(|_| Err(()))).unwrap();
    assert!(draft.missing_sidecar.is_some() && !sub.exists());
    let before = fs::metadata(&audio).unwrap().modified().unwrap();
    fs::write(&sub, b"prior").unwrap();
    assert_eq!(draft.finish_sidecar(|_|panic!("occupied")),Err("save"));
    assert_eq!(fs::read(&sub).unwrap(), b"prior");
    fs::remove_file(&sub).unwrap();
    let original = root.0.join("original");
    fs::rename(&audio, &original).unwrap();
    fs::copy(&original, &audio).unwrap();
    assert_eq!(draft.finish_sidecar(|_|panic!("replaced")),Err("save"));
    fs::rename(&original, &audio).unwrap();
    assert_eq!(draft.finish_sidecar(|d|d.try_timing(|_|Err(()))),Err("timing"));
    assert_eq!(draft.finish_sidecar(|d|d.try_timing(|req| {
        let mut result = req.clone();
        result["segments"] = json!([{"startFrame":0,"endFrame":16000,"text":"test"}]);
        Ok(result)
    })).unwrap(),audio);
    assert_eq!(crate::audio::file_sha256(&audio).unwrap(),draft.hash);
    assert_eq!(fs::metadata(&audio).unwrap().modified().unwrap(),before);
    assert!(fs::read_to_string(&sub).unwrap().contains("00:00:00,000 --> 00:00:01,000"));
    assert!(draft.missing_sidecar.is_none());
    fs::remove_file(&audio).unwrap();
    fs::remove_file(&sub).unwrap();
}

#[test]
#[ignore = "requires the pinned media encoder, no live capture"]
fn save_with_failure_during_picker_retains_the_pair() {
    let tool = PathBuf::from(std::env::var_os("OPENCC_TEST_ENCODER").unwrap());
    let root = Scratch::create().unwrap();
    let mut sink = Sink::new(&tool, false).unwrap();
    let samples = (0..48000).map(|i| (i as f32 * 0.06).sin() * 0.21).collect::<Vec<_>>();
    assert_eq!(sink.push(&samples, 48000, 1).unwrap(), 48000);
    let mut transcript = Transcript::default();
    transcript.finish(&json!({"raw_frames":48000,"text":"test","model_frames":16000}));
    let mut draft = sink.seal("picker", &root.0, "en", &root.0, "test", &transcript)
        .unwrap().unwrap();
    let audio = root.0.join("meeting.mp3");
    let sub = audio.with_extension("srt");
    let job = draft.schedule_timing().unwrap();
    draft.poll_timing_before_picker();
    assert!(draft.background.is_some());
    fs::write(&sub, b"existing").unwrap();
    assert_eq!(draft.save_confirmed(&audio), Err("recording_name_taken"));
    assert!(draft.background.is_some() && !audio.exists());
    assert_eq!(fs::read(&sub).unwrap(), b"existing");
    fs::remove_file(&sub).unwrap();
    // Complete the job after opening the dialog but before confirming.
    assert!(!job.run_with(|_| Err(())));
    assert_eq!(draft.save_confirmed(&audio), Err("timing"));
    assert!(draft.background.is_none() && draft.timing.is_some());
    assert!(!audio.exists() && !sub.exists());
    assert_eq!(crate::audio::file_sha256(&draft.scratch.audio()).unwrap(), draft.hash);
    // A cancelled retry cannot replace the pending transcript.
    draft.poll_timing_before_picker();
    assert!(draft.timing.is_some());
    fs::write(&sub, b"old captions").unwrap();
    assert!(draft.save(&audio).is_err());
    assert!(!audio.exists());
    assert_eq!(fs::read(&sub).unwrap(), b"old captions");
    fs::remove_file(&sub).unwrap();
    draft.try_timing(|request| {
        let mut result = request.clone();
        result["segments"] = json!([{"startFrame":0,"endFrame":16000,"text":"test"}]);
        Ok(result)
    });
    draft.save_confirmed(&audio).unwrap();
    assert_eq!(crate::audio::file_sha256(&audio).unwrap(), draft.hash);
    assert!(fs::read_to_string(&sub).unwrap().contains("00:00:00,000 --> 00:00:01,000"));
    fs::remove_file(&audio).unwrap();
    fs::remove_file(&sub).unwrap();
}

// Exercise Save while the CPU-heavy alignment is deliberately still blocked.
#[test]
#[ignore = "requires the pinned media encoder, no live capture"]
fn background_timing_does_not_block_picker_or_duplicate_work() {
    let tool = PathBuf::from(std::env::var_os("OPENCC_TEST_ENCODER").unwrap());
    let root = Scratch::create().unwrap();
    let mut sink = Sink::new(&tool, false).unwrap();
    let samples = (0..48000).map(|i| (i as f32*0.06).sin()*0.21).collect::<Vec<_>>();
    assert_eq!(sink.push(&samples,48000,1).unwrap(),48000);
    let mut transcript = Transcript::default();
    transcript.finish(&json!({"raw_frames":48000,"text":"test","model_frames":16000}));
    let started = Instant::now();
    let mut draft = sink.seal("background",&root.0,"en",&root.0,"test",&transcript).unwrap().unwrap();
    let hash=draft.hash.clone();
    let job=draft.schedule_timing().unwrap();
    assert!(draft.schedule_timing().is_none());
    let store=Arc::new(recording_drafts::Drafts::new());
    store.begin("background");
    assert!(store.complete("background",draft,false));
    let (busy,waiting)=mpsc::channel();
    let (resume,paused)=mpsc::channel();
    let worker=std::thread::spawn(move || job.run_with(|req| {
        assert_eq!(req["session"],"background");
        assert_eq!(req["frames"],16000);
        busy.send(()).unwrap();
        paused.recv_timeout(Duration::from_secs(4)).unwrap();
        let mut aligned=req.clone();
        aligned["segments"]=json!([{"startFrame":0,"endFrame":16000,"text":"test"}]);
        Ok(aligned)
    }));
    let picker_ms=started.elapsed().as_millis();
    waiting.recv_timeout(Duration::from_secs(6)).unwrap();
    assert_eq!(store.save("background",|_: &mut Draft| Ok::<Option<()>,()>(None)),Some(Ok(None)));
    assert!(store.needs_confirmation());
    let path=root.0.join("timed.mp3");
    let output=path.clone();
    let owner=store.clone();
    let (opened,confirmed)=mpsc::channel();
    let writer=std::thread::spawn(move || owner.save("background",|item| {
        opened.send(()).unwrap();
        item.receive_timing()?;
        assert!(item.timing.is_none() && item.srt.is_some());
        item.save(&output).map(Some)
    }));
    confirmed.recv_timeout(Duration::from_secs(2)).unwrap();
    assert!(!path.exists() && !path.with_extension("srt").exists());
    assert!(store.needs_confirmation());
    resume.send(()).unwrap();
    assert!(worker.join().unwrap());
    assert_eq!(writer.join().unwrap(),Some(Ok(Some(()))));
    assert_eq!(crate::audio::file_sha256(&path).unwrap(),hash);
    assert!(fs::read_to_string(path.with_extension("srt")).unwrap().contains("00:00:00,000 --> 00:00:01,000"));
    assert!(!store.needs_confirmation());
    fs::remove_file(&path).unwrap();
    fs::remove_file(path.with_extension("srt")).unwrap();
    println!("draft eligible in {picker_ms} ms, picker cancelled and reopened during alignment; one pair, unchanged MP3");
}

#[test]
#[ignore = "requires the existing local encoder, no audio device"]
fn waiting_for_meeting_sound_preserves_previous_draft() {
    let tool = PathBuf::from(std::env::var_os("OPENCC_TEST_ENCODER").unwrap());
    let store = recording_drafts::Drafts::new();
    store.begin("previous");
    assert!(store.complete("previous", 1u8, false));
    let mut sink = Sink::new(&tool, true).unwrap();
    let mut discarded = 0;
    store.begin("waiting");
    for _ in 0..1000 {
        let n = sink.push(&[1.0 / 32768.0;480], 48000, 1).unwrap();
        assert_eq!(n, 0);
        store.first_audio("waiting", n, 48000, |_| discarded += 1);
    }
    assert_eq!(discarded, 0);
    assert!(store.needs_confirmation());
    assert!(sink.encoder.is_none() && !sink.scratch.audio().exists());
    assert_eq!(sink.pre.len(), 24000);
    let recorded = sink.push(&[0.10;480],48000,1).unwrap();
    assert_eq!(recorded, 24480);
    store.first_audio("waiting",recorded,48000,|_| discarded+=1);
    assert_eq!(discarded,1);
    let paused = sink.push(&[0.0;480],48000,1).unwrap();
    assert_eq!(paused,24960);
    store.first_audio("waiting",paused,48000,|_| discarded+=1);
    assert_eq!(discarded,1);
    println!("prior draft retained until first sound; no MP3 during dither; preserved pause");
}
