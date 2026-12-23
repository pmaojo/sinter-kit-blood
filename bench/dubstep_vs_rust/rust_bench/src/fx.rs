use crate::dsp::{SR, TAU};

pub struct Chorus {
    pub buf_l: Vec<f64>,
    pub buf_r: Vec<f64>,
    pub pos: usize,
    pub lfo: f64,
}

impl Chorus {
    pub fn new() -> Self {
        Self {
            buf_l: vec![0.0; 2048],
            buf_r: vec![0.0; 2048],
            pos: 0,
            lfo: 0.0,
        }
    }

    #[inline]
    fn read_ring_2048(buf: &[f64], pos: usize, delay: f64) -> f64 {
        let d_int = delay as usize;
        let frac = delay - d_int as f64;
        let i0 = (pos + 2048 - (d_int & 2047)) & 2047;
        let i1 = (i0 + 2047) & 2047;
        buf[i0] * (1.0 - frac) + buf[i1] * frac
    }

    #[inline]
    pub fn step(&mut self, in_l: f64, in_r: f64) -> (f64, f64) {
        let mod_l = 420.0 + 180.0 * (self.lfo * TAU).sin();
        let mod_r = 420.0 + 180.0 * (self.lfo * TAU).cos();
        self.lfo += 0.7 / SR;
        if self.lfo >= 1.0 {
            self.lfo -= 1.0;
        }
        let wl = Self::read_ring_2048(&self.buf_l, self.pos, mod_l);
        let wr = Self::read_ring_2048(&self.buf_r, self.pos, mod_r);
        self.buf_l[self.pos] = in_l;
        self.buf_r[self.pos] = in_r;
        self.pos = (self.pos + 1) & 2047;
        (in_l * 0.65 + wl * 0.35, in_r * 0.65 + wr * 0.35)
    }
}

pub struct PingPongDelay {
    pub buf_l: Vec<f64>,
    pub buf_r: Vec<f64>,
    pub pos: usize,
}

impl PingPongDelay {
    pub fn new() -> Self {
        Self {
            buf_l: vec![0.0; 32768],
            buf_r: vec![0.0; 32768],
            pos: 0,
        }
    }

    #[inline]
    pub fn step(&mut self, in_l: f64, in_r: f64) -> (f64, f64) {
        let il = (self.pos + 32768 - 9000) & 32767;
        let ir = (self.pos + 32768 - 13500) & 32767;
        let wl = self.buf_l[il];
        let wr = self.buf_r[ir];
        self.buf_l[self.pos] = in_l + wr * 0.42;
        self.buf_r[self.pos] = in_r + wl * 0.42;
        self.pos = (self.pos + 1) & 32767;
        (in_l * 0.72 + wl * 0.28, in_r * 0.72 + wr * 0.28)
    }
}

pub struct FdnReverb {
    pub lines: Vec<Vec<f64>>,
    pub lens: Vec<usize>,
    pub pos: Vec<usize>,
    pub damp: Vec<f64>,
}

impl FdnReverb {
    pub fn new() -> Self {
        let lens = vec![1117, 1301, 1493, 1697, 1907, 2111, 2333, 2557];
        let lines = lens.iter().map(|&cap| vec![0.0; cap]).collect();
        Self {
            lines,
            lens,
            pos: vec![0; 8],
            damp: vec![0.0; 8],
        }
    }

    #[inline]
    pub fn step(&mut self, in_l: f64, in_r: f64) -> (f64, f64) {
        let y0 = self.lines[0][self.pos[0]];
        let y1 = self.lines[1][self.pos[1]];
        let y2 = self.lines[2][self.pos[2]];
        let y3 = self.lines[3][self.pos[3]];
        let y4 = self.lines[4][self.pos[4]];
        let y5 = self.lines[5][self.pos[5]];
        let y6 = self.lines[6][self.pos[6]];
        let y7 = self.lines[7][self.pos[7]];

        let a0 = y0 + y1;
        let a1 = y0 - y1;
        let a2 = y2 + y3;
        let a3 = y2 - y3;
        let a4 = y4 + y5;
        let a5 = y4 - y5;
        let a6 = y6 + y7;
        let a7 = y6 - y7;

        let b0 = a0 + a2;
        let b1 = a1 + a3;
        let b2 = a0 - a2;
        let b3 = a1 - a3;
        let b4 = a4 + a6;
        let b5 = a5 + a7;
        let b6 = a4 - a6;
        let b7 = a5 - a7;

        let sc = 0.27577164;
        let f0 = (b0 + b4) * sc + in_l * 0.25;
        let f1 = (b1 + b5) * sc + in_r * 0.25;
        let f2 = (b2 + b6) * sc + in_l * 0.25;
        let f3 = (b3 + b7) * sc + in_r * 0.25;
        let f4 = (b0 - b4) * sc + in_l * 0.25;
        let f5 = (b1 - b5) * sc + in_r * 0.25;
        let f6 = (b2 - b6) * sc + in_l * 0.25;
        let f7 = (b3 - b7) * sc + in_r * 0.25;

        self.damp[0] = self.damp[0] * 0.35 + f0 * 0.65;
        self.damp[1] = self.damp[1] * 0.35 + f1 * 0.65;
        self.damp[2] = self.damp[2] * 0.35 + f2 * 0.65;
        self.damp[3] = self.damp[3] * 0.35 + f3 * 0.65;
        self.damp[4] = self.damp[4] * 0.35 + f4 * 0.65;
        self.damp[5] = self.damp[5] * 0.35 + f5 * 0.65;
        self.damp[6] = self.damp[6] * 0.35 + f6 * 0.65;
        self.damp[7] = self.damp[7] * 0.35 + f7 * 0.65;

        for i in 0..8 {
            let p = self.pos[i];
            self.lines[i][p] = self.damp[i];
            let next = p + 1;
            self.pos[i] = if next >= self.lens[i] { 0 } else { next };
        }

        let wet_l = (y0 + y2 + y4 + y6) * 0.25;
        let wet_r = (y1 + y3 + y5 + y7) * 0.25;
        (in_l * 0.78 + wet_l * 0.22, in_r * 0.78 + wet_r * 0.22)
    }
}
