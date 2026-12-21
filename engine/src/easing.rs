use std::f64::consts::{FRAC_PI_2, PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Ease {
    #[default]
    Linear,
    InSine,
    OutSine,
    InOutSine,
    InQuad,
    OutQuad,
    InOutQuad,
    InCubic,
    OutCubic,
    InOutCubic,
    InQuart,
    OutQuart,
    InOutQuart,
    InQuint,
    OutQuint,
    InOutQuint,
    InExpo,
    OutExpo,
    InOutExpo,
    InCirc,
    OutCirc,
    InOutCirc,
    InBack,
    OutBack,
    InOutBack,
    InElastic,
    OutElastic,
    InOutElastic,
    InBounce,
    OutBounce,
    InOutBounce,
}

impl Ease {
    pub fn parse(s: &str) -> Self {
        match s {
            "InSine" => Self::InSine,
            "OutSine" => Self::OutSine,
            "InOutSine" => Self::InOutSine,
            "InQuad" => Self::InQuad,
            "OutQuad" => Self::OutQuad,
            "InOutQuad" => Self::InOutQuad,
            "InCubic" => Self::InCubic,
            "OutCubic" => Self::OutCubic,
            "InOutCubic" => Self::InOutCubic,
            "InQuart" => Self::InQuart,
            "OutQuart" => Self::OutQuart,
            "InOutQuart" => Self::InOutQuart,
            "InQuint" => Self::InQuint,
            "OutQuint" => Self::OutQuint,
            "InOutQuint" => Self::InOutQuint,
            "InExpo" => Self::InExpo,
            "OutExpo" => Self::OutExpo,
            "InOutExpo" => Self::InOutExpo,
            "InCirc" => Self::InCirc,
            "OutCirc" => Self::OutCirc,
            "InOutCirc" => Self::InOutCirc,
            "InBack" => Self::InBack,
            "OutBack" => Self::OutBack,
            "InOutBack" => Self::InOutBack,
            "InElastic" => Self::InElastic,
            "OutElastic" => Self::OutElastic,
            "InOutElastic" => Self::InOutElastic,
            "InBounce" => Self::InBounce,
            "OutBounce" => Self::OutBounce,
            "InOutBounce" => Self::InOutBounce,
            _ => Self::Linear,
        }
    }

    /// Exact DOTween easing evaluation for normalized progress `x` in `[0, 1]`.
    pub fn eval(self, x: f64) -> f64 {
        if x <= 0.0 {
            return 0.0;
        }
        if x >= 1.0 {
            return 1.0;
        }
        match self {
            Self::Linear => x,
            Self::InSine => 1.0 - (x * FRAC_PI_2).cos(),
            Self::OutSine => (x * FRAC_PI_2).sin(),
            Self::InOutSine => -0.5 * ((PI * x).cos() - 1.0),
            Self::InQuad => x * x,
            Self::OutQuad => 1.0 - (1.0 - x) * (1.0 - x),
            Self::InOutQuad => {
                if x < 0.5 {
                    2.0 * x * x
                } else {
                    1.0 - (-2.0 * x + 2.0).powi(2) / 2.0
                }
            }
            Self::InCubic => x * x * x,
            Self::OutCubic => 1.0 - (1.0 - x).powi(3),
            Self::InOutCubic => {
                if x < 0.5 {
                    4.0 * x * x * x
                } else {
                    1.0 - (-2.0 * x + 2.0).powi(3) / 2.0
                }
            }
            Self::InQuart => x.powi(4),
            Self::OutQuart => 1.0 - (1.0 - x).powi(4),
            Self::InOutQuart => {
                if x < 0.5 {
                    8.0 * x.powi(4)
                } else {
                    1.0 - (-2.0 * x + 2.0).powi(4) / 2.0
                }
            }
            Self::InQuint => x.powi(5),
            Self::OutQuint => 1.0 - (1.0 - x).powi(5),
            Self::InOutQuint => {
                if x < 0.5 {
                    16.0 * x.powi(5)
                } else {
                    1.0 - (-2.0 * x + 2.0).powi(5) / 2.0
                }
            }
            Self::InExpo => 2.0f64.powf(10.0 * x - 10.0),
            Self::OutExpo => 1.0 - 2.0f64.powf(-10.0 * x),
            Self::InOutExpo => {
                if x < 0.5 {
                    2.0f64.powf(20.0 * x - 10.0) / 2.0
                } else {
                    (2.0 - 2.0f64.powf(-20.0 * x + 10.0)) / 2.0
                }
            }
            Self::InCirc => 1.0 - (1.0 - x * x).max(0.0).sqrt(),
            Self::OutCirc => (1.0 - (x - 1.0).powi(2)).max(0.0).sqrt(),
            Self::InOutCirc => {
                if x < 0.5 {
                    (1.0 - (1.0 - (2.0 * x).powi(2)).max(0.0).sqrt()) / 2.0
                } else {
                    ((1.0 - (-2.0 * x + 2.0).powi(2)).max(0.0).sqrt() + 1.0) / 2.0
                }
            }
            Self::InBack => {
                const S: f64 = 1.70158;
                x * x * ((S + 1.0) * x - S)
            }
            Self::OutBack => {
                const S: f64 = 1.70158;
                let u = x - 1.0;
                1.0 + u * u * ((S + 1.0) * u + S)
            }
            Self::InOutBack => {
                const S: f64 = 1.70158 * 1.525;
                if x < 0.5 {
                    let u = 2.0 * x;
                    (u * u * ((S + 1.0) * u - S)) / 2.0
                } else {
                    let u = 2.0 * x - 2.0;
                    (u * u * ((S + 1.0) * u + S) + 2.0) / 2.0
                }
            }
            Self::InElastic => {
                -2.0f64.powf(10.0 * x - 10.0) * ((x * 10.0 - 10.75) * TAU / 3.0).sin()
            }
            Self::OutElastic => {
                2.0f64.powf(-10.0 * x) * ((x * 10.0 - 0.75) * TAU / 3.0).sin() + 1.0
            }
            Self::InOutElastic => {
                let c = TAU / 4.5;
                if x < 0.5 {
                    -(2.0f64.powf(20.0 * x - 10.0) * ((20.0 * x - 11.125) * c).sin()) / 2.0
                } else {
                    (2.0f64.powf(-20.0 * x + 10.0) * ((20.0 * x - 11.125) * c).sin()) / 2.0 + 1.0
                }
            }
            Self::InBounce => 1.0 - out_bounce(1.0 - x),
            Self::OutBounce => out_bounce(x),
            Self::InOutBounce => {
                if x < 0.5 {
                    (1.0 - out_bounce(1.0 - 2.0 * x)) / 2.0
                } else {
                    (1.0 + out_bounce(2.0 * x - 1.0)) / 2.0
                }
            }
        }
    }
}

fn out_bounce(mut x: f64) -> f64 {
    const N1: f64 = 7.5625;
    const D1: f64 = 2.75;
    if x < 1.0 / D1 {
        N1 * x * x
    } else if x < 2.0 / D1 {
        x -= 1.5 / D1;
        N1 * x * x + 0.75
    } else if x < 2.5 / D1 {
        x -= 2.25 / D1;
        N1 * x * x + 0.9375
    } else {
        x -= 2.625 / D1;
        N1 * x * x + 0.984375
    }
}

pub fn eased_value(from: f64, to: f64, t: f64, ease: Ease) -> f64 {
    from + (to - from) * ease.eval(t)
}

#[derive(Clone, Debug)]
pub struct Tween {
    pub from: f64,
    pub to: f64,
    pub start: f64,
    pub dur: f64,
    pub ease: Ease,
}

impl Tween {
    pub fn new(value: f64) -> Self {
        Self {
            from: value,
            to: value,
            start: 0.0,
            dur: 0.0,
            ease: Ease::Linear,
        }
    }

    pub fn get(&self, now: f64) -> f64 {
        if self.dur <= 0.0 || now >= self.start + self.dur {
            self.to
        } else if now <= self.start {
            self.from
        } else {
            let p = (now - self.start) / self.dur;
            self.from + (self.to - self.from) * self.ease.eval(p)
        }
    }

    pub fn set(&mut self, to: f64, now: f64, dur: f64, ease: Ease) {
        let cur = self.get(now);
        self.from = cur;
        self.to = to;
        self.start = now;
        self.dur = dur.max(0.0);
        self.ease = ease;
    }

    pub fn set_from_to(&mut self, from: f64, to: f64, now: f64, dur: f64, ease: Ease) {
        self.from = from;
        self.to = to;
        self.start = now;
        self.dur = dur.max(0.0);
        self.ease = ease;
    }

    pub fn is_active(&self, now: f64) -> bool {
        self.dur > 0.0 && now < self.start + self.dur
    }
}
