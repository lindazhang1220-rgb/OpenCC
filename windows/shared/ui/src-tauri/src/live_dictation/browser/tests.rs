use super::*;
use std::process::{Command, Stdio};

// A fresh Chromium app window, no remote control port or shared profile. The HTML
// fixture checks the final values in its own context, not via a text/DOM read.
#[test]
#[ignore = "needs an interactive desktop and a private Chrome app window"]
fn web_field() {
    run_page(false);
}

#[test]
#[ignore = "needs an interactive desktop and a private browser app window"]
fn web_focus_change() {
    run_page(true);
}

fn run_page(dynamic: bool) {
    let root = std::env::temp_dir().join(format!("OpenCC-Web-{}", Uuid::new_v4()));
    std::fs::create_dir(&root).unwrap();
    let file = root.join("field.html");
    let page = r#"<!doctype html><meta charset="UTF-8"><title>OpenCC Init</title>
    <p>OpenCC Live</p>
    <input id="a" autofocus value="A B"><input id="b" value="A B">
    <input type="password" id="pw"><input readonly id="ro" value="A B"><textarea id="message"></textarea>
    <script>
    const a=document.getElementById('a'), b=document.getElementById('b');
    let sent=0;document.onkeydown=e=>{if(e.key==='Enter')sent++};
    function move(id,title,end=1) {
      const el=document.getElementById(id);el.focus();el.setSelectionRange(1,end);document.title='OpenCC '+title;
    }
    window.addEventListener('load',()=>{
      setTimeout(()=>move('a','Original'),350);
      const dynamic=false;
      if(dynamic){
        const message=document.getElementById('message');
        // The page itself redirects focus after receiving *one* character.
        // Only the page knows the original values. Do not inspect DOM via IPC.
        a.addEventListener('input',()=>{
          move('b','Redirected');
          setTimeout(()=>{
            document.title='OpenCC '+(a.value==='A早 B' && b.value==='A B' && !sent?'Protected':'Spill');
          },250);
          setTimeout(()=>move('message','Long'),1050);
        },{once:true});
        message.addEventListener('input',()=>{
          if(message.value.length>=12){
            setTimeout(()=>{document.title='OpenCC '+(message.value==='今天阳光很好，下午一点见。' && b.value==='A B' && !sent?'OK':'Failed')},160);
          }
        });
        return;
      }
      setTimeout(()=>move('b','Other'),3200);
      setTimeout(()=>move('a','Selection',2),4100);
      setTimeout(()=>move('pw','Password'),4800);
      setTimeout(()=>move('ro','ReadOnly'),5500);
      setTimeout(()=>move('a','Cancel'),6200);
      setTimeout(()=>move('a','Insert'),7100);
      setTimeout(()=>move('message','Empty'),8300);
      setTimeout(()=>{document.title='OpenCC '+(a.value==='A早安 B'&&b.value==='A B'&&document.getElementById('message').value==='你好'&&!sent?'OK':'Failed')},9700);
    });
    </script>"#;
    std::fs::write(
        &file,
        page.replace(
            "const dynamic=false",
            if dynamic {
                "const dynamic=true"
            } else {
                "const dynamic=false"
            },
        ),
    )
    .unwrap();
    let edge = std::env::var_os("OPENCC_TEST_EDGE").is_some();
    let exe = if edge {
        std::path::PathBuf::from(std::env::var_os("ProgramFiles(x86)").unwrap())
            .join(r"Microsoft\Edge\Application\msedge.exe")
    } else {
        std::path::PathBuf::from(std::env::var_os("ProgramFiles").unwrap())
            .join(r"Google\Chrome\Application\chrome.exe")
    };
    println!("private browser {}", if edge { "Edge" } else { "Chrome" });
    let mut child = Command::new(exe)
        .arg(format!(
            "--user-data-dir={}",
            root.join("profile").display()
        ))
        .args([
            "--no-first-run",
            "--no-default-browser-check",
            "--disable-background-networking",
            "--disable-default-apps",
            "--window-size=610,390",
        ])
        .arg(format!(
            "--app={}",
            url::Url::from_file_path(&file).unwrap()
        ))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let pid = child.id();
    let ours = || unsafe {
        let h = GetForegroundWindow();
        let mut owner = 0;
        if h.is_null() || GetWindowThreadProcessId(h, &mut owner) == 0 || owner != pid {
            return None;
        }
        let mut title = [0u16; 96];
        let n = GetWindowTextW(h, title.as_mut_ptr(), 96);
        let title = String::from_utf16_lossy(&title[..n as usize]);
        title.starts_with("OpenCC ").then_some((h, title))
    };
    let mut handle = null_mut();
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let wait = |label: &str| {
            let start = Instant::now();
            loop {
                unsafe {
                    let mut msg = MSG::default();
                    while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                        DispatchMessageW(&msg);
                    }
                }
                if let Some((hwnd, title)) = ours() {
                    assert!(
                        !title.starts_with("OpenCC Spill"),
                        "input crossed field boundary"
                    );
                    assert!(
                        !title.starts_with("OpenCC Failed"),
                        "page did not receive the expected text"
                    );
                    if title.starts_with(&format!("OpenCC {label}")) {
                        return hwnd;
                    }
                }
                assert!(
                    start.elapsed() < Duration::from_secs(5),
                    "private window not ready for {label}"
                );
                std::thread::sleep(Duration::from_millis(20));
            }
        };
        handle = wait("Original");
        let current = || {
            let (h, _) = ours()?;
            if h != handle {
                return None;
            }
            Target::focused()
                .filter(|t| t.pid == pid && t.window == handle as isize && t.web.is_some())
        };
        let deliver = |target: Target, text: &str| {
            assert_eq!(current(), Some(target));
            let watch = EditWatch::arm(target).unwrap();
            let id = Uuid::new_v4();
            *REQUEST.lock().unwrap() = Some(Request {
                id,
                target,
                began: Instant::now(),
                phase: Phase::Preparing,
                cancelled: false,
                hold_key: None,
                target_lost: Arc::clone(&watch.lost),
                record: false,
                stopping: false,
            });
            assert!(begin(id, false));
            assert!(first_audio(id));
            assert!(!mark_stopping(id));
            assert_eq!(current(), Some(target));
            let start = Instant::now();
            // Pump the observer thread as production does while the worker
            // finishes. A synchronous test can otherwise miss focus events.
            let result = std::thread::scope(|scope| {
                let job = scope.spawn(move || finish(id, Some(text)));
                while !job.is_finished() {
                    unsafe {
                        let mut msg = MSG::default();
                        while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                            DispatchMessageW(&msg);
                        }
                    }
                    std::thread::sleep(Duration::from_millis(1));
                }
                job.join().unwrap()
            });
            println!(
                "{} characters, dispatch {} ms",
                text.chars().count(),
                start.elapsed().as_millis()
            );
            println!(
                "UIA range {:?} -> {:?}, result {result}",
                (target.caret, target.length),
                current().map(|x| (x.caret, x.length))
            );
            assert_eq!(finish(id, Some(text)), "interrupted");
            result
        };
        let t = current().expect("first user action must obtain a web caret");
        assert_eq!((t.caret, t.length), (1, 3));
        if dynamic {
            let verdict = deliver(t, "早安，今天见。");
            wait("Protected");
            assert_eq!(verdict, "delivery-unconfirmed");
            println!(
                "redirect: only the first character in the original field; none in the destination"
            );
            wait("Long");
            let empty = current().expect("fresh textarea");
            assert_eq!(deliver(empty, "今天阳光很好，下午一点见。"), "inserted");
            wait("OK");
            println!(
                "full sentence in original textarea exactly once, second field intact, no Enter"
            );
            return;
        }
        println!("editable field: range 1/3 in private browser");
        let watch = EditWatch::arm(t).unwrap();
        wait("Other");
        let other = current().expect("other field");
        assert_ne!(other.web, t.web);
        assert_eq!(t.insert("X", current, &watch.lost), Delivery::Rejected);
        println!("same window, same length and caret, different field rejected");
        wait("Selection");
        assert!(current().is_none());
        wait("Password");
        assert!(current().is_none());
        wait("ReadOnly");
        assert!(current().is_none());
        wait("Cancel");
        assert!(
            watch.lost.load(Ordering::Acquire),
            "detour must invalidate original session"
        );
        assert_eq!(t.insert("X", current, &watch.lost), Delivery::Rejected);
        drop(watch);
        let cancelled = current().unwrap();
        assert_eq!(
            cancelled.insert("X", current, &AtomicBool::new(true)),
            Delivery::Rejected
        );
        println!("selection, password, read-only, return after detour and cancellation rejected");
        wait("Insert");
        let final_target = current().unwrap();
        assert_eq!(deliver(final_target, "早安"), "inserted");
        println!("original input, one successful finish and stale finish rejected");
        wait("Empty");
        let empty = current().expect("empty textarea");
        assert_eq!(empty.caret, 0);
        // The provider may expose the empty textarea's layout break.
        assert!(empty.length <= 1);
        assert_eq!(deliver(empty, "你好"), "inserted");
        println!("empty textarea, one successful finish and stale finish rejected");
        wait("OK");
        println!("page confirmed original prefix and suffix, one insertion, untouched second field, no Enter");
    }));
    if !handle.is_null() {
        unsafe {
            let mut owner = 0;
            if GetWindowThreadProcessId(handle, &mut owner) != 0 && owner == pid {
                PostMessageW(handle, WM_CLOSE, 0, 0);
            }
        }
    }
    for _ in 0..30 {
        if child.try_wait().unwrap().is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(60));
    }
    if child.try_wait().unwrap().is_none() {
        let _ = child.kill();
        let _ = child.wait();
    }
    if child.try_wait().unwrap().is_some() && root.parent() == Some(std::env::temp_dir().as_path())
    {
        let _ = std::fs::remove_dir_all(&root);
    }
    if let Err(error) = outcome {
        std::panic::resume_unwind(error);
    }
}
