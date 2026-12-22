use crate::easing::Ease;
use serde_json::Value;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DancePreset {
    Move = 0,
    Sway = 1,
    Wrap = 2,
    Ellipse = 3,
    ShakePer = 4,
}

impl DancePreset {
    pub fn parse(s: &str) -> Self {
        match s {
            "Sway" => Self::Sway,
            "Wrap" => Self::Wrap,
            "Ellipse" => Self::Ellipse,
            "ShakePer" => Self::ShakePer,
            _ => Self::Move,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SamePresetBehavior {
    Keep = 0,
    #[default]
    Reset = 1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum EasingType {
    #[default]
    Repeat = 0,
    Mirror = 1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PivotMode {
    #[default]
    Default = 0,
    AnchorEdge = 1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PivotAnchorType {
    #[default]
    None = 0,
    LeftEdge = 1,
    RightEdge = 2,
    BottomEdge = 3,
    TopEdge = 4,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ZoomMode {
    Fill = 0,
    Fit = 1,
    #[default]
    None = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ReferenceType {
    #[default]
    Center = 0,
    Edge = 1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum WindowContentMode {
    OnTop = 0,
    #[default]
    Room = 1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum WindowNameAction {
    #[default]
    Set = 0,
    Append = 1,
    Reset = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FloatingTextMode {
    HideAbruptly = 0,
    #[default]
    FadeOut = 1,
    Never = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TextFont {
    #[default]
    Default = 0,
    Flash = 1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TextAnchor {
    UpperLeft,
    UpperCenter,
    UpperRight,
    MiddleLeft,
    #[default]
    MiddleCenter,
    MiddleRight,
    LowerLeft,
    LowerCenter,
    LowerRight,
}

impl TextAnchor {
    pub fn parse(s: &str) -> Self {
        match s {
            "UpperLeft" => Self::UpperLeft,
            "UpperCenter" => Self::UpperCenter,
            "UpperRight" => Self::UpperRight,
            "MiddleLeft" => Self::MiddleLeft,
            "MiddleRight" => Self::MiddleRight,
            "LowerLeft" => Self::LowerLeft,
            "LowerCenter" => Self::LowerCenter,
            "LowerRight" => Self::LowerRight,
            _ => Self::MiddleCenter,
        }
    }

    /// Returns `(h_align, v_align)` where 0 = left/top, 0.5 = center, 1 = right/bottom.
    pub fn factors(self) -> (f32, f32) {
        match self {
            Self::UpperLeft => (0.0, 0.0),
            Self::UpperCenter => (0.5, 0.0),
            Self::UpperRight => (1.0, 0.0),
            Self::MiddleLeft => (0.0, 0.5),
            Self::MiddleCenter => (0.5, 0.5),
            Self::MiddleRight => (1.0, 0.5),
            Self::LowerLeft => (0.0, 1.0),
            Self::LowerCenter => (0.5, 1.0),
            Self::LowerRight => (1.0, 1.0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum VfxPreset {
    Aberration,
    BassDropOnHit,
    BlackAndWhite,
    Blizzard,
    Bloom,
    BlueBloom,
    Blur,
    Confetti,
    ConfettiBurst,
    Contrast,
    CustomScreenScroll,
    Diamonds,
    DisableAll,
    Embers,
    EyesSmall,
    Fisheye,
    Funk,
    GlassShatter,
    GlitchObstruction,
    Grain,
    HallOfMirrors,
    HeatDistortion,
    HueShift,
    Jpeg,
    Matrix,
    Mosaic,
    Noise,
    NumbersAbovePulses,
    RadialBlur,
    Rain,
    Saturation,
    ScreenWaves,
    ShakeOnHeartBeat,
    ShakeOnHit,
    Snow,
    Vhs,
    VhsRewind,
    Vignette,
    VignetteFlicker,
    WavyRows,
}

impl VfxPreset {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "Aberration" => Self::Aberration,
            "BassDropOnHit" => Self::BassDropOnHit,
            "BlackAndWhite" => Self::BlackAndWhite,
            "Blizzard" => Self::Blizzard,
            "Bloom" => Self::Bloom,
            "BlueBloom" => Self::BlueBloom,
            "Blur" => Self::Blur,
            "Confetti" => Self::Confetti,
            "ConfettiBurst" => Self::ConfettiBurst,
            "Contrast" => Self::Contrast,
            "CustomScreenScroll" => Self::CustomScreenScroll,
            "Diamonds" => Self::Diamonds,
            "DisableAll" => Self::DisableAll,
            "Embers" => Self::Embers,
            "EyesSmall" => Self::EyesSmall,
            "Fisheye" => Self::Fisheye,
            "Funk" => Self::Funk,
            "GlassShatter" => Self::GlassShatter,
            "GlitchObstruction" => Self::GlitchObstruction,
            "Grain" => Self::Grain,
            "HallOfMirrors" => Self::HallOfMirrors,
            "HeatDistortion" => Self::HeatDistortion,
            "HueShift" => Self::HueShift,
            "JPEG" => Self::Jpeg,
            "Matrix" => Self::Matrix,
            "Mosaic" => Self::Mosaic,
            "Noise" => Self::Noise,
            "NumbersAbovePulses" => Self::NumbersAbovePulses,
            "RadialBlur" => Self::RadialBlur,
            "Rain" => Self::Rain,
            "Saturation" => Self::Saturation,
            "ScreenWaves" => Self::ScreenWaves,
            "ShakeOnHeartBeat" => Self::ShakeOnHeartBeat,
            "ShakeOnHit" => Self::ShakeOnHit,
            "Snow" => Self::Snow,
            "VHS" => Self::Vhs,
            "VHSRewind" => Self::VhsRewind,
            "Vignette" => Self::Vignette,
            "VignetteFlicker" => Self::VignetteFlicker,
            "WavyRows" => Self::WavyRows,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug)]
pub struct TextSpan {
    pub text: String,
    pub color: Option<[f32; 4]>,
}

#[derive(Clone, Debug)]
pub struct FloatingTextEvent {
    pub id: i32,
    pub rooms: Vec<usize>,
    pub raw_text: String,
    pub font: TextFont,
    pub color: [f32; 4],
    pub outline_color: [f32; 4],
    pub pos: [f64; 2],
    pub size: f64,
    pub angle: f64,
    pub fade_out_rate: f64,
    pub fade_out_duration: f64,
    pub mode: FloatingTextMode,
    pub anchor: TextAnchor,
}

#[derive(Clone, Debug)]
pub struct WindowDanceEvent {
    pub window: usize,
    pub preset: DancePreset,
    pub same_preset_behavior: SamePresetBehavior,
    pub pos_x: Option<f64>,
    pub pos_y: Option<f64>,
    pub speed: Option<f64>,
    pub amp_x: Option<f64>,
    pub amp_y: Option<f64>,
    pub angle: Option<f64>,
    pub frequency: Option<f64>,
    pub period: Option<f64>,
    pub ease_type: EasingType,
    pub sub_ease: Ease,
    pub easing_duration: f64,
    pub ease: Ease,
    pub reference: ReferenceType,
    pub use_circle: bool,
}

#[derive(Clone, Debug)]
pub struct WindowResizeEvent {
    pub window: usize,
    pub scale_x: Option<f64>,
    pub scale_y: Option<f64>,
    pub clamp_scale: bool,
    pub zoom_mode: ZoomMode,
    pub pivot_mode: PivotMode,
    pub anchor_type: PivotAnchorType,
    pub pivot_x: Option<f64>,
    pub pivot_y: Option<f64>,
    pub duration: f64,
    pub ease: Ease,
}

#[derive(Clone, Debug)]
pub struct SetWindowContentEvent {
    pub window: usize,
    pub content_mode: Option<WindowContentMode>,
    pub room_index: Option<i32>,
    pub pos_x: Option<f64>,
    pub pos_y: Option<f64>,
    pub zoom: Option<f64>,
    pub angle: Option<f64>,
    pub duration: f64,
    pub ease: Ease,
}

#[derive(Clone, Debug)]
pub struct HideWindowEvent {
    pub window: usize,
    pub show: bool,
    pub transparent: Option<bool>,
    pub frameless: Option<bool>,
}

#[derive(Clone, Debug)]
pub struct RenameWindowEvent {
    pub window: usize,
    pub action: WindowNameAction,
    pub text: String,
}

#[derive(Clone, Debug)]
pub struct MoveCameraEvent {
    pub rooms: Vec<usize>,
    pub pos_x: Option<f64>,
    pub pos_y: Option<f64>,
    pub zoom: Option<f64>,
    pub angle: Option<f64>,
    pub duration: f64,
    pub ease: Ease,
    pub real: bool,
}

#[derive(Clone, Debug)]
pub struct CustomFlashEvent {
    pub rooms: Vec<usize>,
    pub start_color: Option<[f32; 4]>,
    pub end_color: Option<[f32; 4]>,
    pub start_opacity: Option<f64>,
    pub end_opacity: Option<f64>,
    pub background: bool,
    pub duration: f64,
    pub ease: Ease,
}

#[derive(Clone, Debug)]
pub struct MoveDecorationEvent {
    pub target: String,
    pub pos_x: Option<f64>,
    pub pos_y: Option<f64>,
    pub scale_x: Option<f64>,
    pub scale_y: Option<f64>,
    pub angle: Option<f64>,
    pub duration: f64,
    pub ease: Ease,
}

#[derive(Clone, Debug)]
pub struct VfxPresetEvent {
    pub rooms: Vec<usize>,
    pub preset: VfxPreset,
    pub enable: bool,
    pub intensity: f64,
    pub threshold: f64,
    pub color: [f32; 4],
    pub pos: [f64; 2],
    pub xy_speed: [f64; 2],
    pub speed_perc: f64,
    pub duration: f64,
    pub ease: Ease,
}

#[derive(Clone, Debug)]
pub enum EventKind {
    NewWindowDance(WindowDanceEvent),
    WindowResize(WindowResizeEvent),
    SetWindowContent(SetWindowContentEvent),
    HideWindow(HideWindowEvent),
    ReorderWindows(Vec<usize>),
    RenameWindow(RenameWindowEvent),
    MoveCamera(MoveCameraEvent),
    FlipScreen {
        rooms: Vec<usize>,
        flip_x: Option<bool>,
        flip_y: Option<bool>,
    },
    InvertColors {
        rooms: Vec<usize>,
        enable: bool,
    },
    CustomFlash(CustomFlashEvent),
    FloatingText(FloatingTextEvent),
    AdvanceText {
        id: i32,
        fade_out_duration: Option<f64>,
    },
    MoveDecoration(MoveDecorationEvent),
    SetVisible {
        target: String,
        visible: bool,
    },
    SetVfxPreset(VfxPresetEvent),
    RandomImage {
        rooms: Vec<usize>,
        pos: [f64; 2],
        scale: f64,
        duration: f64,
        fade_out_duration: f64,
        source: String,
    },
    PlaySong {
        bpm: f64,
        volume: f64,
    },
}

#[derive(Clone, Debug)]
pub struct TimelineEvent {
    pub beat: f64,
    pub time_sec: f64,
    pub order: usize,
    pub kind: EventKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AssetClass {
    Ball, Border, Wipe, CloudNear, CloudFar, Ribbon, Grid, Halo, Grain, Haze, Spark,
}

impl AssetClass {
    fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "Ball" => Self::Ball,
            "Border" => Self::Border,
            "Wipe" => Self::Wipe,
            "CloudNear" => Self::CloudNear,
            "CloudFar" => Self::CloudFar,
            "Ribbon" => Self::Ribbon,
            "Grid" => Self::Grid,
            "Halo" => Self::Halo,
            "Grain" => Self::Grain,
            "Haze" => Self::Haze,
            "Spark" => Self::Spark,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug)]
pub struct DecorationDef {
    pub asset_class: AssetClass,
    pub tint: Option<[f32; 4]>,
    pub id: String,
    pub filename: String,
    pub rooms: Vec<usize>,
    pub depth: i32,
    pub visible: bool,
}

#[derive(Clone, Debug)]
pub struct Chart {
    pub jizura_lyrics: bool,
    pub hide_jizura_text: bool,
    pub deco_layer: bool,
    pub title: String,
    pub song_file: String,
    pub beats_per_bar: f64,
    pub offset_sec: f64,
    pub primary_backdrop: bool,
    pub smooth_moves: bool,
    pub bpm: f64,
    pub volume: f64,
    pub events: Vec<TimelineEvent>,
    pub decorations: Vec<DecorationDef>,
    pub end_beat: f64,
    pub end_sec: f64,
    pub total_vfx_events: usize,
    pub unknown_vfx: Vec<String>,
    pub unresolved_tags: Vec<String>,
}

pub fn parse_hex_color(s: &str, palette: &[[f32; 4]]) -> [f32; 4] {
    if let Some(idx_str) = s.strip_prefix("pal") {
        if let Ok(idx) = idx_str.parse::<usize>() {
            if let Some(&c) = palette.get(idx) {
                return c;
            }
        }
        return [1.0, 1.0, 1.0, 1.0];
    }
    let hex = s.trim_start_matches('#');
    if hex.is_ascii() && hex.len() >= 6 {
        let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(255) as f32 / 255.0;
        let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(255) as f32 / 255.0;
        let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(255) as f32 / 255.0;
        let a = if hex.len() >= 8 {
            u8::from_str_radix(&hex[6..8], 16).unwrap_or(255) as f32 / 255.0
        } else {
            1.0
        };
        return [r, g, b, a];
    }
    [1.0, 1.0, 1.0, 1.0]
}

fn event_beat(e: &Value, meter: f64) -> f64 {
    let bar = e["bar"].as_f64().unwrap_or(1.0);
    let beat = e["beat"].as_f64().unwrap_or(1.0);
    (bar - 1.0) * meter + (beat - 1.0)
}

fn opt_f64(v: &Value) -> Option<f64> {
    v.as_f64()
}

fn parse_rooms(v: &Value) -> Vec<usize> {
    let Some(arr) = v.as_array() else {
        return vec![0];
    };
    arr.iter()
        .filter_map(|x| x.as_i64())
        .filter(|&r| (0..=4).contains(&r))
        .map(|r| r as usize)
        .collect()
}

fn parse_event_value(
    e: &Value,
    beat: f64,
    order: usize,
    crotchet: f64,
    palette: &[[f32; 4]],
    unknown_vfx: &mut Vec<String>,
) -> Option<TimelineEvent> {
    let kind_str = e["type"].as_str()?;
    let y = e["y"].as_i64().unwrap_or(0).clamp(0, 7) as usize;
    let time_sec = beat * crotchet;

    let kind = match kind_str {
        "PlaySong" => EventKind::PlaySong {
            bpm: e["bpm"].as_f64().unwrap_or(180.0),
            volume: e["song"]["volume"].as_f64().unwrap_or(100.0) / 100.0,
        },
        "NewWindowDance" => {
            let amp_is_vec = e.get("amplitudeVector").is_some_and(|v| v.is_array());
            let (amp_x, amp_y) = if amp_is_vec {
                (
                    opt_f64(&e["amplitudeVector"][0]),
                    opt_f64(&e["amplitudeVector"][1]),
                )
            } else {
                let a = opt_f64(&e["amplitude"]);
                (a, a)
            };
            EventKind::NewWindowDance(WindowDanceEvent {
                window: y,
                preset: DancePreset::parse(e["preset"].as_str().unwrap_or("Move")),
                same_preset_behavior: match e["samePresetBehavior"].as_str() {
                    Some("Keep") => SamePresetBehavior::Keep,
                    _ => SamePresetBehavior::Reset,
                },
                pos_x: opt_f64(&e["position"][0]),
                pos_y: opt_f64(&e["position"][1]),
                speed: opt_f64(&e["speed"]),
                amp_x,
                amp_y,
                angle: opt_f64(&e["angle"]),
                frequency: opt_f64(&e["frequency"]),
                period: opt_f64(&e["period"]),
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
            })
        }
        "WindowResize" => {
            // The comment-converted `()=>windowSize(275, 275, 0)` events bypass the 2.0 clamp.
            let is_script_resize = e["text"]
                .as_str()
                .is_some_and(|t| t.starts_with("()=>windowSize("));
            let zoom_mode = match e["zoomMode"].as_str() {
                Some("Fill") => ZoomMode::Fill,
                Some("Fit") => ZoomMode::Fit,
                Some("None") => ZoomMode::None,
                None => ZoomMode::None, // RD LevelEvent_WindowResize.Decode defaults to None when scale is set without zoomMode
                _ => ZoomMode::None,
            };
            EventKind::WindowResize(WindowResizeEvent {
                window: y,
                scale_x: opt_f64(&e["scale"][0]),
                scale_y: opt_f64(&e["scale"][1]),
                clamp_scale: !is_script_resize,
                zoom_mode,
                pivot_mode: match e["pivotMode"].as_str() {
                    Some("AnchorEdge") => PivotMode::AnchorEdge,
                    _ => PivotMode::Default,
                },
                anchor_type: match e["anchorType"].as_str() {
                    Some("LeftEdge") => PivotAnchorType::LeftEdge,
                    Some("RightEdge") => PivotAnchorType::RightEdge,
                    Some("BottomEdge") => PivotAnchorType::BottomEdge,
                    Some("TopEdge") => PivotAnchorType::TopEdge,
                    _ => PivotAnchorType::None,
                },
                pivot_x: opt_f64(&e["pivot"][0]),
                pivot_y: opt_f64(&e["pivot"][1]),
                duration: e["duration"].as_f64().unwrap_or(0.0),
                ease: Ease::parse(e["ease"].as_str().unwrap_or("Linear")),
            })
        }
        "SetWindowContent" => {
            let content_mode = e["contentMode"].as_str().map(|s| match s {
                "OnTop" => WindowContentMode::OnTop,
                _ => WindowContentMode::Room,
            });
            EventKind::SetWindowContent(SetWindowContentEvent {
                window: y,
                content_mode,
                room_index: e["roomIndex"].as_i64().map(|v| v as i32),
                pos_x: opt_f64(&e["position"][0]),
                pos_y: opt_f64(&e["position"][1]),
                zoom: opt_f64(&e["zoom"]),
                angle: opt_f64(&e["angle"]),
                duration: e["duration"].as_f64().unwrap_or(0.0),
                ease: Ease::parse(e["ease"].as_str().unwrap_or("Linear")),
            })
        }
        "HideWindow" => EventKind::HideWindow(HideWindowEvent {
            window: y,
            show: e["show"].as_bool().unwrap_or(true),
            transparent: e["transparent"].as_bool(),
            frameless: e["frameless"].as_bool(),
        }),
        "ReorderWindows" => {
            let ord = e["order"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_i64())
                        .filter(|&v| (0..8).contains(&v))
                        .map(|v| v as usize)
                        .collect()
                })
                .unwrap_or_default();
            EventKind::ReorderWindows(ord)
        }
        "RenameWindow" => EventKind::RenameWindow(RenameWindowEvent {
            window: y,
            action: match e["action"].as_str() {
                Some("Append") => WindowNameAction::Append,
                Some("Reset") => WindowNameAction::Reset,
                _ => WindowNameAction::Set,
            },
            text: e["text"].as_str().unwrap_or("").to_string(),
        }),
        "MoveCamera" => EventKind::MoveCamera(MoveCameraEvent {
            rooms: parse_rooms(&e["rooms"]),
            pos_x: opt_f64(&e["cameraPosition"][0]),
            pos_y: opt_f64(&e["cameraPosition"][1]),
            zoom: opt_f64(&e["zoom"]),
            angle: opt_f64(&e["angle"]),
            duration: e["duration"].as_f64().unwrap_or(0.0),
            ease: Ease::parse(e["ease"].as_str().unwrap_or("Linear")),
            real: e["real"].as_bool().unwrap_or(false),
        }),
        "FlipScreen" => EventKind::FlipScreen {
            rooms: parse_rooms(&e["rooms"]),
            flip_x: e["flipX"].as_bool(),
            flip_y: e["flipY"].as_bool(),
        },
        "InvertColors" => EventKind::InvertColors {
            rooms: parse_rooms(&e["rooms"]),
            enable: e["enable"].as_bool().unwrap_or(false),
        },
        "CustomFlash" => {
            let sc = e["startColor"].as_str().map(|s| parse_hex_color(s, palette));
            let ec = e["endColor"].as_str().map(|s| parse_hex_color(s, palette));
            let so = e["startOpacity"].as_f64().or_else(|| {
                e["startColor"]
                    .as_str()
                    .filter(|s| s.len() == 8)
                    .map(|s| parse_hex_color(s, palette)[3] as f64 * 100.0)
            });
            let eo = e["endOpacity"].as_f64().or_else(|| {
                e["endColor"]
                    .as_str()
                    .filter(|s| s.len() == 8)
                    .map(|s| parse_hex_color(s, palette)[3] as f64 * 100.0)
            });
            EventKind::CustomFlash(CustomFlashEvent {
                rooms: parse_rooms(&e["rooms"]),
                start_color: sc,
                end_color: ec,
                start_opacity: so,
                end_opacity: eo,
                background: e["background"].as_bool().unwrap_or(false),
                duration: e["duration"].as_f64().unwrap_or(0.0),
                ease: Ease::parse(e["ease"].as_str().unwrap_or("Linear")),
            })
        }
        "FloatingText" => EventKind::FloatingText(FloatingTextEvent {
            id: e["id"].as_i64().unwrap_or(0) as i32,
            rooms: parse_rooms(&e["rooms"]),
            raw_text: e["text"].as_str().unwrap_or("").to_string(),
            font: match e["font"].as_str() {
                Some("Flash") => TextFont::Flash,
                _ => TextFont::Default,
            },
            color: e["color"]
                .as_str()
                .map(|s| parse_hex_color(s, palette))
                .unwrap_or([1.0, 1.0, 1.0, 1.0]),
            outline_color: e["outlineColor"]
                .as_str()
                .map(|s| parse_hex_color(s, palette))
                .unwrap_or([0.0, 0.0, 0.0, 0.0]),
            pos: [
                e["textPosition"][0].as_f64().unwrap_or(50.0),
                e["textPosition"][1].as_f64().unwrap_or(50.0),
            ],
            size: e["size"].as_f64().unwrap_or(8.0),
            angle: e["angle"].as_f64().unwrap_or(0.0),
            fade_out_rate: e["fadeOutRate"].as_f64().unwrap_or(10.0),
            fade_out_duration: e["fadeOutDuration"].as_f64().unwrap_or(0.0),
            mode: match e["mode"].as_str() {
                Some("HideAbruptly") => FloatingTextMode::HideAbruptly,
                Some("Never") => FloatingTextMode::Never,
                _ => FloatingTextMode::FadeOut,
            },
            anchor: TextAnchor::parse(e["anchor"].as_str().unwrap_or("MiddleCenter")),
        }),
        "AdvanceText" => EventKind::AdvanceText {
            id: e["id"].as_i64().unwrap_or(0) as i32,
            fade_out_duration: opt_f64(&e["fadeOutDuration"]),
        },
        "Move" => EventKind::MoveDecoration(MoveDecorationEvent {
            target: e["target"].as_str().unwrap_or("").to_string(),
            pos_x: opt_f64(&e["position"][0]),
            pos_y: opt_f64(&e["position"][1]),
            scale_x: opt_f64(&e["scale"][0]),
            scale_y: opt_f64(&e["scale"][1]),
            angle: opt_f64(&e["angle"]),
            duration: e["duration"].as_f64().unwrap_or(0.0),
            ease: Ease::parse(e["ease"].as_str().unwrap_or("Linear")),
        }),
        "SetVisible" => EventKind::SetVisible {
            target: e["target"].as_str().unwrap_or("").to_string(),
            visible: e["visible"].as_bool().unwrap_or(false),
        },
        "SetVFXPreset" => {
            let pname = e["preset"].as_str().unwrap_or("");
            let Some(preset) = VfxPreset::parse(pname) else {
                unknown_vfx.push(pname.to_string());
                return None;
            };
            let enable = if preset == VfxPreset::DisableAll {
                true
            } else {
                e["enable"].as_bool().unwrap_or(true)
            };
            EventKind::SetVfxPreset(VfxPresetEvent {
                rooms: parse_rooms(&e["rooms"]),
                preset,
                enable,
                intensity: e["intensity"].as_f64().unwrap_or(100.0),
                threshold: e["threshold"].as_f64().unwrap_or(0.3),
                color: e["color"]
                    .as_str()
                    .map(|s| parse_hex_color(s, palette))
                    .unwrap_or([1.0, 1.0, 1.0, 1.0]),
                pos: [
                    e["position"][0].as_f64().unwrap_or(50.0),
                    e["position"][1].as_f64().unwrap_or(50.0),
                ],
                xy_speed: [
                    e["xySpeed"][0].as_f64().unwrap_or(0.0),
                    e["xySpeed"][1].as_f64().unwrap_or(0.0),
                ],
                speed_perc: e["speedPerc"].as_f64().unwrap_or(100.0),
                duration: e["duration"].as_f64().unwrap_or(0.0),
                ease: Ease::parse(e["ease"].as_str().unwrap_or("Linear")),
            })
        }
        "RandomImage" | "ShowAsset" => EventKind::RandomImage {
            rooms: parse_rooms(&e["rooms"]),
            pos: [
                e["position"][0].as_f64().unwrap_or(50.0),
                e["position"][1].as_f64().unwrap_or(50.0),
            ],
            scale: e["scale"].as_f64().unwrap_or(0.45),
            duration: e["duration"].as_f64().unwrap_or(2.0),
            fade_out_duration: e["fadeOutDuration"].as_f64().unwrap_or(0.5),
            source: e["source"]
                .as_str()
                .or_else(|| e["class"].as_str())
                .unwrap_or("pictures")
                .to_owned(),
        },
        _ => return None,
    };

    Some(TimelineEvent {
        beat,
        time_sec,
        order,
        kind,
    })
}

fn expand_event<'a>(
    e: &'a Value,
    base_beat: f64,
    meter: f64,
    depth: usize,
    tags: &HashMap<&str, (f64, Vec<&'a Value>)>,
    crotchet: f64,
    palette: &[[f32; 4]],
    out: &mut Vec<TimelineEvent>,
    unknown_vfx: &mut Vec<String>,
) -> Result<(), String> {
    if depth > 12 || out.len() >= 200_000 {
        return Err("Tag expansion exceeds 12 levels or 200000 events".into());
    }
    let beat = base_beat + event_beat(e, meter);
    if e["type"].as_str() == Some("TagAction") {
        if e["Action"].as_str() == Some("Run") {
            if let Some(tag_name) = e["Tag"].as_str() {
                if let Some((origin, children)) = tags.get(tag_name) {
                    for child in children {
                        expand_event(child, beat - *origin, meter, depth + 1, tags, crotchet, palette, out, unknown_vfx)?;
                    }
                }
            }
        }
        return Ok(());
    }
    let order = out.len();
    if let Some(ev) = parse_event_value(e, beat, order, crotchet, palette, unknown_vfx) {
        out.push(ev);
    }
    Ok(())
}

pub fn load_chart(json_bytes: &[u8]) -> Result<Chart, String> {
    let bytes = json_bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(json_bytes);
    let doc: Value = serde_json::from_slice(bytes).map_err(|e| format!("chart parse: {e}"))?;

    let palette: Vec<[f32; 4]> = doc["colorPalette"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .map(|v| parse_hex_color(v.as_str().unwrap_or("FFFFFFFF"), &[]))
                .collect()
        })
        .unwrap_or_default();

    let raw_events = doc["events"].as_array().ok_or("chart missing events")?;

    let beats_per_bar = doc["beatsPerBar"].as_f64().unwrap_or(8.0);
    if !(1.0..=64.0).contains(&beats_per_bar) || beats_per_bar.fract() != 0.0 {
        return Err("beatsPerBar must be an integer from 1 to 64".into());
    }
    let offset_sec = doc["offsetMs"].as_f64().unwrap_or(0.0) / 1000.0;
    let mut song_file = String::new();
    let mut bpm = 180.0;
    let mut volume = 1.0;
    for e in raw_events {
        if e["type"].as_str() == Some("PlaySong") {
            song_file = e["song"]["filename"].as_str().unwrap_or("").to_owned();
            bpm = e["bpm"].as_f64().unwrap_or(180.0);
            volume = e["song"]["volume"].as_f64().unwrap_or(100.0) / 100.0;
            break;
        }
    }
    if !(1.0..=1000.0).contains(&bpm) || !(0.0..=1.0).contains(&volume) {
        return Err("Expected BPM 1..1000 and song.volume 0..100".into());
    }
    let crotchet = 60.0 / bpm;

    // Some reusable sequences are authored at absolute song positions.
    // Rebase only explicitly named groups, preserving intentional delays elsewhere.
    let relative: std::collections::HashSet<_> = doc["relativeTags"]
        .as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let mut tags: HashMap<&str, (f64, Vec<&Value>)> = HashMap::new();
    for e in raw_events {
        if let Some(tag) = e["tag"].as_str().filter(|s| !s.is_empty()) {
            let (origin, children) = tags.entry(tag).or_default();
            if relative.contains(tag) {
                let beat = event_beat(e, beats_per_bar);
                if children.is_empty() || beat < *origin { *origin = beat; }
            }
            children.push(e);
        }
    }

    let mut unresolved_tags = Vec::new();
    for (index, e) in raw_events.iter().enumerate() {
        let kind = e["type"].as_str().unwrap_or("");
        if matches!(kind, "NewWindowDance" | "WindowResize" | "HideWindow" | "SetWindowContent" | "RenameWindow")
            && e.get("y").is_some() && !matches!(e["y"].as_u64(), Some(0..=7)) {
            return Err(format!("events[{index}]: window y must be 0..7"));
        }
        if let Some(rooms) = e["rooms"].as_array() {
            if rooms.iter().any(|r| !matches!(r.as_u64(), Some(0..=4))) {
                return Err(format!("events[{index}]: room must be 0..4"));
            }
        }
        if kind == "TagAction" && e["Action"] == "Run" {
            let name = e["Tag"].as_str().unwrap_or("");
            if !tags.contains_key(name) && !unresolved_tags.iter().any(|s| s == name) {
                unresolved_tags.push(name.to_owned());
            }
        }
    }
    let mut events = Vec::with_capacity(raw_events.len() + 1024);
    let mut unknown_vfx = Vec::new();
    for e in raw_events {
        let has_tag = e["tag"].as_str().is_some_and(|s| !s.is_empty());
        if !has_tag {
            expand_event(e, 0.0, beats_per_bar, 0, &tags, crotchet, &palette, &mut events, &mut unknown_vfx)?;
        }
    }

    // Apply the song offset once after nested tag expansion.
    for event in &mut events {
        event.time_sec += offset_sec;
    }
    events.sort_by(|a, b| {
        a.beat
            .partial_cmp(&b.beat)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.order.cmp(&b.order))
    });

    let total_vfx_events = events
        .iter()
        .filter(|e| matches!(e.kind, EventKind::SetVfxPreset(_)))
        .count();

    let end_beat = events.last().map(|e| e.beat).unwrap_or(0.0);
    let end_sec = (end_beat * crotchet + offset_sec).max(0.0);

    let decorations = doc["decorations"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|d| {
                    let id = d["id"].as_str()?.to_string();
                    let mut filename = d["filename"].as_str().unwrap_or("").to_string();
                    if filename.is_empty() {
                        return None;
                    }
                    if !filename.ends_with(".png") {
                        filename.push_str(".png");
                    }
                    let rooms = parse_rooms(&d["rooms"]);
                    let depth = d["depth"].as_i64().unwrap_or(0) as i32;
                    let visible = d["visible"].as_bool().unwrap_or(true);
                    let class_name = d["assetClass"].as_str()?;
                    let tint = d["color"].as_str()
                        .or_else(|| doc["decoColors"][class_name].as_str())
                        .filter(|s| *s != "original")
                        .map(|s| parse_hex_color(s, &palette));
                    Some(DecorationDef {
                        asset_class: AssetClass::parse(class_name)?,
                        tint,
                        id,
                        filename,
                        rooms: if rooms.is_empty() { vec![0] } else { rooms },
                        depth,
                        visible,
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    Ok(Chart {
        hide_jizura_text: doc["hideJizuraText"].as_bool().unwrap_or(false),
        jizura_lyrics: doc["jizuraLyrics"].as_bool().unwrap_or(false),
        deco_layer: doc["decoLayer"].as_bool().unwrap_or(false),
        title: doc["title"].as_str().unwrap_or("Window Dance").to_owned(),
        primary_backdrop: doc["primaryBackdrop"].as_bool().unwrap_or(false),
        smooth_moves: doc["smoothMoves"].as_bool().unwrap_or(false),
        beats_per_bar,
        offset_sec,
        song_file,
        bpm,
        volume,
        events,
        decorations,
        end_beat,
        end_sec,
        total_vfx_events,
        unknown_vfx,
        unresolved_tags,
    })
}

/// Parses Unity/TMP rich-text `<color="#RRGGBB[AA]">...</color>` tags inside a string slice.
pub fn parse_rich_spans(s: &str, default_color: [f32; 4]) -> Vec<TextSpan> {
    let mut out = Vec::new();
    let mut color_stack: Vec<[f32; 4]> = Vec::new();
    let mut cur = String::new();
    let bytes = s.as_bytes();
    let mut i = 0;

    let flush = |cur: &mut String, stack: &[[f32; 4]], out: &mut Vec<TextSpan>| {
        if !cur.is_empty() {
            out.push(TextSpan {
                text: std::mem::take(cur),
                color: stack.last().copied().or(Some(default_color)),
            });
        }
    };

    while i < bytes.len() {
        if bytes[i] == b'<' {
            if let Some(rel_end) = s[i..].find('>') {
                let tag = &s[i + 1..i + rel_end];
                if let Some(val) = tag.strip_prefix("color=") {
                    flush(&mut cur, &color_stack, &mut out);
                    let cleaned = val.trim_matches('"').trim_matches('\'');
                    let mut c = parse_hex_color(cleaned, &[]);
                    c[3] *= default_color[3];
                    color_stack.push(c);
                    i += rel_end + 1;
                    continue;
                } else if tag == "/color" {
                    flush(&mut cur, &color_stack, &mut out);
                    color_stack.pop();
                    i += rel_end + 1;
                    continue;
                } else if tag == "b" || tag == "/b" || tag == "i" || tag == "/i" {
                    i += rel_end + 1;
                    continue;
                }
            }
        }
        let ch = s[i..].chars().next().unwrap();
        cur.push(ch);
        i += ch.len_utf8();
    }
    flush(&mut cur, &color_stack, &mut out);
    out
}

/// Splits FloatingText raw text into `(line_idx, visible_up_to_syllable)` entries.
pub fn split_floating_lines(raw: &str) -> Vec<Vec<String>> {
    // Actual LF advances the caption. A literal backslash-n wraps within it.
    let normalized = raw.replace('\r', "").replace("\\r", "");
    normalized.trim_end_matches(['/', '\n']).split('\n').map(|line| {
        let mut parts = vec![String::new()];
        let mut tag = false;
        for c in line.chars() {
            match c {
                '<' => tag = true,
                '>' => tag = false,
                '/' if !tag => {parts.push(String::new()); continue;}
                _ => {}
            }
            parts.last_mut().unwrap().push(c);
        }
        parts.into_iter().map(|part|part.replace("\\n", "\n")).collect()
    }).collect()
}

#[test]
fn caption_boundaries() {
    let lines=split_floating_lines("a/\\nb\n<color=red>c</color>/d/\n");
    assert_eq!(lines[0], ["a","\nb"]);
    assert_eq!(lines[1], ["<color=red>c</color>","d"]);
    assert_eq!(lines.len(),2);
}

