// Playback owns exactly one user-selected launch. The existing Metal
// worker consumes its PCM ring and publishes its own partial/final events.
#[path = "live_caption_state.rs"]
mod caption_state;
#[path = "live_capture_start.rs"]
mod capture_start;
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    ffi::{c_char, c_void, CStr, CString},
    io::{BufRead, BufReader, Write},
    process::{Child, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc, Mutex,
    },
    time::{Duration, Instant},
};
use tauri::{Emitter, WebviewWindow};

unsafe extern "C" {
    fn opencc_live_record_begin(tap: *mut c_void) -> bool;
    fn opencc_live_record_read(
        tap: *mut c_void,
        out: *mut f32,
        capacity: u32,
        rate: *mut u32,
        channels: *mut u32,
    ) -> u32;
    fn opencc_live_bind_meeting(keys: *const c_char) -> *mut c_void;
    fn opencc_live_mix_pump(tap: *mut c_void, discover: bool) -> bool;
    fn opencc_live_bind(source: *const c_char) -> *mut c_void;
    fn opencc_live_resolve_app(tap: *mut c_void) -> i32;
    fn opencc_live_start(tap: *mut c_void, ring: i64) -> i32;
    fn opencc_live_cancel(tap: *mut c_void);
    fn opencc_live_cancelled_before_pcm(tap: *mut c_void) -> bool;
    fn opencc_live_input_permission_pending() -> bool;
    fn opencc_live_authorize_input(tap: *mut c_void) -> bool;
    fn opencc_live_detach(tap: *mut c_void);
    fn opencc_live_has_audio(tap: *mut c_void) -> bool;
    fn opencc_live_input_has_signal(tap: *mut c_void) -> bool;
    fn opencc_live_finished_frames(tap: *mut c_void) -> u64;
    fn opencc_live_release(tap: *mut c_void);
    fn opencc_live_bound(tap: *mut c_void, frames: *mut u64, rate: *mut u32) -> bool;
    fn opencc_live_panel_open(
        key: *const c_char,
        source: *const c_char,
        preparing: *const c_char,
        waiting: *const c_char,
        controls: *const c_char,
        icons: *const c_char,
    ) -> bool;
    fn opencc_live_panel_send(key: *const c_char, action: *const c_char, text: *const c_char);
}

#[derive(Deserialize)]
pub(crate) struct Labels {
    source: String,
    #[serde(default)]
    stop: Option<String>,
    #[serde(default)]
    stopping: Option<String>,
    #[serde(default)]
    finalizing: Option<String>,
    #[serde(default)]
    layout: Option<String>,
    preparing: String,
    waiting: String,
    controls: Option<std::collections::HashMap<String, String>>,
    #[serde(default)]
    feedback: Option<crate::streaming_profile::dictation_setup::DictationFeedback>,
}

struct Binding(*mut c_void);
// Only the opener mutates the native handle until it returns. Cancellation
// and first-packet checks are atomic. The final Arc releases the tap.
unsafe impl Send for Binding {}
unsafe impl Sync for Binding {}
impl Drop for Binding {
    fn drop(&mut self) {
        unsafe { opencc_live_release(self.0) }
    }
}

struct Session {
    key: CString,
    window: WebviewWindow,
    model: String,
    language: String,
    source: String,
    extra_inputs: Vec<String>,
    authorizes_input: bool,
    microphone: bool,
    dictating: bool,
    feedback: Option<crate::streaming_profile::dictation_setup::DictationFeedback>,
    tap: Arc<Binding>,
    directory: Option<std::path::PathBuf>,
    media: Arc<crate::worker::WorkerState>,
    tools: Mutex<Option<crate::worker::RecordingTools>>,
    drained: AtomicBool,
    input_announced: AtomicBool,
    started: AtomicBool,
    cancelled: AtomicBool,
}
static ACTIVE: Mutex<Option<Arc<Session>>> = Mutex::new(None);
static PREVIEW: Mutex<Option<(String, WebviewWindow)>> = Mutex::new(None);

pub(crate) fn check_live_idle() -> Result<(), &'static str> {
    if ACTIVE.lock().map_err(|_| "busy")?.is_some() || PREVIEW.lock().map_err(|_| "busy")?.is_some()
        || crate::live_recording::needs_confirmation() || crate::streaming_profile::preparing() {
        return Err("busy");
    }
    Ok(())
}

impl Session {
    // A mic can send valid, timestamped buffers containing only zeros.
    // Keep ready/stop and recording time independent from text eligibility.
    fn accepts_text(&self) -> bool {
        !self.dictating || unsafe { opencc_live_input_has_signal(self.tap.0) }
    }

    fn id(&self) -> &str {
        self.key.to_str().unwrap()
    }
    fn stopped(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
    }
    fn cancel(&self) {
        unsafe { opencc_live_cancel(self.tap.0) };
        if !self.cancelled.swap(true, Ordering::AcqRel) {
            self.panel("stopping", "");
        }
    }
    fn event(&self, name: &str, mut payload: Value) {
        if self.directory.is_some() && !self.dictating && matches!(name, "ready" | "recording") {
            if let Some(clock) = caption_state::capture_clock(
                payload["frames"].as_u64().unwrap_or(0), payload["sampleRate"].as_u64().unwrap_or(0)
            ) {
                self.panel("clock", &clock);
                // For recorded playback and mixes, Sink::push withholds
                // ready until real signal. A direct mic can send zeros.
                if name == "ready" && !self.microphone && !self.stopped() {
                    payload["onset"] = json!(true);
                    self.panel("onset", "");
                }
            }
        }
        payload["session"] = json!(self.id());
        payload["event"] = json!(name);
        payload["textOnly"] = json!(self.directory.is_none());
        if self.window.emit("opencc-live-microphone", payload).is_err() {
            self.cancel();
        } else if name == "ready" {
            // The writer can still be publishing the first real packet when
            // Stop detaches the tap. Never let finalization overtake it.
            self.input_announced.store(true, Ordering::Release);
        }
    }
    fn panel(&self, action: &str, value: &str) {
        let op = CString::new(action).unwrap();
        let start = value.char_indices().rev().nth(511).map_or(0, |(pos, _)| pos);
        let text = CString::new(value[start..].replace('\0', "")).unwrap();
        unsafe { opencc_live_panel_send(self.key.as_ptr(), op.as_ptr(), text.as_ptr()) };
    }
}

fn current(id: &str) -> Option<Arc<Session>> {
    ACTIVE.lock().ok()?.as_ref().filter(|s| s.id() == id).cloned()
}
fn retire(s: &Session) {
    let mut slot = ACTIVE.lock().unwrap_or_else(|e| e.into_inner());
    if slot.as_ref().is_some_and(|old| std::ptr::eq(old.as_ref(), s)) {
        slot.take();
    }
}
pub(crate) fn cancel_pending(id: &str) {
    if let Some(s) = current(id) {
        s.cancel();
        if !s.started.load(Ordering::Acquire) {
            let _ = s.media.cancel_media_tool(id, id);
            retire(&s);
            s.panel("dispose", "");
        }
    }
}
pub(crate) fn recording_active() -> bool {
    ACTIVE.lock().unwrap_or_else(|e| e.into_inner()).as_ref()
        .is_some_and(|s| s.directory.is_some() && s.started.load(Ordering::Acquire))
}

pub(crate) fn close() {
    crate::live_recording::clear();
    let active = ACTIVE.lock().ok().and_then(|s| s.clone());
    if let Some(s) = active {
        cancel_pending(s.id());
    }
}

#[no_mangle]
extern "C" fn opencc_live_panel_lock_changed(key: *const c_char, locked: bool) {
    let Ok(id) = (unsafe { CStr::from_ptr(key) }).to_str() else { return };
    if id.starts_with("preview-") {
        if let Ok(slot) = PREVIEW.lock() {
            if let Some((_, window)) = slot.as_ref().filter(|(key, _)| key == id) {
                let _ = window.emit("opencc-live-caption-preview", json!({"session":id,"locked":locked}));
            }
        }
        return;
    }
    if let Some(s) = current(id).filter(|s| !s.stopped()) {
        let _ = s.window.emit("opencc-live-caption-lock", json!({"session":id,"locked":locked}));
    }
}

#[no_mangle]
extern "C" fn opencc_live_finish_shortcut(key: *const c_char) {
    let Ok(id) = (unsafe { CStr::from_ptr(key) }).to_str() else { return };
    if let Some(s) = current(id).filter(|s| s.dictating && !s.stopped()) {
        // The visible Stop action follows key release. Escape and loss of
        // visibility still use the separate cancel path.
        crate::live_dictation::stop(id, false);
        cancel_pending(id);
        s.event("stopping", json!({}));
    }
}

#[no_mangle]
extern "C" fn opencc_live_panel_stop(key: *const c_char) {
    let Ok(id) = unsafe { CStr::from_ptr(key) }.to_str() else {
        return;
    };
    if id.starts_with("preview-") {
        if let Ok(mut slot) = PREVIEW.lock() {
            if let Some((_, window)) = slot.take_if(|(owner, _)| owner == id) {
                unsafe { opencc_live_panel_send(key, c"dispose".as_ptr(), c"".as_ptr()) };
                let _ = window.emit("opencc-live-caption-preview", json!({"session":id,"closed":true}));
            }
        }
        return;
    }
    if let Some(s) = current(id) {
        if s.dictating { crate::live_dictation::stop(id, true); }
        cancel_pending(id);
        s.event("stopping", json!({}));
    }
    // A first-use notice owns only a download, not an input session.
    let _ = crate::streaming_profile::cancel_live_model(id.to_owned());
}

fn label(s: String) -> Result<CString, String> {
    if s.trim().is_empty() || s.len() > 4096 {
        return Err("live_overlay_unavailable".into());
    }
    CString::new(s).map_err(|_| "live_overlay_unavailable".into())
}

pub(super) fn show_setup(id: &str, labels: &crate::streaming_profile::dictation_setup::DictationSetup) -> Result<CString, String> {
    let key = label(id.to_owned())?;
    let source = label(labels.source.clone())?;
    let preparing = label(labels.preparing.clone())?;
    let ready = label(labels.ready.clone())?;
    let controls = label(json!({"compact":"setup","close":labels.cancel}).to_string())?;
    const ICONS: &str = concat!(include_str!("../../dist/live-caption-icons.json"), "\0");
    let opened = unsafe { opencc_live_panel_open(
        key.as_ptr(), source.as_ptr(), preparing.as_ptr(), ready.as_ptr(),
        controls.as_ptr(), ICONS.as_ptr().cast(),
    ) };
    if !opened { return Err("live_overlay_unavailable".into()); }
    Ok(key)
}

pub(super) fn end_setup(key: &CStr, message: &str) {
    let value = CString::new(message).unwrap_or_default();
    unsafe { opencc_live_panel_send(key.as_ptr(), c"final".as_ptr(), value.as_ptr()) };
}

#[tauri::command]
pub(crate) async fn prepare_live_recording(
    window: WebviewWindow,
    manager: tauri::State<'_, crate::WorkerManager>,
    operation: String,
    input: String,
    additional_inputs: Option<Vec<String>>,
    model_id: String,
    language: String,
    device: String,
    recording_directory: Option<String>,
    overlay: Option<Labels>,
    dictation: Option<bool>,
) -> Result<bool, String> {
    let extra_inputs = additional_inputs.unwrap_or_default();
    let mixed = !extra_inputs.is_empty();
    let is_input = |key: &str| key.starts_with("input:") || key.starts_with("default:input:");
    let microphone = is_input(&input);
    let authorizes_input = microphone || extra_inputs.iter().any(|id| is_input(id));
    if mixed && (recording_directory.is_none() || dictation.is_some() ||
        extra_inputs.iter().any(|id| id.contains('\0') || id.len()>4096 ||
            !(is_input(id) || id.starts_with("app:") || id.starts_with("render:")))) {
        return Err("live_source_lost".into());
    }
    // Every source has a panel. Only an explicit, validated shortcut may type.
    let dictating = dictation == Some(true);
    if dictating && !microphone { return Err("dictation_target".into()); }
    if !crate::workspace_entry::is_live_window(&window)
        || device != "metal"
        || !(microphone || input.starts_with("app:") || input.starts_with("render:"))
        || (microphone && !dictating && recording_directory.is_none())
        || !uuid::Uuid::parse_str(&operation).is_ok_and(|key| !key.is_nil())
    {
        return Err("live_source_lost".into());
    }
    let panel = match overlay {
        Some(o) => {
            let controls = if dictating {
                let stop = o.stop.ok_or("live_overlay_unavailable")?;
                if stop.is_empty() || stop.len()>512 { return Err("live_overlay_unavailable".into()); }
                Some(label(json!({"compact":"dictation","close":stop,"stopping":o.stopping.as_deref().unwrap_or("Stopping…"),
                    "finalizing":o.finalizing.as_deref().unwrap_or("Finalizing…")}).to_string())?)
            } else {
                let labels = o.controls.ok_or("live_overlay_unavailable")?;
                if !["close","lock","unlock","flip","smaller","larger","contrast","expand","idle"].iter()
                    .all(|k| labels.get(*k).is_some_and(|v| !v.trim().is_empty() && v.len()<512)) {
                    return Err("live_overlay_unavailable".into());
                }
                Some(CString::new(serde_json::to_vec(&labels).map_err(|_| "live_overlay_unavailable")?)
                    .map_err(|_| "live_overlay_unavailable")?)
            };
            if let Some(feedback) = &o.feedback { feedback.validate()?; }
            (label(o.source)?, label(o.preparing)?, label(o.waiting)?, controls, o.feedback)
        }
        None => return Err("live_overlay_unavailable".into()),
    };
    let key = label(operation)?;
    if dictating && !crate::live_dictation::allow(&key, recording_directory.is_some()) {
        return Err("dictation_target".into());
    }
    let selection = label(input.clone())?;
    let pointer = if mixed {
        let ids = std::iter::once(&input).chain(extra_inputs.iter()).collect::<Vec<_>>();
        let json = CString::new(serde_json::to_vec(&ids).map_err(|_| "live_source_lost")?)
            .map_err(|_| "live_source_lost")?;
        unsafe { opencc_live_bind_meeting(json.as_ptr()) }
    } else {
        unsafe { opencc_live_bind(selection.as_ptr()) }
    };
    if pointer.is_null() {
        return Err("live_source_lost".into());
    }
    let (source, preparing, waiting, controls, feedback) = panel;
    let s = Arc::new(Session {
        key,
        window,
        model: model_id,
        language,
        source: input,
        extra_inputs,
        authorizes_input,
        microphone: microphone && !mixed,
        dictating,
        feedback,
        directory: recording_directory.map(Into::into),
        media: manager.0.clone(),
        tools: Mutex::new(None),
        drained: AtomicBool::new(false),
        input_announced: AtomicBool::new(false),
        tap: Arc::new(Binding(pointer)),
        started: AtomicBool::new(false),
        cancelled: AtomicBool::new(false),
    });
    {
        let mut active = ACTIVE.lock().map_err(|_| "live_overlay_unavailable")?;
        if active.is_some() {
            return Err("live_overlay_unavailable".into());
        }
        *active = Some(s.clone());
    }
    let opened = unsafe {
        const ICONS: &str = concat!(include_str!("../../dist/live-caption-icons.json"), "\0");
        opencc_live_panel_open(
            s.key.as_ptr(), source.as_ptr(), preparing.as_ptr(), waiting.as_ptr(),
            controls.as_ref().map_or(std::ptr::null(), |v| v.as_ptr()), ICONS.as_ptr().cast(),
        )
    };
    if !opened || s.stopped() {
        cancel_pending(s.id());
        s.panel("dispose", "");
        return Err("live_overlay_unavailable".into());
    }
    if s.directory.is_some() {
        let owner = s.clone();
        let prepared=tauri::async_runtime::spawn_blocking(move || {
            crate::folder_preferences::verify_recording_directory(owner.directory.as_deref().unwrap())?;
            let language=match owner.language.as_str() {
                "en-US"|"en-GB"=>"en","es-ES"|"es-US"=>"es","fr-CA"|"fr-FR"=>"fr",
                "pt-BR"|"pt-PT"=>"pt","de-DE"=>"de","ja-JP"=>"ja","ko-KR"=>"ko",
                "it-IT"=>"it","ru-RU"=>"ru",other=>other,
            };
            crate::worker::RecordingTools::prepare(owner.media.clone(),owner.id(),language,
                &owner.cancelled,&|a| {
                    if !owner.stopped() {
                        let _ = owner.window.emit("opencc-live-model-progress",
                            crate::streaming_profile::preparation_feedback::activity(owner.id(), &owner.model, "timing", &a));
                    }
                })
        }).await.unwrap_or_else(|_|Err("live_recording_tool".into()));
        if s.stopped() {
            cancel_pending(s.id());
            return Err("Cancelled".into());
        }
        match prepared {
            Ok(Some(tool)) => *s.tools.lock().unwrap_or_else(|e| e.into_inner()) = Some(tool),
            other => {
                cancel_pending(s.id());
                return other.map(|_| false);
            }
        }
    }
    Ok(true)
}

#[tauri::command]
pub(crate) fn live_caption_action(window: WebviewWindow, session: String, action: String, progress_text: Option<String>,
                                 preview: Option<Labels>) -> Result<(), String> {
    if let Some(id) = session.strip_prefix("preview-") {
        let err = "live_overlay_unavailable";
        if !crate::workspace_entry::is_live_window(&window) || uuid::Uuid::parse_str(id).is_err() { return Err(err.into()); }
        let key = label(session.clone())?;
        if action == "close" {
            opencc_live_panel_stop(key.as_ptr());
            return Ok(());
        }
        if action == "preview" {
            if ACTIVE.lock().map_err(|_| err)?.is_some() || PREVIEW.lock().map_err(|_| err)?.is_some() {
                return Err(err.into());
            }
            let p = preview.ok_or(err)?;
            let sample = label(p.preparing)?;
            let mut controls = p.controls.ok_or(err)?;
            match p.layout.as_deref() {
                Some("dictation") => { controls.insert("compact".into(), "dictation".into()); }
                Some("meeting") => { controls.insert("layout".into(), "meeting".into()); }
                Some("video") => {}
                _ => return Err(err.into()),
            }
            let controls = label(json!(controls).to_string())?;
            const ICONS: &str = concat!(include_str!("../../dist/live-caption-icons.json"), "\0");
            if !unsafe { opencc_live_panel_open(key.as_ptr(), c"OpenCC Live".as_ptr(), sample.as_ptr(),
                sample.as_ptr(), controls.as_ptr(), ICONS.as_ptr().cast()) } { return Err(err.into()); }
            *PREVIEW.lock().map_err(|_| err)? = Some((session, window));
            return Ok(());
        }
        if !matches!(action.as_str(), "restore" | "lock" | "flip" | "contrast" | "larger" | "smaller" | "expand")
            || !PREVIEW.lock().map_err(|_| err)?.as_ref().is_some_and(|(owner, _)| owner == &session) {
            return Err(err.into());
        }
        let verb = label(action)?;
        unsafe { opencc_live_panel_send(key.as_ptr(), verb.as_ptr(), c"".as_ptr()) };
        return Ok(());
    }
    if action == "preparing" {
        let text = progress_text.filter(|v| !v.is_empty() && v.len() <= 1024 && !v.chars().any(char::is_control))
            .ok_or("live_overlay_unavailable")?;
        let key = CString::new(session).map_err(|_| "live_overlay_unavailable")?;
        let value = CString::new(text).map_err(|_| "live_overlay_unavailable")?;
        // The AppKit panel also owns shortcut setup before a capture session exists.
        unsafe { opencc_live_panel_send(key.as_ptr(), c"preparing".as_ptr(), value.as_ptr()) };
        return Ok(());
    }
    if !matches!(
        action.as_str(),
        "restore" | "lock" | "flip" | "contrast" | "larger" | "smaller" | "expand"
    ) {
        return Err("live_overlay_unavailable".into());
    }
    let s = current(&session).ok_or("live_overlay_unavailable")?;
    if s.dictating { return Err("live_overlay_unavailable".into()); }
    s.panel(&action, "");
    Ok(())
}

#[tauri::command]
pub(crate) fn stop_live_microphone(session: String) {
    crate::live_dictation::stop(&session, false);
    cancel_pending(&session);
}

#[tauri::command]
pub(crate) async fn start_live_microphone(
    window: WebviewWindow,
    session: String,
    input: String,
    additional_inputs: Option<Vec<String>>,
    dictation: Option<bool>,
    recording_directory: Option<String>,
) -> Result<(), String> {
    let s = current(&session).ok_or("live_source_lost")?;
    if !crate::workspace_entry::is_live_window(&window)
        || s.window.label() != window.label()
        || input != s.source
        || additional_inputs.unwrap_or_default() != s.extra_inputs
        || s.dictating != (dictation == Some(true))
        || recording_directory.as_deref().map(std::path::Path::new) != s.directory.as_deref()
        || s.stopped()
        || s.started.swap(true, Ordering::AcqRel)
    {
        return Err("live_source_lost".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        let tools = s.tools.lock().unwrap_or_else(|e| e.into_inner()).take();
        let mut transcript = crate::live_recording::Transcript::default();
        let mut display = caption_state::Display::default();
        let mut recording = None;
        let mut deferred_detach = false;
        let result = (|| {
            if s.dictating && !crate::live_dictation::allow(&s.key, s.directory.is_some()) {
                return Err("cancelled");
            }
            if s.directory.is_some() {
                crate::live_recording::check_space()?;
            }
            if let Some(dir) = &s.directory {
                crate::folder_preferences::verify_recording_directory(dir).map_err(|_| "storage")?;
                let tool = tools.as_ref().ok_or("storage")?;
                if !unsafe { opencc_live_record_begin(s.tap.0) } {
                    return Err("storage");
                }
                let sink = crate::live_recording::Sink::new(&tool.path, !s.microphone).map_err(|_| "storage")?;
                transcript.start_timing(s.id(), &sink, tool.alignment_cache(), &tool.language);
                crate::live_recording::begin(s.id());
                let owner = s.clone();
                recording = Some(
                    std::thread::Builder::new()
                        .name("OpenCC MP3".into())
                        .spawn(move || {
                            let outcome = encode(&owner, sink);
                            if outcome.is_err() {
                                owner.cancel();
                                owner.event("stopping", json!({}));
                            }
                            outcome
                        })
                        .map_err(|_| "storage")?,
                );
            }
            run(&s, &mut transcript, &mut display, &mut deferred_detach)
        })();
        // A cancelled, blocked opener must finish before its tap is freed.
        // Its last Arc will detach the tap even if the session has retired.
        if !deferred_detach { unsafe { opencc_live_detach(s.tap.0) }; }
        s.drained.store(true, Ordering::Release);
        let (issue, text) = result.unwrap_or_else(|reason| (reason, String::new()));
        // Consume the caret before waiting for the MP3 encoder, alignment or
        // a save dialog. Saving the same draft later cannot deliver it twice.
        let delivery = s.dictating.then(|| {
            let frames = unsafe { opencc_live_finished_frames(s.tap.0) };
            let accepted = issue.is_empty() && transcript.complete_input(frames) && !text.is_empty();
            crate::live_dictation::finish(&s.key, accepted.then_some(text.as_str()))
        });
        let no_speech = s.dictating && s.directory.is_none() && issue.is_empty() && text.trim().is_empty()
            && transcript.complete_input(unsafe { opencc_live_finished_frames(s.tap.0) });
        if let Some(status) = delivery {
            let notice = s.feedback.as_ref().and_then(|labels| labels.notice(status, no_speech));
            if let Some(message) = notice.filter(|_| issue != "cancelled") {
                s.panel("final", message);
            } else {
                s.panel("dispose", "");
            }
        } else if text.is_empty() {
            s.panel("dispose", "");
        } else {
            s.panel("final", &display.finish(&text));
        }
        if delivery == Some("cancelled") || issue == "cancelled" {
            // Joining drops the scratch owner without publishing any files.
            if let Some(writer) = recording { let _ = writer.join(); }
            retire(&s);
            s.event("cancelled", json!({}));
            return;
        }
        let mut timing_job = None;
        let mut payload =
            if let (Some(writer), Some(tool), Some(dir)) = (recording, tools, s.directory.as_ref()) {
                let sink = writer.join().unwrap_or(Err(()));
                // Preparation and permission failures have no recording to seal.
                if unsafe { opencc_live_has_audio(s.tap.0) } {
                    s.event("saving", json!({}));
                }
                let issue = sink.as_ref().ok().and_then(|sink| sink.interruption).unwrap_or(issue);
                let draft = sink.and_then(|sink| {
                    let mut sealed = sink.seal(s.id(), dir, &tool.language, tool.alignment_cache(), &text, &transcript)?;
                    if let Some(draft) = sealed.as_mut() {
                        timing_job = draft.schedule_timing();
                        if let Some(job) = timing_job.as_mut() {
                            job.prefix = transcript.take_timing();
                        }
                    }
                    Ok(sealed)
                });
                crate::live_recording::complete(draft, issue, &text, delivery)
            } else {
                json!({"recordingIssue":issue})
            };
        if let Some(status) = delivery {
            payload["dictation"] = json!(status);
            if no_speech {
                payload["noSpeech"] = json!(true);
            }
        }
        retire(&s);
        let pending = payload["timingPending"] == true;
        s.event("final", payload);
        if let Some(job) = timing_job.filter(|_| pending) {
            let window = s.window.clone();
            let session = s.id().to_owned();
            tauri::async_runtime::spawn_blocking(move || {
                let success = job.run();
                let _ = window.emit("opencc-live-microphone", json!({
                    "session":session, "event":"timing-complete", "hasTimedText":success,
                }));
            });
        }
    });
    Ok(())
}

// The tap owns its queue until this thread has exited. Stop detaches HAL
// first, then drains all previously accepted frames before closing the file.
fn encode(
    s: &Session,
    mut sink: crate::live_recording::Sink,
) -> Result<crate::live_recording::Sink, ()> {
    let mut buffer = vec![0f32; 16384];
    let mut reported = None;
    loop {
        let ending = s.drained.load(Ordering::Acquire);
        let (mut rate, mut channels) = (0, 0);
        let n = unsafe {
            opencc_live_record_read(
                s.tap.0,
                buffer.as_mut_ptr(),
                buffer.len() as u32,
                &mut rate,
                &mut channels,
            )
        };
        if n == 0 {
            if ending {
                return Ok(sink);
            }
            std::thread::sleep(Duration::from_millis(6));
            continue;
        }
        let frames = sink.push(&buffer[..n as usize], rate, channels)?;
        if !ending && !s.stopped() && sink.should_stop(crate::live_recording::available) {
            s.cancel();
            s.event("stopping", json!({}));
        }
        // For shortcuts the session owner confirms the caret and the tap
        // together. Scratch encoding alone must never retire an earlier take.
        if !s.dictating && frames > 0 && reported != Some(frames / u64::from(rate)) {
            if let Some(dir) = &s.directory { sink.track_capture(s.id(), dir); }
            if reported.is_none() {
                crate::live_recording::first_audio(s.id(), frames, rate);
            }
            s.event(
                if reported.is_none() { "ready" } else { "recording" },
                json!({"frames":frames,"sampleRate":rate}),
            );
            reported = Some(frames / u64::from(rate));
        }
    }
}

struct Process(Child);
impl Drop for Process {
    fn drop(&mut self) {
        if let Some(mut input) = self.0.stdin.take() {
            let _ = input.write_all(b"quit\n");
        }
        for _ in 0..30 {
            if matches!(self.0.try_wait(), Ok(Some(_))) {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[derive(PartialEq)]
enum InputAccess { Playback, Single, Mixed }

fn input_after_ready(
    event: &Value, expected_model: &str, access: InputAccess,
    cancelled: impl Fn() -> bool, authorize: impl FnOnce() -> bool, bound: impl Fn() -> bool,
) -> Result<(), &'static str> {
    if event["event"] != "ready" || event["model_id"] != expected_model { return Err("model"); }
    if cancelled() { return Err("cancelled"); }
    // A single mic already validates its identity inside the permission
    // request. Only a mix needs the other lanes checked before that call.
    if access == InputAccess::Mixed {
        let intact = bound();
        if cancelled() { return Err("cancelled"); }
        if !intact { return Err("input"); }
    }
    if access != InputAccess::Playback {
        let allowed = authorize();
        if cancelled() { return Err("cancelled"); }
        if !bound() { return Err("input"); }
        if !allowed { return Err("microphone_access"); }
    }
    Ok(())
}

type Outcome = Result<(&'static str, String), &'static str>;
fn run(s: &Session, transcript: &mut crate::live_recording::Transcript,
       display: &mut caption_state::Display, deferred_detach: &mut bool) -> Outcome {
    let before_capture = || Ok(("", String::new()));
    if s.stopped() {
        return before_capture();
    }
    let session = (uuid::Uuid::new_v4().as_u128() & i64::MAX as u128) as i64;
    let mut command = crate::streaming_profile::playback_command(&s.model, &s.language, session)
        .map_err(|reason| match reason.as_str() {
            _ if s.stopped() => "cancelled",
            "live_model_unavailable" => "live_model_unavailable",
            _ => "model",
        })?;
    if s.stopped() {
        return before_capture();
    }
    let mut worker = Process(
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| "model")?,
    );
    let output = worker.0.stdout.take().ok_or("model")?;
    let (send, receive) = mpsc::sync_channel(16);
    std::thread::Builder::new()
        .name("OpenCC subtitle events".into())
        .spawn(move || {
            for line in BufReader::new(output).lines() {
                let Ok(line) = line else { break };
                let Ok(event) = serde_json::from_str::<Value>(&line) else {
                    break;
                };
                if send.send(event).is_err() {
                    break;
                }
            }
        })
        .map_err(|_| "model")?;
    let mut started = false;
    let mut reported_seconds = None;
    let mut finish = None;
    let mut issue = "";
    let mut check = Instant::now();
    let loading = Instant::now();
    loop {
        if started && !s.microphone && finish.is_none() && display.expire(Instant::now()) {
            s.panel("idle", "");
        }
        if !started && s.stopped() {
            return before_capture();
        }
        if !started && loading.elapsed() > Duration::from_secs(60) {
            return Err("model");
        }
        if started && finish.is_none() {
            let discover = check.elapsed() >= Duration::from_millis(200);
            let first_packet = s.dictating && reported_seconds.is_none()
                && unsafe { opencc_live_has_audio(s.tap.0) };
            if !s.stopped() && (first_packet || discover) {
                let (mut frames, mut rate) = (0, 0);
                if !unsafe { opencc_live_bound(s.tap.0, &mut frames, &mut rate) } && !s.stopped() {
                    issue = if s.microphone { "input" } else { "source" };
                    s.cancel();
                    s.event("stopping", json!({}));
                } else if (s.directory.is_none() || s.dictating)
                    && rate > 0
                    && frames > 0
                    && !s.stopped()
                    && reported_seconds != Some(frames / u64::from(rate))
                {
                    // A running stream can carry silence. Only changed text
                    // signals recognition activity to the shared view.
                    let event = if reported_seconds.is_none() {
                        if s.dictating {
                            let record = s.directory.is_some();
                            if !crate::live_dictation::first_audio(&s.key, record, frames, rate) {
                                return Err("cancelled");
                            }
                            if record {
                                crate::live_recording::first_audio(s.id(), frames, rate);
                            }
                            s.panel("text", "");
                        }
                        "ready"
                    } else {
                        "recording"
                    };
                    reported_seconds = Some(frames / u64::from(rate));
                    s.event(event, json!({"frames":frames,"sampleRate":rate}));
                }
                check = Instant::now();
            }
            // Verify all bound endpoints before resolving a newly audible
            // application. A lost output ends this take without opening a tap.
            if !s.extra_inputs.is_empty() && !s.stopped() &&
                !unsafe { opencc_live_mix_pump(s.tap.0, discover) } {
                issue = "input";
                s.cancel();
                s.event("stopping", json!({}));
            }
            if s.stopped() {
                unsafe { opencc_live_detach(s.tap.0) };
                let finished_frames = unsafe { opencc_live_finished_frames(s.tap.0) };
                // Tell the user capture is over before waiting for the last
                // model response. This does not publish text or a saveable take.
                if s.directory.is_some() && finished_frames > 0 && s.input_announced.load(Ordering::Acquire) {
                    s.panel("finalizing", "");
                    s.event("saving", json!({"finalizing":true}));
                }
                // A reverse transition from waiting to stopped must not
                // finalize an empty recognizer or display a synthetic word.
                if !s.microphone && (s.directory.is_none() || !s.extra_inputs.is_empty()) &&
                    !unsafe { opencc_live_has_audio(s.tap.0) } {
                    return before_capture();
                }
                if !s.extra_inputs.is_empty() && finished_frames == 0 &&
                    unsafe { opencc_live_has_audio(s.tap.0) } {
                    issue = "input";
                }
                worker
                    .0
                    .stdin
                    .as_mut()
                    .ok_or("recognition")?
                    .write_all(b"finish\n")
                    .map_err(|_| "recognition")?;
                finish = Some(Instant::now());
            }
        }
        if finish.is_some_and(|t| t.elapsed() > Duration::from_secs(8)) {
            return Err("recognition");
        }
        let awaiting_audio = started && s.dictating && reported_seconds.is_none() && finish.is_none();
        let row = match receive.recv_timeout(Duration::from_millis(if awaiting_audio { 5 } else { 35 })) {
            Ok(row) => row,
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(_) => return Err(if started { "recognition" } else { "model" }),
        };
        match row["event"].as_str() {
            Some("ready") if !started => {
                // A missing cache or wrong worker must never trigger a privacy prompt.
                // Recheck the caret and the source after a slow system dialog.
                let access = if !s.authorizes_input { InputAccess::Playback }
                    else if s.extra_inputs.is_empty() { InputAccess::Single } else { InputAccess::Mixed };
                input_after_ready(&row, &s.model, access,
                    || s.stopped() || (s.dictating && !crate::live_dictation::allow(&s.key, s.directory.is_some())),
                    || {
                        if unsafe { opencc_live_input_permission_pending() } && !s.stopped() {
                            s.event("microphone-permission", json!({}));
                        }
                        !s.stopped() && unsafe { opencc_live_authorize_input(s.tap.0) }
                    },
                    || {
                        let (mut frames, mut rate) = (0, 0);
                        unsafe { opencc_live_bound(s.tap.0, &mut frames, &mut rate) }
                    })?;
                if !s.stopped() { s.event("connecting-input", json!({})); }
                // Open once, only after the selected worker is ready. Never
                // give a late callback the authority to initiate audio.
                // Only an expressly started app session waits for its first
                // Core Audio client. The loaded recognizer stays idle.
                let mut waiting = false;
                loop {
                    if s.stopped() { return before_capture(); }
                    match unsafe { opencc_live_resolve_app(s.tap.0) } {
                        1 => break,
                        0 => {
                            if !waiting {
                                s.panel("idle", "");
                                s.event("waiting", json!({}));
                                waiting = true;
                            }
                            std::thread::sleep(Duration::from_millis(100));
                        }
                        _ if s.stopped() => return before_capture(),
                        _ => return Err("source"),
                    }
                }
                let code = if s.microphone {
                    unsafe { opencc_live_start(s.tap.0, session) }
                } else {
                    let result = capture_start::open(
                        &s.tap,
                        move |binding| unsafe { opencc_live_start(binding.0, session) },
                        |binding| unsafe { opencc_live_cancelled_before_pcm(binding.0) },
                    )?;
                    let Some(code) = result else {
                        *deferred_detach = true;
                        return Err("cancelled");
                    };
                    code
                };
                if s.stopped() && code != 0 {
                    return before_capture();
                }
                if code != 0 {
                    return Err(match code {
                        2 => "audio_access",
                        4 => "microphone_access",
                        _ if s.microphone => "input",
                        3 => "audio_format",
                        _ => "source",
                    });
                }
                started = true;
                if !s.dictating { s.panel("text", ""); }
                if !s.microphone && !waiting {
                    s.event("waiting", json!({}));
                }
            }
            Some("partial") if started => {
                if !s.accepts_text() {
                    continue;
                }
                if s.dictating || s.directory.is_some() {
                    transcript.update(&row);
                }
                if let Some(text) = row["text"].as_str() {
                    let active = if s.microphone {
                        if !text.trim().is_empty() && (!s.dictating || reported_seconds.is_some()) {
                            s.panel("text", text);
                            true
                        } else { false }
                    } else if let Some(line) = display.update(text, row["tail"].as_str(), Instant::now()) {
                        s.panel(if line.is_empty() { "idle" } else { "text" }, line);
                        !line.is_empty()
                    } else {
                        false
                    };
                    if active && finish.is_none() && (!s.dictating || reported_seconds.is_some()) {
                        s.event("text", json!({"activity":true}));
                    }
                }
            }
            Some("final") if finish.is_some() => {
                transcript.finish(&row);
                let text = row["text"].as_str().ok_or("recognition")?;
                return Ok((issue, if s.accepts_text() { text.to_owned() } else { String::new() }));
            }
            Some("progress") if started => {}
            _ => return Err(if started { "recognition" } else { "model" }),
        }
    }
}

#[test]
fn model_retry_waits_for_ready_and_rechecks_consent() {
    use std::cell::Cell;
    use InputAccess::{Mixed, Playback, Single};
    let ready = json!({"event":"ready","model_id":"a"});
    for invalid in [json!({"event":"error","model_id":"a"}),json!({"event":"ready","model_id":"b"})] {
        assert_eq!(input_after_ready(&invalid, "a", Mixed, || false, || panic!(), || panic!()), Err("model"));
    }
    assert_eq!(input_after_ready(&ready, "a", Playback, || false, || panic!(), || panic!()), Ok(()));
    assert_eq!(input_after_ready(&ready, "a", Mixed, || true, || panic!(), || panic!()), Err("cancelled"));
    let stopped = Cell::new(false);
    assert_eq!(input_after_ready(&ready, "a", Mixed, || false,
        || panic!("missing output must not prompt for microphone access"), || false), Err("input"));
    let attached = Cell::new(true);
    assert_eq!(input_after_ready(&ready, "a", Mixed, || false,
        || { attached.set(false); true }, || attached.get()), Err("input"));
    assert_eq!(input_after_ready(&ready, "a", Mixed, || stopped.get(),
        || panic!("cancelled during device check"), || { stopped.set(true); true }), Err("cancelled"));
    stopped.set(false);
    assert_eq!(input_after_ready(&ready, "a", Single, || stopped.get(),
        || { stopped.set(true); true }, || panic!()), Err("cancelled"));
    assert_eq!(input_after_ready(&ready, "a", Single, || false, || true, || false), Err("input"));
    assert_eq!(input_after_ready(&ready, "a", Mixed, || false, || false, || true), Err("microphone_access"));
    assert_eq!(input_after_ready(&ready, "a", Mixed, || false, || true, || true), Ok(()));
}
