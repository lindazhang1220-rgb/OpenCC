use crate::workspace_entry::{Denied, Page};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM},
    Globalization::GetUserDefaultLocaleName,
    UI::WindowsAndMessaging::{EnumWindows, GetPropW, IsIconic, MessageBoxW, SetForegroundWindow,
        SetPropW, ShowWindow, MB_ICONINFORMATION, MB_OK, MB_SETFOREGROUND, SW_RESTORE},
};

fn wide(text: &str) -> Vec<u16> { text.encode_utf16().chain(Some(0)).collect() }

pub(crate) fn mark(hwnd: HWND, identifier: &str) {
    // Only a regular shortcut window gets this marker. A host-owned offline
    // document must never be raised on behalf of a different launch.
    let name = wide(&format!("{identifier}.Desktop"));
    unsafe { SetPropW(hwnd, name.as_ptr(), 1usize as _); }
}

struct Search { key: Vec<u16>, window: HWND }

unsafe extern "system" fn find_desktop(hwnd: HWND, data: LPARAM) -> i32 {
    let search = unsafe { &mut *(data as *mut Search) };
    if unsafe { GetPropW(hwnd, search.key.as_ptr()) }.is_null() { return 1; }
    search.window = hwnd;
    0
}

fn language_property() -> Vec<u16> { wide("OpenCC.Workspace.Language") }

pub(crate) fn set_language(hwnd: HWND, language: usize) {
    unsafe { SetPropW(hwnd, language_property().as_ptr(), language as _); }
}

pub(crate) fn denied(identifier: &str, page: Page, error: Denied) {
    let mut search = Search {
        key: wide(&format!("{identifier}.Desktop")), window: std::ptr::null_mut()
    };
    unsafe { EnumWindows(Some(find_desktop), &mut search as *mut Search as LPARAM); }
    if !search.window.is_null() && matches!(error, Denied::Active(active)
        if active == page || active == Page::Home || (active == Page::Offline && page == Page::Home)) {
        unsafe {
            if IsIconic(search.window) != 0 { ShowWindow(search.window, SW_RESTORE); }
            SetForegroundWindow(search.window);
        }
        return;
    }
    let index = if search.window.is_null() { 0 } else {
        unsafe { GetPropW(search.window, language_property().as_ptr()) as usize }
    };
    let mut buffer = [0u16; 85];
    let size = unsafe { GetUserDefaultLocaleName(buffer.as_mut_ptr(), buffer.len() as i32) };
    let system = String::from_utf16_lossy(&buffer[..size.saturating_sub(1).max(0) as usize]);
    let lang = crate::workspace_entry::language_by_index(index).map(str::to_owned).unwrap_or(system);
    let body = wide(&error.message(page, &lang));
    let title = wide(if page == Page::Live { "OpenCC Live" } else { "OpenCC" });
    // The second launch may not have foreground rights. Keep its notice
    // above the marked desktop window, never above unrelated applications.
    // Host-owned documents have no marker and must remain independent.
    unsafe {
        let owner = if !search.window.is_null()
            && !GetPropW(search.window, search.key.as_ptr()).is_null()
        {
            if IsIconic(search.window) != 0 { ShowWindow(search.window, SW_RESTORE); }
            search.window
        } else {
            std::ptr::null_mut()
        };
        let flags = MB_OK | MB_ICONINFORMATION | MB_SETFOREGROUND;
        // The original window may close between the marker check and dialog creation.
        if MessageBoxW(owner, body.as_ptr(), title.as_ptr(), flags) == 0 && !owner.is_null() {
            MessageBoxW(std::ptr::null_mut(), body.as_ptr(), title.as_ptr(), flags);
        }
    }
}
