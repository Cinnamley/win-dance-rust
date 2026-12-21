use crate::chart::{
    DancePreset, EasingType, HideWindowEvent, PivotAnchorType, PivotMode, ReferenceType,
    RenameWindowEvent, SamePresetBehavior, SetWindowContentEvent, WindowContentMode,
    WindowDanceEvent, WindowNameAction, WindowResizeEvent, ZoomMode,
};
use crate::easing::{eased_value, Ease, Tween};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

pub const DEFAULT_TITLE: &str = "Window Dance";
pub const BASE_W: f64 = 352.0;
pub const BASE_H: f64 = 198.0;

#[derive(Clone, Debug)]
struct PresetInfo {
    preset: DancePreset,
    use_circle: bool,
    #[allow(dead_code)]
    same_preset_behavior: SamePresetBehavior,
    pos: [f64; 2],       // 0..1 normalized screen coordinates
    speed: f64,          // screen diagonals (or revs) per second
    amplitude: [f64; 2], // 0..1 fraction of screen / diagonal
    angle: f64,          // radians
    frequency: f64,      // Hz (cycles per second)
    period: f64,         // seconds
    ease_type: EasingType,
    sub_ease: Ease,
    #[allow(dead_code)]
    ease_dur: f64, // seconds
    #[allow(dead_code)]
    ease: Ease,
}

impl Default for PresetInfo {
    fn default() -> Self {
        Self {
            preset: DancePreset::Move,
            use_circle: false,
            same_preset_behavior: SamePresetBehavior::Reset,
            pos: [0.5, 0.5],
            speed: 0.0,
            amplitude: [0.0, 0.0],
            angle: 0.0,
            frequency: 1.0,
            period: 0.0,
            ease_type: EasingType::Repeat,
            sub_ease: Ease::Linear,
            ease_dur: 0.0,
            ease: Ease::Linear,
        }
    }
}

/// Deterministic xorshift PRNG for `ShakePer` (matches `Random.insideUnitCircle` distribution).
struct ShakeRng(u64);

impl ShakeRng {
    fn next_f64(&mut self) -> f64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        (x as f64) / (u64::MAX as f64)
    }

    fn inside_unit_circle(&mut self) -> [f64; 2] {
        let r = self.next_f64().sqrt();
        let a = self.next_f64() * TAU;
        [r * a.cos(), r * a.sin()]
    }
}

#[derive(Clone, Copy, Debug)]
pub struct WindowRect {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
}

#[derive(Clone, Debug)]
pub struct WindowDancer {
    pub id: usize,
    pub visible: bool,
    pub transparent: bool,
    pub frameless: bool,
    pub lyric_overlay: bool,
    pub title: String,
    pub default_title: String,
    /// Room index `0..=3`, or `4` / `-1` for `OnTop` (composited overlay room).
    pub room_index: i32,

    pub screen_res: [f64; 2],
    pub base_view_size: [f64; 2],
    pub view_size: [f64; 2],

    current_preset: PresetInfo,
    time_spent_on_preset: f64,
    time_of_last_reset: f64,
    preset_changed: bool,

    transition_v: Tween,
    x_pos: Tween,
    y_pos: Tween,
    angle: Tween,
    amp_x: Tween,
    amp_y: Tween,

    pivot: [f64; 2],
    pivot_edge_v: [f64; 2],
    cached_pivot: [f64; 2],
    x_pivot_tween: Tween,
    y_pivot_tween: Tween,
    x_pivot_is_edge: bool,
    y_pivot_is_edge: bool,

    x_scale: Tween,
    y_scale: Tween,
    x_anchor: PivotAnchorType,
    y_anchor: PivotAnchorType,
    edge_anchor_start_scale_x: f64,
    edge_anchor_start_pivot_x: f64,
    edge_anchor_start_scale_y: f64,
    edge_anchor_start_pivot_y: f64,

    /// Per-window viewport camera (`SetWindowContent` / `Window.material` properties).
    pub cam_pos_x: Tween, // `_PosX` (-0.5..0.5, default 0.0)
    pub cam_pos_y: Tween, // `_PosY` (-0.5..0.5, default 0.0)
    pub zoom_mode: ZoomMode,
    pub cam_scale: Tween, // `_Scale` (default 1.0)
    pub cam_angle: Tween, // `_Angle` in radians (default 0.0)

    cached_center: [f64; 2],
    current_center: [f64; 2],

    last_shake_time: f64,
    last_shake_offset: [f64; 2],
    current_shake_target: [f64; 2],
    rng_state: u64,
}

impl WindowDancer {
    pub fn new(id: usize, screen_w: f64, screen_h: f64) -> Self {
        let base_scale = window_scale_for_dancing(screen_w, screen_h);
        let base_w = (BASE_W * base_scale).round();
        let base_h = (BASE_H * base_scale).round();
        let center = [screen_w * 0.5, screen_h * 0.5];
        Self {
            id,
            visible: id == 0,
            transparent: false,
            frameless: false,
            lyric_overlay: false,
            title: DEFAULT_TITLE.to_string(),
            default_title: DEFAULT_TITLE.to_string(),
            room_index: (id % 4) as i32,
            screen_res: [screen_w, screen_h],
            base_view_size: [base_w, base_h],
            view_size: [base_w, base_h],
            current_preset: PresetInfo::default(),
            time_spent_on_preset: 0.0,
            time_of_last_reset: 0.0,
            preset_changed: false,
            transition_v: Tween::new(1.0),
            x_pos: Tween::new(0.5),
            y_pos: Tween::new(0.5),
            angle: Tween::new(0.0),
            amp_x: Tween::new(0.0),
            amp_y: Tween::new(0.0),
            pivot: [0.5, 0.5],
            pivot_edge_v: [0.0, 0.0],
            cached_pivot: [0.5, 0.5],
            x_pivot_tween: Tween::new(0.5),
            y_pivot_tween: Tween::new(0.5),
            x_pivot_is_edge: false,
            y_pivot_is_edge: false,
            x_scale: Tween::new(1.0),
            y_scale: Tween::new(1.0),
            x_anchor: PivotAnchorType::None,
            y_anchor: PivotAnchorType::None,
            edge_anchor_start_scale_x: 1.0,
            edge_anchor_start_pivot_x: 0.5,
            edge_anchor_start_scale_y: 1.0,
            edge_anchor_start_pivot_y: 0.5,
            cam_pos_x: Tween::new(0.0),
            cam_pos_y: Tween::new(0.0),
            zoom_mode: ZoomMode::None,
            cam_scale: Tween::new(1.0),
            cam_angle: Tween::new(0.0),
            cached_center: center,
            current_center: center,
            last_shake_time: 0.0,
            last_shake_offset: [0.0, 0.0],
            current_shake_target: [0.0, 0.0],
            rng_state: 0x9E37_79B9_7F4A_7C15 ^ ((id as u64 + 1).wrapping_mul(0xBF58_476D_1CE4_E5B9)),
        }
    }

    pub fn set_screen_resolution(&mut self, w: f64, h: f64) {
        self.screen_res = [w.max(1.0), h.max(1.0)];
        let s = window_scale_for_dancing(self.screen_res[0], self.screen_res[1]);
        self.base_view_size = [(BASE_W * s).round(), (BASE_H * s).round()];
    }

    fn sync_pivot_and_scale(&mut self, now: f64) {
        let sx = self.x_scale.get(now).max(0.001);
        let sy = self.y_scale.get(now).max(0.001);
        if matches!(
            self.x_anchor,
            PivotAnchorType::LeftEdge | PivotAnchorType::RightEdge
        ) && self.x_scale.is_active(now)
        {
            let dir = if self.x_anchor == PivotAnchorType::RightEdge {
                1.0 - self.edge_anchor_start_pivot_x
            } else {
                -self.edge_anchor_start_pivot_x
            };
            let delta = (sx - self.edge_anchor_start_scale_x) * dir;
            self.pivot[0] = self.edge_anchor_start_pivot_x + delta / sx;
        } else if !self.x_pivot_is_edge {
            self.pivot[0] = self.x_pivot_tween.get(now);
        } else {
            self.pivot_edge_v[0] = self.x_pivot_tween.get(now);
        }

        if matches!(
            self.y_anchor,
            PivotAnchorType::BottomEdge | PivotAnchorType::TopEdge
        ) && self.y_scale.is_active(now)
        {
            let dir = if self.y_anchor == PivotAnchorType::TopEdge {
                1.0 - self.edge_anchor_start_pivot_y
            } else {
                -self.edge_anchor_start_pivot_y
            };
            let delta = (sy - self.edge_anchor_start_scale_y) * dir;
            self.pivot[1] = self.edge_anchor_start_pivot_y + delta / sy;
        } else if !self.y_pivot_is_edge {
            self.pivot[1] = self.y_pivot_tween.get(now);
        } else {
            self.pivot_edge_v[1] = self.y_pivot_tween.get(now);
        }

        // Apply final anchored pivot value once scale tween completes.
        if !self.x_scale.is_active(now)
            && matches!(
                self.x_anchor,
                PivotAnchorType::LeftEdge | PivotAnchorType::RightEdge
            )
        {
            let dir = if self.x_anchor == PivotAnchorType::RightEdge {
                1.0 - self.edge_anchor_start_pivot_x
            } else {
                -self.edge_anchor_start_pivot_x
            };
            let delta = (sx - self.edge_anchor_start_scale_x) * dir;
            self.pivot[0] = self.edge_anchor_start_pivot_x + delta / sx;
            self.x_pivot_tween = Tween::new(self.pivot[0]);
            self.x_anchor = PivotAnchorType::None;
        }
        if !self.y_scale.is_active(now)
            && matches!(
                self.y_anchor,
                PivotAnchorType::BottomEdge | PivotAnchorType::TopEdge
            )
        {
            let dir = if self.y_anchor == PivotAnchorType::TopEdge {
                1.0 - self.edge_anchor_start_pivot_y
            } else {
                -self.edge_anchor_start_pivot_y
            };
            let delta = (sy - self.edge_anchor_start_scale_y) * dir;
            self.pivot[1] = self.edge_anchor_start_pivot_y + delta / sy;
            self.y_pivot_tween = Tween::new(self.pivot[1]);
            self.y_anchor = PivotAnchorType::None;
        }

        self.view_size = [
            (self.base_view_size[0] * sx).max(1.0),
            (self.base_view_size[1] * sy).max(1.0),
        ];
    }

    pub fn apply_dance(&mut self, ev: &WindowDanceEvent, now: f64, crotchet: f64) {
        // Bring current state up to date before changing preset (mirrors WindowDancer.ChangePreset).
        self.update_internal(now);

        let prev = self.current_preset.clone();
        let prev_center = [
            self.current_center[0] + (self.cached_pivot[0] - 0.5) * self.view_size[0],
            self.current_center[1] + (self.cached_pivot[1] - 0.5) * self.view_size[1],
        ];
        self.cached_center = prev_center;
        let prev_norm = [
            prev_center[0] / self.screen_res[0],
            prev_center[1] / self.screen_res[1],
        ];

        let behavior = if ev.preset == DancePreset::Move {
            SamePresetBehavior::Keep
        } else {
            ev.same_preset_behavior
        };

        let speed = ev.speed.unwrap_or(0.0) / 100.0 / crotchet;
        let freq = ev.frequency.unwrap_or(1.0) / crotchet;
        let period = ev.period.unwrap_or(0.0) * crotchet;
        let ease_dur = ev.easing_duration * crotchet;

        let mut next = PresetInfo {
            preset: ev.preset,
            use_circle: ev.use_circle,
            same_preset_behavior: behavior,
            pos: [
                ev.pos_x.unwrap_or(0.0) / 100.0,
                ev.pos_y.unwrap_or(0.0) / 100.0,
            ],
            speed,
            amplitude: [
                ev.amp_x.unwrap_or(0.0) / 100.0,
                ev.amp_y.unwrap_or(0.0) / 100.0,
            ],
            angle: ev.angle.unwrap_or(0.0).to_radians(),
            frequency: freq,
            period,
            ease_type: ev.ease_type,
            sub_ease: ev.sub_ease,
            ease_dur,
            ease: ev.ease,
        };

        let preset_changed =
            next.preset != prev.preset || behavior == SamePresetBehavior::Reset;
        self.preset_changed = preset_changed;

        let using_x = ev.pos_x.is_some();
        let using_y = ev.pos_y.is_some();
        let using_angle = ev.angle.is_some();
        let using_amp_x = ev.amp_x.is_some();
        let using_amp_y = ev.amp_y.is_some();

        if !preset_changed {
            self.time_spent_on_preset += now - self.time_of_last_reset;
            next.speed = prev.speed;
            next.frequency = prev.frequency;
            if next.preset == DancePreset::Wrap {
                next.angle = prev.angle;
            }
        } else {
            self.time_spent_on_preset = 0.0;
            if !using_x {
                next.pos[0] = prev_norm[0];
            }
            if !using_y {
                next.pos[1] = prev_norm[1];
            }
            if next.preset == DancePreset::ShakePer {
                self.last_shake_time = 0.0;
                self.last_shake_offset = [0.0, 0.0];
                let mut rng = ShakeRng(self.rng_state);
                self.current_shake_target = rng.inside_unit_circle();
                self.rng_state = rng.0;
            } else if next.preset == DancePreset::Move {
                self.x_pos = Tween::new(prev_norm[0]);
                self.y_pos = Tween::new(prev_norm[1]);
            }
        }

        self.current_preset = next;
        self.time_of_last_reset = now;

        if preset_changed {
            self.x_pos = Tween::new(self.x_pos.get(now));
            self.y_pos = Tween::new(self.y_pos.get(now));
            self.angle = Tween::new(self.angle.get(now));
            self.amp_x = Tween::new(self.amp_x.get(now));
            self.amp_y = Tween::new(self.amp_y.get(now));
            self.transition_v.set_from_to(0.0, 1.0, now, ease_dur, ev.ease);
        }

        if using_x {
            self.x_pos.set(self.current_preset.pos[0], now, ease_dur, ev.ease);
        }
        if using_y {
            self.y_pos.set(self.current_preset.pos[1], now, ease_dur, ev.ease);
        }
        if using_angle {
            self.angle.set(self.current_preset.angle, now, ease_dur, ev.ease);
        }
        if using_amp_x {
            self.amp_x.set(self.current_preset.amplitude[0], now, ease_dur, ev.ease);
        }
        if using_amp_y {
            self.amp_y.set(self.current_preset.amplitude[1], now, ease_dur, ev.ease);
        }

        let target_ref = if ev.preset == DancePreset::Move {
            ev.reference
        } else {
            ReferenceType::Center
        };
        let in_center_mode = self.pivot_edge_v[0] == 0.0 && self.pivot_edge_v[1] == 0.0;
        if target_ref == ReferenceType::Edge || !in_center_mode {
            self.set_pivot(
                Some(0.5),
                Some(0.5),
                target_ref,
                target_ref,
                ease_dur,
                ev.ease,
                now,
            );
        }

        self.update_internal(now);
    }

    pub fn apply_resize(&mut self, ev: &WindowResizeEvent, now: f64, crotchet: f64) {
        self.sync_pivot_and_scale(now);
        let dur = ev.duration * crotchet;
        let anchor = if ev.pivot_mode == PivotMode::AnchorEdge {
            ev.anchor_type
        } else {
            PivotAnchorType::None
        };

        if ev.scale_x.is_some() || ev.scale_y.is_some() {
            if ev.zoom_mode == ZoomMode::None && self.zoom_mode != ZoomMode::None {
                self.cam_scale = Tween::new(self.viewport_zoom(now));
                self.zoom_mode = ZoomMode::None;
            }
            let max_s = if ev.clamp_scale { 2.0 } else { 10.0 };
            let sx_opt = ev.scale_x.map(|v| v.min(max_s).max(0.01));
            let sy_opt = ev.scale_y.map(|v| v.min(max_s).max(0.01));

            if let Some(sx) = sx_opt {
                // Interrupt a previous anchored resize at its current pivot.
                if self.x_anchor != PivotAnchorType::None {
                    self.x_pivot_tween = Tween::new(self.pivot[0]);
                    self.x_anchor = PivotAnchorType::None;
                }
                if matches!(
                    anchor,
                    PivotAnchorType::LeftEdge | PivotAnchorType::RightEdge
                ) {
                    self.x_anchor = anchor;
                    self.x_pivot_is_edge = false;
                    self.x_pivot_tween = Tween::new(self.pivot[0]);
                    self.pivot_edge_v[0] = 0.0;
                    self.edge_anchor_start_scale_x = self.x_scale.get(now).max(0.001);
                    self.edge_anchor_start_pivot_x = self.pivot[0];
                }
                self.x_scale.set(sx, now, dur, ev.ease);
            }
            if let Some(sy) = sy_opt {
                // Interrupt a previous anchored resize at its current pivot.
                if self.y_anchor != PivotAnchorType::None {
                    self.y_pivot_tween = Tween::new(self.pivot[1]);
                    self.y_anchor = PivotAnchorType::None;
                }
                if matches!(
                    anchor,
                    PivotAnchorType::BottomEdge | PivotAnchorType::TopEdge
                ) {
                    self.y_anchor = anchor;
                    self.y_pivot_is_edge = false;
                    self.y_pivot_tween = Tween::new(self.pivot[1]);
                    self.pivot_edge_v[1] = 0.0;
                    self.edge_anchor_start_scale_y = self.y_scale.get(now).max(0.001);
                    self.edge_anchor_start_pivot_y = self.pivot[1];
                }
                self.y_scale.set(sy, now, dur, ev.ease);
            }

            if ev.zoom_mode != ZoomMode::None {
                self.zoom_mode = ev.zoom_mode;
            }
        }

        if ev.pivot_mode == PivotMode::Default && (ev.pivot_x.is_some() || ev.pivot_y.is_some()) {
            self.set_pivot(
                ev.pivot_x.map(|v| v / 100.0),
                ev.pivot_y.map(|v| v / 100.0),
                ReferenceType::Center,
                ReferenceType::Center,
                dur,
                ev.ease,
                now,
            );
        }

        self.update_internal(now);
    }

    #[allow(clippy::too_many_arguments)]
    fn set_pivot(
        &mut self,
        px: Option<f64>,
        py: Option<f64>,
        ref_x: ReferenceType,
        ref_y: ReferenceType,
        dur: f64,
        ease: Ease,
        now: f64,
    ) {
        if let Some(x) = px {
            self.x_anchor = PivotAnchorType::None;
            if ref_x == ReferenceType::Edge {
                self.x_pivot_is_edge = true;
                self.x_pivot_tween.set_from_to(self.pivot_edge_v[0], 1.0, now, dur, ease);
            } else {
                self.x_pivot_is_edge = false;
                self.pivot_edge_v[0] = 0.0;
                self.pivot[0] = self.cached_pivot[0];
                self.x_pivot_tween.set_from_to(self.pivot[0], x, now, dur, ease);
            }
        }
        if let Some(y) = py {
            self.y_anchor = PivotAnchorType::None;
            if ref_y == ReferenceType::Edge {
                self.y_pivot_is_edge = true;
                self.y_pivot_tween.set_from_to(self.pivot_edge_v[1], 1.0, now, dur, ease);
            } else {
                self.y_pivot_is_edge = false;
                self.pivot_edge_v[1] = 0.0;
                self.pivot[1] = self.cached_pivot[1];
                self.y_pivot_tween.set_from_to(self.pivot[1], y, now, dur, ease);
            }
        }
    }

    pub fn apply_content(&mut self, ev: &SetWindowContentEvent, now: f64, crotchet: f64) {
        if let Some(mode) = ev.content_mode {
            self.room_index = if mode == WindowContentMode::OnTop {
                4 // OnTop overlay room
            } else {
                ev.room_index.unwrap_or(0).clamp(0, 3)
            };
        }
        let dur = ev.duration * crotchet;
        if let Some(px) = ev.pos_x {
            self.cam_pos_x.set(px / 100.0 - 0.5, now, dur, ev.ease);
        }
        if let Some(py) = ev.pos_y {
            self.cam_pos_y.set(py / 100.0 - 0.5, now, dur, ev.ease);
        }
        if let Some(angle) = ev.angle {
            self.cam_angle.set(angle.to_radians(), now, dur, ev.ease);
        }
        if let Some(zoom) = ev.zoom {
            let from = self.viewport_zoom(now);
            self.zoom_mode = ZoomMode::None;
            self.cam_scale.set_from_to(from, (zoom / 100.0).max(0.01), now, dur, ev.ease);
        }
    }

    // Fill and Fit follow the animated window size until the next explicit zoom.
    pub fn viewport_zoom(&self, now: f64) -> f64 {
        let x = self.x_scale.get(now);
        let y = self.y_scale.get(now);
        match self.zoom_mode {
            ZoomMode::Fill => x.max(y),
            ZoomMode::Fit => x.min(y),
            ZoomMode::None => self.cam_scale.get(now),
        }.max(0.01)
    }

    pub fn is_transparent(&self) -> bool {
        self.transparent || self.lyric_overlay
    }

    pub fn apply_hide(&mut self, ev: &HideWindowEvent) {
        self.visible = ev.show;
        if let Some(t) = ev.transparent {
            self.transparent = t;
        }
        if let Some(f) = ev.frameless {
            self.frameless = f;
        }
    }

    pub fn apply_rename(&mut self, ev: &RenameWindowEvent) {
        match ev.action {
            WindowNameAction::Reset => self.title.clone_from(&self.default_title),
            WindowNameAction::Set => self.title = ev.text.clone(),
            WindowNameAction::Append => self.title.push_str(&ev.text),
        }
    }

    fn update_internal(&mut self, now: f64) -> WindowRect {
        self.sync_pivot_and_scale(now);
        let size = self.view_size;
        let sr = self.screen_res;
        let t = (now - self.time_of_last_reset) + self.time_spent_on_preset;

        let base_pos = if self.preset_changed {
            [
                self.current_preset.pos[0] * sr[0],
                self.current_preset.pos[1] * sr[1],
            ]
        } else {
            [self.x_pos.get(now) * sr[0], self.y_pos.get(now) * sr[1]]
        };
        let amp = if self.preset_changed {
            self.current_preset.amplitude
        } else {
            [self.amp_x.get(now), self.amp_y.get(now)]
        };
        let angle = if self.preset_changed {
            self.current_preset.angle
        } else {
            self.angle.get(now)
        };

        let mut pos = match self.current_preset.preset {
            DancePreset::Move => [self.x_pos.get(now) * sr[0], self.y_pos.get(now) * sr[1]],
            DancePreset::Sway => {
                let p = t * self.current_preset.frequency;
                let frac = p.rem_euclid(1.0);
                let odd = (p.floor() as i64) % 2 != 0;
                let diag = diagonal(angle, sr);
                let dir = angle_to_vec(angle);
                let k = if self.current_preset.ease_type == EasingType::Mirror {
                    let u = if odd { 1.0 - frac } else { frac };
                    eased_value(0.0, 1.0, u, self.current_preset.sub_ease)
                } else {
                    let start = if odd { 1.0 } else { 0.0 };
                    eased_value(start, 1.0 - start, frac, self.current_preset.sub_ease)
                };
                [
                    base_pos[0] + amp[0] * diag * dir[0] * k,
                    base_pos[1] + amp[0] * diag * dir[1] * k,
                ]
            }
            DancePreset::Wrap => {
                let bounds = [sr[0] + size[0], sr[1] + size[1]];
                let d1 = diagonal(angle, bounds);
                let d2 = diagonal(angle + FRAC_PI_2, bounds);
                let dir1 = angle_to_vec(angle);
                let dir2 = angle_to_vec(angle + FRAC_PI_2);
                let wave_mag = (TAU * t * self.current_preset.frequency).sin()
                    * (amp[0] * 0.5)
                    * d2;
                let drift_mag = d1 * (t * self.current_preset.speed);
                let raw_x = base_pos[0] + size[0] * 0.5 + dir1[0] * drift_mag + dir2[0] * wave_mag;
                let raw_y = base_pos[1] + size[1] * 0.5 + dir1[1] * drift_mag + dir2[1] * wave_mag;
                [
                    raw_x.rem_euclid(bounds[0]) - size[0] * 0.5,
                    raw_y.rem_euclid(bounds[1]) - size[1] * 0.5,
                ]
            }
            DancePreset::Ellipse => {
                let ang = angle - TAU * self.current_preset.speed * t;
                let dir = angle_to_vec(ang);
                let radii = if self.current_preset.use_circle {
                    [amp[0] * sr[0].min(sr[1]); 2]
                } else {
                    [amp[0] * sr[0], amp[1] * sr[1]]
                };
                [
                    base_pos[0] + radii[0] * dir[0],
                    base_pos[1] + radii[1] * dir[1],
                ]
            }
            DancePreset::ShakePer => {
                if (t - self.last_shake_time) * self.current_preset.frequency >= 1.0 {
                    self.last_shake_offset = self.current_shake_target;
                    let mut rng = ShakeRng(self.rng_state);
                    self.current_shake_target = rng.inside_unit_circle();
                    self.rng_state = rng.0;
                    self.last_shake_time = t;
                }
                let period = self.current_preset.period.max(0.001);
                let u = ((t - self.last_shake_time) / period).clamp(0.0, 1.0);
                let k = eased_value(0.0, 1.0, u, self.current_preset.sub_ease);
                let ox = self.last_shake_offset[0]
                    + (self.current_shake_target[0] - self.last_shake_offset[0]) * k;
                let oy = self.last_shake_offset[1]
                    + (self.current_shake_target[1] - self.last_shake_offset[1]) * k;
                [
                    base_pos[0] + ox * amp[0] * sr[0],
                    base_pos[1] + oy * amp[1] * sr[1],
                ]
            }
        };

        if self.preset_changed && self.current_preset.preset != DancePreset::Move {
            let tv = self.transition_v.get(now);
            pos = [
                self.cached_center[0] + (pos[0] - self.cached_center[0]) * tv,
                self.cached_center[1] + (pos[1] - self.cached_center[1]) * tv,
            ];
        }

        let norm = [pos[0] / sr[0], pos[1] / sr[1]];
        self.cached_pivot = [
            self.pivot[0] + (norm[0] - self.pivot[0]) * self.pivot_edge_v[0],
            self.pivot[1] + (norm[1] - self.pivot[1]) * self.pivot_edge_v[1],
        ];
        pos[0] += (0.5 - self.cached_pivot[0]) * size[0];
        pos[1] += (0.5 - self.cached_pivot[1]) * size[1];
        self.current_center = pos;

        // Convert Rhythm Doctor bottom-up Y center coordinates to OS top-down window rect.
        let w = size[0].round().max(1.0) as i32;
        let h = size[1].round().max(1.0) as i32;
        let cx = pos[0].round() as i32;
        let cy_top = (sr[1] - pos[1]).round() as i32;
        WindowRect {
            x: cx - w / 2,
            y: cy_top - h / 2,
            w: w as u32,
            h: h as u32,
        }
    }

    pub fn uses_overlay(&self) -> bool {
        self.frameless || self.lyric_overlay
    }

    // Evaluate after update, before native caption minimums. A collapse is
    // temporary: keep the chart visibility so a resize can reveal it again.
    pub fn is_expanded(&self) -> bool {
        self.visible && (0..2).all(|axis| {
            self.view_size[axis] > self.base_view_size[axis] * 0.01 + 1e-6
        })
    }

    pub fn should_present(&self) -> bool {
        self.is_expanded() && (0..2).all(|axis| {
            let size = self.view_size[axis];
            let center = self.current_center[axis];
            center + size * 0.5 > 0.0
                && center - size * 0.5 < self.screen_res[axis]
        })
    }

    pub fn update(&mut self, now: f64) -> WindowRect {
        self.update_internal(now)
    }
}

/// Exact port of `WindowChoreographer.GetWindowScaleForDancing()`.
pub fn window_scale_for_dancing(screen_w: f64, screen_h: f64) -> f64 {
    let sx = (screen_w / BASE_W * 0.5).floor() as i32;
    let sy = (screen_h / BASE_H * 0.5).floor() as i32;
    sx.min(sy).max(2) as f64
}

/// Exact port of `WindowDancer.Diagonal(float ang, Vector2 bounds)`.
pub fn diagonal(ang: f64, bounds: [f64; 2]) -> f64 {
    let a = ang.rem_euclid(PI);
    let b = bounds[1].atan2(bounds[0]);
    if (FRAC_PI_2 - a).abs() < (FRAC_PI_2 - b).abs() {
        (bounds[1] / ang.sin().abs().max(1e-6)).abs()
    } else {
        let s = (FRAC_PI_2 - ang).sin();
        (bounds[0] / if s.abs() < 1e-6 { 1e-6 } else { s }).abs()
    }
}

pub fn angle_to_vec(ang: f64) -> [f64; 2] {
    [ang.cos(), ang.sin()]
}

#[test]
fn travel_distance_is_symmetric() {
    let bounds = [1920.,1080.];
    assert!((diagonal(-FRAC_PI_2,bounds)-1080.).abs()<1e-6);
    for degree in 0..360 {
        let a=(degree as f64).to_radians();
        let distance=diagonal(a,bounds);
        assert!(distance<=bounds[0].hypot(bounds[1])+1e-6);
        assert!((distance-diagonal(a+PI,bounds)).abs()<1e-6);
    }
}


#[test]
fn anchored_resize_keeps_the_edge_after_the_last_frame() {
    use PivotAnchorType::*;
    for anchor in [LeftEdge, RightEdge, BottomEdge, TopEdge] {
        for duration in [0.0, 1.0] {
            let mut w = WindowDancer::new(1, 1920., 1080.);
            let edge = |r: WindowRect| match anchor {
                LeftEdge => r.x,
                RightEdge => r.x + r.w as i32,
                BottomEdge => r.y + r.h as i32,
                TopEdge => r.y,
                _ => unreachable!(),
            };
            let start = edge(w.update(0.));
            w.apply_resize(&WindowResizeEvent {
                window: 1, scale_x: Some(0.5), scale_y: Some(0.5), clamp_scale: true,
                zoom_mode: ZoomMode::None, pivot_mode: PivotMode::AnchorEdge,
                anchor_type: anchor, pivot_x: Option::None, pivot_y: Option::None,
                duration, ease: Ease::InOutCirc,
            }, 0., 1.);
            for frame in 0..=150 {
                let actual = edge(w.update(frame as f64 / 120.));
                assert!((actual - start).abs() <= 1, "{anchor:?} frame {frame}: {actual} vs {start}");
            }
        }
    }
}
