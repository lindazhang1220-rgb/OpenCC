//! Only the current unsaved take is replaceable. No directory scans, path
//! deletion of media, or renderer-supplied save/delete targets.
use super::*;
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::sync::{mpsc, Arc};
use uuid::Uuid;
use crate::recording_recovery::{Pending, Record, Ticket};

pub(crate) struct SessionFolder(pub PathBuf);
impl SessionFolder {
    pub fn create(parent: &Path, id: Uuid) -> Result<Self, String> {
        let path = parent.join(format!(".opencc-live-{id}"));
        std::fs::create_dir(&path).map_err(|_| "live_recording_folder_unwritable")?;
        Ok(Self(path))
    }
}
impl Drop for SessionFolder {
    fn drop(&mut self) {
        // Startup failure or no samples. Never remove a nonempty directory.
        let _ = std::fs::remove_dir(&self.0);
    }
}

// Only an immutable, fully drained transcript may be kept for recovery.
// This never crosses the WebView boundary and never includes preview text.
struct PendingTiming {
    event: Value,
    language: String,
    commits: Vec<(usize, u64)>,
    decoder: PathBuf,
}

// The capture thread finishes alignment after publishing the sealed take.
// Keep its file identity alive while the dialog is open or the draft retires.
pub(crate) struct TimingJob {
    pub(crate) prefix: Option<recording_timing::prefix::Prefix>,
    file: File,
    pending: Arc<PendingTiming>,
    pub(crate) owner: std::sync::Weak<()>,
    ticket: std::sync::Weak<Ticket>,
    tx: mpsc::Sender<Result<Prepared, ()>>,
}

impl TimingJob {
    pub fn run(self, tool: &crate::worker::RecordingTool,
               align: impl FnOnce(&Value) -> Result<Value, ()>, on_failure: impl FnOnce()) -> bool {
        let Self { file, pending, tx, ticket, owner, prefix } = self;
        if owner.strong_count() == 0 { return false; }
        let result = super::mp3::prepare_owned(&file, &pending.event, &pending.language,
                                                &pending.commits, tool, prefix.as_ref(), align);
        // Release the extra handle before allowing the original to be moved.
        drop(file);
        if let (Ok(prepared), Some(ticket)) = (&result, ticket.upgrade()) {
            ticket.captions(&prepared.srt);
        }
        let success = result.is_ok();
        if !success { on_failure(); }
        tx.send(result).is_ok() && success
    }
}

pub(crate) struct Draft {
    session: Uuid,
    // Keep the exact audio handle, not just the file name. No second copy of
    // a long recording, and no SRT on disk until the user chooses Save.
    file: Option<File>,
    owner: Arc<()>,
    ticket: Option<Arc<Ticket>>,
    path: PathBuf,
    destination: PathBuf,
    parent_id: String,
    subtitles: Option<Prepared>,
    pending: Option<Arc<PendingTiming>>,
    background: Option<mpsc::Receiver<Result<Prepared, ()>>>,
    // A repeated Save must never export a replacement at the same path.
    published: Option<(String, u64, std::time::SystemTime)>,
    missing_sidecar: Option<[u8; 32]>,
}

fn audio_digest(file: &File) -> Result<[u8; 32], ()> {
    use sha2::{Digest, Sha256};
    let mut input = file.try_clone().map_err(|_| ())?;
    input.rewind().map_err(|_| ())?;
    let mut hash = Sha256::new();
    std::io::copy(&mut input, &mut hash).map_err(|_| ())?;
    Ok(hash.finalize().into())
}

fn folder_id(path: &Path) -> Result<String, ()> {
    let dir = std::fs::OpenOptions::new()
        .access_mode(FILE_READ_ATTRIBUTES)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
        .open(path)
        .map_err(|_| ())?;
    identity(&dir)
}

impl Draft {
    pub fn new(
        session: Uuid,
        folder: &SessionFolder,
        wav: &Path,
        owner: &str,
        subtitles: Option<Prepared>,
    ) -> Result<Self, ()> {
        if wav.parent() != Some(folder.0.as_path())
            || wav.extension().is_none_or(|e| e != "mp3" && e != "wav")
            || folder
                .0
                .file_name()
                .is_none_or(|s| s != std::ffi::OsStr::new(&format!(".opencc-live-{session}")))
        {
            return Err(());
        }
        let parent = folder.0.parent().ok_or(())?;
        let file = std::fs::OpenOptions::new()
            .access_mode(GENERIC_READ | DELETE)
            .share_mode(FILE_SHARE_READ)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(wav)
            .map_err(|_| ())?;
        let meta = file.metadata().map_err(|_| ())?;
        if !meta.is_file()
            || meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
            || identity(&file)? != owner
            || subtitles.as_ref().is_some_and(|task| {
                task.path != wav
                    || task.owner != owner
                    || task.length != meta.len()
                    || meta.modified().ok() != Some(task.modified)
            })
        {
            return Err(());
        }
        Ok(Self {
            session,
            file: Some(file),
            ticket: None, owner: Arc::new(()),
            path: wav.to_owned(),
            destination: parent.join(wav.file_name().ok_or(())?),
            parent_id: folder_id(parent)?,
            subtitles,
            pending: None,
            background: None,
            published: None,
            missing_sidecar: None,
        })
    }

    fn receipt(&self, frames: u64, rate: u64) -> Option<Record> {
        Record::sealed(&self.session.to_string(), &self.path, self.destination.parent()?,
                       identity(self.file.as_ref()?).ok()?, frames, rate)
    }

    pub fn remember(&mut self, frames: u64, rate: u64, capture: Option<crate::recording_recovery::CaptureLease>) {
        self.ticket = Ticket::seal(self.receipt(frames, rate), capture);
    }

    pub fn recover(item: Pending, captions: Option<String>) -> Option<Self> {
        let r = &item.record;
        let session = Uuid::parse_str(&r.id).ok()?;
        let folder = r.directory.join(format!(".opencc-live-{session}"));
        if r.audio.parent()? != folder || !r.audio.file_name()?.to_str()?.starts_with("OpenCC Live ")
            || r.audio.file_name()?.to_str()?.contains(':') { return None; }
        let stage = SessionFolder(folder);
        let mut d = Self::new(session, &stage, &r.audio, &r.owner, None).ok()?;
        let meta = d.file.as_ref()?.metadata().ok()?;
        if meta.len() != r.bytes || meta.modified().ok()? != r.modified { return None; }
        d.subtitles = captions.map(|srt| Prepared {
            path: r.audio.clone(), owner: r.owner.clone(), length: r.bytes, modified: r.modified, srt,
        });
        d.ticket = Some(item.claim());
        Some(d)
    }

    pub fn retain_timing(&mut self, event: &Value, language: &str, commits: &[(usize, u64)],
                         decoder: &Path) -> bool {
        if self.subtitles.is_some() || !can_align(event, commits) ||
            event["session"].as_str() != Some(self.session.to_string().as_str()) ||
            event["recordingPath"].as_str().map(Path::new) != Some(self.path.as_path()) ||
            event["text"].as_str().is_none_or(|text| text.trim().is_empty() ||
                commits.last().map(|c| c.0) != Some(text.len())) {
            return false;
        }
        self.pending = Some(Arc::new(PendingTiming {
            event: event.clone(), language: language.into(), commits: commits.to_vec(),
            decoder: decoder.to_owned(),
        }));
        true
    }

    pub fn schedule_timing(&mut self) -> Option<TimingJob> {
        if self.background.is_some() || self.subtitles.is_some() { return None; }
        let pending = self.pending.clone()?;
        let file = self.file.as_ref()?.try_clone().ok()?;
        let (tx, rx) = mpsc::channel();
        self.background = Some(rx);
        let ticket = self.ticket.as_ref().map(Arc::downgrade).unwrap_or_default();
        Some(TimingJob { file, pending, tx, ticket, owner: Arc::downgrade(&self.owner), prefix: None })
    }

    fn attach(&mut self, prepared: Prepared) {
        self.subtitles = Some(prepared);
        self.pending = None;
    }

    pub fn has_missing_sidecar(&self) -> bool {
        self.missing_sidecar.is_some()
    }

    pub fn choose_and_save(&mut self, choose: impl FnOnce(&Path, bool) -> Result<Option<PathBuf>, ()>,
                           align: impl FnOnce(&Value) -> Result<Value, ()>)
        -> Result<Option<Value>, &'static str> {
        if let Some(digest) = self.missing_sidecar {
            self.finish_sidecar(digest, align)?;
            return Ok(Some(json!({"path":self.path,"hasTimedText":true})));
        }
        // Check without waiting. An already failed take is retryable, but
        // the user can still dismiss the dialog without running the aligner.
        if let Some(rx) = self.background.take() {
            match rx.try_recv() {
                Ok(Ok(prepared)) => self.attach(prepared),
                Err(mpsc::TryRecvError::Empty) => self.background = Some(rx),
                Ok(Err(())) | Err(mpsc::TryRecvError::Disconnected) => {}
            }
        }
        let (name, paired) = self.suggestion();
        // The pending path either writes both files or reports a timing
        // error without publishing audio. Only a known failed retry can
        // fall back to the audio-only filter.
        let Some(path) = choose(name, paired || self.background.is_some())
            .map_err(|_| "save")? else { return Ok(None) };
        crate::streaming_profile::recording_drafts::check_new_take_path(&path)?;
        if let Some(rx) = self.background.take() {
            // Do not retry a failed in-flight job under the same click.
            self.attach(rx.recv().map_err(|_| "timing")?.map_err(|_| "timing")?);
        } else {
            // A second failure preserves the existing audio-only recovery.
            let _ = self.retry_timing(align);
        }
        self.save_as(&path).map_err(|_| "save")?;
        Ok(Some(json!({"path":path,"hasTimedText":self.subtitles.is_some(),
            "subtitlePending":self.missing_sidecar.is_some()})))
    }

    fn finish_sidecar(&mut self, digest: [u8; 32], align: impl FnOnce(&Value) -> Result<Value, ()>)
        -> Result<(), &'static str> {
        let target = self.path.with_extension("srt");
        if target.try_exists().map_err(|_| "save")? { return Err("save"); }
        // Hold a non-writable, non-deletable handle until the SRT has been
        // published. A copy to a different volume has a new file identity.
        let audio = crate::worker::read_guard(&self.path).map_err(|_| "save")?;
        let stamp = self.published.as_ref().ok_or("save")?;
        let meta = audio.metadata().map_err(|_| "save")?;
        if identity(&audio).map_err(|_| "save")? != stamp.0 || meta.len() != stamp.1 ||
            meta.modified().ok() != Some(stamp.2) || audio_digest(&audio).ok() != Some(digest) {
            return Err("save");
        }
        if self.subtitles.is_none() {
            let pending = self.pending.as_ref().ok_or("timing")?;
            let tool = crate::worker::RecordingTool::checked(pending.decoder.clone()).map_err(|_| "timing")?;
            let mut event = pending.event.clone();
            event["recordingIdentity"] = json!(stamp.0);
            event["recordingPath"] = json!(self.path);
            let result = super::mp3::prepare_owned(&audio, &event, &pending.language,
                &pending.commits, &tool, None, align).map_err(|_| "timing")?;
            self.attach(result);
        }
        let text = &self.subtitles.as_ref().ok_or("timing")?.srt;
        publish(&audio, &target, text.as_bytes()).map_err(|_| "save")?;
        self.missing_sidecar = None;
        Ok(())
    }

    pub fn retry_timing(&mut self, align: impl FnOnce(&Value) -> Result<Value, ()>) -> Result<(), ()> {
        if self.background.is_some() { return Err(()); }
        let Some(pending) = self.pending.as_ref() else { return Ok(()) };
        let file = self.file.as_ref().ok_or(())?;
        let tool = crate::worker::RecordingTool::checked(pending.decoder.clone()).map_err(|_| ())?;
        let prepared = super::mp3::prepare_owned(file, &pending.event, &pending.language,
            &pending.commits, &tool, None, align)?;
        self.attach(prepared);
        Ok(())
    }

    pub fn session(&self) -> Uuid {
        self.session
    }
    pub fn suggestion(&self) -> (&Path, bool) {
        (&self.destination, self.subtitles.is_some())
    }
    pub fn save_as(&mut self, dest: &Path) -> Result<(), ()> {
        if self.background.is_some() || !dest.is_absolute()
            || !dest.extension().is_some_and(|ext| {
                self.path
                    .extension()
                    .is_some_and(|s| ext.eq_ignore_ascii_case(s))
            })
            || dest
                .file_name()
                .is_none_or(|s| s.to_string_lossy().contains(':'))
            || dest.try_exists().map_err(|_| ())?
            || dest.with_extension("srt").try_exists().map_err(|_| ())?
        {
            return Err(());
        }
        if self.file.is_some() && folder_id(self.destination.parent().ok_or(())?)? != self.parent_id
        {
            return Err(());
        }
        let reopened;
        let wav = if let Some(file) = self.file.as_ref() {
            file
        } else {
            reopened = crate::worker::read_guard(&self.path).map_err(|_| ())?;
            let m = reopened.metadata().map_err(|_| ())?;
            if self.published.as_ref()
                != Some(&(identity(&reopened)?, m.len(), m.modified().map_err(|_| ())?))
            {
                return Err(());
            }
            &reopened
        };
        let span = self.ticket.as_ref().and_then(|t| t.span());
        let length = match span {
            Some(range) => range.len,
            None => wav.metadata().map_err(|_| ())?.len(),
        };
        let digest = if self.pending.is_some() && self.subtitles.is_none() {
            Some(audio_digest(wav)?)
        } else { None };
        let paired = |handle: &File| {
            if let Some(sub) = &self.subtitles {
                publish(handle, &dest.with_extension("srt"), sub.srt.as_bytes())?;
            }
            Ok(())
        };
        // Prefer a single rename for a long recording on the same volume.
        // On failure restore only this handle. Never remove a pre-existing file.
        let stamp = if span.is_none() && self.file.is_some() && rename_new(wav, dest).is_ok() {
            let stamp = (
                identity(wav)?,
                length,
                wav.metadata().and_then(|m| m.modified()).map_err(|_| ())?,
            );
            if paired(wav).is_err() {
                if rename_new(wav, &self.path).is_err() {
                    self.path = dest.to_owned();
                    self.file.take();
                    self.published = Some(stamp);
                }
                return Err(());
            }
            stamp
        } else {
            let mut src = wav.try_clone().map_err(|_| ())?;
            src.seek(SeekFrom::Start(span.map_or(0, |s| s.start))).map_err(|_| ())?;
            let mut output_id = None;
            protected_output(wav, dest, |file| {
                if std::io::copy(&mut src.take(length), file).map_err(|_| ())? != length {
                    return Err(());
                }
                file.sync_all().map_err(|_| ())?;
                output_id = Some(identity(file)?);
                rename_new(file, dest)?;
                paired(wav)
            })?;
            let file = crate::worker::read_guard(dest).map_err(|_| ())?;
            let stamp = (
                output_id.ok_or(())?,
                length,
                file.metadata().and_then(|m| m.modified()).map_err(|_| ())?,
            );
            if identity(&file)? != stamp.0 {
                return Err(());
            }
            if self.file.is_some() {
                let disposition = FILE_DISPOSITION_INFO { DeleteFile: true };
                unsafe {
                    SetFileInformationByHandle(
                        wav.as_raw_handle(),
                        FileDispositionInfo,
                        (&disposition as *const FILE_DISPOSITION_INFO).cast(),
                        size_of::<FILE_DISPOSITION_INFO>() as u32,
                    );
                }
            }
            stamp
        };
        if self.file.take().is_some() {
            if let Some(dir) = self.path.parent() {
                let _ = std::fs::remove_dir(dir);
            }
        }
        self.ticket = None;
        self.published = Some(stamp);
        self.path = dest.to_owned();
        self.destination = dest.to_owned();
        self.missing_sidecar = digest;
        Ok(())
    }

    pub fn discard(&mut self) {
        let _ = self.discard_for_close();
    }

    pub fn discard_for_close(&mut self) -> bool {
        // Only forget the outstanding subtitle request. The published
        // recording no longer belongs to the temporary-file store.
        if self.missing_sidecar.is_some() && self.file.is_none() { return true; }
        let Some(file) = self.file.as_ref() else {
            return false;
        };
        let disposition = FILE_DISPOSITION_INFO { DeleteFile: true };
        if unsafe {
            SetFileInformationByHandle(
                file.as_raw_handle(),
                FileDispositionInfo,
                (&disposition as *const FILE_DISPOSITION_INFO).cast(),
                size_of::<FILE_DISPOSITION_INFO>() as u32,
            )
        } == 0
        {
            return false;
        }
        self.ticket = None;
        drop(self.file.take());
        if let Some(stage) = self.path.parent() {
            let _ = std::fs::remove_dir(stage);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn take(root: &Path, paired: bool) -> Draft {
        let id = Uuid::new_v4();
        let folder = SessionFolder::create(root, id).unwrap();
        let path = folder.0.join("OpenCC Live 2026-12-12 143000.wav");
        std::fs::write(&path, b"closed audio fixture").unwrap();
        let f = File::open(&path).unwrap();
        let owner = identity(&f).unwrap();
        let m = f.metadata().unwrap();
        drop(f);
        let subs = paired.then(|| Prepared {
            path: path.clone(),
            owner: owner.clone(),
            length: m.len(),
            modified: m.modified().unwrap(),
            srt: "1\r\n00:00:00,100 --> 00:00:02,000\r\nOne.\r\n\r\n".into(),
        });
        Draft::new(id, &folder, &path, &owner, subs).unwrap()
    }

    #[test]
    #[ignore = "requires isolated MP3 and SRT fixtures"]
    fn interrupted_active_mp3_reopens_without_captions() {
        use crate::recording_recovery as recover;
        let fixture = PathBuf::from(std::env::var_os("OPENCC_TEST_PAIR").unwrap());
        let decoder = PathBuf::from(std::env::var_os("OPENCC_TEST_ENCODER").unwrap());
        if let Some(root) = std::env::var_os("OPENCC_TEST_ACTIVE").map(PathBuf::from) {
            recover::initialize(root.clone());
            let id = Uuid::new_v4();
            let folder = SessionFolder::create(&root, id).unwrap();
            let path = folder.0.join(format!(".opencc-live-{id}.mp3.part"));
            let mut file = std::fs::OpenOptions::new().write(true).read(true).create_new(true)
                .share_mode(0).open(&path).unwrap();
            let bytes = std::fs::read(&fixture).unwrap();
            // Stop mid-meeting at an actual MPEG frame boundary.
            let mut cut = 0;
            while cut < bytes.len()/2 {
                assert_eq!(&bytes[cut..cut+2], &[0xff,0xfb]);
                cut += 417 + usize::from((bytes[cut+2] >> 1) & 1);
            }
            file.write_all(&bytes[..cut+127]).unwrap();
            file.sync_all().unwrap();
            let _lease = recover::track_capture(&id.to_string(), &folder.0, &root, &decoder).unwrap();
            assert!(recover::pending().is_empty());
            std::process::exit(74);
        }
        let root = std::env::temp_dir().join(Uuid::new_v4().to_string());
        std::fs::create_dir(&root).unwrap();
        recover::initialize(root.clone());
        let status=std::process::Command::new(std::env::current_exe().unwrap())
            .args(["interrupted_active_mp3_reopens_without_captions","--ignored","--test-threads=1"])
            .env("OPENCC_TEST_ACTIVE",&root).status().unwrap();
        assert_eq!(status.code(),Some(74));
        let item = recover::pending().pop().unwrap();
        assert!(item.interrupted() && item.captions().is_none());
        let count=item.record.frames;
        assert!(count>16000 && count<16*16000);
        let id=item.record.id.clone();
        let audio=item.record.audio.clone();
        // The original identity survives a second restart after a rename.
        let again=recover::pending().pop().unwrap();
        assert_eq!(again.record.id,id);
        assert_eq!(again.record.frames,count);
        let dest=root.join("recovered.mp3");
        let mut draft=Draft::recover(again,None).unwrap();
        assert!(draft.choose_and_save(|_,pair| {assert!(!pair);Ok(None)}, |_|panic!()).unwrap().is_none());
        assert!(audio.exists());
        draft.save_as(&dest).unwrap();
        let recovered = std::fs::read(&dest).unwrap();
        let original = std::fs::read(fixture).unwrap();
        let mut end = 0;
        while end < original.len()/2 {
            end += 417 + usize::from((original[end+2] >> 1) & 1);
        }
        assert_eq!(recovered, &original[417..end]);
        assert_eq!(crate::recording_recovery::playable_frames(&decoder, File::open(&dest).unwrap(), None), Some(count));
        assert!(!dest.with_extension("srt").exists() && recover::pending().is_empty());
        std::fs::remove_file(dest).unwrap();
        std::fs::remove_dir(root.join("live-unsaved-v1")).unwrap();
        std::fs::remove_dir(root).unwrap();
        println!("Interrupted exclusive MP3: {count} decoded samples at 16000 Hz. Cancelled then saved once. No SRT.");
    }

    #[test]
    #[ignore = "requires an isolated MP3 fixture and the pinned decoder"]
    fn seal_failure_preserves_recording() {
        use crate::recording_recovery as recover;
        let fixture = PathBuf::from(std::env::var_os("OPENCC_TEST_PAIR").unwrap());
        let decoder = PathBuf::from(std::env::var_os("OPENCC_TEST_ENCODER").unwrap());
        if let Some(root) = std::env::var_os("OPENCC_TEST_SEAL_FAILURE").map(PathBuf::from) {
            recover::initialize(root.clone());
            let id = Uuid::new_v4();
            let dir = SessionFolder::create(&root, id).unwrap();
            let part = dir.0.join(format!(".opencc-live-{id}.mp3.part"));
            std::fs::copy(&fixture, &part).unwrap();
            let lease = recover::track_capture(&id.to_string(), &dir.0, &root, &decoder).unwrap();
            let audio = dir.0.join(format!("OpenCC Live {id}.mp3"));
            std::fs::rename(part, &audio).unwrap();
            let owner = identity(&File::open(&audio).unwrap()).unwrap();
            let mut draft = Draft::new(id, &dir, &audio, &owner, None).unwrap();
            let index = root.join("live-unsaved-v1");
            let block = index.join(format!("{id}.sealing"));
            std::fs::create_dir(&block).unwrap();
            draft.remember(423947, 16000, Some(lease));
            assert!(draft.ticket.is_some() && block.is_dir());
            std::fs::remove_dir(block).unwrap();
            assert!(!index.join(format!("{id}.json")).exists());
            assert!(index.join(format!("{id}.active")).is_file());
            assert!(recover::pending().is_empty());
            std::process::exit(75);
        }
        let root = std::env::temp_dir().join(Uuid::new_v4().to_string());
        std::fs::create_dir(&root).unwrap();
        recover::initialize(root.clone());
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["seal_failure_preserves_recording","--ignored","--test-threads=1"])
            .env("OPENCC_TEST_SEAL_FAILURE",&root).status().unwrap();
        assert_eq!(status.code(),Some(75));
        let mut rows = recover::pending();
        assert_eq!(rows.len(),1);
        let item = rows.pop().unwrap();
        assert!(item.interrupted() && item.captions().is_none());
        let frames = item.record.frames;
        let mut draft = Draft::recover(item,None).unwrap();
        let dest = root.join("restored.mp3");
        draft.save_as(&dest).unwrap();
        assert_eq!(recover::playable_frames(&decoder, File::open(&dest).unwrap(), None), Some(frames));
        assert!(!dest.with_extension("srt").exists() && recover::pending().is_empty());
        drop(draft);
        std::fs::remove_file(dest).unwrap();
        std::fs::remove_dir(root.join("live-unsaved-v1")).unwrap();
        std::fs::remove_dir(root).unwrap();
        println!("Seal failure after file rename: recovered one playable MP3 ({frames} samples at 16 kHz), no invented SRT.");
    }

    #[test]
    #[ignore = "requires isolated MP3 and SRT fixtures"]
    fn interrupted_sealed_take_reopens_by_identity() {
        use crate::recording_recovery as recover;
        let fixture = PathBuf::from(std::env::var_os("OPENCC_TEST_PAIR").unwrap());
        let root = std::env::var_os("OPENCC_TEST_REOPEN").map(PathBuf::from);
        if let Some(root) = root {
            recover::initialize(root.clone());
            let id = Uuid::new_v4();
            let folder = SessionFolder::create(&root, id).unwrap();
            let audio = folder.0.join("OpenCC Live 2026-12-13 120000.mp3");
            std::fs::copy(&fixture, &audio).unwrap();
            let owner = identity(&File::open(&audio).unwrap()).unwrap();
            let mut draft = Draft::new(id, &folder, &audio, &owner, None).unwrap();
            draft.remember(423947, 16000, None);
            draft.ticket.as_ref().unwrap().captions(&std::fs::read_to_string(fixture.with_extension("srt")).unwrap());
            // Exit without running the owner's Drop. The next process only has the private receipt.
            std::process::exit(73);
        }
        let root = std::env::temp_dir().join(Uuid::new_v4().to_string());
        std::fs::create_dir(&root).unwrap();
        recover::initialize(root.clone());
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["interrupted_sealed_take_reopens_by_identity","--ignored","--test-threads=1"])
            .env("OPENCC_TEST_REOPEN",&root).status().unwrap();
        assert_eq!(status.code(), Some(73));
        let mut rows = recover::pending();
        assert_eq!(rows.len(), 1);
        let mut item = rows.pop().unwrap();
        let id = item.record.id.clone();
        let caps = item.captions().unwrap();
        let original = item.record.id.clone();
        item.record.id = Uuid::new_v4().to_string();
        assert!(item.captions().is_none());
        item.record.id = original;
        item.record.owner = "different".into();
        assert!(Draft::recover(item,None).is_none());
        let store = crate::streaming_profile::recording_drafts::Drafts::<Draft>::new();
        let item = recover::pending().pop().unwrap();
        assert!(store.restore(&id, || Draft::recover(item,Some(caps))));
        assert!(!store.restore(&id, || panic!("duplicate")));
        store.begin("other");
        store.first_audio("other",480,48000, |_| panic!("must retain recovered draft"));
        let dest = root.join("restored.mp3");
        assert_eq!(store.save(&id, |d| d.choose_and_save(|_,_| Ok(None), |_|panic!())),Some(Ok(None)));
        assert!(store.needs_confirmation());
        assert_eq!(store.save(&id, |d|d.save_as(&dest).map(Some)),Some(Ok(Some(()))));
        assert_eq!(std::fs::read(&dest).unwrap(),std::fs::read(&fixture).unwrap());
        assert_eq!(std::fs::read(dest.with_extension("srt")).unwrap(),std::fs::read(fixture.with_extension("srt")).unwrap());
        assert!(!store.needs_confirmation() && recover::pending().is_empty());
        std::fs::remove_file(dest.with_extension("srt")).unwrap();
        std::fs::remove_file(dest).unwrap();
        std::fs::remove_dir(root.join("live-unsaved-v1")).unwrap();
        std::fs::remove_dir(root).unwrap();
        println!("Unclean exit: mismatched owner rejected, re-opened once, cancelled, saved original MP3 and SRT.");
    }

    #[test]
    #[ignore = "requires pinned decoder, recorded MP3 and its prior timing receipt"]
    fn recover_missing_sidecar_only() {
        let dir = PathBuf::from(std::env::var_os("OPENCC_LIVE_MP3_FIXTURE").unwrap());
        let load = |file: &str| -> Value {
            serde_json::from_slice(&std::fs::read(dir.join(file)).unwrap()).unwrap()
        };
        let fixture = load("check.json");
        let times = load("timing.json");
        let id = Uuid::new_v4();
        let stage = SessionFolder::create(&dir, id).unwrap();
        let file = stage.0.join("OpenCC Live sample.mp3");
        let source = Path::new(fixture["encoded"].as_str().unwrap());
        std::fs::copy(source, &file).unwrap();
        let owner = identity(&File::open(&file).unwrap()).unwrap();
        let event = json!({"session":id,"recordingPath":file,"recordingIdentity":owner,"recordingIssue":"",
            "text":fixture["text"],"frames":fixture["frames"],"sampleRate":fixture["sampleRate"]});
        let mut draft = Draft::new(id, &stage, &file, &owner, None).unwrap();
        assert!(draft.retain_timing(&event, "en", &serde_json::from_value::<Vec<_>>(fixture["commits"].clone()).unwrap(),
            Path::new(fixture["mediaTool"].as_str().unwrap())));
        let dest = dir.join(format!("{id}.mp3"));
        let sub = dest.with_extension("srt");
        let store = crate::streaming_profile::recording_drafts::Drafts::new();
        let key = id.to_string();
        store.begin(&key);
        assert!(store.complete(&key, draft, true));
        let saved = store.save_recording(&key, |d| d.choose_and_save(|_,_|Ok(Some(dest.clone())), |_|Err(())));
        assert_eq!(saved.unwrap().unwrap().unwrap()["subtitlePending"],true);
        let before = std::fs::metadata(&dest).unwrap().modified().unwrap();
        assert!(store.needs_confirmation());
        store.begin("next");
        store.first_audio("next", 1, 48000, |_|panic!("missing subtitles lost"));
        let no_picker = |_: &Path, _: bool| -> Result<Option<PathBuf>, ()> { panic!("duplicate MP3") };
        let fail = || store.save_recording(&key, |d| d.choose_and_save(no_picker, |_|panic!("unsafe retry")));
        std::fs::write(&sub, "prior").unwrap();
        assert_eq!(fail(), Some(Err("save")));
        assert_eq!(std::fs::read_to_string(&sub).unwrap(), "prior");
        std::fs::remove_file(&sub).unwrap();
        let file = dest.with_extension("original");
        std::fs::rename(&dest, &file).unwrap();
        std::fs::copy(source, &dest).unwrap();
        assert_eq!(fail(), Some(Err("save")));
        std::fs::remove_file(&dest).unwrap();
        std::fs::rename(&file, &dest).unwrap();
        let result = store.save_recording(&key, |d| d.choose_and_save(no_picker, |req| {
            assert_eq!(req["frames"], times["frames"]);
            let mut result = req.clone();
            result["segments"] = times["segments"].clone();
            Ok(result)
        }));
        assert_eq!(result.unwrap().unwrap().unwrap()["hasTimedText"],true);
        assert!(!store.needs_confirmation());
        assert_eq!(std::fs::metadata(&dest).unwrap().modified().unwrap(),before);
        assert_eq!(std::fs::read(&dest).unwrap(),std::fs::read(source).unwrap());
        assert!(std::fs::read_to_string(&sub).unwrap().contains(" --> "));
        println!("paired={}",dest.display());
    }

    #[test]
    fn early_picker_advertises_pair_and_does_not_publish_a_partial_save() {
        let root = std::env::temp_dir().join(Uuid::new_v4().to_string());
        std::fs::create_dir(&root).unwrap();
        let mut draft = take(&root, true);
        let prepared = draft.subtitles.take().unwrap();
        let path = root.join("early.wav");
        let (tx, rx) = mpsc::channel();
        draft.background = Some(rx);
        let never_retry = |_: &Value| -> Result<Value, ()> { panic!("duplicate timing") };
        assert_eq!(draft.choose_and_save(|_, paired| {
            assert!(paired);
            Ok(None)
        }, never_retry), Ok(None));
        assert!(draft.background.is_some());
        let conflict = path.with_extension("srt");
        std::fs::write(&conflict, b"existing").unwrap();
        assert_eq!(draft.choose_and_save(|_, _| Ok(Some(path.clone())), never_retry),
                   Err("recording_name_taken"));
        assert!(draft.background.is_some() && !path.exists());
        assert_eq!(std::fs::read(&conflict).unwrap(), b"existing");
        std::fs::remove_file(&conflict).unwrap();
        assert_eq!(draft.choose_and_save(|_, paired| {
            assert!(paired);
            assert!(tx.send(Err(())).is_ok());
            Ok(Some(path.clone()))
        }, never_retry), Err("timing"));
        assert!(!path.exists() && !path.with_extension("srt").exists());
        assert!(draft.path.is_file());
        let (tx, rx) = mpsc::channel();
        draft.background = Some(rx);
        let result = draft.choose_and_save(|_, paired| {
            assert!(paired);
            assert!(tx.send(Ok(prepared)).is_ok());
            Ok(Some(path.clone()))
        }, never_retry).unwrap().unwrap();
        assert_eq!(result["hasTimedText"], true);
        assert!(path.is_file() && path.with_extension("srt").is_file());
        drop(draft);
        std::fs::remove_file(path.with_extension("srt")).unwrap();
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(root).unwrap();
    }

    #[test]
    fn only_new_audio_expires_an_unclaimed_take() {
        let root = std::env::temp_dir().join(Uuid::new_v4().to_string());
        std::fs::create_dir(&root).unwrap();
        let drafts = crate::streaming_profile::recording_drafts::Drafts::new();
        let first = take(&root, true);
        let temp = first.path.clone();
        let foreign = temp.with_extension("srt");
        std::fs::write(&foreign, b"unrelated").unwrap();
        let id = first.session.to_string();
        drafts.begin(&id);
        assert!(drafts.complete(&id, first, false));
        drafts.begin("preparation");
        drafts.first_audio("preparation", 0, 48_000, Draft::discard);
        drafts.first_audio("preparation", 48, 0, Draft::discard);
        drafts.begin("next");
        drafts.first_audio("preparation", 480, 48_000, Draft::discard);
        assert!(temp.is_file());
        drafts.first_audio("next", 480, 48_000, Draft::discard);
        assert!(!temp.exists());
        assert_eq!(std::fs::read(&foreign).unwrap(), b"unrelated");
        std::fs::remove_file(&foreign).unwrap();
        std::fs::remove_dir(foreign.parent().unwrap()).unwrap();

        let mut keep = take(&root, true);
        let path = root.join("选择.wav");
        keep.save_as(&path).unwrap();
        let second = root.join("Second.wav");
        let sidecar = second.with_extension("srt");
        std::fs::write(&sidecar, b"unrelated").unwrap();
        assert!(keep.save_as(&second).is_err());
        assert!(!second.exists());
        assert_eq!(std::fs::read(&sidecar).unwrap(), b"unrelated");
        std::fs::remove_file(&sidecar).unwrap();
        keep.save_as(&second).unwrap();
        assert!(keep.save_as(&second).is_err());
        assert_eq!(std::fs::read(&second).unwrap(), b"closed audio fixture");
        assert_eq!(
            std::fs::read(&sidecar).unwrap(),
            std::fs::read(path.with_extension("srt")).unwrap()
        );
        std::fs::remove_file(&second).unwrap();
        std::fs::remove_file(&sidecar).unwrap();
        assert_eq!(path.parent(), Some(root.as_path()));
        assert!(drafts.complete("next", keep, false));
        drafts.begin("ordinary");
        drafts.first_audio("ordinary", 480, 48_000, Draft::discard);
        assert_eq!(std::fs::read(&path).unwrap(), b"closed audio fixture");
        assert!(std::fs::read_to_string(path.with_extension("srt"))
            .unwrap()
            .contains("One."));
        let mut audio_only = take(&root, false);
        let other = root.join("Audio.wav");
        audio_only.save_as(&other).unwrap();
        assert_ne!(other, path);
        assert!(!other.with_extension("srt").exists());

        let mut protected = take(&root, true);
        let original = protected.path.clone();
        protected.parent_id = "different volume".into();
        let recovered = root.join("Recovered.wav");
        assert!(drafts.complete("ordinary", protected, false));
        assert_eq!(
            drafts.save("ordinary", |d| d.save_as(&recovered).map(Some)),
            Some(Err(()))
        );
        drafts.begin("interrupted");
        drafts.first_audio("interrupted", 480, 48_000, Draft::discard);
        let partial = take(&root, true);
        let partial_path = partial.path.clone();
        assert!(drafts.complete("interrupted", partial, true));
        use crate::streaming_profile::recording_drafts::undelivered;
        for outcome in [None, Some("inserted"), Some("cancelled")] {
            assert!(!undelivered(outcome, "hello"));
        }
        assert!(!undelivered(Some("not-inserted"), "   "));
        assert!(undelivered(Some("not-inserted"), "hello"));
        assert!(undelivered(Some("interrupted"), ""));
        drafts.begin("uncertain");
        drafts.first_audio("uncertain", 441, 44_100, Draft::discard);
        let missed = take(&root, true);
        let missed_path = missed.path.clone();
        assert!(drafts.complete(
            "uncertain",
            missed,
            undelivered(Some("delivery-unconfirmed"), "hello")
        ));
        assert_eq!(
            drafts.save("uncertain", |_| Ok::<Option<()>, ()>(None)),
            Some(Ok(None))
        );
        drafts.begin("third");
        drafts.first_audio("third", 480, 48_000, Draft::discard);
        assert!(missed_path.exists());
        assert!(original.exists() && partial_path.exists());
        let cancelled = drafts.save("ordinary", |_| Ok::<Option<()>, ()>(None));
        assert_eq!(cancelled, Some(Ok(None)));
        let current = take(&root, false);
        let latest = current.path.clone();
        assert!(drafts.complete("third", current, false));
        assert_eq!(
            drafts.save("ordinary", |d| {
                drafts.begin("during-picker");
                drafts.first_audio("during-picker", 480, 48_000, Draft::discard);
                assert!(drafts.save("ordinary", |_| Ok::<_, ()>(Some(()))).is_none());
                assert!(original.exists() && partial_path.exists() && !latest.exists());
                d.parent_id = folder_id(&root)?;
                d.save_as(&recovered).map(Some)
            }),
            Some(Ok(Some(())))
        );
        let partial_out = root.join("Partial.wav");
        assert_eq!(
            drafts.save("interrupted", |d| d.save_as(&partial_out).map(Some)),
            Some(Ok(Some(())))
        );
        let missed_out = root.join("Missed.wav");
        assert_eq!(
            drafts.save("uncertain", |d| d.save_as(&missed_out).map(Some)),
            Some(Ok(Some(())))
        );
        drafts.begin("last");
        drafts.first_audio("last", 480, 48_000, Draft::discard);
        assert!(drafts.save("ordinary", |_| Ok::<_, ()>(Some(()))).is_none());
        assert!(partial_out.is_file() && partial_out.with_extension("srt").is_file());
        assert!(!original.exists() && !partial_path.exists());
        println!("failed + interrupted: both pairs recovered by original session; stale audio ignored, concurrent save rejected");
        assert_ne!(recovered, other);
        assert!(recovered.with_extension("srt").exists());
        assert!(!missed_path.exists() && missed_out.is_file());
        for file in [&path, &recovered, &partial_out, &missed_out] {
            std::fs::remove_file(file.with_extension("srt")).unwrap();
        }
        for file in [path, other, recovered, partial_out, missed_out] {
            std::fs::remove_file(file).unwrap();
        }
        // A window close protects each unpublished take, including a picker
        // cancellation and a concurrent Save As. Only the named take can go.
        assert!(!drafts.needs_confirmation());
        let queued = take(&root, true);
        let path = queued.path.clone();
        drafts.begin("queued");
        assert!(drafts.complete("queued", queued, true));
        let later = take(&root, false);
        let later_path = later.path.clone();
        drafts.begin("later");
        assert!(drafts.complete("later", later, false));
        assert!(!drafts.discard_unsaved("queued", Draft::discard_for_close));
        assert_eq!(
            drafts.save("later", |_| {
                assert!(drafts.needs_confirmation());
                assert!(!drafts.discard_unsaved("later", Draft::discard_for_close));
                Ok::<Option<()>, ()>(None)
            }),
            Some(Ok(None))
        );
        assert!(later_path.exists() && drafts.needs_confirmation());
        assert!(drafts.discard_unsaved("later", Draft::discard_for_close));
        assert!(!later_path.exists() && path.exists() && drafts.needs_confirmation());
        let saved = root.join("Close.wav");
        assert_eq!(
            drafts.save("queued", |d| d.save_as(&saved).map(Some)),
            Some(Ok(Some(())))
        );
        assert!(!drafts.needs_confirmation());
        assert!(!drafts.discard_unsaved("queued", Draft::discard_for_close));
        assert!(saved.exists() && saved.with_extension("srt").exists());
        std::fs::remove_file(saved.with_extension("srt")).unwrap();
        std::fs::remove_file(saved).unwrap();
        println!("close: cancel preserved, pending write protected, discard scoped, saved pair untouched");
        std::fs::remove_dir(root).unwrap();
    }
}
