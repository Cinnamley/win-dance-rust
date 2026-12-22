#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assets;
mod deco;
mod audio;
mod meter;
mod tech;
mod native;
mod chart;
mod choreo;
mod easing;
mod engine;
mod gpu;
mod menu;
mod text;
mod user_windows;

use audio::AudioPlayer;
use engine::{GameEngine, NUM_ROOMS, NUM_WINDOWS};
use gpu::{GpuRenderer, WindowGpu, ROOM_H, ROOM_W};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;
use windows_sys::Win32::Foundation::{HWND, POINT, SIZE};
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, ReleaseDC, SelectObject,
    AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, DIB_RGB_COLORS,
    HBITMAP,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    BeginDeferWindowPos, DeferWindowPos, EndDeferWindowPos, GetSystemMetrics, GetWindowLongPtrW,
    SetWindowLongPtrW, SetWindowPos, UpdateLayeredWindow, GWL_EXSTYLE, SM_CXSCREEN, SM_CYSCREEN,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOOWNERZORDER, SWP_NOSIZE, SWP_NOZORDER, ULW_ALPHA,
    WS_EX_LAYERED, WS_EX_TRANSPARENT,
};
use winit::application::ApplicationHandler;
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowAttributes, WindowId};

mod map;

fn hwnd_of(window: &Window) -> Option<HWND> {
    let handle = window.window_handle().ok()?;
    match handle.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get() as HWND),
        _ => None,
    }
}

fn set_window_layered(window: &Window, layered: bool) {
    if let Some(hwnd) = hwnd_of(window) {
        unsafe {
            let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            if layered {
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex | (WS_EX_LAYERED as isize));
            } else {
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex & !(WS_EX_LAYERED as isize));
            }
        }
    }
}

struct LayeredDib {
    w: u32,
    h: u32,
    hbmp: HBITMAP,
    bits: *mut u8,
}

impl LayeredDib {
    fn ensure(&mut self, w: u32, h: u32) -> bool {
        let w = w.max(1);
        let h = h.max(1);
        if self.w == w && self.h == h && !self.hbmp.is_null() && !self.bits.is_null() {
            return true;
        }
        unsafe {
            if !self.hbmp.is_null() {
                DeleteObject(self.hbmp as _);
                self.hbmp = std::ptr::null_mut();
                self.bits = std::ptr::null_mut();
            }
            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w as i32,
                    biHeight: -(h as i32), // top-down DIB
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB,
                    biSizeImage: 0,
                    biXPelsPerMeter: 0,
                    biYPelsPerMeter: 0,
                    biClrUsed: 0,
                    biClrImportant: 0,
                },
                bmiColors: [std::mem::zeroed(); 1],
            };
            let mut bits: *mut std::ffi::c_void = std::ptr::null_mut();
            let hdc = GetDC(std::ptr::null_mut());
            let hbmp = CreateDIBSection(
                hdc,
                &bmi,
                DIB_RGB_COLORS,
                &mut bits,
                std::ptr::null_mut(),
                0,
            );
            ReleaseDC(std::ptr::null_mut(), hdc);
            if hbmp.is_null() || bits.is_null() {
                return false;
            }
            self.w = w;
            self.h = h;
            self.hbmp = hbmp;
            self.bits = bits as *mut u8;
        }
        true
    }
}

impl Drop for LayeredDib {
    fn drop(&mut self) {
        if !self.hbmp.is_null() {
            unsafe {
                DeleteObject(self.hbmp as _);
            }
        }
    }
}

// Readback is already premultiplied. Keep alpha unchanged, including antialiased edges.
fn scale_overlay(
    dst: &mut [u32], dw: usize, src: &[u8], sw: usize, sh: usize,
    [left, top, width, height]: [i32; 4],
) {
    if src.len() != sw * sh * 4 || sw == 0 || sh == 0 || width <= 0 || height <= 0 {
        dst.fill(0);
        return;
    }
    // Crop in destination space, leaving pixels outside the room transparent.
    let x0 = left.clamp(0, dw as i32) as usize;
    let x1 = (left + width).clamp(0, dw as i32) as usize;
    let columns: Vec<_> = (x0..x1)
        .map(|x| 4 * ((2 * (x as i32 - left) as usize + 1) * sw / (2 * width as usize)))
        .collect();
    let mut previous = None;
    for y in 0..dst.len() / dw {
        let dy = y as i32 - top;
        if dy < 0 || dy >= height {
            dst[y * dw..(y + 1) * dw].fill(0);
            continue;
        }
        let start = 4 * ((2 * dy as usize + 1) * sh / (2 * height as usize)) * sw;
        // Upscaling to fullscreen often repeats each scanline several times.
        if previous == Some(start) {
            dst.copy_within((y - 1) * dw..y * dw, y * dw);
            continue;
        }
        previous = Some(start);
        let row = &mut dst[y * dw..(y + 1) * dw];
        row[..x0].fill(0);
        row[x1..].fill(0);
        let source = &src[start..start + sw * 4];
        for (pixel, &k) in row[x0..x1].iter_mut().zip(&columns) {
            let a = source[k + 3];
            *pixel = u32::from_le_bytes([
                source[k].min(a), source[k + 1].min(a), source[k + 2].min(a), a,
            ]);
        }
    }
}

fn present_layered(
    window: &Window,
    dib: &mut LayeredDib,
    x: i32,
    y: i32,
    w: u32,
    h: u32,
    src_bgra: &[u8],
    projection: [i32; 4],
) -> bool {
    let Some(hwnd) = hwnd_of(window) else {
        return false;
    };
    if !dib.ensure(w, h) {
        return false;
    }
    unsafe {
        let dst = std::slice::from_raw_parts_mut(dib.bits.cast::<u32>(), w as usize * h as usize);
        scale_overlay(
            dst,
            w as usize,
            src_bgra,
            ROOM_W as usize,
            ROOM_H as usize,
            projection,
        );
        let screen_dc = GetDC(std::ptr::null_mut());
        let mem_dc = CreateCompatibleDC(screen_dc);
        let old = SelectObject(mem_dc, dib.hbmp as _);
        let pt_dst = POINT { x, y };
        let sz = SIZE {
            cx: w as i32,
            cy: h as i32,
        };
        let pt_src = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let ok = UpdateLayeredWindow(
            hwnd, screen_dc, &pt_dst, &sz, mem_dc, &pt_src, 0, &blend, ULW_ALPHA,
        );
        SelectObject(mem_dc, old);
        DeleteDC(mem_dc);
        ReleaseDC(std::ptr::null_mut(), screen_dc);
        ok != 0
    }
}

fn bring_to_top_no_activate(window: &Window) {
    if let Some(hwnd) = hwnd_of(window) {
        unsafe {
            SetWindowPos(
                hwnd,
                std::ptr::null_mut(),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }
}

fn display_rect(d: &mut choreo::WindowDancer, now: f64, backdrop: bool) -> choreo::WindowRect {
    let mut r = d.update(now);
    if d.id == 0 && backdrop {
        r.x = 0;
        r.y = 0;
        r.w = d.screen_res[0].round() as u32;
        r.h = d.screen_res[1].round() as u32;
    }
    if !d.uses_overlay() {
        // Keep the native caption and control box intact at small scales.
        let (w, h) = (r.w.max(170), r.h.max(54));
        r.x -= (w - r.w) as i32 / 2;
        r.y -= (h - r.h) as i32 / 2;
        r.w = w;
        r.h = h;
    }
    r
}

fn configure_caption(window: &Window, transparent: bool) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    let Some(hwnd) = hwnd_of(window) else {
        return false;
    };
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
        if style & WS_CAPTION != WS_CAPTION || style & WS_SYSMENU == 0 {
            return false;
        }
        // Native frame stays visible. The untouched filter background is a color key.
        SetLayeredWindowAttributes(hwnd, 0, 255, if transparent { LWA_COLORKEY } else { LWA_ALPHA }) != 0
    }
}

// SetWindowPos takes outer dimensions. Keep the chart rectangle for the client
// so a title bar cannot cover the first line in a short lyric window.
fn framed_rect(hwnd: HWND, r: &choreo::WindowRect) -> (i32, i32, u32, u32) {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{AdjustWindowRectEx, GWL_STYLE};
    let mut bounds = RECT { left: 0, top: 0, right: r.w as i32, bottom: r.h as i32 };
    unsafe {
        AdjustWindowRectEx(&mut bounds, GetWindowLongPtrW(hwnd, GWL_STYLE) as u32,
            0, GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32);
    }
    (r.x + bounds.left, r.y + bounds.top,
        (bounds.right - bounds.left) as u32, (bounds.bottom - bounds.top) as u32)
}

// Project the room at a uniform scale. GDI clips the result to this window's client.
fn room_projection(d: &choreo::WindowDancer, camera: &engine::CameraState,
                   now: f64, cw: i32, ch: i32, backdrop: bool) -> [i32; 4] {
    // Compose the room camera with the window viewport in a single resample.
    let [bw, bh] = d.base_view_size;
    // The backdrop client follows the monitor, while ordinary clients
    // follow the chart. Keep camera zoom and position after fitting.
    let viewport = if d.id == 0 && backdrop {
        (cw as f64 / bw).max(ch as f64 / bh)
    } else {
        d.viewport_zoom(now)
    };
    let zoom = camera.zoom.get(now).max(0.01);
    let w = (bw * viewport * zoom).round().max(1.0);
    let h = (bh * viewport * zoom).round().max(1.0);
    let x = cw as f64 * 0.5 - camera.x.get(now) * 0.01 * w
        - d.cam_pos_x.get(now) * bw * viewport;
    let y = ch as f64 * 0.5 - (1.0 - camera.y.get(now) * 0.01) * h
        + d.cam_pos_y.get(now) * bh * viewport;
    [x.round() as i32, y.round() as i32, w as i32, h as i32]
}

// Color-keyed clients reserve RGB zero for fully transparent pixels. Keep
// black flashes and outlines visible without modifying the shared alpha buffer.
#[derive(Default)]
struct KeyedRoom {
    revision: Option<u64>,
    pixels: Vec<u8>,
}

impl KeyedRoom {
    fn prepare(&mut self, src: &[u8], revision: u64) -> &[u8] {
        if self.revision != Some(revision) {
            self.pixels.resize(src.len(), 0);
            self.pixels.copy_from_slice(src);
            for px in self.pixels.chunks_exact_mut(4) {
                if px[3] != 0 && (px[0] | px[1] | px[2]) == 0 {
                    px[0] = 1;
                }
            }
            self.revision = Some(revision);
        }
        &self.pixels
    }
}

fn paint_client(window: &Window, pixels: &[u8], d: &choreo::WindowDancer, camera: &engine::CameraState, now: f64) -> bool {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::Graphics::Gdi::{StretchDIBits, SRCCOPY};
    use windows_sys::Win32::UI::WindowsAndMessaging::GetClientRect;
    let Some(hwnd) = hwnd_of(window) else {
        return false;
    };
    if pixels.len() != (ROOM_W * ROOM_H * 4) as usize {
        return false;
    }
    unsafe {
        let mut rect: RECT = std::mem::zeroed();
        if GetClientRect(hwnd, &mut rect) == 0 || rect.right <= 0 || rect.bottom <= 0 {
            return false;
        }
        let dc = GetDC(hwnd);
        if dc.is_null() {
            return false;
        }
        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = ROOM_W as i32;
        info.bmiHeader.biHeight = -(ROOM_H as i32);
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        info.bmiHeader.biCompression = BI_RGB;
        let [x, y, w, h] = room_projection(d, camera, now, rect.right, rect.bottom, false);
        // Clear only uncovered strips to the transparent color key.
        use windows_sys::Win32::Graphics::Gdi::{PatBlt, BLACKNESS};
        for (left, top, width, height) in [
            (0, 0, x, rect.bottom),
            (x + w, 0, rect.right - x - w, rect.bottom),
            (0, 0, rect.right, y),
            (0, y + h, rect.right, rect.bottom - y - h),
        ] {
            if width > 0 && height > 0 {
                PatBlt(dc, left, top, width, height, BLACKNESS);
            }
        }
        let rows = StretchDIBits(
            dc,
            x,
            y,
            w,
            h,
            0,
            0,
            ROOM_W as i32,
            ROOM_H as i32,
            pixels.as_ptr().cast(),
            &info,
            DIB_RGB_COLORS,
            SRCCOPY,
        );
        ReleaseDC(hwnd, dc);
        rows != -1
    }
}

fn paint_image_client(window: &Window, bgra: &[u8], img_w: u32, img_h: u32) -> bool {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::Graphics::Gdi::{StretchDIBits, SRCCOPY, SetStretchBltMode, HALFTONE, SetBrushOrgEx};
    use windows_sys::Win32::UI::WindowsAndMessaging::GetClientRect;
    let Some(hwnd) = hwnd_of(window) else {
        return false;
    };
    unsafe {
        let mut rect: RECT = std::mem::zeroed();
        if GetClientRect(hwnd, &mut rect) == 0 || rect.right <= 0 || rect.bottom <= 0 {
            return false;
        }
        let dc = GetDC(hwnd);
        if dc.is_null() {
            return false;
        }
        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = img_w as i32;
        info.bmiHeader.biHeight = -(img_h as i32);
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        info.bmiHeader.biCompression = BI_RGB;
        let [sx, sy, sw, sh] = assets::fill_crop(img_w, img_h, rect.right as u32, rect.bottom as u32);
        SetStretchBltMode(dc, HALFTONE);
        SetBrushOrgEx(dc, 0, 0, std::ptr::null_mut());
        let rows = StretchDIBits(
            dc, 0, 0, rect.right, rect.bottom,
            sx, sy, sw, sh,
            bgra.as_ptr().cast(),
            &info,
            DIB_RGB_COLORS,
            SRCCOPY,
        );
        ReleaseDC(hwnd, dc);
        rows > 0
    }
}

// A photo belongs to the chart window itself. Its position, frame, visibility
// and z-order are handled by the same sync_windows pass as desktop control.
struct SlotPhoto {
    bgra: Vec<u8>,
    size: (u32, u32),
    path: std::path::PathBuf,
    until: f64,
}

impl SlotPhoto {
    fn new(img: &assets::LoadedImage, until: f64) -> Self {
        let mut bgra = assets::raster_image_bgra(img, img.w, img.h, 1.0);
        // Reserve the native transparent color key for actual transparent pixels.
        for (dst, src) in bgra.chunks_exact_mut(4).zip(img.rgba.chunks_exact(4)) {
            if src[3] != 0 && dst[..3] == [0, 0, 0] { dst[0] = 1; }
        }
        Self { bgra, size: (img.w, img.h), path: img.path.clone(), until }
    }
}

struct WinState {
    window: Arc<Window>,
    dib: LayeredDib,
    last_visible: bool,
    ready: bool,
    last_transparent: bool,
    last_frameless: bool,
    saved_frame: u32,
    last_overlay: Option<(usize, u64, u32, u32, [i32; 4])>,
    overlay_xy: (i32, i32),
    last_title: String,
    last_rect: (i32, i32, u32, u32),
}

impl WinState {
    fn switch_frame(&mut self, frameless: bool) {
        use windows_sys::Win32::UI::WindowsAndMessaging::*;
        let Some(hwnd) = hwnd_of(&self.window) else { return };
        // winit can retain WS_BORDER even with decorations disabled. Strip the
        // entire native frame, preserving the current visibility and clipping flags.
        let mask = WS_CAPTION | WS_THICKFRAME | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX | WS_POPUP;
        unsafe {
            let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
            let frame = if frameless {
                self.saved_frame = style & mask;
                WS_POPUP
            } else {
                self.saved_frame
            };
            SetWindowLongPtrW(hwnd, GWL_STYLE, ((style & !mask) | frame) as isize);
            // Layered overlays pass clicks through even on fully opaque artwork.
            // Remove the flag when this slot returns to a native caption.
            let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let pass = WS_EX_TRANSPARENT as isize;
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, if frameless { ex | pass } else { ex & !pass });
            SetWindowPos(hwnd, std::ptr::null_mut(), 0, 0, 0, 0,
                SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        }
    }

    fn hide_native(&mut self) {
        // ShowWindow bypasses winit's visibility cache, so use its matching Win32 hide.
        if let Some(hwnd) = hwnd_of(&self.window) {
            use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};
            unsafe { ShowWindow(hwnd, SW_HIDE); }
        } else {
            self.window.set_visible(false);
        }
        self.last_visible = false;
        self.ready = false;
    }
}

struct App {
    smoke: bool,
    engine: GameEngine,
    audio: AudioPlayer,
    renderer: Option<GpuRenderer>,
    wins: Vec<WinState>,
    win_gpus: Vec<WindowGpu>,
    layered_rooms: [Option<Vec<u8>>; NUM_ROOMS],
    keyed_rooms: [KeyedRoom; NUM_ROOMS],
    id_map: HashMap<WindowId, usize>,
    started_at: Instant,
    last_frame: Instant,
    alpha_probe: Option<(usize, usize, usize)>,
    frames_rendered: u64,
    failures: u64,
    presented: u64,
    overlay_frames: u64,
    style_errors: u64,
    flash_frames: u64,
    glitch_frames: u64,
    images: HashMap<String, (u32, u32, Vec<u8>)>,
    asset_lib: assets::AssetLibrary,
    fx: usize,
    tech: tech::Track,
    reactive: bool,
    bands: [f32;3],
    photo_mode: bool,
    photo_eligible: [bool; NUM_WINDOWS],
    photos: [Option<SlotPhoto>; NUM_WINDOWS],
    photo_frames: usize,
    photo_moves: usize,
    photo_resizes: usize,
    photo_swaps: usize,
    last_photo_rect: [Option<(i32, i32, u32, u32)>; NUM_WINDOWS],
    images_shown: usize,
    user_win_ctrl: user_windows::UserWindowController,
    screen_w: i32,
    screen_h: i32,
}

impl App {
    fn new(
        smoke: bool,
        chart: chart::Chart,
        music: Vec<u8>,
        screen_w: f64,
        screen_h: f64,
        asset_lib: assets::AssetLibrary,
        user_win_ctrl: user_windows::UserWindowController,
    ) -> Self {
        let vol = chart.volume as f32;
        let images = HashMap::new();
        let engine = GameEngine::new(chart, screen_w, screen_h);
        let audio = AudioPlayer::start(music, vol, smoke);
        let now = Instant::now();
        Self {
            smoke,
            engine,
            audio,
            renderer: None,
            wins: Vec::new(),
            win_gpus: Vec::new(),
            layered_rooms: std::array::from_fn(|_| None),
            keyed_rooms: std::array::from_fn(|_| KeyedRoom::default()),
            id_map: HashMap::new(),
            started_at: now,
            last_frame: now,
            alpha_probe: None,
            frames_rendered: 0,
            failures: 0,
            presented: 0,
            overlay_frames: 0,
            style_errors: 0,
            flash_frames: 0,
            glitch_frames: 0,
            images,
            asset_lib,
            fx: 0,
            tech: tech::Track::default(),
            reactive: std::env::args().any(|a| a == "--reactive"),
            bands: [0.;3],
            photo_mode: false,
            photo_eligible: [false; NUM_WINDOWS],
            photos: std::array::from_fn(|_| None),
            photo_frames: 0,
            photo_moves: 0,
            photo_resizes: 0,
            photo_swaps: 0,
            last_photo_rect: [None; NUM_WINDOWS],
            images_shown: 0,
            user_win_ctrl,
            screen_w: screen_w as i32,
            screen_h: screen_h as i32,
        }
    }

    fn sync_photos(&mut self, now: f64) {
        if self.asset_lib.is_empty() {
            self.engine.pending_images.clear();
            return;
        }
        let eligible = &mut self.photo_eligible;
        for (i, w) in self.engine.windows.iter().enumerate().skip(1) {
            // Keep frameless graphics and timed lyric windows intact.
            let room = w.room_index.clamp(0, NUM_ROOMS as i32 - 1) as usize;
            eligible[i] = w.should_present() && !w.uses_overlay()
                && !self.engine.room_texts(room).any(|t| {
                    let label = matches!(t.mode, chart::FloatingTextMode::Never) && t.total_steps == 1;
                    !label && t.alpha(now) > 0.004
                });
            if !w.visible || self.photos[i].as_ref().is_some_and(|p| p.until <= now) {
                self.photos[i] = None;
                self.last_photo_rect[i] = None;
            }
        }
        // A cue changes the nearest dancer's photo, never its trajectory.
        let mut changed = [false; NUM_WINDOWS];
        let mut deferred = Vec::new();
        for cue in self.engine.pending_images.drain(..) {
            if now >= cue.end_sec { continue; }
            let x = cue.pos[0] * self.screen_w as f64 / 100.0;
            let y = (100.0 - cue.pos[1]) * self.screen_h as f64 / 100.0;
            let distance = |i: usize| {
                let (l, t, w, h) = self.wins[i].last_rect;
                (l as f64 + w as f64 / 2.0 - x).hypot(t as f64 + h as f64 / 2.0 - y)
            };
            let Some(i) = (1..NUM_WINDOWS).filter(|&i| eligible[i] && !changed[i])
                .min_by(|&a, &b| distance(a).total_cmp(&distance(b))) else {
                    deferred.push(cue);
                    continue;
                };
            let old = self.photos[i].as_ref().map(|p| p.path.as_path());
            if let Some(img) = self.asset_lib.pick_different(Some(&cue.source), old) {
                let until = if self.photo_mode { f64::INFINITY } else { cue.end_sec };
                self.photos[i] = Some(SlotPhoto::new(img, until));
                self.images_shown += 1;
                self.photo_swaps += 1;
                changed[i] = true;
            } else {
                deferred.push(cue);
            }
        }
        self.engine.pending_images.extend(deferred);
        for i in 1..NUM_WINDOWS {
            if !eligible[i] { continue; }
            if self.photo_mode && self.photos[i].is_none() {
                let previous = self.photos[..i].iter().rev().flatten().next().map(|p| p.path.as_path());
                if let Some(img) = self.asset_lib.pick_different(None, previous) {
                    self.photos[i] = Some(SlotPhoto::new(img, f64::INFINITY));
                    self.images_shown += 1;
                }
            }
            if self.photos[i].is_some() {
                let rect = self.wins[i].last_rect;
                if let Some(old) = self.last_photo_rect[i] {
                    self.photo_moves += ((rect.0, rect.1) != (old.0, old.1)) as usize;
                    self.photo_resizes += ((rect.2, rect.3) != (old.2, old.3)) as usize;
                }
                self.last_photo_rect[i] = Some(rect);
            }
        }
    }

    fn sync_windows(&mut self) {
        let Some(_renderer) = self.renderer.as_ref() else {
            return;
        };
        let now = self.engine.now_sec;
        let mut moves: Vec<(HWND, i32, i32, u32, u32, bool)> = Vec::with_capacity(NUM_WINDOWS);
        let mut to_show: Vec<usize> = Vec::new();
        for i in 0..NUM_WINDOWS {
            let d = &mut self.engine.windows[i];
            let mut rect = display_rect(d, now, self.engine.backdrop);
            if !d.uses_overlay() && !(i == 0 && self.engine.backdrop) && !(i > 0 && i <= self.user_win_ctrl.count()) {
                let scale = d.screen_res[1] as f32 / 1080.;
                rect.y -= (self.bands[0] * 28. * scale).round() as i32;
                let sign = if i % 2 == 0 { 1. } else { -1. };
                rect.x += (sign * self.bands[1] * 9. * scale).round() as i32;
            }
            let ws = &mut self.wins[i];

            let transparent = d.is_transparent();
            let alpha_changed = transparent != ws.last_transparent;
            if alpha_changed && !self.win_gpus[i].layered && !self.win_gpus[i].real_alpha {
                set_window_layered(&ws.window, transparent);
            }
            ws.last_transparent = transparent;
            let frameless = d.uses_overlay();
            let style_changed = frameless != ws.last_frameless;
            if style_changed {
                if ws.last_visible {
                    ws.hide_native();
                }
                // Clear the old color key before switching to UpdateLayeredWindow.
                if self.win_gpus[i].layered {
                    set_window_layered(&ws.window, false);
                }
                ws.switch_frame(frameless);
                if self.win_gpus[i].layered {
                    set_window_layered(&ws.window, true);

                }
                ws.ready = false;
                self.engine.reorder_dirty = true;
                ws.last_frameless = frameless;
            }
            if (style_changed || alpha_changed) && !frameless && self.win_gpus[i].layered
                && !configure_caption(&ws.window, transparent)
            {
                self.failures += 1;
            }
            if d.title != ws.last_title {
                ws.window.set_title(&d.title);
                ws.last_title = d.title.clone();
            }
            // External windows need the exit position even after render culling.
            if i > 0 && i <= self.user_win_ctrl.count() {
                self.user_win_ctrl.apply_slot(
                    i - 1, d.is_expanded().then_some(rect), self.screen_w, self.screen_h,
                );
            }
            let visible = d.should_present();
            if let Some(hwnd) = hwnd_of(&ws.window) {
                use windows_sys::Win32::UI::WindowsAndMessaging::IsWindowVisible;
                ws.last_visible = unsafe { IsWindowVisible(hwnd) != 0 };
            }
            if !visible {
                if ws.last_visible {
                    ws.hide_native();
                }
                ws.ready = false;
                continue;
            }
            let rkey = (rect.x, rect.y, rect.w, rect.h);
            if style_changed || !ws.last_visible || rkey != ws.last_rect {
                let size_changed =
                    style_changed || !ws.last_visible || (rect.w, rect.h) != (ws.last_rect.2, ws.last_rect.3);
                if let Some(hwnd) =
                    hwnd_of(&ws.window).filter(|_| !frameless || !self.win_gpus[i].layered)
                {
                    let (x, y, width, height) = if frameless { rkey } else { framed_rect(hwnd, &rect) };
                    moves.push((hwnd, x, y, width, height, size_changed));
                }
                ws.last_rect = rkey;
            }
            if !ws.last_visible {
                if !self.win_gpus[i].layered {
                    to_show.push(i);
                }
                self.engine.reorder_dirty = true;
            }
        }

        // Apply position & size synchronously BEFORE showing newly visible windows.
        // Note: SWP_ASYNCWINDOWPOS is invalid with DeferWindowPos for same-thread windows
        // and silently prevented window move/resize!
        if !moves.is_empty() {
            let mut deferred_ok = false;
            unsafe {
                let hdwp = BeginDeferWindowPos(moves.len() as i32);
                if !hdwp.is_null() {
                    let mut cur = hdwp;
                    for &(hwnd, x, y, w, h, size_changed) in &moves {
                        let mut flags = SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOOWNERZORDER;
                        if !size_changed {
                            flags |= SWP_NOSIZE;
                        }
                        cur = DeferWindowPos(
                            cur,
                            hwnd,
                            std::ptr::null_mut(),
                            x,
                            y,
                            w as i32,
                            h as i32,
                            flags,
                        );
                        if cur.is_null() {
                            break;
                        }
                    }
                    if !cur.is_null() && EndDeferWindowPos(cur) != 0 {
                        deferred_ok = true;
                    }
                }
                if !deferred_ok {
                    for &(hwnd, x, y, w, h, size_changed) in &moves {
                        let mut flags = SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOOWNERZORDER;
                        if !size_changed {
                            flags |= SWP_NOSIZE;
                        }
                        SetWindowPos(hwnd, std::ptr::null_mut(), x, y, w as i32, h as i32, flags);
                    }
                }
            }
        }

        for i in to_show {
            self.wins[i].window.set_visible(true);
            self.wins[i].last_visible = true;
        }
    }
    fn restore_order(&mut self) {
        if self.engine.reorder_dirty {
            self.engine.reorder_dirty = false;
            for &id in self.engine.ordered_windows().iter().rev() {
                if id < self.wins.len() && self.wins[id].last_visible {
                    bring_to_top_no_activate(&self.wins[id].window);
                }
            }
        }
    }

    fn report_and_exit(&mut self, event_loop: &ActiveEventLoop, msg: String) {
        self.user_win_ctrl.restore_all();
        self.audio.stop();
        if self.smoke || self.audio.last_error().is_some() {
            if let Ok(exe) = std::env::current_exe() {
                if let Some(dir) = exe.parent() {
                    let _ = std::fs::write(
                        dir.join(if self.smoke {
                            "standalone-test.txt"
                        } else {
                            "audio-error.txt"
                        }),
                        msg,
                    );
                }
            }
        }
        event_loop.exit();
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if !self.wins.is_empty() {
            return;
        }
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = match std::env::var("SS_BACKEND").as_deref() {
            Ok("dx12") => wgpu::Backends::DX12,
            Ok("vulkan") => wgpu::Backends::VULKAN,
            Ok("gl") => wgpu::Backends::GL,
            _ => wgpu::Backends::DX12 | wgpu::Backends::VULKAN,
        };
        let instance = wgpu::Instance::new(desc);

        let mut raw_windows = Vec::with_capacity(NUM_WINDOWS);
        let mut surfaces = Vec::with_capacity(NUM_WINDOWS);

        for i in 0..NUM_WINDOWS {
            let d = &mut self.engine.windows[i];
            let rect = display_rect(d, 0.0, self.engine.backdrop);
            let attrs = WindowAttributes::default()
                .with_title(self.engine.chart.title.clone())
                .with_decorations(true)
                .with_transparent(i == 0)
                .with_visible(false)
                .with_position(PhysicalPosition::new(rect.x, rect.y))
                .with_inner_size(PhysicalSize::new(rect.w, rect.h))
                .with_resizable(false);
            let w = Arc::new(event_loop.create_window(attrs).expect("create window"));
            let surface = instance
                .create_surface(w.clone())
                .expect("create wgpu surface");
            self.id_map.insert(w.id(), i);
            raw_windows.push((w, rect));
            surfaces.push(surface);
        }

        let renderer = GpuRenderer::new(
            instance,
            &surfaces[0],
            &self.engine.chart.decorations,
            &self.images,
        )
        .expect("init wgpu renderer");

        for (i, ((window, rect), surface)) in raw_windows
            .into_iter()
            .zip(surfaces.into_iter())
            .enumerate()
        {
            let gpu = renderer.create_window_gpu(surface, rect.w, rect.h);
            if gpu.layered {
                set_window_layered(&window, true);
            }
            if !self.engine.windows[i].uses_overlay() {
                if !configure_caption(&window, self.engine.windows[i].transparent) {
                    // Keep standard non-client controls if color keying is unavailable.
                    set_window_layered(&window, false);
                    window.set_decorations(true);
                    self.failures += 1;
                }
            }
            self.win_gpus.push(gpu);
            self.wins.push(WinState {
                window,
                dib: LayeredDib {
                    w: 0,
                    h: 0,
                    hbmp: std::ptr::null_mut(),
                    bits: std::ptr::null_mut(),
                },
                last_visible: false,
                ready: false,
                last_transparent: false,
                last_frameless: false,
                saved_frame: 0,
                last_overlay: None,
                overlay_xy: (0, 0),
                last_title: self.engine.chart.title.clone(),
                last_rect: (rect.x, rect.y, rect.w, rect.h),
            });
        }
        self.renderer = Some(renderer);
        self.started_at = Instant::now();
        self.last_frame = Instant::now();
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => self.report_and_exit(event_loop, "closed".into()),
            WindowEvent::KeyboardInput {
                event,
                is_synthetic: false,
                ..
            } => {
                if !event.repeat && event.state.is_pressed() && self.frames_rendered > 0 {
                    match event.physical_key {
                        PhysicalKey::Code(KeyCode::Escape) => {
                            self.report_and_exit(event_loop, "escape".into())
                        }
                        PhysicalKey::Code(KeyCode::Space) => self.audio.toggle_pause(),
                        PhysicalKey::Code(KeyCode::KeyF) => {
                            self.fx = (self.fx + 1) % menu::BACKDROPS.len();
                        }
                        PhysicalKey::Code(KeyCode::KeyD) => self.tech.hide_deco = !self.tech.hide_deco,
                        PhysicalKey::Code(KeyCode::KeyL) => self.tech.hide_lyrics = !self.tech.hide_lyrics,
                        PhysicalKey::Code(KeyCode::KeyR) => self.reactive = !self.reactive,
                        PhysicalKey::Code(KeyCode::KeyM) => self.audio.toggle_mute(),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        event_loop.set_control_flow(ControlFlow::Poll);

        if self.audio.is_ended() && !self.smoke {
            let err = self.audio.last_error().unwrap_or_default();
            self.report_and_exit(event_loop, format!("ended err={err}"));
            return;
        }

        if self.renderer.is_none() || event_loop.exiting() {
            return;
        }
        if self.frames_rendered > 0 && self.audio.is_paused() {
            event_loop.set_control_flow(ControlFlow::WaitUntil(
                Instant::now() + std::time::Duration::from_millis(100),
            ));
            return;
        }
        let next = self.last_frame + std::time::Duration::from_secs_f64(1.0 / 120.0);
        let now_inst = Instant::now();
        if now_inst < next {
            event_loop.set_control_flow(ControlFlow::WaitUntil(next));
            return;
        }
        self.user_win_ctrl.begin_frame(now_inst.duration_since(self.last_frame));
        self.last_frame = now_inst;

        let audio_t = self.audio.time_sec();
        let sim_t = if self.smoke {
            // Cover key VFX & multi-window sections rapidly in 9 seconds.
            let elapsed = self.started_at.elapsed().as_secs_f64();
            if elapsed > 9.0 {
                let info = self
                    .renderer
                    .as_ref()
                    .map(|r| r.backend_info())
                    .unwrap_or_default();
                let mode = self
                    .win_gpus
                    .first()
                    .map(|g| {
                        format!(
                            "layered={} presentations={} errors={} ready={}",
                            g.layered,
                            self.presented,
                            self.failures,
                            self.wins.iter().filter(|w| w.ready).count()
                        )
                    })
                    .unwrap_or_default();
                let captions = self
                    .wins
                    .iter()
                    .skip(1)
                    .filter(|ws| {
                        use windows_sys::Win32::UI::WindowsAndMessaging::*;
                        hwnd_of(&ws.window).is_some_and(|hwnd| unsafe {
                            let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
                            style & WS_CAPTION == WS_CAPTION && style & WS_SYSMENU != 0
                        })
                    })
                    .count();
                let msg = format!(
                    "smoke_ok alpha(clear,solid,total)={:?} captions={captions} overlay_frames={} style_errors={} flash_frames={} glitch_frames={} frames={} elapsed={:.2}s fps={:.1} audio={:.3} err={} peak_windows={} vfx_applied={} unknown_vfx={} events={}/{} gpu=\"{}\" mode={} photos={} photo_frames={} photo_moves={} photo_resizes={} photo_cues={}",
                    self.alpha_probe, self.overlay_frames, self.style_errors, self.flash_frames, self.glitch_frames, self.frames_rendered,
                    elapsed,
                    self.frames_rendered as f64 / elapsed.max(0.01),
                    audio_t,
                    self.audio.last_error().unwrap_or_default(),
                    self.engine.peak_windows,
                    self.engine.total_vfx_applied,
                    self.engine.chart.unknown_vfx.len(),
                    self.engine.cursor,
                    self.engine.chart.events.len(),
                    info,
                    mode, self.images_shown, self.photo_frames, self.photo_moves, self.photo_resizes, self.photo_swaps
                );
                self.report_and_exit(event_loop, msg);
                return;
            }
            if std::env::var_os("SS_REALTIME_TEST").is_some() {
                let bar = std::env::var("SS_SMOKE_START_BAR").ok()
                    .and_then(|s| s.parse::<u32>().ok()).unwrap_or(1);
                audio_t + bar.saturating_sub(1) as f64 * self.engine.chart.beats_per_bar * self.engine.crotchet + self.engine.chart.offset_sec
            } else {
                elapsed * 20.0
            }
        } else {
            audio_t
        };

        self.engine.update(sim_t);
        self.engine.lite_layout();
        self.bands = if self.reactive { self.audio.bands() } else { [0.;3] };
        self.sync_windows();
        self.sync_photos(sim_t);

        if let Some(renderer) = self.renderer.as_mut() {
            renderer.render_frame(&self.engine, self.fx, self.bands, &self.tech, &mut self.win_gpus, &mut self.layered_rooms);
            if self.smoke {
                for (ri, room) in self.engine.rooms.iter().enumerate() {
                    if !self.engine.windows.iter().any(|w| w.should_present() && w.room_index == ri as i32) {
                        continue;
                    }
                    let flash = room.bg_flash.rgba(sim_t)[3].max(room.fg_flash.rgba(sim_t)[3]);
                    let glitch = room.vfx.glitch_obstruction.get(sim_t);
                    if flash <= 0.002 && glitch <= 0.01 { continue; }
                    if let Some(pixels) = &self.layered_rooms[ri] {
                        self.flash_frames += (flash > 0.002 && pixels.chunks_exact(4).any(|px| px[3] > 0)) as u64;
                        self.glitch_frames += (glitch > 0.01 && pixels.chunks_exact(4).any(|px| {
                            px[3] > 32 && px[0].abs_diff(px[2]) > 24
                        })) as u64;
                    }
                }
            }
            // Present transparent windows via Win32 UpdateLayeredWindow (true 8-bit per-pixel alpha).
            for (i, w) in self.engine.windows.iter().enumerate() {
                if !w.should_present()
                    || (!self.win_gpus[i].layered
                        && (!w.is_transparent() || self.win_gpus[i].real_alpha))
                {
                    continue;
                }
                let ri = w.room_index.clamp(0, (NUM_ROOMS - 1) as i32) as usize;
                if let Some(ref bgra) = self.layered_rooms[ri] {
                    if i == 0
                        && self.smoke
                        && self.alpha_probe.is_none()
                        && sim_t >= 0.6
                        && !bgra.is_empty()
                    {
                        let clear = bgra.chunks_exact(4).filter(|p| p[3] == 0).count();
                        let solid = bgra.chunks_exact(4).filter(|p| p[3] == 255).count();
                        self.alpha_probe = Some((clear, solid, bgra.len() / 4));
                    }
                    let ws = &mut self.wins[i];
                    let (x, y, rw, rh) = ws.last_rect;
                    let photo = self.photos[i].as_ref().filter(|_| self.photo_eligible[i]);
                    ws.ready = if let Some(photo) = photo {
                        let ok = paint_image_client(&ws.window, &photo.bgra, photo.size.0, photo.size.1);
                        self.photo_frames += ok as usize;
                        ok
                    } else if !w.uses_overlay() {
                        let pixels = if w.is_transparent() {
                            self.keyed_rooms[ri].prepare(bgra, renderer.room_revision[ri])
                        } else {
                            bgra.as_slice()
                        };
                        paint_client(&ws.window, pixels, w, &self.engine.rooms[ri].camera, sim_t)
                    } else {
                        let projection = room_projection(w, &self.engine.rooms[ri].camera, sim_t, rw as i32, rh as i32, self.engine.backdrop);
                        let key = (ri, renderer.room_revision[ri], rw, rh, projection);
                        let reuse = ws.ready && ws.last_overlay == Some(key);
                        let ok = if reuse && ws.overlay_xy == (x, y) {
                            true
                        } else if reuse {
                            hwnd_of(&ws.window).is_some_and(|hwnd| unsafe {
                                SetWindowPos(hwnd, std::ptr::null_mut(), x, y, 0, 0,
                                    SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER) != 0
                            })
                        } else {
                            present_layered(&ws.window, &mut ws.dib, x, y, rw, rh, bgra, projection)
                        };
                        ws.last_overlay = ok.then_some(key);
                        ws.overlay_xy = (x, y);
                        ok
                    };
                    if ws.ready {
                        self.presented += 1;
                        if self.smoke {
                            use windows_sys::Win32::UI::WindowsAndMessaging::{GWL_STYLE, WS_CAPTION};
                            let valid = hwnd_of(&ws.window).is_some_and(|hwnd| unsafe {
                                let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
                                let borderless = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32 & WS_CAPTION == 0;
                                borderless == w.uses_overlay()
                                    && (ex & WS_EX_TRANSPARENT != 0) == w.uses_overlay()
                                    && (!w.uses_overlay() || ex & WS_EX_LAYERED != 0)
                            });
                            if !valid {
                                self.style_errors += 1;
                                self.failures += 1;
                            } else if i != 0 && w.uses_overlay() {
                                self.overlay_frames += 1;
                            }
                        }
                    } else {
                        self.failures += 1;
                    }
                    if !ws.ready {
                        if ws.last_visible {
                            ws.hide_native();
                        }
                        set_window_layered(&ws.window, false);
                        set_window_layered(&ws.window, true);
                        if !w.uses_overlay() {
                            configure_caption(&ws.window, w.is_transparent());
                        }
                    } else if !ws.last_visible
                        && !(self.smoke && std::env::var_os("SS_HIDDEN_TEST").is_some())
                    {
                        unsafe {
                            if let Some(hwnd) = hwnd_of(&ws.window) {
                                windows_sys::Win32::UI::WindowsAndMessaging::ShowWindow(
                                    hwnd,
                                    if !self.smoke && self.frames_rendered == 0 && i == 0 {
                                        windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOW
                                    } else {
                                        windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNOACTIVATE
                                    },
                                );
                            }
                        }
                        ws.last_visible = true;
                        self.engine.reorder_dirty = true;
                    }
                }
            }
            self.restore_order();
            if self.frames_rendered == 0 {
                self.started_at = Instant::now();
                self.audio.resume();
            }
            self.frames_rendered += 1;
        }
    }
}

fn run_headless_test(chart: chart::Chart) {
    let unresolved = chart.unresolved_tags.join(",");
    let total_events = chart.events.len();
    let total_vfx_events = chart.total_vfx_events;
    let unknown_vfx = chart.unknown_vfx.clone();
    let end_sec = chart.end_sec;

    let mut engine = GameEngine::new(chart, 1920.0, 1080.0);
    let mut raster = text::TextRasterizer::new();
    let mut frames = 0usize;
    let mut filtered_frames = 0usize;
    let mut t = 0.0;
    let mut last_raster_t = -1.0;
    while t <= end_sec + 1.0 {
        engine.update(t);
        engine.lite_layout();
        for w in &mut engine.windows {
            let r = w.update(t);
            assert!(r.w >= 1 && r.h >= 1);
        }
        if frames % 12 == 0 {
            for ri in 0..engine::NUM_ROOMS {
                if engine.rooms[ri].vfx.has_active_effect(t) {
                    filtered_frames += 1;
                }
            }
            if t - last_raster_t >= 4.0 {
                last_raster_t = t;
                for ri in 0..NUM_ROOMS {
                    let _ = raster.draw_room_texts(engine.room_texts(ri), t);
                }
            }
        }
        t += 1.0 / 60.0;
        frames += 1;
    }

    let msg = format!(
        "headless_ok title={:?} bpm={} beats_per_bar={} unresolved_tags=[{}] frames={} filtered_frames={} peak_windows={} moves={} effects={} vfx_events={} vfx_applied={} unknown_vfx={} sprites={} events={}/{}",
        engine.chart.title, engine.chart.bpm, engine.chart.beats_per_bar, unresolved,
        frames,
        filtered_frames,
        engine.peak_windows,
        engine.total_moves,
        engine.total_effects,
        total_vfx_events,
        engine.total_vfx_applied,
        unknown_vfx.len(),
        engine.decorations.len(),
        engine.cursor,
        total_events
    );
    println!("{msg}");
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let _ = std::fs::write(dir.join("standalone-test.txt"), &msg);
        }
    }
}

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::fs::write(exe.with_file_name("map-error.txt"), &error);
        }
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let mut args: Vec<String> = std::env::args().collect();
    let mut fx = 0;
    if let Some(idx) = args.iter().position(|a| a.starts_with("--fx=")) {
        let arg = args.remove(idx);
        fx = menu::BACKDROPS.iter().position(|name| name.eq_ignore_ascii_case(&arg[5..]))
            .ok_or("Expected --fx=off, aurora, sakura or orbit")?;
    }
    let has_mode_flag = args.iter().any(|a| {
        matches!(a.as_str(), "--test" | "--smoke" | "--windows-test" | "--map")
    });
    let force_menu = args.iter().any(|a| a == "--menu");
    let mut enable_random_image = args.iter().any(|a| a == "--random-image");
    let mut enable_user_windows = args.iter().any(|a| a == "--user-windows");

    let path = if force_menu || (args.len() <= 1 && !has_mode_flag && fx == 0) {
        let Some(sel) = menu::show_launcher() else {
            return Ok(());
        };
        fx = sel.fx;
        enable_random_image |= sel.random_image;
        enable_user_windows |= sel.user_windows;
        sel.chart_path
    } else {
        map::resolve(&args[1..])?
    };

    let map_assets = args.iter().any(|a| a == "--map-assets");
    let (mut chart, music) = map::load(&path, !args.iter().any(|a| a == "--no-deco"))?;
    let images = assets::deco_images(&path, &mut chart);
    println!("deco_images={} sprites={}", images.len(), chart.decorations.len());
    println!("{} | {} BPM | {} beats/bar | {}", chart.title, chart.bpm, chart.beats_per_bar, path.display());
    let track = tech::Track::read(&path, chart.hide_jizura_text);
    if args.iter().any(|a| a == "--test") {
        println!("hide_jizura_text={}", track.hide_lyrics);
        if let Some(director) = track.native.as_ref() {
            let mut raster = text::TextRasterizer::new();
            for cue in &director.cues {
                let (_, active) = director.at((cue.start+cue.end)*0.5,cue.room).unwrap();
                assert!(raster.native_mask(&active.text,director.wide));
            }
            println!("native_cues={}",director.cues.len());
        }
        run_headless_test(chart);
        return Ok(());
    }
    let smoke = args.iter().any(|a| a == "--smoke" || a == "--windows-test");
    let (sw, sh) = unsafe {
        let w = GetSystemMetrics(SM_CXSCREEN).max(640) as f64;
        let h = GetSystemMetrics(SM_CYSCREEN).max(480) as f64;
        (w, h)
    };
    let map_dir = if map_assets { path.parent() } else { None };
    let asset_lib = assets::AssetLibrary::scan(map_dir, enable_random_image);
    if enable_random_image {
        println!("Found {} image candidate(s) for RandomImage", asset_lib.len());
    }
    let user_win_ctrl = if enable_user_windows && !smoke {
        let ctrl = user_windows::UserWindowController::capture(7);
        println!("Captured {} open desktop window(s) (will restore on exit)", ctrl.count());
        ctrl
    } else {
        user_windows::UserWindowController::disabled()
    };
    let event_loop = EventLoop::new().expect("create event loop");
    let mut app = App::new(smoke, chart, music, sw, sh, asset_lib, user_win_ctrl);
    app.images = images;
    app.tech = track;
    app.fx = fx;
    app.photo_mode = enable_random_image;
    event_loop.run_app(&mut app).map_err(|err| err.to_string())
}

#[cfg(test)]
#[path = "../../tests/maps/regression.rs"]
mod regression;
