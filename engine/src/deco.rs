//! Layout in room pixels. Time is measured from the most recent show cue,
//! so pausing, skipping frames or toggling D does not change the animation.
use crate::chart::AssetClass;
use crate::engine::DecorationState;

pub struct Frame {
    pub rect: [f32; 4],
    pub angle: f32,
    pub repeat: [f32; 2],
    pub scroll: [f32; 2],
    pub color: [f32; 4],
}

pub fn frame(d: &DecorationState, size: [f32; 2], now: f64, beat_sec: f64) -> Option<Frame> {
    use AssetClass::*;
    if !d.visible { return None; }
    let age = ((now - d.shown_at) / beat_sec).max(0.0) as f32;
    let pulse = 0.5 + 0.5 * (age * std::f32::consts::TAU).cos();
    let sx = d.sx.get(now) as f32;
    let sy = d.sy.get(now) as f32;
    let mut w = size[0] * sx;
    let mut h = size[1] * sy;
    if w.abs() < 0.01 || h.abs() < 0.01 { return None; }
    let mut angle = (d.angle.get(now) as f32).to_radians();
    let mut repeat = [1.0, 1.0];
    let mut scroll = [0.0, 0.0];
    let opacity = match d.def.asset_class {
        Ball => 1.0,
        Spark => 0.96,
        Grid => {
            // Scale describes coverage. Keep the tile pitch in room pixels.
            repeat = [w.abs() / size[0], h.abs() / size[1]];
            0.16 + 0.05 * pulse
        }
        Ribbon => {
            // The PNG is one strand, not a 64px-wide panel. Cover the
            // projected room along both local axes, even after a quarter turn.
            let (s, c) = angle.sin_cos();
            let span = 352.0 * c.abs() + 198.0 * s.abs();
            let cross = (198.0 * c.abs() + 352.0 * s.abs()).min(h.abs());
            w = sx.signum() * span;
            h = sy.signum() * cross;
            // Use scale as the intended coverage, with more breathing room
            // between strands. Center the UVs so rotation keeps the pivot.
            repeat = [span / (size[0] * sx.abs() * 1.5), cross / (size[1] * 2.0)];
            scroll = [0.5 - repeat[0] * 0.5 + age / 16.0, 0.5 - repeat[1] * 0.5];
            0.16
        }
        Border => {
            // Keep both edges inside the room as the chart zooms and rotates.
            let vertical = angle.sin().abs() > 0.7;
            h = if vertical { 352.0 } else { 198.0 } * sy.signum();
            w = size[0] * h.abs() / size[1] * sx.signum();
            repeat[0] = 2.0 / sx.abs().clamp(1.0, 6.0);
            scroll[0] = (1.0 - repeat[0]) * 0.5 + age / 48.0;
            0.54
        }
        Wipe => {
            // The two offset masks form a thin leading edge and a softer fill.
            if d.def.depth == -30 { 0.42 }
            else { 0.26 }
        }
        CloudNear | CloudFar => {
            let near = d.def.asset_class == CloudNear;
            // Mirror a second copy for seamless horizontal parallax.
            scroll[0] = age / if near { 48.0 } else { 96.0 };
            if near { 0.46 } else { 0.34 }
        }
        Halo | Grain | Haze => {
            let halo = d.def.asset_class == Halo;
            // Respect the chart diameter, including its intentional crop.
            let diameter = w.abs().min(h.abs());
            w = sx.signum() * diameter;
            h = sy.signum() * diameter;
            if halo {
                angle += age * 0.080;
                0.55 + pulse * 0.22
            } else {
                angle -= age * 0.035;
                if d.def.asset_class == Grain { 0.62 } else { 0.35 }
            }
        }
    };
    // The chart chooses hue and alpha. Animation only controls opacity.
    let [r, g, b, a] = d.def.tint.unwrap_or([1.0; 4]);
    let color = [r, g, b, a * opacity];
    let x = d.x.get(now) as f32 * 3.52;
    let y = (100.0 - d.y.get(now) as f32) * 1.98;
    let (s, c) = angle.sin_cos();
    if (x - 176.0).abs() > 176.0 + ((w*c).abs() + (h*s).abs()) * 0.5
        || (y - 99.0).abs() > 99.0 + ((w*s).abs() + (h*c).abs()) * 0.5 {
        return None;
    }
    Some(Frame { rect: [x, y, w, h], angle, repeat, scroll, color })
}
