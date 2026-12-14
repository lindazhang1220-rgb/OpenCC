//! Chromium exposes a web edit as an accessibility element, not an EDIT HWND.
//! Never read the field value. Only carry identity and range lengths across
//! the automation thread, and never fall back to a blind paste.
use super::*;
use std::sync::OnceLock;
use windows::Win32::{
    System::{Com::*, Ole::*},
    UI::Accessibility::{
        CUIAutomation8, IUIAutomation2, IUIAutomationElement, IUIAutomationTextPattern,
        IUIAutomationTextRange, IUIAutomationValuePattern, TextPatternRangeEndpoint,
        TextPatternRangeEndpoint_End as End, TextPatternRangeEndpoint_Start as Start,
        TextUnit_Character, UIA_DocumentControlTypeId, UIA_EditControlTypeId,
        UIA_PaneControlTypeId, UIA_TextPatternId, UIA_ValuePatternId,
    },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Id {
    len: usize,
    values: [i32; 16],
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Field {
    document: Id,
    control: Id,
    pub(super) bounds: Option<[i32; 4]>,
}

// A layout change is not a different insertion target. Conversely, identical
// positions never authorize an insertion into a different accessibility node.
impl PartialEq for Field {
    fn eq(&self, other: &Self) -> bool {
        self.document == other.document && self.control == other.control
    }
}
impl Eq for Field {}

unsafe fn id(element: &IUIAutomationElement) -> Option<Id> {
    let array = element.GetRuntimeId().ok()?;
    if array.is_null() {
        return None;
    }
    let result = (|| {
        if SafeArrayGetDim(array) != 1
            || SafeArrayGetElemsize(array) != 4
            || SafeArrayGetLBound(array, 1).ok()? != 0
        {
            return None;
        }
        let len = SafeArrayGetUBound(array, 1).ok()?.checked_add(1)?;
        if !(1..=16).contains(&len) {
            return None;
        }
        let mut values = [0i32; 16];
        for i in 0..len {
            SafeArrayGetElement(array, &i, (&mut values[i as usize] as *mut i32).cast()).ok()?;
        }
        Some(Id {
            len: len as usize,
            values,
        })
    })();
    let _ = SafeArrayDestroy(array);
    result
}

// Chromium can move a range past the field and into the page. Find the
// exact distance from the field boundary, without reading any page text.
// Move only a cloned range, never the user's selection. A provider that
// cannot resolve an endpoint exactly is not a safe destination.
unsafe fn distance(
    all: &IUIAutomationTextRange,
    caret: &IUIAutomationTextRange,
    edge: TextPatternRangeEndpoint,
) -> Option<usize> {
    let direction = if edge == Start { 1i32 } else { -1 };
    let at = |range: &IUIAutomationTextRange| {
        range
            .CompareEndpoints(edge, caret, Start)
            .ok()
            .map(|n| n.signum() * direction)
    };
    match at(all)? {
        0 => return Some(0),
        1 => return None,
        _ => {}
    }
    let (mut low, mut high) = (1, 8192);
    let mut steps = 1;
    while low <= high {
        let trial = all.Clone().ok()?;
        let delta = direction * steps;
        let moved = trial
            .MoveEndpointByUnit(edge, TextUnit_Character, delta)
            .ok()?;
        match at(&trial)? {
            0 if moved == delta => return Some(steps as usize),
            -1 if moved == delta => low = steps + 1,
            _ => high = steps - 1,
        }
        steps = if high == 8192 {
            (steps * 2).min(high)
        } else {
            (low + high) / 2
        };
    }
    None
}

unsafe fn empty_selection(text: &IUIAutomationTextPattern) -> Option<IUIAutomationTextRange> {
    let selected = text.GetSelection().ok()?;
    if selected.Length().ok()? != 1 {
        return None;
    }
    let selection = selected.GetElement(0).ok()?;
    (selection.CompareEndpoints(Start, &selection, End).ok()? == 0).then_some(selection)
}

// TextRange endpoints may be represented by different accessibility nodes.
// Resolve each offset from the current field's own boundary. Only detached
// ranges are moved; the user's actual selection is never changed.
unsafe fn at_offset(
    extent: &IUIAutomationTextRange,
    caret: &IUIAutomationTextRange,
    edge: TextPatternRangeEndpoint,
    n: usize,
) -> Option<bool> {
    let check = extent.Clone().ok()?;
    let delta = if edge == Start { n as i32 } else { -(n as i32) };
    if delta != 0
        && check
            .MoveEndpointByUnit(edge, TextUnit_Character, delta)
            .ok()?
            != delta
    {
        return Some(false);
    }
    Some(check.CompareEndpoints(edge, caret, Start).ok()? == 0)
}

// Wait only on the original control, at the original caret, for the single
// outstanding character. A redirect, nonempty selection or other advancement
// terminates the utterance. Never send another input to poll for progress.
unsafe fn advancement(
    text: &IUIAutomationTextPattern,
    field: &IUIAutomationElement,
    before: Target,
) -> Option<(usize, usize)> {
    let deadline = Instant::now() + Duration::from_millis(220);
    let suffix = before.length.checked_sub(before.caret)?;
    let next = before.caret + 1;
    loop {
        if Instant::now() >= deadline
            || !field.CurrentHasKeyboardFocus().ok()?.as_bool()
            || GetForegroundWindow() as isize != before.window
        {
            return None;
        }
        let caret = empty_selection(text)?;
        let extent = text.DocumentRange().ok()?;
        // The accessibility provider may refresh the caret between the two
        // calls above. A mixed snapshot cannot confirm a write. Only a second
        // matching snapshot permits the next character to leave the process.
        if at_offset(&extent, &caret, Start, next)? {
            if at_offset(&extent, &caret, End, suffix)? {
                return Some((next, suffix));
            }
            if next == 1 && suffix == 1 && at_offset(&extent, &caret, End, 0)? {
                return Some((1, 0));
            }
        } else if !at_offset(&extent, &caret, Start, before.caret)? {
            // Recheck only the expected advance. Any other position cancels.
            let latest = empty_selection(text)?;
            if !at_offset(&text.DocumentRange().ok()?, &latest, Start, next)? {
                return None;
            }
        }
        std::thread::sleep(Duration::from_millis(2));
    }
}

unsafe fn inspect(
    ui: &IUIAutomation2,
    top: isize,
    pid: u32,
    after: Option<Target>,
) -> Option<(Field, usize, usize)> {
    // Chrome initially exposes only the pane while the provider starts.
    // Never retry a real field, a different process or a foreground change.
    let deadline = Instant::now() + Duration::from_millis(180);
    let field = loop {
        if GetForegroundWindow() as isize != top {
            return None;
        }
        let candidate = ui.GetFocusedElement().ok()?;
        if candidate.CurrentProcessId().ok()? as u32 != pid {
            return None;
        }
        let kind = candidate.CurrentControlType().ok()?;
        if kind == UIA_EditControlTypeId {
            break candidate;
        }
        if after.is_some()
            || kind != UIA_PaneControlTypeId
            || candidate.CurrentHasKeyboardFocus().ok()?.as_bool()
            || Instant::now() >= deadline
        {
            return None;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    if !field.CurrentHasKeyboardFocus().ok()?.as_bool()
        || !field.CurrentIsEnabled().ok()?.as_bool()
        || field.CurrentIsPassword().ok()?.as_bool()
        || field.CurrentIsOffscreen().ok()?.as_bool()
    {
        return None;
    }
    let value: IUIAutomationValuePattern = field.GetCurrentPatternAs(UIA_ValuePatternId).ok()?;
    if value.CurrentIsReadOnly().ok()?.as_bool() {
        return None;
    }

    // A browser's location bar is also an Edit. Require a web document ancestor.
    let walker = ui.RawViewWalker().ok()?;
    let mut node = field.clone();
    let mut document = None;
    for _ in 0..32 {
        node = walker.GetParentElement(&node).ok()?;
        if node.CurrentProcessId().ok()? as u32 != pid {
            return None;
        }
        if node.CurrentControlType().ok()? == UIA_DocumentControlTypeId {
            document = Some(id(&node)?);
            break;
        }
    }
    let identity = Field {
        document: document?,
        control: id(&field)?,
        bounds: if after.is_none() {
            field.CurrentBoundingRectangle().ok().map(|r| [r.left, r.top, r.right, r.bottom])
        } else { None },
    };
    let text: IUIAutomationTextPattern = field.GetCurrentPatternAs(UIA_TextPatternId).ok()?;
    let (left, right) = if let Some(before) = after {
        if Some(identity) != before.web {
            return None;
        }
        advancement(&text, &field, before)?
    } else {
        let selection = empty_selection(&text)?;
        let all = text.DocumentRange().ok()?;
        (
            distance(&all, &selection, Start)?,
            distance(&all, &selection, End)?,
        )
    };
    let latest = empty_selection(&text)?;
    let extent = text.DocumentRange().ok()?;
    if !at_offset(&extent, &latest, Start, left)? || !at_offset(&extent, &latest, End, right)? {
        return None;
    }
    if field.CurrentIsPassword().ok()?.as_bool()
        || !field.CurrentIsEnabled().ok()?.as_bool()
        || value.CurrentIsReadOnly().ok()?.as_bool()
        || !field.CurrentHasKeyboardFocus().ok()?.as_bool()
        || GetForegroundWindow() as isize != top
    {
        return None;
    }
    Some((identity, left, left + right))
}

// UI Automation must not run on the application's UI or keyboard message
// thread. Keep all COM objects on one MTA thread with a bounded request queue.
struct Query {
    window: isize,
    pid: u32,
    after: Option<Target>,
    reply: mpsc::SyncSender<Option<(Field, usize, usize)>>,
}
fn query(window: isize, pid: u32, after: Option<Target>) -> Option<(Field, usize, usize)> {
    static QUERIES: OnceLock<Option<mpsc::SyncSender<Query>>> = OnceLock::new();
    let tx = QUERIES
        .get_or_init(|| {
            let (tx, rx) = mpsc::sync_channel::<Query>(1);
            std::thread::Builder::new()
                .name("OpenCC web caret".into())
                .spawn(move || unsafe {
                    if CoInitializeEx(None, COINIT_MULTITHREADED).is_err() {
                        return;
                    }
                    if let Ok(ui) = CoCreateInstance::<_, IUIAutomation2>(
                        &CUIAutomation8,
                        None,
                        CLSCTX_INPROC_SERVER,
                    ) {
                        let _ = ui.SetConnectionTimeout(200);
                        let _ = ui.SetTransactionTimeout(200);
                        for message in rx {
                            let result = inspect(&ui, message.window, message.pid, message.after);
                            let _ = message.reply.send(result);
                        }
                    }
                    CoUninitialize();
                })
                .ok()?;
            Some(tx)
        })
        .as_ref()?;
    let (reply, receive) = mpsc::sync_channel(1);
    tx.try_send(Query {
        window,
        pid,
        after,
        reply,
    })
    .ok()?;
    receive.recv_timeout(Duration::from_millis(350)).ok()?
}

pub(super) fn focused(top: HWND, focus: HWND) -> Option<Target> {
    unsafe {
        let mut class = [0u16; 64];
        let n = GetClassNameW(top, class.as_mut_ptr(), class.len() as i32);
        if class[..n as usize]
            .iter()
            .copied()
            .ne("Chrome_WidgetWin_1".encode_utf16())
        {
            return None;
        }
        let mut pid = 0;
        let thread = GetWindowThreadProcessId(focus, &mut pid);
        if thread == 0 || pid == 0 || pid == std::process::id() {
            return None;
        }
        if !matches!(process_name(pid)?.as_str(), "chrome.exe" | "msedge.exe") {
            return None;
        }
        let (field, caret, length) = query(top as isize, pid, None)?;
        Some(Target {
            window: top as isize,
            edit: focus as isize,
            pid,
            thread,
            caret,
            length,
            web: Some(field),
        })
    }
}

// A page can move focus from its input handler before Windows finishes a
// queued sentence. Keep at most one Unicode grapheme in flight. A single
// session owns the final text and never retries a submitted character.
pub(super) fn insert(
    target: Target,
    line: &str,
    mut current: impl FnMut() -> Option<Target>,
    lost: &AtomicBool,
) -> Delivery {
    use unicode_segmentation::UnicodeSegmentation;
    if line.is_empty() || line.encode_utf16().count() > 8192 || line.chars().any(char::is_control) {
        return Delivery::Rejected;
    }
    let held = || unsafe {
        [VK_MENU, VK_SHIFT, VK_CONTROL, VK_LWIN, VK_RWIN]
            .iter()
            .any(|&k| GetAsyncKeyState(k as i32) < 0)
    };
    let deadline = Instant::now() + Duration::from_millis(300);
    while held() {
        if Instant::now() >= deadline || lost.load(Ordering::Acquire) {
            return Delivery::Rejected;
        }
        std::thread::sleep(Duration::from_millis(8));
    }
    if lost.load(Ordering::Acquire) || current() != Some(target) {
        return Delivery::Rejected;
    }
    let mut before = target;
    let mut result = Delivery::Rejected;
    let mut events = Vec::with_capacity(4);
    for ch in line.graphemes(true) {
        events.clear();
        for unit in ch.encode_utf16() {
            for flags in [KEYEVENTF_UNICODE, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP] {
                events.push(INPUT {
                    r#type: INPUT_KEYBOARD,
                    Anonymous: INPUT_0 {
                        ki: KEYBDINPUT {
                            wScan: unit,
                            dwFlags: flags,
                            ..Default::default()
                        },
                    },
                });
            }
        }
        unsafe {
            let mut info = GUITHREADINFO {
                cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
                ..Default::default()
            };
            if GetGUIThreadInfo(0, &mut info) == 0
                || info.hwndActive as isize != target.window
                || info.hwndFocus as isize != target.edit
                || held()
                || lost.load(Ordering::Acquire)
                || GetAsyncKeyState(VK_ESCAPE as i32) < 0
                || GetForegroundWindow() as isize != target.window
            {
                return result;
            }
            let count = SendInput(
                events.len() as u32,
                events.as_ptr(),
                std::mem::size_of::<INPUT>() as i32,
            ) as usize;
            if count == 0 {
                return result;
            }
            result = Delivery::Unconfirmed;
            if count != events.len() {
                return result;
            }
        }
        if lost.load(Ordering::Acquire) {
            return result;
        }
        let Some((_, caret, length)) = query(target.window, target.pid, Some(before)) else {
            return result;
        };
        before.caret = caret;
        before.length = length;
    }
    Delivery::Inserted
}

#[cfg(test)]
mod tests;
