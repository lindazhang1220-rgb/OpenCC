//! Native macOS shortcut requests are one-shot capabilities, bound to an
//! original caret and recording choice before the renderer sees the UUID.
use std::ffi::{c_char, CStr, CString};
use std::sync::Mutex;
use tauri::{Emitter, WebviewWindow};

unsafe extern "C" {
    fn opencc_shortcut_set(key: u32, bits: u32, hold: bool, record: bool, ask: bool) -> i32;
    fn opencc_shortcut_allow(key: *const c_char, record: bool) -> bool;
    fn opencc_shortcut_first_audio(key: *const c_char, record: bool, frames: u64, rate: u32) -> bool;
    fn opencc_shortcut_stop(key: *const c_char, discard: bool);
    fn opencc_shortcut_finish(key: *const c_char, text: *const c_char) -> i32;
    fn opencc_shortcut_dismiss(key: *const c_char);
    fn opencc_shortcut_close();
}
static WINDOW: Mutex<Option<WebviewWindow>> = Mutex::new(None);

#[derive(serde::Deserialize)]
pub(crate) struct Shortcut {
    key: u32,
    modifiers: u32,
    hold: bool,
    #[serde(default)]
    record: bool,
}

#[tauri::command]
pub(crate) fn set_live_shortcut(
    window: WebviewWindow,
    shortcut: Option<Shortcut>,
    request_access: Option<bool>,
) -> Result<(), String> {
    if !crate::workspace_entry::is_live_window(&window) {
        return Err("live_workspace_required".into());
    }
    let result = match &shortcut {
        Some(s) if (65..=90).contains(&s.key) && s.modifiers <= 15 && s.modifiers.count_ones() >= 2 =>
            unsafe { opencc_shortcut_set(s.key, s.modifiers, s.hold, s.record, request_access == Some(true)) },
        Some(_) => return Err("invalid_shortcut".into()),
        None => unsafe { opencc_shortcut_set(0, 0, false, false, false) },
    };
    match result {
        0 => {
            *WINDOW.lock().unwrap_or_else(|e| e.into_inner()) = shortcut.map(|_| window);
            Ok(())
        }
        2 => Err("dictation_access".into()),
        _ => Err("shortcut_unavailable".into()),
    }
}

#[tauri::command]
pub(crate) fn dismiss_live_dictation(session: String) {
    if let Ok(key) = CString::new(session) {
        unsafe { opencc_shortcut_dismiss(key.as_ptr()) };
    }
}

#[no_mangle]
extern "C" fn opencc_live_shortcut_signal(key: *const c_char, code: i32) {
    let Ok(id) = unsafe { CStr::from_ptr(key) }.to_str() else { return };
    let event = match code {
        1 => "start",
        2 => "stopping",
        3 => "cancel",
        4 => "unavailable",
        5 => "access",
        _ => return,
    };
    if code == 2 || code == 3 {
        // Stop audio directly, even if the view is busy or preparing weights.
        let _ = crate::streaming_profile::cancel_live_model(id.to_owned());
    }
    let owner = WINDOW.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let payload = serde_json::json!({"event":event,"session":id});
    if !owner.is_some_and(|w| w.emit("opencc-live-dictation", payload).is_ok()) && code == 1 {
        unsafe { opencc_shortcut_dismiss(key) };
    }
}

pub(super) fn allow(key: &CStr, record: bool) -> bool {
    unsafe { opencc_shortcut_allow(key.as_ptr(), record) }
}
pub(super) fn first_audio(key: &CStr, record: bool, frames: u64, rate: u32) -> bool {
    unsafe { opencc_shortcut_first_audio(key.as_ptr(), record, frames, rate) }
}
pub(super) fn stop(id: &str, discard: bool) {
    if let Ok(key) = CString::new(id) {
        unsafe { opencc_shortcut_stop(key.as_ptr(), discard) };
    }
}
pub(super) fn finish(key: &CStr, text: Option<&str>) -> &'static str {
    let value = text.and_then(|s| CString::new(s.trim()).ok());
    let data = value.as_ref().map_or(std::ptr::null(), |s| s.as_ptr());
    match unsafe { opencc_shortcut_finish(key.as_ptr(), data) } {
        1 => "inserted",
        2 => "delivery-unconfirmed",
        3 => "cancelled",
        _ => "not-inserted",
    }
}

pub(super) fn close() {
    unsafe { opencc_shortcut_close() };
    WINDOW.lock().unwrap_or_else(|e| e.into_inner()).take();
}
