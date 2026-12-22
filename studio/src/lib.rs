#![allow(dead_code)]
#[path = "../../engine/src/chart.rs"]
mod chart;
#[path = "../../engine/src/choreo.rs"]
mod choreo;
#[path = "../../engine/src/easing.rs"]
mod easing;
#[path = "../../engine/src/engine.rs"]
mod engine;
#[path = "../../engine/src/map.rs"]
mod map;
use engine::GameEngine;
use std::cell::RefCell;
thread_local! {
 static DATA:RefCell<Vec<u8>>=RefCell::new(vec![]);
 static GAME:RefCell<Option<GameEngine>>=RefCell::new(None);
 static OUT:RefCell<[i32;48]>=RefCell::new([0;48]);
}
#[no_mangle]
pub extern "C" fn reserve(n: usize) -> *mut u8 {
    DATA.with_borrow_mut(|v| {
        v.resize(n, 0);
        v.as_mut_ptr()
    })
}
#[no_mangle]
pub extern "C" fn load() -> bool {
    let Ok(c) = DATA.with_borrow(|v| chart::load_chart(v)) else {
        return false;
    };
    if !c.unknown_vfx.is_empty() || c.song_file.is_empty() {
        return false;
    }
    GAME.set(Some(GameEngine::new(map::prepare(c), 1920., 1080.)));
    true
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
#[no_mangle]
pub extern "C" fn frame(t: f64) -> *const i32 {
    GAME.with_borrow_mut(|opt| {
        let e = opt.as_mut().unwrap();
        if t < e.now_sec {
            *e = GameEngine::new(e.chart.clone(), 1920., 1080.);
        }
        e.update(t);
        e.lite_layout();
        OUT.with_borrow_mut(|a| {
            for (i, d) in e.windows.iter_mut().enumerate() {
                let r = display_rect(d, t, e.backdrop);
                a[6 * i..6 * i + 6].copy_from_slice(&[
                    r.x,
                    r.y,
                    r.w as i32,
                    r.h as i32,
                    d.should_present() as i32,
                    (d.uses_overlay() || i == 0 && e.backdrop) as i32,
                ]);
            }
            a.as_ptr()
        })
    })
}
#[no_mangle]
pub extern "C" fn lyrics() -> usize {
    GAME.with_borrow(|g| {
        let e = g.as_ref().unwrap();
        let mut lines = Vec::new();
        for i in 0..engine::NUM_ROOMS {
            for txt in e.room_texts(i).filter(|t| t.alpha(e.now_sec) > 0.004) {
                let line = txt.visible_lines().join(" ");
                if !line.is_empty() && !lines.contains(&line) {
                    lines.push(line);
                }
            }
        }
        DATA.with_borrow_mut(|v| {
            v.clear();
            v.extend_from_slice(lines.join("  ").as_bytes());
            v.len()
        })
    })
}
#[no_mangle]
pub extern "C" fn data_ptr() -> *const u8 {
    DATA.with_borrow(|v| v.as_ptr())
}
