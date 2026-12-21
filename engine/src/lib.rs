pub mod chart;
pub mod choreo;
pub mod easing;
pub mod engine;
mod filters;

use chart::{
    DancePreset, EasingType, ReferenceType, SamePresetBehavior, WindowDanceEvent,
    WindowResizeEvent,
};
use choreo::WindowDancer;
use easing::Ease;
use serde_json::Value;
use std::cell::RefCell;

thread_local! {
    static PANES: RefCell<[WindowDancer; 8]> =
        RefCell::new(std::array::from_fn(|i| WindowDancer::new(i, 1920.0, 1080.0)));
}

const DEFAULT_CROTCHET: f64 = 60.0 / 180.0;

#[no_mangle]
pub unsafe extern "C" fn cue(id: usize, t: f64, data: *const u8, len: usize) -> i32 {
    if id >= 8 || data.is_null() {
        return 0;
    }
    let Ok(e) = serde_json::from_slice::<Value>(std::slice::from_raw_parts(data, len)) else {
        return 0;
    };
    let now_sec = t * DEFAULT_CROTCHET;
    PANES.with(|p| {
        let mut panes = p.borrow_mut();
        let d = &mut panes[id];
        match e["type"].as_str().unwrap_or("") {
            "NewWindowDance" => {
                let amp_is_vec = e.get("amplitudeVector").is_some_and(|v| v.is_array());
                let (amp_x, amp_y) = if amp_is_vec {
                    (
                        e["amplitudeVector"][0].as_f64(),
                        e["amplitudeVector"][1].as_f64(),
                    )
                } else {
                    let a = e["amplitude"].as_f64();
                    (a, a)
                };
                d.apply_dance(
                    &WindowDanceEvent {
                        window: id,
                        preset: DancePreset::parse(e["preset"].as_str().unwrap_or("Move")),
                        same_preset_behavior: match e["samePresetBehavior"].as_str() {
                            Some("Keep") => SamePresetBehavior::Keep,
                            _ => SamePresetBehavior::Reset,
                        },
                        pos_x: e["position"][0].as_f64(),
                        pos_y: e["position"][1].as_f64(),
                        speed: e["speed"].as_f64(),
                        amp_x,
                        amp_y,
                        angle: e["angle"].as_f64(),
                        frequency: e["frequency"].as_f64(),
                        period: e["period"].as_f64(),
                        ease_type: match e["easeType"].as_str() {
                            Some("Mirror") => EasingType::Mirror,
                            _ => EasingType::Repeat,
                        },
                        sub_ease: Ease::parse(e["subEase"].as_str().unwrap_or("Linear")),
                        easing_duration: e["easingDuration"]
                            .as_f64()
                            .or_else(|| e["duration"].as_f64())
                            .unwrap_or(0.0),
                        ease: Ease::parse(e["ease"].as_str().unwrap_or("Linear")),
                        reference: match e["reference"].as_str() {
                            Some("Edge") => ReferenceType::Edge,
                            _ => ReferenceType::Center,
                        },
                        use_circle: e["useCircle"].as_bool().unwrap_or(false),
                    },
                    now_sec,
                    DEFAULT_CROTCHET,
                );
            }
            "WindowResize" => {
                let is_script = e["text"]
                    .as_str()
                    .is_some_and(|s| s.starts_with("()=>windowSize("));
                d.apply_resize(
                    &WindowResizeEvent {
                        window: id,
                        scale_x: e["scale"][0].as_f64(),
                        scale_y: e["scale"][1].as_f64(),
                        clamp_scale: !is_script,
                        zoom_mode: match e["zoomMode"].as_str() {
                            Some("Fill") => chart::ZoomMode::Fill,
                            Some("Fit") => chart::ZoomMode::Fit,
                            _ => chart::ZoomMode::None,
                        },
                        pivot_mode: match e["pivotMode"].as_str() {
                            Some("AnchorEdge") => chart::PivotMode::AnchorEdge,
                            _ => chart::PivotMode::Default,
                        },
                        anchor_type: match e["anchorType"].as_str() {
                            Some("LeftEdge") => chart::PivotAnchorType::LeftEdge,
                            Some("RightEdge") => chart::PivotAnchorType::RightEdge,
                            Some("BottomEdge") => chart::PivotAnchorType::BottomEdge,
                            Some("TopEdge") => chart::PivotAnchorType::TopEdge,
                            _ => chart::PivotAnchorType::None,
                        },
                        pivot_x: e["pivot"][0].as_f64(),
                        pivot_y: e["pivot"][1].as_f64(),
                        duration: e["duration"].as_f64().unwrap_or(0.0),
                        ease: Ease::parse(e["ease"].as_str().unwrap_or("Linear")),
                    },
                    now_sec,
                    DEFAULT_CROTCHET,
                );
            }
            _ => {}
        }
    });
    1
}

#[no_mangle]
pub unsafe extern "C" fn rect(id: usize, t: f64, w: f64, h: f64, out: *mut i32) {
    if id < 8 && !out.is_null() {
        let now_sec = t * DEFAULT_CROTCHET;
        PANES.with(|p| {
            let mut panes = p.borrow_mut();
            let d = &mut panes[id];
            d.set_screen_resolution(w, h);
            let r = d.update(now_sec);
            let bounds = [r.x, r.y, r.w as i32, r.h as i32];
            bounds.as_ptr().copy_to_nonoverlapping(out, 4);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlay_resize() {
        let mut d = WindowDancer::new(0, 1920.0, 1080.0);
        d.apply_resize(
            &WindowResizeEvent {
                window: 0,
                scale_x: Some(2.75),
                scale_y: Some(2.75),
                clamp_scale: false,
                zoom_mode: chart::ZoomMode::None,
                pivot_mode: chart::PivotMode::Default,
                anchor_type: chart::PivotAnchorType::None,
                pivot_x: None,
                pivot_y: None,
                duration: 0.0,
                ease: Ease::Linear,
            },
            4.0,
            DEFAULT_CROTCHET,
        );
        let r = d.update(4.0);
        // Matches Rhythm Doctor Window.SetFrame integer center - size / 2 (540 - 1089/2 = -4).
        assert_eq!([r.x, r.y, r.w as i32, r.h as i32], [-8, -4, 1936, 1089]);
    }

    #[test]
    fn diagonal_matches_rd() {
        let d0 = choreo::diagonal(0.0, [1920.0, 1080.0]);
        assert!((d0 - 1920.0).abs() < 1e-3);
        let d90 = choreo::diagonal(std::f64::consts::FRAC_PI_2, [1920.0, 1080.0]);
        assert!((d90 - 1080.0).abs() < 1e-3);
    }

}
