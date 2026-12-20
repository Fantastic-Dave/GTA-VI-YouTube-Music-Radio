//! A loudness meter (ITU-R BS.1770-4 integrated loudness: K-weighting, 400 ms blocks every 100 ms, gated at -70 LUFS
//! and -10 LU), for measuring what the station plays (beat.rs's live tests).
//!
//! The original YouTube Music mod also used it to turn YouTube Music's local files down to the loudness of streamed songs;
//! YouTube Music has no local files, so that is gone.

const HOP: usize = 4800;              // 100 ms at 48 kHz: a new 400 ms block every hop
const GATE: f64 = -70.0;              // absolute gate (LUFS); the histogram starts there
const BINS: usize = 800;              // block loudness in 0.1 LU bins, -70 .. +10 LUFS

// ---- the meter ----

#[derive(Clone, Copy)]
struct Biquad { b: [f64; 3], a: [f64; 2], z: [f64; 2] }

impl Biquad {
    const fn new(b: [f64; 3], a: [f64; 2]) -> Self { Self { b, a, z: [0.0; 2] } }
    #[inline]
    fn run(&mut self, x: f64) -> f64 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = self.b[1] * x - self.a[0] * y + self.z[1];
        self.z[1] = self.b[2] * x - self.a[1] * y;
        y
    }
}

// BS.1770-4 K-weighting at 48 kHz: the high shelf (stage 1) and the RLB high-pass (stage 2)
const SHELF: Biquad = Biquad::new([1.53512485958697, -2.69169618940638, 1.19839281085285], [-1.69065929318241, 0.73248077421585]);
const RLB: Biquad = Biquad::new([1.0, -2.0, 1.0], [-1.99004745483398, 0.99007225036621]);

/// BS.1770-4 K-weighting at any rate (the analog prototypes, as libebur128 derives them; at 48 kHz = SHELF, RLB).
fn k_weighting(rate: f64) -> (Biquad, Biquad) {
    use std::f64::consts::PI;
    let (f0, g, q) = (1681.974450955533, 3.999843853973347, 0.7071752369554196);
    let k = (PI * f0 / rate).tan();
    let vh = 10f64.powf(g / 20.0);
    let vb = vh.powf(0.4996667741545416);
    let a0 = 1.0 + k / q + k * k;
    let shelf = Biquad::new([(vh + vb * k / q + k * k) / a0, 2.0 * (k * k - vh) / a0, (vh - vb * k / q + k * k) / a0],
                            [2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0]);
    let (f0, q) = (38.13547087602444, 0.5003270373238773);
    let k = (PI * f0 / rate).tan();
    let a0 = 1.0 + k / q + k * k;
    let rlb = Biquad::new([1.0, -2.0, 1.0], [2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0]);
    (shelf, rlb)
}

pub(crate) struct Meter {
    k: [[Biquad; 2]; 2], // per channel: shelf, high-pass
    hop: usize,          // frames in 100 ms
    acc: f64,            // weighted squares of this hop, both channels
    n: usize,            // frames in this hop
    hops: [f64; 4],      // the last four hops: one block
    nh: u64,             // hops done
    hist: [u32; BINS],   // blocks above the absolute gate, by loudness
    blocks: u32,
}

impl Meter {
    const fn new() -> Self {
        Self { k: [[SHELF, RLB], [SHELF, RLB]], hop: HOP, acc: 0.0, n: 0, hops: [0.0; 4], nh: 0, hist: [0; BINS], blocks: 0 }
    }

    /// For audio at `rate` Hz (a file's own rate).
    pub(crate) fn for_rate(rate: u32) -> Self {
        let (shelf, rlb) = k_weighting(rate as f64);
        Self { k: [[shelf, rlb], [shelf, rlb]], hop: ((rate as usize + 5) / 10).max(1), ..Self::new() }
    }

    /// Interleaved stereo, each sample times `gain`.
    pub(crate) fn push(&mut self, d: &[f32], gain: f32) {
        for fr in d.chunks_exact(2) {
            let [[sl, hl], [sr, hr]] = &mut self.k;
            let l = hl.run(sl.run((fr[0] * gain) as f64));
            let r = hr.run(sr.run((fr[1] * gain) as f64));
            self.acc += l * l + r * r;
            self.n += 1;
            if self.n == self.hop { self.hop(); }
        }
    }

    fn hop(&mut self) {
        self.hops[(self.nh % 4) as usize] = self.acc;
        self.nh += 1;
        self.acc = 0.0;
        self.n = 0;
        // silence: the filters' state decays toward denormals (slow arithmetic, a limit cycle could keep it there); a
        // state this small is inaudible and unmeasurable, so it is set to zero
        for f in self.k.iter_mut().flatten() {
            if f.z[0].abs() < 1e-30 && f.z[1].abs() < 1e-30 { f.z = [0.0; 2]; }
        }
        if self.nh < 4 { return; }
        let z = self.hops.iter().sum::<f64>() / (4 * self.hop) as f64; // sum over the channels of their mean squares
        if !(z > 0.0) { return; }
        let lk = -0.691 + 10.0 * z.log10();
        if lk <= GATE { return; }
        self.hist[(((lk - GATE) * 10.0) as usize).min(BINS - 1)] += 1;
        self.blocks += 1;
    }

    /// Gated integrated loudness (LUFS) of what was measured, and the seconds of it above the absolute gate.
    pub(crate) fn integrated(&self) -> Option<(f64, f64)> {
        if self.blocks == 0 { return None; }
        let lk = |i: usize| GATE + (i as f64 + 0.5) / 10.0;
        let energy = |i: usize| 10f64.powf((lk(i) + 0.691) / 10.0);
        let mean = |above: f64| {
            let (mut s, mut n) = (0.0, 0u64);
            for (i, &c) in self.hist.iter().enumerate() {
                if c > 0 && lk(i) > above { s += c as f64 * energy(i); n += c as u64; }
            }
            if n == 0 { None } else { Some(-0.691 + 10.0 * (s / n as f64).log10()) }
        };
        let relative = mean(GATE)? - 10.0;
        Some((mean(relative)?, self.blocks as f64 * 0.1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine(m: &mut Meter, amp: f32, secs: f64) {
        let n = (48000.0 * secs) as usize;
        let mut d = Vec::with_capacity(n * 2);
        for i in 0..n {
            let s = amp * (2.0 * std::f64::consts::PI * 997.0 * i as f64 / 48000.0).sin() as f32;
            d.push(s); d.push(s);
        }
        for c in d.chunks(960) { m.push(c, 1.0); }
    }

    #[test]
    fn meter_reads_bs1770() {
        // 997 Hz at 0 dBFS in one channel reads -3.01 LUFS (BS.1770); in both, at -20 dBFS: -20.0
        let mut m = Meter::new();
        sine(&mut m, 0.1, 10.0);
        let (l, s) = m.integrated().unwrap();
        assert!((l + 20.0).abs() < 0.1, "{l}");
        assert!((s - 9.7).abs() < 0.2, "{s}");
        // silence is gated out (absolute gate)
        sine(&mut m, 0.0, 10.0);
        assert!((m.integrated().unwrap().0 + 20.0).abs() < 0.1);
        assert!(m.k.iter().flatten().all(|f| f.z == [0.0; 2])); // decayed to zero, not left in denormals
        // 10 s at -40 next to 10 s at -20: below the relative gate (-33), gated out too
        let mut q = Meter::new();
        sine(&mut q, 0.1, 10.0);
        sine(&mut q, 0.01, 10.0);
        assert!((q.integrated().unwrap().0 + 20.0).abs() < 0.2, "{:?}", q.integrated());
        // but -26 is counted: the mean of the two
        let mut r = Meter::new();
        sine(&mut r, 0.1, 10.0);
        sine(&mut r, 0.05, 10.0);
        let want = -0.691 + 10.0 * ((10f64.powf((-20.0 + 0.691) / 10.0) + 10f64.powf((-26.02 + 0.691) / 10.0)) / 2.0).log10();
        assert!((r.integrated().unwrap().0 - want).abs() < 0.2, "{:?} vs {want}", r.integrated());
        assert_eq!(Meter::new().integrated(), None);
    }

    #[test]
    fn other_rates() {
        // the formulas give the spec's 48 kHz coefficients
        let (s, r) = k_weighting(48000.0);
        for (x, y) in s.b.iter().chain(&s.a).chain(&r.b).chain(&r.a).zip(SHELF.b.iter().chain(&SHELF.a).chain(&RLB.b).chain(&RLB.a)) {
            assert!((x - y).abs() < 1e-6, "{x} vs {y}");
        }
        // a 44.1 kHz file: -20 dBFS 997 Hz in both channels still reads -20.0
        let mut m = Meter::for_rate(44100);
        let d: Vec<f32> = (0..441000).flat_map(|i| {
            let s = 0.1 * (2.0 * std::f64::consts::PI * 997.0 * i as f64 / 44100.0).sin() as f32;
            [s, s]
        }).collect();
        m.push(&d, 1.0);
        let (l, s) = m.integrated().unwrap();
        assert!((l + 20.0).abs() < 0.1, "{l}");
        assert!((s - 9.7).abs() < 0.2, "{s}");
    }
}
