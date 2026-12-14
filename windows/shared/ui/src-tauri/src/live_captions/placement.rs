//! Live remembers reading geometry per display. Only explicit gestures save it.
//! Store offsets within the movable range so a taskbar or DPI change cannot
//! strand the controls. Never persist a source name, session, text or lock.
use super::*;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{fs, path::PathBuf};

#[derive(Default)]
pub(super) struct Home {
    pub(super) owner: isize,
    pub(super) shortcut: Option<uuid::Uuid>,
    pub(super) directory: Option<PathBuf>,
}
impl Home {
    pub(super) fn monitor(&self) -> HMONITOR {
        unsafe {
            let main = MonitorFromWindow(self.owner as HWND, MONITOR_DEFAULTTONULL);
            if main.is_null() {
                MonitorFromPoint(cursor(), MONITOR_DEFAULTTONEAREST)
            } else {
                main
            }
        }
    }

    pub(super) fn preferences(&self, monitor: HMONITOR) -> Option<PathBuf> {
        let folder = self.directory.as_ref()?;
        let mut info = MONITORINFOEXW::default();
        info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
        if unsafe { GetMonitorInfoW(monitor, &mut info.monitorInfo) } == 0 {
            return None;
        }
        let mut device = DISPLAY_DEVICEW {
            cb: size_of::<DISPLAY_DEVICEW>() as u32,
            ..Default::default()
        };
        // Display numbers may be reused after unplugging a screen. Prefer the
        // monitor interface over the adapter name when Windows exposes it.
        let actual = unsafe {
            EnumDisplayDevicesW(
                info.szDevice.as_ptr(),
                0,
                &mut device,
                EDD_GET_DEVICE_INTERFACE_NAME,
            )
        };
        let name: &[u16] = if actual != 0 && device.DeviceID[0] != 0 {
            &device.DeviceID
        } else {
            &info.szDevice
        };
        let count = name.iter().position(|v| *v == 0).unwrap_or(name.len());
        if count == 0 {
            return None;
        }
        let id = Sha256::digest(String::from_utf16_lossy(&name[..count]).as_bytes());
        Some(folder.join(format!("caption-window-{id:x}.json")))
    }
}

#[derive(Deserialize, Serialize)]
pub(super) struct Layout {
    width_dip: i32,
    left: f64,
    top: f64,
    font: i32,
    expanded: bool,
    opaque: bool,
}
impl Layout {
    pub(super) fn from_view(view: &Overlay, area: RECT) -> Self {
        let fraction =
            |n: i32, distance: i32| (f64::from(n) / f64::from(distance.max(1))).clamp(0., 1.);
        Self {
            width_dip: (view.width * 96 + view.dpi / 2) / view.dpi,
            left: fraction(view.x - area.left, area.right - area.left - view.width),
            top: fraction(view.y - area.top, area.bottom - area.top - view.height()),
            font: view.font,
            expanded: view.expanded,
            opaque: view.opaque,
        }
    }

    pub(super) fn apply(&self, view: &mut Overlay, area: RECT) {
        view.font = self.font.clamp(12, 40);
        view.expanded = self.expanded;
        view.opaque = self.opaque;
        let w = area.right - area.left;
        view.width = view.px(self.width_dip.clamp(340, 3800)).min(w);
        view.x = area.left + ((w - view.width) as f64 * self.left.clamp(0., 1.)).round() as i32;
        view.y = area.top
            + ((area.bottom - area.top - view.height()).max(0) as f64 * self.top.clamp(0., 1.))
                .round() as i32;
    }

    pub(super) fn load(path: PathBuf) -> Option<Self> {
        let metadata = fs::symlink_metadata(&path).ok()?;
        if !metadata.is_file() || metadata.len() > 4096 {
            return None;
        }
        serde_json::from_slice(&fs::read(path).ok()?).ok()
    }

    pub(super) fn save(&self, path: PathBuf) -> std::io::Result<()> {
        use std::io::Write;
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let bytes = serde_json::to_vec(self)?;
        let tmp = path.with_extension(format!("{}.tmp", uuid::Uuid::new_v4()));
        let mut output = fs::File::create_new(&tmp)?;
        let written = output.write_all(&bytes);
        drop(output);
        written
            .and_then(|_| fs::rename(&tmp, path))
            .inspect_err(|_| {
                let _ = fs::remove_file(tmp);
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn relative_layout_survives_monitor_and_dpi_changes() {
        let right = RECT {
            left: 1200,
            top: -160,
            right: 3000,
            bottom: 1040,
        };
        let left = RECT {
            left: -1280,
            top: 0,
            right: 0,
            bottom: 720,
        };
        let mut before = Overlay {
            dpi: 96,
            font: 20,
            expanded: true,
            opaque: true,
            x: 2120,
            y: 480,
            width: 880,
            locked: true,
            ..Default::default()
        };
        before.fit(right);
        let saved = Layout::from_view(&before, right);
        let mut after = Overlay {
            dpi: 144,
            ..Default::default()
        };
        saved.apply(&mut after, left);
        after.fit(left);
        assert_eq!(after.width, 1280);
        assert_eq!(after.x, -1280);
        assert!(after.y >= left.top && after.y + after.height() <= left.bottom);
        assert_eq!(after.font, 20);
        assert!(after.expanded && after.opaque && !after.locked);
        // Unplugging the left display, or a very small desktop, must not
        // leave even a large expanded surface inaccessible.
        let small = RECT {
            left: 0,
            top: 32,
            right: 798,
            bottom: 416,
        };
        after.fit(small);
        assert_eq!(
            (after.x, after.y, after.width, after.height()),
            (0, 32, 798, 384)
        );
        let mut reopened = Overlay {
            dpi: 96,
            ..Default::default()
        };
        saved.apply(&mut reopened, right);
        reopened.fit(right);
        assert_eq!((reopened.x, reopened.y, reopened.width), (2120, 480, 880));
    }
}
