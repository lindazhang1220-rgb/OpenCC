//! Windows Live dictation. Only an explicit registered chord can create a
//! destination. Never infer it from the last app, clipboard or focus at EOF.
mod browser;
use std::{
    cell::RefCell,
    ptr::null_mut,
    rc::{Rc, Weak},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc, Mutex,
    },
    time::{Duration, Instant},
};
use tauri::{Emitter, Manager, WebviewWindow};
use uuid::Uuid;
use windows_sys::Win32::{
    Foundation::{GetLastError, SetLastError, ERROR_TIMEOUT, HWND},
    System::Threading::GetCurrentThreadId,
    UI::{
        Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK},
        Controls::{EM_GETLIMITTEXT, EM_GETPASSWORDCHAR, EM_GETSEL, EM_REPLACESEL},
        Input::KeyboardAndMouse::*,
        WindowsAndMessaging::*,
    },
};

#[derive(Clone, Copy, PartialEq, Eq, serde::Deserialize)]
pub struct Shortcut {
    key: u32,
    modifiers: u32,
    hold: bool,
    #[serde(default)]
    record: bool,
}
impl Shortcut {
    fn valid(self) -> bool {
        (65..=90).contains(&self.key) && matches!(self.modifiers, 3 | 5 | 6 | 7)
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Target {
    window: isize,
    edit: isize,
    pid: u32,
    thread: u32,
    caret: usize,
    length: usize,
    web: Option<browser::Field>,
}
fn message(h: HWND, kind: u32, w: usize, l: isize) -> Option<usize> {
    let mut result = 0;
    let ok = unsafe {
        SendMessageTimeoutW(
            h,
            kind,
            w,
            l,
            SMTO_ABORTIFHUNG | SMTO_ERRORONEXIT,
            150,
            &mut result,
        )
    };
    (ok != 0).then_some(result)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Delivery {
    Rejected,
    Inserted,
    Unconfirmed,
}
impl Target {
    // Windows 11 Notepad can draw its own caret. The foreground document
    // still exposes an exact selection via EM_GETSEL. Never accept another
    // control's caret, or extend this exception to generic editable windows.
    fn native_caret(top: HWND, g: &GUITHREADINFO) -> bool {
        if g.hwndCaret == g.hwndFocus { return !g.hwndFocus.is_null(); }
        if !g.hwndCaret.is_null() || g.hwndFocus.is_null() { return false; }
        unsafe {
            let class_is = |h, expected: &str| {
                let mut buf = [0u16; 64];
                let n = GetClassNameW(h, buf.as_mut_ptr(), buf.len() as i32);
                buf[..n as usize].iter().copied().eq(expected.encode_utf16())
            };
            if !class_is(top, "Notepad") || !class_is(g.hwndFocus, "RichEditD2DPT")
                || GetAncestor(g.hwndFocus, GA_ROOT) != top
                || GetWindowLongW(g.hwndFocus, GWL_STYLE) & ES_MULTILINE == 0 {
                return false;
            }
            let (mut owner, mut editor) = (0, 0);
            GetWindowThreadProcessId(top, &mut owner);
            GetWindowThreadProcessId(g.hwndFocus, &mut editor);
            owner != 0 && owner == editor && owner != std::process::id()
                && process_name(owner).as_deref() == Some("notepad.exe")
        }
    }
    fn focused() -> Option<Self> {
        Self::inspect_focus(&mut false)
    }
    fn inspect_focus(timed_out: &mut bool) -> Option<Self> {
        unsafe {
            let top = GetForegroundWindow();
            if top.is_null() {
                return None;
            }
            let mut g = GUITHREADINFO {
                cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
                ..Default::default()
            };
            if GetGUIThreadInfo(0, &mut g) == 0
                || g.hwndActive != top
                || g.hwndFocus.is_null()
                || GetAncestor(g.hwndFocus, GA_ROOT) != top
                || IsWindowVisible(g.hwndFocus) == 0
            {
                return None;
            }
            if !Self::native_caret(top, &g) {
                return browser::focused(top, g.hwndFocus);
            }
            let target = Self::inspect_control(top, g.hwndFocus, timed_out)
                .or_else(|| if *timed_out { None } else { browser::focused(top, g.hwndFocus) })?;
            (target.pid != std::process::id()).then_some(target)
        }
    }
    // No reading of document contents. Only controls with a verifiable, empty
    // selection and a direct, non-sending insert operation are eligible.
    #[cfg(test)]
    fn inspect(top: HWND, h: HWND) -> Option<Self> {
        Self::inspect_control(top, h, &mut false)
    }
    fn inspect_control(top: HWND, h: HWND, timed_out: &mut bool) -> Option<Self> {
        unsafe {
            let mut query = |kind, w, l| {
                SetLastError(0);
                let result = message(h, kind, w, l);
                if result.is_none() && GetLastError() == ERROR_TIMEOUT { *timed_out = true; }
                result
            };
            let mut class = [0u16; 64];
            let n = GetClassNameW(h, class.as_mut_ptr(), class.len() as i32);
            let name = String::from_utf16_lossy(&class[..n as usize]).to_ascii_lowercase();
            if !matches!(
                name.as_str(),
                "edit" | "richedit20w" | "richedit50w" | "richeditd2dpt"
            ) || IsWindowUnicode(h) == 0
                || IsWindowEnabled(h) == 0
                || GetWindowLongW(h, GWL_STYLE)
                    & (ES_PASSWORD | ES_READONLY | ES_NUMBER | ES_UPPERCASE | ES_LOWERCASE)
                    != 0
                || query(EM_GETPASSWORDCHAR, 0, 0)? != 0
            {
                return None;
            }
            let mut pid = 0;
            let thread = GetWindowThreadProcessId(h, &mut pid);
            if thread == 0
                || pid == 0
                || (pid == std::process::id() && thread != GetCurrentThreadId())
            {
                return None;
            }
            // The packed EM_GETSEL return value overflows at 16 bits. Windows
            // marshals both DWORD outputs for EDIT and RichEdit across processes.
            // A control that ignores either output cannot identify a safe caret.
            let (mut start, mut end) = (u32::MAX, u32::MAX);
            query(
                EM_GETSEL,
                (&mut start as *mut u32) as usize,
                (&mut end as *mut u32) as isize,
            )?;
            let caret = start as usize;
            let length = query(WM_GETTEXTLENGTH, 0, 0)?;
            if start != end || caret > length || length > i32::MAX as usize {
                return None;
            }
            Some(Self {
                window: top as isize,
                edit: h as isize,
                pid,
                thread,
                caret,
                length,
                web: None,
            })
        }
    }
    // One failed read may be a UI stall. Never treat it as a verified
    // destination: only the periodic in-session monitor can defer once.
    // Initial binding, first audio and final insertion still require a
    // definitive snapshot. Never retry a write or ignore a focus hook.
    fn still_owns_native_caret(&self) -> bool {
        if self.web.is_some() { return false; }
        unsafe {
            let top = GetForegroundWindow();
            let mut g = GUITHREADINFO { cbSize: std::mem::size_of::<GUITHREADINFO>() as u32, ..Default::default() };
            let mut pid = 0;
            top as isize == self.window && GetGUIThreadInfo(0,&mut g) != 0 &&
                g.hwndActive == top && g.hwndFocus as isize == self.edit && Self::native_caret(top, &g) &&
                IsWindowEnabled(g.hwndFocus) != 0 && IsWindowVisible(g.hwndFocus) != 0 &&
                GetWindowThreadProcessId(g.hwndFocus,&mut pid) == self.thread && pid == self.pid &&
                GetWindowLongW(g.hwndFocus,GWL_STYLE) & (ES_PASSWORD | ES_READONLY) == 0
        }
    }
    fn insert(
        self,
        text: &str,
        mut current: impl FnMut() -> Option<Self>,
        lost: &AtomicBool,
    ) -> Delivery {
        let h = self.edit as HWND;
        let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if line.is_empty() || line.contains('\0') || current() != Some(self) {
            return Delivery::Rejected;
        }
        if self.web.is_some() {
            return browser::insert(self, &line, current, lost);
        }
        let buf: Vec<_> = line.encode_utf16().chain([0]).collect();
        let count = buf.len() - 1;
        let Some(new_length) = self.length.checked_add(count) else {
            return Delivery::Rejected;
        };
        if new_length > i32::MAX as usize
            || message(h, EM_GETLIMITTEXT, 0, 0).is_none_or(|max| new_length > max)
            || current() != Some(self)
            || lost.load(Ordering::Acquire)
        {
            return Delivery::Rejected;
        }
        // Address this control once, not a stream of keys to the foreground.
        if message(h, EM_REPLACESEL, 1, buf.as_ptr() as isize).is_none() {
            return Delivery::Unconfirmed;
        }
        if current()
            == Some(Self {
                caret: self.caret + count,
                length: new_length,
                ..self
            })
        {
            Delivery::Inserted
        } else {
            Delivery::Unconfirmed
        }
    }
}

fn process_name(pid: u32) -> Option<String> {
    use windows_sys::Win32::{
        Foundation::CloseHandle,
        System::Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION},
    };
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() { return None; }
        let mut path = [0u16; 1024];
        let mut n = path.len() as u32;
        let ok = QueryFullProcessImageNameW(process, 0, path.as_mut_ptr(), &mut n);
        CloseHandle(process);
        if ok == 0 { return None; }
        let full = String::from_utf16_lossy(&path[..n as usize]);
        Some(full.rsplit('\\').next()?.to_ascii_lowercase())
    }
}

// The 50 ms key-up timer cannot see a detour to another control and back,
// or edits which restore the same text length and selection. Invalidate one
// utterance on those transitions, including while its final text is pending.
// No document text, key stream, clipboard, or process injection is involved.
struct EditWatch {
    target: Target,
    lost: Arc<AtomicBool>,
    handles: Vec<HWINEVENTHOOK>,
}

thread_local! {
    // Out-of-context callbacks run on the registering message thread. Never
    // take REQUEST in the callback: inspecting a control can reenter us.
    static WATCH: RefCell<Weak<EditWatch>> = const { RefCell::new(Weak::new()) };
}

impl EditWatch {
    fn arm(target: Target) -> Option<Rc<Self>> {
        let mut watch = Self {
            target,
            lost: Arc::new(AtomicBool::new(false)),
            handles: Vec::with_capacity(4),
        };
        // Only foreground switches span processes. All control notifications
        // are confined to the application that owns the original caret.
        for (event, pid) in [
            (EVENT_SYSTEM_FOREGROUND, 0),
            (EVENT_OBJECT_FOCUS, target.pid),
            (EVENT_OBJECT_VALUECHANGE, target.pid),
            (EVENT_OBJECT_DESTROY, target.pid),
        ] {
            let hook = unsafe {
                SetWinEventHook(
                    event,
                    event,
                    null_mut(),
                    Some(Self::changed),
                    pid,
                    0,
                    WINEVENT_OUTOFCONTEXT,
                )
            };
            if hook.is_null() {
                return None;
            }
            watch.handles.push(hook);
        }
        let watch = Rc::new(watch);
        WATCH.with(|slot| slot.replace(Rc::downgrade(&watch)));
        Some(watch)
    }

    // Called with the request slot empty. The only other owner of this
    // session's flag is finish(), which takes the request before it inspects
    // the destination. Keep processing events until that last check is done.
    fn delivery_pending(&self, escape: bool) -> bool {
        if Arc::strong_count(&self.lost) == 1 {
            return false;
        }
        if escape {
            self.lost.store(true, Ordering::Release);
        }
        true
    }

    unsafe extern "system" fn changed(
        hook: HWINEVENTHOOK,
        event: u32,
        hwnd: HWND,
        object: i32,
        _child: i32,
        _thread: u32,
        _time: u32,
    ) {
        let Some(watch) = WATCH.with(|slot| slot.borrow().upgrade()) else {
            return;
        };
        if !watch.handles.contains(&hook) {
            return;
        }
        let h = hwnd as isize;
        let target = watch.target;
        let invalidate = match event {
            EVENT_SYSTEM_FOREGROUND => h != target.window,
            EVENT_OBJECT_FOCUS => target.web.is_some() || h != target.edit,
            EVENT_OBJECT_VALUECHANGE => {
                h == target.edit && matches!(object, OBJID_CLIENT | OBJID_WINDOW)
            }
            EVENT_OBJECT_DESTROY => {
                object == OBJID_WINDOW && (h == target.edit || h == target.window)
            }
            _ => false,
        };
        if invalidate {
            watch.lost.store(true, Ordering::Release);
        }
    }
}

impl Drop for EditWatch {
    fn drop(&mut self) {
        // A listener that goes away cannot vouch for an unfinished delivery.
        self.lost.store(true, Ordering::Release);
        for hook in self.handles.drain(..) {
            unsafe {
                UnhookWinEvent(hook);
            }
        }
    }
}

// A worker process can be alive for seconds before its first input packet.
// Keep the original preparation deadline until that packet is acknowledged.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Phase {
    Preparing,
    Starting,
    Capturing,
}

struct Request {
    id: Uuid,
    target: Target,
    began: Instant,
    stopping: bool,
    cancelled: bool,
    target_lost: Arc<AtomicBool>,
    hold_key: Option<u32>,
    record: bool,
    phase: Phase,
}
const PREPARE_LIMIT: Duration = Duration::from_secs(30);
const CAPTURE_LIMIT: Duration = Duration::from_secs(300);

impl Request {
    fn start_worker(&mut self, now: Instant) -> bool {
        if self.phase != Phase::Preparing || self.stopping || self.cancelled
            || now.duration_since(self.began) >= PREPARE_LIMIT
        {
            return false;
        }
        self.phase = Phase::Starting;
        true
    }

    fn accept_first_audio(&mut self, now: Instant, released: bool, escape: bool, lost: bool) -> bool {
        if self.phase != Phase::Starting || self.stopping || self.cancelled
            || self.should_stop(now, released, escape, lost)
        {
            return false;
        }
        self.phase = Phase::Capturing;
        self.began = now;
        true
    }

    // A safety stop drains the same audio as key-up. Only Escape or an
    // abandoned preparation discards a take. Keep watching focus until delivery.
    fn should_stop(&mut self, now: Instant, stop: bool, escape: bool, lost: bool) -> bool {
        if lost {
            self.target_lost.store(true, Ordering::Release);
        }
        self.cancelled |= escape;
        let limit = if self.phase == Phase::Capturing {
            CAPTURE_LIMIT
        } else {
            PREPARE_LIMIT
        };
        if self.stopping || !(stop || escape || lost || now.duration_since(self.began) >= limit) {
            return false;
        }
        self.stopping = true;
        self.cancelled |= self.phase != Phase::Capturing;
        true
    }

    fn released(&self) -> bool {
        self.hold_key
            .is_some_and(|key| unsafe { GetAsyncKeyState(key as i32) >= 0 })
    }
}
static REQUEST: Mutex<Option<Request>> = Mutex::new(None);
struct Listener {
    thread: u32,
    combo: Shortcut,
    join: std::thread::JoinHandle<()>,
}
static LISTENER: Mutex<Option<Listener>> = Mutex::new(None);
const KEY: i32 = 1;
const CANCEL: i32 = 2;

pub(crate) fn caption_field(id: Uuid, top: isize) -> Option<[i32; 4]> {
    // Never wait on the keyboard hook or ask a foreign UI provider from the
    // drawing thread. Only use geometry for the already authorized request.
    let slot = REQUEST.try_lock().ok()?;
    let request = slot.as_ref().filter(|r| r.id == id && !r.cancelled && !r.stopping
        && !r.target_lost.load(Ordering::Acquire) && r.target.window == top)?;
    request.target.web?.bounds
}

// The physical shortcut binds the audio policy at key-down. Neither a
// renderer retry nor an obsolete settings callback can upgrade that grant.
pub fn requested_recording(id: Uuid) -> Option<bool> {
    REQUEST
        .lock()
        .ok()?
        .as_ref()
        .filter(|a| a.id == id && !a.cancelled && !a.stopping)
        .map(|a| a.record)
}
// Reject late worker acknowledgements before they can update the overlay,
// retire an earlier recording, or claim text for a released shortcut.
pub fn first_audio(id: Uuid) -> bool {
    let Ok(mut slot) = REQUEST.lock() else { return false };
    let Some(a) = slot.as_mut().filter(|a| a.id == id && !a.stopping) else {
        return false;
    };
    let lost = a.target_lost.load(Ordering::Acquire) || Target::focused() != Some(a.target);
    let escape = unsafe { GetAsyncKeyState(VK_ESCAPE as i32) < 0 };
    a.accept_first_audio(Instant::now(), a.released(), escape, lost)
}

// The stop and first packet race on this same lock. Return true when
// this request must be cancelled instead of draining text to the caret.
pub fn mark_stopping(id: Uuid) -> bool {
    let Ok(mut slot) = REQUEST.lock() else { return false };
    let Some(a) = slot.as_mut().filter(|a| a.id == id) else { return false };
    a.stopping = true;
    a.cancelled |= a.phase != Phase::Capturing;
    a.cancelled
}
pub fn begin(id: Uuid, record: bool) -> bool {
    let Ok(mut r) = REQUEST.lock() else {
        return false;
    };
    let Some(a) = r
        .as_mut()
        .filter(|a| a.id == id && a.record == record && !a.stopping && !a.cancelled && a.phase == Phase::Preparing)
    else {
        return false;
    };
    if Target::focused() != Some(a.target) || a.target_lost.load(Ordering::Acquire) {
        return false;
    }
    // Key-up can precede the next WM_TIMER while model preparation finishes.
    // Recheck the original trigger after resolving the target, before capture.
    if a.released() || unsafe { GetAsyncKeyState(VK_ESCAPE as i32) < 0 } {
        return false;
    }
    a.start_worker(Instant::now())
}
fn consume(slot: &mut Option<Request>, id: Uuid) -> Option<Request> {
    if slot.as_ref()?.id != id {
        return None;
    }
    slot.take()
}
pub fn finish(id: Uuid, text: Option<&str>) -> &'static str {
    let Some(r) = REQUEST.lock().ok().and_then(|mut r| consume(&mut r, id)) else {
        return "interrupted";
    };
    deliver(r, text, Target::focused)
}
fn deliver(
    r: Request,
    text: Option<&str>,
    current: impl FnMut() -> Option<Target>,
) -> &'static str {
    if r.cancelled || r.phase == Phase::Preparing {
        return "cancelled";
    }
    if r.phase != Phase::Capturing || r.target_lost.load(Ordering::Acquire) || !r.stopping {
        return "interrupted";
    }
    let Some(text) = text else {
        return "not-inserted";
    };
    match r.target.insert(text, current, &r.target_lost) {
        Delivery::Inserted => "inserted",
        Delivery::Rejected => "not-inserted",
        Delivery::Unconfirmed => "delivery-unconfirmed",
    }
}
#[tauri::command]
pub fn dismiss_live_dictation(session: String) {
    let Ok(session) = Uuid::parse_str(&session) else {
        return;
    };
    if let Ok(mut slot) = REQUEST.lock() {
        if slot.as_ref().is_some_and(|a| a.id == session) {
            slot.take();
        }
    }
}
#[tauri::command]
pub fn set_live_shortcut(window: WebviewWindow, shortcut: Option<Shortcut>) -> Result<(), ()> {
    replace_shortcut(shortcut, move |combo| listen(window, combo))
}

// Keep the old binding until Windows has accepted its successor. Registration
// and removal both belong to the listener thread, including rejected edits.
fn replace_shortcut(
    shortcut: Option<Shortcut>,
    run: impl FnOnce(Shortcut) + Send + 'static,
) -> Result<(), ()> {
    let mut lock = LISTENER.lock().map_err(|_| ())?;
    if lock.as_ref().map(|l| l.combo) == shortcut {
        return Ok(());
    }
    if REQUEST.lock().map_err(|_| ())?.is_some() {
        return Err(());
    }
    let fresh = if let Some(combo) = shortcut {
        if !combo.valid() {
            return Err(());
        }
        if let Some(old) = lock
            .as_mut()
            .filter(|l| l.combo.key == combo.key && l.combo.modifiers == combo.modifiers)
        {
            if unsafe {
                PostThreadMessageW(
                    old.thread,
                    WM_APP + 1,
                    combo.hold as usize,
                    combo.record as isize,
                )
            } == 0
            {
                return Err(());
            }
            old.combo = combo;
            return Ok(());
        }
        let (tx, rx) = mpsc::sync_channel(1);
        let join = std::thread::Builder::new()
            .name("OpenCC dictation".into())
            .spawn(move || unsafe {
                // Create the message queue before publishing its thread ID.
                PeekMessageW(&mut MSG::default(), null_mut(), 0, 0, PM_NOREMOVE);
                if RegisterHotKey(null_mut(), KEY, combo.modifiers | MOD_NOREPEAT, combo.key) == 0 {
                    return;
                }
                if tx.send(GetCurrentThreadId()).is_ok() {
                    run(combo);
                }
                UnregisterHotKey(null_mut(), KEY);
            })
            .map_err(|_| ())?;
        Some(Listener {
            thread: rx.recv().map_err(|_| ())?,
            combo,
            join,
        })
    } else {
        None
    };
    if let Some(old) = std::mem::replace(&mut *lock, fresh) {
        unsafe {
            PostThreadMessageW(old.thread, WM_QUIT, 0, 0);
        }
        let _ = old.join.join();
    }
    Ok(())
}
fn listen(window: WebviewWindow, combo: Shortcut) {
    use crate::streaming_profile::{cancel_live_model, stop_live_microphone, LiveMicrophone};
    let send = |event: &str, id: Uuid| {
        window
            .emit(
                "opencc-live-dictation",
                serde_json::json!({"event":event,"session":id}),
            )
            .is_ok()
    };
    let stop = |id: Uuid, attached: bool| {
        if !attached {
            let _ = cancel_live_model(id.to_string());
        }
        let _ = stop_live_microphone(window.state::<LiveMicrophone>(), id.to_string());
    };
    listen_keys(combo, send, stop);
}

fn listen_keys(
    mut combo: Shortcut,
    send: impl Fn(&str, Uuid) -> bool,
    stop_session: impl Fn(Uuid, bool),
) {
    unsafe {
        let mut msg = MSG::default();
        // Own the hooks on this message thread, even when another thread
        // consumes the request. No subscriptions remain between utterances.
        let mut watch: Option<Rc<EditWatch>> = None;
        let mut deferred_read = None;
        let mut timer = 0;
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            if msg.message == WM_APP + 1 {
                combo.hold = msg.wParam != 0;
                combo.record = msg.lParam != 0;
                continue;
            }
            if msg.message != WM_TIMER && msg.message != WM_HOTKEY {
                continue;
            }
            let key = msg.message == WM_HOTKEY && msg.wParam == KEY as usize;
            let esc = msg.message == WM_HOTKEY && msg.wParam == CANCEL as usize
                || GetAsyncKeyState(VK_ESCAPE as i32) < 0;
            let Ok(mut slot) = REQUEST.lock() else { break };
            if let Some(a) = slot.as_mut() {
                let mut timed_out = false;
                let lost = !a.cancelled && (a.target_lost.load(Ordering::Acquire)
                    || match Target::inspect_focus(&mut timed_out) {
                        Some(current) if current == a.target => {
                            deferred_read = None;
                            a.target.web = current.web;
                            false
                        }
                        None if timed_out && msg.message == WM_TIMER &&
                            a.phase == Phase::Capturing && !a.stopping && !esc &&
                            deferred_read != Some(a.id) && a.target.still_owns_native_caret() &&
                            !a.target_lost.load(Ordering::Acquire) => {
                            deferred_read = Some(a.id);
                            false
                        }
                        _ => true,
                    });
                let stop = (key && a.hold_key.is_none()) || a.released();
                if a.should_stop(Instant::now(), stop, esc, lost) {
                    let id = a.id;
                    // Keep ownership of an attached worker until it acknowledges
                    // shutdown. A late ready/terminal must not claim a new take.
                    let attached = a.phase != Phase::Preparing;
                    if !attached {
                        slot.take();
                    }
                    drop(slot);
                    stop_session(id, attached);
                    send(if attached { "stopping" } else { "cancel" }, id);
                }
                continue;
            }
            if timer != 0 {
                if watch.as_ref().is_some_and(|w| w.delivery_pending(esc)) {
                    continue;
                }
                drop(watch.take());
                KillTimer(null_mut(), timer);
                timer = 0;
                UnregisterHotKey(null_mut(), CANCEL);
            }
            if !key {
                continue;
            }
            let Some(target) = Target::focused() else {
                drop(slot);
                send("unavailable", Uuid::nil());
                continue;
            };
            let Some(observer) = EditWatch::arm(target) else {
                drop(slot);
                send("unavailable", Uuid::nil());
                continue;
            };
            if RegisterHotKey(null_mut(), CANCEL, MOD_NOREPEAT, VK_ESCAPE as u32) == 0 {
                drop(slot);
                send("unavailable", Uuid::nil());
                continue;
            }
            timer = SetTimer(null_mut(), 0, 50, None);
            if timer == 0 {
                UnregisterHotKey(null_mut(), CANCEL);
                continue;
            }
            let id = Uuid::new_v4();
            *slot = Some(Request {
                id,
                target,
                began: Instant::now(),
                phase: Phase::Preparing,
                cancelled: false,
                target_lost: Arc::clone(&observer.lost),
                hold_key: combo.hold.then_some(combo.key),
                record: combo.record,
                stopping: false,
            });
            watch = Some(observer);
            drop(slot);
            if !send("start", id) {
                dismiss_live_dictation(id.to_string());
            }
        }
        if timer != 0 {
            KillTimer(null_mut(), timer);
            UnregisterHotKey(null_mut(), CANCEL);
        }
    }
}

#[cfg(test)]
mod shortcut_test;

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::{
        core::w,
        Win32::UI::Controls::{EM_SETPASSWORDCHAR, EM_SETREADONLY, EM_SETSEL},
    };
    // Exercise the real reservation/teardown path without emitting input or
    // invoking the recording callback. Only reserve combinations Windows grants.
    #[test]
    fn shortcut_lifecycle() {
        fn idle(_: Shortcut) {
            let mut msg = MSG::default();
            while unsafe { GetMessageW(&mut msg, null_mut(), 0, 0) } > 0 {}
        }
        fn claim(s: Shortcut) -> bool {
            unsafe {
                RegisterHotKey(null_mut(), s.key as i32, s.modifiers | MOD_NOREPEAT, s.key) != 0
            }
        }
        fn release(s: Shortcut) {
            assert_ne!(unsafe { UnregisterHotKey(null_mut(), s.key as i32) }, 0);
        }
        struct Cleanup;
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = replace_shortcut(None, idle);
            }
        }
        let _cleanup = Cleanup;
        let mut keys = (b'A'..=b'Z')
            .map(|key| Shortcut {
                key: key as u32,
                modifiers: 7,
                hold: false,
                record: false,
            })
            .filter(|&s| claim(s));
        let old = keys.next().expect("one available shortcut");
        let other = keys.next().expect("a second available shortcut");
        release(old);
        replace_shortcut(Some(old), idle).unwrap();
        assert!(!claim(old));
        assert!(replace_shortcut(Some(other), idle).is_err());
        assert!(!claim(old), "failed replacement dropped original");
        assert!(replace_shortcut(
            Some(Shortcut {
                modifiers: 0,
                ..old
            }),
            idle
        )
        .is_err());
        assert!(!claim(old));
        release(other);
        replace_shortcut(Some(other), idle).unwrap();
        assert!(claim(old), "old shortcut was not released");
        release(old);
        assert!(!claim(other));
        replace_shortcut(None, idle).unwrap();
        assert!(claim(other), "cleared shortcut still reserved");
        release(other);
    }

    // Exercise the real HWND boundary using a second, hidden test process.
    // The parent never sends text to an existing desktop application.
    #[test]
    fn external_edit() {
        use std::os::windows::process::CommandExt;
        use std::process::{Command, Stdio};
        use windows_sys::Win32::{
            System::LibraryLoader::{LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32},
            UI::Controls::EM_SETLIMITTEXT,
        };
        let dir = std::env::temp_dir();
        if let Some(handle) = std::env::var_os("OPENCC_TEST_EDIT") {
            let pos: usize = std::env::var("OPENCC_TEST_CARET").unwrap().parse().unwrap();
            let rich = pos == 70_001;
            let prefix = match pos {
                1 => "A".to_string(),
                65_535 => format!("A\r\n{}🎤", "x".repeat(pos - 5)),
                // RichEdit counts a paragraph break as one character.
                70_001 => format!("A\r\n{}🎤", "x".repeat(pos - 4)),
                _ => panic!("unknown private fixture"),
            };
            let mut initial: Vec<u16> = format!("{prefix} B").encode_utf16().collect();
            initial.push(0);
            let out = dir.join(
                Uuid::parse_str(&handle.to_string_lossy())
                    .unwrap()
                    .to_string(),
            );
            unsafe {
                let class = if rich {
                    assert!(!LoadLibraryExW(
                        w!("Msftedit.dll"),
                        null_mut(),
                        LOAD_LIBRARY_SEARCH_SYSTEM32
                    )
                    .is_null());
                    w!("RICHEDIT50W")
                } else {
                    w!("EDIT")
                };
                let h = CreateWindowExW(
                    0,
                    class,
                    w!(""),
                    WS_POPUP | (ES_MULTILINE | ES_AUTOVSCROLL) as u32,
                    0,
                    0,
                    960,
                    160,
                    null_mut(),
                    null_mut(),
                    null_mut(),
                    std::ptr::null(),
                );
                assert!(!h.is_null());
                SendMessageW(h, EM_SETLIMITTEXT, 100_000, 0);
                assert_ne!(SendMessageW(h, WM_SETTEXT, 0, initial.as_ptr() as isize), 0);
                SendMessageW(h, EM_SETSEL, pos, pos as isize);
                std::fs::write(&out, (h as usize).to_string()).unwrap();
                let start = Instant::now();
                let mut msg = MSG::default();
                while out.exists() {
                    while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                        DispatchMessageW(&msg);
                    }
                    assert!(start.elapsed() < Duration::from_secs(6));
                    std::thread::sleep(Duration::from_millis(1));
                }
                let mut buf = vec![0u16; initial.len() + 32];
                let n = GetWindowTextW(h, buf.as_mut_ptr(), buf.len() as i32);
                let after = String::from_utf16_lossy(&buf[..n as usize]);
                assert!(
                    after == format!("{prefix}早安 B"),
                    "unexpected text near caret {:?}",
                    after.chars().rev().take(9).collect::<String>()
                );
                DestroyWindow(h);
            }
            return;
        }
        for pos in [1usize, 65_535, 70_001] {
            let marker = Uuid::new_v4().to_string();
            let path = dir.join(&marker);
            let mut child = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "live_dictation::tests::external_edit"])
                .env("OPENCC_TEST_EDIT", marker)
                .env("OPENCC_TEST_CARET", pos.to_string())
                .creation_flags(0x08000000)
                .stdin(Stdio::null())
                .spawn()
                .unwrap();
            let start = Instant::now();
            let hwnd = loop {
                if let Some(h) = std::fs::read_to_string(&path)
                    .ok()
                    .and_then(|s| s.parse::<usize>().ok())
                {
                    break h as HWND;
                }
                assert!(start.elapsed() < Duration::from_secs(5));
                std::thread::sleep(Duration::from_millis(5));
            };
            let inspect = || Target::inspect(hwnd, hwnd);
            let t = inspect().expect("valid document caret");
            assert_eq!(t.pid, child.id());
            assert_eq!(t.caret, pos);
            let packed = message(hwnd, EM_GETSEL, 0, 0).unwrap() as u32;
            if pos > 1 {
                message(hwnd, EM_SETSEL, pos, pos as isize + 1).unwrap();
                assert!(inspect().is_none());
                assert_eq!(
                    t.insert("X", inspect, &AtomicBool::new(false)),
                    Delivery::Rejected
                );
                message(hwnd, EM_SETSEL, pos, pos as isize).unwrap();
            }
            let guard = EditWatch::arm(t).expect("watch the private child edit");
            assert_eq!(inspect(), Some(t), "caret after collapsing selection");
            let limit = message(hwnd, EM_GETLIMITTEXT, 0, 0).unwrap();
            let ack = t.insert("早安", inspect, &guard.lost) == Delivery::Inserted;
            println!(
                "position={pos}, limit={limit}, length={}, after={:?}, ack={ack}",
                t.length,
                inspect().map(|x| (x.caret, x.length))
            );
            std::fs::remove_file(path).unwrap();
            assert!(child.wait().unwrap().success());
            assert!(ack);
            println!(
                "{} pos={pos}, packed={packed:#x}, insert exactly once, prefix and suffix intact",
                if pos == 70_001 { "RICHEDIT50W" } else { "EDIT" }
            );
        }
    }
    // Real, isolated Win32 edit controls. Do not steal desktop focus, register
    // global shortcuts, record audio, or change the clipboard in this test.
    #[test]
    fn original_caret_only() {
        unsafe {
            let make = || {
                CreateWindowExW(
                    0,
                    w!("EDIT"),
                    w!("A B"),
                    WS_POPUP,
                    0,
                    0,
                    100,
                    20,
                    null_mut(),
                    null_mut(),
                    null_mut(),
                    std::ptr::null(),
                )
            };
            let a = make();
            let b = make();
            assert!(!a.is_null() && !b.is_null());
            let value = |h| {
                let mut buf = [0u16; 32];
                let n = GetWindowTextW(h, buf.as_mut_ptr(), 32);
                String::from_utf16_lossy(&buf[..n as usize])
            };
            let inspect = || Target::inspect(a, a);
            SendMessageW(a, EM_SETSEL, 1, 1);
            let target = inspect().unwrap();
            // Two control notifications are queued before one timer tick;
            // the original handle, caret and length all still match.
            use windows_sys::Win32::UI::Accessibility::NotifyWinEvent;
            let pump = |watch: &EditWatch| {
                let deadline = Instant::now() + Duration::from_millis(750);
                while !watch.lost.load(Ordering::Acquire) && Instant::now() < deadline {
                    let mut msg = MSG::default();
                    while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                        DispatchMessageW(&msg);
                    }
                    std::thread::sleep(Duration::from_millis(1));
                }
            };
            let guard = EditWatch::arm(target).unwrap();
            NotifyWinEvent(EVENT_OBJECT_FOCUS, b, OBJID_CLIENT, 0);
            NotifyWinEvent(EVENT_OBJECT_FOCUS, a, OBJID_CLIENT, 0);
            pump(&guard);
            assert_eq!(inspect(), Some(target));
            assert!(guard.lost.load(Ordering::Acquire), "focus detour");
            assert_eq!(target.insert("X", inspect, &guard.lost), Delivery::Rejected);
            assert_eq!(value(a), "A B");
            assert_eq!(value(b), "A B");
            drop(guard);
            let guard = EditWatch::arm(target).unwrap();
            assert!(!guard.lost.load(Ordering::Acquire));
            SendMessageW(a, EM_SETSEL, 0, 1);
            SendMessageW(a, EM_REPLACESEL, 0, w!("Z") as isize);
            pump(&guard);
            assert_eq!(inspect(), Some(target));
            assert!(
                guard.lost.load(Ordering::Acquire),
                "same-length replacement"
            );
            assert_eq!(target.insert("X", inspect, &guard.lost), Delivery::Rejected);
            assert_eq!(value(a), "Z B");
            drop(guard);
            SendMessageW(a, EM_SETSEL, 0, 1);
            SendMessageW(a, EM_REPLACESEL, 0, w!("A") as isize);
            println!("Rapid focus return and equal-length edit invalidated the original caret. No text inserted.");
            // finish() has taken the request. A timer tick must not detach
            // the observer until the final control inspection is over.
            let guard = EditWatch::arm(target).unwrap();
            let delivering = Arc::clone(&guard.lost);
            assert!(guard.delivery_pending(false));
            let mut reads = 0;
            assert_eq!(
                target.insert(
                    "X",
                    || {
                        reads += 1;
                        if reads == 2 {
                            assert!(guard.delivery_pending(true));
                        }
                        inspect()
                    },
                    &delivering
                ),
                Delivery::Rejected
            );
            assert_eq!(reads, 2);
            assert_eq!(value(a), "A B");
            drop(delivering);
            assert!(!guard.delivery_pending(false));
            drop(guard);
            println!("Esc during the last target check: zero insertions. Observer released.");
            let intact = AtomicBool::new(false);
            assert_eq!(
                target.insert("X", || Target::inspect(b, b), &intact),
                Delivery::Rejected
            );
            SendMessageW(a, EM_SETSEL, 2, 2);
            assert_eq!(target.insert("X", inspect, &intact), Delivery::Rejected);
            SendMessageW(a, EM_SETSEL, 0, 2);
            assert!(inspect().is_none());
            SendMessageW(a, EM_SETSEL, 1, 1);
            SendMessageW(a, EM_SETREADONLY, 1, 0);
            assert!(inspect().is_none());
            SendMessageW(a, EM_SETREADONLY, 0, 0);
            SendMessageW(a, EM_SETPASSWORDCHAR, 42, 0);
            assert!(inspect().is_none());
            SendMessageW(a, EM_SETPASSWORDCHAR, 0, 0);
            assert_eq!(value(a), "A B");
            let id = Uuid::new_v4();
            let mut slot = Some(Request {
                id,
                target,
                began: Instant::now(),
                phase: Phase::Capturing,
                stopping: true,
                cancelled: false,
                hold_key: None,
                target_lost: Arc::new(AtomicBool::new(false)),
                record: false,
            });
            assert!(consume(&mut slot, Uuid::new_v4()).is_none());
            assert_eq!(
                consume(&mut slot, id)
                    .unwrap()
                    .target
                    .insert("你好\n世界", inspect, &intact),
                Delivery::Inserted
            );
            assert!(consume(&mut slot, id).is_none());
            assert_eq!(value(a), "A你好 世界 B");
            assert_eq!(value(b), "A B");
            let cancel = Uuid::new_v4();
            *REQUEST.lock().unwrap() = Some(Request {
                id: cancel,
                target: inspect().unwrap(),
                began: Instant::now(),
                phase: Phase::Capturing,
                stopping: true,
                cancelled: true,
                hold_key: None,
                target_lost: Arc::new(AtomicBool::new(false)),
                record: false,
            });
            assert_eq!(finish(cancel, Some("X")), "cancelled");
            let lost = Uuid::new_v4();
            *REQUEST.lock().unwrap() = Some(Request {
                id: lost,
                target: inspect().unwrap(),
                began: Instant::now(),
                phase: Phase::Capturing,
                stopping: true,
                cancelled: false,
                hold_key: None,
                target_lost: Arc::new(AtomicBool::new(true)),
                record: false,
            });
            assert_eq!(finish(lost, Some("X")), "interrupted");
            assert_eq!(value(a), "A你好 世界 B");
            DestroyWindow(a);
            DestroyWindow(b);
        }
    }
}
