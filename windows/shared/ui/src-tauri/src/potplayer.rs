use serde_json::{json, Value};
use std::{
    ffi::OsStr,
    fs,
    os::windows::ffi::{OsStrExt, OsStringExt},
    path::{Path, PathBuf},
    ptr::null,
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::{CloseHandle, GlobalFree, FILETIME, HWND, LPARAM},
    System::{
        Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
            TH32CS_SNAPPROCESS,
        },
        Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE},
        RestartManager::{
            RmEndSession, RmGetList, RmRegisterResources, RmStartSession, RM_PROCESS_INFO,
        },
        Threading::{
            CreateProcessW, GetCurrentProcessId, GetProcessTimes, OpenProcess, QueryFullProcessImageNameW,
            PROCESS_INFORMATION, PROCESS_QUERY_LIMITED_INFORMATION, STARTUPINFOW,
        },
    },
    UI::{
        Shell::DROPFILES,
        WindowsAndMessaging::{
            EnumWindows, GetClassNameW, GetWindowLongPtrW, GetWindowTextW,
            GetWindowThreadProcessId, IsHungAppWindow, IsWindowVisible, PostMessageW, GWL_EXSTYLE,
            WM_DROPFILES, WS_EX_ACCEPTFILES,
        },
    },
};

struct Window {
    handle: HWND,
    pid: u32,
    title: String,
}

fn wide(value: &OsStr) -> Vec<u16> {
    value.encode_wide().chain(Some(0)).collect()
}

unsafe extern "system" fn collect(handle: HWND, state: LPARAM) -> i32 {
    let mut class = [0u16; 32];
    let class_len = GetClassNameW(handle, class.as_mut_ptr(), class.len() as i32);
    if String::from_utf16_lossy(&class[..class_len.max(0) as usize]) != "PotPlayer64"
        || IsWindowVisible(handle) == 0
        || IsHungAppWindow(handle) != 0
        || GetWindowLongPtrW(handle, GWL_EXSTYLE) as u32 & WS_EX_ACCEPTFILES == 0
    {
        return 1;
    }
    let mut pid = 0;
    GetWindowThreadProcessId(handle, &mut pid);
    let mut title = [0u16; 512];
    let length = GetWindowTextW(handle, title.as_mut_ptr(), title.len() as i32);
    let windows = &mut *(state as *mut Vec<Window>);
    windows.push(Window {
        handle,
        pid,
        title: String::from_utf16_lossy(&title[..length.max(0) as usize]),
    });
    1
}

fn registered(pid: u32) -> bool {
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if process.is_null() {
        return false;
    }
    let mut image = vec![0u16; 32768];
    let mut size = image.len() as u32;
    let ok = unsafe {
        let result = QueryFullProcessImageNameW(process, 0, image.as_mut_ptr(), &mut size);
        CloseHandle(process);
        result != 0
    };
    if !ok {
        return false;
    }
    let path = PathBuf::from(std::ffi::OsString::from_wide(&image[..size as usize]));
    if !path
        .file_name()
        .is_some_and(|n| n.eq_ignore_ascii_case("PotPlayerMini64.exe"))
    {
        return false;
    }
    let Some(folder) = path.parent() else {
        return false;
    };
    let extension = folder.join("Extension/Subtitle/Search");
    let Some(current) = std::env::current_exe()
        .ok()
        .and_then(|p| p.canonicalize().ok())
    else {
        return false;
    };
    extension.join("SubtitleSearch - OpenCC.as").is_file()
        && fs::read_to_string(extension.join("OpenCC-launcher.txt"))
            .ok()
            .and_then(|launcher| Path::new(launcher.trim()).canonicalize().ok())
            == Some(current)
}

fn visible_windows() -> Vec<Window> {
    let mut windows = Vec::new();
    unsafe { EnumWindows(Some(collect), &mut windows as *mut _ as LPARAM) };
    windows
}

fn receiver_id(window: &Window, started: FILETIME) -> String {
    format!(
        "potplayer-{:x}-{:x}-{:08x}{:08x}",
        window.pid, window.handle as usize, started.dwHighDateTime, started.dwLowDateTime
    )
}

fn idle_windows() -> impl Iterator<Item = (Window, String)> {
    visible_windows().into_iter().filter_map(|window| {
        if !window.title.eq_ignore_ascii_case("PotPlayer") || !registered(window.pid) {
            return None;
        }
        let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, window.pid) };
        if process.is_null() {
            return None;
        }
        let (mut start, mut exit, mut kernel, mut user) = (
            FILETIME::default(), FILETIME::default(), FILETIME::default(), FILETIME::default(),
        );
        let readable = unsafe {
            let readable = GetProcessTimes(process, &mut start, &mut exit, &mut kernel, &mut user) != 0;
            CloseHandle(process);
            readable
        };
        let id = readable.then(|| receiver_id(&window, start))?;
        Some((window, id))
    })
}

fn matching(media: &Path) -> Vec<(Window, String)> {
    let Some(name) = media.file_name().and_then(OsStr::to_str) else {
        return Vec::new();
    };
    let expected = format!("{name} - ");
    let mut windows = visible_windows();
    windows.retain(|w| (w.title == name || w.title.starts_with(&expected)) && registered(w.pid));
    if windows.is_empty() {
        return Vec::new();
    }
    let filename = wide(media.as_os_str());
    let mut session = 0;
    let mut key = [0u16; 33];
    let mut list: [RM_PROCESS_INFO; 64] = unsafe { std::mem::zeroed() };
    let mut count = list.len() as u32;
    let mut needed = 0;
    let mut reasons = 0;
    unsafe {
        if RmStartSession(&mut session, 0, key.as_mut_ptr()) != 0 {
            return Vec::new();
        }
        let registered = RmRegisterResources(session, 1, &filename.as_ptr(), 0, null(), 0, null());
        let success = registered == 0
            && RmGetList(
                session,
                &mut needed,
                &mut count,
                list.as_mut_ptr(),
                &mut reasons,
            ) == 0;
        RmEndSession(session);
        if !success {
            return Vec::new();
        }
    }
    windows
        .into_iter()
        .filter_map(|window| {
            let process = list[..count as usize]
                .iter()
                .find(|row| row.Process.dwProcessId == window.pid)?;
            let started = process.Process.ProcessStartTime;
            let id = receiver_id(&window, started);
            Some((window, id))
        })
        .collect()
}

pub fn targets(media: &Path) -> Vec<Value> {
    let mut targets: Vec<_> = matching(media).into_iter().map(|(window, id)|
        json!({"id": id, "host": "PotPlayer", "title": window.title, "window": window.pid.to_string()})).collect();
    targets.extend(idle_windows().map(|(window, id)|
        json!({"id": id, "host": "PotPlayer", "title": window.title, "window": window.pid.to_string(), "opensMedia": true})));
    targets
}

pub fn originating_target(media: &Path) -> Option<String> {
    let parent = unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE {
            return None;
        }
        let mut row: PROCESSENTRY32W = std::mem::zeroed();
        row.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut more = Process32FirstW(snapshot, &mut row);
        let own = GetCurrentProcessId();
        while more != 0 && row.th32ProcessID != own {
            more = Process32NextW(snapshot, &mut row);
        }
        CloseHandle(snapshot);
        (more != 0).then_some(row.th32ParentProcessID)?
    };
    let mut from_parent = matching(media)
        .into_iter()
        .filter(|(window, _)| window.pid == parent);
    let (_, id) = from_parent.next()?;
    from_parent.next().is_none().then_some(id)
}

fn matching_window(target: &str, media: &Path) -> Option<Window> {
    matching(media).into_iter().find(|(_, id)| id == target).map(|(window, _)| window)
}

pub fn send(target: &str, media: &Path, srt: &str) -> Result<Value, String> {
    let changed = "The selected PotPlayer window closed or changed media.";
    if matching_window(target, media).is_none() && !idle_windows().any(|(_, id)| id == target) {
        return Err(changed.into());
    }
    let session = uuid::Uuid::new_v4().simple().to_string();
    let sidecar = super::file_host::FileHost::save_sidecar(media, srt, &session, false).ok_or(
        "OpenCC could not save a subtitle beside this video. Save a new subtitle file in OpenCC.",
    )?;
    let fallback = |message: &str| format!("{message} Subtitles saved to {}.", sidecar.display());
    let window = match matching_window(target, media) {
        Some(window) => window,
        None => {
            let (idle, _) = idle_windows().find(|(_, id)| id == target)
                .ok_or_else(|| fallback(changed))?;
            if !drop_file(&idle, media)? {
                return Err(fallback("PotPlayer did not accept the media file."));
            }
            let deadline = Instant::now() + Duration::from_secs(10);
            loop {
                if let Some(window) = matching_window(target, media) {
                    break window;
                }
                if Instant::now() >= deadline {
                    return Err(fallback("PotPlayer did not confirm the media file."));
                }
                thread::sleep(Duration::from_millis(200));
            }
        }
    };
    if !drop_file(&window, &sidecar)? {
        return Err(fallback("PotPlayer did not accept the subtitle file."));
    }
    Ok(json!({"host": "PotPlayer", "status": "sent", "sidecar": sidecar}))
}

fn drop_file(window: &Window, path: &Path) -> Result<bool, String> {
    let name = wide(path.as_os_str());
    let header_size = std::mem::size_of::<DROPFILES>();
    let handle = unsafe { GlobalAlloc(GMEM_MOVEABLE, header_size + (name.len() + 1) * 2) };
    if handle.is_null() {
        return Err("Cannot allocate the PotPlayer subtitle request.".into());
    }
    let sent = unsafe {
        let header = GlobalLock(handle).cast::<DROPFILES>();
        if header.is_null() {
            GlobalFree(handle);
            return Err("Cannot prepare the PotPlayer subtitle request.".into());
        }
        header.write(DROPFILES {
            pFiles: header_size as u32,
            pt: Default::default(),
            fNC: 0,
            fWide: 1,
        });
        let files = header.add(1).cast::<u16>();
        files.copy_from_nonoverlapping(name.as_ptr(), name.len());
        files.add(name.len()).write(0);
        GlobalUnlock(handle);
        let mut pid = 0;
        GetWindowThreadProcessId(window.handle, &mut pid);
        let ok =
            pid == window.pid && PostMessageW(window.handle, WM_DROPFILES, handle as usize, 0) != 0;
        if !ok {
            GlobalFree(handle);
        }
        ok
    };
    Ok(sent)
}

pub fn launch_detached(request: &Path) -> std::io::Result<()> {
    let exe = std::env::current_exe()?;
    let application = wide(exe.as_os_str());
    let mut command = wide(OsStr::new(&format!(
        "\"{}\" --file-host-request \"{}\"",
        exe.display(),
        request.display()
    )));
    let result = unsafe {
        let mut start: STARTUPINFOW = std::mem::zeroed();
        start.cb = std::mem::size_of::<STARTUPINFOW>() as u32;
        let mut info: PROCESS_INFORMATION = std::mem::zeroed();
        // PotPlayer waits for the launcher's output pipe. The UI must not inherit that pipe.
        let ok = CreateProcessW(
            application.as_ptr(),
            command.as_mut_ptr(),
            null(),
            null(),
            0,
            0,
            null(),
            null(),
            &start,
            &mut info,
        );
        if ok != 0 {
            CloseHandle(info.hThread);
            CloseHandle(info.hProcess);
        }
        ok
    };
    if result == 0 {
        Err(std::io::Error::last_os_error())
    } else {
        Ok(())
    }
}
