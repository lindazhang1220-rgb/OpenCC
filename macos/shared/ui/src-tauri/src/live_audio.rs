use serde::{Deserialize, Serialize};
use std::ffi::{c_char, CStr};

// No Core Audio object handles or file paths in web content. The webview
// can keep only a process lifetime or an endpoint identity as its selection.
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum Kind { Application, Output, Microphone, Player, Browser }

#[derive(Deserialize, Serialize)]
pub(crate) struct AudioSource {
    #[serde(default, rename = "meetingMix")]
    meeting_mix: bool,
    id: String,
    kind: Kind,
    label: String,
    #[serde(default)]
    active: bool,
    #[serde(default)]
    unsupported: bool,
    #[serde(default, rename = "default")]
    is_default: bool,
    #[serde(default)]
    preferred: bool,
    #[serde(default)]
    busy: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    route: Option<String>,
}

fn playback_sources() -> Result<Vec<AudioSource>, String> {
    unsafe extern "C" {
        fn opencc_live_playback_sources() -> *mut c_char;
    }
    unsafe fn rows(raw: *mut c_char) -> Option<Vec<AudioSource>> {
        if raw.is_null() { return None; }
        let data = serde_json::from_slice(CStr::from_ptr(raw).to_bytes()).ok();
        libc::free(raw.cast());
        data
    }
    let sources = unsafe { rows(opencc_live_playback_sources()) };
    let failed = sources.is_none();
    let mut result = sources.unwrap_or_default();
    for item in &mut result {
        item.meeting_mix = !item.unsupported && matches!(item.kind, Kind::Application | Kind::Output | Kind::Microphone);
    }
    if result.is_empty() && failed { return Err("live_source_discovery".into()); }
    Ok(result)
}

#[tauri::command]
pub(crate) async fn list_live_inputs(
    window: tauri::WebviewWindow,
) -> Result<Vec<AudioSource>, String> {
    if !crate::workspace_entry::is_live_window(&window) { return Err("live_workspace_required".into()); }
    tauri::async_runtime::spawn_blocking(playback_sources).await
        .map_err(|_| "live_source_discovery".to_string())?
}
