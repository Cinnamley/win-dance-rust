// Offline Jizura frames exported by Dance Studio. Only the active frame is decoded.
use image::ImageDecoder;
use std::{
    io::{Cursor, Read},
    path::Path,
};
struct Frame {
    start: u32,
    end: u32,
    room: usize,
    bytes: std::ops::Range<usize>,
}
#[derive(Default)]
pub struct Track {
    pub hide_deco: bool,
    pub hide_lyrics: bool,
    pub native: Option<crate::native::Director>,
    bytes: Vec<u8>,
    frames: Vec<Frame>,
}
impl Track {
    pub fn read(chart: &Path, hide_lyrics: bool) -> Self {
        Self { hide_lyrics, ..Self::load(chart) }
    }

    pub fn hide_text_at(&self, timed_chart: bool, now: f64) -> bool {
        // Timed charts reserve the first four seconds for the warning.
        self.hide_lyrics && !(timed_chart && now < 4.0)
    }

    fn load(chart: &Path) -> Self {
        // Never open a stale baked track when all cues have native implementations.
        match crate::native::Director::read(chart) {
            Ok(native) => return Self { native: Some(native), ..Self::default() },
            Err(reason) => eprintln!("Native timeline inactive: {reason}"),
        }
        let path = chart.with_extension("wdj");
        let mut data = Vec::new();
        let Ok(file) = std::fs::File::open(path) else {
            return Self::default();
        };
        if file.take(268435457).read_to_end(&mut data).is_err() || data.len() > 268435456 {
            return Self::default();
        }
        Self::parse(data).unwrap_or_default()
    }
    fn parse(bytes: Vec<u8>) -> Option<Self> {
        if !bytes.starts_with(b"WDJ1") {
            return None;
        }
        let mut frames = vec![];
        let mut pos = 4;
        let mut last = 0;
        while pos < bytes.len() {
            let header = bytes.get(pos..pos + 16)?;
            let num = |i: usize| u32::from_le_bytes(header[i..i + 4].try_into().unwrap());
            let (start, end, room, len) = (num(0), num(4), num(8) as usize, num(12) as usize);
            if start < last
                || end <= start
                || room > 3
                || len > 2097152
                || len == 0
                || frames.len() >= 32768
            {
                return None;
            }
            pos += 16;
            let range = pos..pos + len;
            bytes.get(range.clone())?;
            frames.push(Frame {
                start,
                end,
                room,
                bytes: range,
            });
            pos += len;
            last = end;
        }
        Some(Self { bytes, frames, ..Self::default() })
    }
    pub fn index(&self, t: f64, room: usize) -> Option<usize> {
        let ms = (t * 1000.) as u32;
        let i = self.frames.partition_point(|f| f.end <= ms);
        self.frames
            .get(i)
            .filter(|f| f.start <= ms && f.room == room)
            .map(|_| i)
    }
    pub fn render(&self, i: usize, output: &mut [u8]) -> bool {
        let f = &self.frames[i];
        let input = &self.bytes[f.bytes.clone()];
        let Ok(reader) = image::ImageReader::new(Cursor::new(input)).with_guessed_format() else {
            return false;
        };
        let Ok(dec) = reader.into_decoder() else {
            return false;
        };
        if dec.dimensions() != (704, 396) || output.len() != 704 * 396 * 4 {
            return false;
        }
        let Ok(img) = image::DynamicImage::from_decoder(dec) else {
            return false;
        };
        let img = img.into_rgba8();
        output.copy_from_slice(img.as_raw());
        if f.room == 3 {
            for pixel in output.chunks_exact_mut(4) {
                pixel[3] = (pixel[3] as u16 * 115 / 255) as u8
            }
        }
        true
    }
}
