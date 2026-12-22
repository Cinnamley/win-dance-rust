// Two one-pole crossovers, followed by per-band peak envelopes.
// Coefficients are computed once, outside the real-time callback.
pub struct Meter {
    a: f32,
    b: f32,
    release: f32,
    low: f32,
    mid: f32,
    env: [f32; 3],
}
impl Meter {
    pub fn new(rate: u32) -> Self {
        let factor = std::f32::consts::TAU / rate as f32;
        Self {
            a: 1. - (-145. * factor).exp(),
            b: 1. - (-3800. * factor).exp(),
            release: (-10. / rate as f32).exp(),
            low: 0.,
            mid: 0.,
            env: [0.; 3],
        }
    }
    pub fn push(&mut self, x: f32) {
        self.low += self.a * (x - self.low);
        self.mid += self.b * (x - self.mid);
        for (e, v) in self
            .env
            .iter_mut()
            .zip([self.low, self.mid - self.low, x - self.mid])
        {
            *e = (*e * self.release).max(v.abs());
        }
    }
    pub fn packed(&self) -> u64 {
        let mut value = 0;
        for (i, gain) in [1.6, 1.2, 2.0].iter().enumerate() {
            value |= ((self.env[i] * gain).min(1.).powi(2).mul_add(65535., 0.) as u64) << (16 * i);
        }
        value
    }
}
pub fn unpack(v: u64) -> [f32; 3] {
    std::array::from_fn(|i| ((v >> (16 * i)) & 65535) as f32 / 65535.)
}
#[test]
fn separates_bands_and_releases() {
    for (i, f) in [60., 850., 12000.].into_iter().enumerate() {
        let mut m = Meter::new(48000);
        for n in 0..9600 {
            m.push(0.4 * (std::f32::consts::TAU * f * n as f32 / 48000.).sin());
        }
        let levels = unpack(m.packed());
        assert!(levels[i] > 0.1 && levels.iter().all(|v| *v <= levels[i]));
        for _ in 0..48000 {
            m.push(0.);
        }
        assert_eq!(m.packed(), 0);
    }
}
