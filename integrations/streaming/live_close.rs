//! Guard only a Live window with an actual recording or a pending save.
#[cfg(windows)]
use tauri::Manager;
use tauri::{Emitter, WebviewWindow};

pub(crate) fn requested(window: &WebviewWindow) -> bool {
    if window.label() != "main" || !crate::workspace_entry::is_live_window(window) {
        return false;
    }
    #[cfg(windows)]
    let (active, unsaved) = {
        let mic = window.state::<crate::streaming_profile::LiveMicrophone>();
        (mic.recording_active(), mic.needs_confirmation())
    };
    #[cfg(target_os = "macos")]
    let (active, unsaved) = (
        crate::live_playback::recording_active(),
        crate::live_recording::needs_confirmation(),
    );
    if !active && !unsaved {
        return false;
    }
    let _ = window.emit("opencc-live-close", ());
    true
}

// No paths or text are supplied by the webview. Reading the private
// receipt index never opens a capture source or restores a dictation target.
#[tauri::command]
pub(crate) async fn recover_live_recordings(window: WebviewWindow) -> Result<Vec<serde_json::Value>, ()> {
    if window.label() != "main" || !crate::workspace_entry::is_live_window(&window) {
        return Err(());
    }
    #[cfg(windows)]
    let store = window.state::<crate::streaming_profile::LiveMicrophone>().recovery_store();
    tauri::async_runtime::spawn_blocking(move || {
        let mut rows = Vec::new();
        for item in crate::recording_recovery::pending().into_iter().rev() {
            let id = item.record.id.clone();
            let duration = item.record.frames / item.record.rate;
            let finished = item.record.finished_ms;
            let interrupted = item.interrupted();
            let captions = item.captions();
            let timed = captions.is_some();
            #[cfg(windows)]
            let restored = store.restore(&id, || crate::recording_subtitles::Draft::recover(item, captions));
            #[cfg(target_os = "macos")]
            let restored = crate::live_recording::restore(item, captions);
            if restored {
                rows.push(serde_json::json!({"session":id,"duration":duration,
                    "finishedAt":finished,"timed":timed,"interrupted":interrupted}));
            }
        }
        rows
    }).await.map_err(|_| ())
}

// The normal close request always checks again. A late new recording, an
// open save dialog or a second unsaved take can never inherit this decision.
#[tauri::command]
pub(crate) async fn resolve_live_close(
    window: WebviewWindow,
    discard: Option<String>,
    keep_open: Option<bool>,
) -> Result<(), ()> {
    if window.label() != "main" || !crate::workspace_entry::is_live_window(&window) {
        return Err(());
    }
    if let Some(id) = discard {
        #[cfg(windows)]
        let removed = {
            let mic = window.state::<crate::streaming_profile::LiveMicrophone>();
            !mic.recording_active() && mic.discard_unsaved(&id)
        };
        #[cfg(target_os = "macos")]
        let removed = !crate::live_playback::recording_active()
            && crate::live_recording::discard_unsaved(&id);
        if !removed {
            return Err(());
        }
    }
    if keep_open == Some(true) { return Ok(()); }
    window.close().map_err(|_| ())
}
