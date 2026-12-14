//! P03 URL acquisition. The normal media-preparation route owns host adoption.
mod connectivity;
pub(crate) mod process;
mod tools;

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashMap},
    fs::{self, File, Metadata},
    io::Read,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Arc, Mutex,
    },
    time::{SystemTime, UNIX_EPOCH},
};

type Result<T> = std::result::Result<T, &'static str>;
const MAX_MP4_BYTES: u64 = 32 * 1024 * 1024 * 1024;
// The pinned private AutoSubs entrypoint accepts these exact argv templates.
const DOWNLOAD: &str = "download:OPENCC_DOWNLOAD\t%(info.format_id)j\t%(info.vcodec)j\t%(info.acodec)j\t%(progress.{status,downloaded_bytes,total_bytes,total_bytes_estimate,speed,eta,fragment_index,fragment_count,elapsed})j";
const POSTPROCESS: &str = "postprocess:OPENCC_POSTPROCESS\t%(progress.{status,postprocessor})j";
const FINISHED: &str = "after_move:OPENCC_AFTER_MOVE\t%(filepath)j";
const MEDIA_ID: &str = "before_dl:OPENCC_MEDIA_ID\t%(id)j";
const METADATA_LIMIT: usize = 8 * 1024 * 1024;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Source {
    Auto,
    HuggingFace,
    ModelScope,
}
#[derive(Clone, Copy)]
pub enum OutputName {
    VideoTitle,
    AutoSubsProject,
}

pub struct ArchiveRequest<'a> {
    pub cache_directory: &'a Path,
    pub object_path: &'a str,
    pub sha256: &'a str,
    pub bytes: u64,
    pub source: Source,
}
pub type ResolveArchive<'a> = dyn for<'r> Fn(
        &ArchiveRequest<'r>,
        &AtomicBool,
        &dyn Fn(Value),
    ) -> std::result::Result<PathBuf, String>
    + 'a;

#[derive(Default)]
pub struct State {
    inner: Mutex<Jobs>,
}
#[derive(Default)]
struct Jobs {
    active: Option<Active>,
    leases: HashMap<String, Lease>,
}
struct Active {
    session: String,
    operation: String,
    cancelled: Arc<AtomicBool>,
}
struct Lease {
    session: String,
    directory: OwnedDirectory,
}
struct Running<'a>(&'a State, Arc<AtomicBool>);
impl Drop for Running<'_> {
    fn drop(&mut self) {
        if let Ok(mut jobs) = self.0.inner.lock() {
            if jobs
                .active
                .as_ref()
                .is_some_and(|job| Arc::ptr_eq(&job.cancelled, &self.1))
            {
                jobs.active = None;
            }
        }
    }
}

impl State {
    /// Run on a blocking thread. Cache, session and source mode come from the
    /// native context. The webview supplies only the operation id and media URL.
    pub fn fetch(
        &self,
        owned_cache: &Path,
        session_id: &str,
        operation_id: &str,
        url: &str,
        source: Source,
        output_name: OutputName,
        resolver: &ResolveArchive<'_>,
        emit: impl Fn(Value),
    ) -> std::result::Result<Value, String> {
        self.fetch_inner(
            owned_cache,
            session_id,
            operation_id,
            url,
            source,
            output_name,
            resolver,
            emit,
        )
        .map_err(str::to_owned)
    }

    fn fetch_inner(
        &self,
        owned_cache: &Path,
        session: &str,
        operation: &str,
        url: &str,
        source: Source,
        output_name: OutputName,
        resolver: &ResolveArchive<'_>,
        emit: impl Fn(Value),
    ) -> Result<Value> {
        if !valid_id(session) || !valid_id(operation) {
            return Err("invalid_url_operation");
        }
        let parsed_url = validate_url(url)?;
        let flag = Arc::new(AtomicBool::new(false));
        {
            let mut jobs = self.inner.lock().map_err(|_| "url_state_unavailable")?;
            if jobs.active.is_some() {
                return Err("url_job_busy");
            }
            jobs.active = Some(Active {
                session: session.into(),
                operation: operation.into(),
                cancelled: flag.clone(),
            });
        }
        let _running = Running(self, flag.clone());
        let notify = |phase: &str, detail: Value| {
            let mut event = if detail.is_object() {
                detail
            } else {
                json!({})
            };
            event["phase"] = json!(phase);
            event["sourceSessionId"] = json!(session);
            event["operationId"] = json!(operation);
            emit(event);
        };
        if !owned_cache.is_absolute() {
            return Err("url_cache_unavailable");
        }
        let cache = fs::canonicalize(owned_cache).map_err(|_| "url_cache_unavailable")?;
        let root = ensure_directory(&cache, "url-media-v1")?;
        connectivity::check_youtube(&parsed_url, &root, &flag, &notify)?;
        let download_folder = crate::folder_preferences::ready_download_directory()
            .map_err(|_| "url_download_folder_unavailable")?;
        let jobs_path = fs::canonicalize(&download_folder).map_err(|_| "url_download_folder_unavailable")?;
        let owned = OwnedDirectory::create(&jobs_path, "url")?;
        let result = (|| {
            notify("preparing-tools", json!({}));
            let toolkit = tools::prepare(&cache, &root, source, resolver, &flag, &notify)?;
            check_cancel(&flag)?;
            notify("extracting", json!({}));
            let media = fetch_video(&toolkit, &owned.path, url, output_name, connectivity::is_youtube(&parsed_url), &flag, &notify)?;
            let lease_id = owned.id.clone();
            Ok((lease_id, media))
        })();
        let (lease_id, mut media) = match result {
            Ok(result) => result,
            Err("url_process_cleanup_pending") => return Err("url_process_cleanup_pending"),
            Err(error) => {
                owned.remove().map_err(|_| "url_cleanup_pending")?;
                return Err(error);
            }
        };
        {
            let mut jobs = self.inner.lock().map_err(|_| "url_state_unavailable")?;
            if flag.load(Ordering::Acquire) {
                owned.remove().map_err(|_| "url_cleanup_pending")?;
                return Err("cancelled");
            }
            // Publish the verified file outside scratch storage so releasing the job
            // cannot remove media still open in a player or subtitle editor.
            let source = PathBuf::from(media["filePath"].as_str().ok_or("url_video_path_invalid")?);
            let saved = match publish_download(&source, &jobs_path) {
                Ok(path) => path,
                Err(error) => {
                    owned.remove().map_err(|_| "url_cleanup_pending")?;
                    return Err(error);
                }
            };
            media["filePath"] = json!(text(&saved)?);
            jobs.leases.insert(
                lease_id.clone(),
                Lease {
                    session: session.into(),
                    directory: owned,
                },
            );
            jobs.active = None;
        }
        media["schema"] = json!("OpenCC.UrlMedia/1");
        media["leaseId"] = json!(lease_id);
        media["sourceSessionId"] = json!(session);
        media["operationId"] = json!(operation);
        notify("ready", json!({}));
        Ok(media)
    }

    pub fn cancel(&self, session: &str, operation: &str) -> std::result::Result<bool, String> {
        let jobs = self.inner.lock().map_err(|_| "url_state_unavailable")?;
        let active = jobs
            .active
            .as_ref()
            .filter(|job| job.session == session && job.operation == operation);
        if let Some(job) = active {
            job.cancelled.store(true, Ordering::Release);
        }
        Ok(active.is_some())
    }

    /// The adapter calls this after the host no longer uses the resulting path.
    pub fn release(&self, session: &str, lease_id: &str) -> std::result::Result<bool, String> {
        let mut jobs = self.inner.lock().map_err(|_| "url_state_unavailable")?;
        let Some(lease) = jobs
            .leases
            .get(lease_id)
            .filter(|lease| lease.session == session)
        else {
            return Ok(false);
        };
        lease
            .directory
            .remove()
            .map_err(|_| "url_cleanup_pending")?;
        jobs.leases.remove(lease_id);
        Ok(true)
    }
}

fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}
pub(crate) fn validate_url(value: &str) -> Result<url::Url> {
    if value.len() > 4096 || value.trim() != value || value.chars().any(char::is_control) {
        return Err("invalid_video_url");
    }
    let url = url::Url::parse(value).map_err(|_| "invalid_video_url")?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err("invalid_video_url");
    }
    Ok(url)
}
fn check_cancel(flag: &AtomicBool) -> Result<()> {
    if flag.load(Ordering::Acquire) {
        Err("cancelled")
    } else {
        Ok(())
    }
}
fn regular(metadata: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // Junctions and other reparse points are also out of bounds.
        if metadata.file_attributes() & 0x400 != 0 {
            return false;
        }
    }
    !metadata.file_type().is_symlink()
}
fn create_dir(path: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        return fs::DirBuilder::new().mode(0o700).create(path);
    }
    #[cfg(not(unix))]
    fs::DirBuilder::new().create(path)
}
fn ensure_directory(parent: &Path, name: &str) -> Result<PathBuf> {
    let path = parent.join(name);
    match create_dir(&path) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(_) => return Err("url_cache_unavailable"),
    }
    let meta = fs::symlink_metadata(&path).map_err(|_| "url_cache_unavailable")?;
    if !meta.is_dir() || !regular(&meta) {
        return Err("url_cache_unavailable");
    }
    Ok(path)
}
struct OwnedDirectory {
    id: String,
    path: PathBuf,
}
impl OwnedDirectory {
    fn create(parent: &Path, prefix: &str) -> Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| "url_clock_unavailable")?;
        let id = format!(
            "{prefix}-{}-{}-{}",
            std::process::id(),
            now.as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        );
        let path = parent.join(&id);
        create_dir(&path).map_err(|_| "url_work_directory_unavailable")?;
        Ok(Self { id, path })
    }
    fn remove(&self) -> std::io::Result<()> {
        let meta = match fs::symlink_metadata(&self.path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            entry => entry?,
        };
        if !meta.is_dir() || !regular(&meta) || fs::canonicalize(&self.path)? != self.path {
            return Err(std::io::ErrorKind::PermissionDenied.into());
        }
        fs::remove_dir_all(&self.path)
    }
}
fn publish_download(source: &Path, folder: &Path) -> Result<PathBuf> {
    let stem = source.file_stem().and_then(|part| part.to_str()).ok_or("url_video_path_invalid")?;
    for index in 0..10000 {
        let filename = if index == 0 { format!("{stem}.mp4") } else { format!("{stem} ({index}).mp4") };
        let target = folder.join(filename);
        match fs::hard_link(source, &target) {
            Ok(()) => return Ok(target),
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(_) => {}
        }
        // Some removable volumes do not support hard links.
        let mut input = File::open(source).map_err(|_| "url_file_unavailable")?;
        let mut output = match fs::OpenOptions::new().create_new(true).write(true).open(&target) {
            Ok(file) => file,
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(_) => return Err("url_download_folder_unavailable"),
        };
        if std::io::copy(&mut input, &mut output).and_then(|_| output.sync_all()).is_err() {
            drop(output);
            let _ = fs::remove_file(&target);
            return Err("url_download_folder_unavailable");
        }
        return Ok(target);
    }
    Err("url_download_folder_unavailable")
}

fn text(path: &Path) -> Result<&str> {
    path.to_str().ok_or("url_non_utf8_storage")
}
fn digest_file(path: &Path, max_bytes: u64, cancelled: &AtomicBool) -> Result<(u64, String)> {
    let meta = fs::symlink_metadata(path).map_err(|_| "url_file_unavailable")?;
    if !meta.is_file() || !regular(&meta) || meta.len() > max_bytes {
        return Err("url_file_invalid");
    }
    let mut file = File::open(path).map_err(|_| "url_file_unavailable")?;
    let mut buffer = vec![0; 1024 * 1024];
    let mut bytes = 0;
    let mut hash = Sha256::new();
    loop {
        check_cancel(cancelled)?;
        let n = file.read(&mut buffer).map_err(|_| "url_file_unavailable")?;
        if n == 0 {
            break;
        }
        bytes += n as u64;
        if bytes > max_bytes {
            return Err("url_file_invalid");
        }
        hash.update(&buffer[..n]);
    }
    if bytes != meta.len() {
        return Err("url_file_changed");
    }
    Ok((bytes, format!("{:x}", hash.finalize())))
}

fn name_autosubs_media(output: &Path, job_id: &str) -> Result<PathBuf> {
    // AutoSubs 3.11 chooses historical projects by basename. Rename within
    // the owned download directory so every new media path gets a new project.
    let stem = output.file_stem().and_then(|value| value.to_str())
        .ok_or("url_non_utf8_storage")?;
    let mut end = stem.len().min(180);
    while !stem.is_char_boundary(end) {
        end -= 1;
    }
    let target = output.with_file_name(format!("{} [OpenCC-{job_id}].mp4", &stem[..end]));
    match fs::symlink_metadata(&target) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        _ => return Err("url_video_path_invalid"),
    }
    fs::rename(output, &target).map_err(|_| "url_video_path_invalid")?;
    fs::canonicalize(target).map_err(|_| "url_video_path_invalid")
}

fn fetch_video(
    tools: &tools::Toolset,
    directory: &Path,
    url: &str,
    output_name: OutputName,
    youtube: bool,
    cancelled: &AtomicBool,
    notify: &impl Fn(&str, Value),
) -> Result<Value> {
    let job_id = uuid::Uuid::new_v4();
    let binding = json!({"jobId":job_id.to_string(),"generation":1,
        "sourceRevision":format!("{:x}",Sha256::digest(url.as_bytes())),
        "toolRevision":tools.revision,"authRevision":0,"recordingDurationSeconds":null});
    let mut base = vec![
        "--opencc-control-stdin".into(),
        "opencc-live-stdin-v1".into(),
        "--opencc-job-binding".into(),
        binding.to_string(),
    ];
    base.extend(
        [
            "--ignore-config",
            "--no-plugin-dirs",
            "--no-remote-components",
            "--no-update",
            "--no-exec",
            "--no-cookies-from-browser",
            "--no-cookies",
            "--no-js-runtimes",
            "--js-runtimes",
        ]
        .into_iter()
        .map(str::to_owned),
    );
    base.push(format!("deno:{}", text(&tools.deno)?));
    base.extend([
        "--ffmpeg-location".into(),
        text(tools.ffmpeg.parent().ok_or("url_tool_identity_invalid")?)?.into(),
    ]);
    base.extend(
        [
            "--socket-timeout",
            "20",
            "--retries",
            "3",
            "--fragment-retries",
            "3",
            "--extractor-retries",
            "3",
            "--no-playlist",
        ]
        .into_iter()
        .map(str::to_owned),
    );
    let mut metadata_args = base.clone();
    metadata_args.extend(
        [
            "--dump-single-json",
            "--skip-download",
            "--no-flat-playlist",
            "--",
            url,
        ]
        .into_iter()
        .map(str::to_owned),
    );
    let mut metadata = Vec::new();
    let mut received_site_response = false;
    process::run(
        &tools.downloader,
        &metadata_args,
        directory,
        cancelled,
        process::Options::metadata(METADATA_LIMIT),
        |activity| {
            if let process::Activity::Line { bytes, stderr: true } = activity {
                if youtube && !received_site_response && metadata.is_empty() {
                    let line = String::from_utf8_lossy(bytes).to_ascii_lowercase();
                    received_site_response = line.contains("http error");
                    if let Some(stage) = connectivity::downloader_failure(bytes) {
                        notify("connection-failed", json!({"stage":stage, "transport":"downloader"}));
                        return Err("url_youtube_unreachable");
                    }
                }
            }
            if let process::Activity::Line {
                bytes,
                stderr: false,
            } = activity
            {
                if metadata.len() + bytes.len() >= METADATA_LIMIT {
                    return Err("url_metadata_too_large");
                }
                metadata.extend_from_slice(bytes);
                metadata.push(b'\n');
            }
            Ok(())
        },
    )?;
    let info: Value = serde_json::from_slice(&metadata).map_err(|_| "url_metadata_invalid")?;
    if info["_type"] == "playlist" || info["entries"].is_array() {
        return Err("url_single_video_required");
    }
    if info["is_live"] == true
        || matches!(
            info["live_status"].as_str(),
            Some("is_live" | "is_upcoming" | "post_live")
        )
    {
        return Err("url_video_not_ready");
    }
    let id = info["id"]
        .as_str()
        .filter(|id| !id.is_empty() && id.len() <= 512)
        .ok_or("url_metadata_invalid")?;
    let title = info["title"]
        .as_str()
        .filter(|s| !s.trim().is_empty() && !s.contains('\0') && s.len() <= 8192)
        .ok_or("url_metadata_invalid")?;
    let mp4_height = info["formats"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|format| {
            format["ext"] == "mp4"
                && format["vcodec"]
                    .as_str()
                    .is_some_and(|codec| codec != "none" && codec != "NA")
        })
        .filter_map(|format| {
            format["height"]
                .as_u64()
                .filter(|n| *n > 0 && *n <= u32::MAX.into())
        })
        .max();
    let selector = mp4_height.map_or_else(
        || "bv*+ba/b".into(),
        |h| format!("bv*[height={h}]+ba/b[height={h}]"),
    );
    let mut args = base;
    args.extend(
        [
            "--no-simulate",
            "--newline",
            "--progress",
            "--progress-delta",
            "0.25",
            "--no-overwrites",
            "--format",
            &selector,
            "--merge-output-format",
            "mp4",
            "--remux-video",
            "mp4",
            "--postprocessor-args",
            "ffmpeg_o:-progress pipe:2 -nostats",
            "--progress-template",
            DOWNLOAD,
            "--progress-template",
            POSTPROCESS,
            "--print",
            MEDIA_ID,
            "--print",
            FINISHED,
            "--paths",
        ]
        .iter()
        .map(|value| value.to_string()),
    );
    args.extend([
        text(directory)?.into(),
        "--output".into(),
        "%(title).150B [%(id)s].%(ext)s".into(),
        "--".into(),
        url.into(),
    ]);
    let mut observations = Observations {
        duration_us: info["duration"].as_f64()
            .filter(|duration| duration.is_finite() && *duration > 0.0)
            .map(|duration| (duration * 1_000_000.0) as u64)
            .filter(|duration| *duration > 0),
        ..Observations::default()
    };
    process::run(
        &tools.downloader,
        &args,
        directory,
        cancelled,
        process::Options::download(),
        |activity| match activity {
            process::Activity::Line { bytes, stderr } => {
                observations.receive(bytes, stderr, id, notify)
            }
            process::Activity::Poll => observations.observe_partial(directory, notify),
        },
    )?;
    if observations.media_id.as_deref() != Some(id) {
        return Err("url_video_identity_changed");
    }
    let path = observations.finished.ok_or("url_video_not_produced")?;
    let output = fs::canonicalize(&path).map_err(|_| "url_video_not_produced")?;
    if output.parent() != Some(directory)
        || output
            .extension()
            .is_none_or(|e| !e.eq_ignore_ascii_case("mp4"))
        || !regular(&fs::symlink_metadata(&path).map_err(|_| "url_video_not_produced")?)
    {
        return Err("url_video_path_invalid");
    }
    let output = match output_name {
        OutputName::VideoTitle => output,
        OutputName::AutoSubsProject => name_autosubs_media(&output, &job_id.simple().to_string())?,
    };
    notify("verifying", json!({}));
    let mut probe = Vec::new();
    let args = ["-v", "error", "-protocol_whitelist", "file",
        "-show_entries", "format=format_name,duration:format_tags=major_brand:stream=index,codec_type,codec_name,width,height:stream_disposition=attached_pic:stream_tags=language",
        "-of", "json", "-i", text(&output)?].map(str::to_owned);
    process::run(
        &tools.ffprobe,
        &args,
        directory,
        cancelled,
        process::Options::probe(),
        |activity| {
            if let process::Activity::Line {
                bytes,
                stderr: false,
            } = activity
            {
                if probe.len() + bytes.len() > 256 * 1024 {
                    return Err("url_probe_invalid");
                }
                probe.extend_from_slice(bytes);
                probe.push(b'\n');
            }
            Ok(())
        },
    )?;
    let mut media = validate_mp4(&probe)?;
    let (bytes, digest) = digest_file(&output, MAX_MP4_BYTES, cancelled)?;
    media["filePath"] = json!(text(&output)?);
    media["title"] = json!(title);
    media["bytes"] = json!(bytes);
    media["sha256"] = json!(digest);
    Ok(media)
}

#[derive(Default)]
struct Observations {
    finished: Option<PathBuf>,
    media_id: Option<String>,
    progress: BTreeMap<String, u64>,
    observed_bytes: u64,
    muxing: bool,
    duration_us: Option<u64>,
}
impl Observations {
    fn observe_partial(&mut self, directory: &Path, notify: &impl Fn(&str, Value)) -> Result<()> {
        if !self.progress.is_empty() || self.muxing || self.finished.is_some() {
            return Ok(());
        }
        // Some direct transfers write a partial file without a progress template.
        // Use its observed growth until the downloader reports stream bytes.
        if let Ok(entries) = fs::read_dir(directory) {
            let bytes = entries
                .filter_map(|entry| entry.ok())
                .filter(|entry| {
                    entry
                        .path()
                        .extension()
                        .is_some_and(|extension| extension == "part")
                })
                .filter_map(|entry| entry.metadata().ok())
                .filter(|meta| meta.is_file() && regular(meta))
                .map(|meta| meta.len())
                .max()
                .unwrap_or(0);
            if bytes > MAX_MP4_BYTES {
                return Err("url_video_too_large");
            }
            if bytes > self.observed_bytes {
                self.observed_bytes = bytes;
                notify("downloading", json!({"downloadedBytes": bytes}));
            }
        }
        Ok(())
    }

    fn receive(
        &mut self,
        line: &[u8],
        stderr: bool,
        expected_id: &str,
        notify: &impl Fn(&str, Value),
    ) -> Result<()> {
        let Ok(line) = std::str::from_utf8(line) else {
            return Ok(());
        };
        if let Some(data) = line.strip_prefix("OPENCC_AFTER_MOVE\t") {
            let file: String =
                serde_json::from_str(data).map_err(|_| "url_video_receipt_invalid")?;
            if self.finished.is_some() || !Path::new(&file).is_absolute() || file.contains('\0') {
                return Err("url_video_receipt_invalid");
            }
            self.finished = Some(file.into());
        } else if let Some(data) = line.strip_prefix("OPENCC_MEDIA_ID\t") {
            let id: String = serde_json::from_str(data).map_err(|_| "url_video_receipt_invalid")?;
            if id != expected_id {
                return Err("url_video_identity_changed");
            }
            if self.media_id.replace(id).is_some() {
                return Err("url_single_video_required");
            }
            if self.observed_bytes == 0 && !self.muxing {
                notify("downloading", json!({}));
            }
        } else if let Some(data) = line.strip_prefix("OPENCC_POSTPROCESS\t") {
            if let Ok(value) = serde_json::from_str::<Value>(data) {
                if value["status"] == "started"
                    && matches!(
                        value["postprocessor"].as_str(),
                        Some("Merger" | "FFmpegMerger")
                    )
                {
                    self.begin_muxing(notify);
                }
            }
        } else if stderr && self.muxing && line.starts_with("out_time_us=") {
            if let (Some(total), Ok(done)) = (self.duration_us, line["out_time_us=".len()..].parse::<u64>()) {
                notify("merging", json!({"mediaTimeUs": done.min(total - 1), "mediaDurationUs": total}));
            }
        } else if stderr && matches!(line, "progress=continue" | "progress=end") {
            self.begin_muxing(notify);
        } else if let Some(data) = line.strip_prefix("OPENCC_DOWNLOAD\t") {
            let parts: Vec<_> = data.splitn(4, '\t').collect();
            if parts.len() != 4 {
                return Ok(());
            }
            let Ok(id) = serde_json::from_str::<String>(parts[0]) else {
                return Ok(());
            };
            let Ok(value) = serde_json::from_str::<Value>(parts[3]) else {
                return Ok(());
            };
            let finished = value["status"] == "finished";
            let downloaded = value["downloaded_bytes"].as_u64();
            let reported_total = value["total_bytes"].as_u64();
            let Some(bytes) = (if finished { downloaded.or(reported_total) } else { downloaded }) else {
                return Ok(());
            };
            if !self.progress.contains_key(&id) && self.progress.len() >= 4 {
                return Err("url_video_stream_count_invalid");
            }
            let exact = if finished && bytes > 0 {
                Some(bytes)
            } else {
                reported_total.filter(|n| *n >= bytes && *n > 0)
            };
            let estimated = value["total_bytes_estimate"].as_u64().filter(|n| *n > bytes);
            let codec_present = |part: &str| {
                serde_json::from_str::<String>(part).is_ok_and(|codec| {
                    !codec.is_empty() && codec != "none" && codec != "NA"
                })
            };
            let stream_kind = match (codec_present(parts[1]), codec_present(parts[2])) {
                (true, false) => "video",
                (false, true) => "audio",
                _ => "media",
            };
            self.progress.insert(id.clone(), bytes);
            let downloaded = self
                .progress
                .values()
                .copied()
                .fold(0u64, u64::saturating_add);
            if downloaded > MAX_MP4_BYTES {
                return Err("url_video_too_large");
            }
            self.observed_bytes = self.observed_bytes.max(downloaded);
            // The second stream may not have started. A per-stream total is
            // accurate here; a supposed whole-job percentage would jump back.
            let mut details = json!({"downloadedBytes":self.observed_bytes, "streamFormatId":id,
                "streamKind":stream_kind, "streamDownloadedBytes":bytes});
            if let Some(total) = exact.or(estimated) {
                details["streamTotalBytes"] = json!(total);
                details["streamTotalEstimated"] = json!(exact.is_none());
            } else if let (Some(done), Some(total)) = (value["fragment_index"].as_u64(), value["fragment_count"].as_u64()) {
                details["streamFragmentsDone"] = json!(done);
                details["streamFragmentsTotal"] = json!(total);
            }
            if let Some(speed) = value["speed"]
                .as_f64()
                .filter(|value| value.is_finite() && *value > 0.0)
            {
                details["speedBytesPerSecond"] = json!(speed);
            }
            if !self.muxing {
                notify("downloading", details);
            }
        }
        Ok(())
    }

    fn begin_muxing(&mut self, notify: &impl Fn(&str, Value)) {
        if !self.muxing {
            self.muxing = true;
            notify("merging", json!({}));
        }
    }
}

fn validate_mp4(bytes: &[u8]) -> Result<Value> {
    let data: Value = serde_json::from_slice(bytes).map_err(|_| "url_probe_invalid")?;
    let format = &data["format"];
    let brand = format["tags"]["major_brand"]
        .as_str()
        .ok_or("url_not_mp4")?;
    if format["format_name"]
        .as_str()
        .is_none_or(|s| !s.split(',').any(|name| name == "mp4"))
        || brand.len() != 4
        || brand.trim().is_empty()
        || brand.trim() == "qt"
    {
        return Err("url_not_mp4");
    }
    let duration = format["duration"]
        .as_str()
        .and_then(|s| s.parse::<f64>().ok())
        .or_else(|| format["duration"].as_f64())
        .filter(|d| d.is_finite() && *d > 0.0)
        .ok_or("url_duration_unavailable")?;
    let streams = data["streams"].as_array().ok_or("url_probe_invalid")?;
    let usable = |stream: &&Value| {
        stream["codec_name"]
            .as_str()
            .is_some_and(|codec| !codec.is_empty() && codec != "unknown" && codec != "none")
    };
    let video = streams
        .iter()
        .filter(usable)
        .find(|stream| {
            stream["codec_type"] == "video"
                && stream["disposition"]["attached_pic"] != 1
                && stream["width"].as_u64().is_some_and(|n| n > 0)
                && stream["height"].as_u64().is_some_and(|n| n > 0)
        })
        .ok_or("url_video_stream_missing")?;
    let audio: Vec<_> = streams
        .iter()
        .filter(usable)
        .filter(|stream| stream["codec_type"] == "audio")
        .enumerate()
        .map(|(ordinal, stream)| {
            json!({"ordinal":ordinal, "streamIndex":stream["index"],
            "codec":stream["codec_name"], "language":stream["tags"]["language"]})
        })
        .collect();
    if audio.is_empty() {
        return Err("url_audio_stream_missing");
    }
    Ok(
        json!({"durationSeconds":duration, "audioTracks":audio, "video":
        {"width":video["width"], "height":video["height"], "codec":video["codec_name"]}}),
    )
}

#[cfg(test)]
mod media_progress_tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn reports_per_stream_bytes_and_mux_timeline() {
        let mut observed = Observations { duration_us: Some(1_000_000), ..Observations::default() };
        let events = RefCell::new(Vec::new());
        let receive = |phase: &str, details: Value| events.borrow_mut().push((phase.to_owned(), details));
        for line in [
            "OPENCC_DOWNLOAD\t\"137\"\t\"avc1\"\t\"none\"\t{\"status\":\"downloading\",\"downloaded_bytes\":50,\"total_bytes\":200}",
            "OPENCC_DOWNLOAD\t\"137\"\t\"avc1\"\t\"none\"\t{\"status\":\"finished\",\"total_bytes\":200}",
            "OPENCC_DOWNLOAD\t\"140\"\t\"none\"\t\"mp4a\"\t{\"status\":\"downloading\",\"downloaded_bytes\":4,\"total_bytes_estimate\":20}",
            "OPENCC_DOWNLOAD\t\"140\"\t\"none\"\t\"mp4a\"\t{\"status\":\"downloading\",\"downloaded_bytes\":8,\"fragment_index\":2,\"fragment_count\":5}",
            "OPENCC_POSTPROCESS\t{\"status\":\"started\",\"postprocessor\":\"Merger\"}",
            "out_time_us=432000",
        ] {
            observed.receive(line.as_bytes(), true, "video-id", &receive).unwrap();
        }
        let events = events.into_inner();
        assert_eq!(events[0].1["streamKind"], "video");
        assert_eq!(events[0].1["streamTotalBytes"], 200);
        assert_eq!(events[1].1["streamDownloadedBytes"], 200);
        assert_eq!(events[2].1["streamKind"], "audio");
        assert_eq!(events[2].1["streamDownloadedBytes"], 4);
        assert_eq!(events[2].1["downloadedBytes"], 204);
        assert_eq!(events[2].1["streamTotalEstimated"], true);
        assert_eq!(events[3].1["streamFragmentsTotal"], 5);
        assert_eq!(events[5].0, "merging");
        assert_eq!(events[5].1["mediaTimeUs"], 432_000);
        assert_eq!(events[5].1["mediaDurationUs"], 1_000_000);
    }
}
