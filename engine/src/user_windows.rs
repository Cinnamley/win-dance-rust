//! Opt-in controller for moving visible user desktop windows alongside a chart.
//! Skips shell classes, our own PID, tiny, minimized and maximized windows.
//! Requests restoration on slot release and exit.

use crate::choreo::WindowRect;
use std::time::Duration;
use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM, RECT};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetWindowRect, GetWindowTextLengthW, GetWindowThreadProcessId,
    IsIconic, IsWindowVisible, IsZoomed, SetWindowPos, SWP_ASYNCWINDOWPOS, SWP_NOACTIVATE,
    SWP_NOOWNERZORDER, SWP_NOSIZE, SWP_NOZORDER,
};

struct CapturedWindow {
    hwnd: HWND,
    pid: u32,
    original: RECT,
    last: Option<Target>,
}

// Keep movement locked to rendered frames. Spread expensive resizes over
// different frames so Explorer windows don't all relayout at once.
#[derive(Default)]
struct Pacing {
    frame: usize,
    average_ms: f64,
    fast: bool,
    loaded: bool,
}

impl Pacing {
    fn advance(&mut self, elapsed: Duration) {
        self.frame = self.frame.wrapping_add(1);
        let ms = elapsed.as_secs_f64() * 1000.0;
        if ms > 250.0 || ms == 0.0 {
            return;
        } // pause or startup
        if self.average_ms == 0.0 {
            self.average_ms = ms;
        } else {
            self.average_ms += (ms.min(60.0) - self.average_ms) * 0.15;
        }
        // Hysteresis prevents oscillation near a threshold.
        self.fast = self.average_ms < if self.fast { 14.0 } else { 12.5 };
        self.loaded = self.average_ms > if self.loaded { 19.0 } else { 22.0 };
    }

    fn due(&self, slot: usize) -> (bool, bool) {
        let phase = self.frame.wrapping_add(slot);
        let stride = if self.fast {
            4
        } else if self.loaded && self.average_ms < 40.0 {
            3
        } else {
            2
        };
        (!self.fast || phase % 2 == 0, phase % stride == 0)
    }
}

#[derive(Default)]
pub struct UserWindowController {
    pacing: Pacing,
    windows: Vec<CapturedWindow>,
}

impl UserWindowController {
    pub fn disabled() -> Self {
        Self::default()
    }

    pub fn capture(max_count: usize) -> Self {
        struct Ctx {
            my_pid: u32,
            max_count: usize,
            found: Vec<CapturedWindow>,
        }
        unsafe extern "system" fn enum_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
            let ctx = &mut *(lparam as *mut Ctx);
            if ctx.found.len() >= ctx.max_count {
                return 0;
            }
            if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 || IsZoomed(hwnd) != 0 {
                return 1;
            }
            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, &mut pid);
            if pid == 0 || pid == ctx.my_pid {
                return 1;
            }
            if GetWindowTextLengthW(hwnd) == 0 {
                return 1;
            }
            let mut cls_buf = [0u16; 128];
            let len = GetClassNameW(hwnd, cls_buf.as_mut_ptr(), cls_buf.len() as i32);
            if len <= 0 {
                return 1;
            }
            let cls = String::from_utf16_lossy(&cls_buf[..len as usize]);
            if matches!(
                cls.as_str(),
                "Shell_TrayWnd"
                    | "Shell_SecondaryTrayWnd"
                    | "Progman"
                    | "WorkerW"
                    | "Windows.UI.Core.CoreWindow"
                    | "TaskListThumbnailWnd"
                    | "MultitaskingViewFrame"
                    | "NotifyIconOverflowWindow"
            ) {
                return 1;
            }
            let mut r = RECT {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            if GetWindowRect(hwnd, &mut r) == 0 {
                return 1;
            }
            let w = r.right - r.left;
            let h = r.bottom - r.top;
            if w < 180 || h < 120 {
                return 1;
            }
            ctx.found.push(CapturedWindow {
                hwnd,
                pid,
                original: r,
                last: None,
            });
            1
        }

        let mut ctx = Ctx {
            my_pid: std::process::id(),
            max_count,
            found: Vec::new(),
        };
        unsafe {
            EnumWindows(Some(enum_cb), &mut ctx as *mut _ as LPARAM);
        }
        Self {
            windows: ctx.found,
            pacing: Pacing::default(),
        }
    }

    pub fn begin_frame(&mut self, elapsed: Duration) {
        if !self.windows.is_empty() {
            self.pacing.advance(elapsed);
        }
    }

    pub fn count(&self) -> usize {
        self.windows.len()
    }

    pub fn apply_slot(&mut self, slot: usize, rect: Option<WindowRect>, sw: i32, sh: i32) {
        let Some(cw) = self.windows.get_mut(slot) else {
            return;
        };
        match rect {
            Some(r) => cw.update(Target::new(r, sw, sh), self.pacing.due(slot)),
            None => cw.restore(),
        }
    }

    pub fn restore_all(&mut self) {
        for cw in &mut self.windows {
            cw.restore();
        }
    }
}

const FLAGS: u32 = SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_ASYNCWINDOWPOS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Target {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    outside: bool,
}

impl Target {
    fn new(r: WindowRect, sw: i32, sh: i32) -> Self {
        let (rw, rh) = (r.w as i32, r.h as i32);
        let w = rw.clamp(120, sw.max(120));
        let h = rh.clamp(80, sh.max(80));
        // Align trailing edges when the minimum size exceeds the chart size.
        let x = if r.x < 0 {
            r.x.saturating_add((rw - w).min(0))
        } else {
            r.x
        };
        let y = if r.y < 0 {
            r.y.saturating_add((rh - h).min(0))
        } else {
            r.y
        };
        Self {
            x,
            y,
            w,
            h,
            outside: x <= -w || y <= -h || x >= sw || y >= sh,
        }
    }

    fn plan(mut self, last: Option<Self>, move_due: bool, resize_due: bool) -> Option<(Self, u32)> {
        let Some(prev) = last else {
            return Some((self, FLAGS));
        };
        if self.outside && prev.outside {
            return None;
        }
        if !move_due && self.outside == prev.outside {
            return None;
        }
        if !resize_due && !self.outside && !prev.outside {
            // Keep the center on the chart path between resize frames.
            self.x = self.x.saturating_add((self.w - prev.w) / 2);
            self.y = self.y.saturating_add((self.h - prev.h) / 2);
            (self.w, self.h) = (prev.w, prev.h);
        }
        if self == prev {
            return None;
        }
        let same_size = (self.w, self.h) == (prev.w, prev.h);
        Some((self, if same_size { FLAGS | SWP_NOSIZE } else { FLAGS }))
    }
}

impl CapturedWindow {
    fn owned_by_original_process(&self) -> bool {
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(self.hwnd, &mut pid) != 0 && pid == self.pid }
    }

    fn update(&mut self, target: Target, (move_due, resize_due): (bool, bool)) {
        if target.outside && self.last.is_none() {
            return;
        }
        let Some((mut next, flags)) = target.plan(self.last, move_due, resize_due) else {
            return;
        };
        unsafe {
            if !self.owned_by_original_process()
                || IsIconic(self.hwnd) != 0
                || IsZoomed(self.hwnd) != 0
            {
                return;
            }
            // Explorer can enforce larger minimum dimensions than requested.
            if next.outside {
                let mut actual = self.original;
                if GetWindowRect(self.hwnd, &mut actual) != 0 {
                    if next.x <= -next.w {
                        next.x = next.x.min(actual.left - actual.right);
                    }
                    if next.y <= -next.h {
                        next.y = next.y.min(actual.top - actual.bottom);
                    }
                }
            }
            if SetWindowPos(
                self.hwnd,
                std::ptr::null_mut(),
                next.x,
                next.y,
                next.w,
                next.h,
                flags,
            ) != 0
            {
                self.last = Some(next);
            }
        }
    }

    fn restore(&mut self) {
        if self.last.is_none() || !self.owned_by_original_process() {
            return;
        }
        let r = self.original;
        unsafe {
            if SetWindowPos(
                self.hwnd,
                std::ptr::null_mut(),
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                FLAGS,
            ) != 0
            {
                self.last = None;
            }
        }
    }
}

impl Drop for UserWindowController {
    fn drop(&mut self) {
        self.restore_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, WS_POPUP};

    fn rect(x: i32, y: i32) -> WindowRect {
        WindowRect {
            x,
            y,
            w: 320,
            h: 200,
        }
    }

    #[test]
    fn adaptive_pacing_keeps_low_fps_motion_and_spreads_resizes() {
        let mut p = Pacing::default();
        for (fps, moves, sizes) in [
            (120, 6, 3),
            (60, 12, 6),
            (35, 12, 4),
            (20, 12, 6),
            (60, 12, 6),
        ] {
            let dt = Duration::from_secs_f64(1.0 / fps as f64);
            for _ in 0..60 {
                p.advance(dt);
            }
            let mut totals = [(0, 0); 7];
            for _ in 0..12 {
                p.advance(dt);
                let mut resized = 0;
                for (slot, total) in totals.iter_mut().enumerate() {
                    let (m, r) = p.due(slot);
                    assert!(!r || m);
                    total.0 += m as usize;
                    total.1 += r as usize;
                    resized += r as usize;
                }
                assert!(resized <= 4);
            }
            assert_eq!(totals, [(moves, sizes); 7]);
        }
    }

    #[test]
    fn skip_duplicates_and_defer_resize_without_blocking_motion() {
        let prev = Target::new(rect(10, 10), 1280, 720);
        assert!(prev.plan(Some(prev), true, true).is_none());
        let mut next = prev;
        next.x = -75;
        next.w = 400;
        assert!(next.plan(Some(prev), false, false).is_none());
        let (moved, flags) = next.plan(Some(prev), true, false).unwrap();
        assert_eq!((moved.x, moved.w), (-35, 320));
        assert_ne!(flags & SWP_NOSIZE, 0);
        assert_ne!(flags & SWP_ASYNCWINDOWPOS, 0);
        assert_eq!(next.plan(Some(moved), true, true), Some((next, FLAGS)));
    }

    #[test]
    fn seven_hidden_windows_exit_reenter_and_restore() {
        unsafe {
            let mut ctrl = UserWindowController::disabled();
            let null = std::ptr::null_mut();
            for i in 0..7 {
                let hwnd = CreateWindowExW(
                    0,
                    windows_sys::w!("STATIC"),
                    std::ptr::null(),
                    WS_POPUP,
                    100 + i,
                    100,
                    420,
                    300,
                    null,
                    null,
                    null,
                    null,
                );
                assert!(!hwnd.is_null());
                let mut original = std::mem::zeroed();
                assert_ne!(GetWindowRect(hwnd, &mut original), 0);
                ctrl.windows.push(CapturedWindow {
                    hwnd,
                    original,
                    pid: std::process::id(),
                    last: None,
                });
            }
            for (x, y) in [(-320, 30), (1280, 30), (30, -200), (30, 720)] {
                for i in 0..7 {
                    for r in [rect(-80, 30), rect(x, y), rect(40, 50)] {
                        ctrl.apply_slot(i, Some(r), 1280, 720);
                        let mut actual = std::mem::zeroed();
                        assert_ne!(GetWindowRect(ctrl.windows[i].hwnd, &mut actual), 0);
                        assert_eq!((actual.left, actual.top), (r.x, r.y));
                    }
                    ctrl.apply_slot(i, None, 1280, 720);
                }
            }
            for i in 0..7 {
                ctrl.apply_slot(i, Some(rect(50, 50)), 1280, 720);
            }
            ctrl.restore_all();
            for cw in &ctrl.windows {
                let mut r = std::mem::zeroed();
                assert_ne!(GetWindowRect(cw.hwnd, &mut r), 0);
                let o = cw.original;
                assert_eq!(
                    (r.left, r.top, r.right, r.bottom),
                    (o.left, o.top, o.right, o.bottom)
                );
                DestroyWindow(cw.hwnd);
            }
        }
    }
}
