use crate::{audio::file_sha256, url_media::process, SourceContext, WorkerManager};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    fs::{self, File},
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
};
use tauri::{http, Emitter, Manager, State};
#[path = "stem_resources.rs"]
mod stem_resources;

const IDS: [&str; 7] = [
    "lead_vocals",
    "backing_vocals",
    "guitar",
    "bass",
    "drums",
    "piano",
    "other",
];
const FILES: [&str; 7] = [
    "01_lead.wav",
    "02_backing.wav",
    "03_guitar.wav",
    "04_bass.wav",
    "05_drums.wav",
    "06_piano.wav",
    "07_other.wav",
];

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelRoute {
    id: String,
    #[serde(default)]
    model_key: Option<String>,
    label: String,
    backend: String,
    #[serde(default)]
    accuracy: Option<f64>,
    #[serde(default)]
    speed: Option<f64>,
    bundle: String,
    bundle_sha256: String,
}

impl ModelRoute {
    fn model_key(&self) -> &str {
        self.model_key.as_deref().unwrap_or(&self.id)
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Runtime {
    schema: String,
    executable_sha256: String,
    data_root: PathBuf,
    downloads_sha256: Option<String>,
    enhancement: Option<Value>,
    models: Vec<ModelRoute>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Selection {
    model: String,
    #[serde(skip)]
    download_source: String,
    selected: Vec<String>,
    audio_track: u16,
    clip_start_ms: u64,
    clip_end_ms: Option<u64>,
    #[serde(default)]
    enhance: bool,
}

#[derive(Default)]
pub struct StemManager {
    active: Mutex<Option<(String, Arc<AtomicBool>)>>,
    latest: Mutex<Option<Arc<StemResult>>>,
}

struct StemResult {
    request_id: String,
    name: String,
    root: PathBuf,
    files: Vec<(String, String)>,
    needs_original_confirmation: AtomicBool,
}

impl Drop for StemResult {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

struct Running(Arc<StemManager>, Arc<AtomicBool>);

impl Drop for Running {
    fn drop(&mut self) {
        if let Ok(mut active) = self.0.active.lock() {
            if active
                .as_ref()
                .is_some_and(|(_, flag)| Arc::ptr_eq(flag, &self.1))
            {
                *active = None;
            }
        }
    }
}

struct Unpublished(Option<PathBuf>);
impl Drop for Unpublished {
    fn drop(&mut self) {
        if let Some(path) = self.0.as_ref() {
            let _ = fs::remove_dir_all(path);
        }
    }
}

fn runtime() -> Result<(PathBuf, Runtime), String> {
    let binary = std::env::current_exe().map_err(|e| e.to_string())?;
    let folder = binary
        .parent()
        .ok_or("Stem Separation resources could not be located.")?;
    let installed = folder.join(if cfg!(windows) {
        "stem-separation"
    } else {
        "../Resources/stem-separation"
    });
    let raw = fs::read(installed.join("runtime.json"))
        .map_err(|_| "Stem Separation resources are not installed.")?;
    let mut runtime: Runtime =
        serde_json::from_slice(&raw).map_err(|_| "Stem Separation resources could not be read.")?;
    if runtime.schema != "OpenCC.StemRuntime/1" {
        return Err("Stem Separation resources are incompatible.".into());
    }
    runtime.data_root = runtime_data_root(&installed, &runtime.data_root)?;
    let exe = installed.join(if cfg!(windows) {
        "opencc-stem-worker.exe"
    } else {
        "opencc-stem-worker"
    });
    if !exe.is_file() || !runtime.data_root.is_dir() {
        return Err("Stem Separation resources are not installed.".into());
    }
    Ok((exe, runtime))
}

fn runtime_data_root(installed: &Path, configured: &Path) -> Result<PathBuf, String> {
    if configured.is_absolute() {
        return Ok(configured.to_path_buf());
    }
    if configured.as_os_str().is_empty()
        || configured
            .components()
            .any(|part| !matches!(part, std::path::Component::Normal(_)))
    {
        return Err("Stem Separation resources are incompatible.".into());
    }
    let installed = installed
        .canonicalize()
        .map_err(|_| "Stem Separation resources are not installed.")?;
    let candidate = installed
        .join(configured)
        .canonicalize()
        .map_err(|_| "Stem Separation resources are not installed.")?;
    if !candidate.starts_with(installed) {
        return Err("Stem Separation resources are incompatible.".into());
    }
    Ok(candidate)
}

#[tauri::command]
pub async fn list_stem_models() -> Result<Vec<Value>, String> {
    tauri::async_runtime::spawn_blocking(stem_models).await
        .map_err(|_| "Stem Separation resources could not be read.".to_owned())?
}

fn stem_models() -> Result<Vec<Value>, String> {
    let (_, runtime) = runtime()?;
    let can_enhance = runtime.enhancement.is_some();
    let models = runtime.models.into_iter();
    #[cfg(windows)]
    let has_cuda = crate::compute_device::cuda_device_count() > 0;
    #[cfg(windows)]
    let models = models.filter(|route| route.backend != "CUDA" || has_cuda);
    Ok(models
        .map(|route| {
            json!({
                "id": route.id, "modelKey": route.model_key(), "label": route.label, "backend": route.backend,
                "accuracy": route.accuracy, "speed": route.speed, "canEnhance": can_enhance,
            })
        })
        .collect())
}

fn source_path(context: &SourceContext, requested: &str) -> Result<String, String> {
    let source = context
        .0
        .snapshot()
        .ok_or("The media source is unavailable.")?;
    let session = source["sessionId"]
        .as_str()
        .ok_or("The media session is unavailable.")?;
    if source.pointer("/media/filePath").and_then(Value::as_str) != Some(requested)
        || !Path::new(requested).is_file()
    {
        return Err("The selected media file has changed.".into());
    }
    Ok(session.to_owned())
}

#[tauri::command]
pub async fn start_stem_separation(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    manager: State<'_, Arc<StemManager>>,
    worker: State<'_, WorkerManager>,
    context: State<'_, SourceContext>,
    media_path: String,
    request_id: String,
    selection: Selection,
) -> Result<Value, String> {
    if !crate::worker::valid_id(&request_id) {
        return Err("The separation request is invalid.".into());
    }
    let session = source_path(&context, &media_path)?;
    let manager = Arc::clone(manager.inner());
    let ticket = Arc::new(AtomicBool::new(false));
    {
        let mut active = manager
            .active
            .lock()
            .map_err(|_| "Stem Separation could not start.")?;
        if active.is_some() {
            return Err("A separation job is already running.".into());
        }
        *active = Some((request_id.clone(), Arc::clone(&ticket)));
    }
    let token = Running(Arc::clone(&manager), ticket);
    let tools = worker.0.clone();
    let context = context.0.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let (exe, installed) = runtime()?;
        let mut selection = selection;
        if installed.downloads_sha256.is_some() {
            let sources = tools.sources("read".into())?;
            selection.download_source = sources.pointer("/status/mode").and_then(Value::as_str)
                .unwrap_or("auto").to_owned();
        }
        let model = installed
            .models
            .iter()
            .find(|x| x.id == selection.model)
            .ok_or("Choose an available separation model.")?;
        if file_sha256(&exe)? != installed.executable_sha256 {
            return Err("Stem Separation resources did not pass verification.".into());
        }
        let _ = window.emit(
            "opencc-stem-progress",
            json!({"requestId":request_id,"phase":"prepare"}),
        );
        if token.1.load(Ordering::Acquire) {
            return Err("Separation cancelled.".into());
        }
        let receipt = tools.ensure_media_tool(session.clone(), request_id.clone())?;
        let lease = receipt["leaseId"]
            .as_str()
            .ok_or("The media tool was not prepared.")?
            .to_owned();
        let path = receipt["path"]
            .as_str()
            .ok_or("The media tool was not prepared.");
        let snapshot = SourceContext(context);
        let result = (|| {
            if source_path(&snapshot, &media_path)? != session {
                return Err("The media session has changed.".into());
            }
            run(
                &app,
                &window,
                &token,
                &request_id,
                &media_path,
                path?,
                &selection,
                model,
                &installed,
                &exe,
            )
        })();
        let _ = tools.release_media_tool(&lease);
        result
    })
    .await
    .map_err(|_| "The separation job stopped unexpectedly.".to_owned())?
}

#[tauri::command]
pub fn cancel_stem_separation(
    manager: State<'_, Arc<StemManager>>,
    worker: State<'_, WorkerManager>,
    context: State<'_, SourceContext>,
    request_id: String,
) -> Result<(), String> {
    let active = manager
        .active
        .lock()
        .map_err(|_| "Could not cancel separation.")?;
    if let Some((_, flag)) = active.as_ref().filter(|(id, _)| id == &request_id) {
        flag.store(true, Ordering::Release);
        if let Some(session) = context
            .0
            .snapshot()
            .as_ref()
            .and_then(|s| s["sessionId"].as_str())
        {
            let _ = worker.0.cancel_media_tool(session, &request_id);
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn run(
    app: &tauri::AppHandle,
    window: &tauri::WebviewWindow,
    token: &Running,
    request: &str,
    source: &str,
    ffmpeg: &str,
    selection: &Selection,
    model: &ModelRoute,
    installed: &Runtime,
    exe: &Path,
) -> Result<Value, String> {
    if token.1.load(Ordering::Acquire) {
        return Err("Separation cancelled.".into());
    }
    let root = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "The application data folder is unavailable.")?
        .join("stems");
    fs::create_dir_all(&root).map_err(|_| "Could not create the separation working folder.")?;
    let work = root.join(uuid::Uuid::new_v4().to_string());
    fs::create_dir(&work).map_err(|_| "Could not create the separation working folder.")?;
    let mut uncommitted = Unpublished(Some(work.clone()));
    let resource_root = if let Some(digest) = &installed.downloads_sha256 {
        #[cfg(windows)]
        let default_directory = crate::worker::default_model_directory;
        #[cfg(target_os = "macos")]
        let default_directory = crate::runtime_paths::default_model_directory;
        let cache = crate::folder_preferences::active_model_directory().map(Ok).unwrap_or_else(default_directory)?;
        stem_resources::prepare(&installed.data_root, digest, &cache, &work, &model.id, selection.enhance,
            token, &selection.download_source, |name, received, total| {
                let _ = window.emit("opencc-stem-progress", json!({"requestId":request, "phase":"download",
                    "resource":name.split('/').next_back(), "received":received, "total":total}));
            })?
    } else {
        installed.data_root.clone()
    };
    let out = work.join("tracks");
    let job = work.join("request.json");
    let enhancement = if selection.enhance {
        Some(
            installed
                .enhancement
                .as_ref()
                .ok_or("48 kHz enhancement resources are not installed.")?,
        )
    } else {
        None
    };
    let spec = json!({
        "dataRoot": resource_root, "bundle": model.bundle, "bundleSha256": model.bundle_sha256,
        "media": source, "ffmpeg": ffmpeg, "audioTrack": selection.audio_track, "clipStartMs": selection.clip_start_ms,
        "clipEndMs": selection.clip_end_ms, "model": model.model_key(), "selected": selection.selected, "output": out, "enhancement": enhancement,
    });
    fs::write(
        &job,
        serde_json::to_vec(&spec).map_err(|_| "The separation request is invalid.")?,
    )
    .map_err(|_| "Could not write the separation request.")?;
    let job = job
        .to_str()
        .ok_or("This media path is not supported.")?
        .to_owned();
    process::run(exe, &[job], &work, &token.1, process::Options::separation(), |activity| {
        if let process::Activity::Line { bytes, stderr: false } = activity {
            if let Ok(frame) = serde_json::from_slice::<Value>(bytes) {
                let phase = frame["phase"].as_str();
                if matches!(phase, Some("decode" | "separate" | "output" | "enhance")) {
                    let _ = window.emit("opencc-stem-progress", json!({
                        "requestId":request,"phase":phase,
                        "chunk":frame.pointer("/activity/index"),"chunks":frame.pointer("/activity/total"),
                    }));
                }
            }
        }
        Ok(())
    }).map_err(|_| if token.1.load(Ordering::Acquire) {
        "Separation cancelled."
    } else {
        "Separation failed. Check the chosen audio track and installed model."
    })?;
    if token.1.load(Ordering::Acquire) {
        return Err("Separation cancelled.".into());
    }
    let manifest: Value = serde_json::from_slice(
        &fs::read(out.join("stems.json")).map_err(|_| "The separation result is unavailable.")?,
    )
    .map_err(|_| "The separation result is invalid.")?;
    if manifest["schema"] != "OpenCC.Stems/1" {
        return Err("The separation result is invalid.".into());
    }
    let mut files = Vec::new();
    for row in manifest["tracks"]
        .as_array()
        .ok_or("The separation result is invalid.")?
    {
        let id = row["id"]
            .as_str()
            .ok_or("The separation result is invalid.")?;
        let index = IDS
            .iter()
            .position(|value| *value == id)
            .ok_or("The separation result is invalid.")?;
        let file = FILES[index];
        if row["file"] != file
            || !out.join(file).is_file()
            || files.iter().any(|(existing, _)| existing == id)
        {
            return Err("The separation result is invalid.".into());
        }
        files.push((id.to_owned(), file.to_owned()));
    }
    if files.len() != selection.selected.len() + 1
        || !files.iter().any(|(id, _)| id == "other")
        || !selection
            .selected
            .iter()
            .all(|selected| files.iter().any(|(id, _)| id == selected))
    {
        return Err("The separation result is incomplete.".into());
    }
    let title = Path::new(source)
        .file_stem()
        .and_then(|v| v.to_str())
        .unwrap_or("OpenCC")
        .to_owned();
    let enhanced = manifest["enhancement"]["applied"] == true;
    let rate = manifest["audio"]["sampleRate"].as_u64();
    if manifest["enhancement"]["requested"] != selection.enhance
        || enhanced && !selection.enhance
        || rate != Some(if enhanced { 48000 } else { 44100 })
    {
        return Err("The separation output rate is invalid.".into());
    }
    let needs_confirmation = selection.enhance && !enhanced;
    let result = Arc::new(StemResult {
        needs_original_confirmation: AtomicBool::new(needs_confirmation),
        request_id: request.to_owned(),
        name: title,
        root: work,
        files,
    });
    // The result now owns the job directory and removes it when discarded.
    uncommitted.0 = None;
    *token
        .0
        .latest
        .lock()
        .map_err(|_| "The separation result is unavailable.")? = Some(result);
    Ok(
        json!({"id":request, "audio": manifest["audio"], "tracks":manifest["tracks"], "enhancement":manifest["enhancement"], "needsOriginalConfirmation": needs_confirmation}),
    )
}

fn current_result(manager: &StemManager, id: &str) -> Option<Arc<StemResult>> {
    manager
        .latest
        .lock()
        .ok()?
        .as_ref()
        .filter(|result| result.request_id == id)
        .cloned()
}

#[tauri::command]
pub fn discard_stem_result(manager: State<'_, Arc<StemManager>>, request_id: String) {
    if let Ok(mut latest) = manager.latest.lock() {
        if latest
            .as_ref()
            .is_some_and(|result| result.request_id == request_id)
        {
            *latest = None;
        }
    }
}

#[tauri::command]
pub fn accept_original_stems(
    manager: State<'_, Arc<StemManager>>,
    request_id: String,
) -> Result<(), String> {
    let result = current_result(manager.inner(), &request_id)
        .ok_or("The separation result is unavailable.")?;
    result
        .needs_original_confirmation
        .store(false, Ordering::Release);
    Ok(())
}


#[tauri::command]
pub async fn send_stem_result(
    manager: State<'_, Arc<StemManager>>,
    request_id: String,
    target: crate::stem_delivery::Target,
) -> Result<&'static str, &'static str> {
    let result = current_result(manager.inner(), &request_id).ok_or("unavailable")?;
    if result.needs_original_confirmation.load(Ordering::Acquire) {
        return Err("confirmOriginal");
    }
    tauri::async_runtime::spawn_blocking(move || {
        crate::stem_delivery::send(&result.request_id, &result.name, &result.root, &result.files, &target)
    })
    .await
    .map_err(|_| "unavailable")?
}

#[tauri::command]
pub async fn save_stem_result(
    window: tauri::WebviewWindow,
    manager: State<'_, Arc<StemManager>>,
    request_id: String,
    title: String,
) -> Result<Option<String>, String> {
    let result = current_result(manager.inner(), &request_id)
        .ok_or("The separation result is unavailable.")?;
    if result.needs_original_confirmation.load(Ordering::Acquire) {
        return Err("Confirm that you want the original 44.1 kHz stems.".into());
    }
    #[cfg(windows)]
    let folder = {
        let owner = window
            .hwnd()
            .map_err(|_| "The OpenCC window is unavailable.")?
            .0 as isize;
        tauri::async_runtime::spawn_blocking(move || crate::export::choose_folder(owner, title))
            .await
            .map_err(|_| "Could not open the folder picker.")??
    };
    #[cfg(not(windows))]
    let folder = {
        let (tx, rx) = std::sync::mpsc::channel();
        window
            .run_on_main_thread(move || {
                let _ = tx.send(crate::export::choose_folder(title));
            })
            .map_err(|_| "Could not open the folder picker.")?;
        tauri::async_runtime::spawn_blocking(move || rx.recv())
            .await
            .map_err(|_| "Could not open the folder picker.")?
            .map_err(|_| "Could not open the folder picker.")??
    };
    let Some(folder) = folder else {
        return Ok(None);
    };
    tauri::async_runtime::spawn_blocking(move || save_tracks(&result, &folder))
        .await
        .map_err(|_| "Could not save the separated tracks.".to_owned())?
        .map(Some)
}

fn save_tracks(result: &StemResult, folder: &Path) -> Result<String, String> {
    let base = format!("{} - Stems", result.name);
    let temporary = folder.join(format!(".OpenCC-{}", uuid::Uuid::new_v4()));
    fs::create_dir(&temporary).map_err(|_| "Could not create the output folder.")?;
    let _cleanup = Unpublished(Some(temporary.clone()));
    for (id, file) in &result.files {
        fs::copy(
            result.root.join("tracks").join(file),
            temporary.join(format!("{id}.wav")),
        )
        .map_err(|_| "Could not save the separated tracks.")?;
    }
    for number in 1..=100 {
        let target = folder.join(if number == 1 {
            base.clone()
        } else {
            format!("{base} ({number})")
        });
        if target.exists() {
            continue;
        }
        match fs::rename(&temporary, &target) {
            Ok(()) => return Ok(target.to_string_lossy().into_owned()),
            Err(_) if target.exists() => continue,
            Err(_) => return Err("Could not publish the separated tracks.".into()),
        }
    }
    Err("Could not find an unused output folder name.".into())
}

pub fn audio_response(
    manager: &StemManager,
    request: http::Request<Vec<u8>>,
) -> http::Response<Vec<u8>> {
    let missing = || {
        http::Response::builder()
            .status(404)
            .body(Vec::new())
            .unwrap()
    };
    let mut path = request.uri().path().trim_start_matches('/').split('/');
    let (Some(id), Some(track), None) = (path.next(), path.next(), path.next()) else {
        return missing();
    };
    let Some(result) = current_result(manager, id) else {
        return missing();
    };
    let Some((_, name)) = result.files.iter().find(|(key, _)| key == track) else {
        return missing();
    };
    let Ok(mut file) = File::open(result.root.join("tracks").join(name)) else {
        return missing();
    };
    let Ok(metadata) = file.metadata() else {
        return missing();
    };
    let length = metadata.len();
    let range = request
        .headers()
        .get(http::header::RANGE)
        .and_then(|v| v.to_str().ok());
    let mut builder = http::Response::builder()
        .header("Content-Type", "audio/wav")
        .header("Accept-Ranges", "bytes")
        .header("Cache-Control", "no-store");
    if request.method() == http::Method::HEAD {
        return builder
            .header("Content-Length", length)
            .body(Vec::new())
            .unwrap();
    }
    const MAX_BODY: u64 = 2 * 1024 * 1024;
    let (start, end) = match range {
        Some(raw) => match raw.strip_prefix("bytes=").and_then(|s| s.split_once('-')) {
            Some(("", last)) => match last.parse::<u64>() {
                Ok(size) if size > 0 && length > 0 => {
                    (length.saturating_sub(size.min(MAX_BODY)), length - 1)
                }
                _ => {
                    return builder
                        .status(416)
                        .header("Content-Range", format!("bytes */{length}"))
                        .body(Vec::new())
                        .unwrap()
                }
            },
            Some((first, last)) => match (
                first.parse::<u64>(),
                if last.is_empty() {
                    Some(length.saturating_sub(1))
                } else {
                    last.parse::<u64>().ok()
                },
            ) {
                (Ok(first), Some(last)) if first < length && last >= first => (
                    first,
                    last.min(length - 1).min(first.saturating_add(MAX_BODY - 1)),
                ),
                _ => {
                    return builder
                        .status(416)
                        .header("Content-Range", format!("bytes */{length}"))
                        .body(Vec::new())
                        .unwrap()
                }
            },
            _ => {
                return builder
                    .status(416)
                    .header("Content-Range", format!("bytes */{length}"))
                    .body(Vec::new())
                    .unwrap()
            }
        },
        None if length > 0 => (0, length.min(MAX_BODY) - 1),
        None => return missing(),
    };
    let size = end - start + 1;
    if range.is_some() || size < length {
        builder = builder
            .status(206)
            .header("Content-Range", format!("bytes {start}-{end}/{length}"));
    }
    let mut bytes = vec![0; size as usize];
    if file.seek(SeekFrom::Start(start)).is_err() || file.read_exact(&mut bytes).is_err() {
        return missing();
    }
    builder.header("Content-Length", size).body(bytes).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installed_stem_resources_resolve_inside_the_runtime_kit() {
        let kit = std::env::temp_dir().join(format!("opencc-stem-kit-{}", uuid::Uuid::new_v4()));
        let _cleanup = Unpublished(Some(kit.clone()));
        let data = kit.join("data");
        fs::create_dir_all(&data).unwrap();
        assert_eq!(
            runtime_data_root(&kit, Path::new("data")).unwrap(),
            data.canonicalize().unwrap()
        );
        assert!(runtime_data_root(&kit, Path::new("../data")).is_err());
        assert!(runtime_data_root(&kit, Path::new("")).is_err());
        assert!(runtime_data_root(&kit, Path::new("missing")).is_err());
    }
}
