//! Bounded, speculative timing of committed speech during MP3 capture.
//! Stored timestamps only come from the ordinary acoustic aligner. Before
//! publication every reused PCM interval must match the sealed MP3 decode.
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{mpsc, Arc, Mutex},
    time::Duration,
};

const RATE: u64 = 16000;
const TARGET: u64 = 14 * RATE;
const MAX: u64 = 24 * RATE;
const LIMIT: usize = 256 * 1024;

struct Piece {
    bytes: usize,
    bound: u64,
    stop: u64,
    pcm: [u8; 32],
    segments: Vec<Value>,
}

#[derive(Default)]
pub(crate) struct Prefix {
    session: String,
    language: String,
    text: String,
    pieces: Vec<Piece>,
}

struct Work {
    text: String,
    commits: Vec<(usize, u64)>,
}

pub(crate) struct Rolling {
    send: mpsc::SyncSender<Work>,
    result: Arc<Mutex<Prefix>>,
    _owner: Arc<()>,
    next: u64,
}

impl Rolling {
    pub(crate) fn start(
        session: String,
        language: String,
        path: PathBuf,
        tool: PathBuf,
        align: impl Fn(&Value, &std::sync::Weak<()>) -> Result<Value, ()> + Send + 'static,
    ) -> Option<Self> {
        let (send, recv) = mpsc::sync_channel::<Work>(1);
        let result = Arc::new(Mutex::new(Prefix {
            session,
            language,
            ..Default::default()
        }));
        let cache = result.clone();
        let owner = Arc::new(());
        let token = Arc::downgrade(&owner);
        std::thread::Builder::new()
            .name("OpenCC audio timing".into())
            .spawn(move || {
                let mut stream = Mp3Index::default();
                let mut last = (0, 0);
                while let Ok(mut work) = recv.recv() {
                    if token.strong_count() == 0 {
                        break;
                    }
                    if let Ok(latest) = recv.try_recv() {
                        work = latest;
                    }
                    let Some((bytes, bound)) = work.cut(last) else {
                        continue;
                    };
                    let Ok((pcm, file)) = stream.read(&path, &tool, last.1, bound) else {
                        continue;
                    };
                    if token.strong_count() == 0 {
                        break;
                    }
                    let slice = match work.text.get(last.0..bytes) {
                        Some(t) => t,
                        None => break,
                    };
                    let Ok(prefix) = cache.lock() else { break };
                    let session = prefix.session.clone();
                    let language = prefix.language.clone();
                    drop(prefix);
                    let request =
                        match request(&session, &language, slice, &work.commits, last, bound) {
                            Some(r) => r,
                            None => break,
                        };
                    let Ok((rows, stop)) =
                        align_piece(&path, &file, pcm.as_slice(), request, last.1, |r| {
                            align(r, &token)
                        })
                    else {
                        break;
                    };
                    if token.strong_count() == 0 {
                        break;
                    }
                    let Ok(mut prefix) = cache.lock() else { break };
                    if !work.text.starts_with(&prefix.text) {
                        break;
                    }
                    prefix.text.push_str(slice);
                    prefix.pieces.push(Piece {
                        bytes,
                        bound,
                        stop,
                        pcm: Sha256::digest(&pcm).into(),
                        segments: rows,
                    });
                    last = (bytes, stop);
                }
            })
            .ok()?;
        Some(Self {
            send,
            result,
            _owner: owner,
            next: TARGET,
        })
    }

    // Never wait for I/O, inference or a previous snapshot on the capture thread.
    pub(crate) fn update(&mut self, text: &str, commits: &[(usize, u64)], offset: u64) {
        let Some(&(len, sample)) = commits.last() else {
            return;
        };
        let sample = sample.saturating_sub(offset);
        if len != text.len() || len > LIMIT || sample < self.next {
            return;
        }
        self.next = sample.saturating_add(2 * RATE);
        let _ = self.send.try_send(Work {
            text: text.to_owned(),
            commits: commits
                .iter()
                .map(|&(n, s)| (n, s.saturating_sub(offset)))
                .collect(),
        });
    }

    // Do not block Stop behind the last speculative alignment. An unfinished
    // piece is still part of the tail. Dropping the token cancels its runner.
    pub(crate) fn finish(self) -> Prefix {
        self.result
            .lock()
            .map(|mut x| std::mem::take(&mut *x))
            .unwrap_or_default()
    }

    #[cfg(test)]
    pub(crate) fn completed_bounds(&self) -> Vec<u64> {
        self.result.lock().unwrap().pieces.iter().map(|p| p.bound).collect()
    }

    #[cfg(test)]
    pub(crate) fn replay_cut(&self, text: &str, commits: &[(usize,u64)]) -> bool {
        let cache = self.result.lock().unwrap();
        let last = cache.pieces.last().map(|p| (p.bytes, p.stop)).unwrap_or_default();
        if commits.last().is_none_or(|p|p.1<self.next) {return false}
        Work { text:text.into(), commits:commits.to_vec() }.cut(last).is_some()
    }
}

impl Work {
    fn cut(&self, (base, origin): (usize, u64)) -> Option<(usize, u64)> {
        let end = self.commits.last()?.1;
        for &(n, s) in &self.commits {
            if n <= base || s < origin + TARGET {
                continue;
            }
            // Require later speech, plus lookahead for the encoder and MP3
            // bit reservoir. Do not cut in the middle of a word.
            if s > origin + MAX || s + RATE / 2 > end {
                return None;
            }
            let part = self.text.get(base..n)?;
            let rest = self.text.get(n..)?;
            if !part.chars().any(char::is_alphanumeric) || !rest.chars().any(char::is_alphanumeric)
            {
                continue;
            }
            if let (Some(a), Some(b)) = (part.chars().next_back(), rest.chars().next()) {
                if a.is_alphanumeric() && b.is_alphanumeric() && a.is_ascii() && b.is_ascii() {
                    continue;
                }
            }
            return Some((n, s));
        }
        None
    }
}

// Frame headers of the managed 44.1 kHz, 128 kbps CBR encoder. Its Info
// frame changes at close. Never treat its unsealed sample count as final.
#[derive(Default)]
struct Mp3Index {
    // Offsets for groups of 49 MPEG-1 frames. Each group is exactly 20480
    // mono 16 kHz samples, keeping the resampler phase identical on seek.
    groups: Vec<u64>,
}
impl Mp3Index {
    fn read(
        &mut self,
        path: &Path,
        tool: &Path,
        from: u64,
        to: u64,
    ) -> Result<(Vec<u8>, File), ()> {
        if from >= to || to - from > MAX {
            return Err(());
        }
        let mut options = File::options();
        options.read(true);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            options.share_mode(7).custom_flags(0x00200000); // open reparse point itself
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.custom_flags(libc::O_NOFOLLOW);
        }
        let mut f = options.open(path).map_err(|_| ())?;
        if !f.metadata().map_err(|_| ())?.is_file() {
            return Err(());
        }
        if self.groups.is_empty() {
            let mut header = [0u8; 10];
            f.read_exact(&mut header).map_err(|_| ())?;
            let start = if &header[..3] == b"ID3" {
                if header[6..].iter().any(|&b| b >= 128) {
                    return Err(());
                }
                10 + header[6..]
                    .iter()
                    .fold(0u64, |n, &b| n * 128 + u64::from(b))
            } else {
                0
            };
            if start > 65536 {
                return Err(());
            }
            f.seek(SeekFrom::Start(start)).map_err(|_| ())?;
            let mut info = [0u8; 40];
            f.read_exact(&mut info).map_err(|_| ())?;
            let offset = if info[3] >> 6 == 3 { 21 } else { 36 };
            if !matches!(&info[offset..offset + 4], b"Info" | b"Xing") {
                return Err(());
            }
            self.groups.push(start + frame_bytes(&info)? as u64);
        }
        let group = (from.saturating_sub(RATE) / 20480) as usize;
        let start = *self.groups.get(group).ok_or(())?;
        f.seek(SeekFrom::Start(start)).map_err(|_| ())?;
        let mut bytes = Vec::new();
        let relative = from - group as u64 * 20480;
        let end = relative + (to - from);
        let frames = (end * 441).div_ceil(160 * 1152) + 5;
        (&mut f)
            .take(frames * 418)
            .read_to_end(&mut bytes)
            .map_err(|_| ())?;
        let mut pos = 0;
        for i in 1..=frames {
            pos += frame_bytes(bytes.get(pos..).ok_or(())?)?;
            if pos > bytes.len() {
                return Err(());
            }
            if i % 49 == 0 && group + (i / 49) as usize == self.groups.len() {
                self.groups.push(start + pos as u64)
            }
        }
        bytes.truncate(pos);
        // Skip the Info packet and the encoder + decoder delay. A different
        // encoder or gapless trim fails the sealed PCM check and uses full timing.
        let mut cmd = Command::new(tool);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
        }
        #[cfg(target_os = "macos")]
        crate::worker::check_recording_tool(tool)?;
        #[cfg(windows)]
        let _guard = crate::worker::RecordingTool::checked(tool.to_owned()).map_err(|_| ())?;
        let mut child = cmd
            .args([
                "-nostdin",
                "-loglevel",
                "error",
                "-f",
                "mp3",
                "-i",
                "pipe:0",
                "-af",
                "atrim=start_sample=1105",
                "-map",
                "0:a:0",
                "-ac",
                "1",
                "-ar",
                "16000",
                "-c:a",
                "pcm_s16le",
                "-bitexact",
                "-f",
                "s16le",
                "pipe:1",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| ())?;
        let mut input = child.stdin.take().ok_or(())?;
        let output = child.stdout.take().ok_or(())?;
        let (write, read) = std::thread::scope(|scope| {
            let w = scope.spawn(move || input.write_all(&bytes));
            let r = scope.spawn(move || {
                let mut pcm = Vec::new();
                output
                    .take(2 * (MAX + 4 * RATE))
                    .read_to_end(&mut pcm)
                    .map(|_| pcm)
            });
            let now = std::time::Instant::now();
            let success = loop {
                match child.try_wait() {
                    Ok(Some(code)) => break code.success(),
                    Ok(None) if now.elapsed() < Duration::from_secs(8) => {
                        std::thread::sleep(Duration::from_millis(15))
                    }
                    _ => {
                        let _ = child.kill();
                        let _ = child.wait();
                        break false;
                    }
                }
            };
            (
                success && matches!(w.join(), Ok(Ok(()))),
                r.join().ok().and_then(Result::ok),
            )
        });
        if !write {
            return Err(());
        }
        let pcm = read.ok_or(())?;
        Ok((
            pcm.get((2 * relative) as usize..(2 * end) as usize)
                .ok_or(())?
                .to_vec(),
            f,
        ))
    }
}
fn frame_bytes(header: &[u8]) -> Result<usize, ()> {
    if header.len() < 4 || header[0] != 0xff || header[1] != 0xfb || header[2] & 0xfc != 0x90 {
        return Err(());
    }
    Ok(417 + ((header[2] >> 1) & 1) as usize)
}

fn request(
    session: &str,
    language: &str,
    text: &str,
    commits: &[(usize, u64)],
    (base, origin): (usize, u64),
    to: u64,
) -> Option<Value> {
    let frames = to.checked_sub(origin)?;
    if frames == 0 || text.trim().is_empty() {
        return None;
    }
    let mut local = Vec::new();
    for &(end, sample) in commits {
        if end <= base {
            continue;
        }
        if end > base + text.len() {
            break;
        }
        let n = end - base;
        if !text.is_char_boundary(n) || sample <= origin || sample > to + 320 {
            return None;
        }
        local.push((n, sample - origin));
    }
    if local.last()?.0 != text.len() {
        return None;
    }
    Some(
        json!({"session":session,"language":language,"text":text,"sampleRate":RATE,"frames":frames,"commits":local}),
    )
}

struct Temp {
    file: File,
    path: PathBuf,
}
impl Temp {
    fn create(path: &Path, _parent: &File) -> Result<Self, ()> {
        let path = path.with_file_name(format!("OpenCC Live {}.wav", uuid::Uuid::new_v4()));
        #[cfg(windows)]
        let file = crate::recording_subtitles::private_file(_parent, &path, true)?;
        #[cfg(unix)]
        let file = {
            use std::os::unix::fs::OpenOptionsExt;
            File::options()
                .create_new(true)
                .write(true)
                .mode(0o600)
                .open(&path)
                .map_err(|_| ())?
        };
        Ok(Self { file, path })
    }
}
#[cfg(unix)]
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

// One private WAV, mono 16 kHz s16le, matching the sealed decode.
fn align_piece(
    path: &Path,
    parent: &File,
    mut pcm: impl Read,
    mut req: Value,
    origin: u64,
    align: impl FnOnce(&Value) -> Result<Value, ()>,
) -> Result<(Vec<Value>, u64), ()> {
    let mut tmp = Temp::create(path, parent)?;
    let size = u32::try_from(req["frames"].as_u64().ok_or(())?.checked_mul(2).ok_or(())?)
        .map_err(|_| ())?;
    let mut hdr=*b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\x80\x3e\0\0\0\x7d\0\0\x02\0\x10\0data\0\0\0\0";
    hdr[4..8].copy_from_slice(&size.checked_add(36).ok_or(())?.to_le_bytes());
    hdr[40..].copy_from_slice(&size.to_le_bytes());
    tmp.file.write_all(&hdr).map_err(|_| ())?;
    if std::io::copy(&mut pcm, &mut tmp.file).map_err(|_| ())? != u64::from(size) {
        return Err(());
    }
    tmp.file.flush().map_err(|_| ())?;
    req["path"] = json!(tmp.path);
    let result = align(&req)?;
    super::validated_srt(&req, &result)?;
    let mut rows = result["segments"].as_array().ok_or(())?.clone();
    for row in &mut rows {
        for key in ["startFrame", "endFrame"] {
            row[key] = json!(origin.checked_add(row[key].as_u64().ok_or(())?).ok_or(())?);
        }
    }
    let stop = rows.last().ok_or(())?["endFrame"].as_u64().ok_or(())?;
    Ok((rows, stop))
}

impl Prefix {
    // Reuse is allowed only after re-reading the exact, gapless final MP3
    // decode. A changed encoder, timeline, commit, language or take is a miss.
    fn tail(&self, req: &Value, pcm: &mut File) -> Option<(Value, u64)> {
        if self.pieces.is_empty()
            || req["session"] != self.session
            || req["language"] != self.language
            || req["sampleRate"] != RATE
        {
            return None;
        }
        let frames = req["frames"].as_u64()?;
        let text = req["text"].as_str()?;
        let rest = text.strip_prefix(&self.text)?;
        if !rest.chars().any(char::is_alphanumeric) {
            return None;
        }
        let commits: Vec<(usize, u64)> = serde_json::from_value(req["commits"].clone()).ok()?;
        let mut header = [0; 44];
        pcm.rewind().ok()?;
        pcm.read_exact(&mut header).ok()?;
        if &header[0..4] != b"RIFF"
            || &header[36..40] != b"data"
            || pcm.metadata().ok()?.len() != 44 + 2 * frames
        {
            return None;
        }
        let mut start = 0;
        for piece in &self.pieces {
            if piece.bound > frames
                || piece.stop <= start
                || piece.stop > piece.bound
                || commits
                    .binary_search_by_key(&piece.bytes, |v| v.0)
                    .ok()
                    .map(|i| commits[i].1)
                    != Some(piece.bound)
            {
                return None;
            }
            let mut hash = Sha256::new();
            pcm.seek(SeekFrom::Start(44 + 2 * start)).ok()?;
            let n = (piece.bound - start) * 2;
            if std::io::copy(&mut (&mut *pcm).take(n), &mut hash).ok()? != n
                || <[u8; 32]>::from(hash.finalize()) != piece.pcm
            {
                return None;
            }
            start = piece.stop;
        }
        pcm.seek(SeekFrom::Start(44 + 2 * start)).ok()?;
        Some((
            request(
                &self.session,
                &self.language,
                rest,
                &commits,
                (self.text.len(), start),
                frames,
            )?,
            start,
        ))
    }

    pub(crate) fn align(
        &self,
        req: &Value,
        pcm: &mut File,
        align: impl FnOnce(&Value) -> Result<Value, ()>,
    ) -> Result<Value, ()> {
        let Some((tail, origin)) = self.tail(req, pcm) else {
            return align(req);
        };
        let path = Path::new(req["path"].as_str().ok_or(())?);
        let mut input = pcm.try_clone().map_err(|_| ())?;
        input
            .seek(SeekFrom::Start(44 + origin * 2))
            .map_err(|_| ())?;
        let (tail_rows, _) = align_piece(path, pcm, input, tail, origin, align)?;
        let mut rows: Vec<Value> = self
            .pieces
            .iter()
            .flat_map(|p| p.segments.iter().cloned())
            .collect();
        rows.extend(tail_rows);
        let result = json!({"session":self.session,"language":self.language,"frames":req["frames"],
            "sampleRate":RATE,"segments":rows});
        super::validated_srt(req, &result)?;
        Ok(result)
    }
}
