mod dsp;
mod fx;

use std::time::Instant;
use dsp::{AdaaSat, Biquad, Ladder4, SR, TAU};
use fx::{Chorus, FdnReverb, PingPongDelay};

pub struct DubstepRig {
    pub phases: Vec<f64>,
    pub detunes: Vec<f64>,
    pub fm_phase: f64,
    pub sub_phase: f64,
    pub wobble_phase: f64,
    pub ladder: Ladder4,
    pub sat: AdaaSat,
    pub chorus: Chorus,
    pub eq_l0: Biquad,
    pub eq_l1: Biquad,
    pub eq_l2: Biquad,
    pub eq_r0: Biquad,
    pub eq_r1: Biquad,
    pub eq_r2: Biquad,
    pub comp_env: f64,
    pub delay: PingPongDelay,
    pub reverb: FdnReverb,
}

impl DubstepRig {
    pub fn new() -> Self {
        let b0 = Biquad::peak(100.0, 0.8, 4.0);
        let b1 = Biquad::peak(850.0, 1.2, 3.0);
        let b2 = Biquad::peak(5000.0, 0.9, 2.5);
        Self {
            phases: vec![0.0, 0.13, 0.27, 0.41, 0.57, 0.71, 0.86],
            detunes: vec![-0.018, -0.012, -0.006, 0.0, 0.006, 0.012, 0.018],
            fm_phase: 0.0,
            sub_phase: 0.0,
            wobble_phase: 0.0,
            ladder: Ladder4::default(),
            sat: AdaaSat::default(),
            chorus: Chorus::new(),
            eq_l0: b0, eq_l1: b1, eq_l2: b2,
            eq_r0: b0, eq_r1: b1, eq_r2: b2,
            comp_env: 0.0,
            delay: PingPongDelay::new(),
            reverb: FdnReverb::new(),
        }
    }

    pub fn process_block(&mut self, out_l: &mut [f64], out_r: &mut [f64]) {
        let n = out_l.len();
        let base_hz = 55.0;
        for s in 0..n {
            let fm = (self.fm_phase * TAU).sin() * 0.18;
            self.fm_phase += 110.0 / SR;
            if self.fm_phase >= 1.0 {
                self.fm_phase -= 1.0;
            }

            let sub = (self.sub_phase * TAU).sin() * 0.35;
            self.sub_phase += base_hz / SR;
            if self.sub_phase >= 1.0 {
                self.sub_phase -= 1.0;
            }

            let mut uni = 0.0;
            for v in 0..7 {
                let p = self.phases[v] + fm;
                let pf = p - (p as i64) as f64;
                let saw = 2.0 * (if pf < 0.0 { pf + 1.0 } else { pf }) - 1.0;
                uni += saw;
                let inc = base_hz * (1.0 + self.detunes[v]) / SR;
                let np = self.phases[v] + inc;
                self.phases[v] = if np >= 1.0 { np - 1.0 } else { np };
            }
            let osc = uni * 0.14 + sub;

            let wob = 0.5 + 0.5 * (self.wobble_phase * TAU).sin();
            self.wobble_phase += 3.5 / SR;
            if self.wobble_phase >= 1.0 {
                self.wobble_phase -= 1.0;
            }
            let cutoff = 180.0 + 3200.0 * wob * wob;
            let filt = self.ladder.step(osc, cutoff, 3.2);

            let sat = self.sat.step(filt, 4.5);
            let (c_l, c_r) = self.chorus.step(sat, sat);

            let e_l = self.eq_l2.step(self.eq_l1.step(self.eq_l0.step(c_l)));
            let e_r = self.eq_r2.step(self.eq_r1.step(self.eq_r0.step(c_r)));

            let rms = (0.5 * (e_l * e_l + e_r * e_r) + 0.00000001).sqrt();
            let coeff = if rms > self.comp_env { 0.00415 } else { 0.00026 };
            self.comp_env += coeff * (rms - self.comp_env);
            let gain = if self.comp_env > 0.25 {
                0.25 / (0.25 + (self.comp_env - 0.25) * 4.0)
            } else if self.comp_env < 0.08 {
                1.35
            } else {
                1.0
            };
            let k_l = e_l * gain;
            let k_r = e_r * gain;

            let (d_l, d_r) = self.delay.step(k_l, k_r);
            let (r_l, r_r) = self.reverb.step(d_l, d_r);
            out_l[s] = r_l;
            out_r[s] = r_r;
        }
    }
}

fn main() {
    let mut rig = DubstepRig::new();
    let block = 256usize;
    let mut out_l = vec![0.0_f64; block];
    let mut out_r = vec![0.0_f64; block];

    for _ in 0..500 {
        rig.process_block(&mut out_l, &mut out_r);
    }

    let n_blocks = 8000usize;
    let mut times = Vec::with_capacity(n_blocks);
    let mut checksum = 0.0_f64;
    let mut total_ns = 0u64;

    for _ in 0..n_blocks {
        let t0 = Instant::now();
        rig.process_block(&mut out_l, &mut out_r);
        let dt = t0.elapsed().as_nanos() as u64;
        times.push(dt);
        total_ns += dt;
        for i in 0..block {
            checksum += out_l[i].abs() + out_r[i].abs();
        }
    }

    times.sort_unstable();
    let p50 = times[n_blocks / 2];
    let p95 = times[(n_blocks * 95) / 100];
    let p99 = times[(n_blocks * 99) / 100];
    let mean = total_ns / (n_blocks as u64);
    let chk_int = (checksum * 100.0) as u64;

    println!(
        "RUST  mean_ns={} p50_ns={} p95_ns={} p99_ns={} checksum_x100={}",
        mean, p50, p95, p99, chk_int
    );
}
