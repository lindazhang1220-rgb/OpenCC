//! All coordinates are in screen pixels. No window titles, UI text or screenshots.
use super::*;

fn intersects(a: RECT, b: RECT) -> bool {
    a.right > b.left && a.left < b.right && a.bottom > b.top && a.top < b.bottom
}

fn inflate(mut r: RECT, horizontal: i32, vertical: i32) -> RECT {
    r.left = r.left.saturating_sub(horizontal);
    r.right = r.right.saturating_add(horizontal);
    r.top = r.top.saturating_sub(vertical);
    r.bottom = r.bottom.saturating_add(vertical);
    r
}

/// Protect a small editor as a whole (including its inline buttons). For a
/// full-height document only protect the current line and the IME margin.
fn protected_area(area: RECT, field: Option<RECT>, caret: Option<RECT>, dpi: i32) -> Option<RECT> {
    let px = |n| (n * dpi + 48) / 96;
    let valid = |r: &RECT| r.right > r.left && r.bottom > r.top && intersects(area, *r);
    let field = field.filter(valid);
    let compact = field.filter(|r| r.bottom.saturating_sub(r.top) <= (area.bottom - area.top) / 3);
    let caret = caret.filter(valid);
    let mut keep = compact.or(caret)?;
    if let Some(line) = caret {
        keep.top = keep.top.min(line.top);
        keep.bottom = keep.bottom.max(line.bottom);
        keep.left = keep.left.min(line.left);
        keep.right = keep.right.max(line.right);
        if let Some(editor) = field {
            keep.left = keep.left.min(editor.left);
            keep.right = keep.right.max(editor.right);
        }
    }
    // Make room for candidates without probing IME contents. Use the side
    // on which a typical candidate list fits; never claim to know its bounds.
    let reserve = px(128).min((area.bottom - area.top) / 5);
    if area.bottom.saturating_sub(keep.bottom) >= reserve {
        keep.bottom = keep.bottom.saturating_add(reserve);
    } else {
        keep.top = keep.top.saturating_sub(reserve);
    }
    Some(inflate(keep, px(56), px(12)))
}

pub(super) fn foreground_input(area: RECT, session: Option<uuid::Uuid>, dpi: i32) -> Option<RECT> {
    unsafe {
        let top = GetForegroundWindow();
        if top.is_null() || IsIconic(top) != 0 { return None; }
        let mut info = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..Default::default() };
        if GetGUIThreadInfo(0, &mut info) == 0 || info.hwndFocus.is_null()
            || GetAncestor(info.hwndFocus, GA_ROOT) != top { return None; }
        // Chromium exposes one window for the document. Use only the rectangle
        // already observed while validating this particular shortcut target.
        let web = session.and_then(|id| crate::live_dictation::caption_field(id, top as isize));
        let mut editor = RECT::default();
        let field = if let Some([left, top, right, bottom]) = web {
            Some(RECT { left, top, right, bottom })
        } else if info.hwndFocus != top && IsWindowVisible(info.hwndFocus) != 0
            && GetWindowRect(info.hwndFocus, &mut editor) != 0 {
            Some(editor)
        } else { None };
        let caret = if !info.hwndCaret.is_null() && GetAncestor(info.hwndCaret, GA_ROOT) == top
            && info.rcCaret.bottom > info.rcCaret.top {
            let r = info.rcCaret;
            let mut a = POINT { x: r.left, y: r.top };
            let mut b = POINT { x: r.right, y: r.bottom };
            if ClientToScreen(info.hwndCaret, &mut a) != 0 && ClientToScreen(info.hwndCaret, &mut b) != 0 {
                Some(RECT { left: a.x.min(b.x), top: a.y, right: b.x.max(a.x + 1), bottom: b.y })
            } else { None }
        } else { None };
        if GetForegroundWindow() != top || (caret.is_none() && web.is_none()) { return None; }
        protected_area(area, field, caret, dpi)
    }
}

impl Overlay {
    pub(super) fn avoid(&mut self, hwnd: HWND) {
        if self.locked || self.manual || self.ended || self.stopping || self.hover ||
            self.pressed.is_some() || self.drag.is_some() { return; }
        let monitor = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
        let Some(area) = work_area(monitor) else { return };
        if let Some(keep) = foreground_input(area, self.home.shortcut, self.dpi) {
            if self.move_clear(area, keep) {
                unsafe { self.position(hwnd); }
            }
        }
    }

    // Stay put until an overlap occurs. Never chase a moving pointer or
    // return to a previous edge merely because the obstruction went away.
    pub(super) fn move_clear(&mut self, area: RECT, keep: RECT) -> bool {
        let (w, h) = (self.width, self.height());
        let rect = |x, y| RECT { left: x, top: y, right: x + w, bottom: y + h };
        if self.manual || self.locked || !intersects(rect(self.x, self.y), keep) { return false; }
        let bottom = (area.bottom - h).max(area.top);
        let right = (area.right - w).max(area.left);
        let inset = self.px(18).min((bottom - area.top) / 2);
        for (x, y) in [
            (self.x, keep.top.saturating_sub(h).saturating_sub(inset)),
            (self.x, keep.bottom.saturating_add(inset)),
            (keep.left.saturating_sub(w).saturating_sub(inset), self.y),
            (keep.right.saturating_add(inset), self.y),
            (self.x, area.top + inset),
            (self.x, bottom - inset),
        ] {
            let x = x.clamp(area.left, right);
            let y = y.clamp(area.top, bottom);
            if !intersects(rect(x, y), keep) {
                self.x = x;
                self.y = y;
                return true;
            }
        }
        false
    }
}

#[test]
fn avoids_input_without_drifting() {
    let area = RECT { left: -1920, top: 0, right: 0, bottom: 1040 };
    let mut view = Overlay { x: -1320, y: 785, width: 720, font: 16, dpi: 144, ..Default::default() };
    let edit = RECT { left: -1780, top: 820, right: -100, bottom: 960 };
    let keep = protected_area(area, Some(edit), None, 144).unwrap();
    assert!(view.move_clear(area, keep));
    assert!(view.y + view.height() <= keep.top);
    let placed = (view.x, view.y);
    assert!(!view.move_clear(area, keep));
    assert_eq!(placed, (view.x, view.y));
    assert!(protected_area(area, Some(area), None, 144).is_none());
    let line = RECT { left: -1120, top: 25, right: -1118, bottom: 56 };
    let top = protected_area(area, Some(area), Some(line), 144).unwrap();
    view.y = 8;
    view.locked = true;
    assert!(!view.move_clear(area, top));
    view.locked = false;
    view.manual = true;
    assert!(!view.move_clear(area, top));
    view.manual = false;
    assert!(view.move_clear(area, top));
    assert!(view.y >= top.bottom && view.y + view.height() <= area.bottom);
}
