pub const SR: f64 = 48000.0;
pub const TAU: f64 = 6.283185307179586;

#[inline]
pub fn fast_tanh(x: f64) -> f64 {
    if x > 18.0 {
        return 1.0;
    }
    if x < -18.0 {
        return -1.0;
    }
    let e2 = (2.0 * x).exp();
    (e2 - 1.0) / (e2 + 1.0)
}

#[inline]
fn ad1_tanh(x: f64) -> f64 {
    let ax = if x < 0.0 { -x } else { x };
    ax + (1.0 + (-2.0 * ax).exp()).ln() - 0.6931471805599453
}

#[derive(Clone, Copy, Default)]
pub struct Ladder4 {
    pub s0: f64,
    pub s1: f64,
    pub s2: f64,
    pub s3: f64,
}

impl Ladder4 {
    #[inline]
    pub fn step(&mut self, x: f64, cutoff_hz: f64, res: f64) -> f64 {
        let fc = cutoff_hz.clamp(30.0, 16000.0);
        let g = 1.0 - (-TAU * fc / SR).exp();
        let fb = res * self.s3;
        let u = fast_tanh(x - fb);
        self.s0 += g * (u - fast_tanh(self.s0));
        self.s1 += g * (fast_tanh(self.s0) - fast_tanh(self.s1));
        self.s2 += g * (fast_tanh(self.s1) - fast_tanh(self.s2));
        self.s3 += g * (fast_tanh(self.s2) - fast_tanh(self.s3));
        self.s3
    }
}

#[derive(Clone, Copy, Default)]
pub struct AdaaSat {
    pub x_prev: f64,
    pub ad_prev: f64,
}

impl AdaaSat {
    #[inline]
    pub fn step(&mut self, input: f64, drive: f64) -> f64 {
        let x = input * drive;
        let ad = ad1_tanh(x);
        let dx = x - self.x_prev;
        let adx = dx.abs();
        let wet = if adx < 0.00001 {
            fast_tanh(0.5 * (x + self.x_prev))
        } else {
            (ad - self.ad_prev) / dx
        };
        self.x_prev = x;
        self.ad_prev = ad;
        wet
    }
}

#[derive(Clone, Copy)]
pub struct Biquad {
    pub b0: f64,
    pub b1: f64,
    pub b2: f64,
    pub a1: f64,
    pub a2: f64,
    pub z1: f64,
    pub z2: f64,
}

impl Biquad {
    pub fn peak(freq: f64, q: f64, gain_db: f64) -> Self {
        let w0 = TAU * freq / SR;
        let cw = w0.cos();
        let sw = w0.sin();
        let alpha = sw / (2.0 * q);
        let a_lin = 10.0_f64.powf(gain_db / 40.0);
        let a0 = 1.0 + alpha / a_lin;
        let inv = 1.0 / a0;
        Self {
            b0: (1.0 + alpha * a_lin) * inv,
            b1: (-2.0 * cw) * inv,
            b2: (1.0 - alpha * a_lin) * inv,
            a1: (-2.0 * cw) * inv,
            a2: (1.0 - alpha / a_lin) * inv,
            z1: 0.0,
            z2: 0.0,
        }
    }

    #[inline]
    pub fn step(&mut self, x: f64) -> f64 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
}
