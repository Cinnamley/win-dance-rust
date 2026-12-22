use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::collections::VecDeque;
use std::io::Cursor;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{DecoderOptions, CODEC_TYPE_NULL};
use symphonia::core::errors::Error;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

pub struct AudioPlayer {
    levels: Arc<AtomicU64>,
    played_frames: Arc<AtomicU64>,
    sample_rate: Arc<AtomicU64>,
    paused: Arc<AtomicBool>,
    muted: Arc<AtomicBool>,
    ended: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
    error: Arc<Mutex<Option<String>>>,
}

impl AudioPlayer {
    pub fn start(ogg_bytes: Vec<u8>, volume: f32, start_muted: bool) -> Self {
        let played_frames = Arc::new(AtomicU64::new(0));
        let sample_rate = Arc::new(AtomicU64::new(48000));
        // Prefill during GPU initialization, but hold playback until the first frame.
        let paused = Arc::new(AtomicBool::new(true));
        let muted = Arc::new(AtomicBool::new(start_muted));
        let ended = Arc::new(AtomicBool::new(false));
        let stop = Arc::new(AtomicBool::new(false));
        let error = Arc::new(Mutex::new(None));

        let levels = Arc::new(AtomicU64::new(0));
        let meter_out = levels.clone();
        let pf = played_frames.clone();
        let sr = sample_rate.clone();
        let pa = paused.clone();
        let mu = muted.clone();
        let en = ended.clone();
        let st = stop.clone();
        let er = error.clone();

        thread::spawn(move || {
            let res = run_audio_streaming(ogg_bytes, volume, pf, sr, pa, mu, st, meter_out);
            if let Err(e) = res {
                if let Ok(mut g) = er.lock() {
                    *g = Some(e);
                }
            }
            en.store(true, Ordering::Release);
        });

        Self {
            levels,
            played_frames,
            sample_rate,
            paused,
            muted,
            ended,
            stop,
            error,
        }
    }

    pub fn bands(&self) -> [f32;3] { crate::meter::unpack(self.levels.load(Ordering::Relaxed)) }

    pub fn time_sec(&self) -> f64 {
        let frames = self.played_frames.load(Ordering::Relaxed);
        let rate = self.sample_rate.load(Ordering::Relaxed).max(1);
        frames as f64 / rate as f64
    }

    pub fn resume(&self) {
        self.paused.store(false, Ordering::Release);
    }

    pub fn toggle_pause(&self) {
        let cur = self.paused.load(Ordering::Relaxed);
        self.paused.store(!cur, Ordering::Relaxed);
    }

    pub fn is_paused(&self) -> bool {
        self.paused.load(Ordering::Relaxed)
    }

    pub fn toggle_mute(&self) {
        let cur = self.muted.load(Ordering::Relaxed);
        self.muted.store(!cur, Ordering::Relaxed);
    }

    pub fn is_ended(&self) -> bool {
        self.ended.load(Ordering::Acquire)
    }

    pub fn stop(&self) {
        self.stop.store(true, Ordering::Release);
    }

    pub fn last_error(&self) -> Option<String> {
        self.error.lock().ok().and_then(|g| g.clone())
    }
}

impl Drop for AudioPlayer {
    fn drop(&mut self) {
        self.stop();
    }
}

struct StreamState {
    /// Interleaved samples already resampled to output channel count (not rate; we resample in callback).
    queue: VecDeque<f32>,
    eof: bool,
}

fn run_audio_streaming(
    ogg_bytes: Vec<u8>,
    volume: f32,
    played_frames: Arc<AtomicU64>,
    sample_rate_out: Arc<AtomicU64>,
    paused: Arc<AtomicBool>,
    muted: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
    meter_out: Arc<AtomicU64>,
) -> Result<(), String> {
    let cursor = Cursor::new(ogg_bytes);
    let mss = MediaSourceStream::new(Box::new(cursor), Default::default());
    let mut hint = Hint::new();
    hint.with_extension("ogg");

    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            mss,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .map_err(|e| format!("probe ogg: {e}"))?;
    let mut format = probed.format;
    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .ok_or("no audio track")?;
    let track_id = track.id;
    let src_rate = track.codec_params.sample_rate.unwrap_or(44100);
    let src_channels = track
        .codec_params
        .channels
        .map(|c| c.count())
        .unwrap_or(2)
        .max(1);
    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|e| format!("audio decoder: {e}"))?;

    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .ok_or("no audio output device")?;
    let default_cfg = device
        .default_output_config()
        .map_err(|e| format!("default audio config: {e}"))?;
    let out_rate = default_cfg.sample_rate().0;
    let out_channels = default_cfg.channels() as usize;
    let stream_cfg: cpal::StreamConfig = default_cfg.config();
    let sample_format = default_cfg.sample_format();

    sample_rate_out.store(out_rate as u64, Ordering::Relaxed);

    let max_buf_samples = src_rate as usize * src_channels * 2; // 2 seconds buffer
    let target_prefill = src_rate as usize * src_channels / 4; // 0.25s prefill for instant start
    let state = Arc::new(Mutex::new(StreamState {
        queue: VecDeque::with_capacity(max_buf_samples),
        eof: false,
    }));

    // Decode small prefill chunk first so audio begins instantaneously.
    let mut scratch = Vec::new();
    let decode_more = |format: &mut Box<dyn symphonia::core::formats::FormatReader>,
                       decoder: &mut Box<dyn symphonia::core::codecs::Decoder>,
                       buf: &mut Vec<f32>|
     -> bool {
        buf.clear();
        for _ in 0..8 {
            let packet = match format.next_packet() {
                Ok(p) => p,
                Err(Error::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
                    return true;
                }
                Err(Error::ResetRequired) => return true,
                Err(_) => return true,
            };
            if packet.track_id() != track_id {
                continue;
            }
            if let Ok(decoded) = decoder.decode(&packet) {
                let mut sb = SampleBuffer::<f32>::new(decoded.capacity() as u64, *decoded.spec());
                sb.copy_interleaved_ref(decoded);
                buf.extend_from_slice(sb.samples());
            }
        }
        false
    };

    let mut reached_eof = false;
    while !reached_eof {
        let len = state.lock().map(|g| g.queue.len()).unwrap_or(0);
        if len >= target_prefill {
            break;
        }
        reached_eof = decode_more(&mut format, &mut decoder, &mut scratch);
        if let Ok(mut g) = state.lock() {
            g.queue.extend(scratch.iter().copied());
            if reached_eof {
                g.eof = true;
            }
        }
    }

    let rate_ratio = src_rate as f64 / out_rate as f64;
    let frac_acc = Arc::new(Mutex::new(0.0f64));
    let done = Arc::new(AtomicBool::new(false));
    let gain = volume.clamp(0.0, 1.5);
    let (fail_tx, fail_rx) = std::sync::mpsc::channel();
    let err_fn = move |err: cpal::StreamError| {
        let _ = fail_tx.send(err.to_string());
    };

    let stream = match sample_format {
        cpal::SampleFormat::F32 => {
            let st_cb = state.clone();
            let fr_cb = frac_acc.clone();
            let pf = played_frames.clone();
            let pa = paused.clone();
            let mu = muted.clone();
            let st = stop.clone();
            let dn = done.clone();
            let mut tmp = vec![0.0f32; out_channels];
            let mut meter = crate::meter::Meter::new(out_rate);
            device.build_output_stream(
                &stream_cfg,
                move |data: &mut [f32], _| {
                    if st.load(Ordering::Relaxed) || pa.load(Ordering::Relaxed) {
                        data.fill(0.0);
                        return;
                    }
                    let is_muted = mu.load(Ordering::Relaxed);
                    let Ok(mut q) = st_cb.try_lock() else {
                        data.fill(0.0);
                        return;
                    };
                    let Ok(mut fr) = fr_cb.try_lock() else {
                        data.fill(0.0);
                        return;
                    };
                    let mut frames_done = 0u64;
                    for frame in data.chunks_mut(out_channels) {
                        if !pull_frame(&mut q, &mut fr, &mut tmp, src_channels, rate_ratio, gain) {
                            frame.fill(0.0);
                            if q.eof {
                                dn.store(true, Ordering::Release);
                            }
                            continue;
                        }
                        meter.push(tmp.iter().sum::<f32>() / out_channels as f32);
                        if is_muted {
                            frame.fill(0.0);
                        } else {
                            for (o, &v) in frame.iter_mut().zip(tmp.iter()) {
                                *o = v.clamp(-1.0, 1.0);
                            }
                        }
                        frames_done += 1;
                    }
                    meter_out.store(meter.packed(), Ordering::Relaxed);
                    pf.fetch_add(frames_done, Ordering::Relaxed);
                },
                err_fn,
                None,
            )
        }
        cpal::SampleFormat::I16 => {
            let st_cb = state.clone();
            let fr_cb = frac_acc.clone();
            let pf = played_frames.clone();
            let pa = paused.clone();
            let mu = muted.clone();
            let st = stop.clone();
            let dn = done.clone();
            let mut tmp = vec![0.0f32; out_channels];
            let mut meter = crate::meter::Meter::new(out_rate);
            device.build_output_stream(
                &stream_cfg,
                move |data: &mut [i16], _| {
                    if st.load(Ordering::Relaxed) || pa.load(Ordering::Relaxed) {
                        data.fill(0);
                        return;
                    }
                    let is_muted = mu.load(Ordering::Relaxed);
                    let Ok(mut q) = st_cb.try_lock() else {
                        data.fill(0);
                        return;
                    };
                    let Ok(mut fr) = fr_cb.try_lock() else {
                        data.fill(0);
                        return;
                    };
                    let mut frames_done = 0u64;
                    for frame in data.chunks_mut(out_channels) {
                        if !pull_frame(&mut q, &mut fr, &mut tmp, src_channels, rate_ratio, gain) {
                            frame.fill(0);
                            if q.eof {
                                dn.store(true, Ordering::Release);
                            }
                            continue;
                        }
                        meter.push(tmp.iter().sum::<f32>() / out_channels as f32);
                        if is_muted {
                            frame.fill(0);
                        } else {
                            for (o, &v) in frame.iter_mut().zip(tmp.iter()) {
                                *o = (v.clamp(-1.0, 1.0) * 32767.0) as i16;
                            }
                        }
                        frames_done += 1;
                    }
                    meter_out.store(meter.packed(), Ordering::Relaxed);
                    pf.fetch_add(frames_done, Ordering::Relaxed);
                },
                err_fn,
                None,
            )
        }
        _ => return Err(format!("unsupported sample format: {sample_format:?}")),
    }
    .map_err(|e| format!("build audio stream: {e}"))?;

    stream.play().map_err(|e| format!("play audio: {e}"))?;

    while !stop.load(Ordering::Relaxed) && !done.load(Ordering::Acquire) {
        if let Ok(err) = fail_rx.try_recv() {
            return Err(format!("audio stream: {err}"));
        }
        if !reached_eof {
            let need = state
                .lock()
                .map(|g| g.queue.len() < max_buf_samples)
                .unwrap_or(false);
            if need {
                reached_eof = decode_more(&mut format, &mut decoder, &mut scratch);
                if let Ok(mut g) = state.lock() {
                    g.queue.extend(scratch.iter().copied());
                    if reached_eof {
                        g.eof = true;
                    }
                }
                continue;
            }
        }
        thread::sleep(Duration::from_millis(8));
    }
    Ok(())
}

// False means no audio was consumed. Only EOF should terminate playback.
fn pull_frame(
    st: &mut StreamState,
    frac: &mut f64,
    ch_out: &mut [f32],
    src_channels: usize,
    rate_ratio: f64,
    gain: f32,
) -> bool {
    let available = st.queue.len() / src_channels;
    if available == 0 || (!st.eof && available < 2usize.max((*frac + rate_ratio).floor() as usize))
    {
        return false;
    }
    let f = *frac as f32;
    for (ch, slot) in ch_out.iter_mut().enumerate() {
        let sc = ch.min(src_channels - 1);
        let s0 = st.queue.get(sc).copied().unwrap_or(0.0);
        let s1 = st.queue.get(src_channels + sc).copied().unwrap_or(s0);
        *slot = (s0 + (s1 - s0) * f) * gain;
    }
    *frac += rate_ratio;
    let advance = frac.floor() as usize;
    if advance > 0 {
        let drop_n = (advance * src_channels).min(st.queue.len());
        st.queue.drain(0..drop_n);
        *frac -= advance as f64;
    }

    true
}
#[cfg(test)]
mod regression {
    use super::*;
    #[test]
    fn starvation_freezes_clock_and_keeps_samples() {
        let mut q = StreamState {
            queue: VecDeque::from([0.5]),
            eof: false,
        };
        let mut phase = 0.25;
        let mut output = [0.; 2];
        assert!(!pull_frame(&mut q, &mut phase, &mut output, 1, 1., 1.));
        assert_eq!(phase, 0.25);
        assert_eq!(q.queue.len(), 1);
        q.queue.push_back(1.);
        assert!(pull_frame(&mut q, &mut phase, &mut output, 1, 1., 1.));
        assert_eq!(output, [0.625; 2]);
    }
    #[test]
    fn final_stereo_frame_is_played_once() {
        let mut q = StreamState {
            queue: VecDeque::from([0.2, -0.3]),
            eof: true,
        };
        let mut phase = 0.;
        let mut output = [0.; 2];
        assert!(pull_frame(&mut q, &mut phase, &mut output, 2, 1., 1.));
        assert_eq!(output, [0.2, -0.3]);
        assert!(!pull_frame(&mut q, &mut phase, &mut output, 2, 1., 1.));
    }
}
