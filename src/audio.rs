//! Original music and sound effects, synthesized at startup into WAV bytes.
//! Music is a funky E-dorian groove at 104 BPM: slap bass, clav, synth and saxophone,
//! in mood stems (base, heat, calm, tense, police) that the game crossfades.

const SR: f32 = 44100.0;

struct Rng(u32);
impl Rng {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

#[derive(Clone, Copy)]
enum Wave {
    Sine,
    Tri,
    Saw,
    Square,
}

fn osc(w: Wave, ph: f32) -> f32 {
    let p = ph.fract();
    match w {
        Wave::Sine => (p * std::f32::consts::TAU).sin(),
        Wave::Tri => 1.0 - 4.0 * (p - 0.5).abs(),
        Wave::Saw => 2.0 * p - 1.0,
        Wave::Square => if p < 0.5 { 1.0 } else { -1.0 },
    }
}

struct Buf {
    d: Vec<f32>,
    wrap: bool,
}
impl Buf {
    fn new(secs: f32, wrap: bool) -> Buf {
        Buf { d: vec![0.0; (secs * SR) as usize], wrap }
    }
    fn add(&mut self, i: usize, v: f32) {
        let n = self.d.len();
        if i < n {
            self.d[i] += v;
        } else if self.wrap {
            self.d[i % n] += v;
        }
    }
    /// Tone with exponential pitch glide f0->f1, fast attack and exponential decay.
    fn tone(&mut self, t0: f32, dur: f32, f0: f32, f1: f32, w: Wave, vol: f32) {
        let s0 = (t0 * SR) as usize;
        let n = (dur * SR) as usize;
        let mut ph = 0.0f32;
        for k in 0..n {
            let x = k as f32 / n as f32;
            let f = f0 * (f1 / f0).powf(x);
            ph += f / SR;
            let att = (k as f32 / (0.004 * SR)).min(1.0);
            let env = att * (-(x * 6.0)).exp();
            self.add(s0 + k, osc(w, ph) * env * vol);
        }
    }
    /// Filtered noise burst. mode: 0 = highpass, 1 = lowpass, 2 = bandpass.
    fn noise(&mut self, rng: &mut Rng, t0: f32, dur: f32, vol: f32, cutoff: f32, mode: u8) {
        let s0 = (t0 * SR) as usize;
        let n = (dur * SR) as usize;
        let a = (-std::f32::consts::TAU * cutoff / SR).exp();
        let (mut lp, mut lp2) = (0.0f32, 0.0f32);
        for k in 0..n {
            let x = k as f32 / n as f32;
            let r = rng.next();
            lp = lp * a + r * (1.0 - a);
            let v = match mode {
                0 => r - lp,
                1 => lp,
                _ => {
                    let hp = r - lp;
                    lp2 = lp2 * 0.6 + hp * 0.4;
                    lp2
                }
            };
            self.add(s0 + k, v * vol * (-(x * 5.0)).exp());
        }
    }
    /// Slow-swelling detuned saw pad through a sweeping one-pole lowpass.
    fn pad(&mut self, t0: f32, dur: f32, freqs: &[f32], vol: f32, bright: f32) {
        let s0 = (t0 * SR) as usize;
        let n = (dur * SR) as usize;
        let mut phs = vec![0.0f32; freqs.len() * 2];
        let mut lp = 0.0f32;
        for k in 0..n {
            let x = k as f32 / n as f32;
            let mut v = 0.0;
            for (i, f) in freqs.iter().enumerate() {
                phs[i * 2] += f * 1.004 / SR;
                phs[i * 2 + 1] += f * 0.996 / SR;
                v += osc(Wave::Saw, phs[i * 2]) + osc(Wave::Saw, phs[i * 2 + 1]);
            }
            let cut = 400.0 + bright * x;
            let a = (-std::f32::consts::TAU * cut / SR).exp();
            lp = lp * a + v * (1.0 - a);
            let env = (x / 0.2).min(1.0) * ((1.0 - x) / 0.3).min(1.0);
            self.add(s0 + k, lp * env * vol);
        }
    }
    fn echo(&mut self, delay: f32, fb: f32) {
        let dl = (delay * SR) as usize;
        let n = self.d.len();
        for _ in 0..2 {
            for i in 0..n {
                let j = (i + n - dl % n) % n;
                if i >= dl || self.wrap {
                    self.d[i] += self.d[j] * fb;
                }
            }
        }
    }
    fn wav(&self, gain: f32) -> Vec<u8> {
        let peak = self.d.iter().fold(0.0f32, |m, v| m.max(v.abs())).max(1e-6);
        let g = gain / peak;
        let samples: Vec<i16> = self.d.iter().map(|v| ((v * g).tanh() * 30000.0) as i16).collect();
        let data_len = (samples.len() * 2) as u32;
        let mut o = Vec::with_capacity(44 + data_len as usize);
        o.extend_from_slice(b"RIFF");
        o.extend_from_slice(&(36 + data_len).to_le_bytes());
        o.extend_from_slice(b"WAVEfmt ");
        o.extend_from_slice(&16u32.to_le_bytes());
        o.extend_from_slice(&1u16.to_le_bytes()); // PCM
        o.extend_from_slice(&1u16.to_le_bytes()); // mono
        o.extend_from_slice(&(SR as u32).to_le_bytes());
        o.extend_from_slice(&((SR as u32) * 2).to_le_bytes());
        o.extend_from_slice(&2u16.to_le_bytes());
        o.extend_from_slice(&16u16.to_le_bytes());
        o.extend_from_slice(b"data");
        o.extend_from_slice(&data_len.to_le_bytes());
        for s in samples {
            o.extend_from_slice(&s.to_le_bytes());
        }
        o
    }
}

fn hz(m: f32) -> f32 {
    440.0 * 2f32.powf((m - 69.0) / 12.0)
}

const TAU: f32 = std::f32::consts::TAU;

impl Buf {
    /// Sax-like lead: saw + pulse through an envelope-tracking two-pole lowpass,
    /// a scoop up into the note, delayed vibrato and a puff of breath noise.
    fn sax(&mut self, rng: &mut Rng, t0: f32, dur: f32, f: f32, vol: f32, bright: f32) {
        let s0 = (t0 * SR) as usize;
        let n = (dur * SR) as usize;
        let rel = (0.07 * SR) as usize;
        let (mut ph, mut l1, mut l2, mut bn) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        for k in 0..n + rel {
            let tt = k as f32 / SR;
            let scoop = 2f32.powf(-0.7 / 12.0 * (1.0 - (tt / 0.045).min(1.0)));
            let vib = 1.0 + 0.007 * ((tt - 0.16).max(0.0) / 0.25).min(1.0) * (TAU * 5.4 * tt).sin();
            ph += f * scoop * vib / SR;
            let p = ph.fract();
            let raw = 0.6 * (2.0 * p - 1.0) + 0.4 * if p < 0.42 { 1.0 } else { -1.0 };
            let att = (tt / 0.03).min(1.0);
            let sus = if k < n { 1.0 } else { 1.0 - (k - n) as f32 / rel as f32 };
            let swell = 0.8 + 0.2 * (tt / dur.max(0.05)).min(1.0);
            let env = att * sus * swell;
            let cut = (f * (1.8 + bright * 3.2 * env)).min(9000.0);
            let a = (-TAU * cut / SR).exp();
            l1 = l1 * a + raw * (1.0 - a);
            l2 = l2 * a + l1 * (1.0 - a);
            bn = bn * 0.65 + rng.next() * 0.35;
            let breath = bn * 0.12 * (1.0 - 0.7 * (tt / 0.09).min(1.0));
            self.add(s0 + k, (l2 + breath) * env * vol);
        }
    }
    /// Slap bass: plucked saw/sine with a snappy filter envelope; `pop` = bright octave pop.
    fn slap(&mut self, rng: &mut Rng, t0: f32, dur: f32, f: f32, vol: f32, pop: bool) {
        let s0 = (t0 * SR) as usize;
        let n = (dur * SR) as usize;
        let (mut ph, mut lp) = (0.0f32, 0.0f32);
        for k in 0..n {
            let tt = k as f32 / SR;
            ph += f / SR;
            let p = ph.fract();
            let raw = 0.55 * (2.0 * p - 1.0) + 0.45 * (p * TAU).sin();
            let cut = 220.0 + if pop { 4200.0 } else { 2000.0 } * (-tt * 28.0).exp();
            let a = (-TAU * cut / SR).exp();
            lp = lp * a + raw * (1.0 - a);
            let env = (tt / 0.003).min(1.0) * (-tt * if pop { 7.0 } else { 4.0 }).exp() * ((n - k) as f32 / (0.02 * SR)).min(1.0);
            self.add(s0 + k, lp * env * vol);
        }
        if pop {
            self.noise(rng, t0, 0.008, vol * 0.25, 5000.0, 0);
        }
    }
    /// Clav chop: narrow pulse wave per chord note, bright then quickly damped.
    fn clav(&mut self, t0: f32, dur: f32, freqs: &[f32], vol: f32) {
        let s0 = (t0 * SR) as usize;
        let n = (dur * SR) as usize;
        let mut phs = vec![0.0f32; freqs.len()];
        let mut lp = 0.0f32;
        for k in 0..n {
            let tt = k as f32 / SR;
            let mut v = 0.0;
            for (i, f) in freqs.iter().enumerate() {
                phs[i] += f / SR;
                v += if phs[i].fract() < 0.22 { 1.0 } else { -0.28 };
            }
            let cut = 700.0 + 5000.0 * (-tt * 22.0).exp();
            let a = (-TAU * cut / SR).exp();
            lp = lp * a + v * (1.0 - a);
            let env = (tt / 0.002).min(1.0) * (-tt * 16.0).exp();
            self.add(s0 + k, lp * env * vol);
        }
    }
    /// Electric-piano chord: sine tines with a bell attack and slow tremolo.
    fn ep(&mut self, t0: f32, dur: f32, freqs: &[f32], vol: f32) {
        let s0 = (t0 * SR) as usize;
        let n = (dur * SR) as usize;
        for k in 0..n {
            let tt = k as f32 / SR;
            let mut v = 0.0;
            for f in freqs {
                let ph = f * tt * TAU;
                v += ph.sin() + 0.35 * (ph * 2.0).sin() * (-tt * 7.0).exp() + 0.18 * (ph * 3.0 + 0.3).sin() * (-tt * 14.0).exp();
            }
            let env = (tt / 0.004).min(1.0) * (-tt * 1.6).exp() * ((n - k) as f32 / (0.05 * SR)).min(1.0);
            let trem = 1.0 + 0.12 * (TAU * 4.5 * tt).sin();
            self.add(s0 + k, v * env * trem * vol);
        }
    }
    /// Brass stab: detuned saw chord with a fast filter swell.
    fn brass(&mut self, t0: f32, dur: f32, freqs: &[f32], vol: f32) {
        let s0 = (t0 * SR) as usize;
        let n = (dur * SR) as usize;
        let mut phs = vec![0.0f32; freqs.len() * 2];
        let mut lp = 0.0f32;
        for k in 0..n {
            let tt = k as f32 / SR;
            let mut v = 0.0;
            for (i, f) in freqs.iter().enumerate() {
                phs[i * 2] += f * 1.003 / SR;
                phs[i * 2 + 1] += f * 0.997 / SR;
                v += osc(Wave::Saw, phs[i * 2]) + osc(Wave::Saw, phs[i * 2 + 1]);
            }
            let cut = 500.0 + 3500.0 * (tt / 0.03).min(1.0) * (-tt * 6.0).exp();
            let a = (-TAU * cut / SR).exp();
            lp = lp * a + v * (1.0 - a);
            let env = (tt / 0.01).min(1.0) * ((n - k) as f32 / (0.03 * SR)).min(1.0);
            self.add(s0 + k, lp * env * vol);
        }
    }
}

/// How many sounds `city` makes, and which of them play all the time (at a volume that follows the place).
pub const CITY_N: usize = 13;
pub fn loops(kind: usize) -> bool {
    !matches!(kind, 3 | 4 | 12)
}

impl Buf {
    /// A short pure whistle gliding from f0 to f1, soft at both ends.
    fn chirp(&mut self, t0: f32, dur: f32, f0: f32, f1: f32, vol: f32) {
        let (s0, n) = ((t0 * SR) as usize, (dur * SR) as usize);
        let mut ph = 0.0f32;
        for k in 0..n {
            let x = k as f32 / n as f32;
            ph += (f0 + (f1 - f0) * x) / SR;
            self.add(s0 + k, osc(Wave::Sine, ph) * (x * std::f32::consts::PI).sin().powi(2) * vol);
        }
    }
}
/// A noise loop without a seam. `f` mixes it from the time in seconds and three colours of noise: soft, sharp and deep.
fn hiss(rng: &mut Rng, secs: f32, f: impl Fn(f32, (f32, f32, f32)) -> f32) -> Buf {
    let (len, over) = ((secs * SR) as usize, (0.5 * SR) as usize);
    let (mut lo, mut deep, mut low) = (0.0f32, 0.0f32, 0.0f32);
    let raw: Vec<f32> = (0..len + over)
        .map(|i| {
            let r = rng.next();
            lo += (r - lo) * 0.12;
            low += (r - low) * 0.012;
            deep += (low - deep) * 0.02;
            f((i % len) as f32 / SR, (lo, r - lo, (deep * 9.0).clamp(-1.0, 1.0)))
        })
        .collect();
    let mut b = Buf::new(secs, true);
    for i in 0..len {
        let k = (i as f32 / over as f32).min(1.0);
        b.d[i] = if i < over { raw[i] * k.sqrt() + raw[len + i] * (1.0 - k).sqrt() } else { raw[i] };
    }
    b
}

/// How loud each loop is here and now: `(x, y)` is the middle of the view, `z` the zoom, `night` 0 to 1,
/// `train` where the front of the train is. The fair (1) and the helicopter (2) are left to the caller.
pub fn beds(x: f32, y: f32, z: f32, night: f32, wx: &crate::weather::Weather, train: f32) -> [f32; CITY_N] {
    use crate::areas::{area_of, is_city, AK, AREAS};
    use crate::defs::{biome, RAIL_Y, ROAD};
    let mut out = [0.0; CITY_N];
    // closer to the ground everything is louder
    let near = (0.35 + 0.65 * (z / 1.2)).clamp(0.4, 1.0);
    // what lies around the view, counted over a few blocks so nothing cuts off at a border
    let (mut n, mut town, mut wood, mut wet, mut sea, mut bare) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for j in -2..=2 {
        for i in -2..=2 {
            let (px, py) = (x + i as f32 * 210.0, y + j as f32 * 210.0);
            let (bx, by) = ((px / ROAD).floor() as i32, (py / ROAD).floor() as i32);
            n += 1.0;
            if is_city(bx, by) {
                town += 1.0;
                continue;
            }
            match AREAS[area_of(bx, by)].kind {
                AK::Swamp | AK::Delta => wet += 1.0,
                AK::Beach | AK::Cove => sea += 1.0,
                AK::Canyon | AK::Dust | AK::Mountain | AK::Frost | AK::Mine => bare += 1.0,
                _ => wood += 1.0,
            }
        }
    }
    let share = |v: f32| (v / n).sqrt();
    let calm = (1.0 - wx.fall) * (1.0 - 0.6 * wx.wind);
    let day = 1.0 - night;
    let green = share(wood + wet * 0.7 + sea * 0.3) * match biome() { 1 => 0.4, 2 => 0.35, _ => 1.0 };
    out[0] = 0.22 * wx.rain;
    out[5] = 0.11 * green * day * calm * near;
    out[6] = 0.07 * share(wood + wet + bare * 0.4) * night * calm * near * if biome() == 2 { 0.0 } else { 1.0 };
    out[7] = 0.13 * share(wet) * (0.35 + 0.65 * night) * near * if matches!(biome(), 1 | 2) { 0.0 } else { 1.0 };
    out[8] = 0.17 * share(sea) * near;
    out[9] = 0.13 * share(town) * (0.65 + 0.35 * day) * near;
    out[10] = (0.24 * wx.wind.max(0.8 * wx.sand) + 0.07 * share(bare)) * (0.8 + 0.2 * near);
    let gap = (x - train).max(train - 500.0 - x).max(0.0).hypot(y - RAIL_Y);
    out[11] = 0.2 * (1.0 - gap / 1100.0).max(0.0).powi(2) * near;
    out
}

const STEP: f32 = 60.0 / 104.0 / 4.0; // one 16th note at 104 BPM
const BARS: usize = 8;
// E dorian funk vamp: Em7 Em7 A9 A9 | Em7 Em7 Gmaj7 A9
const ROOTS: [f32; BARS] = [40.0, 40.0, 45.0, 45.0, 40.0, 40.0, 43.0, 45.0];
const SCALE: [f32; 8] = [0.0, 2.0, 3.0, 5.0, 7.0, 9.0, 10.0, 12.0];

fn chord(bar: usize) -> &'static [f32] {
    match ROOTS[bar] as i32 {
        40 => &[0.0, 3.0, 7.0, 10.0, 14.0],
        43 => &[0.0, 4.0, 7.0, 11.0, 14.0],
        _ => &[0.0, 4.0, 7.0, 10.0, 14.0],
    }
}
/// 16th-note time with a little funk swing on the off 16ths.
fn at(bar: usize, st: usize) -> f32 {
    (bar * 16 + st) as f32 * STEP + if st % 2 == 1 { STEP * 0.14 } else { 0.0 }
}

pub fn music_len() -> f32 {
    STEP * 16.0 * BARS as f32
}

// slap bass groove: (step, semitones over root, pop, length in steps)
const BASS: [(usize, f32, bool, f32); 10] = [
    (0, 0.0, false, 1.5), (3, 0.0, false, 0.7), (4, 12.0, true, 0.8), (6, 0.0, false, 1.0), (7, 10.0, false, 0.7),
    (8, 0.0, false, 1.0), (10, 7.0, false, 0.8), (11, 12.0, true, 0.8), (13, 0.0, false, 0.6), (14, 10.0, false, 0.8),
];
// the sax hook over bars 4-7: (bar, step, midi, steps)
const SAX_HOOK: [(usize, usize, f32, f32); 26] = [
    (4, 0, 71.0, 2.0), (4, 2, 74.0, 1.0), (4, 3, 76.0, 3.0), (4, 7, 74.0, 1.0), (4, 8, 71.0, 2.0), (4, 10, 69.0, 1.0), (4, 11, 67.0, 2.0), (4, 14, 64.0, 2.0),
    (5, 0, 67.0, 1.0), (5, 1, 69.0, 1.0), (5, 2, 70.0, 1.0), (5, 3, 71.0, 4.0), (5, 8, 74.0, 2.0), (5, 10, 71.0, 2.0), (5, 12, 69.0, 3.0),
    (6, 0, 74.0, 2.0), (6, 2, 76.0, 2.0), (6, 4, 79.0, 4.0), (6, 9, 78.0, 1.0), (6, 10, 76.0, 2.0), (6, 12, 74.0, 4.0),
    (7, 0, 73.0, 2.0), (7, 2, 71.0, 2.0), (7, 4, 69.0, 6.0), (7, 12, 67.0, 1.0), (7, 14, 71.0, 2.0),
];
// a synth call on bars 0-3 that the sax answers
const SYN_CALL: [(usize, usize, f32, f32); 11] = [
    (0, 2, 76.0, 1.0), (0, 3, 79.0, 1.0), (0, 4, 81.0, 2.0), (0, 8, 79.0, 1.0), (0, 10, 76.0, 2.0),
    (1, 12, 74.0, 1.0), (1, 13, 76.0, 3.0),
    (2, 2, 76.0, 1.0), (2, 3, 79.0, 1.0), (2, 4, 81.0, 2.0), (3, 12, 79.0, 3.0),
];

/// v8: the base stem is now a 32-bar arrangement of the same song, so it takes 74 s to repeat:
/// A is the groove as written, B varies the bass and improvises on the sax hook, C is a
/// breakdown that builds back up, D is the full band with brass and a higher hook.
pub const SECTIONS: usize = 4;
pub fn base_len() -> f32 {
    music_len() * SECTIONS as f32
}

/// Base stem: four-on-the-floor funk. Kick, claps, open hats, slap bass, clav chops,
/// a square-synth call and a saxophone hook answering it.
pub fn music_base() -> Vec<u8> {
    let mut b = Buf::new(base_len(), true);
    let mut rng = Rng(0x1234567);
    for sec in 0..SECTIONS {
        base_section(&mut b, &mut rng, sec);
    }
    b.echo(STEP * 3.0, 0.16);
    b.wav(0.9)
}

/// Nudge a melody note to a neighbouring E-dorian scale tone now and then.
fn wander(rng: &mut Rng, m: f32, amt: f32) -> f32 {
    if (rng.next() + 1.0) * 0.5 > amt {
        return m;
    }
    let rel = ((m - 52.0) as i32).rem_euclid(12) as f32;
    let i = SCALE.iter().position(|&x| x == rel).unwrap_or(0) as i32;
    let j = (i + if rng.next() > 0.0 { 1 } else { -1 }).clamp(0, 7) as usize;
    m - rel + SCALE[j]
}

fn base_section(b: &mut Buf, rng: &mut Rng, sec: usize) {
    let o = sec * BARS; // bar offset of this section
    let breakdown = sec == 2;
    for bar in 0..BARS {
        let r = ROOTS[bar];
        let nr = ROOTS[(bar + 1) % BARS];
        let ab = o + bar;
        for st in 0..16 {
            let t = at(ab, st);
            let kick = if breakdown && bar < 4 { st == 0 || st == 8 } else { st % 4 == 0 };
            if kick {
                b.tone(t, 0.3, 130.0, 45.0, Wave::Sine, 0.95);
            }
            if (st == 4 || st == 12) && !(breakdown && bar < 2) {
                b.noise(rng, t, 0.16, 0.5, 1700.0, 2);
                b.noise(rng, t + 0.01, 0.12, 0.3, 2600.0, 2);
            }
            if st == 15 && bar % 2 == 1 {
                b.noise(rng, t, 0.06, 0.15, 1500.0, 2); // ghost snare
            }
            // build-up snare roll at the end of the breakdown
            if breakdown && bar == 7 && st % 2 == 0 {
                b.noise(rng, t, 0.08, 0.15 + 0.03 * st as f32, 1800.0, 2);
            }
            if !(breakdown && bar < 4) {
                if st % 4 == 2 {
                    b.noise(rng, t, 0.16, 0.13, 7000.0, 0);
                } else {
                    b.noise(rng, t, 0.025, if st % 2 == 0 { 0.09 } else { 0.05 }, 8000.0, 0);
                }
            }
            for &(bs, iv, pop, len) in BASS.iter() {
                if bs == st {
                    // B and D add octave jumps and ghost notes to the same groove
                    let iv = if (sec == 1 || sec == 3) && !pop && rng.next() > 0.55 { iv + 12.0 } else { iv };
                    b.slap(rng, t, len * STEP, hz(r + iv), if pop { 0.32 } else { 0.5 }, pop);
                }
            }
            if (sec == 1 || sec == 3) && (st == 9 || st == 2) && rng.next() > 0.2 {
                b.slap(rng, t, 0.4 * STEP, hz(r + 7.0), 0.22, false);
            }
            if st == 15 {
                b.slap(rng, t, 0.6 * STEP, hz(nr - 1.0), 0.35, false); // chromatic walk-up
            }
            if [2, 5, 10, 13].contains(&st) {
                let ch: Vec<f32> = chord(bar).iter().skip(1).map(|i| hz(r + 24.0 + i)).collect();
                b.clav(t, 0.13, &ch, if breakdown { 0.08 } else { 0.06 });
            }
        }
        if breakdown {
            let ch: Vec<f32> = chord(bar).iter().map(|i| hz(r + 12.0 + i)).collect();
            b.ep(at(ab, 0), STEP * 14.0, &ch, 0.04);
        }
        if sec == 3 {
            let ch: Vec<f32> = chord(bar).iter().take(4).map(|i| hz(r + 24.0 + i)).collect();
            b.brass(at(ab, 6), STEP * 1.2, &ch, 0.035);
            if bar % 2 == 1 {
                b.brass(at(ab, 14), STEP * 0.8, &ch, 0.035);
            }
        }
        for &(cb, st, m, len) in SYN_CALL.iter() {
            if cb == bar {
                let m = if sec == 1 { wander(rng, m, 0.4) } else { m };
                b.tone(at(ab, st), len * STEP * 1.3, hz(m), hz(m), Wave::Square, 0.05);
                b.tone(at(ab, st), len * STEP * 1.3, hz(m) * 1.006, hz(m) * 1.006, Wave::Saw, 0.03);
            }
        }
        if !breakdown {
            for &(sb, st, m, len) in SAX_HOOK.iter() {
                if sb == bar {
                    let (m, amt) = match sec {
                        1 => (wander(rng, m, 0.45), 0.75),
                        3 => (wander(rng, m, 0.25) + if bar >= 6 { 12.0 } else { 0.0 }, 0.95),
                        _ => (m, 0.8),
                    };
                    b.sax(rng, at(ab, st), len * STEP * 0.95, hz(m), 0.2, amt);
                }
            }
            // short improvised answer phrases in B and D
            if (sec == 1 || sec == 3) && bar < 4 && bar % 2 == 1 {
                let mut m = 71.0;
                for k in 0..5 {
                    m = wander(rng, m + if k % 2 == 0 { 2.0 } else { -3.0 }, 0.9).clamp(62.0, 81.0);
                    b.sax(rng, at(ab, 4 + k * 2), STEP * 1.8, hz(m), 0.16, 0.9);
                }
            }
        }
    }
}

/// v8 raid stem: the same song driven hard. Pounding kicks and toms, a distorted bass on
/// straight 8ths and brass stabs. Faded in the moment a raid's title card hits.
pub fn music_raid() -> Vec<u8> {
    let mut b = Buf::new(music_len(), true);
    let mut rng = Rng(0x4A1D);
    for bar in 0..BARS {
        let r = ROOTS[bar];
        for st in 0..16 {
            let t = at(bar, st);
            if st % 4 == 0 || st == 3 || st == 11 {
                b.tone(t, 0.25, 150.0, 40.0, Wave::Sine, 1.0);
            }
            if st == 4 || st == 12 {
                b.noise(&mut rng, t, 0.2, 0.7, 1500.0, 2);
            }
            if st % 2 == 0 {
                // gritty bass: square through a fast filter, clipped later by tanh
                b.tone(t, STEP * 1.7, hz(r - 12.0 + if st % 8 == 6 { 12.0 } else { 0.0 }), hz(r - 12.0), Wave::Square, 0.32);
            }
            if bar % 2 == 1 && st >= 12 {
                b.tone(t, 0.15, 180.0 - (st - 12) as f32 * 25.0, 90.0, Wave::Sine, 0.45); // tom fill
            }
            b.noise(&mut rng, t, 0.02, 0.07, 9000.0, 0);
        }
        let ch: Vec<f32> = chord(bar).iter().take(4).map(|i| hz(r + 12.0 + i)).collect();
        for st in [0usize, 3, 6] {
            b.brass(at(bar, st), STEP * 1.4, &ch, 0.06);
        }
        if bar == 7 {
            b.noise(&mut rng, at(bar, 0), STEP * 16.0, 0.12, 2500.0, 0); // riser into the loop
        }
    }
    b.echo(STEP * 2.0, 0.12);
    b.wav(0.95)
}

/// Heat stem: congas, cowbell, brass stabs and a hot sax riff. Layered during fights.
pub fn music_heat() -> Vec<u8> {
    let mut b = Buf::new(music_len(), true);
    let mut rng = Rng(0xBEEF);
    let riff: [(usize, f32, f32); 8] = [(0, 76.0, 1.0), (1, 79.0, 1.0), (2, 81.0, 1.0), (3, 83.0, 2.0), (6, 81.0, 1.0), (7, 79.0, 1.0), (8, 76.0, 2.0), (11, 74.0, 3.0)];
    for bar in 0..BARS {
        let r = ROOTS[bar];
        for st in 0..16 {
            let t = at(bar, st);
            if [0, 3, 6, 10, 11, 14].contains(&st) {
                let hi = st % 3 == 0;
                b.tone(t, 0.18, if hi { 330.0 } else { 220.0 }, if hi { 300.0 } else { 196.0 }, Wave::Sine, 0.22);
            }
            if st % 4 == 0 || st == 7 {
                b.tone(t, 0.07, 562.0, 560.0, Wave::Square, 0.05);
                b.tone(t, 0.07, 845.0, 842.0, Wave::Square, 0.04);
            }
            b.noise(&mut rng, t, 0.02, 0.06, 9000.0, 0);
            if bar % 4 == 3 && st >= 12 {
                b.noise(&mut rng, t, 0.08, 0.25, 1800.0, 2); // snare fill
            }
        }
        // brass hits on the "and" of 2 and on 4
        let ch: Vec<f32> = chord(bar).iter().take(4).map(|i| hz(r + 24.0 + i)).collect();
        b.brass(at(bar, 6), STEP * 1.2, &ch, 0.05);
        b.brass(at(bar, 12), STEP * 0.9, &ch, 0.05);
        if bar % 2 == 1 {
            for (st, m, len) in riff {
                b.sax(&mut rng, at(bar, st), len * STEP * 0.9, hz(m - if bar >= 4 { 2.0 } else { 0.0 }), 0.2, 1.0);
            }
        }
        if bar % 4 == 3 {
            b.noise(&mut rng, at(bar, 0), STEP * 16.0, 0.08, 1200.0, 2);
        }
    }
    b.echo(STEP * 2.0, 0.15);
    b.wav(0.8)
}

pub fn sfx(kind: u8) -> Vec<u8> {
    let mut rng = Rng(0xACE + kind as u32);
    let mut b = Buf::new(if kind >= 10 { 2.6 } else { 0.9 }, false);
    match kind {
        0 => { b.noise(&mut rng, 0.0, 0.09, 0.6, 2000.0, 0); b.tone(0.0, 0.07, 220.0, 90.0, Wave::Square, 0.25); }
        1 => { b.noise(&mut rng, 0.0, 0.07, 0.7, 500.0, 1); b.tone(0.0, 0.1, 140.0, 60.0, Wave::Sine, 0.6); }
        2 => { b.noise(&mut rng, 0.0, 0.8, 1.0, 600.0, 1); b.tone(0.0, 0.6, 90.0, 30.0, Wave::Sine, 0.9); }
        3 => { b.tone(0.0, 0.04, 900.0, 900.0, Wave::Square, 0.4); }
        4 => { b.tone(0.0, 0.12, 180.0, 180.0, Wave::Square, 0.4); b.tone(0.1, 0.15, 140.0, 140.0, Wave::Square, 0.4); }
        5 => { for i in 0..3 { b.noise(&mut rng, i as f32 * 0.09, 0.06, 0.6, 2500.0, 0); } }
        6 => { for (i, f) in [523.0, 659.0, 784.0].iter().enumerate() { b.tone(i as f32 * 0.07, 0.25, *f, *f, Wave::Tri, 0.5); } }
        7 => { b.tone(0.0, 0.12, 1318.0, 1318.0, Wave::Square, 0.3); b.tone(0.08, 0.35, 1760.0, 1760.0, Wave::Square, 0.3); }
        8 => { b.tone(0.0, 0.35, 400.0, 1200.0, Wave::Sine, 0.5); }
        9 => { for i in 0..2 { b.tone(i as f32 * 0.25, 0.2, 880.0, 660.0, Wave::Saw, 0.35); } }
        10 => {
            // riser: noise sweeping up plus a climbing saw, 1.4 s, ends right on the impact
            let n = (1.4 * SR) as usize;
            let mut lp = 0.0f32;
            let mut ph = 0.0f32;
            for k in 0..n {
                let x = k as f32 / n as f32;
                let cut = 300.0 + 6000.0 * x * x;
                let a = (-TAU * cut / SR).exp();
                lp = lp * a + rng.next() * (1.0 - a);
                ph += (110.0 * 2f32.powf(x * 3.0)) / SR;
                b.add(k, (lp * 0.6 + osc(Wave::Saw, ph) * 0.25) * x * x);
            }
        }
        _ => {
            // impact: sub drop, crash and a big brass chord
            b.tone(0.0, 1.4, 90.0, 28.0, Wave::Sine, 1.0);
            b.noise(&mut rng, 0.0, 1.6, 0.6, 5000.0, 0);
            b.noise(&mut rng, 0.0, 0.3, 0.8, 400.0, 1);
            b.brass(0.0, 1.2, &[hz(40.0), hz(47.0), hz(52.0), hz(55.0), hz(59.0)], 0.12);
        }
    }
    b.wav(0.8)
}

/// Calm stem: late-night electric piano and a mellow, breathy sax line.
pub fn music_calm() -> Vec<u8> {
    let mut b = Buf::new(music_len(), true);
    let mut rng = Rng(0xCA1A);
    let line: [(usize, usize, f32, f32); 10] = [
        (0, 4, 67.0, 6.0), (0, 12, 71.0, 4.0), (1, 2, 69.0, 10.0),
        (2, 4, 73.0, 6.0), (3, 0, 71.0, 8.0), (4, 4, 64.0, 4.0), (4, 8, 67.0, 8.0),
        (5, 4, 69.0, 10.0), (6, 2, 71.0, 6.0), (7, 0, 69.0, 12.0),
    ];
    for bar in 0..BARS {
        let r = ROOTS[bar];
        let ch: Vec<f32> = chord(bar).iter().map(|i| hz(r + 12.0 + i)).collect();
        b.ep(at(bar, 0), STEP * 7.0, &ch, 0.04);
        b.ep(at(bar, 10), STEP * 6.0, &ch[1..], 0.03);
        for st in [4usize, 12] {
            b.noise(&mut rng, at(bar, st), 0.12, 0.05, 2500.0, 2); // brushes
        }
        for &(lb, st, m, len) in line.iter() {
            if lb == bar {
                b.sax(&mut rng, at(bar, st), len * STEP, hz(m - 12.0), 0.22, 0.25);
            }
        }
    }
    b.echo(STEP * 6.0, 0.3);
    b.wav(0.7)
}

/// Tense stem: wah-scratch guitar, pulsing octave bass and a ticking clav, for when the heat is on.
pub fn music_tense() -> Vec<u8> {
    let mut b = Buf::new(music_len(), true);
    let mut rng = Rng(0x7E45E);
    for bar in 0..BARS {
        let r = ROOTS[bar];
        for st in 0..16 {
            let t = at(bar, st);
            // chicken-scratch: muted noise through a sweeping band
            let wah = 900.0 + 1600.0 * (0.5 + 0.5 * ((st as f32 / 16.0 + bar as f32 * 0.5) * TAU).sin());
            b.noise(&mut rng, t, 0.05, if st % 4 == 2 { 0.22 } else { 0.1 }, wah, 2);
            if st % 2 == 0 {
                let m = r + if st % 4 == 0 { 0.0 } else { 12.0 };
                b.slap(&mut rng, t, STEP * 0.8, hz(m), 0.3, false);
            }
            if st % 8 == 6 {
                let ch: Vec<f32> = chord(bar).iter().skip(1).take(3).map(|i| hz(r + 24.0 + i)).collect();
                b.clav(t, 0.1, &ch, 0.05);
            }
        }
        if bar % 4 == 3 {
            b.noise(&mut rng, at(bar, 8), STEP * 8.0, 0.06, 3000.0, 0);
        }
    }
    b.echo(STEP * 3.0, 0.18);
    b.wav(0.7)
}

/// Police stem: two-tone wail and a marching snare, layered while cops raid you.
pub fn music_police() -> Vec<u8> {
    let mut b = Buf::new(music_len(), true);
    let mut rng = Rng(0xC0B5);
    for bar in 0..BARS {
        let t0 = (bar * 16) as f32 * STEP;
        // a siren-like wail that rises and falls over two beats each
        for k in 0..2 {
            let ts = t0 + k as f32 * STEP * 8.0;
            b.tone(ts, STEP * 4.0, 660.0, 880.0, Wave::Tri, 0.06);
            b.tone(ts + STEP * 4.0, STEP * 4.0, 880.0, 660.0, Wave::Tri, 0.06);
        }
        for st in 0..16 {
            let t = t0 + st as f32 * STEP;
            if st % 4 == 0 || (st >= 13) {
                b.noise(&mut rng, t, 0.1, if st % 4 == 0 { 0.35 } else { 0.18 }, 1800.0, 2);
            }
            if st % 8 == 0 {
                b.tone(t, 0.3, 90.0, 45.0, Wave::Sine, 0.6);
            }
        }
    }
    b.echo(STEP * 2.0, 0.15);
    b.wav(0.75)
}

/// Sounds of the city, all synthesized: 0 rain (loop), 1 fairground organ (loop), 2 helicopter (loop),
/// 3 thunder, 4 car horn. Then the beds for each sort of place, all loops: 5 birdsong, 6 crickets, 7 frogs, 8 waves,
/// 9 city murmur, 10 wind, 11 the train. 12 is a siren far away.
pub fn city(kind: u8) -> Vec<u8> {
    let mut rng = Rng(0xC17 + kind as u32);
    match kind {
        0 => {
            // steady hiss with a scatter of drops, faded into itself so the loop has no seam
            let (len, over) = ((6.0 * SR) as usize, (0.5 * SR) as usize);
            let (mut lo, mut hi) = (0.0f32, 0.0f32);
            let raw: Vec<f32> = (0..len + over).map(|_| {
                let r = rng.next();
                lo += (r - lo) * 0.35;
                hi += (lo - hi) * 0.03;
                (lo - hi) * 0.5
            }).collect();
            let mut b = Buf::new(6.0, true);
            for i in 0..len {
                let k = (i as f32 / over as f32).min(1.0);
                b.d[i] = if i < over { raw[i] * k.sqrt() + raw[len + i] * (1.0 - k).sqrt() } else { raw[i] };
            }
            for _ in 0..240 {
                let t0 = (rng.next() * 0.5 + 0.5) * 5.9;
                let f = 900.0 + (rng.next() + 1.0) * 900.0;
                b.tone(t0, 0.03, f, f * 0.6, Wave::Sine, 0.09);
            }
            b.wav(0.6)
        }
        1 => {
            // a little waltz of its own on a steam organ: oom-pah-pah under a lilting tune
            let beat = 0.34;
            let mut b = Buf::new(beat * 48.0, true);
            let roots = [48.0, 48.0, 55.0, 55.0, 53.0, 48.0, 55.0, 48.0, 57.0, 53.0, 50.0, 55.0, 48.0, 53.0, 55.0, 48.0f32];
            let tune: [[f32; 3]; 16] = [
                [76.0, 79.0, 84.0], [83.0, 79.0, 0.0], [74.0, 77.0, 83.0], [81.0, 79.0, 0.0],
                [81.0, 77.0, 72.0], [76.0, 79.0, 0.0], [77.0, 74.0, 71.0], [72.0, 0.0, 0.0],
                [84.0, 81.0, 76.0], [77.0, 81.0, 0.0], [78.0, 81.0, 86.0], [83.0, 79.0, 0.0],
                [76.0, 79.0, 84.0], [81.0, 84.0, 81.0], [79.0, 77.0, 74.0], [72.0, 0.0, 0.0],
            ];
            let mut pipe = |t0: f32, dur: f32, f: f32, vol: f32| {
                let (s0, n) = ((t0 * SR) as usize, (dur * SR) as usize);
                let mut ph = 0.0f32;
                for k in 0..n {
                    let s = k as f32 / SR;
                    ph += f * (1.0 + 0.006 * (s * 36.0).sin()) / SR;
                    let env = (s / 0.015).min(1.0) * ((n - k) as f32 / (0.05 * SR)).min(1.0);
                    let v = osc(Wave::Sine, ph) + 0.45 * osc(Wave::Sine, ph * 2.0) + 0.3 * osc(Wave::Sine, ph * 3.0) + 0.12 * osc(Wave::Sine, ph * 4.0);
                    b.add(s0 + k, v * env * vol);
                }
            };
            for (bar, r) in roots.iter().enumerate() {
                let t = bar as f32 * 3.0 * beat;
                pipe(t, beat * 0.8, hz(*r - 12.0), 0.3);
                let third = if matches!(*r as i32, 57 | 50) && bar != 10 { 3.0 } else { 4.0 };
                for q in [1.0, 2.0] {
                    for i in [0.0, third, 7.0] {
                        pipe(t + q * beat, beat * 0.4, hz(r + 12.0 + i), 0.09);
                    }
                }
                for (q, m) in tune[bar].iter().enumerate() {
                    if *m > 0.0 {
                        let long = q == 1 && tune[bar][2] == 0.0;
                        pipe(t + q as f32 * beat, beat * if long || bar % 8 == 7 { 1.8 } else { 0.85 }, hz(*m), 0.22);
                    }
                }
            }
            b.echo(0.17, 0.2);
            b.wav(0.6)
        }
        2 => {
            // blades: eleven thumps a second over a low whine, with a whole number of cycles in the loop
            let mut b = Buf::new(2.0, true);
            for i in 0..22 {
                b.noise(&mut rng, i as f32 / 11.0, 0.08, 0.9, 300.0, 1);
                b.tone(i as f32 / 11.0, 0.07, 75.0, 45.0, Wave::Sine, 0.5);
            }
            for i in 0..b.d.len() {
                let s = i as f32 / SR;
                b.d[i] += 0.04 * osc(Wave::Saw, s * 220.0) * (0.7 + 0.3 * osc(Wave::Sine, s * 11.0));
            }
            b.wav(0.6)
        }
        3 => {
            // a crack, then rumbling that rolls away
            let mut b = Buf::new(5.5, false);
            b.noise(&mut rng, 0.0, 0.5, 0.5, 1800.0, 1);
            b.noise(&mut rng, 0.02, 4.8, 2.6, 110.0, 1);
            for i in 0..6 {
                let t0 = 0.3 + i as f32 * 0.5 + rng.next() * 0.18;
                b.noise(&mut rng, t0, 1.6, 1.9 - i as f32 * 0.25, 90.0 + i as f32 * 12.0, 1);
            }
            b.wav(0.8)
        }
        5 => {
            // four or five birds, each with its own little phrase, over next to nothing
            let mut b = Buf::new(16.0, true);
            for (who, f0, vol) in [(0usize, 2600.0f32, 0.22f32), (1, 3400.0, 0.16), (2, 2050.0, 0.2), (3, 4100.0, 0.09), (4, 3000.0, 0.13)] {
                let mut t0 = (rng.next() + 1.0) * 1.6;
                while t0 < 15.0 {
                    for k in 0..3 + who % 3 {
                        let f = f0 * (1.0 + 0.10 * rng.next());
                        let at = t0 + k as f32 * [0.16, 0.11, 0.24, 0.08, 0.14][who];
                        match who {
                            0 => b.chirp(at, 0.12, f, f * 1.25, vol),
                            1 => b.chirp(at, 0.07, f * 1.2, f * 0.85, vol),
                            2 => b.chirp(at, 0.2, f, f * 0.92, vol),
                            _ => b.chirp(at, 0.05, f, f * 1.1, vol),
                        }
                    }
                    t0 += 2.2 + (rng.next() + 1.0) * 1.9;
                }
            }
            b.echo(0.21, 0.18);
            b.wav(0.5)
        }
        6 => {
            // two crickets a little out of step, and one a long way off
            let mut b = Buf::new(8.0, true);
            for (f, gap, vol) in [(4300.0f32, 0.5f32, 0.2f32), (4650.0, 0.8, 0.13), (3900.0, 0.4, 0.06)] {
                for i in 0..(8.0 / gap) as usize {
                    for q in 0..3 {
                        b.chirp(i as f32 * gap + q as f32 * 0.045, 0.036, f, f * 0.99, vol);
                    }
                }
            }
            b.wav(0.4)
        }
        7 => {
            // frogs: a buzzing croak that slides up, in no hurry
            let mut b = Buf::new(12.0, true);
            for (f, vol) in [(118.0f32, 0.5f32), (152.0, 0.34), (92.0, 0.42)] {
                let mut t0 = (rng.next() + 1.0) * 1.2;
                while t0 < 11.0 {
                    for k in 0..2 {
                        let (s0, n) = (((t0 + k as f32 * 0.3) * SR) as usize, (0.2 * SR) as usize);
                        let mut lp = 0.0f32;
                        for i in 0..n {
                            let (s, x) = (i as f32 / SR, i as f32 / n as f32);
                            let v = osc(Wave::Saw, s * f * (1.0 + 0.25 * x)) * (0.55 + 0.45 * osc(Wave::Square, s * 31.0));
                            lp += (v - lp) * 0.12;
                            b.add(s0 + i, lp * vol * (x * std::f32::consts::PI).sin());
                        }
                    }
                    t0 += 1.7 + (rng.next() + 1.0) * 1.5;
                }
            }
            b.echo(0.13, 0.15);
            b.wav(0.5)
        }
        8 => {
            // surf: three slow swells of soft noise, each one hissing as it runs back
            hiss(&mut rng, 12.0, |s, n| {
                let w = (s / 4.0).fract();
                let up = (w / 0.35).min(1.0) * ((1.0 - w) / 0.65).min(1.0);
                n.0 * 0.5 * (0.18 + 0.8 * up * up) + n.1 * 0.10 * ((w - 0.35) / 0.2).clamp(0.0, 1.0) * ((1.0 - w) / 0.45).clamp(0.0, 1.0)
            })
            .wav(0.6)
        }
        9 => {
            // a big city from a few streets away: rumble, tyres going by, a word of machinery
            let mut b = hiss(&mut rng, 14.0, |s, n| {
                let pass = |at: f32, w: f32| (1.0 - ((s - at) / w).powi(2)).max(0.0).powi(2);
                n.2 * 0.9 + n.0 * (0.05 + 0.10 * pass(3.0, 1.6) + 0.13 * pass(7.4, 1.3) + 0.09 * pass(11.3, 1.5))
            });
            for i in 0..b.d.len() {
                let s = i as f32 / SR;
                b.d[i] += 0.012 * (osc(Wave::Sine, s * 55.0) + 0.6 * osc(Wave::Sine, s * 82.5)) * (1.0 + 0.4 * osc(Wave::Sine, s / 7.0));
            }
            b.wav(0.55)
        }
        10 => {
            // wind: noise whose colour and strength rise and fall
            hiss(&mut rng, 12.0, |s, n| {
                let g = 0.55 + 0.28 * (s / 12.0 * TAU * 2.0).sin() + 0.17 * (s / 12.0 * TAU * 5.0 + 1.0).sin();
                n.2 * 0.9 * g + n.0 * 0.22 * g * g
            })
            .wav(0.6)
        }
        11 => {
            // a goods train: rumble, and the clack of eight wheels over a joint
            let mut b = hiss(&mut rng, 4.0, |_, n| n.2 * 0.8 + n.0 * 0.04);
            for i in 0..8 {
                for (d, v) in [(0.0, 0.5), (0.11, 0.36)] {
                    b.noise(&mut rng, i as f32 * 0.5 + d, 0.09, v, 900.0, 1);
                    b.tone(i as f32 * 0.5 + d, 0.06, 210.0, 150.0, Wave::Tri, v * 0.25);
                }
            }
            b.wav(0.6)
        }
        12 => {
            // a siren streets away: dull, slow, dying off
            let mut b = Buf::new(7.0, false);
            let (mut ph, mut lp) = (0.0f32, 0.0f32);
            for i in 0..b.d.len() {
                let s = i as f32 / SR;
                ph += (620.0 + 210.0 * (s * TAU * 0.42).sin()) / SR;
                lp += (osc(Wave::Tri, ph) - lp) * 0.08;
                b.d[i] = lp * (s / 1.5).min(1.0) * ((7.0 - s) / 4.0).min(1.0);
            }
            b.echo(0.31, 0.3);
            b.wav(0.4)
        }
        _ => {
            let mut b = Buf::new(0.7, false);
            for (t0, d) in [(0.0f32, 0.16f32), (0.24, 0.34)] {
                let (s0, n) = ((t0 * SR) as usize, (d * SR) as usize);
                for k in 0..n {
                    let s = k as f32 / SR;
                    let env = (s / 0.008).min(1.0) * ((n - k) as f32 / (0.03 * SR)).min(1.0);
                    b.add(s0 + k, (osc(Wave::Square, s * 415.0) * 0.5 + osc(Wave::Square, s * 523.0) * 0.5 + osc(Wave::Saw, s * 415.0) * 0.4) * env * 0.3);
                }
            }
            b.wav(0.5)
        }
    }
}
