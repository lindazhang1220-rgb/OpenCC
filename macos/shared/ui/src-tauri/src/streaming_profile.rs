use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::{atomic::{AtomicBool, Ordering}, Arc, Mutex, OnceLock},
};
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

const NEMOTRON: &str = "nemotron-3.5-asr-streaming-0.6b";
const ORUKEET: &str = "orukeet";
const RUMBLE: &str = "rumble-2-flash";
const LIVE_WINDOW: &str = "opencc-live";
const RESOURCE_WORKER: &str = "resource/opencc-se-worker";
const QWEN_METAL_RUNTIME: &[&str] = &[
    "qwen3-asr/metal/OpenCC.Streaming.Worker",
    "qwen3-asr/metal/libopencc_engine.0.dylib",
    "qwen3-asr/metal/libopencc_quickasr_decoder.dylib",
    "qwen3-asr/metal/libopencc_frozen_qwen_session.dylib",
];

struct Model {
    id: &'static str,
    name: &'static str,
    precision: Option<&'static str>,
    assets: Option<&'static str>,
    runtime: &'static [&'static str],
}

const MODELS: &[Model] = &[
    Model { id: NEMOTRON, name: "Nemotron 3.5 Streaming 0.6B", precision: None,
        assets: Some(include_str!("../../../../../integrations/streaming/nemotron_resources.json")),
        runtime: &["metal/OpenCC.Streaming.Worker", "metal/libopencc_engine.0.dylib"] },
    Model { id: RUMBLE, name: "Rumble-2-Flash", precision: Some("INT8"),
        assets: Some(include_str!("../../../../../integrations/streaming/rumble_resources.json")),
        runtime: &["rumble-2-flash/metal/OpenCC.Streaming.Worker", "rumble-2-flash/metal/libopencc_engine.0.dylib",
                   "rumble-2-flash/metal/libopencc_quickasr_decoder.dylib", "rumble-2-flash/metal/libopencc_rumble_session.dylib"] },
    Model { id: "qwen3-asr-0.6b", name: "Qwen3-ASR 0.6B", precision: Some("INT8"), assets: None, runtime: QWEN_METAL_RUNTIME },
    Model { id: "qwen3-asr-1.7b", name: "Qwen3-ASR 1.7B", precision: Some("INT8"), assets: None, runtime: QWEN_METAL_RUNTIME },
    Model { id: ORUKEET, name: "Orukeet r3", precision: Some("Q8_0"),
        assets: Some(include_str!("../../../../../integrations/streaming/orukeet_resources.json")),
        runtime: &["orukeet/metal/OpenCC.Streaming.Worker", "orukeet/metal/libopencc_engine.0.dylib",
                   "orukeet/metal/libaudiocpp.0.dylib"] },
];

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Asset { file_name: String, bytes: u64, sha256: String }

#[derive(Deserialize)]
struct ModelAssets { weights: Asset, sidecars: Vec<Asset> }

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct QwenAssets {
    weights: BTreeMap<String, Asset>,
    controller_assets: BTreeMap<String, Vec<Asset>>,
}

#[derive(Deserialize)]
struct RuntimeFile { path: String, bytes: u64, sha256: String }

#[derive(Deserialize)]
struct RuntimeLock { schema: String, files: Vec<RuntimeFile> }

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    version: u32,
    model_id: String,
    language: String,
    native_language: String,
    device: String,
    precision: Option<String>,
    weights: PathBuf,
}

struct Download { id: String, cancelled: Arc<AtomicBool> }
static DOWNLOAD: Mutex<Option<Download>> = Mutex::new(None);

pub(crate) fn preparing() -> bool {
    DOWNLOAD.lock().map_or(true, |task| task.is_some())
}

fn runtime_root() -> Result<PathBuf, String> {
    let contents = crate::runtime_paths::bundle_contents()?;
    let runtime = contents.join("Resources/streaming");
    let canonical = runtime.canonicalize().map_err(|_| "OpenCC Live is unavailable in this installation")?;
    if canonical != runtime { return Err("Invalid OpenCC Live runtime location".into()); }
    Ok(runtime)
}

fn runtime_lock(root: &Path) -> Result<RuntimeLock, String> {
    let bytes = fs::read(root.join("runtime-lock.json")).map_err(|_| "OpenCC Live runtime is unavailable")?;
    if bytes.len() > 64 * 1024 { return Err("Invalid OpenCC Live runtime lock".into()); }
    let lock: RuntimeLock = serde_json::from_slice(&bytes).map_err(|_| "Invalid OpenCC Live runtime lock")?;
    if lock.schema != "OpenCC.MacMetalRuntime/1" { return Err("Invalid OpenCC Live runtime version".into()); }
    Ok(lock)
}

fn file_matches_size(path: &Path, bytes: u64) -> bool {
    fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_file() && metadata.len() == bytes)
}

fn runtime_files(root: &Path, lock: &RuntimeLock, files: &[&str]) -> Option<Vec<(PathBuf, String)>> {
    if files.is_empty() { return None; }
    files.iter().map(|name| {
        let mut matches = lock.files.iter().filter(|file| &file.path == name);
        let identity = matches.next()?;
        let path = root.join(name);
        if matches.next().is_some() || !file_matches_size(&path, identity.bytes)
            || path.canonicalize().ok().as_ref() != Some(&path) { return None; }
        Some((path, identity.sha256.clone()))
    }).collect()
}

fn cache_directory() -> Result<PathBuf, String> {
    let configuration = crate::runtime_paths::configuration_for(true)?;
    configuration.get("cacheDirectory").and_then(Value::as_str).map(PathBuf::from)
        .ok_or_else(|| "OpenCC model cache is unavailable".into())
}

fn model_for(id: &str) -> Result<&'static Model, String> {
    MODELS.iter().find(|model| model.id == id).ok_or_else(|| "Unknown OpenCC Live model".into())
}

fn assets(model: &Model) -> Result<ModelAssets, String> {
    if let Some(manifest) = model.assets {
        return serde_json::from_str(manifest).map_err(|_| "Invalid OpenCC Live model assets".into());
    }
    let mut qwen: QwenAssets = serde_json::from_str(include_str!(
        "../../../../../integrations/streaming/qwen_resources.json"
    )).map_err(|_| "Invalid Qwen model assets")?;
    Ok(ModelAssets {
        weights: qwen.weights.remove(model.id).ok_or("Missing Qwen weight identity")?,
        sidecars: qwen.controller_assets.remove(model.id).ok_or("Missing Qwen controller asset identities")?,
    })
}

fn asset_paths(cache: &Path, model: &Model, assets: &ModelAssets) -> Option<Vec<(PathBuf, String)>> {
    // The Mac resource Worker keys single-file assets by digest and multi-file
    // checkpoints by model ID. The offline Orukeet checkpoint is not Live r3.
    let key = if assets.sidecars.is_empty() { assets.weights.sha256.as_str() } else { model.id };
    let folder = cache.join("models").join(key);
    if folder.canonicalize().ok().as_ref() != Some(&folder) { return None; }
    std::iter::once(&assets.weights).chain(assets.sidecars.iter()).map(|pin| {
        let path = folder.join(&pin.file_name);
        file_matches_size(&path, pin.bytes).then(|| (path, pin.sha256.clone()))
    }).collect()
}

fn languages(model: &Model) -> Vec<&'static str> {
    // The buffered Orukeet session auto-detects. It has no forced language prompt.
    if model.id == ORUKEET { return vec!["auto"]; }
    let (definitions, prefix) = if model.id == NEMOTRON {
        (include_str!("../../../../../integrations/streaming/nemotron_languages.def"), "OPENCC_NEMOTRON_LANGUAGE(\"")
    } else {
        (include_str!("../../../../../integrations/streaming/qwen_languages.def"), "OPENCC_QWEN_LANGUAGE(\"")
    };
    definitions.lines().filter_map(|line| line.strip_prefix(prefix))
        .filter_map(|line| line.split_once("\",").map(|(locale, _)| locale)).collect()
}

fn native_language(model: &Model, language: &str) -> Option<String> {
    let supported = languages(model);
    if supported.contains(&language) { return Some(language.to_owned()); }
    let routing: Value = serde_json::from_str(include_str!("../../../../../integrations/streaming/language-routing.json")).ok()?;
    let native = routing.get(model.id)?.get(language)?.as_str()?;
    supported.contains(&native).then(|| native.to_owned())
}

fn profile_path() -> Result<PathBuf, String> {
    Ok(crate::runtime_paths::user_directory()?.join("streaming/profile.json"))
}

#[tauri::command]
pub async fn get_streaming_profile() -> Result<Option<Profile>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let path = profile_path()?;
        let metadata = match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.is_file() && metadata.len() <= 64 * 1024 => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            _ => return Err("Invalid OpenCC Live profile".to_owned()),
        };
        let bytes = fs::read(&path).map_err(|error| error.to_string())?;
        if bytes.len() as u64 != metadata.len() { return Err("OpenCC Live profile changed during read".into()); }
        let saved: Profile = serde_json::from_slice(&bytes).map_err(|_| "Invalid OpenCC Live profile")?;
        let Ok(model) = model_for(&saved.model_id) else { return Ok(None); };
        if (model.id == ORUKEET && saved.precision.as_deref() != model.precision)
            || (model.id.starts_with("qwen3-asr-") && saved.precision.as_deref().is_some_and(|p| p != "INT8")) {
            return Ok(None);
        }
        let root = runtime_root()?;
        let weights = assets(model).ok().and_then(|pins| asset_paths(&cache_directory().ok()?, model, &pins));
        let available = saved.version == 1 && saved.device == "metal"
            && native_language(model, &saved.language).as_deref() == Some(saved.native_language.as_str())
            && runtime_files(&root, &runtime_lock(&root)?, model.runtime).is_some()
            && weights.is_some_and(|files| files[0].0 == saved.weights);
        Ok(available.then_some(saved))
    }).await.map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn streaming_models() -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let root = runtime_root()?;
        let lock = runtime_lock(&root)?;
        let cache = cache_directory()?;
        Ok(Value::Array(MODELS.iter().map(|model| {
            let installed = runtime_files(&root, &lock, model.runtime).is_some();
            let cached = installed && assets(model).ok().and_then(|pins| asset_paths(&cache, model, &pins)).is_some();
            let devices = if installed { &["metal"][..] } else { &[][..] };
            json!({ "id": model.id, "name": model.name, "precision": model.precision,
                    "languages": languages(model), "devices": devices,
                    "hasCachedWeights": cached })
        }).collect()))
    }).await.map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn set_streaming_options(window: WebviewWindow, model_id: String, language: String, device: String) -> Result<Profile, String> {
    if !is_live_window(&window) || device != "metal" { return Err("OpenCC Live Metal is unavailable".into()); }
    tauri::async_runtime::spawn_blocking(move || save_metal_profile(model_id, language))
        .await.map_err(|error| error.to_string())?
}

#[path = "../../../../../integrations/streaming/verified_assets.rs"]
mod verified_assets;

// Keep the successful verification as a single parallel pass. Only on
// failure distinguish a broken installation from a missing model cache.
fn verify_selection(files: &[(PathBuf, String)], runtime_count: usize) -> Result<(), String> {
    verified_assets::verify(files).map_err(|_| {
        if verified_assets::verify(&files[..runtime_count]).is_ok() {
            "live_model_unavailable".into()
        } else {
            "live_runtime".into()
        }
    })
}

fn save_metal_profile(model_id: String, language: String) -> Result<Profile, String> {
    let model = model_for(&model_id)?;
    let native_language = native_language(model, &language).ok_or("This model does not support the selected language")?;
    let root = runtime_root()?;
    let mut files = runtime_files(&root, &runtime_lock(&root)?, model.runtime).ok_or("Metal runtime unavailable")?;
    let weights = asset_paths(&cache_directory()?, model, &assets(model)?).ok_or("live_model_unavailable")?;
    let profile = Profile { version: 1, model_id, language, native_language, device: "metal".into(),
                            precision: model.precision.map(str::to_owned), weights: weights[0].0.clone() };
    let runtime_count = files.len();
    files.extend(weights);
    verify_selection(&files, runtime_count)?;
    let path = profile_path()?;
    let parent = path.parent().ok_or("Live settings directory unavailable")?;
    fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    if parent.canonicalize().ok().as_deref() != Some(parent) { return Err("Invalid Live settings location".into()); }
    let pending = parent.join(format!("{}.tmp", uuid::Uuid::new_v4()));
    use std::os::unix::fs::OpenOptionsExt;
    let mut file = OpenOptions::new().write(true).create_new(true).mode(0o600).open(&pending).map_err(|error| error.to_string())?;
    let write = (|| -> Result<(), String> {
        serde_json::to_writer(&mut file, &profile).map_err(|error| error.to_string())?;
        file.flush().and_then(|_| file.sync_all()).map_err(|error| error.to_string())?;
        fs::rename(&pending, &path).map_err(|error| error.to_string())
    })();
    if write.is_err() { let _ = fs::remove_file(pending); }
    write?;
    Ok(profile)
}

// Reconstruct the command from the saved selection and the shipped manifest.
// Never accept a Worker path, controller directory or weights from the webview.
pub(crate) fn playback_command(id: &str, language: &str, session: i64) -> Result<std::process::Command,String> {
    let model = model_for(id)?;
    let native = native_language(model, language).ok_or("live_language")?;
    let root = runtime_root()?;
    let mut files = runtime_files(&root, &runtime_lock(&root)?, model.runtime).ok_or("live_runtime")?;
    let weights = asset_paths(&cache_directory()?, model, &assets(model)?).ok_or("live_model_unavailable")?;
    let saved: Profile = serde_json::from_slice(&fs::read(profile_path()?).map_err(|_| "live_profile")?)
        .map_err(|_| "live_profile")?;
    if saved.model_id != id || saved.version != 1 || saved.language != language || saved.native_language != native ||
        saved.device != "metal" || saved.weights != weights[0].0 ||
        (saved.precision.as_deref() != model.precision &&
            !(id.starts_with("qwen3-asr-") && saved.precision.is_none())) {
        return Err("live_profile".into());
    }
    let runtime_count = files.len();
    files.extend(weights);
    verify_selection(&files, runtime_count)?;
    let mut worker = std::process::Command::new(&files[0].0);
    worker.arg(std::process::id().to_string()).arg(session.to_string()).arg(&saved.weights)
        .arg(native).args(["4","metal",id]);
    if id.starts_with("qwen3-asr-") || id == RUMBLE {
        worker.arg(saved.weights.parent().ok_or("live_controller")?);
    }
    Ok(worker)
}

fn model_request(model: &Model, assets: &ModelAssets) -> Value {
    json!({"modelId": model.id, "fileName": assets.weights.file_name, "bytes": assets.weights.bytes,
           "sha256": assets.weights.sha256, "sidecars": assets.sidecars})
}

pub(crate) fn resource_worker() -> Result<PathBuf, String> {
    let root = runtime_root()?;
    let resource = runtime_files(&root, &runtime_lock(&root)?, &[RESOURCE_WORKER]).ok_or("Live model download component unavailable")?;
    let (worker, sha256) = &resource[0];
    if crate::audio::file_sha256(worker)? != *sha256 { return Err("Live resource Worker identity mismatch".into()); }
    Ok(worker.clone())
}

fn run_model_task(action: &str, models: &[Value], cancelled: &AtomicBool, progress: &dyn Fn(Value)) -> Result<(Value, PathBuf), String> {
    let worker = &resource_worker()?;
    let request = serde_json::to_string(models).map_err(|error| error.to_string())?;
    crate::worker::live_model_task(worker, action, &request, cancelled, progress)
}

// A legacy resource Worker cannot apply a private provider preference.
// Confirm the protocol from the pinned component, without downloading.
pub(crate) fn supports_live_sources() -> Result<bool, String> {
    static SUPPORTED: OnceLock<bool> = OnceLock::new();
    if let Some(value) = SUPPORTED.get() { return Ok(*value); }
    let model = model_for(NEMOTRON)?;
    let request = model_request(model, &assets(model)?);
    let (receipt, _) = run_model_task("inspect", &[request], &AtomicBool::new(false), &|_| {})?;
    let supported = receipt["kind"] == "liveModelResources" && receipt["sourceScope"] == "workspace-v1";
    Ok(*SUPPORTED.get_or_init(|| supported))
}

#[tauri::command]
pub async fn live_model_resources() -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(|| {
        // The original four requests must still work on a bundle without the
        // optional Orukeet route. An older resource Worker rejects unknown IDs.
        let root = runtime_root()?;
        let lock = runtime_lock(&root)?;
        let models = MODELS.iter()
            .filter(|model| model.id != ORUKEET || runtime_files(&root, &lock, model.runtime).is_some())
            .map(|model| assets(model).map(|pins| model_request(model, &pins)))
            .collect::<Result<Vec<_>, _>>()?;
        let inspect = |requests: &[Value]| run_model_task("inspect", requests, &AtomicBool::new(false), &|_| {});
        let (receipt, cache) = match inspect(&models) {
            Err(_) if models.iter().any(|row| row["modelId"] == ORUKEET) => {
                let original: Vec<_> = models.into_iter().filter(|row| row["modelId"] != ORUKEET).collect();
                inspect(&original)?
            }
            result => result?,
        };
        if receipt["sourceScope"] != "workspace-v1" && crate::folder_preferences::source_root(&cache, true, false)? != cache {
            return Err("Update OpenCC Live to apply the selected provider".into());
        }
        if receipt["kind"] != "liveModelResources" { return Err("Invalid Live model resource reply".into()); }
        receipt.get("models").filter(|models| models.is_array()).cloned()
            .ok_or_else(|| "Missing Live model resources".into())
    }).await.map_err(|error| error.to_string())?
}

#[path = "../../../../../integrations/streaming/dictation_setup.rs"]
pub(crate) mod dictation_setup;

#[path = "../../../../../integrations/streaming/preparation_feedback.rs"]
pub(crate) mod preparation_feedback;
#[tauri::command]
pub async fn prepare_live_model(app: AppHandle, window: WebviewWindow, operation: String, model_id: String,
    dictation_setup: Option<dictation_setup::DictationSetup>) -> Result<(), String> {
    if !is_live_window(&window) || !uuid::Uuid::parse_str(&operation).is_ok_and(|id| !id.is_nil()) {
        return Err("Invalid Live model download request".into());
    }
    let model = model_for(&model_id)?;
    let pins = assets(model)?;
    if let Some(labels) = &dictation_setup { labels.validate()?; }
    let cancelled = Arc::new(AtomicBool::new(false));
    {
        let mut active = DOWNLOAD.lock().map_err(|_| "Model download unavailable")?;
        if active.is_some() { return Err("A model download is already active".into()); }
        *active = Some(Download { id: operation.clone(), cancelled: cancelled.clone() });
    }
    let notice = match dictation_setup.as_ref().map(|labels| crate::live_playback::show_setup(&operation, labels)).transpose() {
        Ok(key) => key,
        Err(error) => {
            let mut active = DOWNLOAD.lock().map_err(|_| "Model download unavailable")?;
            if active.as_ref().is_some_and(|job| job.id == operation) { *active = None; }
            return Err(error);
        }
    };
    let stopped = cancelled.clone();
    let progress_id = operation.clone();
    let result = tauri::async_runtime::spawn_blocking(move || -> Result<(), String> {
        let root = runtime_root()?;
        if runtime_files(&root, &runtime_lock(&root)?, model.runtime).is_none() { return Err("Metal runtime unavailable".into()); }
        let cache = cache_directory()?;
        if crate::folder_preferences::source_root(&cache, true, false)? != cache && !supports_live_sources()? {
            return Err("Update OpenCC Live to apply the selected provider".into());
        }
        let notify = |frame: &Value| {
            if !cancelled.load(Ordering::Acquire) {
                let _ = app.emit("opencc-live-model-progress",
                    preparation_feedback::activity(&progress_id, model.id, "model", frame));
            }
        };
        notify(&json!({"phase":"checking"}));
        let (receipt, cache) = run_model_task("prepare", &[model_request(model, &pins)], &cancelled,
            &|activity| notify(&activity))?;
        notify(&json!({"phase":"verifying"}));
        let paths = asset_paths(&cache, model, &pins).ok_or("Prepared model is missing from the managed cache")?;
        if receipt["kind"] != "liveModelPrepared" || receipt["modelId"] != model.id || receipt["sha256"] != pins.weights.sha256
            || receipt["bytes"].as_u64() != Some(pins.weights.bytes) || receipt["path"].as_str().map(Path::new) != Some(paths[0].0.as_path()) {
            return Err("Prepared model does not match its published identity".into());
        }
        Ok(())
    }).await;
    if let Ok(mut active) = DOWNLOAD.lock() {
        if active.as_ref().is_some_and(|download| download.id == operation) { *active = None; }
    }
    let result = result.unwrap_or_else(|error| Err(error.to_string()));
    let cancelled = stopped.load(Ordering::Acquire);
    if let (Some(key), Some(labels)) = (notice, dictation_setup) {
        let message = if cancelled { "" } else if result.is_ok() { &labels.ready } else { &labels.failed };
        crate::live_playback::end_setup(&key, message);
    }
    if cancelled { return Err("Cancelled".into()); }
    result
}

#[tauri::command]
pub fn cancel_live_model(operation: String) -> Result<(), String> {
    crate::live_playback::cancel_pending(&operation);
    let active = DOWNLOAD.lock().map_err(|_| "Model download unavailable")?;
    if let Some(download) = active.as_ref().filter(|download| download.id == operation) {
        download.cancelled.store(true, Ordering::Release);
    }
    Ok(())
}

pub(crate) use crate::workspace_entry::is_live_window;
use crate::workspace_entry::{Page, Denied};

pub(crate) fn prompt(page: Page, error: Denied) {
    unsafe extern "C" {
        fn opencc_workspace_alert(title: *const std::ffi::c_char, message: *const std::ffi::c_char);
        fn opencc_system_language(buffer: *mut std::ffi::c_char, capacity: usize);
    }
    let title = if page == Page::Live { c"OpenCC Live" } else { c"OpenCC" };
    let mut buffer = [0 as std::ffi::c_char; 128];
    unsafe { opencc_system_language(buffer.as_mut_ptr(), buffer.len()); }
    let system = unsafe { std::ffi::CStr::from_ptr(buffer.as_ptr()) }.to_string_lossy();
    let language = *crate::workspace_entry::WINDOW_LANGUAGE.lock().unwrap_or_else(|e| e.into_inner());
    let message = std::ffi::CString::new(error.message(page, language.unwrap_or(&system))).unwrap();
    unsafe { opencc_workspace_alert(title.as_ptr(), message.as_ptr()); }
}

pub(crate) fn available() -> bool {
    runtime_root().is_ok_and(|root| runtime_lock(&root).is_ok_and(|lock|
        runtime_files(&root, &lock, &[RESOURCE_WORKER]).is_some()))
}

pub fn add_menu(app: &tauri::App) -> tauri::Result<()> {
    use tauri::menu::{Menu, MenuItem, MenuItemKind};
    let menu = app.menu().map_or_else(|| Menu::default(app.handle()), Ok)?;
    let Some(MenuItemKind::Submenu(application)) = menu.items()?.into_iter().next() else { return Ok(()); };
    application.insert(&MenuItem::with_id(app, "opencc-offline", "OpenCC", true, None::<&str>)?, 0)?;
    application.insert(&MenuItem::with_id(app, LIVE_WINDOW, "OpenCC Live", true, None::<&str>)?, 1)?;
    app.set_menu(menu)?;
    app.on_menu_event(move |app, event| {
        let target = if event.id() == "opencc-offline" { Page::Offline }
            else if event.id() == LIVE_WINDOW { Page::Live } else { return };
        let Some(window) = app.get_webview_window("main") else { return };
        match crate::workspace_entry::choose(&window, target) {
            Ok(page) => {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
                let _ = window.emit("opencc-workspace", page);
            }
            Err(error) => prompt(target, error),
        }
    });
    if let Some(main) = app.get_webview_window("main") { main.on_window_event(|event| {
        if matches!(event, tauri::WindowEvent::Destroyed) {
            if let Ok(active) = DOWNLOAD.lock() {
                if let Some(download) = active.as_ref() { download.cancelled.store(true, Ordering::Release); }
            }
        }
    }); }
    Ok(())
}

#[cfg(test)]
#[test]
#[ignore = "Requires an isolated .app, the locked Metal runtime and the managed Orukeet r3 cache"]
fn metal_orukeet_profile_roundtrip() {
    let state = PathBuf::from(std::env::var_os("OPENCC_TEST_LIVE_STATE").unwrap());
    assert!(state.is_absolute() && !state.join("streaming").exists());
    crate::runtime_paths::initialize(state.clone()).unwrap();
    crate::folder_preferences::initialize(state, None, None);
    let rows = tauri::async_runtime::block_on(streaming_models()).unwrap();
    let row = rows.as_array().unwrap().iter().find(|row| row["id"] == ORUKEET).unwrap();
    assert_eq!(row["devices"], json!(["metal"]));
    assert_eq!(row["languages"], json!(["auto"]));
    assert_eq!(row["hasCachedWeights"], true);
    assert_eq!(row["precision"], "Q8_0");
    let sources = tauri::async_runtime::block_on(live_model_resources()).unwrap();
    assert!(sources.as_array().unwrap().iter()
        .any(|row| row["modelId"] == ORUKEET && row["downloadable"] == true));
    let model = model_for(ORUKEET).unwrap();
    let root = runtime_root().unwrap();
    let mut partial = runtime_lock(&root).unwrap();
    partial.files.retain(|f| f.path != "orukeet/metal/libaudiocpp.0.dylib");
    assert!(runtime_files(&root, &partial, model.runtime).is_none());
    assert!(save_metal_profile(ORUKEET.into(), "en".into()).is_err());
    assert!(!profile_path().unwrap().exists());
    let applied = save_metal_profile(ORUKEET.into(), "auto".into()).unwrap();
    let saved = tauri::async_runtime::block_on(get_streaming_profile()).unwrap().unwrap();
    let pins = assets(model).unwrap();
    assert_eq!(saved.weights, cache_directory().unwrap().join("models")
        .join(&pins.weights.sha256).join(&pins.weights.file_name));
    assert_eq!(saved.device, "metal");
    assert_eq!(saved.native_language, "auto");
    assert_eq!(saved.precision.as_deref(), Some("Q8_0"));
    assert_eq!(serde_json::to_value(&applied).unwrap(), serde_json::to_value(&saved).unwrap());
    println!("METAL_PROFILE {}", json!({"models": rows, "profile": saved, "sources": sources}));
}

// Run in an isolated app with its two pinned Workers. A real process restart
// is required: both the model directory and runtime identity are process-local.
#[cfg(test)]
#[test]
#[ignore = "Requires a private TMPDIR and an isolated Metal .app with the pinned resource Worker"]
fn metal_provider_isolation() {
    use crate::folder_preferences::{self as folders, FolderKind};
    let state = std::env::temp_dir()
        .canonicalize()
        .unwrap()
        .join("live-provider-check");
    let phase = std::env::var("OPENCC_TEST_PROVIDER_PHASE").unwrap();
    if phase == "inherit" {
        fs::create_dir(&state).unwrap();
    } else {
        assert!(matches!(phase.as_str(), "reopen" | "separate"));
        assert_eq!(state.canonicalize().unwrap(), state);
        assert!(state
            .join("Models/opencc-live/resource-sources/source-preferences.json")
            .is_file());
    }
    crate::runtime_paths::initialize(state.clone()).unwrap();
    folders::initialize(state.clone(), None, None);
    let worker = crate::worker::WorkerState::default();
    let provider = |mode: &str, live| {
        let reply = worker.sources_for(mode.to_owned(), live).unwrap();
        reply["status"]["mode"].as_str().unwrap().to_owned()
    };
    let shared = state.join("Models");
    let private = state.join("Live Models");
    let pref = "resource-sources/source-preferences.json";
    let inspect = |mode: &str| {
        let model = model_for(NEMOTRON).unwrap();
        let row = model_request(model, &assets(model).unwrap());
        let (receipt, cache) =
            run_model_task("inspect", &[row], &AtomicBool::new(false), &|_| {}).unwrap();
        assert_eq!(receipt["sourceScope"], "workspace-v1");
        assert_eq!(receipt["mode"], mode);
        assert_eq!(receipt["models"][0]["modelId"], NEMOTRON);
        assert_eq!(cache, cache_directory().unwrap());
        println!(
            "PROVIDER {}",
            json!({"phase":phase, "live":mode, "cache":cache, "task":receipt})
        );
    };
    if phase == "inherit" {
        assert_eq!(provider("modelscope", false), "modelscope");
        assert_eq!(provider("read", true), "modelscope");
        inspect("modelscope");
        assert!(!shared.join("opencc-live").join(pref).exists());
    }
    let offline = fs::read(shared.join(pref)).unwrap();
    assert_eq!(provider("read", false), "modelscope");
    if phase != "separate" {
        assert_eq!(cache_directory().unwrap(), shared);
        if phase == "inherit" {
            assert_eq!(provider("huggingface", true), "huggingface");
        }
        assert_eq!(provider("read", true), "huggingface");
        inspect("huggingface");
        if phase == "reopen" {
            fs::create_dir(&private).unwrap();
            let kind = FolderKind::Models.in_workspace(true).unwrap();
            folders::save(kind, &private).unwrap();
            let prefs = serde_json::to_value(folders::snapshot_for(None, true)).unwrap();
            assert_eq!(prefs["modelRestartRequired"], true);
            assert_eq!(cache_directory().unwrap(), shared);
            let active = shared.join("opencc-live").join(pref);
            let saved = fs::read(&active).unwrap();
            assert_eq!(
                worker.sources_for("auto".to_owned(), true).unwrap_err(),
                "LIVE_SOURCE_REOPEN_REQUIRED"
            );
            assert_eq!(fs::read(active).unwrap(), saved);
            assert!(!private.join("opencc-live").exists());
            println!("PENDING Live write rejected, previous preferences intact, new folder untouched");
        }
    } else {
        assert_eq!(cache_directory().unwrap(), private);
        let previous = fs::read(shared.join("opencc-live").join(pref)).unwrap();
        assert_eq!(provider("auto", true), "auto");
        inspect("auto");
        assert_eq!(
            fs::read(shared.join("opencc-live").join(pref)).unwrap(),
            previous
        );
    }
    assert_eq!(
        crate::runtime_paths::configuration().unwrap()["cacheDirectory"],
        json!(shared)
    );
    assert_eq!(provider("read", false), "modelscope");
    assert_eq!(fs::read(shared.join(pref)).unwrap(), offline);
    assert!(!shared.join("models").exists() && !private.join("models").exists());
}

#[test]
fn model_retry_classifies_missing_and_changed_weights() {
    let dir = std::env::temp_dir().canonicalize().unwrap().join(uuid::Uuid::new_v4().to_string());
    let folder = dir.join("models").join(RUMBLE);
    fs::create_dir_all(&folder).unwrap();
    let runtime = dir.join("runtime");
    let weight = folder.join("test.gguf");
    let settings = folder.join("config.json");
    fs::write(&runtime, b"runtime").unwrap();
    fs::write(&weight, b"weight").unwrap();
    fs::write(&settings, b"test").unwrap();
    let pin = |path: &Path| Asset {
        file_name: path.file_name().unwrap().to_str().unwrap().into(),
        bytes: path.metadata().unwrap().len(),
        sha256: crate::audio::file_sha256(path).unwrap(),
    };
    let assets = ModelAssets { weights: pin(&weight), sidecars: vec![pin(&settings)] };
    let model = model_for(RUMBLE).unwrap();
    let mut files = vec![(runtime.clone(), pin(&runtime).sha256)];
    files.extend(asset_paths(&dir, model, &assets).unwrap());
    verify_selection(&files, 1).unwrap();
    fs::remove_file(&settings).unwrap();
    assert!(asset_paths(&dir, model, &assets).is_none());
    assert_eq!(verify_selection(&files, 1).unwrap_err(), "live_model_unavailable");
    fs::write(&settings, b"BAD!").unwrap();
    assert_eq!(verify_selection(&files, 1).unwrap_err(), "live_model_unavailable");
    fs::write(&settings, b"test").unwrap();
    verify_selection(&files, 1).unwrap();
    fs::remove_file(&runtime).unwrap();
    assert_eq!(verify_selection(&files, 1).unwrap_err(), "live_runtime");
    fs::remove_file(settings).unwrap();
    fs::remove_file(weight).unwrap();
    fs::remove_dir(folder).unwrap();
    fs::remove_dir(dir.join("models")).unwrap();
    fs::remove_dir(dir).unwrap();
}
