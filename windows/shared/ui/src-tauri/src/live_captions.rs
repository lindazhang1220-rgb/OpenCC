//! Win32 caption surface. Only the recording owner can feed this window;
//! the thread owns its HWND and never takes focus from the source app.
use std::{
    ptr::null_mut,
    sync::{mpsc, Arc},
};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
        Graphics::Gdi::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{HiDpi::GetDpiForWindow, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
};

mod avoidance;
mod placement;
use placement::{Home, Layout};

const WAKE: u32 = WM_APP + 53;
const LOST_SCREEN: u32 = WM_APP + 54;
const CLOSE: u32 = WM_APP + 55;
const CLEAR: usize = 1;
const ONSET_END: usize = 3;
pub(crate) const STOP_ACK: std::time::Duration = std::time::Duration::from_secs(10);
const RELOCATE: usize = 2;
const KEY: u32 = 0x00030201;
// Interaction and dimensions follow Chromium Live Caption's CaptionBubble.
// https://github.com/chromium/chromium/blob/main/components/live_caption/views/format_constants.h
// All sizes below are DIPs. The host adds click-through and recording controls.
const DEFAULT_WIDTH: i32 = 536;
const DEFAULT_FONT: i32 = 16;
const SIDE: i32 = 18;
const RADIUS: i32 = 4;
const BAR: i32 = 32;
const FOOTER: i32 = 28;
const BUTTON: i32 = 34;
const HEADER_ACTIONS: [&str; 5] = ["lock", "flip", "contrast", "larger", "smaller"];
const BACKGROUND_ALPHA: u8 = 204;
const CLASS: *const u16 = w!("OpenCC.Live.PlaybackCaptions");

#[derive(serde::Deserialize)]
pub struct CaptionLabels {
    pub(crate) source: String,
    #[serde(default)]
    pub(crate) stop: Option<String>,
    #[serde(default)]
    pub(crate) stopping: Option<String>,
    #[serde(default)]
    pub(crate) finalizing: Option<String>,
    pub(crate) preparing: String,
    pub(crate) waiting: String,
    #[serde(default)]
    pub(crate) recognizing: Option<String>,
    #[serde(default)]
    pub(crate) meeting: Option<String>,
    #[serde(default)]
    pub(crate) layout: Option<String>,
    #[serde(default)]
    pub(crate) feedback: Option<crate::streaming_profile::dictation_setup::DictationFeedback>,
}

include!("../../../../../integrations/streaming/caption_text.rs");

enum Message {
    Preparing(String),
    Waiting(bool),
    Stopping,
    InputClosed,
    Recording(String),
    Text(CaptionText),
    Action(String),
    End(Option<(&'static str, bool)>),
    RetireTail(mpsc::SyncSender<()>),
    Dispose,
    #[cfg(test)]
    Observe(mpsc::SyncSender<(bool, bool, bool, bool)>),
    #[cfg(test)]
    VisibleLine(mpsc::SyncSender<String>),
    #[cfg(test)]
    StopState(mpsc::SyncSender<(bool, bool, String)>),
}

#[derive(Clone)]
pub(crate) struct Captions(Arc<Mailbox>);
struct Mailbox {
    hwnd: isize,
    owner: isize,
    sender: mpsc::Sender<Message>,
}
// The completed caption normally stays readable for 2.8 seconds. Keep a
// route to just that tail after the worker has released its last handle.
static FINISHED: std::sync::Mutex<Option<Arc<Mailbox>>> = std::sync::Mutex::new(None);

pub(crate) fn tail_visible(owner: isize) -> bool {
    FINISHED.lock().unwrap_or_else(|e| e.into_inner()).as_ref()
        .is_some_and(|mail| mail.owner == owner && unsafe { IsWindowVisible(mail.hwnd as HWND) != 0 })
}

fn retire_previous_tail(owner: isize) {
    let old = FINISHED.lock().unwrap_or_else(|e| e.into_inner())
        .take_if(|mail| mail.owner == owner);
    if let Some(mail) = old {
        let (done, closed) = mpsc::sync_channel(1);
        if mail.post(Message::RetireTail(done)) {
            // Never let a stalled, already finished panel block new input.
            let _ = closed.recv_timeout(std::time::Duration::from_millis(100));
        }
    }
}
impl Mailbox {
    fn post(&self, message: Message) -> bool {
        self.sender.send(message).is_ok()
            && unsafe { PostMessageW(self.hwnd as HWND, WAKE, 0, 0) != 0 }
    }
}
impl Drop for Mailbox {
    fn drop(&mut self) {
        self.post(Message::Dispose);
    }
}
impl Captions {
    pub fn open(
        labels: CaptionLabels,
        owner: isize,
        directory: Option<std::path::PathBuf>,
        shortcut: Option<uuid::Uuid>,
        stop: impl Fn() + Send + 'static,
    ) -> Result<Self, String> {
        Self::open_with_lock(labels, owner, directory, shortcut, move || { stop(); true }, |_| {})
    }

    pub fn open_with_lock(
        labels: CaptionLabels, owner: isize, directory: Option<std::path::PathBuf>,
        shortcut: Option<uuid::Uuid>, stop: impl Fn() -> bool + Send + 'static,
        on_lock: impl Fn(bool) + Send + 'static,
    ) -> Result<Self, String> {
        if let Some(feedback) = &labels.feedback { feedback.validate()?; }
        if labels.stop.iter().chain(labels.stopping.iter()).chain(labels.finalizing.iter()).chain(labels.recognizing.iter()).any(|v| v.trim().is_empty() || v.len() > 256 || v.contains('\0')) {
            return Err("live_overlay_unavailable".into());
        }
        if [&labels.source, &labels.preparing, &labels.waiting]
            .iter()
            .any(|v| v.trim().is_empty() || v.len() > 4096 || v.contains('\0'))
        {
            return Err("live_overlay_unavailable".into());
        }
        if labels.meeting.as_ref().is_some_and(|s| s.trim().is_empty() || s.len() > 256 || s.contains('\0')) {
            return Err("live_overlay_unavailable".into());
        }
        let (sender, queue) = mpsc::channel();
        let (init, handle) = mpsc::sync_channel(1);
        std::thread::Builder::new()
            .name("OpenCC captions".into())
            .spawn(move || unsafe {
                let directory = directory.map(|base| {
                    if shortcut.is_some() { base.join("dictation") }
                    else if labels.layout.as_deref() == Some("meeting") { base.join("meeting") }
                    else { base } // Retain the existing per-monitor video layout.
                });
                run(queue, init, labels, Home { owner, directory, shortcut }, stop, on_lock);
            })
            .map_err(|_| "live_overlay_unavailable")?;
        let hwnd = handle.recv().map_err(|_| "live_overlay_unavailable")?;
        Ok(Self(Arc::new(Mailbox { hwnd, owner, sender })))
    }
    pub fn preparing(&self, text: String) -> bool {
        !text.is_empty() && text.len() <= 1024 && !text.chars().any(char::is_control)
            && self.0.post(Message::Preparing(text))
    }
    pub fn waiting(&self, onset: bool) {
        self.0.post(Message::Waiting(onset));
    }
    pub fn stopping(&self) {
        self.0.post(Message::Stopping);
    }
    pub fn input_closed(&self) {
        self.0.post(Message::InputClosed);
    }
    pub fn recorded(&self, frames: u64, rate: u64) {
        if let Some(clock) = capture_clock(frames, rate) {
            self.0.post(Message::Recording(clock));
        }
    }
    pub fn update(&self, committed: &str, tail: &str) {
        self.0.post(Message::Text(CaptionText::new(committed, tail)));
    }
    pub fn finish(&self) {
        self.end(None);
    }
    pub(crate) fn finish_dictation(&self, outcome: &'static str, no_speech: bool) {
        if matches!(outcome, "inserted" | "cancelled") {
            self.0.post(Message::Dispose);
        } else {
            self.end(Some((outcome, no_speech)));
        }
    }
    fn end(&self, delivery: Option<(&'static str, bool)>) {
        let mut previous = FINISHED.lock().unwrap_or_else(|e| e.into_inner());
        if self.0.post(Message::End(delivery)) {
            *previous = Some(self.0.clone());
        }
    }
    pub fn action(&self, action: &str) -> bool {
        matches!(
            action,
            "restore" | "lock" | "flip" | "larger" | "smaller" | "contrast" | "expand"
        ) && self.0.post(Message::Action(action.to_owned()))
    }
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,
            WM_ERASEBKGND => 1,
            // The owner disposes the panel after stopping. A shell close
            // request must never hide it or silently terminate a recording.
            WM_CLOSE => 0,
            WM_SETTINGCHANGE if wp == SPI_SETWORKAREA as usize => {
                PostMessageW(hwnd, LOST_SCREEN, 0, 0);
                0
            }
            WM_DISPLAYCHANGE | WM_DPICHANGED => {
                PostMessageW(hwnd, LOST_SCREEN, 0, 0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}

#[derive(Default)]
struct Overlay {
    home: Home,
    controls: HWND,
    manual: bool,
    max_height: i32,
    width: i32,
    font: i32,
    dpi: i32,
    x: i32,
    y: i32,
    source: String,
    stop_label: String,
    stop_width: i32,
    recording_header: Option<String>,
    // Presentation-only state. Never put a localized status in the transcript.
    status: String,
    idle: bool,
    line: String,
    hover: bool,
    over: Option<&'static str>,
    pressed: Option<&'static str>,
    locked: bool,
    ended: bool,
    stopping: bool,
    stop_since: Option<std::time::Instant>,
    stopping_label: String,
    opaque: bool,
    expanded: bool,
    drag: Option<(POINT, RECT, i32)>,
}

// A layered window with WS_EX_TRANSPARENT is the only caption surface
// above the text. The owned input window has a hole over that text: even
// clicks into another process go to the app, without hooks or forwarding.
unsafe fn place_controls(view: &Overlay, hwnd: HWND) {
    unsafe {
        let h = view.controls;
        if h.is_null() { return; }
        if view.ended || view.stopping {
            ShowWindow(h, SW_HIDE);
            return;
        }
        let (w, height) = (view.width, view.height());
        // Locking protects the position. Only the two persistent actions
        // receive clicks while locked, including when the pointer is outside.
        let region = if view.locked {
            CreateRectRgn(view.stop_left() - view.px(BUTTON), 0, w - view.px(8), view.px(BAR))
        } else {
            CreateRectRgn(0, 0, w, height)
        };
        let valid = !region.is_null() && (view.locked || {
            let body = CreateRectRgn(view.px(8), view.px(BAR), w - view.px(8), height - view.px(FOOTER));
            let ok = !body.is_null() && CombineRgn(region, region, body, RGN_DIFF) != 0;
            if !body.is_null() { DeleteObject(body); }
            ok
        });
        if !valid || SetWindowRgn(h, region, 0) == 0 {
            if !region.is_null() { DeleteObject(region); }
            ShowWindow(h, SW_HIDE);
            return;
        }
        // SetWindowRgn owns region on success. Never show a control over
        // an invisible caption or make the control itself the focus owner.
        let show = if IsWindowVisible(hwnd) != 0 { SWP_SHOWWINDOW } else { 0 };
        SetWindowPos(h, HWND_TOPMOST, view.x, view.y, w, height,
            SWP_NOACTIVATE | SWP_NOOWNERZORDER | show);
    }
}

fn work_area(monitor: HMONITOR) -> Option<RECT> {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    (unsafe { GetMonitorInfoW(monitor, &mut info) } != 0).then_some(info.rcWork)
}
fn cursor() -> POINT {
    let mut point = POINT::default();
    unsafe {
        GetCursorPos(&mut point);
    }
    point
}
impl Overlay {
    fn px(&self, n: i32) -> i32 {
        (n * self.dpi + 48) / 96
    }
    fn displayed(&self) -> &str {
        if self.idle || self.line.is_empty() {
            &self.status
        } else {
            &self.line
        }
    }
    fn lines(&self) -> i32 {
        if self.expanded {
            8
        } else {
            2
        }
    }
    fn height(&self) -> i32 {
        let h = self.px(BAR + FOOTER + (self.font * 3 / 2) * self.lines());
        if self.max_height > 0 {
            h.min(self.max_height)
        } else {
            h
        }
    }
    unsafe fn begin_stop(&mut self, hwnd: HWND) {
        if self.ended || self.stopping { return; }
        self.stopping = true;
        self.status.clear();
        self.stop_since = Some(std::time::Instant::now());
        self.pressed = None;
        self.over = None;
        self.hover = false;
        self.drag = None;
        unsafe {
            if GetCapture() == self.controls { ReleaseCapture(); }
            ShowWindow(self.controls, SW_HIDE);
            InvalidateRect(hwnd, null_mut(), 0);
        }
    }
    fn toolbar(&self) -> bool {
        self.hover && !self.locked && !self.ended && !self.stopping
    }
    fn header_count(&self) -> usize {
        if !self.toolbar() { return 1; }
        // A narrow panel still reserves space for the clock and the
        // two primary actions. Secondary actions remain in the main window.
        let room = self.stop_left() - self.px(104);
        let slots = room / self.px(BUTTON).max(1);
        if slots >= 5 { 5 } else { slots.clamp(1, 3) as usize }
    }
    fn stop_left(&self) -> i32 {
        (self.width - self.px(8) - self.stop_width).max(0)
    }
    unsafe fn measure_stop(&mut self, hwnd: HWND) {
        let dc = unsafe { GetDC(hwnd) };
        let mut measured = RECT::default();
        if !dc.is_null() {
            unsafe {
                let font = ui_font(self.px(13), 600);
                let prior = SelectObject(dc, font);
                draw(dc, &self.stop_label, &mut measured, DT_SINGLELINE | DT_CALCRECT);
                SelectObject(dc, prior);
                DeleteObject(font);
                ReleaseDC(hwnd, dc);
            }
        }
        self.stop_width = (measured.right - measured.left + self.px(42))
            .max(self.px(84)).min((self.width - self.px(128)).max(self.px(50)));
    }
    fn fit(&mut self, area: RECT) {
        let w = (area.right - area.left).max(1);
        self.max_height = (area.bottom - area.top).max(1);
        self.width = self.width.clamp(self.px(340).min(w), w);
        self.x = self
            .x
            .clamp(area.left, (area.right - self.width).max(area.left));
        self.y = self
            .y
            .clamp(area.top, (area.bottom - self.height()).max(area.top));
    }

    unsafe fn place(&mut self, hwnd: HWND, reset: bool) {
        unsafe {
            let opening = self.width == 0;
            let monitor = if opening && self.home.shortcut.is_some() {
                let active = MonitorFromWindow(GetForegroundWindow(), MONITOR_DEFAULTTONULL);
                if active.is_null() { self.home.monitor() } else { active }
            } else if reset || opening {
                self.home.monitor()
            } else {
                MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST)
            };
            let Some(area) = work_area(monitor) else {
                return;
            };
            let w = (area.right - area.left).max(1);
            let h = (area.bottom - area.top).max(1);
            let mut dx = 0;
            let mut dy = 0;
            let dpi = if windows_sys::Win32::UI::HiDpi::GetDpiForMonitor(
                monitor,
                windows_sys::Win32::UI::HiDpi::MDT_EFFECTIVE_DPI,
                &mut dx,
                &mut dy,
            ) == 0
            {
                dx
            } else {
                GetDpiForWindow(hwnd)
            }
            .clamp(96, 960) as i32;
            let previous = self.dpi.max(96);
            self.dpi = dpi;
            self.max_height = h;
            if opening || reset {
                let width = if self.home.shortcut.is_some() { 420 } else { DEFAULT_WIDTH };
                self.width = self.px(width).min((w - self.px(40)).max(1));
                self.x = area.left + (w - self.width) / 2;
                self.y = area.bottom - (h / 10).max(self.px(20)) - self.height();
                // Find is an explicit return to a safe position. Only an
                // ordinary opening may pick up a previous custom placement.
                if opening {
                    if let Some(layout) = self.home.preferences(monitor).and_then(Layout::load) {
                        layout.apply(self, area);
                    }
                }
            } else if previous != dpi {
                self.width = self.width * dpi / previous;
            }
            self.fit(area);
            if !self.manual && !self.locked {
                if let Some(keep) = avoidance::foreground_input(area, self.home.shortcut, self.dpi) {
                    self.move_clear(area, keep);
                }
            }
            self.position(hwnd);
        }
    }

    fn remember(&self, hwnd: HWND) {
        let screen = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONULL) };
        if let (Some(area), Some(path)) = (work_area(screen), self.home.preferences(screen)) {
            // This nonessential preference must never stop audio or subtitles.
            let _ = Layout::from_view(self, area).save(path);
        }
    }

    // The painted panel is click-through. Its separate input window must
    // follow the whole panel, even after the shell moves just one HWND.
    fn reachable(&self, hwnd: HWND) -> bool {
        unsafe {
            if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 { return false; }
            let mut panel = RECT::default();
            let Some(area) = work_area(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONULL)) else {
                return false;
            };
            if GetWindowRect(hwnd, &mut panel) == 0 || panel.left < area.left ||
                panel.top < area.top || panel.right > area.right || panel.bottom > area.bottom {
                return false;
            }
            if self.stopping || self.ended { return true; }
            let mut input = RECT::default();
            IsWindowVisible(self.controls) != 0 && IsIconic(self.controls) == 0 &&
                GetWindowRect(self.controls, &mut input) != 0 &&
                input.left == panel.left && input.top == panel.top &&
                input.right == panel.right && input.bottom == panel.bottom
        }
    }
    unsafe fn position(&mut self, hwnd: HWND) {
        unsafe {
            SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                self.x,
                self.y,
                self.width,
                self.height(),
                SWP_NOACTIVATE | SWP_NOOWNERZORDER,
            );
            self.measure_stop(hwnd);
            place_controls(self, hwnd);
            InvalidateRect(hwnd, null_mut(), 0);
        }
    }
    unsafe fn action(&mut self, hwnd: HWND, action: &str) {
        unsafe {
            let bottom = self.y + self.height();
            let area = work_area(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST));
            let near_top = area.is_some_and(|r| self.y - r.top < r.bottom - bottom);
            match action {
                "lock" => {
                    self.locked = !self.locked;
                    self.hover = false;
                    self.pressed = None;
                    self.over = None;
                    place_controls(self, hwnd);
                    InvalidateRect(hwnd, null_mut(), 0);
                    return;
                }
                _ if self.locked && action != "restore" => return,
                "flip" => {
                    // Move on the current monitor without recentering, resizing
                    // or changing the user's style. Do not follow the pointer.
                    let Some(area) = area else { return };
                    let free = (area.bottom - area.top - self.height()).max(0);
                    let margin = ((area.bottom - area.top) / 10).max(self.px(20)).min(free / 4);
                    self.y = if near_top { area.bottom - margin - self.height() } else { area.top + margin };
                    self.manual = true;
                    self.hover = false;
                    self.over = None;
                    self.fit(area);
                    self.position(hwnd);
                    self.remember(hwnd);
                    return;
                }
                "open" | "restore" => {
                    self.locked = false;
                    self.hover = false;
                    self.over = None;
                    if action == "restore" { self.manual = false; }
                }
                "larger" => self.font = (self.font + 2).min(40),
                "smaller" => self.font = (self.font - 2).max(12),
                "expand" => self.expanded = !self.expanded,
                "contrast" => self.opaque = !self.opaque,
                _ => return,
            }
            // Grow toward the center, keeping the nearer reading edge fixed.
            if !near_top { self.y = bottom - self.height(); }
            SetLayeredWindowAttributes(
                hwnd,
                KEY,
                if self.opaque { 255 } else { BACKGROUND_ALPHA },
                LWA_COLORKEY | LWA_ALPHA,
            );
            self.place(hwnd, action == "restore");
            if !matches!(action, "open" | "lock") {
                self.remember(hwnd);
            }
        }
    }
    fn button(&self, p: POINT) -> Option<&'static str> {
        if self.ended || self.stopping || p.x < 0 || p.y < 0 || p.x >= self.width || p.y >= self.height() {
            return None;
        }
        if p.y < self.px(BAR) {
            if p.x >= self.width - self.px(8) { return None; }
            if p.x >= self.stop_left() { return Some("stop"); }
            let slot = ((self.stop_left() - 1 - p.x) / self.px(BUTTON)) as usize;
            return (slot < self.header_count()).then(|| HEADER_ACTIONS[slot]);
        }
        if self.toolbar() && p.y >= self.height() - self.px(FOOTER) && (p.x - self.width / 2).abs() < self.px(24) {
            return Some("expand");
        }
        None
    }

    unsafe fn highlight(&self, dc: HDC, action: &str, x: i32, y: i32) {
        if self.over != Some(action) {
            return;
        }
        unsafe {
            let fill = CreateSolidBrush(if self.pressed == Some(action) {
                0x65605F
            } else {
                0x494542
            });
            let old = SelectObject(dc, fill);
            let pen = SelectObject(dc, GetStockObject(NULL_PEN));
            let r = self.px(13);
            Ellipse(dc, x - r, y - r, x + r, y + r);
            SelectObject(dc, pen);
            SelectObject(dc, old);
            DeleteObject(fill);
        }
    }

    unsafe fn paint(&self, hwnd: HWND) {
        unsafe {
            let mut ps = PAINTSTRUCT::default();
            let dest = BeginPaint(hwnd, &mut ps);
            // A hidden window can receive WM_PAINT before any speech.
            if dest.is_null() || self.displayed().is_empty() {
                EndPaint(hwnd, &ps);
                return;
            }
            let (width, height) = (self.width, self.height());
            let dc = CreateCompatibleDC(dest);
            let bmp = CreateCompatibleBitmap(dest, width, height);
            if !dc.is_null() && !bmp.is_null() {
                let old = SelectObject(dc, bmp);
                self.render(dc);
                let presented = BitBlt(dest, 0, 0, width, height, dc, 0, 0, SRCCOPY);
                #[cfg(test)]
                LAST_TEXT_PAINT.set(presented != 0 && !self.displayed().is_empty());
                #[cfg(not(test))]
                let _ = presented;
                SelectObject(dc, old);
            }
            DeleteObject(bmp);
            DeleteDC(dc);
            EndPaint(hwnd, &ps);
        }
    }

    unsafe fn render(&self, dc: HDC) {
        unsafe {
            let (width, height) = (self.width, self.height());
            let bg = CreateSolidBrush(KEY);
            let mut area = RECT {
                left: 0,
                top: 0,
                right: width,
                bottom: height,
            };
            FillRect(dc, &area, bg);
            DeleteObject(bg);
            let brush = CreateSolidBrush(if self.opaque { 0 } else { 0x191513 });
            let old_brush = SelectObject(dc, brush);
            let old_pen = SelectObject(dc, GetStockObject(NULL_PEN));
            let bar = self.px(BAR);
            let diameter = self.px(2 * RADIUS);
            RoundRect(dc, 0, 0, width, height, diameter, diameter);
            SelectObject(dc, old_pen);
            SelectObject(dc, old_brush);
            DeleteObject(brush);
            SetBkMode(dc, TRANSPARENT as i32);
            if self.stopping && !self.ended {
                let font = ui_font(self.px(13), 500);
                let prior = SelectObject(dc, font);
                SetTextColor(dc, 0xFFFFFF);
                let mut header = RECT {left: self.px(SIDE), right: width-self.px(SIDE), top: 0, bottom: bar};
                draw(dc, &self.stopping_label, &mut header, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
                SelectObject(dc, prior);
                DeleteObject(font);
            }
            if !self.ended && !self.stopping {
                let font = ui_font(self.px(13), 500);
                let prior = SelectObject(dc, font);
                let bw = self.px(BUTTON);
                let count = self.header_count();
                let recording = self.recording_header.as_deref();
                let stop_left = self.stop_left();
                let right = width - self.px(8);
                let mut label = RECT {
                    top: 0, bottom: bar,
                    left: self.px(SIDE + if recording.is_some() { 16 } else { 0 }),
                    right: stop_left - count as i32 * bw - self.px(4),
                };
                if recording.is_some() {
                    let marker = CreateSolidBrush(0x006262F8);
                    let old = SelectObject(dc, marker);
                    let pen = SelectObject(dc, GetStockObject(NULL_PEN));
                    let (x, y, r) = (self.px(SIDE + 4), bar / 2, self.px(4));
                    Ellipse(dc, x-r, y-r, x+r, y+r);
                    SelectObject(dc, pen);
                    SelectObject(dc, old);
                    DeleteObject(marker);
                }
                SetTextColor(dc, 0xF1F3F5);
                if label.right > label.left {
                    draw(dc, recording.unwrap_or(&self.source), &mut label,
                         DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
                }

                // A labelled button and power symbol, aligned with the
                // native hit region. No action means "hide while recording".
                let fill = CreateSolidBrush(if self.pressed == Some("stop") { 0x00201B8E }
                    else if self.over == Some("stop") { 0x004542D6 } else { 0x003831B4 });
                let brush = SelectObject(dc, fill);
                let border = SelectObject(dc, GetStockObject(NULL_PEN));
                let radius = self.px(14);
                RoundRect(dc, stop_left, self.px(3), right, bar-self.px(3), radius, radius);
                SelectObject(dc, border);
                SelectObject(dc, brush);
                DeleteObject(fill);
                let weight = ui_font(self.px(13), 600);
                SelectObject(dc, weight);
                SetTextColor(dc, 0xFFFFFF);
                let mut target = RECT { left: stop_left+self.px(24), right: right-self.px(6), top: 0, bottom: bar };
                draw(dc, &self.stop_label, &mut target, DT_SINGLELINE | DT_CENTER | DT_VCENTER | DT_END_ELLIPSIS);
                SelectObject(dc, font);
                DeleteObject(weight);
                let (cx, cy, r) = (stop_left + self.px(15), bar / 2, self.px(6));
                let ink = CreatePen(PS_SOLID, self.px(2), 0xFFFFFF);
                let old = SelectObject(dc, ink);
                windows_sys::Win32::Graphics::Gdi::Arc(dc, cx-r, cy-r, cx+r+1, cy+r+1,
                    cx-self.px(3), cy-r, cx+self.px(3), cy-r);
                MoveToEx(dc, cx, cy-r-self.px(1), null_mut());
                LineTo(dc, cx, cy+self.px(1));
                SelectObject(dc, old);
                DeleteObject(ink);
                SetTextColor(dc, 0xDADCE0);
                let icons = CreateFontW(
                    -self.px(14),
                    0,
                    0,
                    0,
                    400,
                    0,
                    0,
                    0,
                    DEFAULT_CHARSET as u32,
                    0,
                    0,
                    ANTIALIASED_QUALITY as u32,
                    0,
                    w!("Segoe MDL2 Assets"),
                );
                // Windows 10 MDL2 lacks the newer Fluent contrast glyph.
                let lock_glyph = if self.locked { "\u{e785}" } else { "\u{e72e}" };
                for (i, name) in [lock_glyph, "", "", "A+", "A−"].iter().enumerate().take(count) {
                    let right = stop_left - i as i32 * bw;
                    if self.locked && i == 0 {
                        let fill = CreateSolidBrush(0x00C55A28);
                        let prior_fill = SelectObject(dc, fill);
                        let pen = SelectObject(dc, GetStockObject(NULL_PEN));
                        let (x, y, r) = (right - bw / 2, bar / 2, self.px(13));
                        Ellipse(dc, x-r, y-r, x+r, y+r);
                        SelectObject(dc, pen);
                        SelectObject(dc, prior_fill);
                        DeleteObject(fill);
                    } else {
                        self.highlight(dc, HEADER_ACTIONS[i], right - bw / 2, bar / 2);
                    }
                    if HEADER_ACTIONS[i] == "flip" {
                        // Paired arrows distinguish switching edges from expanding rows.
                        let ink = CreatePen(PS_SOLID, self.px(2), 0xF1F3F5);
                        let old_ink = SelectObject(dc, ink);
                        let (cx, cy) = (right - bw / 2, bar / 2);
                        for dir in [-1, 1] {
                            let x = cx + dir * self.px(4);
                            let y = cy + dir * self.px(7);
                            MoveToEx(dc, x, cy - dir * self.px(7), null_mut());
                            LineTo(dc, x, y);
                            MoveToEx(dc, x - self.px(4), y - dir * self.px(4), null_mut());
                            LineTo(dc, x, y);
                            LineTo(dc, x + self.px(4), y - dir * self.px(4));
                        }
                        SelectObject(dc, old_ink);
                        DeleteObject(ink);
                        continue;
                    }
                    if HEADER_ACTIONS[i] == "contrast" {
                        // Same split disk as the main window's Contrast icon.
                        let saved = SaveDC(dc);
                        if saved != 0 {
                            let (x, y, r) = (right - bw / 2, bar / 2, self.px(7));
                            SelectObject(dc, GetStockObject(DC_PEN));
                            SelectObject(dc, GetStockObject(HOLLOW_BRUSH));
                            SetDCPenColor(dc, 0xDADCE0);
                            Ellipse(dc, x - r, y - r, x + r, y + r);
                            IntersectClipRect(dc, x, y - r, x + r, y + r);
                            SelectObject(dc, GetStockObject(DC_BRUSH));
                            SetDCBrushColor(dc, 0xDADCE0);
                            Ellipse(dc, x - r, y - r, x + r, y + r);
                            RestoreDC(dc, saved);
                        }
                        continue;
                    }
                    SelectObject(dc, if i == 0 { icons } else { font });
                    let mut box_ = RECT {
                        left: right - bw,
                        right,
                        top: 0,
                        bottom: bar,
                    };
                    draw(dc, name, &mut box_, DT_SINGLELINE | DT_VCENTER | DT_CENTER);
                }
                let foot = self.px(FOOTER);
                self.highlight(dc, "expand", width / 2, height - foot / 2);
                let mut arrow = RECT {
                    top: height - foot,
                    left: 0,
                    right: width,
                    bottom: height,
                };
                SelectObject(dc, icons);
                if self.toolbar() { draw(
                    dc,
                    if self.expanded {
                        "\u{e70e}"
                    } else {
                        "\u{e70d}"
                    },
                    &mut arrow,
                    DT_SINGLELINE | DT_CENTER | DT_VCENTER,
                ); }
                SelectObject(dc, prior);
                DeleteObject(font);
                DeleteObject(icons);
            }
            // GDI performs shaping, wrapping and font fallback; crop whole lines
            // from the top, not UTF-16 code units from the current last word.
            let font = ui_font(self.px(self.font), 400);
            let prior = SelectObject(dc, font);
            let display = self.displayed();
            SetTextColor(
                dc,
                if self.idle || self.line.is_empty() {
                    0xE0DCDA
                } else {
                    0xFFFFFF
                },
            );
            area.left = self.px(SIDE);
            area.right -= area.left;
            let flags = DT_WORDBREAK
                | DT_NOCLIP
                | if rtl(display) {
                    DT_RTLREADING | DT_RIGHT
                } else {
                    DT_LEFT
                };
            let mut calc = area;
            draw(dc, display, &mut calc, flags | DT_CALCRECT);
            let text_h = calc.bottom - calc.top;
            let mut metrics = TEXTMETRICW::default();
            GetTextMetricsW(dc, &mut metrics);
            let shown = text_h
                .min(metrics.tmHeight * self.lines())
                .min((height - bar - self.px(FOOTER)).max(0));
            let origin = bar + ((height - bar - self.px(FOOTER) - shown) / 2).max(0);
            IntersectClipRect(
                dc,
                area.left,
                origin,
                area.right,
                (origin + shown).min(height),
            );
            // Resource status starts with the current step and percentage.
            // Only a real transcript should scroll up to its newest words.
            area.top = if self.idle || self.line.is_empty() { origin } else { origin + shown - text_h };
            draw(dc, display, &mut area, flags);
            SelectObject(dc, prior);
            DeleteObject(font);
        }
    }
}
fn rtl(text: &str) -> bool {
    text.chars()
        .find(|c| c.is_alphabetic())
        .is_some_and(|c| matches!(c as u32, 0x0590..=0x08ff | 0xfb1d..=0xfdff | 0xfe70..=0xfeff))
}
unsafe fn ui_font(px: i32, weight: i32) -> HFONT {
    unsafe {
        CreateFontW(
            -px,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            DEFAULT_CHARSET as u32,
            0,
            0,
            ANTIALIASED_QUALITY as u32,
            0,
            w!("Segoe UI"),
        )
    }
}
unsafe fn draw(dc: HDC, text: &str, area: &mut RECT, flags: u32) {
    // DrawTextW can inspect the pointer even for a zero character count.
    if text.is_empty() {
        return;
    }
    let units: Vec<u16> = text.encode_utf16().chain([0]).collect();
    unsafe {
        DrawTextW(
            dc,
            units.as_ptr(),
            (units.len() - 1) as i32,
            area,
            flags | DT_NOPREFIX,
        );
    }
}

unsafe fn run(
    queue: mpsc::Receiver<Message>,
    ready: mpsc::SyncSender<isize>,
    labels: CaptionLabels,
    home: Home,
    stop: impl Fn() -> bool,
    on_lock: impl Fn(bool),
) {
    unsafe {
        let wc = WNDCLASSW {
            hInstance: GetModuleHandleW(null_mut()),
            lpfnWndProc: Some(window_proc),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            lpszClassName: CLASS,
            ..Default::default()
        };
        RegisterClassW(&wc);
        let p = work_area(home.monitor())
            .map(|r| POINT {
                x: r.left,
                y: r.top,
            })
            .unwrap_or_else(cursor);
        let hwnd = CreateWindowExW(
            WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TRANSPARENT,
            CLASS,
            w!("OpenCC Live"),
            WS_POPUP,
            p.x,
            p.y,
            1,
            1,
            null_mut(),
            null_mut(),
            wc.hInstance,
            null_mut(),
        );
        if hwnd.is_null() {
            return;
        }
        let controls = CreateWindowExW(
            WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_LAYERED | WS_EX_TOPMOST,
            CLASS, w!(""), WS_POPUP, p.x, p.y, 1, 1, hwnd, null_mut(), wc.hInstance, null_mut(),
        );
        if controls.is_null() || SetLayeredWindowAttributes(controls, 0, 1, LWA_ALPHA) == 0 {
            DestroyWindow(hwnd);
            return;
        }
        let mut retired = 0;
        let mut committed_end = 0;
        let mut preparing = true;
        let mut view = Overlay {
            dpi: (GetDpiForWindow(hwnd) as i32).max(96),
            font: DEFAULT_FONT,
            home,
            controls,
            source: labels.source,
            stop_label: labels.stop.unwrap_or_else(|| "Stop".into()),
            stopping_label: labels.stopping.unwrap_or_else(|| "Stopping…".into()),
            status: labels.preparing,
            ..Default::default()
        };
        view.action(hwnd, "open");
        // Show this exact surface before the resource worker starts. Do not
        // activate the window, start listening or infer speech from opening it.
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        place_controls(&view, hwnd);
        if !view.reachable(hwnd) || SetTimer(hwnd, RELOCATE, 180, None) == 0 {
            DestroyWindow(hwnd);
            return;
        }
        InvalidateRect(hwnd, null_mut(), 0);
        view.paint(hwnd);
        retire_previous_tail(view.home.owner);
        if ready.send(hwnd as isize).is_err() {
            DestroyWindow(hwnd);
            return;
        }
        let mut m = MSG::default();
        'window: while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
            // Both windows use the same screen rectangle, so coordinates
            // delivered to the input frame are already caption-relative.
            if m.hwnd != hwnd && (m.hwnd != controls || !matches!(m.message,
                WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_CAPTURECHANGED | 0x02a3)) {
                DispatchMessageW(&m);
                continue;
            }
            let point = POINT {
                x: m.lParam as i16 as i32,
                y: (m.lParam >> 16) as i16 as i32,
            };
            let was_locked = view.locked;
            // WM_CAPTURECHANGED can be sent directly to the window procedure,
            // bypassing this message queue. Do not leave a stale drag blocking
            // display recovery or turn a cancelled press into a later click.
            if (view.drag.is_some() || view.pressed.is_some()) && GetCapture() != controls {
                let was_dragging = view.drag.take().is_some();
                view.pressed = None;
                view.over = None;
                view.hover = false;
                if was_dragging {
                    view.place(hwnd, false);
                } else {
                    place_controls(&view, hwnd);
                    InvalidateRect(hwnd, null_mut(), 0);
                }
            }
            match m.message {
                WAKE => {
                    while let Ok(change) = queue.try_recv() {
                        match change {
                            Message::Dispose if !view.ended => break 'window,
                            #[cfg(test)]
                            Message::VisibleLine(send) => { let _ = send.send(view.displayed().to_owned()); }
                            #[cfg(test)]
                            Message::StopState(send) => {
                                let _ = send.send((view.stopping, view.stop_since.is_some(), view.stopping_label.clone()));
                            }
                            Message::RetireTail(done) if view.ended => {
                                ShowWindow(hwnd, SW_HIDE);
                                let _ = done.send(());
                                break 'window;
                            }
                            #[cfg(test)]
                            Message::Observe(send) => {
                                let flags = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
                                let _ = send.send((
                                    IsWindowVisible(hwnd) != 0,
                                    LAST_TEXT_PAINT.get(),
                                    view.locked,
                                    flags & WS_EX_NOACTIVATE != 0 && flags & WS_EX_TOPMOST != 0,
                                ));
                                LAST_TEXT_PAINT.set(false);
                            }
                            Message::Stopping => view.begin_stop(hwnd),
                            Message::InputClosed if !view.ended => {
                                // A slow encoder or last ASR pass must never re-arm Stop.
                                // Continue drawing text until the actual final event.
                                view.begin_stop(hwnd);
                                view.stop_since = None;
                                if let Some(label) = &labels.finalizing {
                                    view.stopping_label.clone_from(label);
                                }
                                InvalidateRect(hwnd, null_mut(), 0);
                            }
                            Message::Preparing(text) if preparing && !view.ended && !view.stopping => {
                                view.status = text;
                                InvalidateRect(hwnd, null_mut(), 0);
                            }
                            Message::Waiting(onset) if !view.ended && !view.stopping => {
                                preparing = false;
                                view.status.clone_from(&labels.waiting);
                                if onset && view.line.is_empty() {
                                    if let Some(label) = &labels.recognizing {
                                        view.status.clone_from(label);
                                        SetTimer(hwnd, ONSET_END, 3000, None);
                                    }
                                }
                                InvalidateRect(hwnd, null_mut(), 0);
                                view.paint(hwnd);
                            }
                            Message::Recording(clock) if !view.ended && !view.stopping => {
                                if let Some(label) = &labels.meeting {
                                    let header = format!("{clock}  {label}  ·  OpenCC Live");
                                    if view.recording_header.as_ref() != Some(&header) {
                                        view.recording_header = Some(header);
                                        InvalidateRect(hwnd, null_mut(), 0);
                                    }
                                }
                            }
                            Message::Text(snapshot) if !view.ended => {
                                preparing = false;
                                // A preview can become final without a change in glyphs.
                                committed_end = snapshot.committed_end;
                                let line = snapshot.visible_after(retired);
                                if line == view.line {
                                    continue;
                                }
                                view.line = line;
                                KillTimer(hwnd, ONSET_END);
                                view.status.clone_from(&labels.waiting);
                                view.idle = false;
                                InvalidateRect(hwnd, null_mut(), 0);
                                view.paint(hwnd);
                                SetTimer(hwnd, CLEAR, 6500, None);
                            }
                            Message::End(delivery) if !view.ended => {
                                if let Some((outcome, no_speech)) = delivery {
                                    let Some(notice) = labels.feedback.as_ref()
                                        .and_then(|labels| labels.notice(outcome, no_speech)) else { break 'window };
                                    // Do not leave private preview text on screen after focus loss.
                                    view.line = notice.to_owned();
                                    view.idle = false;
                                }
                                if view.line.is_empty() || view.idle {
                                    break 'window;
                                }
                                view.ended = true;
                                ShowWindow(controls, SW_HIDE);
                                view.hover = false;
                                InvalidateRect(hwnd, null_mut(), 0);
                                SetTimer(hwnd, CLEAR, 2800, None);
                            }
                            Message::Action(a) if !view.ended => view.action(hwnd, &a),
                            _ => {}
                        }
                    }
                }
                WM_TIMER if m.wParam == RELOCATE && !view.ended => {
                    // Expiry only restores the user's action. It never marks
                    // the stream closed, discards text, or restarts capture.
                    if view.stop_since.is_some_and(|at| at.elapsed() >= STOP_ACK) {
                        view.stop_since = None;
                        view.stopping = false;
                        view.status.clone_from(&labels.waiting);
                        place_controls(&view, hwnd);
                        InvalidateRect(hwnd, null_mut(), 0);
                    }
                    // Never snap back across displays during a drag. A hidden
                    // panel must still be restored if the gesture was interrupted.
                    if (view.drag.is_none() || IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0)
                        && !view.reachable(hwnd) {
                        view.drag = None;
                        view.pressed = None;
                        view.hover = false;
                        view.over = None;
                        if GetCapture() == view.controls { ReleaseCapture(); }
                        if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 {
                            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                        }
                        if !view.stopping && IsIconic(view.controls) != 0 {
                            ShowWindow(view.controls, SW_SHOWNOACTIVATE);
                        }
                        view.place(hwnd, MonitorFromWindow(hwnd, MONITOR_DEFAULTTONULL).is_null());
                        if !view.reachable(hwnd) {
                            // Do not continue collecting audio without a visible indicator.
                            if !view.stopping && stop() { view.begin_stop(hwnd); }
                            continue;
                        }
                    }
                    view.avoid(hwnd);
                }
                WM_TIMER if m.wParam == ONSET_END => {
                    KillTimer(hwnd, ONSET_END);
                    if !view.stopping && !view.ended && view.line.is_empty() {
                        view.status.clone_from(&labels.waiting);
                        InvalidateRect(hwnd, null_mut(), 0);
                    }
                }
                WM_TIMER if m.wParam == CLEAR => {
                    if view.ended {
                        break;
                    }
                    if view.drag.is_none() && !view.toolbar() && !view.stopping {
                        KillTimer(hwnd, CLEAR);
                        // Exclude only immutable words on resume. A pending draft
                        // may still be corrected or settled by the next event.
                        retired = committed_end;
                        view.status.clone_from(&labels.waiting);
                        if view.recording_header.is_none() {
                            view.line.clear();
                            view.idle = true;
                        }
                        InvalidateRect(hwnd, null_mut(), 0);
                    }
                }
                WM_PAINT => view.paint(hwnd),
                LOST_SCREEN if view.drag.is_none() => view.place(hwnd, false),
                WM_MOUSEMOVE if !view.stopping && !view.ended => {
                    if let Some((from, original, edge)) = view.drag {
                        let pos = cursor();
                        let dx = pos.x - from.x;
                        if edge != 0 {
                            view.width = (original.right - original.left + dx * edge)
                                .clamp(view.px(340), view.px(3800));
                            if edge < 0 {
                                view.x = original.right - view.width;
                            }
                        } else {
                            view.x = original.left + dx;
                            view.y = original.top + pos.y - from.y;
                        }
                        view.position(hwnd);
                    } else if !view.hover {
                        view.hover = true;
                        let mut track = TRACKMOUSEEVENT {
                            cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                            dwFlags: TME_LEAVE,
                            hwndTrack: controls,
                            dwHoverTime: 0,
                        };
                        TrackMouseEvent(&mut track);
                        InvalidateRect(hwnd, null_mut(), 0);
                    }
                    let current = view.button(point);
                    if current != view.over {
                        view.over = current;
                        InvalidateRect(hwnd, null_mut(), 0);
                    }
                    let icon = if view.over.is_some() {
                        IDC_HAND
                    } else if point.x.min(view.width - point.x) < view.px(9) {
                        IDC_SIZEWE
                    } else {
                        IDC_SIZEALL
                    };
                    SetCursor(LoadCursorW(null_mut(), icon));
                }
                0x02a3 => {
                    // WM_MOUSELEAVE
                    view.hover = false;
                    view.over = None;
                    InvalidateRect(hwnd, null_mut(), 0);
                }
                WM_LBUTTONDOWN if !view.stopping && !view.ended => {
                    if let Some(action) = view.button(point) {
                        view.pressed = Some(action);
                        SetCapture(controls);
                        InvalidateRect(hwnd, null_mut(), 0);
                    } else if !view.locked {
                        let mut rect = RECT::default();
                        GetWindowRect(hwnd, &mut rect);
                        let edge = if point.x < view.px(9) {
                            -1
                        } else if point.x >= view.width - view.px(9) {
                            1
                        } else {
                            0
                        };
                        view.manual = true;
                        view.drag = Some((cursor(), rect, edge));
                        SetCapture(controls);
                    }
                }
                WM_LBUTTONUP if view.pressed.is_some() => {
                    let pressed = view.pressed.take();
                    ReleaseCapture();
                    if let Some(act) = pressed.filter(|&a| view.button(point) == Some(a)) {
                        if act == "stop" {
                            PostMessageW(hwnd, CLOSE, 0, 0);
                        } else {
                            view.action(hwnd, act);
                        }
                    }
                    InvalidateRect(hwnd, null_mut(), 0);
                }
                WM_LBUTTONUP if view.drag.is_some() => {
                    view.drag = None;
                    ReleaseCapture();
                    view.place(hwnd, false);
                    view.remember(hwnd);
                }
                CLOSE => {
                    if view.ended {
                        break;
                    }
                    if !view.stopping && stop() { view.begin_stop(hwnd); }
                }
                _ => {
                    DispatchMessageW(&m);
                }
            }
            if was_locked != view.locked { on_lock(view.locked); }
        }
        FINISHED.lock().unwrap_or_else(|e| e.into_inner())
            .take_if(|mail| mail.hwnd == hwnd as isize);
        DestroyWindow(hwnd);
    }
}

#[cfg(test)]
thread_local! {
    static LAST_TEXT_PAINT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[test]
fn resumed_caption_omits_retired_text() {
    let first = "第一段。 Don't worry about him.";
    let retired = CaptionText::new(first, "").committed_end;
    assert_eq!(CaptionText::new(first, "").visible_after(retired), "");
    assert_eq!(CaptionText::new(first, "  第二").visible_after(retired), "第二");
    let resumed = CaptionText::new(&format!("{first}."), " Don't worry");
    assert_eq!(resumed.visible_after(retired), "Don't worry");
    assert!(resumed.text.ends_with(". Don't worry"));
    assert_eq!(CaptionText::new(first, ".").visible_after(retired), "");
    assert_eq!(CaptionText::new(first, " .5 seconds").visible_after(retired), ".5 seconds");
    assert_eq!(CaptionText::new(first, " ... Later").visible_after(retired), "... Later");
    let next = format!("{first} 第二段。");
    assert_eq!(CaptionText::new(&next, "  Hello").visible_after(retired), "第二段。 Hello");
    // Repeating the same sentence after silence is legitimate new speech.
    assert_eq!(CaptionText::new(&format!("{first} {first}"), "").visible_after(retired), first);
    let long = "字".repeat(800);
    assert_eq!(CaptionText::new(&long, " 尾句").visible_after(long.len()), "尾句");
    assert_eq!(CaptionText::new(&long, "").visible_after(0), "字".repeat(512));
    assert_eq!(CaptionText::new("旧", "迟到").visible_after(retired), "");
}

#[test]
#[ignore = "native nonactivating caption windows, no audio or key events"]
fn dictation_result_replaces_preview() {
    let start = unsafe { GetForegroundWindow() };
    let open = || {
        let labels: CaptionLabels = serde_json::from_value(serde_json::json!({
            "source":"OpenCC Live","preparing":"正在准备","waiting":"正在听写","stop":"停止",
            "feedback":{"unconfirmed":"听写可能未完整输入，请检查原输入框。",
                "notInserted":"文字未写入。","noSpeech":"未识别到语音，请检查麦克风。"}
        })).unwrap();
        Captions::open(labels, 0, None, Some(uuid::Uuid::new_v4()), || {}).unwrap()
    };
    let line = |panel: &Captions| {
        let (tx, rx) = mpsc::sync_channel(1);
        assert!(panel.0.post(Message::VisibleLine(tx)));
        rx.recv_timeout(std::time::Duration::from_secs(2)).unwrap()
    };
    for (verdict, silent, expected) in [
        ("interrupted", false, "文字未写入。"),
        ("delivery-unconfirmed", false, "听写可能未完整输入，请检查原输入框。"),
        ("not-inserted", true, "未识别到语音，请检查麦克风。"),
        ("inserted", false, ""),
        ("cancelled", false, ""),
    ] {
        let panel = open();
        panel.waiting(false);
        if !silent { panel.update("private", " preview"); }
        panel.stopping();
        if !silent { assert_eq!(line(&panel), "private preview"); }
        panel.finish_dictation(verdict, silent);
        if expected.is_empty() {
            let until=std::time::Instant::now()+std::time::Duration::from_secs(1);
            while unsafe { IsWindowVisible(panel.0.hwnd as HWND) } != 0 {
                assert!(std::time::Instant::now() < until);
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        } else {
            panel.update("stale"," text");
            assert_eq!(line(&panel),expected);
            assert_ne!(unsafe { IsWindowVisible(panel.0.hwnd as HWND) },0);
        }
        assert_eq!(unsafe { GetForegroundWindow() },start);
        println!("dictation {verdict}: preview cleared, focus unchanged, notice={expected}");
    }
}

#[test]
#[ignore = "requires an interactive display, no audio or keyboard input"]
fn caption_layout_by_scene() {
    let root = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    let foreground = unsafe { GetForegroundWindow() };
    let open = |scene: &str| {
        let labels = CaptionLabels {
            source: "Private test".into(), stop: None, stopping: None, finalizing: None,
            preparing: "Preparing".into(), waiting: "Waiting".into(), recognizing: None,
            // Both video and meeting have recording enabled.
            meeting: Some("Recording".into()),
            layout: (scene == "meeting").then(|| "meeting".to_owned()),
            feedback: None,
        };
        let shortcut = (scene == "dictation").then(uuid::Uuid::new_v4);
        Captions::open(labels, 0, Some(root.clone()), shortcut, || {}).unwrap()
    };
    let state = |panel: &Captions| {
        let (tx,rx) = mpsc::sync_channel(1);
        assert!(panel.0.post(Message::Observe(tx)));
        let (visible, _, locked, _) = rx.recv_timeout(std::time::Duration::from_secs(2)).unwrap();
        assert!(visible && !locked);
        let mut r = RECT::default();
        assert_ne!(unsafe { GetWindowRect(panel.0.hwnd as HWND, &mut r) }, 0);
        (r.right-r.left, r.bottom-r.top)
    };
    let mut sizes = Vec::new();
    for (scene,action) in [("video","expand"),("meeting","larger"),("dictation","smaller")] {
        let panel = open(scene);
        let before = state(&panel);
        assert!(panel.action(action));
        let after = state(&panel);
        assert_ne!(before,after);
        assert!(!sizes.contains(&after));
        sizes.push(after);
        assert!(panel.action("lock"));
    }
    for (scene,expected) in ["dictation","video","meeting"].into_iter().zip([sizes[2],sizes[0],sizes[1]]) {
        let panel = open(scene);
        assert_eq!(state(&panel),expected);
        println!("scene={scene} restored={expected:?} unlocked");
    }
    assert_eq!(unsafe { GetForegroundWindow() },foreground);
    for folder in [root.join("dictation"),root.join("meeting"),root] {
        let entry = std::fs::read_dir(&folder).unwrap().next().unwrap().unwrap().path();
        assert!(entry.file_name().unwrap().to_string_lossy().starts_with("caption-window-"));
        let saved = std::fs::read_to_string(&entry).unwrap();
        assert!(!saved.contains("Private test") && !saved.contains("locked"));
        std::fs::remove_file(entry).unwrap();
        std::fs::remove_dir(folder).unwrap();
    }
}

// Interactive desktop required. No recognition, capture device or other window.
#[test]
#[ignore = "opens the native caption surface on the current display"]
fn displays_and_releases_caption_surface() {
    use std::time::Duration;
    let labels = || CaptionLabels {
        source: "Spoken Lesson".into(), stop: None, stopping: Some("正在停止…".into()), finalizing: Some("正在定稿…".into()),
        preparing: "正在准备字幕".into(),
        waiting: "等待声音".into(), recognizing: Some("识别中".into()),
        meeting: None, layout: None, feedback: None,
    };
    let captions = Captions::open(labels(), 0, None, None, || {}).unwrap();
    let observe = || {
        let (tx, rx) = mpsc::sync_channel(1);
        assert!(captions.0.post(Message::Observe(tx)));
        rx.recv_timeout(Duration::from_secs(2)).unwrap()
    };
    // The first frame is visible without any input or any ASR callback.
    assert_eq!(observe(), (true, true, false, true));
    let visible_line = || {
        let (tx, rx) = mpsc::sync_channel(1);
        assert!(captions.0.post(Message::VisibleLine(tx)));
        rx.recv_timeout(Duration::from_secs(2)).unwrap()
    };
    captions.waiting(false);
    captions.update("", "");
    assert_eq!(observe(), (true, true, false, true));
    assert_eq!(visible_line(), "等待声音");
    captions.waiting(true);
    assert_eq!(observe(), (true, true, false, true));
    assert_eq!(visible_line(), "识别中");
    captions.update("", "Don't worry about him.");
    assert_eq!(observe(), (true, true, false, true));
    assert_eq!(visible_line(), "Don't worry about him.");
    println!("caption status: waiting -> receiving signal -> transcript");
    assert!(captions.action("lock"));
    let locked = observe();
    assert!(locked.0 && locked.2 && locked.3);
    assert!(captions.action("restore"));
    assert!(!observe().2);
    let stop_state = || {
        let (tx, rx) = mpsc::sync_channel(1);
        assert!(captions.0.post(Message::StopState(tx)));
        rx.recv_timeout(Duration::from_secs(2)).unwrap()
    };
    captions.stopping();
    assert_eq!(stop_state(), (true, true, "正在停止…".into()));
    captions.input_closed();
    captions.stopping();
    captions.waiting(true);
    assert_eq!(stop_state(), (true, false, "正在定稿…".into()));
    assert_eq!(visible_line(), "Don't worry about him.");
    captions.update("I can handle him.", " As soon as they find out about us.");
    assert_eq!(observe(), (true, true, false, true));
    assert!(visible_line().ends_with("they find out about us."));
    println!("input closed: deadline disarmed; late stop and waiting ignored; tail drawn");
    captions.finish();
    assert!(observe().0);
    let handle = captions.0.hwnd;
    drop(captions);
    let now = std::time::Instant::now();
    let next = Captions::open(labels(), 0, None, None, || panic!("unexpected stop")).unwrap();
    assert_eq!(unsafe { IsWindowVisible(handle as HWND) }, 0);
    assert_ne!(unsafe { IsWindowVisible(next.0.hwnd as HWND) }, 0);
    println!("next panel ready with previous tail hidden after {} ms",now.elapsed().as_millis());
    next.update("Next meeting.", "");
    next.finish();
    let handle = next.0.hwnd;
    drop(next);
    std::thread::sleep(Duration::from_millis(3100));
    assert_eq!(unsafe { IsWindow(handle as HWND) }, 0);
}

// Exercise actual Win32 stacking and layered-window hit testing without
// injecting any input. The lower window belongs only to this test.
#[test]
#[ignore = "requires an interactive Windows display"]
fn caption_recovery_hit_test() {
    use std::time::Duration;
    struct Target(HWND);
    impl Drop for Target {
        fn drop(&mut self) {
            unsafe {
                DestroyWindow(self.0);
            }
        }
    }
    let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    let screen = unsafe { MonitorFromPoint(cursor(), MONITOR_DEFAULTTONEAREST) };
    let area = work_area(screen).unwrap();
    let target = Target(unsafe {
        CreateWindowExW(
            WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            // WindowFromPoint intentionally skips static text controls.
            w!("BUTTON"),
            w!(""),
            WS_POPUP,
            area.left + 8,
            area.top + 8,
            80,
            60,
            null_mut(),
            null_mut(),
            GetModuleHandleW(null_mut()),
            null_mut(),
        )
    });
    assert!(!target.0.is_null());
    unsafe {
        ShowWindow(target.0, SW_SHOWNOACTIVATE);
        assert_eq!(
            WindowFromPoint(POINT {
                x: area.left + 36,
                y: area.top + 36
            }),
            target.0
        );
    }
    let home = Home {
        owner: target.0 as isize,
        shortcut: None,
        directory: Some(dir.clone()),
    };
    let path = home.preferences(screen).unwrap();
    let mut initial = Overlay {
        dpi: 96,
        x: area.left + 16,
        y: area.top + 24,
        font: 18,
        width: 520,
        opaque: true,
        ..Default::default()
    };
    initial.fit(area);
    Layout::from_view(&initial, area)
        .save(path.clone())
        .unwrap();
    let open = || {
        Captions::open(
            CaptionLabels {
                source: "Only for this test".into(), stop: None, stopping: None, finalizing: None,
                preparing: "Preparing".into(),
                waiting: "Waiting".into(), recognizing: None,
                meeting: None, layout: None, feedback: None,
            },
            target.0 as isize,
            Some(dir.clone()),
            None,
            || {},
        )
        .unwrap()
    };
    let inspect = |caps: &Captions| {
        let (tx, rx) = mpsc::sync_channel(1);
        assert!(caps.0.post(Message::Observe(tx)));
        let flags = rx.recv_timeout(Duration::from_secs(3)).unwrap();
        let mut r = RECT::default();
        assert_ne!(unsafe { GetWindowRect(caps.0.hwnd as HWND, &mut r) }, 0);
        assert!(flags.0 && flags.3);
        assert!(
            r.left >= area.left
                && r.top >= area.top
                && r.right <= area.right
                && r.bottom <= area.bottom
        );
        (r, flags.2)
    };
    let caps = open();
    let (r, locked) = inspect(&caps);
    assert!(!locked);
    assert!(r.top < area.top + (area.bottom - area.top) / 3);
    let mid = POINT {
        x: (r.left + r.right) / 2,
        y: (r.top + r.bottom) / 2,
    };
    let hwnd = caps.0.hwnd as HWND;
    unsafe {
        SetWindowPos(
            target.0,
            hwnd,
            mid.x - 24,
            mid.y - 24,
            48,
            48,
            SWP_SHOWWINDOW | SWP_NOACTIVATE,
        );
        assert_eq!(WindowFromPoint(mid), target.0, "unlocked text must pass through");
        let header = WindowFromPoint(POINT { x: mid.x, y: r.top + 12 });
        assert_ne!(header, hwnd);
        assert_eq!(GetWindow(header, GW_OWNER), hwnd, "caption controls remain interactive");
        // A system modal transition cancels the resize without sending the
        // final mouse-up. Only target this panel, never inject global input.
        let captured = || {
            let mut g = GUITHREADINFO {
                cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
                ..Default::default()
            };
            assert_ne!(GetGUIThreadInfo(GetWindowThreadProcessId(header, null_mut()), &mut g), 0);
            g.hwndCapture
        };
        assert_ne!(PostMessageW(header, WM_LBUTTONDOWN, 1, (12 << 16) | 2), 0);
        inspect(&caps);
        assert_eq!(captured(), header);
        SendMessageW(header, WM_CANCELMODE, 0, 0);
        assert_ne!(captured(), header);
    }
    // While waiting for the first cue the user can already lock and find.
    assert!(caps.action("lock"));
    assert!(inspect(&caps).1);
    let under = unsafe { WindowFromPoint(mid) };
    println!(
        "lock hit test: overlay={hwnd:p} expected={:p} actual={under:p}",
        target.0
    );
    assert_eq!(under, target.0);
    // Move only the painted window partly beyond the work area. Windows
    // still reports a visible monitor. The click surface must meet it again
    // without a new session, a global input event, or resetting the lock.
    let stop = POINT { x: r.right - 32, y: r.top + 14 };
    let input = unsafe { WindowFromPoint(stop) };
    assert_eq!(unsafe { GetWindow(input, GW_OWNER) }, hwnd);
    let before = unsafe { GetForegroundWindow() };
    let ready = |reason: &str| {
        let start = std::time::Instant::now();
        loop {
            let mut panel = RECT::default();
            let mut buttons = RECT::default();
            let restored = unsafe {
                GetWindowRect(hwnd, &mut panel) != 0 && GetWindowRect(input, &mut buttons) != 0 &&
                panel.left == r.left && panel.top == r.top && panel.right == r.right && panel.bottom == r.bottom &&
                buttons.left == r.left && buttons.top == r.top && buttons.right == r.right && buttons.bottom == r.bottom &&
                IsWindowVisible(input) != 0 && WindowFromPoint(stop) == input
            };
            if restored { break; }
            assert!(start.elapsed() < Duration::from_secs(2), "{reason}");
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(inspect(&caps).1);
        assert_eq!(unsafe { GetForegroundWindow() }, before);
        assert_eq!(unsafe { WindowFromPoint(mid) }, target.0);
        println!("{reason}: {} ms, lock retained, Stop hit and body pass-through verified", start.elapsed().as_millis());
    };
    unsafe {
        assert_ne!(SetWindowPos(hwnd, null_mut(), area.right - 90, r.top, 0, 0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE), 0);
    }
    ready("partial offscreen after cancelled resize");
    unsafe { ShowWindow(input, SW_HIDE); }
    ready("hidden control surface");
    assert!(caps.action("restore"));
    let (found, still_locked) = inspect(&caps);
    assert!(!still_locked);
    assert!(found.top > r.top);
    unsafe {
        let center = POINT { x: (found.left + found.right) / 2, y: (found.top + found.bottom) / 2 };
        SetWindowPos(target.0, hwnd, center.x - 24, center.y - 24, 48, 48, SWP_SHOWWINDOW | SWP_NOACTIVATE);
        assert_eq!(WindowFromPoint(center), target.0, "restore retains click-through");
        assert_eq!(GetWindow(WindowFromPoint(POINT { x: center.x, y: found.top + 12 }), GW_OWNER), hwnd);
    }
    assert!(caps.action("larger"));
    assert!(caps.action("expand"));
    let (expanded, _) = inspect(&caps);
    assert!(expanded.top < found.top && expanded.bottom <= found.bottom);
    let data = std::fs::read_to_string(&path).unwrap();
    assert!(!data.contains("Only for this test") && !data.contains("locked"));
    assert!(caps.action("lock"));
    assert!(inspect(&caps).1);
    drop(caps);
    let second = open();
    let (again, locked) = inspect(&second);
    assert!(!locked);
    assert_eq!(
        (again.left, again.top, again.right, again.bottom),
        (expanded.left, expanded.top, expanded.right, expanded.bottom)
    );
    assert!(second.action("restore"));
    let _ = inspect(&second);
    drop(second);
    std::fs::remove_file(&path).unwrap();
    std::fs::remove_dir(&dir).unwrap();
    println!("win32 = click_through, restore, reopen_unlocked; settings = {data}");
}

// A real, empty Win32 edit owned by this test. No global shortcut, input
// injection, browser automation, model, screen capture or microphone.
#[test]
#[ignore = "requires an interactive Windows desktop"]
fn live_edit_avoidance_and_visibility() {
    use std::time::{Duration,Instant};
    struct TestWindow(HWND);
    impl Drop for TestWindow {
        fn drop(&mut self) { unsafe { DestroyWindow(self.0); } }
    }
    let rect = |window| unsafe {
        let mut r = RECT::default();
        assert_ne!(GetWindowRect(window, &mut r), 0);
        r
    };
    let area = work_area(unsafe { MonitorFromPoint(cursor(), MONITOR_DEFAULTTONEAREST) }).unwrap();
    let left = area.left + (area.right - area.left)/2 - 150;
    let bottom = area.bottom - (area.bottom-area.top)/10;
    let parent = TestWindow(unsafe {
        CreateWindowExW(WS_EX_TOOLWINDOW, w!("STATIC"), w!("OpenCC caption placement check"),
            WS_POPUP, left, bottom - 72, 300, 72, null_mut(), null_mut(), GetModuleHandleW(null_mut()), null_mut())
    });
    assert!(!parent.0.is_null());
    let edit = unsafe {
        CreateWindowExW(0, w!("EDIT"), w!(""), WS_CHILD | WS_VISIBLE | WS_BORDER,
            6, 5, 288, 54, parent.0, null_mut(), GetModuleHandleW(null_mut()), null_mut())
    };
    assert!(!edit.is_null());
    unsafe {
        ShowWindow(parent.0, SW_SHOW);
        SetFocus(edit);
        assert_eq!(GetFocus(), edit);
        assert_eq!(GetForegroundWindow(),parent.0, "test did not own foreground; cannot verify automatic placement");
    }
    let caps = Captions::open(CaptionLabels {
        source:"Input".into(), stop:None, stopping:None, finalizing:None, preparing:"Preparing".into(), waiting:"Waiting".into(), recognizing:None, meeting:None, layout:None, feedback:None,
    },parent.0 as isize,None,Some(uuid::Uuid::new_v4()), || {}).unwrap();
    let hwnd = caps.0.hwnd as HWND;
    let editor = rect(edit);
    let first = rect(hwnd);
    assert!(first.bottom <= editor.top && first.top >= area.top);
    assert_eq!(unsafe { GetFocus() }, edit);
    // Move *only* the test-owned edit across the reading area. The existing
    // caption window should move once and continue showing updates there.
    unsafe {
        SetWindowPos(parent.0,null_mut(),left,first.top+4,300,72,SWP_NOACTIVATE|SWP_NOZORDER);
    }
    let wait_for = |condition: &dyn Fn() -> bool| {
        let until = Instant::now() + Duration::from_secs(2);
        while !condition() {
            assert!(Instant::now()<until, "caption did not recover");
            std::thread::sleep(Duration::from_millis(25));
        }
    };
    wait_for(&|| {
        let r = rect(hwnd);
        let e = rect(edit);
        r.bottom <= e.top || r.top >= e.bottom
    });
    let moved = rect(hwnd);
    assert_ne!(first.top, moved.top);
    caps.waiting(false);
    caps.update("User input", " one");
    caps.update("User input", " two");
    std::thread::sleep(Duration::from_millis(220));
    assert_eq!(rect(hwnd).top,moved.top);
    assert_eq!(unsafe { GetForegroundWindow() },parent.0);
    assert_eq!(unsafe { GetFocus() },edit);
    unsafe {
        PostMessageW(hwnd, WM_CLOSE, 0, 0);
        ShowWindowAsync(hwnd,SW_HIDE);
    }
    wait_for(&|| unsafe { IsWindowVisible(hwnd)==0 });
    wait_for(&|| unsafe { IsWindowVisible(hwnd)!=0 });
    assert_eq!(unsafe { GetFocus() },edit);
    println!("edit_top={} open_bottom={} relocated_top={} frame_top={} focus_preserved=true restored_visible=true",editor.top, first.bottom,moved.top,rect(hwnd).top);
    drop(caps);
    wait_for(&|| unsafe { IsWindow(hwnd)==0 });
}
