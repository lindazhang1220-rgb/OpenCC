//! Opt-in Windows keyboard test. Only a private two-field child is eligible.
//! The event sink supplies fixed final words. No audio or WebView is opened.
use super::*;
use std::os::windows::process::CommandExt;
use std::process::{Child, Command, Stdio};
use windows_sys::{core::w, Win32::UI::Controls::EM_SETSEL};

const SWITCH: u32 = WM_APP + 11;
const BUSY: u32 = WM_APP + 12;
const ACTIVATE_PRIVATE: u32 = WM_APP + 13;
const CHILD: &str = "OPENCC_PRIVATE_SHORTCUT_EDITOR";
const LIMIT: Duration = Duration::from_secs(3);
const CHORD: [u16; 4] = [VK_CONTROL, VK_MENU, VK_SHIFT, b'D' as u16];

unsafe fn editor(protected: bool) {
    let caption: Vec<u16> = format!("OpenCC test {}\0", std::process::id()).encode_utf16().collect();
    let top = CreateWindowExW(
        WS_EX_TOOLWINDOW,
        w!("STATIC"),
        caption.as_ptr(),
        WS_POPUP | WS_CAPTION,
        60,
        60,
        320,
        135,
        null_mut(),
        null_mut(),
        null_mut(),
        std::ptr::null(),
    );
    assert!(!top.is_null());
    let fields = [1, 2].map(|index| {
        let style = if !protected { 0 } else if index == 1 { ES_PASSWORD } else { ES_READONLY };
        let h = CreateWindowExW(
            0,
            w!("EDIT"),
            w!("A B"),
            WS_CHILD | WS_VISIBLE | WS_BORDER | (ES_AUTOHSCROLL | style) as u32,
            12,
            12 + (index - 1) * 40,
            280,
            30,
            top,
            index as usize as _,
            null_mut(),
            std::ptr::null(),
        );
        assert!(!h.is_null());
        SendMessageW(h, EM_SETSEL, 1, 1);
        h
    });
    if protected {
        ShowWindow(top, SW_SHOWNOACTIVATE);
    } else {
        ShowWindow(top, SW_SHOW);
        SetForegroundWindow(top);
        SetFocus(fields[0]);
    }
    let deadline = Instant::now() + Duration::from_secs(15);
    let mut msg = MSG::default();
    while IsWindow(top) != 0 && Instant::now() < deadline {
        while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
            if msg.hwnd == top && msg.message == ACTIVATE_PRIVATE && GetForegroundWindow() == top {
                SetForegroundWindow(msg.wParam as HWND);
            } else if msg.hwnd == top && msg.message == SWITCH {
                SetFocus(fields[usize::from(msg.wParam != 1)]);
            } else if msg.hwnd == top && msg.message == BUSY {
                std::thread::sleep(Duration::from_millis(msg.wParam as u64));
            } else {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    DestroyWindow(top);
}

fn send_keys(keys: &[u16], up: bool) -> Vec<INPUT> {
    keys.iter()
        .map(|&key| INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: key,
                    dwFlags: if up { KEYEVENTF_KEYUP } else { 0 },
                    ..Default::default()
                },
            },
        })
        .collect()
}
fn inject(events: &[INPUT]) {
    let sent = unsafe {
        SendInput(
            events.len() as u32,
            events.as_ptr(),
            std::mem::size_of::<INPUT>() as i32,
        )
    };
    assert_eq!(sent as usize, events.len());
}
struct Fixture {
    child: Child,
    top: HWND,
    held: bool,
}
impl Fixture {
    fn own(&self, h: HWND) -> bool {
        let mut pid = 0;
        !h.is_null()
            && unsafe { GetWindowThreadProcessId(h, &mut pid) } != 0
            && pid == self.child.id()
    }
    fn field(&self, n: i32) -> HWND {
        assert!(self.own(self.top));
        let h = unsafe { GetDlgItem(self.top, n) };
        assert!(self.own(h));
        h
    }
    fn text(&self, n: i32) -> String {
        let mut buf = [0u16; 32];
        let size = message(
            self.field(n),
            WM_GETTEXT,
            buf.len(),
            buf.as_mut_ptr() as isize,
        )
        .unwrap();
        String::from_utf16(&buf[..size]).unwrap()
    }
    fn press(&mut self, keys: &[u16], hold: bool) {
        assert!(CHORD
            .iter()
            .chain(&[VK_ESCAPE, VK_LWIN, VK_RWIN])
            .all(|&k| unsafe { GetAsyncKeyState(k as i32) >= 0 }));
        assert_eq!(unsafe { GetForegroundWindow() }, self.top);
        assert_eq!(Target::focused().unwrap().edit, self.field(1) as isize);
        let mut events = send_keys(keys, false);
        if !hold {
            events.extend(send_keys(
                &keys.iter().copied().rev().collect::<Vec<_>>(),
                true,
            ));
        }
        self.held = hold;
        inject(&events);
    }
    fn release(&mut self) {
        if self.held {
            self.held = false;
            inject(&send_keys(&[CHORD[3], VK_SHIFT, VK_MENU, VK_CONTROL], true));
        }
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        self.release();
        if self.own(self.top) {
            unsafe {
                PostMessageW(self.top, WM_CLOSE, 0, 0);
            }
        }
        let deadline = Instant::now() + Duration::from_millis(500);
        while self.child.try_wait().ok().flatten().is_none() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
        }
        if self.child.try_wait().ok().flatten().is_none() {
            let _ = self.child.kill();
        }
        let _ = self.child.wait();
    }
}

// Exercise elapsed time without keyboard input, a visible window or microphone.
#[test]
fn deadline_keeps_final() {
    let hwnd = unsafe {
        CreateWindowExW(
            0,
            w!("EDIT"),
            w!("A B"),
            WS_POPUP,
            0,
            0,
            80,
            24,
            null_mut(),
            null_mut(),
            null_mut(),
            std::ptr::null(),
        )
    };
    assert!(!hwnd.is_null());
    let inspect = || Target::inspect(hwnd, hwnd);
    // The worker has been launched, but the device has not delivered audio.
    // A stop from the UI or the shortcut listener must win over a late ready.
    for record in [false, true] {
        let id = Uuid::new_v4();
        unsafe { SendMessageW(hwnd, EM_SETSEL, 1, 1); }
        let request = Request {
            id,
            target: inspect().unwrap(),
            began: Instant::now(),
            phase: Phase::Starting,
            stopping: false,
            cancelled: false,
            target_lost: Arc::new(AtomicBool::new(false)),
            hold_key: None,
            record,
        };
        assert!(REQUEST.lock().unwrap().replace(request).is_none());
        assert!(!mark_stopping(Uuid::new_v4()));
        assert_eq!(requested_recording(id), Some(record));
        assert!(mark_stopping(id));
        assert!(!first_audio(id));
        assert_eq!(finish(id, Some("late")), "cancelled");
        assert_eq!(finish(id, Some("stale")), "interrupted");
        println!("case=stop-before-first-audio record={record} ready=rejected delivery=cancelled");
    }
    for case in [
        "expired", "loading-release", "loading-timeout", "loading-escape",
        "late-release", "late-timeout", "late-focus", "released", "limit", "escape", "lost", "moved",
    ] {
        unsafe {
            SetWindowTextW(hwnd, w!("A B"));
            SendMessageW(hwnd, EM_SETSEL, 1, 1);
        }
        let id = Uuid::new_v4();
        let trigger = Instant::now();
        let mut take = Request {
            id,
            target: inspect().unwrap(),
            began: trigger,
            stopping: false,
            cancelled: false,
            target_lost: Arc::new(AtomicBool::new(false)),
            hold_key: None,
            record: case != "released",
            phase: Phase::Preparing,
        };
        let began = trigger + Duration::from_secs(15);
        if case == "expired" {
            let at = trigger + PREPARE_LIMIT;
            assert!(!take.start_worker(at));
            assert!(take.should_stop(at, false, false, false));
        } else if case.starts_with("loading-") || case.starts_with("late-") {
            assert!(take.start_worker(trigger + Duration::from_secs(8)));
            assert!(!take.start_worker(began));
            let at = if case.ends_with("timeout") { trigger + PREPARE_LIMIT } else { began };
            if case.starts_with("loading-") {
                assert!(take.should_stop(at, case == "loading-release", case == "loading-escape", false));
            }
            assert!(!take.accept_first_audio(at, case == "late-release", false, case == "late-focus"));
            assert!(!take.accept_first_audio(at + Duration::from_millis(20), false, false, false));
            assert_eq!(take.began, trigger);
            assert!(take.cancelled && take.stopping);
        } else {
            assert!(take.start_worker(trigger + Duration::from_secs(8)));
            assert!(take.accept_first_audio(began, false, false, false));
            assert!(!take.accept_first_audio(began + Duration::from_secs(1), false, false, false));
            assert_eq!(take.began, began);
            let at = began + CAPTURE_LIMIT;
            let before = at - Duration::from_millis(1);
            assert!(!take.should_stop(before, false, false, false));
            if case == "released" {
                assert!(take.should_stop(before, true, false, false));
            }
            assert_eq!(
                take.should_stop(at, false, false, false),
                case != "released"
            );
            assert!(!take.should_stop(
                at + Duration::from_secs(2),
                false,
                case == "escape",
                case == "lost"
            ));
            if case == "moved" {
                unsafe {
                    SendMessageW(hwnd, EM_SETSEL, 0, 0);
                }
            }
        }
        let mut pending = Some(take);
        let result = deliver(consume(&mut pending, id).unwrap(), Some("早安"), inspect);
        assert!(consume(&mut pending, id).is_none());
        let expected = match case {
            "expired" | "escape" => "cancelled",
            s if s.starts_with("loading-") || s.starts_with("late-") => "cancelled",
            "lost" => "interrupted",
            "moved" => "not-inserted",
            _ => "inserted",
        };
        assert_eq!(result, expected);
        let mut buf = [0u16; 16];
        let len = unsafe { GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
        let actual = String::from_utf16(&buf[..len as usize]).unwrap();
        assert_eq!(
            actual,
            if expected == "inserted" {
                "A早安 B"
            } else {
                "A B"
            }
        );
        println!("case={case} result={result} field={actual:?} duplicate=ignored");
    }
    unsafe {
        DestroyWindow(hwnd);
    }
}

fn private_editor(protected: bool) -> Fixture {
    let child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "live_dictation::shortcut_test::shortcut_to_caret",
            "--ignored",
        ])
        .env(CHILD, if protected { "protected" } else { "normal" })
        .creation_flags(0x08000000)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let mut f = Fixture {
        child,
        top: null_mut(),
        held: false,
    };
    let start = Instant::now();
    let name: Vec<u16> = format!("OpenCC test {}\0", f.child.id()).encode_utf16().collect();
    loop {
        let h = unsafe { FindWindowW(w!("STATIC"), name.as_ptr()) };
        if f.own(h) && unsafe { IsWindowVisible(h) != 0 }
            && (protected || Target::focused().is_some_and(|t| t.pid == f.child.id())) {
            f.top = h;
            return f;
        }
        assert!(
            start.elapsed() < LIMIT,
            "private editor could not acquire focus, no key sent"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

// Exercise the real listener with private thread messages, never inject a
// keystroke into a password field. The event sink has no path to audio.
#[test]
#[ignore = "requires two isolated windows on an idle Windows desktop"]
fn protected_fields_and_app_return() {
    let original = private_editor(false);
    let other = private_editor(true);
    let select = |from: &Fixture, to: &Fixture, field| unsafe {
        assert_eq!(GetForegroundWindow(), from.top);
        let dest = to.field(field);
        if from.top != to.top {
            assert_ne!(PostMessageW(from.top, ACTIVATE_PRIVATE, to.top as usize, 0), 0);
        }
        let until = Instant::now() + LIMIT;
        let mut requested = false;
        loop {
            let mut g = GUITHREADINFO {
                cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
                ..Default::default()
            };
            if GetForegroundWindow() == to.top {
                if !requested {
                    assert_ne!(PostMessageW(to.top, SWITCH, field as usize, 0), 0);
                    requested = true;
                }
                if GetGUIThreadInfo(0, &mut g) != 0 && g.hwndActive == to.top && g.hwndFocus == dest {
                    break;
                }
            }
            assert!(Instant::now() < until, "test focus handoff failed");
            std::thread::sleep(Duration::from_millis(5));
        }
    };
    let combo = Shortcut { key: CHORD[3] as u32, modifiers: 7, hold: false, record: false };
    let (tx, rx) = mpsc::channel();
    replace_shortcut(Some(combo), move |binding| {
        listen_keys(binding, |name, id| tx.send((name.to_owned(),id)).is_ok(), |_,_| {});
    }).unwrap();
    struct Release;
    impl Drop for Release {
        fn drop(&mut self) {
            REQUEST.lock().unwrap().take();
            let _ = replace_shortcut(None, |_| unreachable!());
        }
    }
    let _release = Release;
    let trigger = |window: &Fixture| {
        assert_eq!(unsafe { GetForegroundWindow() },window.top);
        let thread = LISTENER.lock().unwrap().as_ref().unwrap().thread;
        assert_ne!(unsafe { PostThreadMessageW(thread,WM_HOTKEY,KEY as usize,0) },0);
        rx.recv_timeout(LIMIT).unwrap()
    };
    let target = Target::focused().unwrap();
    assert_eq!(target.pid, original.child.id());
    let (event, id) = trigger(&original);
    assert_eq!(event,"start");
    assert_eq!(REQUEST.lock().unwrap().as_ref().unwrap().target,target);
    assert!(begin(id,false) && first_audio(id));
    assert_eq!(trigger(&original),("stopping".into(),id));
    // Go to an entirely different application while the final is pending,
    // then restore the original editor at the identical insertion point.
    select(&original,&other,1);
    select(&other,&original,1);
    assert_eq!(Target::focused(),Some(target));
    let lost = Arc::clone(&REQUEST.lock().unwrap().as_ref().unwrap().target_lost);
    let until=Instant::now()+LIMIT;
    while !lost.load(Ordering::Acquire) && Instant::now()<until {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(lost.load(Ordering::Acquire));
    drop(lost);
    assert_eq!(finish(id,Some("late")),"interrupted");
    assert_eq!(finish(id,Some("repeat")),"interrupted");
    assert_eq!(original.text(1),"A B");
    println!("distinct editor PIDs; original caret restored; pending final and duplicate rejected");
    for (index, flag) in [(1,ES_PASSWORD),(2,ES_READONLY)] {
        select(if index==1 { &original } else { &other },&other,index);
        assert_ne!(unsafe { GetWindowLongW(other.field(index),GWL_STYLE) } & flag,0);
        assert_eq!(trigger(&other),("unavailable".into(),Uuid::nil()));
        assert!(REQUEST.lock().unwrap().is_none());
        println!("protected field {index}: unavailable before session creation");
    }
}

#[test]
#[ignore = "requires an interactive, idle Windows desktop"]
fn shortcut_to_caret() {
    if let Ok(mode) = std::env::var(CHILD) {
        unsafe { editor(mode == "protected") };
        return;
    }
    let mut f = private_editor(false);
    let mut expected = "A B".to_string();
    for hold in [true, false] {
        let combo = Shortcut {
            key: CHORD[3] as u32,
            modifiers: 7,
            hold,
            record: false,
        };
        let (tx, rx) = mpsc::channel();
        let (ack, ready) = mpsc::channel();
        replace_shortcut(Some(combo), move |binding| {
            listen_keys(
                binding,
                |event, id| {
                    if tx.send((event.to_owned(), id)).is_err() {
                        return false;
                    }
                    // Force the start callback to precede the first key-up timer tick.
                    event != "start" || ready.recv_timeout(LIMIT).is_ok()
                },
                |id, active| {
                    let _ = tx.send((if active { "stop" } else { "abandon" }.to_owned(), id));
                },
            )
        })
        .unwrap();
        let cases: &[&str] = if hold {
            &["tap", "hold", "brief-stall", "persistent-stall"]
        } else {
            &["toggle", "cancel", "switch"]
        };
        for &name in cases {
            f.press(&CHORD, hold);
            let (event, id) = rx.recv_timeout(LIMIT).unwrap();
            assert_eq!(event, "start");
            assert_eq!(requested_recording(id), Some(false));
            if name == "tap" {
                f.release();
                assert!(!begin(id, false), "released hold started late");
            } else {
                assert!(begin(id, false));
                assert!(!first_audio(Uuid::new_v4()));
                assert!(first_audio(id));
            }
            ack.send(()).unwrap();
            match name {
                "hold" => f.release(),
                "brief-stall" | "persistent-stall" => {
                    // A transient read timeout must not discard an utterance.
                    // Two consecutive failures must not authorize insertion.
                    let ms = if name == "brief-stall" { 222 } else { 600 };
                    assert_ne!(unsafe { PostMessageW(f.top, BUSY, ms, 0) }, 0);
                    std::thread::sleep(Duration::from_millis(ms as u64 + 120));
                    f.release();
                }
                "toggle" => f.press(&CHORD, false),
                "cancel" => f.press(&[VK_ESCAPE], false),
                "switch" => assert_ne!(unsafe { PostMessageW(f.top, SWITCH, 0, 0) }, 0),
                _ => {}
            }
            let events = if name == "tap" {
                ["abandon", "cancel"]
            } else {
                ["stop", "stopping"]
            };
            for event in events {
                assert_eq!(rx.recv_timeout(LIMIT).unwrap(), (event.to_owned(), id));
            }
            let verdict = finish(id, Some("早安"));
            match name {
                "hold" | "brief-stall" | "toggle" => {
                    assert_eq!(verdict, "inserted");
                    expected.insert_str(1, "早安");
                }
                "cancel" => assert_eq!(verdict, "cancelled"),
                _ => assert_eq!(verdict, "interrupted"),
            }
            assert_eq!(finish(id, Some("X")), "interrupted");
            assert_eq!(f.text(1), expected);
            assert_eq!(f.text(2), "A B");
            println!("case={name} verdict={verdict} A={expected:?} B=unchanged stale=ignored");
        }
        replace_shortcut(None, |_| unreachable!()).unwrap();
        assert!(rx.try_recv().is_err());
    }
}
