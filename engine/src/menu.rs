//! Built-in Win32 Map Launcher Menu.
//! Shown when WindowDance.exe is launched with no `--map` argument (or with `--menu`).

use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    CreateFontW, CreateSolidBrush, DeleteObject, GetStockObject, SetBkMode, SetTextColor,
    DEFAULT_GUI_FONT, HBRUSH, HFONT, TRANSPARENT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW,
    GetSystemMetrics, LoadCursorW, PostQuitMessage, RegisterClassW, SendMessageW, ShowWindow,
    TranslateMessage, BM_GETCHECK, BM_SETCHECK, BS_AUTOCHECKBOX, BS_DEFPUSHBUTTON, BS_PUSHBUTTON,
    CW_USEDEFAULT, IDC_ARROW, LBS_NOTIFY, LBS_NOINTEGRALHEIGHT, LB_ADDSTRING, LB_GETCURSEL,
    LB_RESETCONTENT, LB_SETCURSEL, LBN_DBLCLK, MSG, SM_CXSCREEN, SM_CYSCREEN, SW_SHOW,
    WM_CLOSE, WM_COMMAND, WM_CREATE, WM_CTLCOLORSTATIC, WM_DESTROY, WM_SETFONT, WNDCLASSW,
    WS_BORDER, WS_CAPTION, WS_CHILD, WS_MINIMIZEBOX, WS_SYSMENU, WS_TABSTOP, WS_VISIBLE,
    WS_VSCROLL, CB_ADDSTRING, CB_GETCURSEL, CB_SETCURSEL, CBS_DROPDOWNLIST,
};

pub const BACKDROPS: [&str; 4] = ["Off", "Aurora", "Sakura", "Orbit"];
const IDC_FX: usize = 107;
const IDC_LIST: usize = 101;
const IDC_CHK_PICTURES: usize = 102;
const IDC_CHK_USER_WIN: usize = 103;
const IDC_BTN_PLAY: usize = 104;
const IDC_BTN_REFRESH: usize = 105;
const IDC_BTN_QUIT: usize = 106;

const BST_CHECKED: usize = 1;

#[derive(Clone, Debug)]
pub struct MapEntry {
    pub folder: String,
    pub chart_path: PathBuf,
    pub title: String,
    pub bpm: f64,
    pub beats_per_bar: f64,
}

#[derive(Clone, Debug)]
pub struct LaunchSelection {
    pub chart_path: PathBuf,
    pub fx: usize,
    pub random_image: bool,
    pub user_windows: bool,
}

pub fn discover_maps() -> Vec<MapEntry> {
    let mut dirs = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        for anc in exe.ancestors().skip(1).take(3) {
            let m = anc.join("maps");
            if m.is_dir() && !dirs.contains(&m) {
                dirs.push(m);
            }
        }
    }
    let cwd_maps = PathBuf::from("maps");
    if cwd_maps.is_dir() && !dirs.contains(&cwd_maps) {
        dirs.push(cwd_maps);
    }

    let mut seen_folders = std::collections::HashSet::new();
    let mut out = Vec::new();
    for root in dirs {
        let Ok(rd) = std::fs::read_dir(&root) else {
            continue;
        };
        for entry in rd.flatten() {
            let p = entry.path();
            if !p.is_dir() {
                continue;
            }
            let chart_path = p.join("chart.json");
            if !chart_path.is_file() {
                continue;
            }
            let folder = entry.file_name().to_string_lossy().into_owned();
            if !seen_folders.insert(folder.to_ascii_lowercase()) {
                continue;
            }
            let (title, bpm, beats_per_bar) = read_chart_meta(&chart_path, &folder);
            out.push(MapEntry {
                folder,
                chart_path,
                title,
                bpm,
                beats_per_bar,
            });
        }
    }
    out.sort_by(|a, b| a.title.to_ascii_lowercase().cmp(&b.title.to_ascii_lowercase()));
    out
}

fn read_chart_meta(path: &Path, fallback_title: &str) -> (String, f64, f64) {
    let Ok(bytes) = std::fs::read(path) else {
        return (fallback_title.to_owned(), 120.0, 4.0);
    };
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(&bytes);
    let Ok(v) = serde_json::from_slice::<serde_json::Value>(bytes) else {
        return (fallback_title.to_owned(), 120.0, 4.0);
    };
    let title = v["title"]
        .as_str()
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback_title)
        .to_owned();
    let bpb = v["beatsPerBar"].as_f64().unwrap_or(4.0);
    let mut bpm = 120.0;
    if let Some(arr) = v["events"].as_array() {
        for e in arr {
            if e["type"].as_str() == Some("PlaySong") {
                bpm = e["bpm"].as_f64().unwrap_or(120.0);
                break;
            }
        }
    }
    (title, bpm, bpb)
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

struct MenuState {
    maps: Vec<MapEntry>,
    list_hwnd: HWND,
    chk_pic: HWND,
    fx: HWND,
    chk_win: HWND,
    font_ui: HFONT,
    font_title: HFONT,
    bg_brush: HBRUSH,
    result: Option<LaunchSelection>,
}

static mut MENU_STATE: *mut MenuState = null_mut();

unsafe fn populate_list(st: &mut MenuState) {
    st.maps = discover_maps();
    SendMessageW(st.list_hwnd, LB_RESETCONTENT, 0, 0);
    for m in &st.maps {
        let label = format!("{}   —   {:.0} BPM  ({:.0}/4)   [{}]", m.title, m.bpm, m.beats_per_bar, m.folder);
        let wide = to_wide(&label);
        SendMessageW(st.list_hwnd, LB_ADDSTRING, 0, wide.as_ptr() as LPARAM);
    }
    if !st.maps.is_empty() {
        SendMessageW(st.list_hwnd, LB_SETCURSEL, 0, 0);
    }
}

unsafe fn accept_selection(hwnd: HWND, st: &mut MenuState) {
    let idx = SendMessageW(st.list_hwnd, LB_GETCURSEL, 0, 0) as isize;
    if idx < 0 || idx as usize >= st.maps.len() {
        return;
    }
    let random_image = SendMessageW(st.chk_pic, BM_GETCHECK, 0, 0) as usize == BST_CHECKED;
    let user_windows = SendMessageW(st.chk_win, BM_GETCHECK, 0, 0) as usize == BST_CHECKED;
    st.result = Some(LaunchSelection {
        chart_path: st.maps[idx as usize].chart_path.clone(),
        fx: SendMessageW(st.fx, CB_GETCURSEL, 0, 0).max(0) as usize,
        random_image,
        user_windows,
    });
    DestroyWindow(hwnd);
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let st_ptr = MENU_STATE;
    match msg {
        WM_CREATE => {
            if st_ptr.is_null() {
                return 0;
            }
            let st = &mut *st_ptr;
            let cls_static = to_wide("STATIC");
            let cls_list = to_wide("LISTBOX");
            let cls_btn = to_wide("BUTTON");

            let face = to_wide("Segoe UI");
            st.font_title = CreateFontW(
                -22, 0, 0, 0, 700, 0, 0, 0, 0, 0, 0, 0, 0, face.as_ptr(),
            );
            st.font_ui = CreateFontW(
                -14, 0, 0, 0, 400, 0, 0, 0, 0, 0, 0, 0, 0, face.as_ptr(),
            );
            let fallback_font = GetStockObject(DEFAULT_GUI_FONT) as HFONT;
            let f_title = if st.font_title.is_null() { fallback_font } else { st.font_title };
            let f_ui = if st.font_ui.is_null() { fallback_font } else { st.font_ui };

            let heading = CreateWindowExW(
                0, cls_static.as_ptr(), to_wide("Window Dance").as_ptr(),
                WS_CHILD | WS_VISIBLE,
                20, 14, 520, 30, hwnd, null_mut(), null_mut(), null(),
            );
            SendMessageW(heading, WM_SETFONT, f_title as WPARAM, 1);

            let sub = CreateWindowExW(
                0, cls_static.as_ptr(), to_wide("Choose a map to play (double-click or click Play)").as_ptr(),
                WS_CHILD | WS_VISIBLE,
                20, 46, 520, 20, hwnd, null_mut(), null_mut(), null(),
            );
            SendMessageW(sub, WM_SETFONT, f_ui as WPARAM, 1);

            st.list_hwnd = CreateWindowExW(
                0, cls_list.as_ptr(), null(),
                WS_CHILD | WS_VISIBLE | WS_BORDER | WS_VSCROLL | WS_TABSTOP | (LBS_NOTIFY | LBS_NOINTEGRALHEIGHT) as u32,
                20, 74, 524, 210, hwnd, IDC_LIST as HWND, null_mut(), null(),
            );
            SendMessageW(st.list_hwnd, WM_SETFONT, f_ui as WPARAM, 1);

            st.chk_pic = CreateWindowExW(
                0, cls_btn.as_ptr(),
                to_wide("Random Image - Fill with Pictures (JPG/PNG/BMP)").as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX as u32,
                20, 294, 520, 24, hwnd, IDC_CHK_PICTURES as HWND, null_mut(), null(),
            );
            SendMessageW(st.chk_pic, WM_SETFONT, f_ui as WPARAM, 1);
            SendMessageW(st.chk_pic, BM_SETCHECK, 0, 0);

            st.chk_win = CreateWindowExW(
                0, cls_btn.as_ptr(),
                to_wide("Control open desktop windows (opt-in, restores on exit)").as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX as u32,
                20, 322, 520, 24, hwnd, IDC_CHK_USER_WIN as HWND, null_mut(), null(),
            );
            SendMessageW(st.chk_win, WM_SETFONT, f_ui as WPARAM, 1);
            SendMessageW(st.chk_win, BM_SETCHECK, 0, 0);

            let label = CreateWindowExW(
                0, cls_static.as_ptr(), to_wide("Backdrop FX   (F)").as_ptr(),
                WS_CHILD | WS_VISIBLE, 20, 358, 142, 24, hwnd, null_mut(), null_mut(), null(),
            );
            SendMessageW(label, WM_SETFONT, f_ui as WPARAM, 1);
            st.fx = CreateWindowExW(
                0, to_wide("COMBOBOX").as_ptr(), null(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | CBS_DROPDOWNLIST as u32,
                168, 354, 376, 150, hwnd, IDC_FX as HWND, null_mut(), null(),
            );
            SendMessageW(st.fx, WM_SETFONT, f_ui as WPARAM, 1);
            for name in BACKDROPS {
                SendMessageW(st.fx, CB_ADDSTRING, 0, to_wide(name).as_ptr() as LPARAM);
            }
            SendMessageW(st.fx, CB_SETCURSEL, 0, 0);

            let btn_play = CreateWindowExW(
                0, cls_btn.as_ptr(), to_wide("Play").as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_DEFPUSHBUTTON as u32,
                344, 398, 100, 32, hwnd, IDC_BTN_PLAY as HWND, null_mut(), null(),
            );
            SendMessageW(btn_play, WM_SETFONT, f_ui as WPARAM, 1);

            let btn_ref = CreateWindowExW(
                0, cls_btn.as_ptr(), to_wide("Refresh").as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON as u32,
                20, 398, 92, 32, hwnd, IDC_BTN_REFRESH as HWND, null_mut(), null(),
            );
            SendMessageW(btn_ref, WM_SETFONT, f_ui as WPARAM, 1);

            let btn_quit = CreateWindowExW(
                0, cls_btn.as_ptr(), to_wide("Quit").as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON as u32,
                454, 398, 90, 32, hwnd, IDC_BTN_QUIT as HWND, null_mut(), null(),
            );
            SendMessageW(btn_quit, WM_SETFONT, f_ui as WPARAM, 1);

            populate_list(st);
            0
        }
        WM_CTLCOLORSTATIC => {
            if !st_ptr.is_null() {
                let st = &*st_ptr;
                let hdc = wp as windows_sys::Win32::Graphics::Gdi::HDC;
                SetBkMode(hdc, TRANSPARENT as i32);
                SetTextColor(hdc, 0x0024_1E1A);
                return st.bg_brush as LRESULT;
            }
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        WM_COMMAND => {
            if !st_ptr.is_null() {
                let st = &mut *st_ptr;
                let id = wp & 0xFFFF;
                let code = (wp >> 16) & 0xFFFF;
                match (id, code) {
                    (IDC_BTN_PLAY, _) => accept_selection(hwnd, st),
                    (IDC_LIST, c) if c == LBN_DBLCLK as usize => accept_selection(hwnd, st),
                    (IDC_BTN_REFRESH, _) => populate_list(st),
                    (IDC_BTN_QUIT, _) => {
                        st.result = None;
                        DestroyWindow(hwnd);
                    }
                    _ => {}
                }
            }
            0
        }
        WM_CLOSE => {
            DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

pub fn show_launcher() -> Option<LaunchSelection> {
    unsafe {
        let class_name = to_wide("WindowDanceLauncherClass");
        let bg_brush = CreateSolidBrush(0x00F6_F3F0);
        let wc = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: null_mut(),
            hIcon: null_mut(),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: bg_brush,
            lpszMenuName: null(),
            lpszClassName: class_name.as_ptr(),
        };
        RegisterClassW(&wc);

        let mut state = Box::new(MenuState {
            maps: Vec::new(),
            list_hwnd: null_mut(),
            chk_pic: null_mut(),
            fx: null_mut(),
            chk_win: null_mut(),
            font_ui: null_mut(),
            font_title: null_mut(),
            bg_brush,
            result: None,
        });
        MENU_STATE = state.as_mut();

        let win_w = 580;
        let win_h = 482;
        let sw = GetSystemMetrics(SM_CXSCREEN).max(win_w);
        let sh = GetSystemMetrics(SM_CYSCREEN).max(win_h);
        let wx = (sw - win_w) / 2;
        let wy = (sh - win_h) / 2;

        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            to_wide("Window Dance — Map Launcher").as_ptr(),
            WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_VISIBLE,
            if wx > 0 { wx } else { CW_USEDEFAULT },
            if wy > 0 { wy } else { CW_USEDEFAULT },
            win_w,
            win_h,
            null_mut(),
            null_mut(),
            null_mut(),
            null(),
        );
        if hwnd.is_null() {
            MENU_STATE = null_mut();
            DeleteObject(bg_brush as _);
            return None;
        }
        ShowWindow(hwnd, SW_SHOW);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        let res = state.result.take();
        if !state.font_ui.is_null() {
            DeleteObject(state.font_ui as _);
        }
        if !state.font_title.is_null() {
            DeleteObject(state.font_title as _);
        }
        DeleteObject(bg_brush as _);
        MENU_STATE = null_mut();
        res
    }
}
