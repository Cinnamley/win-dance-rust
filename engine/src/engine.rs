use crate::chart::{
    split_floating_lines, Chart, DecorationDef, EventKind, FloatingTextEvent, FloatingTextMode,
    TextAnchor, TextFont, VfxPreset, VfxPresetEvent,
};
use crate::choreo::WindowDancer;
use crate::easing::{Ease, Tween};
use std::collections::HashMap;
use std::f64::consts::TAU;

pub const NUM_WINDOWS: usize = 8;
pub const NUM_ROOMS: usize = ON_TOP_ROOM + 1;
pub const ON_TOP_ROOM: usize = 4;

#[derive(Clone, Debug)]
pub struct FlashState {
    pub r: Tween,
    pub g: Tween,
    pub b: Tween,
    pub a: Tween,
}

impl Default for FlashState {
    fn default() -> Self {
        Self {
            r: Tween::new(1.0),
            g: Tween::new(1.0),
            b: Tween::new(1.0),
            a: Tween::new(0.0),
        }
    }
}

impl FlashState {
    pub fn rgba(&self, now: f64) -> [f32; 4] {
        [
            self.r.get(now).clamp(0.0, 1.0) as f32,
            self.g.get(now).clamp(0.0, 1.0) as f32,
            self.b.get(now).clamp(0.0, 1.0) as f32,
            self.a.get(now).clamp(0.0, 1.0) as f32,
        ]
    }

    pub fn trigger(
        &mut self,
        start_rgb: Option<[f32; 4]>,
        end_rgb: Option<[f32; 4]>,
        start_op: Option<f64>,
        end_op: Option<f64>,
        now: f64,
        dur: f64,
        ease: Ease,
    ) {
        let cur_a = self.a.get(now);
        let cur_rgb = [self.r.get(now), self.g.get(now), self.b.get(now)];
        let sr = start_rgb
            .map(|c| [c[0] as f64, c[1] as f64, c[2] as f64])
            .unwrap_or(cur_rgb);
        let er = end_rgb
            .map(|c| [c[0] as f64, c[1] as f64, c[2] as f64])
            .unwrap_or(cur_rgb);
        let sa = start_op
            .map(|v| (v / 100.0).clamp(0.0, 1.0))
            .unwrap_or(cur_a);
        let ea = end_op.map(|v| (v / 100.0).clamp(0.0, 1.0)).unwrap_or(cur_a);

        self.r.set_from_to(sr[0], er[0], now, dur, ease);
        self.g.set_from_to(sr[1], er[1], now, dur, ease);
        self.b.set_from_to(sr[2], er[2], now, dur, ease);
        self.a.set_from_to(sa, ea, now, dur, ease);
    }
}

#[derive(Clone, Debug)]
pub struct CameraState {
    pub x: Tween,     // 0..100 (default 50)
    pub y: Tween,     // 0..100 (default 50)
    pub zoom: Tween,  // fraction (default 1.0)
    pub angle: Tween, // radians (default 0.0)
}

impl Default for CameraState {
    fn default() -> Self {
        Self {
            x: Tween::new(50.0),
            y: Tween::new(50.0),
            zoom: Tween::new(1.0),
            angle: Tween::new(0.0),
        }
    }
}

#[derive(Clone, Debug)]
pub struct DecorationState {
    pub def: DecorationDef,
    pub shown_at: f64,
    pub x: Tween,
    pub y: Tween,
    pub sx: Tween,
    pub sy: Tween,
    pub angle: Tween, // degrees
    pub visible: bool,
}

impl DecorationState {
    pub fn new(def: DecorationDef) -> Self {
        let visible = def.visible;
        Self {
            def,
            shown_at: 0.0,
            x: Tween::new(50.0),
            y: Tween::new(50.0),
            sx: Tween::new(1.0),
            sy: Tween::new(1.0),
            angle: Tween::new(0.0),
            visible,
        }
    }
}

#[derive(Clone, Debug)]
pub struct ActiveFloatingText {
    pub id: i32,
    pub rooms: Vec<usize>,
    pub lines: Vec<Vec<String>>,
    pub total_steps: usize,
    pub current_step: usize,
    pub step_at: f64,
    pub font: TextFont,
    pub color: [f32; 4],
    pub outline_color: [f32; 4],
    pub pos: [f64; 2],
    pub size: f64,
    pub angle: f64,
    pub mode: FloatingTextMode,
    pub anchor: TextAnchor,
    pub fade_out_rate: f64,
    pub default_fade_dur: f64,
    pub active_fade_dur: f64,
    pub finished_at: Option<f64>,
    pub created_at: f64,
}

impl ActiveFloatingText {
    pub fn from_event(ev: &FloatingTextEvent, now: f64, crotchet: f64) -> Self {
        let lines = split_floating_lines(&ev.raw_text);
        let total_steps: usize = lines.iter().map(|l| l.len().max(1)).sum();
        Self {
            id: ev.id,
            rooms: ev.rooms.clone(),
            lines,
            total_steps: total_steps.max(1),
            current_step: 0,
            step_at: now,
            font: ev.font,
            color: ev.color,
            outline_color: ev.outline_color,
            pos: ev.pos,
            size: ev.size,
            angle: ev.angle,
            mode: ev.mode,
            anchor: ev.anchor,
            fade_out_rate: ev.fade_out_rate,
            default_fade_dur: ev.fade_out_duration * crotchet,
            active_fade_dur: ev.fade_out_duration * crotchet,
            finished_at: None,
            created_at: now,
        }
    }

    /// Only the current cue is visible. Preserve its explicit visual wraps.
    pub fn visible_lines(&self) -> Vec<String> {
        let mut step = self.current_step;
        for line in &self.lines {
            if step < line.len() {
                return line[..=step]
                    .concat()
                    .split('\n')
                    .map(str::to_owned)
                    .collect();
            }
            step -= line.len();
        }
        Vec::new()
    }

    pub fn advance(&mut self, now: f64, fade_out_dur_override: Option<f64>) {
        if self.current_step + 1 < self.total_steps {
            self.current_step += 1;
            self.step_at = now;
        } else if self.finished_at.is_none() {
            self.finished_at = Some(now);
            if fade_out_dur_override == Some(0.0) && self.mode != FloatingTextMode::Never {
                self.mode = FloatingTextMode::HideAbruptly;
            }
            if let Some(d) = fade_out_dur_override {
                self.active_fade_dur = d;
            }
        } else if let Some(d) = fade_out_dur_override {
            self.finished_at = Some(now);
            self.active_fade_dur = d;
        }
    }

    pub fn alpha(&self, now: f64) -> f32 {
        if let Some(done_t) = self.finished_at {
            let dt = (now - done_t).max(0.0);
            match self.mode {
                FloatingTextMode::Never => 1.0,
                FloatingTextMode::HideAbruptly => 0.0,
                FloatingTextMode::FadeOut => {
                    let dur = if self.active_fade_dur > 0.001 {
                        self.active_fade_dur
                    } else {
                        (10.0 / self.fade_out_rate.max(0.5)).clamp(0.12, 3.0)
                    };
                    (1.0 - (dt / dur) as f32).clamp(0.0, 1.0)
                }
            }
        } else {
            1.0
        }
    }
}

/// Complete VFX state for a single room.
#[derive(Clone, Debug)]
pub struct RoomVfx {
    pub aberration: Tween,
    pub mosaic: Tween,
    pub screen_waves: Tween,
    pub bw: Tween,
    pub noise: Tween,
    pub vignette: Tween,
    pub vignette_flicker: f64,
    pub blur: Tween,
    pub radial_blur: Tween,
    pub radial_blur_pos: [f64; 2],
    pub grain: Tween,
    pub contrast: Tween,
    pub saturation: Tween,
    pub hue_shift: Tween,
    pub invert: bool,
    pub flip_x: bool,
    pub flip_y: bool,
    pub jpeg: Tween,
    pub fisheye: Tween,
    pub wavy_rows: Tween,
    pub wavy_rows_speed: f64,
    pub heat_distortion: Tween,
    pub heat_pos: [f64; 2],
    pub bloom: Tween,
    pub bloom_threshold: f64,
    pub bloom_color: [f32; 4],
    pub blue_bloom: Tween,
    pub vhs: Tween,
    pub vhs_rewind: Tween,
    pub glitch_obstruction: Tween,
    pub glass_shatter: f64,
    pub glass_shatter_at: f64,
    pub hall_of_mirrors: f64,
    pub scroll_active: bool,
    pub scroll_speed: [f64; 2],
    pub scroll_offset: [f64; 2],
    pub rain: Tween,
    pub snow: Tween,
    pub blizzard: Tween,
    pub embers: Tween,
    pub embers_color: [f32; 4],
    pub diamonds: Tween,
    pub diamonds_color: [f32; 4],
    pub confetti: Tween,
    pub confetti_burst_at: f64,
    pub confetti_burst_active: bool,
    pub matrix: f64,
    pub eyes_small: Tween,
    pub eyes_color: [f32; 4],
    pub eyes_dir: [f64; 2],
    pub funk: f64,
    pub numbers_above_pulses: f64,
    pub bass_drop_on_hit: bool,
    pub bass_drop_at: f64,
    pub shake_on_hb: bool,
    pub shake_on_hit: bool,
    pub shake_at: f64,
    pub last_beat_trigger: i64,
}

impl Default for RoomVfx {
    fn default() -> Self {
        Self {
            aberration: Tween::new(0.0),
            mosaic: Tween::new(0.0),
            screen_waves: Tween::new(0.0),
            bw: Tween::new(0.0),
            noise: Tween::new(0.0),
            vignette: Tween::new(0.0),
            vignette_flicker: 0.0,
            blur: Tween::new(0.0),
            radial_blur: Tween::new(0.0),
            radial_blur_pos: [50.0, 50.0],
            grain: Tween::new(0.0),
            contrast: Tween::new(100.0),   // 100 = neutral (1.0x)
            saturation: Tween::new(100.0), // 100 = neutral (1.0x)
            hue_shift: Tween::new(0.0),
            invert: false,
            flip_x: false,
            flip_y: false,
            jpeg: Tween::new(0.0),
            fisheye: Tween::new(0.0),
            wavy_rows: Tween::new(0.0),
            wavy_rows_speed: 100.0,
            heat_distortion: Tween::new(0.0),
            heat_pos: [50.0, 50.0],
            bloom: Tween::new(0.0),
            bloom_threshold: 0.3,
            bloom_color: [1.0, 1.0, 1.0, 1.0],
            blue_bloom: Tween::new(0.0),
            vhs: Tween::new(0.0),
            vhs_rewind: Tween::new(0.0),
            glitch_obstruction: Tween::new(0.0),
            glass_shatter: 0.0,
            glass_shatter_at: -100.0,
            hall_of_mirrors: 0.0,
            scroll_active: false,
            scroll_speed: [0.0, 0.0],
            scroll_offset: [0.0, 0.0],
            rain: Tween::new(0.0),
            snow: Tween::new(0.0),
            blizzard: Tween::new(0.0),
            embers: Tween::new(0.0),
            embers_color: [1.0, 0.5, 0.1, 1.0],
            diamonds: Tween::new(0.0),
            diamonds_color: [1.0, 1.0, 1.0, 1.0],
            confetti: Tween::new(0.0),
            confetti_burst_at: -100.0,
            confetti_burst_active: false,
            matrix: 0.0,
            eyes_small: Tween::new(0.0),
            eyes_color: [1.0, 1.0, 1.0, 1.0],
            eyes_dir: [0.0, 0.0],
            funk: 0.0,
            numbers_above_pulses: 0.0,
            bass_drop_on_hit: false,
            bass_drop_at: -100.0,
            shake_on_hb: false,
            shake_on_hit: false,
            shake_at: -100.0,
            last_beat_trigger: -1,
        }
    }
}

impl RoomVfx {
    pub fn disable_all(&mut self, now: f64) {
        *self = Self {
            last_beat_trigger: self.last_beat_trigger,
            ..Self::default()
        };
        let _ = now;
    }

    pub fn apply(&mut self, ev: &VfxPresetEvent, now: f64, crotchet: f64) {
        let dur = ev.duration * crotchet;
        let val = if ev.enable {
            ev.intensity.clamp(-500.0, 500.0)
        } else {
            0.0
        };
        match ev.preset {
            VfxPreset::DisableAll => self.disable_all(now),
            VfxPreset::Aberration => self.aberration.set(val, now, dur, ev.ease),
            VfxPreset::Mosaic => self.mosaic.set(val, now, dur, ev.ease),
            VfxPreset::ScreenWaves => self.screen_waves.set(val, now, dur, ev.ease),
            VfxPreset::BlackAndWhite => {
                self.bw
                    .set(if ev.enable { 1.0 } else { 0.0 }, now, dur, ev.ease)
            }
            VfxPreset::Noise => {
                self.noise
                    .set(if ev.enable { 1.0 } else { 0.0 }, now, dur, ev.ease)
            }
            VfxPreset::Vignette => {
                self.vignette
                    .set(if ev.enable { 1.0 } else { 0.0 }, now, dur, ev.ease)
            }
            VfxPreset::VignetteFlicker => {
                self.vignette_flicker = if ev.enable { 1.0 } else { 0.0 };
                if ev.enable {
                    self.vignette.set(1.0, now, dur, ev.ease);
                }
            }
            VfxPreset::Blur => self.blur.set(val, now, dur, ev.ease),
            VfxPreset::RadialBlur => {
                self.radial_blur.set(val, now, dur, ev.ease);
                if ev.enable {
                    self.radial_blur_pos = ev.pos;
                }
            }
            VfxPreset::Grain => self.grain.set(val, now, dur, ev.ease),
            VfxPreset::Contrast => {
                self.contrast
                    .set(if ev.enable { val } else { 100.0 }, now, dur, ev.ease)
            }
            VfxPreset::Saturation => {
                self.saturation
                    .set(if ev.enable { val } else { 100.0 }, now, dur, ev.ease)
            }
            VfxPreset::HueShift => self.hue_shift.set(val, now, dur, ev.ease),
            VfxPreset::Jpeg => self.jpeg.set(val, now, dur, ev.ease),
            VfxPreset::Fisheye => self.fisheye.set(val, now, dur, ev.ease),
            VfxPreset::WavyRows => {
                self.wavy_rows.set(val, now, dur, ev.ease);
                if ev.enable {
                    self.wavy_rows_speed = ev.speed_perc;
                }
            }
            VfxPreset::HeatDistortion => {
                self.heat_distortion.set(val, now, dur, ev.ease);
                if ev.enable {
                    self.heat_pos = ev.pos;
                }
            }
            VfxPreset::Bloom => {
                self.bloom
                    .set(if ev.enable { val } else { 0.0 }, now, dur, ev.ease);
                if ev.enable {
                    self.bloom_threshold = ev.threshold;
                    self.bloom_color = ev.color;
                }
            }
            VfxPreset::BlueBloom => {
                self.blue_bloom
                    .set(if ev.enable { 1.0 } else { 0.0 }, now, dur, ev.ease)
            }
            VfxPreset::Vhs => self
                .vhs
                .set(if ev.enable { 1.0 } else { 0.0 }, now, dur, ev.ease),
            VfxPreset::VhsRewind => self.vhs_rewind.set(val, now, dur, ev.ease),
            VfxPreset::GlitchObstruction => {
                self.glitch_obstruction
                    .set(if ev.enable { 1.0 } else { 0.0 }, now, dur, ev.ease)
            }
            VfxPreset::GlassShatter => {
                if ev.enable {
                    self.glass_shatter = 1.0;
                    self.glass_shatter_at = now;
                } else {
                    self.glass_shatter = 0.0;
                }
            }
            VfxPreset::HallOfMirrors => self.hall_of_mirrors = if ev.enable { 1.0 } else { 0.0 },
            VfxPreset::CustomScreenScroll => {
                self.scroll_active = ev.enable;
                if ev.enable {
                    // Matches RDRoom.AddThemeFX: velocity = xySpeed * (-6.0 / 60.0)
                    self.scroll_speed = [ev.xy_speed[0] * -0.1, ev.xy_speed[1] * -0.1];
                } else {
                    self.scroll_speed = [0.0, 0.0];
                    self.scroll_offset = [0.0, 0.0];
                }
            }
            VfxPreset::Rain => self.rain.set(val, now, dur, ev.ease),
            VfxPreset::Snow => self
                .snow
                .set(if ev.enable { val } else { 0.0 }, now, dur, ev.ease),
            VfxPreset::Blizzard => self.blizzard.set(val, now, dur, ev.ease),
            VfxPreset::Embers => {
                self.embers.set(val, now, dur, ev.ease);
                if ev.enable {
                    self.embers_color = ev.color;
                }
            }
            VfxPreset::Diamonds => {
                self.diamonds.set(val, now, dur, ev.ease);
                if ev.enable {
                    self.diamonds_color = ev.color;
                }
            }
            VfxPreset::Confetti => {
                self.confetti
                    .set(if ev.enable { 1.0 } else { 0.0 }, now, dur, ev.ease)
            }
            VfxPreset::ConfettiBurst => {
                if ev.enable {
                    self.confetti_burst_active = true;
                    self.confetti_burst_at = now;
                }
            }
            VfxPreset::Matrix => self.matrix = if ev.enable { 1.0 } else { 0.0 },
            VfxPreset::EyesSmall => {
                self.eyes_small.set(val, now, dur, ev.ease);
                if ev.enable {
                    self.eyes_color = ev.color;
                    self.eyes_dir = ev.xy_speed;
                }
            }
            VfxPreset::Funk => self.funk = if ev.enable { 1.0 } else { 0.0 },
            VfxPreset::NumbersAbovePulses => {
                self.numbers_above_pulses = if ev.enable { 1.0 } else { 0.0 }
            }
            VfxPreset::BassDropOnHit => {
                self.bass_drop_on_hit = ev.enable;
                if ev.enable {
                    self.bass_drop_at = now;
                }
            }
            VfxPreset::ShakeOnHeartBeat => {
                self.shake_on_hb = ev.enable;
                if ev.enable {
                    self.shake_at = now;
                }
            }
            VfxPreset::ShakeOnHit => {
                self.shake_on_hit = ev.enable;
                if ev.enable {
                    self.shake_at = now;
                }
            }
        }
    }

    pub fn tick(&mut self, dt: f64, now: f64, crotchet: f64) {
        if self.scroll_active {
            self.scroll_offset[0] =
                (self.scroll_offset[0] + self.scroll_speed[0] * dt).rem_euclid(1.0);
            self.scroll_offset[1] =
                (self.scroll_offset[1] + self.scroll_speed[1] * dt).rem_euclid(1.0);
        }
        let beat_idx = (now / crotchet.max(0.01)).floor() as i64;
        if beat_idx > self.last_beat_trigger {
            self.last_beat_trigger = beat_idx;
            if self.bass_drop_on_hit && beat_idx % 2 == 0 {
                self.bass_drop_at = now;
            }
            if self.shake_on_hit && beat_idx % 2 == 0 {
                self.shake_at = now;
            }
            if self.shake_on_hb {
                self.shake_at = now;
            }
        }
    }

    pub fn deco_effect_active(&self, now: f64) -> bool {
        self.snow.get(now) > 0.01
            || self.blizzard.get(now) > 0.01
            || self.embers.get(now) > 0.01
            || self.diamonds.get(now) > 0.01
            || self.confetti.get(now) > 0.01
            || (self.confetti_burst_active && now - self.confetti_burst_at < 4.5)
            || self.matrix > 0.01
            || self.eyes_small.get(now) > 0.01
            || self.numbers_above_pulses > 0.01
    }

    pub fn generates_pixels(&self, now: f64) -> bool {
        self.deco_effect_active(now)
            || self.rain.get(now) > 0.5
            || self.noise.get(now) > 0.005
            || self.grain.get(now).abs() > 0.5
    }

    pub fn has_active_effect(&self, now: f64) -> bool {
        self.aberration.get(now).abs() > 0.01
            || self.mosaic.get(now).abs() > 0.01
            || self.screen_waves.get(now).abs() > 0.01
            || self.bw.get(now) > 0.01
            || self.noise.get(now) > 0.005
            || self.vignette.get(now) > 0.01
            || self.blur.get(now).abs() > 0.01
            || self.radial_blur.get(now).abs() > 0.01
            || self.grain.get(now).abs() > 0.01
            || (self.contrast.get(now) - 100.0).abs() > 0.01
            || (self.saturation.get(now) - 100.0).abs() > 0.01
            || self.hue_shift.get(now).abs() > 0.01
            || self.invert
            || self.flip_x
            || self.flip_y
            || self.jpeg.get(now).abs() > 0.01
            || self.fisheye.get(now).abs() > 0.01
            || self.wavy_rows.get(now).abs() > 0.01
            || self.heat_distortion.get(now).abs() > 0.01
            || self.bloom.get(now) > 0.01
            || self.blue_bloom.get(now) > 0.01
            || self.vhs.get(now) > 0.01
            || self.vhs_rewind.get(now).abs() > 0.01
            || self.glitch_obstruction.get(now) > 0.01
            || self.glass_shatter > 0.01
            || self.hall_of_mirrors > 0.01
            || self.scroll_active
            || self.rain.get(now) > 0.01
            || self.deco_effect_active(now)
            || self.funk > 0.01
            || self.bass_drop_on_hit
            || self.shake_on_hb
            || self.shake_on_hit
    }

    pub fn shake_offset(&self, now: f64) -> [f32; 2] {
        let age = (now - self.shake_at).max(0.0);
        if (!self.shake_on_hb && !self.shake_on_hit) || age > 0.28 {
            return [0.0, 0.0];
        }
        let decay = (1.0 - age / 0.28).powi(2) as f32;
        let phase = (now * 73.0) as f32;
        [
            (phase.sin() * 6.0) * decay,
            ((phase * 1.43).cos() * 4.0) * decay,
        ]
    }

    pub fn pack_uniforms(&self, now: f64, crotchet: f64) -> VfxUniforms {
        let beat = (now / crotchet.max(0.01)) as f32;
        let bass_age = (now - self.bass_drop_at) as f32;
        let bass_pulse = if self.bass_drop_on_hit && (0.0..0.45).contains(&bass_age) {
            1.0 - bass_age / 0.45
        } else {
            0.0
        };
        let shatter_age = (now - self.glass_shatter_at).max(0.0) as f32;
        let shatter_val = if self.glass_shatter > 0.5 && shatter_age < 6.0 {
            1.0 - (shatter_age / 6.0).powi(3)
        } else {
            0.0
        };
        let burst_age = (now - self.confetti_burst_at) as f32;
        let burst_t = if self.confetti_burst_active && (0.0..4.5).contains(&burst_age) {
            burst_age
        } else {
            -1.0
        };
        let vig_flicker = if self.vignette_flicker > 0.5 {
            0.55 + 0.45 * ((now * TAU * 4.0).sin() * 0.5 + 0.5) as f32
                + 0.2 * ((now * 37.0).sin() as f32)
        } else {
            1.0
        };
        let shake = self.shake_offset(now);
        let vig = (self.vignette.get(now) as f32) * vig_flicker.max(0.0);

        VfxUniforms {
            time_and_beat: [now as f32, beat, shake[0] / 352.0, shake[1] / 198.0],
            p0: [
                self.aberration.get(now) as f32,
                self.mosaic.get(now) as f32,
                self.screen_waves.get(now) as f32,
                self.bw.get(now) as f32,
            ],
            p1: [
                self.noise.get(now) as f32,
                vig,
                self.blur.get(now) as f32,
                self.radial_blur.get(now) as f32,
            ],
            p2: [
                (self.radial_blur_pos[0] / 100.0) as f32,
                (1.0 - self.radial_blur_pos[1] / 100.0) as f32,
                self.grain.get(now) as f32,
                (self.contrast.get(now) / 100.0) as f32,
            ],
            p3: [
                (self.saturation.get(now) / 100.0) as f32,
                self.hue_shift.get(now) as f32,
                if self.invert { 1.0 } else { 0.0 },
                if self.flip_x { 1.0 } else { 0.0 },
            ],
            p4: [
                if self.flip_y { 1.0 } else { 0.0 },
                self.jpeg.get(now) as f32,
                self.fisheye.get(now) as f32,
                self.wavy_rows.get(now) as f32,
            ],
            p5: [
                (self.wavy_rows_speed / 100.0) as f32,
                self.heat_distortion.get(now) as f32,
                (self.heat_pos[0] / 100.0) as f32,
                (1.0 - self.heat_pos[1] / 100.0) as f32,
            ],
            p6: [
                self.bloom.get(now) as f32,
                self.bloom_threshold as f32,
                self.blue_bloom.get(now) as f32,
                self.vhs.get(now) as f32,
            ],
            p7: [
                self.vhs_rewind.get(now) as f32,
                self.glitch_obstruction.get(now) as f32,
                shatter_val,
                shatter_age,
            ],
            p8: [
                self.hall_of_mirrors as f32,
                self.scroll_offset[0] as f32,
                self.scroll_offset[1] as f32,
                bass_pulse,
            ],
            p9: [
                self.rain.get(now) as f32,
                self.snow.get(now) as f32,
                self.blizzard.get(now) as f32,
                self.embers.get(now) as f32,
            ],
            p10: [
                self.diamonds.get(now) as f32,
                self.confetti.get(now) as f32,
                burst_t,
                self.matrix as f32,
            ],
            p11: [
                self.eyes_small.get(now) as f32,
                self.funk as f32,
                self.numbers_above_pulses as f32,
                if self.scroll_active { 1.0 } else { 0.0 },
            ],
            bloom_color: self.bloom_color,
            embers_color: self.embers_color,
            diamonds_color: self.diamonds_color,
            eyes_color: self.eyes_color,
            backdrop_fx: [0.0, self.eyes_dir[0] as f32, self.eyes_dir[1] as f32,
                if self.deco_effect_active(now) { 1.0 } else { 0.0 }],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct VfxUniforms {
    pub time_and_beat: [f32; 4],
    pub p0: [f32; 4],
    pub p1: [f32; 4],
    pub p2: [f32; 4],
    pub p3: [f32; 4],
    pub p4: [f32; 4],
    pub p5: [f32; 4],
    pub p6: [f32; 4],
    pub p7: [f32; 4],
    pub p8: [f32; 4],
    pub p9: [f32; 4],
    pub p10: [f32; 4],
    pub p11: [f32; 4],
    pub bloom_color: [f32; 4],
    pub embers_color: [f32; 4],
    pub diamonds_color: [f32; 4],
    pub eyes_color: [f32; 4],
    pub backdrop_fx: [f32; 4],
}

#[derive(Default, Clone, Debug)]
pub struct RoomState {
    pub camera: CameraState,
    pub bg_flash: FlashState,
    pub fg_flash: FlashState,
    pub vfx: RoomVfx,
}

#[derive(Clone, Debug)]
pub struct PendingRandomImage {
    pub rooms: Vec<usize>,
    pub pos: [f64; 2],
    pub scale: f64,
    pub start_sec: f64,
    pub end_sec: f64,
    pub fade_out_sec: f64,
    pub source: String,
}

pub struct GameEngine {
    pub chart: Chart,
    pub crotchet: f64,
    pub cursor: usize,
    pub now_sec: f64,
    pub windows: [WindowDancer; NUM_WINDOWS],
    pub z_order: Vec<usize>,
    pub backdrop: bool,
    pub reorder_dirty: bool,
    pub rooms: [RoomState; NUM_ROOMS],
    pub decorations: Vec<DecorationState>,
    pub dec_index: HashMap<String, usize>,
    pub texts: HashMap<i32, ActiveFloatingText>,
    pub text_order: Vec<i32>,
    pub pending_images: Vec<PendingRandomImage>,
    // Telemetry
    pub peak_windows: usize,
    pub total_vfx_applied: usize,
    pub total_moves: usize,
    pub total_effects: usize,
}

impl GameEngine {
    pub fn new(mut chart: Chart, screen_w: f64, screen_h: f64) -> Self {
        let crotchet = 60.0 / chart.bpm.max(1.0);
        // GPU bindings and engine states use the same stable index, including equal depths.
        chart
            .decorations
            .sort_by_key(|d| std::cmp::Reverse(d.depth));
        let decorations: Vec<DecorationState> = chart
            .decorations
            .iter()
            .cloned()
            .map(DecorationState::new)
            .collect();

        let dec_index: HashMap<String, usize> = decorations
            .iter()
            .enumerate()
            .map(|(i, d)| (d.def.id.clone(), i))
            .collect();

        let backdrop = chart.primary_backdrop;
        let title = chart.title.clone();
        Self {
            chart,
            crotchet,
            cursor: 0,
            now_sec: 0.0,
            windows: std::array::from_fn(|i| {
                let mut w = WindowDancer::new(i, screen_w, screen_h);
                w.default_title.clone_from(&title);
                w.title.clone_from(&title);
                if i == 0 && backdrop {
                    w.room_index = 1;
                    w.frameless = true;
                    w.transparent = true;
                    w.cam_scale = Tween::new((screen_w / w.base_view_size[0])
                        .min(screen_h / w.base_view_size[1]));
                }
                w
            }),
            z_order: (0..NUM_WINDOWS).collect(),
            backdrop,
            reorder_dirty: true,
            rooms: std::array::from_fn(|_| RoomState::default()),
            decorations,
            dec_index,
            texts: HashMap::new(),
            text_order: Vec::new(),
            pending_images: Vec::new(),
            peak_windows: 1,
            total_vfx_applied: 0,
            total_moves: 0,
            total_effects: 0,
        }
    }

    pub fn lite_layout(&mut self) {
        // Keep native styles separate from the chart's visibility, size and content.
        // OnTop is also used for title-bar choreography between lyric cues.
        let overlay_lyrics = self.room_texts(ON_TOP_ROOM)
            .any(|text| text.alpha(self.now_sec) > 0.004);
        for w in &mut self.windows {
            w.lyric_overlay = overlay_lyrics && w.room_index == ON_TOP_ROOM as i32;
        }
    }

    pub fn room_texts(&self, room: usize) -> impl Iterator<Item = &ActiveFloatingText> {
        self.text_order.iter()
            .filter_map(|id| self.texts.get(id))
            .filter(move |text| text.rooms.contains(&room))
    }

    pub fn ordered_windows(&self) -> Vec<usize> {
        let mut list = Vec::with_capacity(NUM_WINDOWS);
        for id in self.z_order.iter().copied().chain(0..NUM_WINDOWS) {
            if id < NUM_WINDOWS && !(self.backdrop && id == 0) && !list.contains(&id) {
                list.push(id);
            }
        }
        if self.backdrop {
            list.push(0);
        }
        list
    }

    pub fn update(&mut self, now_sec: f64) {
        let prev = self.now_sec;
        let dt = (now_sec - prev).clamp(0.0, 0.2);
        self.now_sec = now_sec;

        while self.cursor < self.chart.events.len()
            && self.chart.events[self.cursor].time_sec <= now_sec
        {
            let ev = self.chart.events[self.cursor].clone();
            self.cursor += 1;
            self.dispatch(ev.kind, ev.time_sec);
        }

        for room in &mut self.rooms {
            room.vfx.tick(dt, now_sec, self.crotchet);
        }

        let vis = self.windows.iter().filter(|w| w.visible).count();
        if vis > self.peak_windows {
            self.peak_windows = vis;
        }

        // Prune fully faded texts so active text lists stay tiny.
        self.text_order.retain(|id| {
            let keep = self.texts.get(id).is_some_and(|t| {
                t.finished_at.is_none()
                    || t.mode == FloatingTextMode::Never
                    || t.alpha(now_sec) > 0.004
            });
            if !keep {
                self.texts.remove(id);
            }
            keep
        });
    }

    fn dispatch(&mut self, kind: EventKind, ev_time: f64) {
        let c = self.crotchet;
        match kind {
            EventKind::PlaySong { bpm, .. } => {
                if bpm > 0.0 {
                    self.crotchet = 60.0 / bpm;
                }
            }
            EventKind::NewWindowDance(ev) => {
                self.total_moves += 1;
                self.windows[ev.window].apply_dance(&ev, ev_time, c);
            }
            EventKind::WindowResize(ev) => {
                if ev.window == 0 && (ev.scale_x.is_some() || ev.scale_y.is_some()) {
                    let full = ev.scale_x == Some(2.75) && ev.scale_y == Some(2.75);
                    self.reorder_dirty |= full != self.backdrop;
                    self.backdrop = full;
                }
                self.windows[ev.window].apply_resize(&ev, ev_time, c);
            }
            EventKind::SetWindowContent(ev) => {
                self.windows[ev.window].apply_content(&ev, ev_time, c);
            }
            EventKind::HideWindow(ev) => {
                // Close static intro notices at the first main-window cut.
                if self.chart.primary_backdrop && ev.window == 0 && !ev.show {
                    for txt in self.texts.values_mut() {
                        if txt.mode == FloatingTextMode::HideAbruptly
                            && txt.total_steps == 1
                            && txt.rooms.contains(&(self.windows[0].room_index as usize))
                        {
                            txt.finished_at = Some(ev_time);
                        }
                    }
                }
                self.windows[ev.window].apply_hide(&ev);
                self.reorder_dirty = true;
            }
            EventKind::ReorderWindows(ord) => {
                self.z_order = ord;
                self.reorder_dirty = true;
            }
            EventKind::RenameWindow(ev) => {
                self.windows[ev.window].apply_rename(&ev);
            }
            EventKind::MoveCamera(ev) => {
                self.total_effects += 1;
                let dur = ev.duration * c;
                for r in ev.rooms {
                    if let Some(room) = self.rooms.get_mut(r) {
                        if let Some(px) = ev.pos_x {
                            room.camera.x.set(px, ev_time, dur, ev.ease);
                        }
                        if let Some(py) = ev.pos_y {
                            room.camera.y.set(py, ev_time, dur, ev.ease);
                        }
                        if let Some(z) = ev.zoom {
                            room.camera
                                .zoom
                                .set((z / 100.0).max(0.01), ev_time, dur, ev.ease);
                        }
                        if let Some(ang) = ev.angle {
                            room.camera
                                .angle
                                .set(ang.to_radians(), ev_time, dur, ev.ease);
                        }
                    }
                }
            }
            EventKind::FlipScreen {
                rooms,
                flip_x,
                flip_y,
            } => {
                self.total_effects += 1;
                for r in rooms {
                    if let Some(room) = self.rooms.get_mut(r) {
                        if let Some(fx) = flip_x {
                            room.vfx.flip_x = fx;
                        }
                        if let Some(fy) = flip_y {
                            room.vfx.flip_y = fy;
                        }
                    }
                }
            }
            EventKind::InvertColors { rooms, enable } => {
                self.total_effects += 1;
                for r in rooms {
                    if let Some(room) = self.rooms.get_mut(r) {
                        room.vfx.invert = enable;
                    }
                }
            }
            EventKind::CustomFlash(ev) => {
                let dur = ev.duration * c;
                for r in ev.rooms {
                    if r == ON_TOP_ROOM && ev.background {
                        continue; // Matches RD LevelEvent_CustomFlash
                    }
                    if let Some(room) = self.rooms.get_mut(r) {
                        let flash = if ev.background {
                            &mut room.bg_flash
                        } else {
                            &mut room.fg_flash
                        };
                        flash.trigger(
                            ev.start_color,
                            ev.end_color,
                            ev.start_opacity,
                            ev.end_opacity,
                            ev_time,
                            dur,
                            ev.ease,
                        );
                    }
                }
            }
            EventKind::FloatingText(ev) => {
                let id = ev.id;
                let entry = ActiveFloatingText::from_event(&ev, ev_time, c);
                if !self.texts.contains_key(&id) {
                    self.text_order.push(id);
                }
                self.texts.insert(id, entry);
            }
            EventKind::AdvanceText {
                id,
                fade_out_duration,
            } => {
                if let Some(txt) = self.texts.get_mut(&id) {
                    txt.advance(ev_time, fade_out_duration.map(|d| d * c));
                }
            }
            EventKind::MoveDecoration(ev) => {
                if let Some(&idx) = self.dec_index.get(&ev.target) {
                    let dec = &mut self.decorations[idx];
                    let dur = ev.duration * c;
                    if let Some(px) = ev.pos_x {
                        dec.x.set(px, ev_time, dur, ev.ease);
                    }
                    if let Some(py) = ev.pos_y {
                        dec.y.set(py, ev_time, dur, ev.ease);
                    }
                    if let Some(sx) = ev.scale_x {
                        dec.sx.set(sx, ev_time, dur, ev.ease);
                    }
                    if let Some(sy) = ev.scale_y {
                        dec.sy.set(sy, ev_time, dur, ev.ease);
                    }
                    if let Some(ang) = ev.angle {
                        dec.angle.set(ang, ev_time, dur, ev.ease);
                    }
                }
            }
            EventKind::SetVisible { target, visible } => {
                if let Some(&idx) = self.dec_index.get(&target) {
                    let dec = &mut self.decorations[idx];
                    if visible && !dec.visible { dec.shown_at = ev_time; }
                    dec.visible = visible;
                }
            }
            EventKind::SetVfxPreset(ev) => {
                self.total_vfx_applied += 1;
                for &r in &ev.rooms {
                    if let Some(room) = self.rooms.get_mut(r) {
                        room.vfx.apply(&ev, ev_time, c);
                    }
                }
            }
            EventKind::RandomImage {
                rooms,
                pos,
                scale,
                duration,
                fade_out_duration,
                source,
            } => {
                self.pending_images.push(PendingRandomImage {
                    rooms,
                    pos,
                    scale,
                    start_sec: ev_time,
                    end_sec: ev_time + (duration * c).max(0.1),
                    fade_out_sec: (fade_out_duration * c).max(0.05),
                    source,
                });
            }
        }
    }
}

