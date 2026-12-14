// One ordinary OpenCC window per install/user. Existing host-owned offline
// documents may coexist, but never overlap Live. The system releases locks
// on process exit. Never infer ownership from a stale filename or PID.
use std::{fs::{self, File, OpenOptions, TryLockError}, io, path::Path, sync::Mutex};
use tauri::{Manager, WebviewWindow};

#[derive(Copy, Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Page { Home, Offline, Live }

#[derive(Debug)]
pub(crate) enum Denied {
    Active(Page),
    Unavailable(io::Error),
}

impl From<io::Error> for Denied {
    fn from(e: io::Error) -> Self { Self::Unavailable(e) }
}

pub(crate) struct Workspace {
    // Release the page before allowing another desktop launch.
    selection: Mutex<Selection>,
    _desktop: Option<File>,
    home_available: bool,
}

struct Selection {
    page: Page,
    mode: File,
}

impl Selection {
    fn leave(&mut self, expected: Page) -> Result<Page, Denied> {
        if self.page != expected || expected == Page::Home { return Err(Denied::Active(self.page)); }
        self.mode.unlock()?;
        self.page = Page::Home;
        Ok(self.page)
    }

    fn claim(&mut self, requested: Page) -> Result<Page, Denied> {
        if requested == self.page { return Ok(self.page); }
        if self.page != Page::Home { return Err(Denied::Active(self.page)); }
        match if requested == Page::Live { self.mode.try_lock() } else { self.mode.try_lock_shared() } {
            Ok(()) => {
                self.page = requested;
                Ok(requested)
            }
            Err(TryLockError::Error(e)) => Err(e.into()),
            Err(TryLockError::WouldBlock) => {
                // A probe reader can coexist with offline readers only.
                let owner = self.probe()?;
                Err(Denied::Active(owner))
            }
        }
    }

    fn probe(&self) -> io::Result<Page> {
        for (page, exclusive) in [(Page::Home, true), (Page::Offline, false)] {
            match if exclusive { self.mode.try_lock() } else { self.mode.try_lock_shared() } {
                Ok(()) => { self.mode.unlock()?; return Ok(page); }
                Err(TryLockError::Error(e)) => return Err(e),
                Err(TryLockError::WouldBlock) => (),
            }
        }
        Ok(Page::Live)
    }
}

impl Workspace {
    pub(crate) fn new(identifier: &str, desktop: bool, initial: Page) -> Result<Self, Denied> {
        #[cfg(windows)]
        let base = std::env::var_os("LOCALAPPDATA").map(std::path::PathBuf::from);
        #[cfg(target_os="macos")]
        let base = std::env::home_dir().map(|p| p.join("Library/Application Support"));
        let base = base.filter(|path| path.is_absolute())
            .ok_or_else(|| io::Error::other("Application data folder unavailable"))?;
        Self::open(&base.join(identifier).join("workspace"), desktop, initial)
    }

    fn open(root: &Path, desktop: bool, initial: Page) -> Result<Self, Denied> {
        fs::create_dir_all(root)?;
        let file = |name: &str| OpenOptions::new().read(true).write(true)
            .create(true).truncate(false).open(root.join(name));
        let mut selection = Selection { page: Page::Home, mode: file("mode.lock")? };
        let owner = if desktop {
            let handle = file("desktop.lock")?;
            match handle.try_lock() {
                Ok(()) => Some(handle),
                Err(TryLockError::WouldBlock) => return Err(Denied::Active(selection.probe()?)),
                Err(TryLockError::Error(e)) => return Err(e.into()),
            }
        } else { None };
        if initial == Page::Home && selection.probe()? == Page::Live {
            return Err(Denied::Active(Page::Live));
        }
        selection.claim(initial)?;
        Ok(Self { selection: Mutex::new(selection), _desktop: owner,
            home_available: desktop && initial != Page::Offline })
    }

    fn page(&self) -> Page {
        self.selection.lock().unwrap_or_else(|e| e.into_inner()).page
    }
}

// A hidden button or delayed IPC must not start work for the other page.
fn allowed(page: Page, command: &str) -> bool {
    match command {
        "current_workspace" | "select_workspace" => true,
        "choose_live_input_media" | "set_live_shortcut" | "dismiss_live_dictation" | "live_caption_action" | "prepare_live_recording" | "start_live_microphone" | "open_live_recording_folder" | "save_live_recording" | "recover_live_recordings" | "resolve_live_close" | "request_live_host_enabled" | "request_live_host_media"
        | "prepare_live_model" | "set_streaming_options" => page == Page::Live,
        "start_generation" | "start_text_translation" | "start_stem_separation"
        | "record_start" => page == Page::Offline,
        _ => page != Page::Home,
    }
}

pub(crate) fn guard<R: tauri::Runtime>(
    invoke: impl Fn(tauri::ipc::Invoke<R>) -> bool,
) -> impl Fn(tauri::ipc::Invoke<R>) -> bool {
    move |request| {
        let page = request.message.webview_ref().state::<Workspace>().page();
        if allowed(page, request.message.command()) { return invoke(request); }
        request.resolver.reject("WORKSPACE_INACTIVE");
        true
    }
}

pub(crate) fn is_live_window(window: &WebviewWindow) -> bool {
    window.state::<Workspace>().page() == Page::Live
}

#[tauri::command]
pub(crate) fn current_workspace(window: WebviewWindow, navigation: Option<bool>) -> serde_json::Value {
    let state = window.state::<Workspace>();
    if navigation == Some(true) {
        serde_json::json!({"page":state.page(),"home":state.home_available})
    } else { serde_json::json!(state.page()) }
}

pub(crate) fn choose(window: &WebviewWindow, page: Page) -> Result<Page, Denied> {
    let state = window.state::<Workspace>();
    let chosen = state.selection.lock().unwrap_or_else(|e| e.into_inner()).claim(page)?;
    let _ = window.set_title(if chosen == Page::Live { "OpenCC Live" } else { "OpenCC" });
    Ok(chosen)
}

#[tauri::command]
pub(crate) fn select_workspace(window: WebviewWindow, page: Page, from: Option<Page>) -> Result<Page, &'static str> {
    if page == Page::Home {
        let state = window.state::<Workspace>();
        let old = from.ok_or("unavailable")?;
        if !state.home_available || window.label() != "main" || old == Page::Home || state.page() != old {
            return Err("unavailable");
        }
        if old == Page::Live {
            // Unregister before releasing the page. Renderer cleanup may arrive
            // after the workspace guard has started rejecting Live commands.
            #[cfg(windows)]
            {
                crate::streaming_profile::check_live_idle(&window)?;
                crate::live_dictation::set_live_shortcut(window.clone(), None).map_err(|_| "busy")?;
            }
            #[cfg(target_os="macos")]
            {
                crate::live_playback::check_live_idle()?;
                crate::live_dictation::set_live_shortcut(window.clone(), None, None).map_err(|_| "busy")?;
            }
        }
        state.selection.lock().map_err(|_| "unavailable")?.leave(old).map_err(|_| "unavailable")?;
        let _ = window.set_title("OpenCC");
        return Ok(Page::Home);
    }
    choose(&window, page).map_err(|reason| match reason {
        Denied::Active(Page::Live) => "live",
        Denied::Active(Page::Offline) => "offline",
        _ => "unavailable",
    })
}

fn messages() -> &'static serde_json::Map<String, serde_json::Value> {
    static STRINGS: std::sync::OnceLock<serde_json::Map<String, serde_json::Value>> = std::sync::OnceLock::new();
    STRINGS.get_or_init(|| serde_json::from_str(include_str!("workspace-strings.json"))
        .expect("Invalid workspace language resources"))
}

fn language(locale: &str) -> &'static str {
    let values = messages();
    let base = locale.split(['-', '_']).next().unwrap_or_default();
    if base == "zh" {
        return if ["Hant", "TW", "HK", "MO"].iter().any(|p| locale.contains(p)) { "zh-Hant" } else { "zh-Hans" };
    }
    values.keys().find(|id| id.eq_ignore_ascii_case(locale))
        .or_else(|| values.keys().find(|id| id.split('-').next() == Some(base)))
        .map(String::as_str).unwrap_or("en")
}

#[cfg(target_os = "macos")]
pub(crate) static WINDOW_LANGUAGE: Mutex<Option<&'static str>> = Mutex::new(None);

#[cfg(windows)]
pub(crate) fn language_by_index(index: usize) -> Option<&'static str> {
    messages().keys().nth(index.checked_sub(1)?).map(String::as_str)
}

// The current window publishes only its resolved UI locale for native
// dialogs. There is no second preference file or cross-workspace write.
#[tauri::command]
pub(crate) fn workspace_language(window: WebviewWindow, locale: String) {
    let locale = language(&locale);
    #[cfg(windows)]
    if let (Ok(handle), Some(index)) = (window.hwnd(), messages().keys().position(|key| key == locale)) {
        crate::workspace_window::set_language(handle.0, index + 1);
    }
    #[cfg(target_os = "macos")]
    if window.label() == "main" {
        *WINDOW_LANGUAGE.lock().unwrap_or_else(|e| e.into_inner()) = Some(locale);
    }
}

impl Denied {
    pub(crate) fn message(&self, requested: Page, locale: &str) -> String {
        let locale = language(locale);
        let strings = &messages()[locale];
        let title = |page| {
            let name = if page == Page::Live { "OpenCC Live" } else { "OpenCC" };
            match locale {
                "ar" | "he-IL" | "fa-IR" | "ckb-IQ" => format!("\u{2066}{name}\u{2069}"),
                _ => name.to_owned(),
            }
        };
        let (key, active) = match self {
            Self::Active(Page::Offline) if requested == Page::Live => ("close", Page::Offline),
            Self::Active(Page::Live) if requested != Page::Live => ("close", Page::Live),
            Self::Active(page) => ("opened", *page),
            Self::Unavailable(e) => {
                eprintln!("OpenCC workspace access: {e}");
                ("retry", Page::Home)
            }
        };
        strings[key].as_str().expect("Missing workspace message")
            .replace("{0}", &title(active)).replace("{1}", &title(requested))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn select_once_and_close_before_another_workspace() {
        use Page::*;
        for id in messages().keys() {
            for (old, new) in [(Offline, Live), (Live, Offline)] {
                let text = Denied::Active(old).message(new, id);
                assert!(text.contains("OpenCC Live") && text.matches("OpenCC").count() == 2 && !text.contains('{'), "{id}");
            }
        }
        let root = std::env::temp_dir().join(format!("opencc-entry-{}", uuid::Uuid::new_v4()));
        let enter = |page, desktop| Workspace::open(&root, desktop, page);
        let start = enter(Home, true).unwrap();
        assert_eq!(start.page(), Home);
        for command in ["recover_live_recordings", "resolve_live_close", "prepare_live_recording", "start_live_microphone", "request_live_host_enabled", "prepare_live_model"] {
            assert!(!allowed(Home, command) && !allowed(Offline, command) && allowed(Live, command));
        }
        for command in ["start_generation", "start_text_translation", "start_stem_separation"] {
            assert!(!allowed(Home, command) && allowed(Offline, command) && !allowed(Live, command));
        }
        assert!(matches!(enter(Live, true), Err(Denied::Active(Home))));
        let choose = |x: &Workspace, p| x.selection.lock().unwrap().claim(p);
        assert_eq!(choose(&start, Offline).unwrap(), Offline);
        assert!(matches!(choose(&start, Live), Err(Denied::Active(Offline))));
        let host = enter(Offline, false).unwrap();
        assert!(matches!(enter(Live, true), Err(Denied::Active(Offline))));
        drop(start);
        let second = enter(Home, true).unwrap();
        assert!(matches!(choose(&second, Live), Err(Denied::Active(Offline))));
        assert_eq!(second.page(), Home);
        drop(host);
        assert_eq!(choose(&second, Live).unwrap(), Live);
        assert!(!hostless_home(&second, Offline));
        assert_eq!(second.page(), Live);
        assert!(hostless_home(&second, Live));
        assert_eq!(second.page(), Home);
        assert!(matches!(enter(Home,true),Err(Denied::Active(Home))));
        assert!(!allowed(second.page(),"start_live_microphone"));
        assert_eq!(choose(&second, Offline).unwrap(), Offline);
        assert!(hostless_home(&second, Offline));
        assert_eq!(choose(&second, Live).unwrap(), Live);
        assert!(matches!(choose(&second, Offline), Err(Denied::Active(Live))));
        assert!(matches!(enter(Offline, false), Err(Denied::Active(Live))));
        assert!(matches!(enter(Home, true), Err(Denied::Active(Live))));
        drop(second);
        drop(enter(Offline, true).unwrap());
        fs::remove_file(root.join("mode.lock")).unwrap();
        fs::remove_file(root.join("desktop.lock")).unwrap();
        fs::remove_dir(root).unwrap();
    }
    fn hostless_home(ws: &Workspace, from: Page) -> bool {
        ws.home_available && ws.selection.lock().unwrap().leave(from).is_ok()
    }
}
