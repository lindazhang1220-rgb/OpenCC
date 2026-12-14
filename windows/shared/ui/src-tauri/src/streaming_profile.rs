#[path = "../../../../../integrations/streaming/preparation_feedback.rs"]
pub(crate) mod preparation_feedback;
#[path = "live_endpoints.rs"]
mod live_endpoints;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, io, path::{Path, PathBuf}};
use std::time::{SystemTime, UNIX_EPOCH};
use std::{
    io::{BufRead, BufReader, Read, Write},
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    os::windows::process::CommandExt,
    process::{ChildStdin, Command, Stdio},
    sync::{atomic::{AtomicBool, Ordering}, Arc, Mutex, OnceLock},
};
use tauri::{AppHandle, Emitter, State, WebviewWindow};

const NO_CONSOLE: u32 = 0x08000000;

const NEMOTRON: &str = "nemotron-3.5-asr-streaming-0.6b";
const RUMBLE: &str = "rumble-2-flash";
const ORUKEET: &str = "orukeet";
const QWEN_SMALL: &str = "qwen3-asr-0.6b";
const QWEN_LARGE: &str = "qwen3-asr-1.7b";
const LIVE_RESOURCE_MODELS: [&str; 5] = [QWEN_SMALL, QWEN_LARGE, NEMOTRON, RUMBLE, ORUKEET];
// All five registered models now use the same Windows capture and delivery
// flow. Native models consume their own SDK snapshots, not the Qwen controller.
const CAPTURE_MODELS: [&str; 5] = [QWEN_SMALL, QWEN_LARGE, RUMBLE, NEMOTRON, ORUKEET];

// These are capabilities of the pinned Worker revisions, independent of picker order.
fn supports_live_download(id: &str, slots: usize, controller_downloads: bool) -> bool {
    match id {
        QWEN_SMALL | QWEN_LARGE => controller_downloads,
        NEMOTRON => slots >= 5,
        RUMBLE => slots >= 6,
        ORUKEET => slots >= 7,
        _ => false,
    }
}

struct QwenWeights {
    runtime: &'static str,
    precision: &'static str,
    file: &'static str,
    bytes: u64,
    sha256: &'static str,
}

fn qwen_weights(model: &str) -> Option<QwenWeights> {
    let (runtime, precision, file, bytes, sha256) = match model {
        QWEN_SMALL => (
            QWEN_SMALL, "INT8", "qwen3-asr-0.6b-native-decoder-q8.gguf", 1_166_916_256,
            "f7ac2710f542cc90b08383d940d61e35e1284e2ba43c8897122a48a1ffde970f",
        ),
        QWEN_LARGE => (
            QWEN_LARGE, "INT8", "qwen3-asr-1.7b-native-decoder-q8.gguf", 2_770_185_184,
            "b188378e33d1ffc97101bae981f60a4f3a36ade14e444516d4fb7b801f7ac5a1",
        ),
        _ => return None,
    };
    Some(QwenWeights { runtime, precision, file, bytes, sha256 })
}

const DEVICES: [&str; 2] = ["cpu", "cuda"];
const WORKER: &str = "OpenCC.Streaming.Worker.exe";

struct ActiveLiveDownload {
    id: String,
    media: Option<Arc<crate::worker::WorkerState>>,
    cancelled: Arc<AtomicBool>,
    captions: Option<crate::live_captions::Captions>,
}

static LIVE_DOWNLOAD: Mutex<Option<ActiveLiveDownload>> = Mutex::new(None);

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct LiveModelAsset<'a> {
    file_name: &'a str,
    bytes: u64,
    sha256: &'a str,
}

#[derive(Deserialize)]
struct LiveModelBundle<'a> {
    #[serde(borrow)]
    weights: LiveModelAsset<'a>,
    #[serde(borrow)]
    sidecars: Vec<LiveModelAsset<'a>>,
}

fn live_model_bundle(model_id: &str) -> Option<&'static LiveModelBundle<'static>> {
    static NEMOTRON_ASSETS: OnceLock<LiveModelBundle<'static>> = OnceLock::new();
    static RUMBLE_ASSETS: OnceLock<LiveModelBundle<'static>> = OnceLock::new();
    static ORUKEET_ASSETS: OnceLock<LiveModelBundle<'static>> = OnceLock::new();
    let (slot, identities) = match model_id {
        NEMOTRON => (&NEMOTRON_ASSETS, include_str!("../../../../../integrations/streaming/nemotron_resources.json")),
        RUMBLE => (&RUMBLE_ASSETS, include_str!("../../../../../integrations/streaming/rumble_resources.json")),
        ORUKEET => (&ORUKEET_ASSETS, include_str!("../../../../../integrations/streaming/orukeet_resources.json")),
        _ => return None,
    };
    Some(slot.get_or_init(|| serde_json::from_str(identities).expect("Valid embedded Live model identities")))
}

fn live_model_assets(model_id: &str) -> Option<(LiveModelAsset<'static>, &'static [LiveModelAsset<'static>])> {
    if let Some(assets) = live_model_bundle(model_id) {
        return Some((assets.weights, &assets.sidecars));
    }
    let asset = qwen_weights(model_id)?;
    Some((LiveModelAsset { file_name: asset.file, bytes: asset.bytes, sha256: asset.sha256 },
        qwen_controller_assets(model_id)?))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct QwenResources<'a> {
    #[serde(borrow)]
    controller_assets: BTreeMap<String, Vec<LiveModelAsset<'a>>>,
}

fn qwen_controller_assets(model_id: &str) -> Option<&'static [LiveModelAsset<'static>]> {
    static QWEN_RESOURCES: OnceLock<QwenResources<'static>> = OnceLock::new();
    let family = qwen_weights(model_id)?.runtime;
    QWEN_RESOURCES.get_or_init(|| serde_json::from_str(include_str!(
        "../../../../../integrations/streaming/qwen_resources.json"
    )).expect("Valid embedded Qwen controller identities"))
        .controller_assets.get(family).map(Vec::as_slice)
}

fn resource_request(model_id: &str, weights: LiveModelAsset<'_>, sidecars: &[LiveModelAsset<'_>]) -> serde_json::Value {
    let mut request = serde_json::json!({
        "modelId": model_id, "fileName": weights.file_name, "bytes": weights.bytes, "sha256": weights.sha256,
    });
    if model_id == ORUKEET || !sidecars.is_empty() {
        request["sidecars"] = serde_json::json!(sidecars);
    }
    request
}

#[tauri::command]
pub async fn live_model_resources() -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let (slots, controller_downloads) = crate::worker::installed_live_model_resources()?;
        let supported = |model: &str| supports_live_download(model, slots, controller_downloads);
        let requests: Vec<_> = LIVE_RESOURCE_MODELS.iter().copied()
            .filter(|id| supported(id))
            .filter_map(|id| live_model_assets(id).map(|(weights, sidecars)| {
                resource_request(id, weights, sidecars)
            })).collect();
        let mut models = if requests.is_empty() {
            Vec::new()
        } else {
            let request = serde_json::to_string(&requests).map_err(|error| error.to_string())?;
            let (receipt, _) = crate::worker::run_resource_task("--live-models", None, &["inspect", &request],
                &AtomicBool::new(false), &|_| {})?;
            if receipt["kind"] != "liveModelResources" {
                return Err("Invalid OpenCC Live resource catalogue.".into());
            }
            receipt["models"].as_array().ok_or("Invalid OpenCC Live resource catalogue.")?.clone()
        };
        models.extend(LIVE_RESOURCE_MODELS.iter().copied()
            .filter(|id| !supported(id)).map(|id|
                serde_json::json!({"modelId": id, "downloadable": false})));
        Ok(serde_json::Value::Array(models))
    }).await.map_err(|_| "Could not read model resources.".to_string())?
}

#[path = "../../../../../integrations/streaming/dictation_setup.rs"]
pub(crate) mod dictation_setup;

#[tauri::command]
pub async fn prepare_live_model(app: AppHandle, window: WebviewWindow, operation: String, model_id: String,
    dictation_setup: Option<dictation_setup::DictationSetup>) -> Result<(), String> {
    let id = uuid::Uuid::parse_str(&operation).map_err(|_| "Invalid download identity.")?;
    if id.is_nil() || !is_live_window(&window) { return Err("Invalid download identity.".into()); }
    if let Some(labels) = &dictation_setup { labels.validate()?; }
    let (asset, sidecars) = live_model_assets(&model_id).ok_or("Invalid OpenCC Live model.")?;
    let request = serde_json::to_string(&[resource_request(&model_id, asset, sidecars)]).map_err(|error| error.to_string())?;
    let cancelled = Arc::new(AtomicBool::new(false));
    let notice = {
        let mut active = LIVE_DOWNLOAD.lock().map_err(|_| "Model downloads are unavailable.")?;
        if active.is_some() { return Err("A model download is already active.".into()); }
        let captions = if let Some(labels) = &dictation_setup {
            let main = window.hwnd().map_err(|_| "live_overlay_unavailable")?.0 as isize;
            let directory = profile_path().ok().and_then(|p| p.parent().map(Path::to_owned));
            let panel = crate::live_captions::CaptionLabels {
                source: labels.source.clone(), stop: Some(labels.cancel.clone()), stopping: None, finalizing: None, preparing: labels.preparing.clone(),
                waiting: labels.ready.clone(), meeting: None, recognizing: None, layout: None, feedback: None,
            };
            Some(crate::live_captions::Captions::open(panel, main, directory, Some(id), move || {
                let _ = cancel_live_model(id.to_string());
            })?)
        } else { None };
        *active = Some(ActiveLiveDownload { id: operation.clone(), media: None, cancelled: cancelled.clone(), captions: captions.clone() });
        captions
    };
    let stopped = cancelled.clone();
    let progress_id = operation.clone();
    let result = tauri::async_runtime::spawn_blocking(move || -> Result<(), String> {
        let (slots, controller_downloads) = crate::worker::installed_live_model_resources()?;
        if !supports_live_download(&model_id, slots, controller_downloads) {
            return Err("This OpenCC runtime needs an update to download the model.".into());
        }
        let notify = |frame: &serde_json::Value| {
            if !cancelled.load(Ordering::Acquire) {
                let _ = app.emit("opencc-live-model-progress",
                    preparation_feedback::activity(&progress_id, &model_id, "model", frame));
            }
        };
        notify(&serde_json::json!({"phase":"checking"}));
        let (receipt, cache) = crate::worker::run_resource_task("--live-models", None, &["prepare", &request],
            &cancelled, &notify)?;
        notify(&serde_json::json!({"phase":"verifying"}));
        let path = PathBuf::from(receipt["path"].as_str().ok_or("Missing prepared model path.")?);
        let expected = prepared_model_path(&cache, &model_id).ok_or("Missing model cache path.")?;
        if receipt["kind"] != "liveModelPrepared" || receipt["modelId"].as_str() != Some(model_id.as_str())
            || receipt["sha256"].as_str() != Some(asset.sha256) || receipt["bytes"].as_u64() != Some(asset.bytes)
            || !candidate_weights(&path, &model_id)
            || (qwen_weights(&model_id).is_some() && controller_directory(&path, &model_id, None).is_none())
            || path.canonicalize().map_err(|error| error.to_string())? != expected.canonicalize().map_err(|error| error.to_string())?
        {
            return Err("The prepared model does not match its published identity.".into());
        }
        Ok(())
    }).await;
    if let Ok(mut active) = LIVE_DOWNLOAD.lock() {
        if active.as_ref().is_some_and(|download| download.id == operation) { *active = None; }
    }
    if stopped.load(Ordering::Acquire) { return Err("Cancelled".into()); }
    let result = result.unwrap_or_else(|_| Err("Could not prepare the OpenCC Live model.".into()));
    if let (Some(panel), Some(labels)) = (notice, dictation_setup) {
        panel.update("", if result.is_ok() { &labels.ready } else { &labels.failed });
        panel.finish();
    }
    result
}

// A completed download is never an instruction to start recording. Only the
// initiating switch action may consume the exact prepared choice, once.
#[derive(PartialEq)]
struct RecordingChoice {
    session: uuid::Uuid,
    extra_inputs: Vec<String>,
    input: String,
    directory: Option<PathBuf>,
    model: String,
    language: String,
    device: String,
    cache: PathBuf,
}
// Keep the executable and CUDA dependencies verified during this one
// cancellable preparation. Never rediscover a different backend on Start.
#[derive(Clone)]
struct CaptureRuntime {
    directory: PathBuf,
    dependencies: Option<PathBuf>,
    _code_guards: Arc<Vec<fs::File>>,
    verified: Arc<OnceLock<VerifiedModel>>,
}

fn prepare_capture_runtime(root: &Path, model: &str, device: &str, cancelled: &AtomicBool,
    notify: &dyn Fn(&serde_json::Value)) -> Result<CaptureRuntime, String> {
    notify(&serde_json::json!({"phase":"checking"}));
    let directory = match model_runtime(root, model, device) {
        Some(path) => path,
        None if device == "cuda" => {
            let family = runtime_family(model).ok_or("The Live runtime is unavailable")?;
            if model != ORUKEET {
                if let Some(held) = crate::streaming_cuda::cached_runtime(root, family, WORKER, cancelled) {
                    return Ok(CaptureRuntime { directory: held.directory, dependencies: Some(held.dependencies),
                        _code_guards: Arc::new(held.guards), verified: Arc::default() });
                }
            }
            if cancelled.load(Ordering::Acquire) {return Err("Cancelled".into());}
            crate::streaming_cuda::prepare_engine(root, family, WORKER, cancelled, notify)?
        },
        None => return Err("The Live runtime is unavailable".into()),
    };
    if device == "cpu" && matches!(model, QWEN_SMALL | QWEN_LARGE | RUMBLE) {
        verify_qwen_cpu(&directory, model, cancelled)?;
    }
    if device == "cuda" && model == ORUKEET {
        // audio.cpp locates its CUDA 13 libraries next to the selected SDK.
        let bin = crate::streaming_cuda::prepare_orukeet(&directory, cancelled, notify)?;
        return Ok(CaptureRuntime { directory: bin.clone(), dependencies: Some(bin), _code_guards: Arc::default(), verified: Arc::default() });
    }
    let dependencies = if crate::streaming_cuda::is_split(&directory) {
        Some(crate::streaming_cuda::prepare(cancelled, notify)?)
    } else { None };
    Ok(CaptureRuntime { directory, dependencies, _code_guards: Arc::default(), verified: Arc::default() })
}

// Hash an existing local bundle during independent runtime preparation.
// No file is fetched and no capture device is opened by this operation.
fn prepare_with_model<T>(
    model: &str,
    device: &str,
    pending_model: bool,
    cancelled: &AtomicBool,
    prepare: impl FnOnce() -> Result<Option<(T, CaptureRuntime)>, String>,
) -> Result<Option<(T, CaptureRuntime)>, String> {
    if pending_model { return prepare(); }
    let saved = get_streaming_profile()?.and_then(|p| p.model_weights.get(model).cloned());
    let root = runtime_root()?;
    let local = model_runtime(&root, model, device);
    std::thread::scope(|scope| {
        let check = || model_weights(model, saved.as_ref(), local.as_deref(), cancelled);
        let work = std::thread::Builder::new().name("Live model verification".into())
            .spawn_scoped(scope, check).ok();
        let Some((value, runtime)) = prepare()? else { return Ok(None); };
        if cancelled.load(Ordering::Acquire) { return Err("Cancelled".into()); }
        let result = match work {
            Some(job) => job.join().map_err(|_| "live_model_unavailable")?,
            None => check(),
        };
        // Legacy installations may keep the Qwen sidecars inside an
        // on-demand runtime that wasn't present when the check started.
        let checked = match result {
            Err(_) if local.is_none() && runtime.directory.join("model").is_dir() =>
                model_weights(model, saved.as_ref(), Some(&runtime.directory), cancelled)?,
            other => other?,
        };
        if cancelled.load(Ordering::Acquire) { return Err("Cancelled".into()); }
        runtime.verified.set(checked).map_err(|_| "live_model_unavailable")?;
        Ok(Some((value, runtime)))
    })
}

struct RecordingTicket {
    runtime: CaptureRuntime,
    choice: RecordingChoice,
    tool: Option<crate::worker::RecordingTool>,
    captions: Option<crate::live_captions::Captions>,
}
static RECORDING_READY: Mutex<Option<RecordingTicket>> = Mutex::new(None);

fn consume_recording(ready: &mut Option<RecordingTicket>, choice: &RecordingChoice) -> Option<RecordingTicket> {
    if ready.as_ref().map(|ticket| &ticket.choice) != Some(choice) { return None; }
    ready.take()
}

// Only the installed enumerator can introduce a process identity. Tray apps
// may lose both window and audio session while a model is being prepared.
static DISCOVERED_APPS: Mutex<std::collections::BTreeSet<String>> =
    Mutex::new(std::collections::BTreeSet::new());

fn check_playback_launch(input: &str) -> Result<(), String> {
    if !input.starts_with("app:") { return Ok(()); }
    let known = DISCOVERED_APPS.lock().map_err(|_| "live_source_lost")?.contains(input);
    if !known || !same_audio_application(input) { return Err("live_source_lost".into()); }
    Ok(())
}

// Only use endpoints listed by a capture worker that supports meeting mixes.
// A default choice and its concrete endpoint must not be recorded twice.
static MEETING_INPUTS: Mutex<std::collections::BTreeSet<String>> =
    Mutex::new(std::collections::BTreeSet::new());

fn validate_meeting_inputs(primary: &str, extras: &[String], records: bool, shortcut: bool) -> Result<(), String> {
    if extras.is_empty() { return check_playback_launch(primary); }
    if !records || shortcut { return Err("live_source_lost".into()); }
    let known = MEETING_INPUTS.lock().map_err(|_| "live_source_lost")?;
    let mut seen = std::collections::BTreeSet::new();
    for input in std::iter::once(primary).chain(extras.iter().map(String::as_str)) {
        let id = input.strip_prefix("default:").unwrap_or(input);
        if id.is_empty() || input.len() > 512 || input.contains('\0') || !seen.insert(id) ||
            !valid_capture_intent(id, None, true) || (!id.starts_with("app:") && !known.contains(id)) {
            return Err("live_source_lost".into());
        }
        check_playback_launch(input)?;
    }
    Ok(())
}

fn playback_target(input: &str) -> bool {
    input.starts_with("app:") || input.starts_with("render:")
}

// A recording always needs a directory. No-file playback stays bound to
// a specific playback source. A microphone needs a real shortcut for text only.
fn valid_capture_intent(input: &str, shortcut: Option<bool>, retain: bool) -> bool {
    // Never reinterpret an obsolete media request as a microphone.
    if matches!(input, "file" | "url") || input.starts_with("file:") || input.starts_with("browser:") {
        return false;
    }
    match shortcut {
        None => retain || playback_target(input),
        Some(allowed) => !playback_target(input) && allowed == retain,
    }
}

#[tauri::command]
pub async fn prepare_live_recording(
    app: AppHandle, window: WebviewWindow, operation: String, input: String, recording_directory: Option<PathBuf>,
    additional_inputs: Option<Vec<String>>,
    overlay: Option<crate::live_captions::CaptionLabels>,
    pending_model: Option<bool>,
    model_id: String, language: String, device: String,
) -> Result<bool, String> {
    let session = uuid::Uuid::parse_str(&operation).map_err(|_| "Invalid recording identity.")?;
    if session.is_nil() || input.is_empty() || input.len() > 512 || input.contains('\0') {
        return Err("Invalid audio source.".into());
    }
    if !CAPTURE_MODELS.contains(&model_id.as_str()) { return Err("Unsupported recording model.".into()); }
    validate_device(&model_id, &device)?;
    let language = resolve_model_language(&model_id, &language).ok_or("Invalid recognition language.")?;
    let shortcut=crate::live_dictation::requested_recording(session);
    if !valid_capture_intent(&input,shortcut,recording_directory.is_some()) {return Err("dictation_target".into());}
    let extra_inputs = additional_inputs.unwrap_or_default();
    validate_meeting_inputs(&input, &extra_inputs, recording_directory.is_some(), shortcut.is_some())?;
    if let Some(dir)=&recording_directory {crate::folder_preferences::verify_recording_directory(dir)?;}
    let cancelled = Arc::new(AtomicBool::new(false));
    let media=Arc::new(crate::worker::WorkerState::default());
    // A microphone can feed either a meeting or a shortcut. Both have
    // captions, but only an authorized shortcut owns a text insertion.
    let main = window.hwnd().map_err(|_| "live_overlay_unavailable")?.0 as isize;
    // One surface per explicit start. Until recording begins, dropping the
    // ticket on failure or cancellation tears it down without opening audio.
    let captions = {
        let mut active = LIVE_DOWNLOAD.lock().map_err(|_| "Recording preparation unavailable.")?;
        if active.is_some() { return Err("Download in progress.".into()); }
        // An explicit start wins even if the dialog teardown is still queued.
        PREVIEW.lock().map_err(|_| "live_overlay_unavailable")?.take();
        *RECORDING_READY.lock().map_err(|_| "Recording preparation unavailable.")? = None;
        let display = {
            use tauri::Manager;
            let owner = app.clone();
            let labels = overlay.ok_or("live_overlay_unavailable")?;
            let directory = profile_path().ok().and_then(|path| path.parent().map(Path::to_owned));
            let status = window.clone();
            Some(crate::live_captions::Captions::open_with_lock(labels, main, directory, shortcut.map(|_| session), move || {
                // Stop only this session. Keep the panel visible until acknowledgement.
                let cancelled = cancel_live_model(session.to_string()).is_ok();
                let sent = stop_live_microphone(owner.state::<LiveMicrophone>(), session.to_string()).is_ok();
                let accepted = cancelled && sent;
                let feedback = if accepted { "stopping" } else { "stop-failed" };
                let _ = owner.emit("opencc-live-microphone", serde_json::json!({"event":feedback,"session":session}));
                accepted
            }, move |locked| {
                let _ = status.emit("opencc-live-caption-lock", serde_json::json!({"session":session,"locked":locked}));
            })?)
        };
        *active = Some(ActiveLiveDownload { id: operation.clone(), media: Some(media.clone()), cancelled: cancelled.clone(), captions: display.clone() });
        display
    };
    let progress_id = operation.clone();
    let result = tauri::async_runtime::spawn_blocking(move || -> Result<Option<(RecordingChoice,Option<crate::worker::RecordingTool>,CaptureRuntime)>, String> {
        let notify = |stage: &str, a: &serde_json::Value| {
            if !cancelled.load(Ordering::Acquire) {
                let _ = app.emit("opencc-live-model-progress",
                    preparation_feedback::activity(&progress_id, &model_id, stage, a));
            }
        };
        let runtime_progress = |a: &serde_json::Value| notify("runtime", a);
        let ready = prepare_with_model(&model_id, &device, pending_model == Some(true), &cancelled, || {
            let cache = if recording_directory.is_some() {
                let (receipt, cache) = crate::worker::run_resource_task(
                    "--live-recording-resources", None, &[&language], &cancelled,
                    &|a| notify("timing", a),
                )?;
                if receipt["language"].as_str() != Some(language.as_str()) { return Err("Wrong recording language.".into()); }
                if receipt["kind"] == "liveRecordingUnsupported" { return Ok(None); }
                if receipt["kind"] != "liveRecordingReady" || receipt["aligner"] != "qwen3-forced-aligner-0.6b"
                    || receipt["vad"] != "silero-vad" { return Err("Incomplete recording resources.".into()); }
                cache
            } else {
                // Text-only input must not require a recording tool or aligner.
                crate::worker::live_resource_paths()?.1
            };
            if cancelled.load(Ordering::Acquire) {return Err("Cancelled".into());}
            let runtime = prepare_capture_runtime(&runtime_root()?, &model_id, &device, &cancelled, &runtime_progress)?;
            let tool = if recording_directory.is_some() {
                notify("recorder", &serde_json::json!({"phase":"preparing"}));
                Some(media.recording_tool(&cache,&progress_id).map_err(|_| "live_recording_tool")?)
            } else { None };
            Ok(Some(((cache,tool),runtime)))
        })?;
        Ok(ready.map(|((cache,tool),runtime)| (RecordingChoice {
            session, input, extra_inputs, directory: recording_directory, model: model_id, language, device, cache,
        },tool,runtime)))
    }).await;
    let mut active = LIVE_DOWNLOAD.lock().map_err(|_| "Recording preparation unavailable.")?;
    if !active.as_ref().is_some_and(|task| task.id == operation) { return Err("Cancelled".into()); }
    let task = active.take().unwrap();
    if task.cancelled.load(Ordering::Acquire) { return Err("Cancelled".into()); }
    let prepared = result.map_err(|_| "Recording preparation failed.")??;
    let supported = prepared.is_some();
    *RECORDING_READY.lock().map_err(|_| "Recording preparation unavailable.")? =
        prepared.map(|(choice, tool, runtime)| RecordingTicket { choice, captions, tool, runtime });
    Ok(supported)
}

#[tauri::command]
pub fn cancel_live_model(operation: String) -> Result<(), String> {
    let active = LIVE_DOWNLOAD.lock().map_err(|_| "Model downloads are unavailable.")?;
    if let Some(download) = active.as_ref().filter(|download| download.id == operation) {
        download.cancelled.store(true, Ordering::Release);
        if let Some(media)=&download.media { let _=media.cancel_media_tool(&operation,&operation); }
    }
    if let Ok(id) = uuid::Uuid::parse_str(&operation) {
        let mut ready = RECORDING_READY.lock().map_err(|_| "Recording preparation unavailable.")?;
        if ready.as_ref().is_some_and(|ticket| ticket.choice.session == id) { *ready = None; }
    }
    Ok(())
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamingProfile {
    version: u32,
    model_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    precision: Option<String>,
    weights: PathBuf,
    language: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    native_language: Option<String>,
    device: String,
    #[serde(default)]
    model_weights: BTreeMap<String, PathBuf>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamingModel {
    id: &'static str,
    name: &'static str,
    devices: Vec<&'static str>,
    languages: Vec<&'static str>,
    has_cached_weights: bool,
    supports_microphone: bool,
}

fn profile_path() -> Result<PathBuf, String> {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .map(|root| root.join("OpenCC").join("streaming").join("profile.json"))
        .ok_or_else(|| "OpenCC Streaming settings folder is unavailable.".into())
}

fn supported_languages(model: &str) -> Vec<&'static str> {
    match model {
        // r3 auto-detects the language. Never convert a manual locale to "auto".
        ORUKEET => vec!["auto"],
        NEMOTRON => include_str!("../../../../../integrations/streaming/nemotron_languages.def")
            .lines()
            .filter_map(|line| line.strip_prefix("OPENCC_NEMOTRON_LANGUAGE(\""))
            .filter_map(|line| line.split_once("\",").map(|(id, _)| id))
            .collect(),
        QWEN_SMALL | QWEN_LARGE | RUMBLE =>
            include_str!("../../../../../integrations/streaming/qwen_languages.def")
                .lines()
                .filter_map(|line| line.strip_prefix("OPENCC_QWEN_LANGUAGE(\""))
                .filter_map(|line| line.split_once("\",").map(|(id, _)| id))
                .collect(),
        _ => Vec::new(),
    }
}

fn resolve_model_language(model: &str, language: &str) -> Option<String> {
    let supported = supported_languages(model);
    if supported.contains(&language) { return Some(language.to_owned()); }
    let routing: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../integrations/streaming/language-routing.json")).ok()?;
    let native = routing.get(model)?.get(language)?.as_str()?;
    supported.contains(&native).then(|| native.to_owned())
}

fn runtime_root() -> Result<PathBuf, String> {
    let executable = std::env::current_exe().map_err(|error| error.to_string())?;
    Ok(executable.parent().ok_or("OpenCC install folder is unavailable.")?.join("streaming"))
}

fn installed_devices(root: &Path, model: &str) -> Vec<&'static str> {
    DEVICES.into_iter().filter(|device| {
        model_runtime(root, model, device).is_some()
            || (*device == "cuda" && runtime_family(model).is_some_and(|family|
                crate::streaming_cuda::deferred_available(family, WORKER)))
    }).collect()
}

fn runtime_family(model: &str) -> Option<&'static str> {
    match model {
        NEMOTRON => Some(""),
        RUMBLE => Some(RUMBLE),
        ORUKEET => Some(ORUKEET),
        id => qwen_weights(id).map(|weights| weights.runtime),
    }
}

// Only the native decoder depends on the host ISA. Keep the model ID, weights
// and saved device unchanged, and never search PATH for a different decoder.
const QWEN_DECODER: &str = "opencc_quickasr_decoder.dll";

#[derive(Deserialize)]
struct QwenCpuPins {
    sessions: BTreeMap<String, BTreeMap<String,String>>,
    common: BTreeMap<String, String>,
    decoders: BTreeMap<String, BTreeMap<String, String>>,
}

fn qwen_cpu_pins() -> &'static QwenCpuPins {
    static PINS: OnceLock<QwenCpuPins> = OnceLock::new();
    PINS.get_or_init(|| serde_json::from_str(include_str!(
        "../../../../../integrations/streaming/windows-qwen-cpu.json"
    )).expect("Invalid Qwen CPU runtime identities"))
}

fn qwen_cpu_tier() -> Option<&'static str> {
    #[cfg(target_arch = "x86_64")]
    {
        use std::is_x86_feature_detected as has;
        if has!("avx2") && has!("bmi2") && has!("fma") && has!("f16c") {
            if has!("avx512f") && has!("avx512bw") && has!("avx512cd") && has!("avx512dq")
                && has!("avx512vl") && has!("avx512vnni") && has!("avx512bf16") && has!("avx512vbmi") {
                return Some("avx512-vnni");
            }
            if has!("avxvnni") { return Some("avx-vnni"); }
        }
    }
    None
}

fn qwen_cpu_directory(base: &Path, model: &str) -> Option<PathBuf> {
    let pins = qwen_cpu_pins();
    let tier = qwen_cpu_tier()?;
    let variants = pins.decoders.get(model)?;
    let expected = variants.get(tier)?;
    let directory = if variants.keys().any(|name| base.join(name).exists()) {
        base.join(tier)
    } else {
        // An existing single-tier engineering install is only compatible with
        // the exact decoder validated for this CPU and this model.
        if crate::audio::file_sha256(&base.join(QWEN_DECODER)).ok()? != *expected { return None; }
        base.to_owned()
    };
    (directory.join(QWEN_DECODER).is_file()
        && pins.common.keys().chain(pins.sessions.get(model)?.keys()).all(|name| directory.join(name).is_file())).then_some(directory)
}

fn verify_qwen_cpu(directory: &Path, model: &str, cancelled: &AtomicBool) -> Result<(), String> {
    let pins = qwen_cpu_pins();
    let expected = qwen_cpu_tier()
        .and_then(|tier| pins.decoders.get(model)?.get(tier))
        .ok_or("No compatible Qwen CPU runtime")?;
    let session = pins.sessions.get(model).ok_or("Missing CPU session identity")?;
    let files = pins.common.iter().chain(session).map(|(name, sha)| (name.as_str(), sha))
        .chain(std::iter::once((QWEN_DECODER, expected)));
    for (name, sha) in files {
        if cancelled.load(Ordering::Relaxed) { return Err("cancelled".into()); }
        if !crate::audio::file_sha256(&directory.join(name)).is_ok_and(|actual|
            actual == *sha) {
            return Err("The Qwen CPU runtime failed verification".into());
        }
    }
    Ok(())
}

fn model_runtime(root: &Path, model: &str, device: &str) -> Option<PathBuf> {
    let model_root = root.join(runtime_family(model)?);
    let path = match device {
        "cpu" if model == NEMOTRON && !root.join("cpu").join(WORKER).is_file() => model_root,
        "cpu" if matches!(model, QWEN_SMALL | QWEN_LARGE | RUMBLE) => {
            return qwen_cpu_directory(&model_root.join(device), model);
        }
        "cpu" => model_root.join(device),
        "cuda" => crate::streaming_cuda::resolve_directory(model_root.join(device), WORKER)?,
        _ => return None,
    };
    let complete = match model {
        NEMOTRON => path.join(WORKER).is_file() && path.join("libopencc_engine.dll").is_file(),
        ORUKEET => path.join(WORKER).is_file() && path.join("libopencc_engine.dll").is_file()
            && (device != "cuda" || crate::streaming_cuda::is_split(&path)),
        RUMBLE => [WORKER, "libopencc_engine.dll", "opencc_rumble_session.dll", "opencc_quickasr_decoder.dll"]
            .iter().all(|component| path.join(component).is_file()),
        _ => [WORKER, "libopencc_engine.dll", "opencc_frozen_qwen_session.dll", "opencc_quickasr_decoder.dll"]
            .iter().all(|component| path.join(component).is_file()),
    };
    complete.then_some(path)
}

#[tauri::command]
pub fn streaming_models() -> Result<Vec<StreamingModel>, String> {
    let root = runtime_root()?;
    let saved = get_streaming_profile()?.map(|profile| profile.model_weights).unwrap_or_default();
    let cache = crate::folder_preferences::live_model_directory()
        .or_else(|| crate::worker::default_model_directory().ok());
    Ok([
        (NEMOTRON, "Nemotron 3.5 Streaming 0.6B"),
        (RUMBLE, "Rumble-2-Flash INT8"),
        (QWEN_SMALL, "Qwen3-ASR 0.6B INT8"),
        (QWEN_LARGE, "Qwen3-ASR 1.7B INT8"),
        (ORUKEET, "Orukeet r3 Q8_0"),
    ].into_iter()
        .map(|(id, name)| {
            // Keep the five registered choices independent of installed
            // runtimes. The start path still validates the selected device.
            let devices = installed_devices(&root, id);
            let has_cached_weights = model_paths(cache.as_deref(), &root, id, saved.get(id))
                .any(|path| candidate_weights(&path, id) && (qwen_weights(id).is_none()
                    || controller_directory(&path, id, None).is_some()
                    || devices.iter().any(|device| {
                        let runtime = model_runtime(&root, id, device);
                        controller_directory(&path, id, runtime.as_deref()).is_some()
                    })));
            StreamingModel { id, name, devices, languages: supported_languages(id), has_cached_weights,
                supports_microphone: CAPTURE_MODELS.contains(&id) }
        }).collect())
}

fn validate_device(model: &str, device: &str) -> Result<(), String> {
    if installed_devices(&runtime_root()?, model).contains(&device) { Ok(()) }
    else { Err("The selected model is unavailable on this OpenCC Streaming device.".into()) }
}

fn prepared_model_path(cache: &Path, model: &str) -> Option<PathBuf> {
    if let Some(variant) = qwen_weights(model) {
        return Some(cache.join("models").join(variant.sha256).join(variant.file));
    }
    // The managed Worker stores single-file models by content hash, multi-file
    // checkpoints by model ID. The offline Orukeet file has a different hash.
    live_model_bundle(model).map(|bundle| {
        let key = if bundle.sidecars.is_empty() { bundle.weights.sha256 } else { model };
        cache.join("models").join(key).join(bundle.weights.file_name)
    })
}

fn asset_size_matches(path: &Path, asset: &LiveModelAsset<'_>) -> bool {
    path.metadata().is_ok_and(|meta| meta.is_file() && meta.len() == asset.bytes)
}

fn asset_hash_matches(path: &Path, asset: &LiveModelAsset<'_>) -> bool {
    verified_assets::verify(&[(path.to_owned(),asset.sha256.to_owned())]).is_ok()
}

fn candidate_weights(path: &Path, model: &str) -> bool {
    if !path.is_absolute() || !path.is_file() { return false; }
    if let Some(variant) = qwen_weights(model) {
        return path.extension().and_then(|ext| ext.to_str()).is_some_and(|ext| ext.eq_ignore_ascii_case("gguf"))
            && path.metadata().is_ok_and(|meta| meta.len() == variant.bytes);
    }
    let Some(assets) = live_model_bundle(model) else { return false };
    if path.file_name().and_then(|name| name.to_str()) != Some(assets.weights.file_name)
        || !asset_size_matches(path, &assets.weights)
    {
        return false;
    }
    let Some(parent) = path.parent() else { return false };
    assets.sidecars.iter().all(|asset| {
        let file = parent.join(asset.file_name);
        // Verify the large Rumble checkpoint when applying the model. Listing
        // models still checks every required file and all tokenizer identities.
        asset_size_matches(&file, asset)
            && ((model == RUMBLE && asset.file_name == "model.safetensors")
                || asset_hash_matches(&file, asset))
    })
}

fn controller_directory(weights: &Path, model: &str, runtime: Option<&Path>) -> Option<PathBuf> {
    // Rumble's GGUF, checkpoint and tokenizer are one managed bundle.
    // Unlike Qwen it cannot use a controller copied from a runtime directory.
    if model == RUMBLE {
        return weights.parent().filter(|_| candidate_weights(weights, model)).map(Path::to_owned);
    }
    let assets = qwen_controller_assets(model)?;
    [weights.parent().map(Path::to_owned), runtime.map(|dir| dir.join("model"))]
        .into_iter().flatten().find(|directory| {
            assets.iter().all(|asset| asset_size_matches(&directory.join(asset.file_name), asset))
        })
}

fn model_paths(cache: Option<&Path>, runtime: &Path, model: &str, saved: Option<&PathBuf>) -> impl Iterator<Item = PathBuf> {
    cache.and_then(|directory| prepared_model_path(directory, model)).into_iter()
        .chain(prepared_model_path(runtime, model)).chain(saved.cloned())
}

#[path = "../../../../../integrations/streaming/verified_assets.rs"]
pub(crate) mod verified_assets;

struct VerifiedModel {
    weights: PathBuf,
    assets: PathBuf,
    _guards: Vec<fs::File>,
}

fn verify_model_bundle(path: &Path, model: &str, runtime: Option<&Path>, cancelled: &AtomicBool) -> Option<VerifiedModel> {
    if cancelled.load(Ordering::Acquire) { return None; }
    let (asset, sidecars) = live_model_assets(model)?;
    if !candidate_weights(path, model) { return None; }
    let directory = if qwen_weights(model).is_some() {
        controller_directory(path,model,runtime)
    } else { path.parent().map(Path::to_owned) };
    let directory = directory?;
    let mut files = vec![(path.to_owned(),asset.sha256.to_owned())];
    files.extend(sidecars.iter().map(|pin|(directory.join(pin.file_name),pin.sha256.to_owned())));
    let guards = pin_model_files(&files, cancelled).ok()?;
    Some(VerifiedModel { weights: path.to_owned(), assets: directory, _guards: guards })
}

pub(crate) fn pin_model_files(files: &[(PathBuf, String)], cancelled: &AtomicBool) -> Result<Vec<fs::File>, String> {
    let guards = files.iter().map(|(p,_)| crate::worker::read_guard(p))
        .collect::<Result<Vec<_>,_>>()?;
    verified_assets::verify_with(files, |file| {
        crate::audio::file_sha256_until(file, || cancelled.load(Ordering::Acquire))
    })?;
    if cancelled.load(Ordering::Acquire) { return Err("Cancelled".into()); }
    Ok(guards)
}

#[cfg(all(test, windows))]
#[test]
fn model_pin_covers_load_and_rejects_replaced_or_cancelled_input() {
    let file = std::env::temp_dir().join(format!("live-pin-{}", uuid::Uuid::new_v4()));
    fs::write(&file, b"valid").unwrap();
    let files = [(file.clone(), crate::audio::file_sha256(&file).unwrap())];
    let cancel = AtomicBool::new(false);
    let pinned = pin_model_files(&files, &cancel).unwrap();
    assert!(fs::OpenOptions::new().write(true).open(&file).is_err());
    drop(pinned);
    cancel.store(true, Ordering::Release);
    assert!(pin_model_files(&files, &cancel).is_err());
    cancel.store(false, Ordering::Release);
    fs::write(&file, b"wrong").unwrap();
    assert!(pin_model_files(&files, &cancel).is_err());
    fs::remove_file(file).unwrap();
}

fn model_weights(model: &str, saved_path: Option<&PathBuf>, runtime: Option<&Path>, cancelled: &AtomicBool) -> Result<VerifiedModel, String> {
    let cache = crate::folder_preferences::live_model_directory()
        .or_else(|| crate::worker::default_model_directory().ok());
    let mut seen = std::collections::BTreeSet::new();
    model_paths(cache.as_deref(), &runtime_root()?, model, saved_path)
        .filter(|path| seen.insert(path.clone()))
        .find_map(|path| verify_model_bundle(&path,model,runtime,cancelled))
        .ok_or_else(|| "live_model_unavailable".into())
}

fn save(profile: &StreamingProfile) -> Result<(), String> {
    let path = profile_path()?;
    let parent = path.parent().ok_or("Invalid OpenCC Streaming settings path.")?;
    fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    let temp = parent.join(format!("profile-{}.tmp", uuid::Uuid::new_v4()));
    let bytes = serde_json::to_vec(profile).map_err(|error| error.to_string())?;
    fs::write(&temp, bytes).map_err(|error| error.to_string())?;
    fs::rename(&temp, &path).inspect_err(|_| { let _ = fs::remove_file(&temp); })
        .map_err(|error| error.to_string())
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveHostState {
    #[serde(default)]
    closed: bool,
    #[serde(default)]
    title: String,
    #[serde(default)]
    pid: u32,
    host: String,
    enabled: bool,
    ready: bool,
    #[serde(default)]
    has_audio: bool,
    #[serde(default)]
    audio_active: bool,
    #[serde(default)]
    captions_published: bool,
    #[serde(default)]
    playback: Option<String>,
    #[serde(default)]
    stopping: bool,
    request_id: String,
    error: String,
    #[serde(default)]
    error_kind: String,
    #[serde(default)]
    media_request_id: String,
    #[serde(default)]
    media_status: String,
    #[serde(default)]
    media_cancelled_id: String,
}

fn live_hosts_root() -> Result<PathBuf, String> {
    Ok(profile_path()?.parent().ok_or("OpenCC Live settings are unavailable.")?.join("live-hosts"))
}

fn launching_host() -> Option<uuid::Uuid> {
    let mut args = std::env::args_os().skip(1);
    if args.next()?.as_os_str() != "--opencc-live-host" { return None; }
    let raw = args.next()?;
    let id = uuid::Uuid::parse_str(raw.to_str()?).ok()?;
    (!id.is_nil() && args.next().is_none()).then_some(id)
}

fn live_host_directory(host_id: Option<String>) -> Result<Option<PathBuf>, String> {
    let id = match host_id {
        Some(value) => Some(uuid::Uuid::parse_str(&value).map_err(|_| "Invalid OpenCC Live host.")?),
        None => launching_host(),
    };
    match id {
        Some(value) if !value.is_nil() => Ok(Some(live_hosts_root()?.join(value.to_string()))),
        Some(_) => Err("Invalid OpenCC Live host.".into()),
        None => Ok(None),
    }
}

fn open_host_process(pid: u32) -> Option<OwnedHandle> {
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE};
    if pid == 0 { return None; }
    let handle = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, pid) };
    if handle.is_null() { return None; }
    Some(unsafe { OwnedHandle::from_raw_handle(handle) })
}

fn host_wait(process: &OwnedHandle) -> u32 {
    unsafe { windows_sys::Win32::System::Threading::WaitForSingleObject(process.as_raw_handle(), 0) }
}

fn host_running(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::WAIT_TIMEOUT;
    open_host_process(pid).is_some_and(|process| host_wait(&process) == WAIT_TIMEOUT)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct HostSource {
    id: String,
    label: String,
    title: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveHosts {
    launching_host: Option<uuid::Uuid>,
    hosts: Vec<HostSource>,
    disconnected_app: Option<String>,
}

// Recheck just the selected process in the existing discovery tick. A PID
// can be reused, so a replacement process must never inherit a selection.
fn same_audio_application(source: &str) -> bool {
    use windows_sys::Win32::{
        Foundation::{FILETIME, WAIT_TIMEOUT},
        System::Threading::{GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE},
    };
    let Some((pid, stamp)) = source.strip_prefix("app:").and_then(|s| s.split_once(':')) else { return false };
    let (Ok(pid), Ok(stamp)) = (pid.parse::<u32>(), stamp.parse::<u64>()) else { return false };
    if pid == 0 || stamp == 0 { return false; }
    unsafe {
        let raw = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE, 0, pid);
        if raw.is_null() { return false; }
        let handle = OwnedHandle::from_raw_handle(raw);
        let [mut created, mut exited, mut kernel, mut user] = [FILETIME::default(); 4];
        GetProcessTimes(raw, &mut created, &mut exited, &mut kernel, &mut user) != 0
            && ((u64::from(created.dwHighDateTime) << 32) | u64::from(created.dwLowDateTime)) == stamp
            && host_wait(&handle) == WAIT_TIMEOUT
    }
}

#[tauri::command]
pub fn list_live_hosts(selected_app: Option<String>) -> Result<LiveHosts, String> {
    // App audio is independent of any host installation. Check the exact
    // process lifetime without reading a host registry or consulting volume.
    if let Some(id) = selected_app.filter(|id| id.starts_with("app:")) {
        let disconnected_app = (!same_audio_application(&id)).then_some(id);
        return Ok(LiveHosts { launching_host: None, hosts: Vec::new(), disconnected_app });
    }
    let launching_host = launching_host();
    let mut hosts = Vec::new();
    if let Ok(entries) = fs::read_dir(live_hosts_root()?) {
        for entry in entries.flatten() {
            if !entry.file_type().is_ok_and(|kind| kind.is_dir()) { continue; }
            let id = entry.file_name().to_string_lossy().into_owned();
            let Ok(token) = uuid::Uuid::parse_str(&id) else { continue };
            let Ok(state) = read_live_host(&entry.path()) else { continue };
            if state.closed || (!host_running(state.pid) && !(state.pid == 0 && Some(token) == launching_host)) { continue; }
            let label = if state.title.is_empty() { state.host } else { format!("{} · {}", state.host, state.title) };
            hosts.push(HostSource { id, label, title: state.title });
        }
    }
    hosts.sort_by(|left, right| left.label.cmp(&right.label).then_with(|| left.id.cmp(&right.id)));
    Ok(LiveHosts { launching_host, hosts, disconnected_app: None })
}

fn read_live_host(path: &Path) -> Result<LiveHostState, String> {
    let bytes = fs::read(path.join("state.json"))
        .map_err(|_| "The playback host is no longer connected.".to_string())?;
    if bytes.len() > 4096 { return Err("Invalid OpenCC Live host state.".into()); }
    serde_json::from_slice(&bytes).map_err(|_| "Invalid OpenCC Live host state.".into())
}

pub(crate) fn is_desktop_launch() -> bool {
    let mut args = std::env::args_os().skip(1);
    args.next().is_none_or(|arg| arg == "--opencc-live" && args.next().is_none())
}

pub(crate) fn live_window_requested() -> bool {
    launching_host().is_some() || {
        let mut args = std::env::args_os().skip(1);
        args.next().is_some_and(|arg| arg == "--opencc-live") && args.next().is_none()
    }
}

pub(crate) use crate::workspace_entry::is_live_window;

#[tauri::command]
pub fn get_live_host_state(host_id: Option<String>) -> Result<Option<LiveHostObservation>, String> {
    use windows_sys::Win32::Foundation::{WAIT_OBJECT_0, WAIT_TIMEOUT};
    // A retained process handle proves exit even if the state file has vanished or the PID is reused.
    static OBSERVED: Mutex<BTreeMap<PathBuf, (u32, Option<OwnedHandle>)>> = Mutex::new(BTreeMap::new());
    let Some(path) = live_host_directory(host_id)? else { return Ok(None); };
    let mut observed = OBSERVED.lock().map_err(|_| "Could not observe the playback host.")?;
    if let Some((_, process)) = observed.get_mut(&path) {
        if process.as_ref().is_none_or(|process| host_wait(process) == WAIT_OBJECT_0) {
            *process = None;
            return Ok(Some(LiveHostObservation::Closed { closed: true }));
        }
    }
    let state = read_live_host(&path)?;
    if state.closed && !state.enabled && !state.stopping {
        observed.insert(path, (state.pid, None));
        return Ok(Some(LiveHostObservation::Closed { closed: true }));
    }
    if let Some((pid, Some(process))) = observed.get(&path) {
        if *pid != state.pid || host_wait(process) != WAIT_TIMEOUT {
            return Err("Could not confirm the playback host state.".into());
        }
    } else {
        let process = open_host_process(state.pid).filter(|process| host_wait(process) == WAIT_TIMEOUT)
            .ok_or("Could not confirm the playback host state.")?;
        observed.insert(path, (state.pid, Some(process)));
    }
    Ok(Some(LiveHostObservation::State(state)))
}

#[derive(Serialize)]
#[serde(untagged)]
pub enum LiveHostObservation {
    State(LiveHostState),
    Closed { closed: bool },
}

#[tauri::command]
pub async fn request_live_host_enabled(enabled: bool, host_id: Option<String>, request_id: String,
    media_request_id: Option<uuid::Uuid>) -> Result<(), String>
{
    let path = live_host_directory(host_id)?.ok_or("Open OpenCC Live from the playback host.")?;
    let id = uuid::Uuid::parse_str(&request_id).map_err(|_| "Invalid playback request ID.")?;
    if id.is_nil() { return Err("Invalid playback request ID.".into()); }
    tauri::async_runtime::spawn_blocking(move || {
        let current = read_live_host(&path)?;
        if current.closed || (current.pid != 0 && !host_running(current.pid)) {
            return Err("The playback host is no longer connected.".into());
        }
        let temporary = path.join(format!("request-{id}.tmp"));
        let expires_at = SystemTime::now().duration_since(UNIX_EPOCH)
            .map_err(|_| "Could not timestamp the playback request.")?
            .as_millis() as u64 + 3000;
        let bytes = serde_json::to_vec(&serde_json::json!({
            "id": id, "enabled": enabled, "ownerPid": std::process::id(), "expiresAt": expires_at,
            "mediaRequestId": media_request_id,
        }))
            .map_err(|error| error.to_string())?;
        fs::write(&temporary, bytes).map_err(|error| error.to_string())?;
        fs::rename(&temporary, path.join("request.json")).inspect_err(|_| { let _ = fs::remove_file(&temporary); })
            .map_err(|error| error.to_string())?;
        Ok(())
    }).await.map_err(|_| "Could not change OpenCC Live state.".to_string())?
}

#[tauri::command]
pub fn get_streaming_profile() -> Result<Option<StreamingProfile>, String> {
    let path = profile_path()?;
    match fs::read(path) {
        Ok(bytes) if bytes.len() <= 65536 => {
            let mut profile: StreamingProfile = serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
            if profile.version != 1 {
                return Err("Unsupported OpenCC Streaming profile version.".into());
            }
            // A retired precision requires an explicit new choice. Keep the saved file untouched.
            if !LIVE_RESOURCE_MODELS.contains(&profile.model_id.as_str())
                || (profile.model_id == ORUKEET && (profile.language != "auto"
                    || profile.precision.as_deref() != Some("Q8_0")
                    || !candidate_weights(&profile.weights, ORUKEET)))
                || (profile.model_id == RUMBLE && profile.precision.as_deref() != Some("INT8"))
                || (qwen_weights(&profile.model_id).is_some()
                    && profile.precision.as_deref().is_some_and(|p| p != "INT8")) {
                return Ok(None);
            }
            profile.model_weights.retain(|id, _| LIVE_RESOURCE_MODELS.contains(&id.as_str()));
            // Preserve the user's visible choice, including legacy generic en.
            // Resolve the native prompt independently, never merging regions.
            profile.native_language = resolve_model_language(&profile.model_id, &profile.language);
            profile.model_weights.insert(profile.model_id.clone(), profile.weights.clone());
            Ok(Some(profile))
        }
        Ok(_) => Err("OpenCC Streaming profile is too large.".into()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}

#[tauri::command]
pub async fn set_streaming_options(model_id: String, language: String, device: String) -> Result<StreamingProfile, String> {
    let native_language = Some(resolve_model_language(&model_id, &language)
        .ok_or("The selected model does not support this Live language.")?);
    validate_device(&model_id, &device)?;
    let root = runtime_root()?;
    tauri::async_runtime::spawn_blocking(move || {
        static SETTINGS_WRITE: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _write = SETTINGS_WRITE.lock().map_err(|_| "Could not save OpenCC Live settings.")?;
        let mut model_paths = get_streaming_profile()?.map(|profile| profile.model_weights).unwrap_or_default();
        // An explicit switch action already verified the managed archive.
        // Ordinary profile changes without that ticket still prepare normally.
        let cache = crate::worker::live_resource_paths()?.1;
        let prepared = RECORDING_READY.lock().map_err(|_| "Recording preparation unavailable.")?
            .as_ref().filter(|ticket| ticket.choice.model == model_id && ticket.choice.device == device
                && Some(&ticket.choice.language) == native_language.as_ref() && ticket.choice.cache == cache)
            .map(|ticket| ticket.runtime.clone());
        let selected = match prepared {
            Some(runtime) => runtime,
            None => prepare_capture_runtime(&root, &model_id, &device, &AtomicBool::new(false), &|_| {})?,
        };
        if selected.verified.get().is_none() {
            let verified = model_weights(&model_id, model_paths.get(&model_id), Some(&selected.directory), &AtomicBool::new(false))?;
            selected.verified.set(verified).map_err(|_| "live_model_unavailable")?;
        }
        let weights = selected.verified.get().ok_or("live_model_unavailable")?.weights.clone();
        model_paths.insert(model_id.clone(), weights.clone());
        let precision = if model_id == ORUKEET { Some("Q8_0".into()) }
            else if model_id == RUMBLE { Some("INT8".into()) }
            else { qwen_weights(&model_id).map(|variant| variant.precision.to_owned()) };
        let profile = StreamingProfile { version: 1, model_id, precision, language, native_language, device, weights, model_weights: model_paths };
        save(&profile)?;
        Ok(profile)
    }).await.map_err(|_| "Could not save OpenCC Live settings.".to_string())?
}

#[path = "../../../../../integrations/streaming/recording_drafts.rs"]
pub(crate) mod recording_drafts;

#[derive(Default)]
pub struct LiveMicrophone(
    Mutex<Option<MicrophoneJob>>,
    Arc<recording_drafts::Drafts<crate::recording_subtitles::Draft>>,
);

impl LiveMicrophone {
    pub(crate) fn recovery_store(&self) -> Arc<recording_drafts::Drafts<crate::recording_subtitles::Draft>> {
        self.1.clone()
    }
    pub(crate) fn recording_active(&self) -> bool {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).as_ref()
            .is_some_and(|job| job.recording && !job.finished.load(Ordering::Acquire))
    }
    pub(crate) fn needs_confirmation(&self) -> bool {
        self.1.needs_confirmation()
    }
    pub(crate) fn discard_unsaved(&self, id: &str) -> bool {
        self.1.discard_unsaved(id, |draft| draft.discard_for_close())
    }
}

// The OS dialog owns the destination. Reserve the original take through
// dismissal and publication without locking the store while the user chooses.
#[tauri::command]
pub async fn save_live_recording(window: WebviewWindow, state: State<'_, LiveMicrophone>, session: String,
                                 request: Option<String>)
    -> Result<Option<serde_json::Value>, &'static str> {
    let id = uuid::Uuid::parse_str(&session).map_err(|_| "recording")?;
    let request = request.and_then(|s| uuid::Uuid::parse_str(&s).ok());
    let owner = window.hwnd().map_err(|_| "save")?.0 as isize;
    let held = state.1.clone();
    tauri::async_runtime::spawn_blocking(move || {
        held.save_recording(&id.to_string(), |draft| {
            let confirmed = || {
                if let Some(request) = request {
                    let _ = window.emit("opencc-live-microphone", serde_json::json!({
                        "event":"save-confirmed","session":id.to_string(),"request":request.to_string(),
                    }));
                }
            };
            if draft.has_missing_sidecar() { confirmed(); }
            draft.choose_and_save(|name, paired| {
                let path = crate::export::choose_recording(owner, name, paired)?;
                if path.is_some() { confirmed(); }
                Ok(path)
            }, crate::worker::align_recording)
        }).ok_or("recording")?
    }).await.map_err(|_| "save")?
}

struct MicrophoneJob {
    session: uuid::Uuid,
    control: ChildStdin,
    recording: bool,
    recorded_dictation: bool,
    captions: Option<crate::live_captions::Captions>,
    stop_sent: Option<std::time::Instant>,
    finished: std::sync::Arc<AtomicBool>,
}

// The private worker pipe is owned by one take. The optional first reply
// releases the original caret while the MP3 is still closing. Older workers
// send just final. A rejection or an uncertain insertion consumes the same
// one-shot right as a successful insertion.
fn finish_caret_once(
    verdict: &mut Option<&'static str>,
    session: &str,
    event: &serde_json::Value,
    committed: &str,
    immutable: bool,
    deliver: impl FnOnce(Option<&str>) -> &'static str,
) {
    if verdict.is_some() { return; }
    let complete = match event["event"].as_str() {
        Some("dictation_final") => {
            if event["session"] != session { return; }
            event["finalizedSamples16k"].as_u64().is_some_and(|n| n > 0)
        }
        Some("final") => event["recordingIssue"] == "",
        _ => false,
    };
    let accepted = complete && immutable && !committed.trim().is_empty() && event["text"] == committed;
    *verdict = Some(deliver(accepted.then_some(committed)));
}

// The old committed prefix is immutable. Compare only its extension and
// the current draft with the previous draft. A repeated preview, moving
// unchanged words across the commit boundary or retracting a suffix must
// not keep the speech indicator lit. Never filter the actual transcript.
fn new_caption_activity(previous: &mut String, extension: &str, draft: &str) -> bool {
    let mut old = previous.chars().filter(|c| !c.is_whitespace());
    let changed = extension.chars().chain(draft.chars())
        .filter(|c| !c.is_whitespace())
        .any(|c| old.next() != Some(c));
    draft.clone_into(previous);
    changed
}

fn microphone_command(runtime: &Path) -> Command {
    let mut command = Command::new(runtime.join(WORKER));
    command.current_dir(runtime).creation_flags(NO_CONSOLE);
    command
}

const INPUT_RUNTIME_MISSING: &str = "live_input_runtime_missing";

fn input_runtime(root: &Path) -> Result<PathBuf, String> {
    // A deferred GPU model can be selectable before its engine arrives.
    // Source discovery still needs a self-contained installed Worker.
    DEVICES.into_iter()
        .find_map(|device| CAPTURE_MODELS.into_iter().find_map(|model|
            model_runtime(root, model, device).filter(|dir| !crate::streaming_cuda::is_split(dir))))
        .ok_or_else(|| INPUT_RUNTIME_MISSING.to_owned())
}

#[tauri::command]
pub async fn list_live_inputs(window: WebviewWindow) -> Result<Vec<serde_json::Value>, String> {
    if is_live_window(&window) {
        live_endpoints::observe(&window);
    }
    tauri::async_runtime::spawn_blocking(move || {
        let runtime = input_runtime(&runtime_root()?)?;
        let mut command = microphone_command(&runtime);
        command.arg("--list-inputs");
        let output = command.output().map_err(|error| match error.raw_os_error() {
            // Missing file, directory, module, entry point or invalid executable.
            Some(2 | 3 | 126 | 127 | 193) => INPUT_RUNTIME_MISSING.to_owned(),
            _ => error.to_string(),
        })?;
        if !output.status.success() {
            // The Windows loader can fail after CreateProcess succeeds.
            return Err(match output.status.code().map(|code| code as u32) {
                Some(0xc0000135 | 0xc0000139 | 0xc000007b) => INPUT_RUNTIME_MISSING,
                _ => "Could not list audio inputs.",
            }.to_owned());
        }
        let mut inputs: Vec<serde_json::Value> = Vec::new();
        for line in BufReader::new(output.stdout.as_slice()).lines() {
            let item: serde_json::Value = serde_json::from_str(&line.map_err(|x| x.to_string())?)
                .map_err(|_| "Invalid audio input response.")?;
            if item["event"] == "input" && item["id"].is_string() && item["label"].is_string()
                && !matches!(item["kind"].as_str(), Some("browser" | "player")) {
                inputs.push(item);
            }
        }
        *MEETING_INPUTS.lock().map_err(|_| "Could not list audio inputs.")? = inputs.iter()
            .filter(|row| row["meetingMix"] == 1)
            .filter_map(|row| row["id"].as_str().map(str::to_owned)).collect();
        let found: std::collections::BTreeSet<_> = inputs.iter()
            .filter(|row| row["kind"] == "application")
            .filter_map(|row| row["id"].as_str())
            .filter(|id| id.starts_with("app:"))
            .map(str::to_owned).collect();
        let mut known = DISCOVERED_APPS.lock().map_err(|_| "Could not list audio inputs.")?;
        known.retain(|id| found.contains(id) || same_audio_application(id));
        known.extend(found);
        Ok(inputs)
    }).await.map_err(|_| "Could not list audio inputs.".to_string())?
}

#[tauri::command]
pub fn start_live_microphone(
    window: WebviewWindow, state: State<'_, LiveMicrophone>, session: String, input: String,
    recording_directory: Option<PathBuf>, dictation: Option<bool>, additional_inputs: Option<Vec<String>>,
) -> Result<(), String> {
    let session = uuid::Uuid::parse_str(&session).map_err(|_| "Invalid OpenCC Live session.")?;
    if session.is_nil() || input.is_empty() || input.len() > 512 || input.contains('\0') {
        return Err("Invalid audio source.".into());
    }
    let mut job = state.0.lock().map_err(|_| "OpenCC Live is unavailable.")?;
    if job.as_ref().is_some_and(|value| !value.finished.load(Ordering::Acquire)) {
        return Err("Stop the current recording first.".into());
    }
    let profile = get_streaming_profile()?.ok_or("live_model_unavailable")?;
    if !CAPTURE_MODELS.contains(&profile.model_id.as_str()) { return Err("This model does not support microphone input.".into()); }
    validate_device(&profile.model_id, &profile.device)?;
    let language = resolve_model_language(&profile.model_id, &profile.language)
        .ok_or("Choose a supported recognition language.")?;
    // Recheck after any model preparation, before opening the input device.
    let shortcut=crate::live_dictation::requested_recording(session);
    if !valid_capture_intent(&input,shortcut,recording_directory.is_some()) {return Err("dictation_target".into());}
    let extra_inputs = additional_inputs.unwrap_or_default();
    validate_meeting_inputs(&input, &extra_inputs, recording_directory.is_some(), shortcut.is_some())?;
    if let Some(dir)=&recording_directory {crate::folder_preferences::verify_recording_directory(dir)?;}
    let choice = RecordingChoice {
        session, input: input.clone(), extra_inputs,
        directory: recording_directory.clone(),
        model: profile.model_id.clone(), language: language.clone(), device: profile.device.clone(),
        cache: crate::worker::live_resource_paths()?.1,
    };
    let RecordingTicket { captions, tool, runtime, .. } = {
        let mut ready = RECORDING_READY.lock().map_err(|_| "Recording preparation unavailable.")?;
        consume_recording(&mut ready, &choice).ok_or("live_recording_not_prepared")?
    };
    // Older workers must never interpret a multi-input request as a
    // single stream. Keep the original single-input package usable.
    if !choice.extra_inputs.is_empty() && !crate::audio::file_sha256(&runtime.directory.join(WORKER))
        .is_ok_and(|sha| qwen_cpu_pins().common.get(WORKER) == Some(&sha)) {
        return Err("live_mix_unavailable".into());
    }
    // A saved profile or a deferred download is not authorization to run.
    // Keep the verified weights and controller files read-locked through load.
    let checked = runtime.verified.get().filter(|bundle| bundle.weights == profile.weights)
        .ok_or("live_model_unavailable")?;
    let assets = &checked.assets;
    let mut command = microphone_command(&runtime.directory);
    if let Some(bin) = &runtime.dependencies {
        crate::streaming_cuda::set_search_path(&mut command, bin)?;
    }
    let dictating=dictation==Some(true);
    if captions.is_none() { return Err("live_overlay_unavailable".into()); }
    if dictating != shortcut.is_some() || (dictating && !crate::live_dictation::begin(session,recording_directory.is_some())) {
        return Err("dictation_target".into());
    }
    let stage = recording_directory.as_ref().map(|dir|
        crate::recording_subtitles::SessionFolder::create(dir,session)).transpose()?;
    let output = match (stage.is_some(),dictating) {
        (true,_) if !choice.extra_inputs.is_empty() => "--meeting-mp3",
        (true,_) => "--microphone-mp3",
        (false,true) => "--dictation",
        (false,false) if playback_target(&input) => "--captions",
        _ => return Err("live_recording_not_prepared".into()),
    };
    // Only these capture paths use ApplicationPreroll, which withholds
    // ready until it has seen a non-silent packet on the selected source.
    let gates_on_signal = playback_target(&input) || !choice.extra_inputs.is_empty();
    command.arg(output).arg(&profile.weights)
        .arg(&language).arg("8")
        .arg(&profile.device).arg(&profile.model_id).arg(assets).arg(input);
    if let Some(stage)=&stage {
        command.arg(&stage.0).arg(session.to_string()).arg(&tool.as_ref().ok_or("live_recording_tool")?.path)
            .args(&choice.extra_inputs);
    }
    let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null())
        .spawn().map_err(|_| "Could not start OpenCC Live.")?;
    let control = child.stdin.take().ok_or("OpenCC Live did not open its control pipe.")?;
    let output = child.stdout.take().ok_or("OpenCC Live did not open its event pipe.")?;
    let finished = std::sync::Arc::new(AtomicBool::new(false));
    let recorded_dictation = dictating && stage.is_some();
    *job = Some(MicrophoneJob { session, control, recording: stage.is_some(), recorded_dictation, captions: captions.clone(), stop_sent: None, finished: finished.clone() });
    let drafts = state.1.clone();
    let take_id = session.to_string();
    if stage.is_some() { drafts.begin(&take_id); }
    std::thread::spawn(move || {
        let mut loading = Some((runtime.verified, runtime._code_guards));
        let mut reader = BufReader::new(output);
        let mut capture_lease = None;
        let mut terminal = None;
        let mut commits = Vec::new();
        let mut rolling = stage.as_ref().zip(tool.as_ref()).and_then(|(folder, encoder)| {
            crate::recording_subtitles::recording_timing::prefix::Rolling::start(
                take_id.clone(), language.clone(),
                folder.0.join(format!(".opencc-live-{take_id}.mp3.part")), encoder.path.clone(),
                |r, owner| crate::worker::align_recording_for(r, Some(owner)))
        });
        let mut final_prefix = String::new();
        let mut previous_draft = String::new();
        let mut immutable = true;
        let mut dictation_result = None;
        let mut listening = !dictating;
        let deliver = |text: Option<&str>, no_speech| {
            let outcome = crate::live_dictation::finish(session, text);
            if let Some(panel) = &captions {
                panel.finish_dictation(outcome, no_speech);
            }
            outcome
        };
        let mut no_speech = false;
        loop {
            let mut line = Vec::new();
            let n = (&mut reader).take(256 * 1024).read_until(b'\n', &mut line);
            if !matches!(n, Ok(size) if size > 0 && line.last() == Some(&b'\n')) { break; }
            let Ok(mut event) = serde_json::from_slice::<serde_json::Value>(&line) else { continue; };
            if event["event"] == "ready" || event["event"] == "waiting" { loading.take(); }
            if dictating && event["event"] == "ready" {
                // Only the first real packet of the still-authorized shortcut
                // can start its timer and replace the previous unsaved take.
                if listening { continue; }
                if !event["frames"].as_u64().is_some_and(|n| n > 0)
                    || !event["sampleRate"].as_u64().is_some_and(|n| n > 0)
                    || !crate::live_dictation::first_audio(session)
                {
                    use tauri::Manager;
                    let _ = stop_live_microphone(window.state::<LiveMicrophone>(), take_id.clone());
                    continue;
                }
                listening = true;
            }
            if !listening && event["event"] != "final" && event["event"] != "error" {
                continue;
            }
            if event["event"] == "dictation_final" {
                if recorded_dictation {
                    finish_caret_once(&mut dictation_result, &take_id, &event, &final_prefix, immutable,
                        |text| deliver(text, false));
                }
                // Never forward an insertion payload or its text to the WebView.
                continue;
            }
            if let Some(fields) = event.as_object_mut() {
                fields.insert("session".into(), serde_json::json!(session));
            }
            if let Some(display) = &captions {
                if stage.is_some() && event["event"] == "saving" {
                    display.input_closed();
                }
                if event["event"] == "ready" || event["event"] == "waiting" {
                    let onset = gates_on_signal && event["event"] == "ready"
                        && event["frames"].as_u64().is_some_and(|n| n > 0)
                        && event["sampleRate"].as_u64().is_some_and(|rate| rate > 0);
                    if onset { event["onset"] = serde_json::json!(true); }
                    display.waiting(onset);
                }
                if stage.is_some() && !dictating && (event["event"] == "ready" || event["event"] == "recording") {
                    display.recorded(event["frames"].as_u64().unwrap_or(0), event["sampleRate"].as_u64().unwrap_or(0));
                }
                if event["event"] == "text" {
                    if let (Some(stable), Some(partial)) = (event["committed"].as_str(), event["tail"].as_str()) {
                        display.update(stable, partial);
                    }
                }
            }
            if stage.is_none() && event["event"] == "ready" {event["textOnly"] = serde_json::json!(true);}
            // Do not recover cancelled dictation. A recording starts only
            // after the worker acknowledges accepted samples, never on selection.
            if !dictating && capture_lease.is_none() && event["frames"].as_u64().unwrap_or(0) > 0
                && matches!(event["event"].as_str(), Some("ready" | "recording")) {
                if let (Some(stage), Some(tool), Some(dir)) = (&stage, &tool, &recording_directory) {
                    capture_lease = crate::recording_recovery::track_capture(&take_id, &stage.0, dir, &tool.path);
                }
            }
            if stage.is_some() && event["event"] == "ready" {
                drafts.first_audio(&take_id, event["frames"].as_u64().unwrap_or(0),
                    event["sampleRate"].as_u64().unwrap_or(0), |d| d.discard());
            }
            let mut activity = false;
            if event["event"] == "text" {
                if let Some(text) = event["committed"].as_str() {
                    immutable &= text.starts_with(&final_prefix);
                    if immutable {
                        activity = new_caption_activity(&mut previous_draft, &text[final_prefix.len()..],
                            event["tail"].as_str().unwrap_or_default());
                    }
                    if immutable && text.len() > final_prefix.len() {
                        if let Some(end) = event["inputEnd16k"].as_u64() { commits.push((text.len(),end)); }
                        final_prefix.push_str(&text[final_prefix.len()..]);
                        if let Some(work) = rolling.as_mut() {
                            work.update(&final_prefix, &commits, 0);
                        }
                    }
                }
            }
            if event["event"] == "final" || event["event"] == "error" {
                if dictating {
                    no_speech = stage.is_none() && event["event"] == "final" && event["recordingIssue"] == "" &&
                        immutable && final_prefix.trim().is_empty() &&
                        event["text"].as_str().is_some_and(|value| value.trim().is_empty());
                    finish_caret_once(&mut dictation_result, &take_id, &event, &final_prefix, immutable,
                        |text| deliver(text, no_speech));
                }
                terminal = Some(event);
                break;
            }
            if event["event"]=="text" {
                // Text belongs to the native caption window or original caret.
                // Main-page status requires just a change signal.
                if !activity { continue; }
                event=serde_json::json!({"session":session,"event":"text","activity":true});
            }
            let _ = window.emit("opencc-live-microphone", event);
        }
        if terminal.is_none() { let _ = child.kill(); }
        let _ = child.wait();
        let mut event = terminal.unwrap_or_else(|| serde_json::json!({
            "event":"error", "session":session, "message":"The microphone session stopped."
        }));
        if dictating {
            // Resolve the caret before allowing the overlay to disappear.
            let verdict = dictation_result.get_or_insert_with(|| deliver(None, false));
            event["dictation"] = serde_json::json!(*verdict);
        } else if let Some(display) = &captions {
            if let Some(text) = event["text"].as_str() { display.update(text, ""); }
            display.finish();
        }
        let Some(stage)=stage else {
            // Neither captions nor plain dictation replace an unsaved recording.
            // Send only the acknowledgement, never text or a saveable file.
            let kind=if dictation_result==Some("cancelled") {"cancelled"} else if event["event"]=="final" {"final"} else {"error"};
            finished.store(true,Ordering::Release);
            let _=window.emit("opencc-live-microphone",serde_json::json!({
                "event":kind,"session":session,"textOnly":true,"dictation":dictation_result,
                "noSpeech":no_speech,
                "recordingIssue":event["recordingIssue"]
            }));
            return;
        };
        if dictation_result==Some("cancelled") {
            // Let Draft verify the exact session folder and native WAV identity
            // before releasing even an interrupted take. Never expose it as Save.
            if let Some(path)=event["recordingPath"].as_str() {
                let owner=event["recordingIdentity"].as_str().unwrap_or_default();
                if let Ok(mut draft)=crate::recording_subtitles::Draft::new(session,&stage,Path::new(path),owner,None) {
                    draft.discard();
                }
            }
            finished.store(true,Ordering::Release);
            let _=window.emit("opencc-live-microphone",serde_json::json!({"event":"cancelled","session":session}));
            return;
        }
        let mut timing_job = None;
        if event["event"] == "final" {
            let valid = event["recordingPath"].as_str().map(Path::new).is_some_and(|file| {
                file.parent() == Some(stage.0.as_path())
                    && file.extension().is_some_and(|ext| ext == "mp3")
                    && file.file_name().and_then(|name| name.to_str()).is_some_and(|s| s.starts_with("OpenCC Live "))
                    && fs::symlink_metadata(file).is_ok_and(|meta| meta.is_file() && meta.len() > 80)
                    && event["frames"].as_u64().unwrap_or_default() > 0
                    && event["sampleRate"].as_u64().unwrap_or_default() > 0
            });
            if valid {
                let wav = PathBuf::from(event["recordingPath"].as_str().unwrap());
                let owner = event["recordingIdentity"].as_str().unwrap_or_default();
                let clean = event["recordingIssue"] == "" && !owner.is_empty();
                let eligible = !owner.is_empty() && immutable && !final_prefix.trim().is_empty()
                    && event["text"] == final_prefix && crate::recording_subtitles::can_align(&event, &commits);
                let mut draft = if !owner.is_empty() {
                    crate::recording_subtitles::Draft::new(session, &stage, &wav, owner, None).ok()
                } else { None };
                if let Some(d) = draft.as_mut() {
                    d.remember(event["frames"].as_u64().unwrap_or_default(),
                        event["sampleRate"].as_u64().unwrap_or_default(), capture_lease.take());
                }
                let retained = eligible && draft.as_mut().zip(tool.as_ref())
                    .is_some_and(|(d, encoder)| d.retain_timing(&event, &language, &commits, &encoder.path));
                if retained {
                    timing_job = draft.as_mut().and_then(|d| d.schedule_timing());
                    if let Some(job) = timing_job.as_mut() {
                        job.prefix = rolling.take().map(|work| work.finish());
                    }
                }
                let pending = timing_job.is_some();
                let missing_timing = !pending && !final_prefix.trim().is_empty();
                let undelivered = recording_drafts::undelivered(dictation_result, &final_prefix);
                let recover = !clean || missing_timing || undelivered;
                if draft.is_some_and(|d| d.session() == session && drafts.complete(&take_id, d, recover)) {
                    if missing_timing && clean {event["recordingIssue"]=serde_json::json!("recognition");}
                    event["undelivered"] = serde_json::json!(undelivered);
                    event["draft"] = serde_json::json!(true);
                    event["hasTimedText"] = serde_json::json!(false);
                    event["timingPending"] = serde_json::json!(pending);
                    event["retryTiming"] = serde_json::json!(retained && !pending);
                    event["destination"] = serde_json::json!(recording_directory);
                } else {
                    // An unverified scratch path is not a published recording.
                    event["recordingPath"] = serde_json::Value::Null;
                    event["recordingIssue"] = serde_json::json!("storage");
                }
            } else if event["recordingPath"].as_str().is_some_and(|s| !s.is_empty()) {
                event["recordingPath"] = serde_json::Value::Null;
                event["recordingIssue"] = serde_json::json!("storage");
            }
        }
        drop(capture_lease);
        if let Some(fields)=event.as_object_mut(){fields.remove("text");}
        let pending = event["timingPending"] == true;
        finished.store(true, Ordering::Release);
        let _ = window.emit("opencc-live-microphone", event);
        // This thread already owns the original media-tool lease and session
        // folder. No capture or foreground lock is held during forced alignment.
        if let (Some(job), Some(tool)) = (timing_job.filter(|_| pending), tool.as_ref()) {
            let owner = job.owner.clone();
            let timed = job.run(tool, |r| crate::worker::align_recording_for(r, Some(&owner)),
                || drafts.protect_unsaved(&take_id));
            if owner.strong_count() == 0 { return; }
            let _ = window.emit("opencc-live-microphone", serde_json::json!({
                "session":session,"event":"timing-complete","hasTimedText":timed,
            }));
        }
    });
    Ok(())
}

// Settings only owns a panel, never a capture ticket. The prefix is not a
// valid recording UUID, so late preview commands cannot target a recording.
static PREVIEW: Mutex<Option<(String, crate::live_captions::Captions)>> = Mutex::new(None);

pub(crate) fn check_live_idle(window: &WebviewWindow) -> Result<(), &'static str> {
    use tauri::Manager;
    let mic = window.state::<LiveMicrophone>();
    if mic.0.lock().map_err(|_| "busy")?.as_ref().is_some_and(|j| !j.finished.load(Ordering::Acquire))
        || mic.needs_confirmation() || LIVE_DOWNLOAD.lock().map_err(|_| "busy")?.is_some()
        || RECORDING_READY.lock().map_err(|_| "busy")?.is_some()
        || PREVIEW.lock().map_err(|_| "busy")?.is_some() { return Err("busy"); }
    Ok(())
}

fn close_preview(key: &str) {
    if let Ok(mut panel) = PREVIEW.lock() {
        if panel.as_ref().is_some_and(|(id, _)| id == key) { panel.take(); }
    }
}

#[tauri::command]
pub fn live_caption_action(window: WebviewWindow, state: State<'_, LiveMicrophone>, session: String, action: String,
    progress_text: Option<String>, preview: Option<crate::live_captions::CaptionLabels>) -> Result<(), String> {
    if let Some(id) = session.strip_prefix("preview-") {
        let err = "live_overlay_unavailable";
        if !is_live_window(&window) || uuid::Uuid::parse_str(id).is_err() { return Err(err.into()); }
        if action == "close" { close_preview(&session); return Ok(()); }
        if action != "preview" {
            let panel = PREVIEW.lock().map_err(|_| err)?;
            return panel.as_ref().is_some_and(|(key, view)| key == &session && view.action(&action))
                .then_some(()).ok_or_else(|| err.into());
        }
        let labels = preview.ok_or(err)?;
        let shortcut = match labels.layout.as_deref() {
            Some("dictation") => Some(uuid::Uuid::nil()),
            Some("meeting" | "video") => None,
            _ => return Err(err.into()),
        };
        let main = window.hwnd().map_err(|_| err)?.0 as isize;
        let directory = profile_path()?.parent().map(Path::to_owned).ok_or(err)?;
        let busy = state.0.lock().map_err(|_| err)?.as_ref().is_some_and(|job| !job.finished.load(Ordering::Acquire));
        if busy || crate::live_captions::tail_visible(main) || LIVE_DOWNLOAD.lock().map_err(|_| err)?.is_some() ||
            RECORDING_READY.lock().map_err(|_| err)?.is_some() { return Err(err.into()); }
        let mut panel = PREVIEW.lock().map_err(|_| err)?;
        if panel.is_some() { return Err(err.into()); }
        let (end, key, closed) = (session.clone(), session.clone(), window.clone());
        let view = crate::live_captions::Captions::open_with_lock(labels, main, Some(directory), shortcut, move || {
            close_preview(&end);
            let _ = closed.emit("opencc-live-caption-preview", serde_json::json!({"session":end,"closed":true}));
            true
        }, move |locked| {
            let _ = window.emit("opencc-live-caption-preview", serde_json::json!({"session":key,"locked":locked}));
        })?;
        *panel = Some((session, view));
        return Ok(());
    }
    let session = uuid::Uuid::parse_str(&session).map_err(|_| "Invalid caption owner.")?;
    let guard = state.0.lock().map_err(|_| "Caption window unavailable.")?;
    let active = guard.as_ref().filter(|job| job.session == session && job.stop_sent.is_none() && !job.finished.load(Ordering::Acquire));
    let send = |captions: &crate::live_captions::Captions| {
        if action == "preparing" {
            progress_text.is_some_and(|text| captions.preparing(text))
        } else {
            captions.action(&action)
        }
    };
    if let Some(captions) = active.and_then(|job| job.captions.as_ref()) {
        return send(captions).then_some(()).ok_or("Caption window unavailable.".into());
    }
    // The surface exists even while assets are loading. Resolve only this
    // operation, including the interval between preparation and worker start.
    let preparing = LIVE_DOWNLOAD.lock().map_err(|_| "Caption window unavailable.")?;
    let ticket = RECORDING_READY.lock().map_err(|_| "Caption window unavailable.")?;
    let display = ticket.as_ref().filter(|t| t.choice.session == session)
        .and_then(|t| t.captions.as_ref())
        .or_else(|| preparing.as_ref().filter(|job| job.id == session.to_string()
            && !job.cancelled.load(Ordering::Acquire)).and_then(|job| job.captions.as_ref()));
    display.is_some_and(send)
        .then_some(()).ok_or("Caption window unavailable.".into())
}

#[tauri::command]
pub fn stop_live_microphone(state: State<'_, LiveMicrophone>, session: String) -> Result<(), String> {
    let session = uuid::Uuid::parse_str(&session).map_err(|_| "Invalid OpenCC Live session.")?;
    let mut job = state.0.lock().map_err(|_| "OpenCC Live is unavailable.")?;
    if let Some(active) = job.as_mut().filter(|value| value.session == session && !value.finished.load(Ordering::Acquire)) {
        // Do not queue another stop on a double click. A user retry after
        // the acknowledgement deadline targets this same worker pipe.
        if active.stop_sent.is_none_or(|at| at.elapsed() >= crate::live_captions::STOP_ACK) {
            // A legacy worker ignores the request and handles the ordinary
            // finish line. No application-wide flag or alternate worker route.
            let command = if crate::live_dictation::mark_stopping(session) {
                "quit\n".to_owned()
            } else if active.recorded_dictation {
                format!("dictation-final {session}\nfinish\n")
            } else {
                "finish\n".to_owned()
            };
            active.control.write_all(command.as_bytes()).map_err(|_| "Could not stop the recording.")?;
            active.stop_sent = Some(std::time::Instant::now());
            if let Some(display) = &active.captions { display.stopping(); }
        }
    }
    Ok(())
}

#[cfg(test)]
#[test]
fn input_discovery_distinguishes_missing_engine_from_silent_app() {
    let root = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    let cpu = root.join("cpu");
    std::fs::create_dir_all(&cpu).unwrap();
    // The staged program alone cannot list devices. No process or audio
    // is started here, even after the runtime is discoverable.
    std::fs::write(cpu.join(WORKER), b"fixture").unwrap();
    assert_eq!(input_runtime(&root).unwrap_err(), INPUT_RUNTIME_MISSING);
    std::fs::write(cpu.join("libopencc_engine.dll"), b"fixture").unwrap();
    assert_eq!(input_runtime(&root).unwrap(), cpu);
    std::fs::remove_file(cpu.join(WORKER)).unwrap();
    std::fs::remove_file(cpu.join("libopencc_engine.dll")).unwrap();
    std::fs::remove_dir(cpu).unwrap();
    std::fs::remove_dir(root).unwrap();
}

#[cfg(test)]
#[test]
fn speech_activity_needs_new_caption_content() {
    let mut draft = String::new();
    assert!(!new_caption_activity(&mut draft, "", "  "));
    assert!(new_caption_activity(&mut draft, "", "Don’t worry about him."));
    assert!(!new_caption_activity(&mut draft, "", "Don’t worry about him."));
    assert!(!new_caption_activity(&mut draft, "Don’t worry", " about him."));
    assert!(!new_caption_activity(&mut draft, " about him.", ""));
    assert!(!new_caption_activity(&mut draft, "", ""));
    assert!(new_caption_activity(&mut draft, " I can", " handle him."));
    assert!(new_caption_activity(&mut draft, "", " handle them."));
    assert!(!new_caption_activity(&mut draft, "", " handle"));
    assert!(!new_caption_activity(&mut draft, "", ""));
    assert!(new_caption_activity(&mut draft, "", "会议开始"));
    assert!(!new_caption_activity(&mut draft, "会议", "开始"));
    assert!(new_caption_activity(&mut draft, "开始", "了"));
    assert!(!new_caption_activity(&mut draft, "了", ""));
}

#[cfg(test)]
#[test]
fn dictation_final_precedes_archive_once() {
    use serde_json::json;
    let early = json!({"event":"dictation_final","session":"a","finalizedSamples16k":19200,"text":"full tail"});
    let legacy = json!({"event":"final","recordingIssue":"","text":"full tail"});
    let failed = json!({"event":"final","recordingIssue":"storage","text":"full tail"});
    for outcome in ["inserted", "cancelled", "delivery-unconfirmed", "interrupted"] {
        let mut verdict = None;
        finish_caret_once(&mut verdict, "b", &early, "full tail", true, |_| panic!("stale"));
        assert_eq!(verdict, None);
        finish_caret_once(&mut verdict, "a", &early, "full tail", true, |t| {
            assert_eq!(t, Some("full tail"));
            outcome
        });
        assert_eq!(verdict, Some(outcome));
        for duplicate in [&early, &failed, &legacy] {
            finish_caret_once(&mut verdict, "a", duplicate, "full tail", true, |_| panic!("retried"));
        }
    }
    for (msg, prefix, stable, expected) in [
        (&early, "full", true, None),
        (&early, "full tail", false, None),
        (&failed, "full tail", true, None),
        (&legacy, "full tail", true, Some("full tail")),
    ] {
        let mut verdict = None;
        finish_caret_once(&mut verdict, "a", msg, prefix, stable, |actual| {
            assert_eq!(actual, expected);
            "done"
        });
        assert_eq!(verdict, Some("done"));
    }
}

#[cfg(test)]
#[test]
#[ignore = "Requires a staged Windows streaming folder with both CPU variants"]
fn qwen_cpu_package_dispatch() {
    let root = PathBuf::from(std::env::var_os("OPENCC_TEST_STREAMING_ROOT").unwrap());
    let tier = qwen_cpu_tier().expect("Unsupported CPU for this fixture");
    for model in [QWEN_SMALL, QWEN_LARGE, RUMBLE] {
        let runtime = prepare_capture_runtime(&root, model, "cpu", &AtomicBool::new(false), &|_| {}).unwrap();
        assert_eq!(runtime.directory, root.join(model).join("cpu").join(tier));
        let other = if model == QWEN_SMALL { QWEN_LARGE } else { QWEN_SMALL };
        assert!(verify_qwen_cpu(&runtime.directory, other, &AtomicBool::new(false)).is_err());
        println!("OPENCC_CPU_RUNTIME|{}|{}", model, runtime.directory.display());
    }
}

#[cfg(test)]
#[test]
fn recording_start_is_scoped_and_single_use() {
    assert!(valid_capture_intent("USB", Some(false), false));
    assert!(valid_capture_intent("USB", Some(true), true));
    assert!(valid_capture_intent("USB", None, true));
    assert!(!valid_capture_intent("USB", Some(false), true));
    assert!(!valid_capture_intent("USB", Some(true), false));
    assert!(!valid_capture_intent("USB", None, false));
    for input in ["app:10:20", "render:x"] {
        assert!(valid_capture_intent(input, None, false));
        assert!(valid_capture_intent(input, None, true));
        assert!(!valid_capture_intent(input, Some(false), false));
        assert!(!valid_capture_intent(input, Some(true), true));
    }
    for old in ["file", "url", "file:vlc", "file:potplayer", "browser:chrome:new", "browser:edge:new"] {
        assert!(!valid_capture_intent(old, None, false));
        assert!(!valid_capture_intent(old, None, true));
        assert!(!valid_capture_intent(old, Some(true), true));
    }
    let session = uuid::Uuid::new_v4();
    let make = || RecordingChoice { session, input: "USB".into(), extra_inputs: vec![], directory: Some("out".into()),
        model: "qwen3-asr-0.6b".into(), language: "en".into(), device: "cpu".into(), cache: "cache".into() };
    let runtime = || CaptureRuntime { directory: "fixture".into(), dependencies: None, _code_guards: Arc::default(), verified: Arc::default() };
    let mut ready = Some(RecordingTicket { runtime: runtime(), choice: make(), captions: None, tool: None });
    for other in [
        RecordingChoice { session: uuid::Uuid::new_v4(), ..make() },
        RecordingChoice { input: "default".into(), ..make() },
        RecordingChoice { extra_inputs: vec!["second".into()], ..make() },
        RecordingChoice { language: "ja".into(), ..make() },
        RecordingChoice { model: NEMOTRON.into(), ..make() },
        RecordingChoice { cache: "other".into(), ..make() },
        RecordingChoice { directory: Some("new".into()), ..make() },
        RecordingChoice { directory: None, ..make() },
        RecordingChoice { model: "qwen3-asr-1.7b".into(), ..make() },
        RecordingChoice { device: "cuda".into(), ..make() },
    ] { assert!(consume_recording(&mut ready, &other).is_none()); }
    let recorded = make();
    let mut playback = make();
    playback.input = "app:10:20".into();
    playback.directory = None;
    assert!(consume_recording(&mut ready, &playback).is_none());
    let prepared = consume_recording(&mut ready, &recorded).unwrap();
    assert_eq!(prepared.runtime.directory, Path::new("fixture"));
    assert!(consume_recording(&mut ready, &recorded).is_none());
    let mut clean = Some(RecordingTicket { runtime: runtime(), choice: RecordingChoice {input: playback.input.clone(), directory: None, ..make()}, captions: None, tool: None });
    playback.directory = recorded.directory;
    assert!(consume_recording(&mut clean, &playback).is_none());
    playback.directory = None;
    assert!(consume_recording(&mut clean, &playback).is_some());
    assert!(consume_recording(&mut ready, &make()).is_none());
}

#[cfg(test)]
mod rumble_profile_check {
    use super::*;

    #[test]
    #[ignore = "requires isolated resource TaskHost fixtures published by the Live build"]
    fn advertises_verified_rumble_cache_repair() {
        let fixture = PathBuf::from(std::env::var_os("OPENCC_TEST_LIVE_FIXTURE").expect("isolated fixture root"));
        let executable = std::env::current_exe().unwrap().canonicalize().unwrap();
        assert_eq!(executable.parent(), Some(fixture.join("app").canonicalize().unwrap().as_path()));
        let config = fixture.join("app").join("validation-config.json");
        let warm_config = fs::read(&config).unwrap();
        let query = || tauri::async_runtime::block_on(live_model_resources());
        let warm = query().unwrap();
        fs::copy(fixture.join("validation-config-cold.json"), &config).unwrap();
        let cold = query();
        fs::copy(fixture.join("validation-config-legacy.json"), &config).unwrap();
        let legacy = query();
        fs::write(&config, warm_config).unwrap();
        let cold = cold.unwrap();
        let legacy = legacy.unwrap();
        for (response, downloadable) in [(&warm, true), (&cold, false), (&legacy, false)] {
            let rows = response.as_array().unwrap();
            assert_eq!(rows.len(), LIVE_RESOURCE_MODELS.len());
            assert!(rows.iter().any(|row| row["modelId"] == RUMBLE && row["downloadable"] == downloadable));
        }
        assert_eq!(legacy.as_array().unwrap().iter()
            .filter(|row| row["modelId"].as_str().unwrap_or_default().starts_with("qwen3-asr-") && row["downloadable"] == true)
            .count(), 0);
        fs::write(fixture.join("app-resource-assessment.json"), serde_json::to_vec_pretty(&serde_json::json!({
            "scope": "Windows Live model resource command with installed TaskHost",
            "warm": warm, "cold": cold, "legacy": legacy
        })).unwrap()).unwrap();
    }

    #[test]
    #[ignore = "requires an isolated OpenCC fixture with the frozen Rumble bundle"]
    fn selects_the_frozen_rumble_bundle() {
        let fixture = PathBuf::from(std::env::var_os("OPENCC_TEST_LIVE_FIXTURE").expect("isolated fixture root"));
        let executable = std::env::current_exe().unwrap().canonicalize().unwrap();
        assert_eq!(executable.parent(), Some(fixture.join("app").canonicalize().unwrap().as_path()));
        let expected_profile = fixture.join("appdata").join("OpenCC").join("streaming").join("profile.json");
        assert_eq!(profile_path().unwrap(), expected_profile);
        let cache = fixture.join("cache");
        assert_eq!(crate::worker::default_model_directory().unwrap().canonicalize().unwrap(), cache.canonicalize().unwrap());
        assert!(get_streaming_profile().unwrap().is_none());

        let call = || tauri::async_runtime::block_on(live_model_resources()).unwrap();
        let extended = call();
        assert_eq!(extended.as_array().unwrap().len(), LIVE_RESOURCE_MODELS.len());
        assert!(extended.as_array().unwrap().iter().any(|row| row["modelId"] == NEMOTRON && row["downloadable"] == true));
        assert!(extended.as_array().unwrap().iter().any(|row| row["modelId"] == RUMBLE && row["downloadable"] == false));

        let installed_config = fixture.join("app").join("validation-config.json");
        let original = fs::read(&installed_config).unwrap();
        fs::copy(fixture.join("validation-config-legacy.json"), &installed_config).unwrap();
        let legacy = tauri::async_runtime::block_on(live_model_resources());
        fs::write(&installed_config, original).unwrap();
        let legacy = legacy.unwrap();
        assert_eq!(legacy.as_array().unwrap().iter()
            .filter(|row| row["modelId"].as_str().unwrap_or_default().starts_with("qwen3-asr-") && row["downloadable"] == true)
            .count(), 0);
        assert!(legacy.as_array().unwrap().iter().any(|row| row["modelId"] == NEMOTRON && row["downloadable"] == false));

        let model = || streaming_models().unwrap().into_iter().find(|model| model.id == RUMBLE).unwrap();
        let missing = model();
        assert!(!missing.has_cached_weights);
        assert_eq!(missing.devices, DEVICES);
        let select = |device: &str| tauri::async_runtime::block_on(
            set_streaming_options(RUMBLE.into(), "zh-CN".into(), device.into()));
        assert!(select("cpu").is_err());
        assert!(get_streaming_profile().unwrap().is_none());

        let weights = prepared_model_path(&cache, RUMBLE).unwrap();
        let destination = weights.parent().unwrap().join("vocab.json");
        let original = PathBuf::from(std::env::var_os("OPENCC_TEST_RUMBLE_VOCAB").expect("frozen original vocabulary"));
        fs::hard_link(original, destination).unwrap();
        assert!(model().has_cached_weights);
        let cpu = select("cpu").unwrap();
        assert_eq!(cpu.weights.canonicalize().unwrap(), weights.canonicalize().unwrap());
        let gpu = select("cuda").unwrap();
        let saved = get_streaming_profile().unwrap().unwrap();
        assert_eq!(saved.weights, gpu.weights);
        assert_eq!(saved.model_id, RUMBLE);
        assert_eq!(saved.precision.as_deref(), Some("INT8"));
        assert_eq!(saved.native_language.as_deref(), Some("zh-CN"));
        assert_eq!(saved.device, "cuda");
        let proof = serde_json::json!({
            "scope": "isolated Windows application profile commands and installed TaskHost",
            "missingVocabularyRejected": true, "cpuProfile": cpu, "cudaProfile": saved,
            "legacyResources": legacy, "extendedResources": extended
        });
        fs::write(fixture.join("app-profile-assessment.json"), serde_json::to_vec_pretty(&proof).unwrap()).unwrap();
    }
}

#[test]
fn playback_application_id_includes_creation_time() {
    use windows_sys::Win32::{Foundation::FILETIME, System::Threading::{GetCurrentProcess, GetProcessTimes}};
    let [mut c, mut e, mut k, mut u] = [FILETIME::default(); 4];
    assert_ne!(unsafe { GetProcessTimes(GetCurrentProcess(), &mut c, &mut e, &mut k, &mut u) }, 0);
    let stamp = (u64::from(c.dwHighDateTime) << 32) | u64::from(c.dwLowDateTime);
    let id = std::process::id();
    assert!(same_audio_application(&format!("app:{id}:{stamp}")));
    assert!(!same_audio_application(&format!("app:{id}:{}", stamp - 1)));
    assert!(!same_audio_application("app:0:0"));
}
