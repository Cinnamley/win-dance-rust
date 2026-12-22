//! User Pictures & map asset loader for `RandomImage` cues.
//! Pure-Rust offline-safe decoding: PNG and JPEG (via `image` crate) and uncompressed 24/32-bit BMP.

use std::path::{Path, PathBuf};

#[derive(Clone)]
pub struct LoadedImage {
    pub path: PathBuf,
    pub w: u32,
    pub h: u32,
    /// Straight RGBA8 pixels.
    pub rgba: Vec<u8>,
}

use std::sync::mpsc::{self, Receiver, TryRecvError};

pub struct AssetLibrary {
    // Map assets stay addressable by filename. Personal photos are streamed.
    pub entries: Vec<LoadedImage>,
    stream: Option<Receiver<LoadedImage>>,
    current: Option<LoadedImage>,
    candidates: usize,
    seed: u64,
}

fn random(seed: &mut u64) -> usize {
    let mut x = *seed;
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    *seed = x.wrapping_mul(0x2545_F491_4F6C_DD1D);
    *seed as usize
}

fn shuffle<T>(items: &mut [T], seed: &mut u64) {
    for i in (1..items.len()).rev() {
        items.swap(i, random(seed) % (i + 1));
    }
}

// Sample both the full frame and the center strip visible in short dance windows.
fn suitable(img: &LoadedImage) -> bool {
    let (w, h) = (img.w as usize, img.h as usize);
    if w.min(h) < 96 { return false; }
    let mut light = 0u64;
    let mut visible = 0;
    for j in 0..16 {
        for i in 0..16 {
            let x = (2 * i + 1) * w / 32;
            let y = if j < 8 { (2 * j + 1) * h / 16 } else { (2 * j + 9) * h / 64 };
            let k = (y * w + x) * 4;
            let px = &img.rgba[k..k + 4];
            let luma = (54 * px[0] as u64 + 183 * px[1] as u64 + 19 * px[2] as u64) / 256;
            light += luma * px[3] as u64 / 255;
            visible += (px[3] >= 128) as u32;
        }
    }
    visible >= 150 && light >= 45 * 256
}

fn photo_stream(mut paths: Vec<PathBuf>, mut seed: u64) -> Receiver<LoadedImage> {
    let (tx, rx) = mpsc::sync_channel(12);
    std::thread::spawn(move || {
        let mut previous = None;
        while !paths.is_empty() {
            shuffle(&mut paths, &mut seed);
            if paths.len() > 1 && previous.as_ref() == paths.first() { paths.swap(0, 1); }
            let mut good = Vec::new();
            let mut fallback = Vec::new();
            for path in paths {
                let Some(img) = load_image_scaled(&path, 768) else { continue };
                if !suitable(&img) {
                    fallback.push(path);
                    continue;
                }
                if tx.send(img).is_err() { return; }
                previous = Some(path.clone());
                good.push(path);
            }
            // Keep small libraries usable even when they contain only dark art.
            if good.len() < 7 {
                for path in fallback {
                    let Some(img) = load_image_scaled(&path, 768) else { continue };
                    if tx.send(img).is_err() { return; }
                    previous = Some(path.clone());
                    good.push(path);
                }
            }
            paths = good;
        }
    });
    rx
}

impl AssetLibrary {
    pub fn empty() -> Self {
        Self { entries: Vec::new(), stream: None, current: None, candidates: 0,
               seed: 0x9E37_79B9_7F4A_7C15 }
    }

    pub fn scan(map_dir: Option<&Path>, include_user_pictures: bool) -> Self {
        let mut lib = Self::empty();
        lib.seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64).unwrap_or(lib.seed).max(1);
        if let Some(dir) = map_dir {
            let mut paths = Vec::new();
            collect_images(&dir.join("assets"), &mut paths);
            paths.sort();
            lib.entries = paths.iter().filter_map(|p| load_image_scaled(p, 768)).take(24).collect();
        }
        if include_user_pictures {
            if let Some(pic) = user_pictures_dir() {
                let mut paths = Vec::new();
                collect_images(&pic, &mut paths);
                lib.candidates = paths.len();
                if !paths.is_empty() { lib.stream = Some(photo_stream(paths, lib.seed)); }
            }
        }
        lib
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty() && self.stream.is_none()
    }

    pub fn len(&self) -> usize {
        self.entries.len() + self.candidates
    }

    pub fn pick_different(&mut self, hint: Option<&str>, previous: Option<&Path>) -> Option<&LoadedImage> {
        if let Some(h) = hint.filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("pictures")) {
            if let Some(idx) = self.entries.iter().position(|img| {
                img.path.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.eq_ignore_ascii_case(h))
            }) {
                return Some(&self.entries[idx]);
            }
            // Never replace a disabled or missing map asset with a personal photo.
            return None;
        }
        if let Some(rx) = &self.stream {
            match rx.try_recv() {
                Ok(img) => {
                    self.current = Some(img);
                    return self.current.as_ref();
                }
                Err(TryRecvError::Empty) => return None,
                Err(TryRecvError::Disconnected) => self.stream = None,
            }
        }
        if self.entries.is_empty() { return None; }
        let idx = random(&mut self.seed) % self.entries.len();
        let idx = if Some(self.entries[idx].path.as_path()) == previous {
            (idx + 1) % self.entries.len()
        } else { idx };
        Some(&self.entries[idx])
    }
}

pub fn user_pictures_dir() -> Option<PathBuf> {
    if let Ok(up) = std::env::var("USERPROFILE") {
        let p = PathBuf::from(up).join("Pictures");
        if p.is_dir() {
            return Some(p);
        }
    }
    None
}

fn collect_images(dir: &Path, out: &mut Vec<PathBuf>) {
    use std::os::windows::fs::MetadataExt;
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        let Ok(meta) = entry.metadata() else { continue };
        // Do not follow junctions/symlinks out of Pictures.
        if meta.file_attributes() & 0x400 != 0 { continue; }
        let p = entry.path();
        if meta.is_dir() {
            collect_images(&p, out);
        } else if meta.is_file() && p.extension().and_then(|e| e.to_str()).is_some_and(|e|
            ["png", "jpg", "jpeg", "bmp"].iter().any(|ext| e.eq_ignore_ascii_case(ext))) {
            out.push(p);
        }
    }
}

fn load_image_scaled(path: &Path, max_dim: u32) -> Option<LoadedImage> {
    let bytes = std::fs::read(path).ok()?;
    let (mut w, mut h, mut rgba) = match path.extension().and_then(|e| e.to_str()) {
        Some(ext) if ext.eq_ignore_ascii_case("bmp") => decode_bmp(&bytes)?,
        _ => {
            let img = image::load_from_memory(&bytes).ok()?.to_rgba8();
            (img.width(), img.height(), img.into_raw())
        }
    };
    if w == 0 || h == 0 {
        return None;
    }
    let longest = w.max(h);
    if longest > max_dim {
        let scale = max_dim as f32 / longest as f32;
        let nw = ((w as f32 * scale).round() as u32).max(1);
        let nh = ((h as f32 * scale).round() as u32).max(1);
        let mut out = vec![0u8; (nw * nh * 4) as usize];
        for y in 0..nh {
            let sy = ((y as u64 * h as u64) / nh as u64) as usize;
            for x in 0..nw {
                let sx = ((x as u64 * w as u64) / nw as u64) as usize;
                let si = (sy * w as usize + sx) * 4;
                let di = (y as usize * nw as usize + x as usize) * 4;
                out[di..di + 4].copy_from_slice(&rgba[si..si + 4]);
            }
        }
        w = nw;
        h = nh;
        rgba = out;
    }
    Some(LoadedImage {
        path: path.to_path_buf(),
        w,
        h,
        rgba,
    })
}

/// Minimal uncompressed 24/32-bit BMP decoder (offline-safe, zero extra crates).
fn decode_bmp(data: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    if data.len() < 54 || &data[0..2] != b"BM" {
        return None;
    }
    let offset = u32::from_le_bytes(data[10..14].try_into().ok()?) as usize;
    let w_i = i32::from_le_bytes(data[18..22].try_into().ok()?);
    let h_i = i32::from_le_bytes(data[22..26].try_into().ok()?);
    let bpp = u16::from_le_bytes(data[28..30].try_into().ok()?);
    let comp = u32::from_le_bytes(data[30..34].try_into().ok()?);
    if comp != 0 || w_i <= 0 || h_i == 0 || (bpp != 24 && bpp != 32) {
        return None;
    }
    let w = w_i as u32;
    let top_down = h_i < 0;
    let h = h_i.unsigned_abs();
    let row_bytes = ((bpp as usize * w as usize + 31) / 32) * 4;
    if offset + row_bytes * h as usize > data.len() {
        return None;
    }
    let mut out = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        let src_y = if top_down { y } else { h - 1 - y };
        let src_row = offset + src_y as usize * row_bytes;
        for x in 0..w {
            let si = src_row + x as usize * (bpp as usize / 8);
            let di = (y as usize * w as usize + x as usize) * 4;
            let b = data[si];
            let g = data[si + 1];
            let r = data[si + 2];
            let a = if bpp == 32 { data[si + 3] } else { 255 };
            out[di] = r;
            out[di + 1] = g;
            out[di + 2] = b;
            out[di + 3] = a;
        }
    }
    Some((w, h, out))
}

/// Center crop the source for a uniform Fill resize into the client rectangle.
pub fn fill_crop(w: u32, h: u32, cw: u32, ch: u32) -> [i32; 4] {
    let scale = (w as f64 / cw.max(1) as f64).min(h as f64 / ch.max(1) as f64);
    let sw = ((cw as f64 * scale).round() as u32).clamp(1, w.max(1));
    let sh = ((ch as f64 * scale).round() as u32).clamp(1, h.max(1));
    [(w.saturating_sub(sw) / 2) as i32, (h.saturating_sub(sh) / 2) as i32, sw as i32, sh as i32]
}

/// Build a tightly packed top-down BGRA8 pixel buffer of an image scaled to `tw x th`.
pub fn raster_image_bgra(img: &LoadedImage, tw: u32, th: u32, alpha: f32) -> Vec<u8> {
    let tw = tw.max(1) as usize;
    let th = th.max(1) as usize;
    let mut out = vec![0u8; tw * th * 4];
    let a = alpha.clamp(0.0, 1.0);
    for dy in 0..th {
        let sy = ((dy as u64 * img.h as u64) / th as u64) as usize;
        for dx in 0..tw {
            let sx = ((dx as u64 * img.w as u64) / tw as u64) as usize;
            let si = (sy * img.w as usize + sx) * 4;
            let di = (dy * tw + dx) * 4;
            let sa = (img.rgba[si + 3] as f32 / 255.0) * a;
            out[di] = (img.rgba[si + 2] as f32 * sa) as u8;     // B
            out[di + 1] = (img.rgba[si + 1] as f32 * sa) as u8; // G
            out[di + 2] = (img.rgba[si] as f32 * sa) as u8;     // R
            out[di + 3] = 255;
        }
    }
    out
}

/// Premultiplied alpha composite of a `LoadedImage` into a BGRA8 room buffer.
pub fn composite_onto_bgra(
    dst: &mut [u8],
    dw: usize,
    dh: usize,
    img: &LoadedImage,
    pos_pct: [f64; 2],
    scale: f64,
    alpha: f32,
) {
    if alpha <= 0.004 || img.w == 0 || img.h == 0 || dw == 0 || dh == 0 {
        return;
    }
    let target_h = (dh as f64 * scale.clamp(0.05, 1.5)).max(8.0);
    let aspect = img.w as f64 / img.h as f64;
    let target_w = (target_h * aspect).max(8.0);
    let tw = target_w.round() as i32;
    let th = target_h.round() as i32;
    let cx = (pos_pct[0] / 100.0 * dw as f64).round() as i32;
    let cy = ((1.0 - pos_pct[1] / 100.0) * dh as f64).round() as i32;
    let left = cx - tw / 2;
    let top = cy - th / 2;
    let x0 = left.max(0);
    let y0 = top.max(0);
    let x1 = (left + tw).min(dw as i32);
    let y1 = (top + th).min(dh as i32);
    let alpha = alpha.clamp(0.0, 1.0);
    for dy in y0..y1 {
        let sy = (((dy - top) as u64 * img.h as u64) / th.max(1) as u64) as usize;
        for dx in x0..x1 {
            let sx = (((dx - left) as u64 * img.w as u64) / tw.max(1) as u64) as usize;
            let si = (sy * img.w as usize + sx) * 4;
            let sr = img.rgba[si] as f32;
            let sg = img.rgba[si + 1] as f32;
            let sb = img.rgba[si + 2] as f32;
            let sa = (img.rgba[si + 3] as f32 / 255.0) * alpha;
            if sa <= 0.004 {
                continue;
            }
            let di = (dy as usize * dw + dx as usize) * 4;
            let inv = 1.0 - sa;
            dst[di] = (sb * sa + dst[di] as f32 * inv).clamp(0.0, 255.0) as u8;
            dst[di + 1] = (sg * sa + dst[di + 1] as f32 * inv).clamp(0.0, 255.0) as u8;
            dst[di + 2] = (sr * sa + dst[di + 2] as f32 * inv).clamp(0.0, 255.0) as u8;
            dst[di + 3] = (sa * 255.0 + dst[di + 3] as f32 * inv).clamp(0.0, 255.0) as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dancer_keeps_named_assets_and_switches_random_photos() {
        let mut lib = AssetLibrary::empty();
        for name in ["a.png", "b.png"] {
            lib.entries.push(LoadedImage { path: name.into(), w: 1, h: 1, rgba: vec![255; 4] });
        }
        let a = Path::new("a.png");
        assert_eq!(lib.pick_different(Some("pictures"), Some(a)).unwrap().path, Path::new("b.png"));
        assert_eq!(lib.pick_different(Some("a.png"), Some(a)).unwrap().path, a);
    }

    #[test]
    fn fill_crops_both_orientations_from_center() {
        assert_eq!(fill_crop(1600, 900, 400, 400), [350, 0, 900, 900]);
        assert_eq!(fill_crop(600, 1200, 300, 60), [0, 540, 600, 120]);
        assert_eq!(fill_crop(1600, 900, 800, 450), [0, 0, 1600, 900]);
    }

    #[test]
    fn photo_quality_and_shuffle() {
        let mut img = LoadedImage { path: "test.jpg".into(), w: 160, h: 100,
            rgba: [10, 10, 10, 255].repeat(16000) };
        assert!(!suitable(&img));
        img.rgba.fill(255);
        assert!(suitable(&img));
        img.rgba = [255, 255, 255, 0].repeat(16000);
        assert!(!suitable(&img));
        let mut items: Vec<_> = (0..424).collect();
        shuffle(&mut items, &mut 314159);
        assert!(items[..24].iter().any(|i| *i > 120));
        items.sort();
        assert_eq!(items, (0..424).collect::<Vec<_>>());
    }

    #[test]
    fn composite_preserves_dimensions_and_blends() {
        let mut dst = vec![0u8; 16 * 16 * 4];
        let img = LoadedImage {
            path: PathBuf::from("test.png"),
            w: 2,
            h: 2,
            rgba: vec![255, 0, 0, 255].repeat(4),
        };
        composite_onto_bgra(&mut dst, 16, 16, &img, [50.0, 50.0], 0.5, 1.0);
        let center = (8 * 16 + 8) * 4;
        assert_eq!(dst[center + 2], 255); // R
        assert_eq!(dst[center + 3], 255); // A
    }
}

// Map sprites are never selected from the user's photo library. Missing sprites
// are removed before GameEngine sorts the definitions and GPU bindings together.
pub fn deco_images(chart_path: &Path, chart: &mut crate::chart::Chart)
    -> std::collections::HashMap<String, (u32, u32, Vec<u8>)>
{
    let mut images = std::collections::HashMap::new();
    let root = chart_path.parent().unwrap_or(Path::new("."));
    chart.decorations.retain(|def| {
        let name = &def.filename;
        if images.contains_key(name) { return true; }
        if !matches!(Path::new(name).components().collect::<Vec<_>>().as_slice(),
            [std::path::Component::Normal(_)]) { return false; }
        let mut path = root.join("deco").join(name);
        if !path.is_file() { path = root.join(name); }
        let Some(img) = load_image_scaled(&path, 2048) else { return false };
        images.insert(name.clone(), (img.w, img.h, img.rgba));
        true
    });
    images
}
