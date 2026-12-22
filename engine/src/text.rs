use crate::chart::{parse_rich_spans, TextFont};
use crate::engine::ActiveFloatingText;
use ab_glyph::{Font, FontArc, PxScale, ScaleFont};
use std::fs;

/// Native room text overlay dimensions (2x of 352x198 = 704x396 for crisp legible text + outlines).
pub const TEXT_W: u32 = 704;
pub const TEXT_H: u32 = 396;
const TEXT_SCALE: f32 = 2.0; // relative to 352x198

pub struct TextRasterizer {
    font_default: Option<FontArc>,
    font_flash: Option<FontArc>,
    pub buffer: Vec<u8>, // RGBA8, TEXT_W * TEXT_H * 4
}

impl TextRasterizer {
    pub fn new() -> Self {
        let load = |candidates: &[&str]| -> Option<FontArc> {
            for path in candidates {
                if let Ok(bytes) = fs::read(path) {
                    if let Ok(f) = FontArc::try_from_vec(bytes) {
                        return Some(f);
                    }
                }
            }
            None
        };
        let font_default = load(&[
            r"C:\Windows\Fonts\segoeuib.ttf",
            r"C:\Windows\Fonts\segoeui.ttf",
            r"C:\Windows\Fonts\arialbd.ttf",
            r"C:\Windows\Fonts\arial.ttf",
        ]);
        let font_flash = load(&[
            r"C:\Windows\Fonts\impact.ttf",
            r"C:\Windows\Fonts\arialbd.ttf",
            r"C:\Windows\Fonts\segoeuib.ttf",
        ]);
        Self {
            font_default,
            font_flash,
            buffer: vec![0u8; (TEXT_W * TEXT_H * 4) as usize],
        }
    }

    pub fn native_mask(&mut self, caption: &str, wide: bool) -> bool {
        self.clear();
        let Some(font) = self.font_flash.as_ref().or(self.font_default.as_ref()) else { return false };
        let unit = font.as_scaled(PxScale::from(1.0));
        let lines: Vec<_> = caption.lines().collect();
        let widths: Vec<f32> = lines.iter().map(|l|
            l.chars().map(|c| unit.h_advance(font.glyph_id(c))).sum()
        ).collect();
        let width = widths.iter().copied().fold(1.0f32, f32::max);
        let height = if wide { 242.0 } else { 310.0 };
        let px = (570.0 / width).min(height / lines.len() as f32).min(116.0);
        let scaled = font.as_scaled(PxScale::from(px));
        let top = (TEXT_H as f32 - lines.len() as f32 * px) * 0.5;
        for (i, line) in lines.iter().enumerate() {
            let mut x = (TEXT_W as f32 - widths[i] * px) * 0.5;
            let y = top + i as f32 * px + scaled.ascent();
            for c in line.chars() {
                let id = font.glyph_id(c);
                let glyph = id.with_scale_and_position(PxScale::from(px), ab_glyph::point(x,y));
                if let Some(shape) = font.outline_glyph(glyph) {
                    let b = shape.px_bounds().min;
                    shape.draw(|u,v,a| blend_pixel(&mut self.buffer,b.x as i32+u as i32,b.y as i32+v as i32,[1.;4],a));
                }
                x += scaled.h_advance(id);
            }
        }
        self.buffer.chunks_exact(4).any(|rgba| rgba[3] != 0)
    }

    pub fn clear(&mut self) {
        self.buffer.fill(0);
    }

    // Use chart anchors for split windows, but emit a single Jizura mask.
    // Red marks the current syllable, alpha carries antialiasing and fades.
    pub fn lyric_mask<'a>(&mut self, texts: impl Iterator<Item=&'a ActiveFloatingText>, now: f64) -> usize {
        self.clear();
        let mut seen: Vec<(String, [f64;2])> = Vec::new();
        for t in texts {
            let alpha = t.alpha(now);
            if alpha <= 0.004 { continue; }
            let lines = t.visible_lines();
            let key = lines.join(" ").split_whitespace().collect::<Vec<_>>().join(" ");
            if key.is_empty() || seen.iter().any(|(s, pos)| *s == key &&
                (t.pos[0]-pos[0]).abs() <= 1.5 && (t.pos[1]-pos[1]).abs() <= 1.5) { continue; }
            let font = if t.size >= 30. { self.font_flash.as_ref().or(self.font_default.as_ref()) }
                else { self.font_default.as_ref() };
            let Some(font) = font else { continue };
            let mut mask = t.clone();
            mask.color = [0.,0.,0.,1.];
            mask.outline_color = [0.;4];
            let tail = t.lines.iter().flatten().nth(t.current_step)
                .map(|s| s.chars().filter(|c| *c != '\n').count()).unwrap_or(0);
            let total: usize = lines.iter().map(|s| s.chars().count()).sum();
            Self::render_item(&mut self.buffer,font,&mask,&lines,alpha,Some(total.saturating_sub(tail)));
            seen.push((key,t.pos));
        }
        seen.len()
    }

    pub fn draw_room_texts<'a>(
        &mut self,
        texts: impl Iterator<Item = &'a ActiveFloatingText>,
        now: f64,
    ) -> bool {
        self.clear();
        let mut drew = false;
        for txt in texts {
            let alpha = txt.alpha(now);
            if alpha <= 0.004 {
                continue;
            }
            let lines = txt.visible_lines();
            if lines.iter().all(|l| l.is_empty()) {
                continue;
            }
            drew = true;
            let font = match txt.font {
                TextFont::Flash => self.font_flash.as_ref().or(self.font_default.as_ref()),
                TextFont::Default => self.font_default.as_ref(),
            };
            let Some(font) = font else {
                continue;
            };
            Self::render_item(&mut self.buffer, font, txt, &lines, alpha, None);
        }
        drew
    }

    fn render_item(
        buffer: &mut [u8],
        font: &FontArc,
        txt: &ActiveFloatingText,
        lines: &[String],
        alpha: f32,
        highlight: Option<usize>,
    ) {
        // Rhythm Doctor text sizes on 352x198: Default=8 (~10px on 704x396), Flash=32/55.
        let px = (txt.size as f32 * 0.62 * TEXT_SCALE).clamp(10.0, 128.0);
        let scale = PxScale::from(px);
        let scaled = font.as_scaled(scale);
        let line_h = (scaled.height() * 1.12).max(px * 1.05);

        let mut base_color = txt.color;
        base_color[3] *= alpha;
        let mut outline_color = txt.outline_color;
        outline_color[3] *= alpha;
        let draw_outline = outline_color[3] > 0.02;

        // Parse spans and measure each line.
        let parsed: Vec<(Vec<(String, [f32; 4])>, f32)> = lines
            .iter()
            .map(|line| {
                let spans = parse_rich_spans(line, base_color);
                let mut width = 0.0f32;
                let mut parts = Vec::with_capacity(spans.len());
                for sp in spans {
                    let c = sp.color.unwrap_or(base_color);
                    let mut prev = None;
                    for ch in sp.text.chars() {
                        let gid = font.glyph_id(ch);
                        if let Some(p) = prev {
                            width += scaled.kern(p, gid);
                        }
                        width += scaled.h_advance(gid);
                        prev = Some(gid);
                    }
                    parts.push((sp.text, c));
                }
                (parts, width)
            })
            .collect();

        let (ha, va) = txt.anchor.factors();
        let total_h = line_h * lines.len() as f32;
        let anchor_x = (txt.pos[0] as f32 / 100.0) * TEXT_W as f32;
        let anchor_y = (1.0 - txt.pos[1] as f32 / 100.0) * TEXT_H as f32;
        let top_y = anchor_y - total_h * va;

        // Draw outline pass then fill pass.
        let outline_offsets: &[(i32, i32)] = &[
            (-2, 0), (2, 0), (0, -2), (0, 2),
            (-1, -1), (1, -1), (-1, 1), (1, 1),
        ];

        for pass in 0..2 {
            if pass == 0 && !draw_outline {
                continue;
            }
            let mut index = 0;
            for (li, (parts, lw)) in parsed.iter().enumerate() {
                let mut pen_x = anchor_x - lw * ha;
                let baseline_y = top_y + li as f32 * line_h + scaled.ascent();
                let mut prev = None;
                for (text, color) in parts {
                    for ch in text.chars() {
                        let col = if let Some(first) = highlight {
                            [if index >= first { 1. } else { 0. }, 0., 0., alpha]
                        } else if pass == 0 { outline_color } else { *color };
                        index += 1;
                        let gid = font.glyph_id(ch);
                        if let Some(p) = prev {
                            pen_x += scaled.kern(p, gid);
                        }
                        let glyph = gid.with_scale_and_position(
                            scale,
                            ab_glyph::point(pen_x, baseline_y),
                        );
                        if let Some(outlined) = font.outline_glyph(glyph) {
                            let bounds = outlined.px_bounds();
                            let min_x = bounds.min.x as i32;
                            let min_y = bounds.min.y as i32;
                            if pass == 0 {
                                outlined.draw(|gx, gy, cov| {
                                    if cov > 0.25 {
                                        for &(ox, oy) in outline_offsets {
                                            blend_pixel(
                                                buffer,
                                                min_x + gx as i32 + ox,
                                                min_y + gy as i32 + oy,
                                                col,
                                                cov.min(1.0),
                                            );
                                        }
                                    }
                                });
                            } else {
                                outlined.draw(|gx, gy, cov| {
                                    blend_pixel(
                                        buffer,
                                        min_x + gx as i32,
                                        min_y + gy as i32,
                                        col,
                                        cov,
                                    );
                                });
                            }
                        }
                        pen_x += scaled.h_advance(gid);
                        prev = Some(gid);
                    }
                }
            }
        }
    }
}

#[inline]
fn blend_pixel(buf: &mut [u8], x: i32, y: i32, col: [f32; 4], cov: f32) {
    if x < 0 || y < 0 || x >= TEXT_W as i32 || y >= TEXT_H as i32 {
        return;
    }
    let sa = (col[3] * cov).clamp(0.0, 1.0);
    if sa <= 0.001 {
        return;
    }
    let i = ((y as u32 * TEXT_W + x as u32) * 4) as usize;
    let dr = buf[i] as f32 / 255.0;
    let dg = buf[i + 1] as f32 / 255.0;
    let db = buf[i + 2] as f32 / 255.0;
    let da = buf[i + 3] as f32 / 255.0;
    let out_a = sa + da * (1.0 - sa);
    if out_a <= 0.0001 {
        return;
    }
    let inv = 1.0 - sa;
    let or = (col[0] * sa + dr * da * inv) / out_a;
    let og = (col[1] * sa + dg * da * inv) / out_a;
    let ob = (col[2] * sa + db * da * inv) / out_a;
    buf[i] = (or.clamp(0.0, 1.0) * 255.0) as u8;
    buf[i + 1] = (og.clamp(0.0, 1.0) * 255.0) as u8;
    buf[i + 2] = (ob.clamp(0.0, 1.0) * 255.0) as u8;
    buf[i + 3] = (out_a.clamp(0.0, 1.0) * 255.0) as u8;
}
