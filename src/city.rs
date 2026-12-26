//! The 3D city: roads, sidewalks, houses, towers, parks, yards, traffic and people.
//! Everything here is scenery. It steps aside for real buildings and lots, and anything tall
//! sinks to a low cutaway when it would hide crew, buildings or the spot you're aiming at.
use crate::areas::{self, Road, AK};
use crate::blocky::*;
use crate::builds::{person, person_up};
use crate::defs::*;
use crate::kit::*;
use crate::landmarks::*;
use crate::more::party;
use crate::render::*;
use macroquad::prelude::*;
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI};

pub struct City<'a> {
    /// fights going on: people nearby panic
    pub scare: Vec<(f32, f32)>,
    /// footprints that must stay clear
    pub solid: Vec<Rect>,
    /// spots that must stay visible
    pub hot: Vec<(f32, f32)>,
    pub eye: Vec3,
    pub sink: &'a mut HashMap<(i32, i32, i32), f32>,
    pub dt: f32,
    pub t: f32,
    /// 0 far away, 1 normal, 2 close up
    pub lod: u8,
    /// per block: 0 free, 1 the player owns it, 2 the player built on it (its old houses are gone). May be empty.
    pub taken: &'a [u8],
    /// 0 to 1: how wet the ground is, how much snow lies on it
    pub wet: f32,
    pub snow: f32,
    /// when set, only note where structures stand
    pub rec: Option<Vec<Rect>>,
}

/// Where every house, tower and other big structure in the city stands (trees and lamps aside).
pub fn footprints() -> &'static [Rect] {
    static ALL: std::sync::OnceLock<Vec<Rect>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| {
        let mut m = M::world(vec3(0.0, 1000.0, 0.0), 0.0, vec![0.0; GN * GN]);
        let mut sink = HashMap::new();
        let mut city = City { scare: vec![], solid: vec![], hot: vec![], eye: vec3(0.0, 1000.0, 0.0), sink: &mut sink, dt: 0.0, t: 0.0, lod: 0, taken: &[], wet: 0.0, snow: 0.0, rec: Some(vec![]) };
        let mut small = std::collections::HashSet::new();
        let n = (WW / ROAD) as i32;
        for by in 0..n {
            for bx in 0..n {
                if !areas::is_city(bx, by) {
                    continue;
                }
                city.district(&mut m, bx, by);
                city.lod = 1;
                city.street(&mut m, bx, by);
                city.lod = 0;
                // everything else at knee height: lot cars, trucks, crates, fences
                for q in m.v.chunks(4) {
                    let (mut lo, mut hi) = (q[0].position, q[0].position);
                    for v in q {
                        lo = lo.min(v.position);
                        hi = hi.max(v.position);
                    }
                    if hi.y < 6.0 || lo.y > 22.0 || hi.x - lo.x > 90.0 || hi.z - lo.z > 90.0 {
                        continue;
                    }
                    for gy in (lo.z / 10.0).floor() as i32..=(hi.z / 10.0).floor() as i32 {
                        for gx in (lo.x / 10.0).floor() as i32..=(hi.x / 10.0).floor() as i32 {
                            small.insert((gx, gy));
                        }
                    }
                }
                m.v.clear();
                m.a.clear();
            }
        }
        let mut all = city.rec.take().unwrap_or_default();
        all.extend(small.into_iter().map(|(x, y)| Rect::new(x as f32 * 10.0, y as f32 * 10.0, 10.0, 10.0)));
        all
    })
}

pub(crate) const STEPS: [f32; 3] = [111.0, 56.0, 34.0];


impl City<'_> {
    /// No building or lot within r of this spot.
    pub(crate) fn free(&self, x: f32, y: f32, r: f32) -> bool {
        !self.solid.iter().any(|s| x + r > s.x && x - r < s.x + s.w && y + r > s.y && y - r < s.y + s.h)
    }
    /// Does a box of height h on footprint r cover the view of something standing at (x, y)?
    fn hides(&self, r: &Rect, h: f32, x: f32, y: f32) -> bool {
        let k = h / self.eye.y.max(h * 1.5);
        let (dx, dy) = ((self.eye.x - x) * k, (self.eye.z - y) * k);
        // clip the sight line, up to height h, against the footprint
        let (mut a, mut b) = (0.0f32, 1.0f32);
        for (p, d, lo, hi) in [(x, dx, r.x, r.x + r.w), (y, dy, r.y, r.y + r.h)] {
            if d.abs() < 0.01 {
                if p < lo || p > hi {
                    return false;
                }
            } else {
                let (u, v) = ((lo - p) / d, (hi - p) / d);
                a = a.max(u.min(v));
                b = b.min(u.max(v));
            }
        }
        a <= b
    }
    /// Height factor for a structure centred on (x, y): None if something real stands there,
    /// otherwise 1 when nothing is hidden behind it, easing down to a low slab when something is.
    pub(crate) fn stand(&mut self, id: (i32, i32, i32), x: f32, y: f32, w: f32, d: f32, h: f32) -> Option<f32> {
        let r = Rect::new(x - w / 2.0, y - d / 2.0, w, d);
        if let Some(v) = &mut self.rec {
            v.push(r);
            return None;
        }
        if self.solid.iter().any(|s| s.overlaps(&r)) {
            self.sink.remove(&id);
            return None;
        }
        let pad = Rect::new(r.x - 8.0, r.y - 4.0, w + 16.0, d + 12.0);
        let hit = self.hot.iter().any(|p| self.hides(&pad, h, p.0, p.1))
            || (h > 30.0 && self.solid.iter().any(|s| [0.1, 0.5, 0.9].iter().any(|k| self.hides(&r, h, s.x + s.w * k, s.y + s.h * 0.6))));
        let want = if hit { (9.0 / h).min(1.0) } else { 1.0 };
        let k = self.sink.entry(id).or_insert(want);
        *k += (want - *k) * (1.0 - (-7.0 * self.dt).exp());
        Some(*k)
    }
}

/// A gang yard you have found. Until then the block looks like any other, so it gives nothing away.
pub(crate) fn known_home(m: &M, x: f32, y: f32) -> bool {
    near_home(x, y) && m.fog_at(x, y) < 0.6
}

/// How much snow lies about, 0 to 1. Kept here so every little drawing helper can ask.
static SNOW: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
pub(crate) fn snow_on() -> f32 {
    if biome() == 2 { 1.0 } else { f32::from_bits(SNOW.load(std::sync::atomic::Ordering::Relaxed)) }
}
/// Roofs and other tops, white when it has snowed.
pub(crate) fn snowy(col: Color) -> Color {
    mix(col, c(0xc2ccd8), snow_on())
}
/// Ground that only takes some of the snow: `k` is how much.
pub(crate) fn frost(col: Color, k: f32) -> Color {
    mix(col, c(0xaab6c4), snow_on() * k)
}
pub(crate) fn grass() -> Color {
    let col = match biome() {
        1 => c(0xb08a54),
        2 => c(0xb4c0ce),
        3 => c(0x3a7a44),
        _ => c(0x3f7440),
    };
    mix(col, c(0xb4c0ce), snow_on())
}
pub(crate) fn lawn(_m: &M) -> Color {
    grass()
}

pub(crate) fn water_tower(m: &mut M, t: &T, x: f32, y: f32, h: f32) {
    for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        m.b(t, x + a * 6.5, y + b * 6.5, h, 2.0, 2.0, 14.0, c(0x5a4a3a));
    }
    m.cyl(t, x, y, h + 13.0, 11.0, 18.0, c(0x9a6a40));
    m.cyl(t, x, y, h + 17.0, 11.3, 1.4, c(0x5a4030));
    m.cyl(t, x, y, h + 25.0, 11.3, 1.4, c(0x5a4030));
    m.cone(t, x, y, h + 31.0, 12.0, 1.0, 8.0, c(0x6a4830), Mat::Plain);
}

pub(crate) fn ac(m: &mut M, t: &T, x: f32, y: f32, h: f32, time: f32) {
    m.b(t, x, y, h, 13.0, 11.0, 7.0, c(0xa0a8b0));
    m.cyl(t, x, y, h + 7.0, 4.4, 0.6, c(0x24282d));
    let q = yaw(&mv(t, x, y, h + 7.6), time * 5.0);
    m.b(&q, 0.0, 0.0, 0.0, 8.0, 1.6, 0.9, c(0xd0d6dc));
}

pub(crate) fn billboard(m: &mut M, t: &T, seed: f32, time: f32) {
    for x in [-16.0, 16.0] {
        m.b(t, x, 0.0, 0.0, 2.4, 2.4, 18.0, c(0x5a626a));
    }
    m.b(t, 0.0, 0.0, 16.0, 48.0, 3.0, 25.0, c(0x1c2026));
    let (a, b) = [(0xff4df0, 0x4dfff0), (0xffc63d, 0xff4d5e), (0x8dff5a, 0x14351a), (0x46b8ff, 0xf4f8ff)][(seed * 3.99) as usize];
    m.e(t, 0.0, 1.6, 18.0, 44.0, 1.0, 21.0, darken(c(a), 0.12));
    let p = (time * 0.25 + seed).fract();
    m.e(t, -12.0, 2.4, 21.0, 13.0, 0.8, 15.0, c(b));
    for k in 0..3 {
        m.b(t, 9.0, 2.4, 22.0 + k as f32 * 5.0, if k == 1 { 10.0 + p * 10.0 } else { 20.0 }, 0.8, 2.6, c(0x14161a));
    }
}

pub(crate) fn bench(m: &mut M, t: &T, x: f32, y: f32) {
    m.b(t, x, y, 4.0, 18.0, 5.0, 1.4, c(0x9a6c40));
    m.b(t, x, y - 2.6, 6.0, 18.0, 1.2, 5.0, c(0x9a6c40));
    for s in [-7.0, 7.0] {
        m.b(t, x + s, y, 0.0, 1.4, 5.0, 4.0, c(0x2a2e33));
    }
}

pub(crate) fn bush(m: &mut M, x: f32, y: f32, r: f32) {
    let t = at(x, y, 2.0);
    m.s(&t, 0.0, 0.0, 0.0, r * 2.0, r * 1.6, r * 1.1, if biome() == 1 { c(0x8a8a4a) } else { c(0x2f6e3a) });
    if biome() == 2 {
        m.b(&t, 0.0, 0.0, r * 1.1, r * 1.7, r * 1.3, 1.4, c(0xf0f6fc));
    }
}

pub(crate) fn fence(m: &mut M, x0: f32, y0: f32, x1: f32, y1: f32, h: f32, col: Color) {
    let (dx, dy) = (x1 - x0, y1 - y0);
    let len = dx.hypot(dy);
    let t = yaw(&at((x0 + x1) / 2.0, (y0 + y1) / 2.0, 2.0), dy.atan2(dx));
    for z in [h * 0.35, h * 0.85] {
        m.b(&t, 0.0, 0.0, z, len, 1.0, 1.2, col);
    }
    let n = (len / 22.0).ceil() as i32;
    for i in 0..=n {
        m.b(&t, -len / 2.0 + len * i as f32 / n as f32, 0.0, 0.0, 1.6, 1.6, h, col);
    }
}

pub fn street_lamp(m: &mut M, x: f32, y: f32) {
    let t = at(x, y, 2.0);
    let p = c(0x3c444e);
    m.b(&t, 0.0, 0.0, 0.0, 5.0, 5.0, 4.0, p);
    m.b(&t, 0.0, 0.0, 4.0, 2.4, 2.4, 48.0, p);
    m.bar(&t, (0.0, 0.0, 51.0), (-12.0, -12.0, 53.0), 2.0, p, Mat::Plain);
    m.b(&t, -13.0, -13.0, 51.5, 9.0, 9.0, 2.6, p);
    m.e(&t, -13.0, -13.0, 50.0, 6.4, 6.4, 1.6, if m.night > 0.05 { c(0xffe6b0) } else { c(0xd8d4c4) });
    if m.night > 0.05 {
        let a = 0.035 * m.night;
        m.cone(&t, -13.0, -13.0, 0.0, 28.0, 4.0, 50.0, Color::new(1.0, 0.86, 0.55, a), Mat::Glow);
    }
}

/// The lamp post of each kind of district, in the same spot and about the same height as the plain one.
fn lamp_post(m: &mut M, x: f32, y: f32, k: AK) {
    let on = m.night > 0.05;
    let t = at(x, y, 2.0);
    let beam = |m: &mut M, z: f32, r: f32, col: Color| {
        if on {
            m.cone(&t, 0.0, 0.0, 0.0, r, 4.0, z, rgba(col, 0.032 * m.night), Mat::Glow);
        }
    };
    match k {
        AK::Old | AK::Villas | AK::Campus => {
            // iron lantern
            let p = c(0x26302c);
            m.b(&t, 0.0, 0.0, 0.0, 6.0, 6.0, 5.0, p);
            m.b(&t, 0.0, 0.0, 5.0, 2.2, 2.2, 31.0, p);
            m.b(&t, 0.0, 0.0, 33.0, 9.0, 1.4, 1.4, p);
            m.b(&t, 0.0, 0.0, 36.0, 5.0, 5.0, 1.4, p);
            m.e(&t, 0.0, 0.0, 37.4, 6.0, 6.0, 7.0, if on { c(0xffdc98) } else { c(0xcfd2c4) });
            m.cone(&t, 0.0, 0.0, 44.4, 5.6, 1.0, 4.0, p, Mat::Plain);
            beam(m, 38.0, 25.0, c(0xffdc98));
        }
        AK::Lantern => {
            let p = c(0x9a2c24);
            m.b(&t, 0.0, 0.0, 0.0, 3.4, 3.4, 44.0, p);
            m.b(&t, 0.0, 0.0, 41.0, 24.0, 2.4, 2.4, p);
            m.b(&t, 0.0, 0.0, 44.0, 7.0, 7.0, 2.4, c(0xe8b840));
            for s in [-9.0, 9.0] {
                m.e(&t, s, 0.0, 31.0, 6.6, 6.6, 8.0, if on { c(0xff6a3c) } else { c(0xe04830) });
                m.b(&t, s, 0.0, 39.0, 3.4, 3.4, 1.4, c(0x4a2018));
            }
            beam(m, 32.0, 25.0, c(0xff9a50));
        }
        AK::Neon => {
            let p = c(0x2a2238);
            let col = [c(0xff4df0), c(0x4dfff0), c(0xffc63d)][((x + y * 3.0) / ROAD) as usize % 3];
            m.b(&t, 0.0, 0.0, 0.0, 5.0, 5.0, 4.0, p);
            m.b(&t, 0.0, 0.0, 4.0, 3.0, 3.0, 48.0, p);
            for z in [16.0, 28.0, 40.0] {
                m.e(&t, 0.0, 0.0, z, 4.6, 4.6, 2.4, col);
            }
            m.e(&t, 0.0, 0.0, 51.0, 10.0, 10.0, 5.0, if on { c(0xffe6f8) } else { c(0xe0d4e4) });
            beam(m, 50.0, 27.0, col);
        }
        _ => street_lamp(m, x, y),
    }
}

fn traffic_light(m: &mut M, x: f32, y: f32, time: f32, seed: f32) {
    let t = at(x, y, 2.0);
    m.b(&t, 0.0, 0.0, 0.0, 2.4, 2.4, 34.0, c(0x2c3138));
    m.b(&t, 0.0, 0.6, 26.0, 6.0, 5.0, 15.0, c(0x1a1d22));
    let f = (time / 16.0 + seed).fract();
    let p = if f < 0.4 { 0 } else if f < 0.5 { 1 } else { 2 };
    for (i, (on, off)) in [(0x40ff70, 0x123a1c), (0xffc030, 0x3a2c10), (0xff3838, 0x3a1010)].iter().enumerate() {
        let lit = p == i as i32;
        m.part(&t, 0.0, 3.4, 27.4 + i as f32 * 4.4, 3.4, 1.0, 3.4, c(if lit { *on } else { *off }), if lit { Mat::Glow } else { Mat::Plain });
    }
}

// ---------- whole blocks ----------

impl City<'_> {
    pub(crate) fn house(&mut self, m: &mut M, id: (i32, i32, i32), x: f32, y: f32, s: f32) {
        let (bx, by, i) = id;
        let r = |k: u32| hsh(bx * 31 + i, by * 17 + i, 4000 + k);
        let floors = if r(1) < 0.45 { 2.0 } else { 1.0 };
        let wh = 20.0 + (floors - 1.0) * 17.0;
        let (w, d) = (s * (0.66 + r(2) * 0.1), s * (0.5 + r(3) * 0.08));
        let y = y - s * 0.12;
        let Some(k) = self.stand(id, x, y, w + 8.0, d + 8.0, wh + 18.0) else { return };
        let wall = pick(&[0xa8836a, 0x8a98a8, 0xb89a72, 0x7a9488, 0xb0786a, 0xc0b49c, 0x8880a0], r(4));
        let roof = snowy(pick(&[0x6a3a30, 0x4a5560, 0x6a5040, 0x3e4c5c, 0x5a3a48], r(5)));
        m.shadow(x - w / 2.0, y - d / 2.0, w, d, (wh + 8.0) * k);
        let t = scl_h(&at(x, y, 2.0), k);
        m.b(&t, 0.0, 0.0, 0.0, w, d, wh, wall);
        m.b(&t, 0.0, 0.0, 0.0, w + 1.6, d + 1.6, 3.0, c(0x6a6c70));
        windows(m, &self.cx(), &t, w, d, 5.0, wh - 2.0, 16.0, 15.0, bx * 7 + by * 3 + i, Sty::Punch, c(0xffdc94));
        if self.lod > 0 {
            m.b(&t, 0.0, d / 2.0 + 0.8, 0.0, 11.0, 1.8, 17.0, c(0xe8e4da));
            m.b(&t, 0.0, d / 2.0 + 1.6, 0.0, 8.4, 1.4, 15.4, pick(&[0x8a2c2c, 0x2c4a7a, 0x3a5a3a, 0x5a3a24], r(6)));
            m.s(&t, 0.0, d / 2.0 + 5.0, 0.0, 16.0, 9.0, 2.0, c(0x8a8e94));
            m.b(&t, 0.0, d / 2.0 + 5.0, 18.0, 18.0, 10.0, 1.6, roof);
            for s in [-7.4, 7.4] {
                m.b(&t, s, d / 2.0 + 8.6, 2.0, 1.4, 1.4, 16.0, c(0xe8e4da));
            }
        }
        gab(m, &t, 0.0, 0.0, wh, w + 7.0, d + 7.0, 15.0, roof, darken(wall, 0.08));
        m.b(&t, w * 0.28, -d * 0.16, wh + 4.0, 6.0, 6.0, 15.0, c(0x8a5a4a));
        m.b(&t, w * 0.28, -d * 0.16, wh + 19.0, 7.4, 7.4, 1.6, c(0x4a4a4e));
        if self.lod > 0 && k > 0.8 && r(7) < 0.5 {
            for j in 0..3 {
                let p = (self.t * 0.2 + j as f32 * 0.33 + r(8)).fract();
                m.ball(&t, w * 0.28 + p * 12.0, -d * 0.16 - p * 4.0, wh + 22.0 + p * 30.0, 2.4 + p * 4.0, Color::new(0.75, 0.77, 0.8, 0.22 * (1.0 - p)), Mat::Plain);
            }
        }
        // garden: path, drive with a car, hedge, mailbox
        let gy = y + d / 2.0 + 16.0;
        if self.free(x, gy, 12.0) && self.lod > 0 {
            m.b(&at(x, gy, 2.0), 0.0, 0.0, 0.0, 9.0, 18.0, 0.6, c(0x7a7e84));
            bush(m, x - w * 0.34, y + d / 2.0 + 8.0, 6.0);
            if r(9) < 0.5 {
                if self.free(x + w * 0.40, gy, 18.0) {
                    let col = pick(&[0xcc3333, 0x3366cc, 0xdddddd, 0x555555, 0xdd9933, 0x22aa66], r(10));
                    m.b(&at(x + w * 0.40, gy, 2.0), 0.0, 0.0, 0.0, 19.0, 34.0, 0.5, c(0x5a5e64));
                    car(m, x + w * 0.40, gy - 2.0, 2.5, 1.5708, col, false);
                }
            } else {
                bush(m, x + w * 0.32, y + d / 2.0 + 8.0, 6.0);
                if self.lod > 1 {
                    m.b(&at(x + w * 0.36, gy + 4.0, 2.0), 0.0, 0.0, 0.0, 2.0, 2.0, 8.0, c(0x8a6a44));
                    m.b(&at(x + w * 0.36, gy + 4.0, 2.0), 0.0, 0.0, 8.0, 4.0, 6.0, 4.0, c(0x3a68b0));
                }
            }
        }
    }

    pub(crate) fn lamp_lot(&self, m: &mut M, x: f32, y: f32) {
        if self.free(x, y, 8.0) {
            street_lamp(m, x, y);
        }
    }
    /// A studded or plain floor over the whole block interior.
    pub(crate) fn floor(&self, m: &mut M, x0: f32, y0: f32, w: f32, col: Color, studs: bool) {
        m.ground(x0, y0, w, w, 2.0, col, studs, STEPS[self.lod as usize]);
    }

    /// City streets (and the rail line inside the city) along the top and left of any block, country or not.
    pub fn streets(&mut self, m: &mut M, bx: i32, by: i32) {
        SNOW.store(self.snow.clamp(0.0, 1.0).to_bits(), std::sync::atomic::Ordering::Relaxed);
        let (x, y) = (bx as f32 * ROAD, by as f32 * ROAD);
        let step = STEPS[self.lod as usize];
        use Road::*;
        let city = areas::is_city(bx, by);
        let rail = (y - RAIL_Y).abs() < 1.0;
        let rail_on = |i: i32| rail && (areas::is_city(i, by) || areas::is_city(i, by - 1));
        let (n, e, s, w) = (areas::road(1, bx, by - 1), areas::road(0, bx, by), areas::road(1, bx, by), areas::road(0, bx - 1, by));
        // the look comes from the block the street belongs to, or its neighbour at the edge of the city
        let k = if city { areas::area(bx, by).kind } else if areas::is_city(bx - 1, by) { areas::area(bx - 1, by).kind } else { areas::area(bx, by - 1).kind };
        let base = match biome() {
            1 => c(0x4a4038),
            2 => c(0x4c545e),
            3 => c(0x2c3434),
            _ => c(0x2f343b),
        };
        let stone = matches!(k, AK::Old | AK::Lantern);
        let road = match k {
            AK::Old => mix(base, c(0x7a6a56), 0.72),
            AK::Lantern => mix(base, c(0x5e4034), 0.7),
            AK::Neon => mix(base, c(0x261a40), 0.7),
            AK::Iron => mix(base, c(0x3a322a), 0.6),
            AK::Docks => mix(base, c(0x464e54), 0.6),
            AK::Villas | AK::Suburb | AK::Campus => mix(base, c(0x40464c), 0.5),
            _ => base,
        };
        let road = mix(darken(road, 0.24 * self.wet), c(0x8c98a6), 0.55 * self.snow);
        // the crossing itself, then the strip along the top and the one down the left
        if [n, e, s, w].contains(&Street) || rail_on(bx) || rail_on(bx - 1) {
            m.ground(x - 22.0, y - 22.0, 44.0, 44.0, 0.0, if rail { c(0x4a4238) } else { road }, stone, step);
        }
        if rail_on(bx) {
            m.ground(x + 22.0, y - 22.0, 356.0, 44.0, 0.0, c(0x4a4238), false, step);
        } else if e == Street {
            m.ground(x + 22.0, y - 22.0, 356.0, 44.0, 0.0, road, stone, step);
        }
        if s == Street {
            m.ground(x - 22.0, y + 22.0, 44.0, 356.0, 0.0, road, stone, step);
        }
        if rail_on(bx) {
            let n = [10, 20, 33][self.lod as usize];
            for k in 0..n {
                m.b(&at(x + (k as f32 + 0.5) * 400.0 / n as f32, y, 0.0), 0.0, 0.0, 0.0, 5.5, 25.0, 1.6, c(0x7a5a3a));
            }
            for j in 0..4 {
                for s in [-6.5, 6.5] {
                    m.b(&at(x + 50.0 + j as f32 * 100.0, y + s, 0.0), 0.0, 0.0, 1.6, 100.0, 1.8, 2.2, c(0xb4bcc4));
                }
            }
        }
        self.crossing(m, x, y, [n, e, s, w], rail, k);
        for (axis, on) in [(0u8, e == Street && !rail), (1, s == Street)] {
            if on {
                self.lane(m, x, y, axis, k, (bx, by));
            }
        }
        // where the city ends the street gets a kerb on its far side too
        if self.lod > 0 {
            let edge = c(0x8a9098);
            if e == Street && !rail && !(city && areas::is_city(bx, by - 1)) {
                let yy = if city { -22.8 } else { 22.8 };
                for j in 0..4 {
                    m.b(&at(x + 66.5 + j as f32 * 89.0, y + yy, 0.0), 0.0, 0.0, 0.0, 89.0, 1.6, 2.2, edge);
                }
            }
            if s == Street && !(city && areas::is_city(bx - 1, by)) {
                let xx = if city { -22.8 } else { 22.8 };
                for j in 0..4 {
                    m.b(&at(x + xx, y + 66.5 + j as f32 * 89.0, 0.0), 0.0, 0.0, 0.0, 1.6, 89.0, 2.2, edge);
                }
            }
        }
    }

    /// Zebra stripes where streets really meet; a barrier where one crosses the railway.
    fn crossing(&self, m: &mut M, x: f32, y: f32, arm: [Road; 4], rail: bool, k: AK) {
        use Road::*;
        if self.lod == 0 {
            return;
        }
        let open = |r: Road| !matches!(r, None | Rail);
        let ways = arm.iter().filter(|r| open(**r)).count();
        let straight = ways == 2 && (open(arm[0]) && open(arm[2]) || open(arm[1]) && open(arm[3]));
        if !rail && (ways < 2 || straight) {
            return;
        }
        let zebra = match k {
            AK::Old | AK::Lantern => c(0xb8ab94),
            AK::Neon => c(0xc890e0),
            AK::Iron => c(0xb09a50),
            _ => c(0xa8acb0),
        };
        for (i, a) in arm.into_iter().enumerate() {
            if a != Street {
                continue;
            }
            for j in 0..5 {
                let o = -17.0 + j as f32 * 7.6;
                let (a, b, w, d) = match i {
                    0 => (o, -35.0, 3.6, 11.0),
                    1 => (24.0, o, 11.0, 3.6),
                    2 => (o, 24.0, 3.6, 11.0),
                    _ => (-35.0, o, 11.0, 3.6),
                };
                m.ground(x + a, y + b, w, d, 0.42, zebra, false, 500.0);
            }
            if rail && i % 2 == 0 {
                // raised barrier and warning lights
                let s = if i == 0 { -1.0 } else { 1.0 };
                let t = at(x + s * 25.0, y + s * 29.0, 2.0);
                m.b(&t, 0.0, 0.0, 0.0, 5.0, 5.0, 11.0, c(0xe8e8e4));
                for j in 0..4 {
                    let z = j as f32 * 9.0;
                    m.bar(&t, (-s * z * 0.18, 0.0, 9.0 + z), (-s * (z + 9.0) * 0.18, 0.0, 18.0 + z), 1.8, if j % 2 == 0 { c(0xe03c30) } else { WHITE }, Mat::Plain);
                }
                for (j, d) in [-2.6, 2.6].into_iter().enumerate() {
                    m.e(&t, d, 2.8, 5.0, 3.0, 0.8, 3.0, if blink(self.t, 1.0, j as f32 * 0.5) { c(0xff4030) } else { c(0x4a1410) });
                }
            }
        }
    }

    /// Paint and dressing on one block's length of street: axis 0 runs along x, 1 along y.
    fn lane(&mut self, m: &mut M, x: f32, y: f32, axis: u8, k: AK, id: (i32, i32)) {
        let (bx, by) = id;
        // the same drawing for both directions: u along the street, v across it
        let mark = |m: &mut M, u: f32, v: f32, l: f32, w: f32, h: f32, col: Color| {
            if axis == 0 { m.ground(x + u, y + v, l, w, h, col, false, 500.0) } else { m.ground(x + v, y + u, w, l, h, col, false, 500.0) }
        };
        let line = if axis == 0 { by * 2 } else { bx * 2 + 1 };
        let tram = line == 33;
        let paint = match k {
            AK::Neon => c(0xe070d8),
            AK::Core => c(0xd8b848),
            _ => c(0xb89c40),
        };
        let far = self.lod == 0;
        match k {
            _ if tram => {
                // tram rails set in a paved bed
                mark(m, 38.0, -12.0, 324.0, 24.0, 0.18, frost(c(0x565a5e), 0.4));
                for v in [-9.6, -4.2, 4.2, 9.6] {
                    mark(m, 22.0, v - 0.6, 356.0, 1.2, 0.3, c(0xb8c0c8));
                }
            }
            AK::Old | AK::Lantern => {
                // a gutter of pale setts down both sides
                let col = if k == AK::Old { c(0xa8987c) } else { c(0x946a50) };
                for v in [-19.0, 17.4] {
                    mark(m, 22.0, v, 356.0, 1.6, 0.25, col);
                }
                if !far {
                    for j in 0..11 {
                        mark(m, 40.0 + j as f32 * 30.0, -16.0, 1.4, 32.0, 0.2, darken(col, 0.35));
                    }
                }
            }
            _ if hsh(line, 3, 88) < 0.3 && k != AK::Iron => {
                // avenue with an unbroken middle line and bike lanes
                for v in [-1.8, 0.8] {
                    mark(m, 38.0, v, 324.0, 1.0, 0.25, paint);
                }
                let col = if k == AK::Neon { c(0x3a5ab0) } else { c(0x3f7a5a) };
                for v in [-21.0, 15.6] {
                    mark(m, 38.0, v, 324.0, 5.4, 0.2, frost(col, 0.4));
                }
            }
            _ => {
                let n = if far { 5 } else { 10 };
                for j in 0..n {
                    mark(m, 38.0 + j as f32 * 340.0 / n as f32, -1.2, if far { 30.0 } else { 16.0 }, 2.4, 0.25, paint);
                }
            }
        }
        if k == AK::Neon {
            // light spilling over the road, and lamps chasing along the kerbs
            let strip = |m: &mut M, u: f32, v: f32, l: f32, w: f32, h: f32, col: Color| {
                let p = |u: f32, v: f32| if axis == 0 { (x + u, y + v) } else { (x + v, y + u) };
                patch(m, [p(u, v), p(u + l, v), p(u + l, v + w), p(u, v + w)], h, col, true);
            };
            let a = 0.10 + 0.12 * m.night;
            for j in 0..4 {
                let col = [c(0xff3a6a), c(0xff4df0), c(0x7a5aff), c(0x3ad0ff)][(j + (bx + by) as usize) % 4];
                strip(m, 22.0 + j as f32 * 89.0, -21.0, 89.0, 42.0, 0.4, rgba(col, a));
            }
            if !far {
                for j in 0..18 {
                    let on = (j + (self.t * 6.0) as i32) % 3 == 0;
                    for v in [-21.8, 20.0] {
                        strip(m, 30.0 + j as f32 * 19.4, v, 7.0, 1.8, 0.5, if on { c(0xffe890) } else { c(0xc04a9a) });
                    }
                }
            }
        }
        if far {
            return;
        }
        let r = |j: u32| hsh(bx * 2 + axis as i32, by, 8200 + j);
        // puddles after rain
        if self.wet > 0.15 {
            for j in 0..3 {
                let (u, v) = (50.0 + r(j) * 290.0, (r(10 + j) - 0.5) * 26.0);
                let (px, py) = if axis == 0 { (x + u, y + v) } else { (x + v, y + u) };
                m.disc(px, py, 7.0 + r(20 + j) * 9.0, 0.6, Color::new(0.52, 0.66, 0.82, 0.30 * self.wet), false);
            }
        }
        if areas::river_block(bx, by) {
            return;
        }
        let v = self.cx();
        if r(30) < 0.07 && !matches!(k, AK::Neon) {
            self.roadworks(m, x, y, axis, 90.0 + r(31) * 160.0);
        }
        // things strung over the street
        if axis == 1 && r(32) < 0.75 && matches!(k, AK::Neon | AK::Lantern | AK::Old) {
            let u = 120.0 + r(33) * 150.0;
            let Some(s) = self.stand((bx, by, 890), x, y + u, 60.0, 8.0, 74.0) else { return };
            let t = scl_h(&at(x, y + u, 2.0), s);
            match k {
                AK::Neon => {
                    let col = party(bx * 3 + by);
                    let dark = c(0x1c1428);
                    for s in [-1.0, 1.0] {
                        m.b(&t, s * 27.0, 0.0, 0.0, 5.0, 5.0, 58.0, dark);
                        m.e(&t, s * 27.0, 3.0, 3.0, 2.0, 0.8, 54.0, col);
                    }
                    m.b(&t, 0.0, 0.0, 54.0, 59.0, 5.0, 17.0, dark);
                    if let Some(wl) = Wall::facing(m, &v, &t, 58.0, 2.8) {
                        wl.text(m, &v, one(&["LUCKY", "THE MILE", "WIN BIG", "NEON", "ALL NITE", "SHOW"], r(34)), 0.0, 57.5, 1.7, 0.4, col, true);
                        for j in 0..10 {
                            let on = (j + (self.t * 5.0) as i32) % 2 == 0;
                            for z in [55.0, 68.4] {
                                wl.q(m, -26.0 + j as f32 * 5.8, z, 1.8, 1.8, 0.4, if on { c(0xfff0b0) } else { c(0x8a5a3a) }, on);
                            }
                        }
                    }
                }
                AK::Lantern => {
                    if r(35) < 0.35 {
                        // street gate with two roofs
                        for s in [-1.0, 1.0] {
                            m.b(&t, s * 27.0, 0.0, 0.0, 5.0, 5.0, 56.0, c(0xb02c24));
                        }
                        m.b(&t, 0.0, 0.0, 50.0, 60.0, 4.0, 10.0, c(0x1f6a5a));
                        m.b(&t, 0.0, 0.0, 46.0, 56.0, 3.0, 3.0, c(0xe8b840));
                        pagoda_roof(m, &t, 56.0, 6.0, 60.0, c(0x2f7a5a), self.lod);
                        if let Some(wl) = Wall::facing(m, &v, &t, 58.0, 2.2) {
                            wl.text(m, &v, "LANTERN", 0.0, 52.0, 1.3, 0.4, c(0xffd860), true);
                        }
                    }
                    for j in 0..3 {
                        let d = j as f32 * 44.0 - 44.0;
                        for s in [-1.0, 1.0] {
                            m.b(&t, s * 28.0, d, 0.0, 1.8, 1.8, 52.0, c(0x7a2a22));
                        }
                        lanterns(m, &v, &t, (-28.0, d, 52.0), (28.0, d, 52.0), 6);
                    }
                }
                _ => {
                    for j in 0..2 {
                        let d = j as f32 * 60.0 - 30.0;
                        for s in [-1.0, 1.0] {
                            m.b(&t, s * 28.0, d, 0.0, 1.8, 1.8, 48.0, c(0x4a4238));
                        }
                        bunting(m, &t, (-28.0, d, 48.0), (28.0, d, 48.0), 9, self.t);
                    }
                }
            }
        }
    }

    /// A stretch of kerb dug up: trench, barriers, cones and somebody watching.
    fn roadworks(&self, m: &mut M, x: f32, y: f32, axis: u8, u: f32) {
        let (px, py) = if axis == 0 { (x + u, y + 28.0) } else { (x + 28.0, y + u) };
        if !self.free(px, py, 30.0) {
            return;
        }
        let t = yaw(&at(px, py, 0.0), if axis == 0 { 0.0 } else { FRAC_PI_2 });
        let side = if axis == 0 { 1.0 } else { -1.0 };
        m.b(&t, 0.0, 0.0, 2.1, 44.0, 9.0, 0.4, c(0x241c16));
        m.cone(&t, 30.0, 0.0, 2.0, 8.0, 2.0, 6.0, c(0x7a6248), Mat::Plain);
        for d in [-27.0, 21.0] {
            m.b(&t, d, 0.0, 7.0, 1.6, 12.0, 4.0, c(0xff7a28));
            m.b(&t, d, 0.0, 2.0, 1.4, 2.0, 5.0, c(0x3a4048));
            m.e(&t, d, 0.0, 11.0, 2.4, 2.4, 2.4, if blink(self.t, 0.8, 0.0) { c(0xffc040) } else { c(0x6a4a10) });
        }
        for j in 0..5 {
            let q = t.transform_point3(vec3(-24.0 + j as f32 * 12.0, 0.0, -side * 8.0));
            cone_mark(m, q.x, q.z);
        }
        let v = self.cx();
        let q = scl(&yaw(&mv(&t, -10.0, side * 9.0, 2.0), -FRAC_PI_2 * side), 0.56);
        doll(m, &v, &q, c(0xff8a28), c(0x2f3a58), c(SKINS[1]), c(0xf4d030), 0.0, 0.5);
    }

    /// Sidewalks and the interior of one city block.
    pub fn block(&mut self, m: &mut M, bx: i32, by: i32) {
        let (x, y) = (bx as f32 * ROAD, by as f32 * ROAD);
        let step = STEPS[self.lod as usize];
        let k = areas::area(bx, by).kind;
        let on = crate::town::sides(bx, by);
        // raised sidewalk with a curb, in the stone of the district
        let base = match biome() {
            1 => c(0x8a7860),
            2 => c(0x98a4b2),
            _ => c(0x646a72),
        };
        let walk = match k {
            AK::Old => mix(base, c(0xb09c78), 0.7),
            AK::Lantern => mix(base, c(0x8a5c48), 0.6),
            AK::Neon => mix(base, c(0x54406e), 0.7),
            AK::Iron => mix(base, c(0x54483c), 0.7),
            AK::Brick => mix(base, c(0x7a6050), 0.6),
            AK::Suburb | AK::Villas | AK::Campus => mix(base, c(0x9a968a), 0.5),
            _ => base,
        };
        let walk = darken(frost(walk, 0.55), 0.14 * self.wet);
        // by the river the walk is the bridge deck too, so it is wider
        let deep = if areas::river_block(bx, by) { crate::town::DECK - 22.0 } else { 12.0 };
        let (l, r) = (if on[3] { 22.0 } else { 0.0 }, if on[1] { 378.0 } else { 400.0 });
        let (t, b) = (if on[0] { 22.0 } else { 0.0 }, if on[2] { 378.0 } else { 400.0 });
        let (t2, b2) = (if on[0] { 22.0 + deep } else { 0.0 }, if on[2] { 378.0 - deep } else { 400.0 });
        for (i, (a, e, w, d)) in [(l, 22.0, r - l, deep), (378.0 - deep, t2, deep, b2 - t2), (l, 378.0 - deep, r - l, deep), (22.0, t2, deep, b2 - t2)].into_iter().enumerate() {
            if on[i] {
                m.ground(x + a, y + e, w, d, 2.0, walk, true, step);
            }
        }
        // curbs in short pieces so fog and light fall across them smoothly
        let n = [2, 4, 8][self.lod as usize];
        let o = at(x, y, 0.0);
        let shine = if k == AK::Neon { c(0x7a5a9a) } else { lighten(walk, 0.16) };
        for i in 0..n {
            let f = |a: f32, b: f32| (a + (b - a) * (i as f32 + 0.5) / n as f32, (b - a) / n as f32);
            let ((h, hl), (v, vl)) = (f(l - 1.0, r + 1.0), f(t - 1.0, b + 1.0));
            if on[2] {
                m.b(&o, h, 378.6, 0.0, hl, 1.6, 2.6, lighten(shine, 0.08));
            }
            if on[0] {
                m.b(&o, h, 21.4, 0.0, hl, 1.6, 2.6, shine);
            }
            if on[3] {
                m.b(&o, 21.4, v, 0.0, 1.6, vl, 2.6, shine);
            }
            if on[1] {
                m.b(&o, 378.6, v, 0.0, 1.6, vl, 2.6, shine);
            }
        }
        self.district(m, bx, by);
        self.street(m, bx, by);
    }

    /// What goes on along the near sidewalk of this block, if anything.
    fn scene(&self, bx: i32, by: i32) -> i32 {
        let river = areas::river_block(bx, by);
        if !crate::town::sides(bx, by)[2] || river || near_home(bx as f32 * ROAD + 200.0, by as f32 * ROAD + 200.0) || hsh(bx, by, 8300) < 0.3 {
            return -1;
        }
        let r = hsh(bx, by, 8301);
        let v: &[i32] = match areas::area(bx, by).kind {
            AK::Core => &[1, 3, 1, 0, 2],
            AK::Neon => &[0, 4, 5, 1],
            AK::Lantern => &[1, 0, 5, 2],
            AK::Old => &[0, 5, 2, 7],
            AK::Campus => &[3, 0, 4, 7],
            AK::Iron | AK::Docks => &[6, 6, 1],
            AK::Suburb => &[7, 2, 4],
            AK::Villas => &[2, 7],
            _ => &[4, 0, 6, 1],
        };
        v[(r * v.len() as f32) as usize % v.len()]
    }

    /// Lamps, trees, street furniture, litter and steam along the sidewalks.
    fn street(&mut self, m: &mut M, bx: i32, by: i32) {
        let (x0, y0) = (bx as f32 * ROAD, by as f32 * ROAD);
        let h = |k: u32| hsh(bx, by, 9000 + k);
        let on = crate::town::sides(bx, by);
        let river = areas::river_block(bx, by);
        let k = areas::area(bx, by).kind;
        if on[0] && on[3] {
            lamp_post(m, x0 + 27.0, y0 + 27.0, k);
        }
        if self.lod == 0 {
            return;
        }
        if on[1] && self.free(x0 + 372.0, y0 + 204.0, 6.0) {
            lamp_post(m, x0 + 372.0, y0 + 204.0, k);
        }
        if !on[1] && on[0] {
            // the long side of a big place wants more light
            lamp_post(m, x0 + 390.0, y0 + 28.0, k);
        }
        let open = |a: u8, i: i32, j: i32| !matches!(areas::road(a, i, j), Road::None | Road::Rail);
        let ways = [open(1, bx, by), open(0, bx, by + 1), open(1, bx, by + 1), open(0, bx - 1, by + 1)].iter().filter(|a| **a).count();
        if ways >= 3 && hsh(bx, by, 41) < 0.6 {
            traffic_light(m, x0 + 25.0, y0 + 372.0, self.t, h(1));
        }
        let home = known_home(m, x0 + 200.0, y0 + 200.0);
        let green = match k {
            AK::Iron | AK::Docks => 0.0,
            AK::Core | AK::Brick | AK::Lantern => 0.35,
            _ => 0.6,
        };
        if hsh(bx, by, 7000) < 0.85 && !home && !river && green > 0.0 {
            let b = Bk::new(bx, by);
            for j in 0..4 {
                let u = 70.0 + j as f32 * 85.0;
                for (i, (tx, ty)) in [(x0 + u, y0 + 29.0), (x0 + 29.0, y0 + u)].into_iter().enumerate() {
                    if !on[if i == 0 { 0 } else { 3 }] || hsh(bx * 3 + i as i32, by, u as u32) > green || !self.free(tx, ty, 8.0) {
                        continue;
                    }
                    let r = 7.5 + hsh(bx, by * 5 + i as i32, u as u32) * 3.0;
                    let id = 900 + u as i32 + i as i32;
                    m.b(&at(tx, ty, 2.0), 0.0, 0.0, 0.0, 10.0, 10.0, 0.8, c(0x4a3626));
                    match k {
                        AK::Neon => {
                            if self.stand((bx, by, id), tx, ty, 14.0, 12.0, r * 4.0).is_some_and(|s| s > 0.6) {
                                palm(m, tx, ty, r * 1.15, u);
                            }
                        }
                        AK::Lantern => self.blossom(m, &b, id, tx, ty, r, c(0xf49ac0)),
                        AK::Campus => self.blossom(m, &b, id, tx, ty, r, pick(&[0xe0902c, 0xd8602c, 0xe8b838], h(400 + j))),
                        _ => self.tre(m, &b, id, tx, ty, r),
                    }
                }
            }
        }
        let scene = self.scene(bx, by);
        // furniture on the near sidewalk
        for i in 0..5u32 {
            let px = x0 + 60.0 + i as f32 * 64.0 + h(20 + i) * 24.0;
            let py = y0 + 371.0;
            if !on[2] || river || i == 2 && scene >= 0 || !self.free(px, py, 8.0) {
                continue;
            }
            let t = at(px, py, 2.0);
            match (h(30 + i) * 11.0) as i32 {
                0 => bench(m, &t, 0.0, -2.0),
                1 => {
                    m.cyl(&t, 0.0, 0.0, 0.0, 3.6, 9.0, c(0x3a5a44));
                    m.cyl(&t, 0.0, 0.0, 9.0, 4.0, 1.2, c(0x24382c));
                }
                2 => {
                    // hydrant
                    m.cyl(&t, 0.0, 0.0, 0.0, 2.6, 8.0, c(0xe04030));
                    m.cone(&t, 0.0, 0.0, 8.0, 3.0, 1.0, 2.4, c(0xe04030), Mat::Plain);
                    m.b(&t, 0.0, 0.0, 4.4, 8.0, 2.4, 2.4, c(0xf0c030));
                }
                3 => {
                    // mailbox
                    m.b(&t, 0.0, 0.0, 0.0, 7.0, 7.0, 13.0, c(0x2c5cb0));
                    m.b(&t, 0.0, 0.4, 13.0, 7.0, 6.0, 2.0, c(0x2c5cb0));
                    m.b(&t, 0.0, 3.8, 9.0, 4.6, 0.6, 1.6, c(0x101828));
                }
                4 if matches!(k, AK::Core | AK::Neon | AK::Brick) => {
                    // parking meters
                    for s in [-9.0, 9.0] {
                        m.b(&t, s, 2.0, 0.0, 1.4, 1.4, 11.0, c(0x8a929c));
                        m.b(&t, s, 2.0, 11.0, 3.4, 2.6, 5.0, c(0x4a5460));
                        m.e(&t, s, 3.5, 13.0, 2.0, 0.5, 1.6, c(0x7affb0));
                    }
                }
                5 if k != AK::Old => {
                    // bus shelter
                    for s in [-14.0, 14.0] {
                        m.b(&t, s, -3.0, 0.0, 1.6, 1.6, 24.0, c(0x4a545e));
                    }
                    m.b(&t, 0.0, -3.4, 4.0, 28.0, 0.6, 17.0, Color::new(0.6, 0.85, 1.0, 0.25));
                    m.b(&t, 0.0, 0.0, 24.0, 33.0, 11.0, 1.6, snowy(c(0x36404a)));
                    m.b(&t, 0.0, -1.0, 4.0, 20.0, 4.0, 1.4, c(0x9a6c40));
                    m.e(&t, 17.0, 0.0, 4.0, 1.6, 8.0, 17.0, c(0xff8ad0));
                }
                6 if !matches!(k, AK::Suburb | AK::Villas | AK::Iron | AK::Docks) => {
                    // news stand
                    m.b(&t, 0.0, -1.0, 0.0, 20.0, 9.0, 18.0, c(0x2f6a54));
                    m.e(&t, 0.0, 3.8, 7.0, 16.0, 0.8, 8.0, c(0xffe2a0));
                    for j in 0..4 {
                        m.b(&t, -6.0 + j as f32 * 4.0, 4.4, 7.0, 2.8, 0.6, 4.0, pick(&[0xd04040, 0x4080d0, 0xf0f0f0, 0xe0b030], j as f32 / 4.0));
                    }
                    m.b(&t, 0.0, 1.0, 18.0, 23.0, 14.0, 1.6, snowy(c(0xd8503c)));
                }
                4..=8 => match k {
                    AK::Iron | AK::Docks => {
                        // bollards and a drum
                        for s in [-10.0, 0.0] {
                            m.cyl(&t, s, 3.0, 0.0, 2.6, 9.0, c(0xe0b030));
                            m.cyl(&t, s, 3.0, 5.0, 2.8, 2.0, c(0x24282e));
                        }
                        barrels(m, px + 11.0, py - 2.0, 1, bx + by + i as i32);
                    }
                    AK::Campus | AK::Brick => {
                        // bikes on a rack
                        m.b(&t, 0.0, 0.0, 6.0, 26.0, 1.2, 1.2, c(0x8a929c));
                        for j in 0..3 {
                            bike(m, &scl(&yaw(&mv(&t, j as f32 * 9.0 - 9.0, 0.0, 0.0), 1.3), 0.62), party(j + i as i32 + bx));
                        }
                    }
                    _ => {
                        // tub of flowers
                        m.b(&t, 0.0, 0.0, 0.0, 18.0, 7.0, 5.0, c(0x9a5a3a));
                        for j in 0..3 {
                            let col = snowy(party(j + i as i32 + by));
                            m.b(&t, -5.6 + j as f32 * 5.6, 0.0, 5.0, 4.6, 4.6, 2.0, c(0x3a7a3a));
                            m.b(&t, -5.6 + j as f32 * 5.6, 0.0, 7.0, 3.4, 3.4, 2.0, col);
                        }
                    }
                },
                _ => {}
            }
        }
        if self.lod < 2 {
            return;
        }
        // close-up: patches, oil, litter, drains and manhole steam
        for i in 0..4 {
            if on[3] && !matches!(k, AK::Old | AK::Lantern) {
                m.ground(x0 - 14.0 + h(60 + i) * 14.0, y0 + 50.0 + h(70 + i) * 280.0, 11.0, 17.0, 0.12, c(0x24272c), false, 500.0);
            }
            let (ox, oy) = (x0 + 40.0 + h(80 + i) * 320.0, y0 - 6.0 + h(90 + i) * 12.0);
            if on[0] {
                m.disc(ox, oy, 6.0 + h(95 + i) * 5.0, 0.45, Color::new(0.0, 0.0, 0.02, 0.5), true);
            }
        }
        if on[2] {
            for i in 0..7 {
                let (lx, ly) = (x0 + 30.0 + h(100 + i) * 340.0, y0 + 369.0 + h(110 + i) * 8.0);
                let q = yaw(&at(lx, ly, 2.0), h(120 + i) * 6.0);
                m.b(&q, 0.0, 0.0, 0.0, 3.0, 2.0, 0.8, pick(&[0xe8e4da, 0xd04030, 0x4a9a4a], h(130 + i)));
            }
            for i in 0..4 {
                m.b(&at(x0 + 122.0 + i as f32 * 3.0, y0 + 381.0, 0.0), 0.0, 0.0, 0.1, 1.2, 4.0, 0.4, c(0x0e1012));
            }
        }
        if on[0] && areas::road(0, bx, by) == Road::Street {
            let (mx, my) = (x0 + ROAD * 0.5, y0 + 16.0);
            m.cyl(&at(mx, my, 0.0), 0.0, 0.0, 0.0, 4.4, 0.5, c(0x484e56));
            if h(300) < 0.45 {
                smoke(m, &at(mx, my, 0.0), 0.0, 0.0, 1.0, 5.0, 34.0, 5, Color::new(0.85, 0.87, 0.92, 0.2), self.t);
            }
        }
    }

    pub(crate) fn person_at(&self, m: &mut M, x: f32, y: f32, seed: i32, a: f32) {
        if self.lod > 0 && self.free(x, y, 6.0) {
            let sway = (self.t * 1.5 + seed as f32).sin() * 0.1;
            let t = scl(&yaw(&at(x, y, 2.0), a + sway), 0.56);
            if self.lod == 2 { person(m, &t, seed, sway) } else { mini(m, &self.cx(), &t, seed, sway, 0.0) }
            if self.wet > 0.4 && seed % 3 != 0 {
                umbrella(m, &t, seed);
            }
        }
    }

    pub(crate) fn park(&mut self, m: &mut M, bx: i32, by: i32, x0: f32, y0: f32, w: f32) {
        let h = |k: u32| hsh(bx, by, k);
        let (cx, cy) = (x0 + w / 2.0, y0 + w / 2.0);
        self.floor(m, x0, y0, w, grass(), true);
        let path = c(0x8a7c64);
        m.ground(x0, cy - 8.0, w, 16.0, 2.3, path, true, 60.0);
        m.ground(cx - 8.0, y0, 16.0, w, 2.3, path, true, 60.0);
        if self.free(cx, cy, 46.0) {
            let t = at(cx, cy, 2.0);
            m.cyl(&t, 0.0, 0.0, 0.0, 48.0, 0.8, path);
            m.cyl(&t, 0.0, 0.0, 0.0, 34.0, 5.0, c(0xa8aeb6));
            m.cone(&t, 0.0, 0.0, 5.0, 30.0, 30.0, 0.3, if biome() == 2 { c(0xd0e8f8) } else { c(0x2f7ac0) }, if m.night > 0.3 { Mat::Glow } else { Mat::Plain });
            m.cyl(&t, 0.0, 0.0, 5.0, 5.0, 12.0, c(0xb8bec6));
            m.cyl(&t, 0.0, 0.0, 17.0, 11.0, 2.4, c(0xb8bec6));
            if self.lod > 0 {
                for j in 0..8 {
                    let a = j as f32 * 0.785;
                    for p in 0..2 {
                        let k = (self.t * 0.8 + p as f32 * 0.5 + j as f32 * 0.1).fract();
                        let r = 2.0 + k * 20.0;
                        m.b(&t, a.cos() * r, a.sin() * r, 21.0 + (k * 3.14).sin() * 9.0 - k * 16.0, 2.6, 2.6, 2.6, Color::new(0.8, 0.93, 1.0, 0.8));
                    }
                }
            }
        }
        for k in 0..16u32 {
            let (tx, ty) = (x0 + 16.0 + h(500 + k) * (w - 32.0), y0 + 16.0 + h(600 + k) * (w - 32.0));
            if (tx - cx).abs() < 24.0 || (ty - cy).abs() < 24.0 || (tx - cx).hypot(ty - cy) < 64.0 || !self.free(tx, ty, 12.0) {
                continue;
            }
            let r = 9.0 + h(700 + k) * 5.0;
            if let Some(s) = self.stand((bx, by, 40 + k as i32), tx, ty, 16.0, 14.0, r * 3.0) {
                if s > 0.6 { tree(m, tx, ty, r, k as f32) } else { bush(m, tx, ty, r * 0.6) }
            }
        }
        if self.lod > 0 {
            for (dx, dy) in [(-70.0, -14.0), (70.0, -14.0), (-70.0, 22.0), (70.0, 22.0)] {
                if self.free(cx + dx, cy + dy, 10.0) {
                    bench(m, &at(cx + dx, cy + dy, 2.0), 0.0, 0.0);
                }
            }
            for k in 0..10u32 {
                let a = k as f32 * 0.628;
                let (fx, fy) = (cx + a.cos() * 56.0, cy + a.sin() * 56.0);
                if self.free(fx, fy, 5.0) && biome() != 2 {
                    m.b(&at(fx, fy, 2.0), 0.0, 0.0, 0.0, 6.0, 6.0, 3.0, c(0x2f7a3a));
                    m.b(&at(fx, fy, 2.0), 0.0, 0.0, 3.0, 3.6, 3.6, 2.0, pick(&[0xff6ab8, 0xffd84a, 0xff5a4a, 0xb47aff], h(720 + k)));
                }
            }
            self.person_at(m, cx - 64.0, cy + 34.0, bx + by * 3, 1.2);
            self.person_at(m, cx + 80.0, cy - 2.0, bx + by * 3 + 1, 2.4);
            self.lamp_lot(m, cx + 60.0, cy - 60.0);
            self.lamp_lot(m, cx - 34.0, cy + 78.0);
        }
    }

    pub(crate) fn playground(&mut self, m: &mut M, bx: i32, by: i32, x0: f32, y0: f32, w: f32) {
        let (cx, cy) = (x0 + w / 2.0, y0 + w / 2.0);
        self.floor(m, x0, y0, w, grass(), true);
        m.ground(cx - 100.0, cy - 70.0, 200.0, 140.0, 2.4, c(0xb08e58), true, 60.0);
        let (red, blue, yel) = (c(0xe04838), c(0x3a8ae0), c(0xf0c030));
        if self.free(cx - 50.0, cy - 20.0, 34.0) {
            // climbing tower with a slide
            let t = at(cx - 50.0, cy - 20.0, 2.0);
            for (a, b) in [(-12.0, -12.0), (12.0, -12.0), (-12.0, 12.0), (12.0, 12.0)] {
                m.b(&t, a, b, 0.0, 3.0, 3.0, 42.0, red);
            }
            m.s(&t, 0.0, 0.0, 20.0, 26.0, 26.0, 2.4, blue);
            gab(m, &t, 0.0, 0.0, 42.0, 32.0, 32.0, 12.0, yel, yel);
            m.bar(&t, (12.0, 4.0, 22.0), (50.0, 4.0, 1.0), 11.0, c(0x50c860), Mat::Plain);
            for k in 0..4 {
                m.b(&t, -15.0, 0.0, 3.0 + k as f32 * 5.0, 3.0, 12.0, 1.6, yel);
            }
        }
        if self.free(cx + 50.0, cy - 30.0, 34.0) {
            // swings
            let t = at(cx + 50.0, cy - 30.0, 2.0);
            for s in [-28.0, 28.0] {
                m.bar(&t, (s, -10.0, 0.0), (s, 0.0, 34.0), 2.4, blue, Mat::Plain);
                m.bar(&t, (s, 10.0, 0.0), (s, 0.0, 34.0), 2.4, blue, Mat::Plain);
            }
            m.b(&t, 0.0, 0.0, 33.0, 60.0, 2.4, 2.4, blue);
            for (i, s) in [-14.0, 14.0].iter().enumerate() {
                let q = roll(&mv(&t, *s, 0.0, 33.0), (self.t * 1.8 + i as f32 * 2.0).sin() * 0.35);
                for a in [-4.0, 4.0] {
                    m.b(&q, a, 0.0, -25.0, 0.8, 0.8, 25.0, c(0xc0c8d0));
                }
                m.b(&q, 0.0, 0.0, -26.0, 10.0, 5.0, 1.6, red);
            }
        }
        if self.free(cx + 40.0, cy + 40.0, 22.0) {
            // roundabout
            let t = yaw(&at(cx + 40.0, cy + 40.0, 2.0), self.t * 0.5);
            m.cyl(&t, 0.0, 0.0, 1.0, 17.0, 2.4, yel);
            for k in 0..4 {
                let q = yaw(&t, k as f32 * 1.57);
                m.b(&q, 9.0, 0.0, 3.0, 14.0, 1.6, 7.0, if k % 2 == 0 { red } else { blue });
            }
        }
        for k in 0..12u32 {
            let a = k as f32 * 0.5236;
            let (tx, ty) = (cx + a.cos() * 140.0, cy + a.sin() * 122.0);
            if let Some(s) = self.stand((bx, by, 40 + k as i32), tx, ty, 16.0, 14.0, 30.0) {
                if s > 0.6 { tree(m, tx, ty, 10.0 + hsh(bx, by, 80 + k) * 3.0, k as f32) } else { bush(m, tx, ty, 6.0) }
            }
        }
        if self.free(cx - 40.0, cy + 46.0, 12.0) {
            bench(m, &at(cx - 40.0, cy + 46.0, 2.0), 0.0, 0.0);
        }
        self.person_at(m, cx - 10.0, cy + 36.0, bx * 3 + by, 0.4);
        self.person_at(m, cx + 4.0, cy + 40.0, bx * 3 + by + 7, 3.2);
        self.lamp_lot(m, cx, cy - 78.0);
    }

    pub(crate) fn gas_station(&mut self, m: &mut M, bx: i32, by: i32, x: f32, y: f32) {
        let red = c(0xe03c30);
        if let Some(k) = self.stand((bx, by, 60), x - 70.0, y - 8.0, 80.0, 56.0, 34.0) {
            let t = scl_h(&at(x - 70.0, y - 8.0, 2.0), k);
            m.shadow(x - 110.0, y - 36.0, 80.0, 56.0, 28.0 * k);
            m.b(&t, 0.0, 0.0, 0.0, 76.0, 52.0, 26.0, c(0xe4e0d4));
            m.e(&t, 0.0, 26.4, 4.0, 60.0, 1.0, 15.0, c(0xffeec0));
            for i in 0..6 {
                m.b(&t, -30.0 + i as f32 * 12.0, 27.0, 4.0, 1.6, 1.0, 15.0, c(0x3a4048));
            }
            m.b(&t, 0.0, 26.8, 20.5, 76.0, 2.0, 5.0, red);
            m.s(&t, 0.0, 0.0, 26.0, 80.0, 56.0, 2.0, snowy(c(0x8a8e94)));
            ac(m, &t, -16.0, -8.0, 28.0, self.t);
        }
        if let Some(k) = self.stand((bx, by, 61), x + 50.0, y, 100.0, 60.0, 40.0) {
            let t = scl_h(&at(x + 50.0, y, 2.0), k);
            m.shadow(x, y - 30.0, 100.0, 60.0, 34.0 * k);
            for s in [-34.0, 34.0] {
                m.b(&t, s, 0.0, 0.0, 5.0, 5.0, 34.0, c(0xe4e8ec));
                m.s(&t, s, 0.0, 0.0, 14.0, 40.0, 2.0, c(0x9aa0a8));
                for d in [-11.0, 11.0] {
                    m.b(&t, s, d, 2.0, 8.0, 7.0, 15.0, red);
                    m.e(&t, s, d + 3.8, 10.0, 5.6, 0.6, 4.4, c(0xbfe8ff));
                }
            }
            m.s(&t, 0.0, 0.0, 34.0, 104.0, 60.0, 6.0, snowy(c(0xd8d8d2)));
            m.b(&t, 0.0, 30.6, 34.6, 104.6, 1.0, 2.4, red);
            m.e(&t, 0.0, 0.0, 33.0, 80.0, 36.0, 1.0, c(0xfff8e0));
            if self.free(x + 50.0, y, 20.0) {
                car(m, x + 50.0, y + 4.0, 2.2, 1.5708, c(0xdd9933), false);
            }
        }
    }

    pub(crate) fn warehouse(&mut self, m: &mut M, bx: i32, by: i32, x0: f32, y0: f32, w: f32) {
        let h = |k: u32| hsh(bx, by, 5200 + k);
        self.floor(m, x0, y0, w, c(0x3a3e44), false);
        for i in 0..2u32 {
            let (ww, dd, hh) = (w * 0.46, 170.0, 44.0 + h(1 + i) * 14.0);
            let (x, y) = (x0 + w * (0.25 + 0.5 * i as f32), y0 + 96.0);
            let Some(k) = self.stand((bx, by, 10 + i as i32), x, y, ww + 6.0, dd + 6.0, hh + 18.0) else { continue };
            let col = pick(&[0x5c7690, 0x8a6250, 0x6a8070, 0x7a7c84], h(5 + i));
            m.shadow(x - ww / 2.0, y - dd / 2.0, ww, dd, hh * k);
            let t = scl_h(&at(x, y, 2.0), k);
            m.b(&t, 0.0, 0.0, 0.0, ww, dd, hh, col);
            if self.lod > 0 {
                let n = (ww / 9.0) as i32;
                for j in 0..n {
                    m.b(&t, -ww / 2.0 + (j as f32 + 0.5) * ww / n as f32, dd / 2.0 + 0.5, 0.0, 2.0, 1.2, hh, darken(col, 0.16));
                }
            }
            for j in 0..3 {
                let dx = -ww * 0.32 + j as f32 * ww * 0.32;
                let up = j == 1;
                m.b(&t, dx, dd / 2.0 + 1.0, 0.0, 34.0, 1.6, 27.0, c(0x23272c));
                m.b(&t, dx, dd / 2.0 + 1.6, if up { 10.0 } else { 0.0 }, 30.0, 1.2, if up { 15.0 } else { 25.0 }, c(0xb4bac2));
                m.e(&t, dx, dd / 2.0 + 2.4, 29.5, 6.0, 2.4, 2.0, c(0xffdc90));
                for s in [-17.0, 17.0] {
                    m.b(&t, dx + s, dd / 2.0 + 3.0, 0.0, 3.0, 5.0, 7.0, c(0xf0c030));
                }
            }
            let g = yaw(&mv(&t, 0.0, 0.0, hh), std::f32::consts::FRAC_PI_2);
            gab(m, &g, 0.0, 0.0, 0.0, dd + 4.0, ww + 6.0, 16.0, snowy(c(0x86909a)), col);
            if self.lod > 0 {
                for j in 0..4 {
                    for s in [-1.0, 1.0] {
                        let q = pitch(&mv(&t, s * ww * 0.25, -dd * 0.36 + j as f32 * dd * 0.24, hh + 8.4), -s * 0.21);
                        m.part(&q, 0.0, 0.0, 0.0, ww * 0.26, 16.0, 1.4, c(0xa8d4f0), if m.night > 0.2 { Mat::Glow } else { Mat::Plain });
                    }
                }
            }
        }
        // loading yard: trucks, pallets, containers
        let yy = y0 + w - 74.0;
        for i in 0..3u32 {
            let x = x0 + 44.0 + i as f32 * 104.0 + h(20 + i) * 20.0;
            if h(30 + i) < 0.66 && self.free(x, yy, 30.0) {
                truck(m, &yaw(&at(x, yy, 2.0), 1.5708), pick(&[0xf0f0ea, 0xd04a3a, 0x3a78c0, 0xe0a030], h(40 + i)));
            } else if self.free(x, yy, 26.0) {
                let t = at(x, yy, 2.0);
                for (a, b, z) in [(0.0, 0.0, 0.0), (13.0, 0.0, 0.0), (6.0, 1.0, 11.0), (0.0, 13.0, 0.0)] {
                    crate_box(m, &t, a, b, z, 11.0, c(0xa8804c));
                }
            }
        }
        for i in 0..3u32 {
            let (x, y) = (x0 + 60.0 + i as f32 * 100.0, y0 + w - 18.0);
            if self.free(x, y, 24.0) && h(50 + i) < 0.7 {
                shipping_box(m, &at(x, y, 2.0), pick(&[0xd04434, 0x2e86c1, 0xf39c12, 0x27ae60, 0x9a52c0], h(60 + i)));
            }
        }
        self.lamp_lot(m, x0 + w * 0.5 + 12.0, y0 + w - 110.0);
        self.person_at(m, x0 + w * 0.5, y0 + w - 60.0, bx * 5 + by, 1.0);
    }

    pub(crate) fn vacant(&mut self, m: &mut M, bx: i32, by: i32, x0: f32, y0: f32, w: f32) {
        let h = |k: u32| hsh(bx, by, k);
        let (cx, cy) = (x0 + w / 2.0, y0 + w / 2.0);
        self.floor(m, x0, y0, w, c(0x5a4c38), true);
        for k in 0..26u32 {
            let (rx, ry) = (x0 + 8.0 + h(1000 + k) * (w - 16.0), y0 + 8.0 + h(1100 + k) * (w - 16.0));
            if !self.free(rx, ry, 8.0) {
                continue;
            }
            let s = 4.0 + h(1200 + k) * 9.0;
            let t = yaw(&at(rx, ry, 2.0), h(1300 + k) * 6.0);
            match k % 4 {
                0 => bush(m, rx, ry, s * 0.6),
                1 => m.b(&t, 0.0, 0.0, 0.0, s * 1.6, s, s * 0.5, c(0x8a8478)),
                2 => m.b(&t, 0.0, 0.0, 0.0, s, s * 0.8, s * 0.7, c(0xa05a44)),
                _ => m.b(&t, 0.0, 0.0, 0.0, s * 2.2, 2.4, 1.6, c(0x8a6a44)),
            }
        }
        for k in 0..4u32 {
            let (rx, ry) = (x0 + 20.0 + h(1400 + k) * (w - 40.0), y0 + 20.0 + h(1500 + k) * (w - 40.0));
            if self.free(rx, ry, 8.0) {
                for j in 0..1 + (k % 3) {
                    m.cyl(&at(rx, ry, 2.0), 0.0, 0.0, j as f32 * 3.6, 6.5, 3.2, c(0x1c1d20));
                }
            }
        }
        if self.free(cx + 30.0, cy - 20.0, 24.0) {
            // burned-out car with a smoulder
            let t = yaw(&at(cx + 30.0, cy - 20.0, 1.0), 0.4);
            car_t(m, &t, c(0x4a3a32));
            for j in 0..4 {
                let k = (self.t * 0.25 + j as f32 * 0.25).fract();
                m.ball(&t, 10.0 + k * 8.0, 0.0, 10.0 + k * 34.0, 3.0 + k * 7.0, Color::new(0.15, 0.15, 0.17, 0.35 * (1.0 - k)), Mat::Plain);
            }
        }
        if self.free(cx - 50.0, cy + 40.0, 18.0) {
            // barrel fire with company
            let t = at(cx - 50.0, cy + 40.0, 2.0);
            m.cyl(&t, 0.0, 0.0, 0.0, 5.4, 13.0, c(0x7a4a34));
            for j in 0..3 {
                let f = (self.t * 11.0 + j as f32 * 2.0).sin();
                m.ball(&t, f * 1.6, (j as f32 - 1.0) * 2.0, 14.5 + j as f32 * 2.2 + f, 4.0 - j as f32 * 0.9, [c(0xff6a20), c(0xff9a30), c(0xffe070)][j], Mat::Glow);
            }
            self.person_at(m, cx - 66.0, cy + 42.0, bx + by, 0.0);
            self.person_at(m, cx - 46.0, cy + 57.0, bx + by + 4, -1.4);
        }
        if self.lod > 0 && self.free(x0 + w * 0.3, y0 + w - 5.0, w * 0.28) {
            fence(m, x0 + 6.0, y0 + w - 5.0, x0 + w * 0.55, y0 + w - 5.0, 15.0, c(0x8a929a));
        }
    }

    pub(crate) fn site(&mut self, m: &mut M, bx: i32, by: i32, x0: f32, y0: f32, w: f32) {
        let (cx, cy) = (x0 + w / 2.0, y0 + w / 2.0);
        self.floor(m, x0, y0, w, c(0x6a563c), true);
        let ste = c(0xc85a30);
        let yel = c(0xf0b828);
        let conc = c(0x8a8e92);
        if let Some(k) = self.stand((bx, by, 70), cx - 30.0, cy - 40.0, 170.0, 150.0, 96.0) {
            // steel frame going up
            let t = scl_h(&at(cx - 30.0, cy - 40.0, 2.0), k);
            m.shadow(cx - 110.0, cy - 110.0, 160.0, 140.0, 60.0 * k);
            m.b(&t, 0.0, 0.0, 0.0, 168.0, 148.0, 3.0, conc);
            for f in 0..3 {
                let z = 3.0 + f as f32 * 28.0;
                for i in 0..4 {
                    for j in 0..3 {
                        m.b(&t, -76.0 + i as f32 * 50.6, -66.0 + j as f32 * 66.0, z, 5.0, 5.0, 28.0, ste);
                    }
                }
                for j in 0..3 {
                    m.b(&t, 0.0, -66.0 + j as f32 * 66.0, z + 24.0, 157.0, 4.0, 4.0, ste);
                }
                for i in 0..4 {
                    m.b(&t, -76.0 + i as f32 * 50.6, 0.0, z + 24.0, 4.0, 132.0, 4.0, ste);
                }
                if f < 2 {
                    m.s(&t, if f == 0 { 0.0 } else { -38.0 }, 0.0, z + 28.0, if f == 0 { 160.0 } else { 82.0 }, 136.0, 1.6, conc);
                }
            }
        }
        let (kx, ky) = (x0 + w - 44.0, y0 + 50.0);
        if let Some(k) = self.stand((bx, by, 71), kx, ky, 18.0, 18.0, 150.0) {
            // tower crane
            let t = scl_h(&at(kx, ky, 2.0), k);
            m.b(&t, 0.0, 0.0, 0.0, 20.0, 20.0, 5.0, conc);
            m.b(&t, 0.0, 0.0, 5.0, 8.0, 8.0, 140.0, yel);
            for j in 0..9 {
                m.b(&t, 0.0, 4.4, 10.0 + j as f32 * 15.0, 5.0, 0.8, 8.0, c(0x8a6a18));
            }
            if k > 0.9 {
                let q = yaw(&mv(&t, 0.0, 0.0, 145.0), (self.t * 0.13).sin() * 1.1 + 2.2);
                m.b(&q, 50.0, 0.0, 0.0, 130.0, 5.0, 5.0, yel);
                m.b(&q, -26.0, 0.0, 0.0, 40.0, 5.0, 5.0, yel);
                m.b(&q, -42.0, 0.0, -8.0, 12.0, 10.0, 12.0, c(0x5a626c));
                m.b(&q, 4.0, 5.0, -9.0, 8.0, 8.0, 10.0, c(0xbfe4f4));
                m.bar(&q, (0.0, 0.0, 18.0), (100.0, 0.0, 4.0), 1.2, c(0x2a2e34), Mat::Plain);
                m.b(&q, 0.0, 0.0, 0.0, 3.0, 3.0, 19.0, yel);
                let r = 60.0 + (self.t * 0.2).sin() * 30.0;
                m.b(&q, r, 0.0, -50.0, 0.8, 0.8, 50.0, c(0x1c1e22));
                m.b(&q, r, 0.0, -56.0, 34.0, 4.0, 5.0, ste);
                m.e(&q, 114.0, 0.0, 5.0, 3.0, 3.0, 3.0, if blink(self.t, 0.7, 0.0) { c(0xff3030) } else { c(0x501414) });
            }
        }
        if self.free(cx + 80.0, cy + 100.0, 30.0) {
            // digger
            let t = yaw(&at(cx + 80.0, cy + 100.0, 2.0), 2.6);
            for s in [-9.0, 9.0] {
                m.b(&t, 0.0, s, 0.0, 30.0, 7.0, 8.0, c(0x1f2226));
            }
            m.b(&t, -2.0, 0.0, 8.0, 24.0, 20.0, 11.0, yel);
            m.b(&t, 2.0, 4.0, 19.0, 11.0, 10.0, 11.0, c(0x9fd0e8));
            m.bar(&t, (10.0, -3.0, 14.0), (30.0, -3.0, 32.0), 4.0, yel, Mat::Plain);
            m.bar(&t, (30.0, -3.0, 32.0), (42.0, -3.0, 10.0), 3.4, yel, Mat::Plain);
            m.b(&t, 42.0, -3.0, 2.0, 9.0, 10.0, 9.0, c(0x4a5058));
        }
        for (i, (dx, dy)) in [(-110.0, 100.0), (-90.0, 120.0), (-20.0, 110.0)].iter().enumerate() {
            if self.free(cx + dx, cy + dy, 16.0) {
                let t = at(cx + dx, cy + dy, 2.0);
                if i == 2 {
                    m.cone(&t, 0.0, 0.0, 0.0, 24.0, 3.0, 13.0, c(0xc0a070), Mat::Plain);
                } else {
                    for j in 0..3 {
                        m.b(&t, 0.0, -4.0 + j as f32 * 4.6, 0.0, 34.0, 4.0, 4.0, ste);
                    }
                    m.b(&t, 0.0, 0.0, 4.0, 34.0, 4.0, 4.0, ste);
                }
            }
        }
        let n = 14;
        for i in 0..n {
            let px = x0 + 12.0 + i as f32 * (w - 24.0) / (n - 1) as f32;
            if self.free(px, y0 + w - 5.0, 12.0) {
                m.b(&at(px, y0 + w - 5.0, 2.0), 0.0, 0.0, 4.0, (w - 24.0) / n as f32, 1.4, 5.0, if i % 2 == 0 { c(0xff7a28) } else { c(0xf4f4f0) });
                m.b(&at(px, y0 + w - 5.0, 2.0), 0.0, 0.0, 0.0, 1.6, 4.0, 4.0, c(0x3a4048));
            }
        }
        self.lamp_lot(m, x0 + 14.0, y0 + w - 30.0);
    }

    pub(crate) fn court(&mut self, m: &mut M, bx: i32, by: i32, x0: f32, y0: f32, w: f32) {
        let (cx, cy) = (x0 + w / 2.0, y0 + w / 2.0);
        self.floor(m, x0, y0, w, grass(), true);
        let (cw, ch) = (w * 0.7, w * 0.5);
        let (kx, ky) = (cx - cw / 2.0, cy - ch / 2.0);
        m.ground(kx - 10.0, ky - 10.0, cw + 20.0, ch + 20.0, 2.2, c(0x8a4a3a), false, 60.0);
        m.ground(kx, ky, cw, ch, 2.4, c(0x3a78a4), false, 60.0);
        let dim = Color::new(1.0, 1.0, 1.0, 0.8 - m.night * 0.4);
        m.frame(kx, ky, cw, ch, 2.4, 2.7, dim);
        m.line((cx, ky), (cx, ky + ch), 2.4, 2.7, dim);
        m.ring(cx, cy, 20.0, 2.2, 2.7, dim);
        m.arc(kx, cy, 46.0, 2.2, 2.7, dim, -1.57, 0.5, false);
        m.arc(kx + cw, cy, 46.0, 2.2, 2.7, dim, 1.57, 0.5, false);
        for (s, px) in [(1.0, kx + 4.0), (-1.0, kx + cw - 4.0)] {
            if !self.free(px, cy, 12.0) {
                continue;
            }
            let t = at(px, cy, 2.0);
            m.b(&t, -s * 8.0, 0.0, 0.0, 4.0, 4.0, 36.0, c(0x3a424c));
            m.b(&t, -s * 2.0, 0.0, 33.0, 12.0, 2.4, 2.4, c(0x3a424c));
            m.b(&t, s * 4.0, 0.0, 28.0, 1.8, 25.0, 17.0, c(0xf0f2f4));
            m.b(&t, s * 5.2, 0.0, 31.0, 0.8, 9.0, 7.0, c(0xe04838));
            for k in 0..8 {
                let a = k as f32 * 0.785;
                m.b(&t, s * 11.0 + a.cos() * 4.6, a.sin() * 4.6, 30.0, 2.4, 2.4, 1.2, c(0xff7a30));
                m.b(&t, s * 11.0 + a.cos() * 4.0, a.sin() * 4.0, 24.0, 0.7, 0.7, 6.0, c(0xf0f0f0));
            }
        }
        // a pickup game
        if self.lod > 0 {
            for k in 0..4 {
                let a = self.t * 0.4 + k as f32 * 1.57;
                let (px, py) = (cx + a.cos() * 58.0 + (self.t + k as f32).sin() * 12.0, cy + (a * 1.3).sin() * 34.0);
                if self.free(px, py, 6.0) {
                    let t = scl(&yaw(&at(px, py, 2.0), a + 1.6), 0.6);
                    person(m, &t, bx * 3 + by + k, (self.t * 7.0 + k as f32).sin() * 0.7);
                    if k == 0 {
                        m.ball(&t, 10.0, 6.0, 4.0 + (self.t * 7.0).sin().abs() * 16.0, 4.4, c(0xe07828), Mat::Plain);
                    }
                }
            }
        }
        if self.free(cx, y0 + 6.0, 130.0) {
            fence(m, x0 + 8.0, y0 + 6.0, x0 + w - 8.0, y0 + 6.0, 22.0, c(0x8a929a));
        }
        for (i, (dx, dy)) in [(-140.0, -110.0), (140.0, -110.0), (-140.0, 120.0), (140.0, 120.0)].iter().enumerate() {
            if let Some(s) = self.stand((bx, by, 40 + i as i32), cx + dx, cy + dy, 16.0, 14.0, 32.0) {
                if s > 0.6 {
                    tree(m, cx + dx, cy + dy, 11.0, i as f32);
                }
            }
        }
        for s in [-1.0, 1.0] {
            if self.free(cx + s * 60.0, cy + ch / 2.0 + 24.0, 14.0) {
                bench(m, &at(cx + s * 60.0, cy + ch / 2.0 + 24.0, 2.0), 0.0, 0.0);
            }
        }
        self.lamp_lot(m, kx - 4.0, ky - 4.0);
        self.lamp_lot(m, kx + cw + 16.0, ky + ch + 8.0);
    }

    pub(crate) fn skate(&mut self, m: &mut M, bx: i32, by: i32, x0: f32, y0: f32, w: f32) {
        let (cx, cy) = (x0 + w / 2.0, y0 + w / 2.0);
        self.floor(m, x0, y0, w, c(0x5c626a), false);
        let g = [c(0xff4df0), c(0x4dfff0), c(0xffe04d), c(0x8dff5a)];
        for (i, (dx, dy, a)) in [(-100.0, -60.0, 0.0f32), (100.0, -40.0, 3.14), (0.0, 90.0, 1.57)].iter().enumerate() {
            if !self.free(cx + dx, cy + dy, 34.0) {
                continue;
            }
            // quarter pipe from stacked slabs, tagged on the end
            let t = yaw(&at(cx + dx, cy + dy, 2.0), *a);
            for k in 0..6 {
                let z = (k as f32 / 5.0).powi(2) * 24.0 + 2.0;
                m.b(&t, 24.0 - k as f32 * 8.0, 0.0, 0.0, 8.4, 74.0, z, c(0x9aa2aa));
            }
            m.b(&t, -22.0, 0.0, 0.0, 10.0, 74.5, 26.3, c(0x8a929a));
            m.b(&t, -16.6, 0.0, 26.3, 1.6, 74.0, 1.6, c(0xd8dee4));
            for j in 0..4 {
                m.b(&t, -24.0 + j as f32 * 3.0, 37.2 + (j % 2) as f32 * 0.3, 5.0 + (j % 2) as f32 * 4.0, 5.0, 0.8, 8.0, g[(i + j) % 4]);
            }
        }
        if self.free(cx, cy - 10.0, 30.0) {
            let t = at(cx, cy - 10.0, 2.0);
            m.b(&t, 0.0, 0.0, 0.0, 50.0, 30.0, 8.0, c(0xa8b0b8));
            m.b(&t, 0.0, 0.0, 8.0, 60.0, 2.0, 7.0, c(0xe0483a));
        }
        for k in 0..2 {
            let p = self.t * 0.8 + k as f32 * 3.0;
            let (px, py) = (cx + p.sin() * 78.0, cy + 34.0 + k as f32 * 16.0);
            if self.lod > 0 && self.free(px, py, 8.0) {
                let t = scl(&yaw(&at(px, py, 2.0), if p.cos() > 0.0 { 0.0 } else { 3.14 }), 0.58);
                m.b(&t, 0.0, 0.0, 2.0, 22.0, 6.0, 1.4, g[k]);
                m.b(&t, -7.0, 0.0, 0.0, 3.0, 6.0, 2.4, c(0xe8e8e0));
                m.b(&t, 7.0, 0.0, 0.0, 3.0, 6.0, 2.4, c(0xe8e8e0));
                person(m, &mv(&t, 0.0, 0.0, 3.4), bx + by * 5 + k as i32, 0.3);
            }
        }
        self.lamp_lot(m, x0 + 12.0, y0 + 14.0);
        self.lamp_lot(m, x0 + w - 8.0, y0 + w - 8.0);
    }

    /// Ground around gang homes: cracked concrete and clutter that clears as you build.
    pub(crate) fn yard(&mut self, m: &mut M, bx: i32, by: i32, x0: f32, y0: f32, w: f32) {
        let h = |k: u32| hsh(bx, by, k);
        let base = match biome() {
            1 => c(0x66573f),
            2 => c(0x75818f),
            3 => c(0x3f4c46),
            _ => c(0x454a50),
        };
        self.floor(m, x0, y0, w, base, true);
        for k in 0..6u32 {
            m.disc(x0 + 40.0 + h(10 + k) * (w - 80.0), y0 + 40.0 + h(20 + k) * (w - 80.0), 18.0 + h(30 + k) * 16.0, 2.25, Color::new(0.03, 0.03, 0.05, 0.35), true);
        }
        for k in 0..4u32 {
            let (sx, sy) = (x0 + 45.0 + h(50 + k) * (w - 90.0), y0 + 45.0 + h(60 + k) * (w - 90.0));
            let (ex, ey) = (sx + (h(70 + k) - 0.5) * 80.0, sy + (h(80 + k) - 0.5) * 80.0);
            let (qx, qy) = ((sx + ex) / 2.0 + (h(90 + k) - 0.5) * 26.0, (sy + ey) / 2.0 + (h(95 + k) - 0.5) * 26.0);
            let col = Color::new(0.04, 0.04, 0.06, 0.5);
            m.line((sx, sy), (qx, qy), 1.4, 2.3, col);
            m.line((qx, qy), (ex, ey), 1.0, 2.3, col);
            m.line((qx, qy), (qx + (h(97 + k) - 0.5) * 30.0, qy + 16.0), 0.8, 2.3, col);
        }
        for k in 0..6u32 {
            let (px, py) = (x0 + 78.0 + (k % 3) as f32 * 92.0, y0 + 92.0 + (k / 3) as f32 * 150.0);
            self.corner(m, (bx, by, k as i32), px, py);
        }
        if self.lod == 0 {
            return;
        }
        for k in 0..9u32 {
            let a = h(140 + k) * (w - 70.0) + 35.0;
            let (px, py) = if k % 2 == 0 { (x0 + a, y0 + 13.0) } else { (x0 + 13.0, y0 + a) };
            if !self.free(px, py, 22.0) {
                continue;
            }
            let t = yaw(&at(px, py, 2.0), if k % 2 == 0 { 0.0 } else { 1.5708 });
            match (h(150 + k) * 6.0) as i32 {
                0 => shipping_box(m, &t, pick(&[0xb04434, 0x2e76a8, 0xc8882a, 0x3a8a54], h(160 + k))),
                1 => {
                    for j in 0..4 {
                        m.cyl(&t, -15.0 + j as f32 * 10.0, (j % 2) as f32 * 3.0, 0.0, 4.4, 12.5, pick(&[0xc84030, 0x3a78b0, 0x6a7078], h(170 + k + j as u32)));
                    }
                }
                2 => {
                    for j in 0..3 {
                        for l in 0..3 - j {
                            m.cyl(&t, -14.0 + j as f32 * 14.0, 0.0, l as f32 * 3.6, 6.4, 3.2, c(0x1c1d20));
                        }
                    }
                }
                3 => {
                    crate_box(m, &t, -8.0, 0.0, 0.0, 11.0, c(0xa8804c));
                    crate_box(m, &t, 5.0, 1.0, 0.0, 10.0, c(0x98744a));
                    crate_box(m, &t, -2.0, 0.0, 11.0, 9.0, c(0xb08a54));
                }
                4 => {
                    // tagged wall
                    m.b(&t, 0.0, 0.0, 0.0, 40.0, 5.0, 17.0, c(0x7c848c));
                    let g = [c(0xff4df0), c(0x4dfff0), c(0xffe04d), c(0x8dff5a)];
                    for j in 0..5 {
                        m.b(&t, -14.0 + j as f32 * 7.0, 2.8, 4.0 + (j % 2) as f32 * 3.0, 5.0, 0.8, 8.0, g[(j + k as usize) % 4]);
                    }
                }
                _ => bush(m, px, py, 7.0),
            }
        }
        if self.free(x0 + w * 0.5, y0 + 4.0, w * 0.4) {
            fence(m, x0 + 30.0, y0 + 2.0, x0 + w - 30.0, y0 + 2.0, 14.0, c(0x8a929a));
        }
    }

    /// One patch of a gang yard: it goes away as soon as something is built or planned on it.
    fn corner(&mut self, m: &mut M, id: (i32, i32, i32), x: f32, y: f32) {
        let h = |k: u32| hsh(id.0 * 7 + id.2, id.1 * 5 + id.2, 6000 + k);
        let (x, y) = (x + (h(1) - 0.5) * 22.0, y + (h(2) - 0.5) * 30.0);
        if !self.free(x, y, 44.0) {
            return;
        }
        match (h(3) * 10.0) as i32 {
            0 | 1 => {
                // painted bays with parked cars
                for k in 0..4 {
                    m.ground(x - 37.0 + k as f32 * 24.0, y - 20.0, 1.6, 40.0, 2.2, c(0x989c94), false, 500.0);
                }
                m.ground(x - 37.0, y - 21.0, 73.6, 1.6, 2.2, c(0x989c94), false, 500.0);
                for k in 0..3u32 {
                    let px = x - 24.0 + k as f32 * 24.0;
                    m.b(&at(px, y - 17.0, 2.0), 0.0, 0.0, 0.0, 15.0, 3.0, 2.4, c(0xb8bcb4));
                    if h(10 + k) < 0.62 {
                        car(m, px, y + 1.0, 2.3, if h(20 + k) < 0.5 { 1.5708 } else { -1.5708 }, pick(&[0x8a2c2c, 0x2c4a7a, 0x9a9a9a, 0x3c3f46, 0xa87430, 0x2a6a4a], h(30 + k)), false);
                    }
                }
            }
            2 | 3 => {
                // scrap of green
                m.b(&at(x, y, 2.0), 0.0, 0.0, 0.0, 76.0, 56.0, 2.2, c(0x8a8e94));
                m.s(&at(x, y, 2.0), 0.0, 0.0, 0.4, 72.0, 52.0, 2.4, grass());
                for k in 0..3u32 {
                    let (px, py) = (x - 24.0 + k as f32 * 24.0, y - 10.0 + h(40 + k) * 16.0);
                    if let Some(s) = self.stand((id.0, id.1, 300 + id.2 * 4 + k as i32), px, py, 14.0, 12.0, 28.0) {
                        if s > 0.6 { tree(m, px, py, 8.0 + h(43 + k) * 3.0, k as f32) } else { bush(m, px, py, 6.0) }
                    }
                }
                bench(m, &at(x, y + 34.0, 2.0), 0.0, 0.0);
            }
            4 => {
                // building materials
                let t = yaw(&at(x, y, 2.0), h(50) * 0.6 - 0.3);
                for k in 0..4 {
                    for l in 0..3 {
                        m.b(&t, -20.0, -8.0 + k as f32 * 5.4, l as f32 * 3.4, 40.0, 4.8, 3.0, if (k + l) % 2 == 0 { c(0xb08a54) } else { c(0x98744a) });
                    }
                }
                for k in 0..6 {
                    m.b(&t, 14.0 + (k % 3) as f32 * 9.0, (k / 3) as f32 * 8.0 - 4.0, 0.0, 8.4, 7.0, 6.0 + (k % 2) as f32 * 6.0, c(0x9a5040));
                }
                m.cone(&t, 22.0, 22.0, 0.0, 13.0, 2.0, 8.0, c(0xa89060), Mat::Plain);
            }
            5 => {
                // half court
                m.ground(x - 38.0, y - 30.0, 76.0, 60.0, 2.2, c(0x6a4438), false, 60.0);
                let ln = Color::new(1.0, 1.0, 1.0, 0.5);
                m.frame(x - 36.0, y - 28.0, 72.0, 56.0, 1.6, 2.4, ln);
                m.arc(x, y - 26.0, 30.0, 1.6, 2.4, ln, 0.0, 0.5, false);
                let t = at(x, y - 30.0, 2.0);
                m.b(&t, 0.0, -4.0, 0.0, 3.0, 3.0, 32.0, c(0x3a424c));
                m.b(&t, 0.0, 0.0, 24.0, 22.0, 1.6, 14.0, c(0xe0e4e8));
                m.b(&t, 0.0, 1.0, 27.0, 8.0, 0.6, 6.0, c(0xe04838));
                for (a, b, w, d) in [(-4.0, 6.0, 1.2, 9.0), (4.0, 6.0, 1.2, 9.0), (0.0, 10.0, 9.2, 1.2)] {
                    m.b(&t, a, b, 26.0, w, d, 1.2, c(0xff7a30));
                }
                m.ball(&at(x + 12.0, y + 10.0, 2.0), 0.0, 0.0, 3.4, 3.4, c(0xd87828), Mat::Plain);
            }
            6 => {
                // wrecks and tyres
                let t = yaw(&at(x - 8.0, y - 4.0, 4.6), h(60) * 6.0);
                car_t(m, &t, pick(&[0x6a5a4c, 0x4a5a66, 0x70503c], h(61)));
                for k in 0..3 {
                    for l in 0..=k {
                        m.cyl(&at(x + 22.0 + (k % 2) as f32 * 11.0, y - 14.0 + k as f32 * 12.0, 2.0), 0.0, 0.0, l as f32 * 3.6, 6.4, 3.2, c(0x1c1d20));
                    }
                }
                m.disc(x - 6.0, y + 6.0, 22.0, 2.3, Color::new(0.0, 0.0, 0.02, 0.5), true);
            }
            7 => {
                // hangout: sofa, crates, boombox, string of bulbs
                let t = at(x, y, 2.0);
                m.b(&t, 0.0, -14.0, 0.0, 32.0, 11.0, 6.0, c(0x7a3040));
                m.b(&t, 0.0, -19.0, 0.0, 32.0, 4.0, 13.0, c(0x8a3a4c));
                for s in [-16.0, 16.0] {
                    m.b(&t, s, -14.0, 0.0, 4.0, 12.0, 9.0, c(0x8a3a4c));
                }
                crate_box(m, &t, 0.0, 4.0, 0.0, 10.0, c(0xa8804c));
                m.b(&t, 0.0, 4.0, 10.0, 13.0, 4.0, 6.0, c(0x24282e));
                for s in [-4.0, 4.0] {
                    m.e(&t, s, 6.3, 11.4, 3.0, 0.6, 3.0, if blink(self.t, 0.4, h(63)) { c(0x4dfff0) } else { c(0xff4df0) });
                }
                for s in [-34.0, 34.0] {
                    m.b(&t, s, -22.0, 0.0, 2.0, 2.0, 30.0, c(0x4a545e));
                }
                for k in 0..9 {
                    let u = k as f32 / 8.0;
                    let z = 28.0 - (1.0 - (u * 2.0 - 1.0).powi(2)) * 7.0;
                    m.e(&t, -34.0 + u * 68.0, -22.0, z, 2.2, 2.2, 2.2, [c(0xffd870), c(0xff7ab0), c(0x7ae0ff)][k % 3]);
                }
                self.person_at(m, x + 26.0, y + 8.0, id.0 + id.1 * 3 + id.2, 2.6);
            }
            8 => {
                // puddle catching the light, and a hopscotch grid
                m.disc(x - 12.0, y, 24.0, 2.25, Color::new(0.35, 0.55, 0.75, 0.22), false);
                m.disc(x + 4.0, y + 8.0, 15.0, 2.27, Color::new(0.35, 0.55, 0.75, 0.22), false);
                let k = (self.t * 0.8 + h(64)).fract();
                m.ring(x - 10.0, y, 3.0 + k * 14.0, 1.0, 2.3, Color::new(0.8, 0.9, 1.0, 0.35 * (1.0 - k)));
                shipping_box(m, &at(x + 8.0, y - 30.0, 2.0), pick(&[0xb04434, 0x2e76a8, 0xc8882a, 0x3a8a54, 0x7a4a9a], h(65)));
            }
            _ => {
                // generator and floodlight
                let t = at(x, y, 2.0);
                m.b(&t, 0.0, 0.0, 2.0, 26.0, 13.0, 13.0, c(0xd8a020));
                m.b(&t, 0.0, 6.8, 5.0, 18.0, 0.8, 7.0, c(0x2a2e34));
                m.cyl(&t, -9.0, -2.0, 15.0, 1.6, 6.0, c(0x4a5058));
                m.b(&t, 30.0, 0.0, 0.0, 12.0, 12.0, 2.0, c(0x4a5058));
                m.b(&t, 30.0, 0.0, 2.0, 2.4, 2.4, 34.0, c(0xd8a020));
                for s in [-5.0, 5.0] {
                    m.b(&t, 30.0 + s, 1.0, 34.0, 8.0, 4.0, 7.0, c(0x2a2e34));
                    m.e(&t, 30.0 + s, 3.2, 35.0, 6.4, 0.8, 5.0, c(0xfff6d0));
                }
                m.bar(&t, (12.0, 2.0, 1.0), (30.0, 2.0, 1.0), 1.2, c(0x17191c), Mat::Plain);
            }
        }
    }

    /// People walking laps of the sidewalks, and whatever is going on at the kerb.
    pub fn peds(&self, m: &mut M, bx: i32, by: i32) {
        if near_home(bx as f32 * ROAD + 200.0, by as f32 * ROAD + 200.0) {
            return;
        }
        let k = areas::area(bx, by).kind;
        // the lap: round the block, or round the whole of a big place (each block draws who is on its part)
        let (x0, y0, side, deep, n, seed) = if let Some((i, (sx, sy, w, h))) = areas::superblock(bx, by) {
            (sx as f32 * ROAD + 36.0, sy as f32 * ROAD + 36.0, w as f32 * ROAD - 72.0, h as f32 * ROAD - 79.0, (w + h) as u32 * 5, 7000 + i as i32)
        } else if areas::river_block(bx, by) {
            (bx as f32 * ROAD + 31.0, by as f32 * ROAD + 31.0, ROAD - 62.0, ROAD - 62.0, 7, bx * 91 + by * 7)
        } else {
            // staying behind the news stands and bus shelters along the near side
            let n = match k {
                AK::Core | AK::Neon | AK::Lantern => 9,
                AK::Iron | AK::Docks | AK::Villas => 4,
                _ => 6,
            };
            (bx as f32 * ROAD + 36.0, by as f32 * ROAD + 36.0, ROAD - 72.0, ROAD - 79.0, n, bx * 91 + by * 7)
        };
        let per = (side + deep) * 2.0;
        for i in 0..n {
            let r = |q: u32| hsh(seed, i as i32, 50 + q);
            // who this is: 0 plain, 1 dog walker, 2 jogger, 3 with a child, 4 on a scooter, 5 with shopping
            let role = match (k, (r(0) * 12.0) as i32) {
                (AK::Iron | AK::Docks, _) => 0,
                (_, 0 | 1) => 1,
                (AK::Neon | AK::Lantern, _) => if r(1) < 0.3 { 5 } else { 0 },
                (AK::Suburb | AK::Villas | AK::Campus, 2..=4) => 2,
                (_, 2) => 2,
                (_, 3 | 4) => 3,
                (_, 5) => 4,
                (_, 6 | 7) => 5,
                _ => 0,
            };
            let pace = match role {
                2 => 40.0,
                4 => 46.0,
                _ => 14.0 + r(2) * 12.0,
            };
            let sp = if i % 2 == 0 { pace } else { -pace };
            let spot = |d: f32| {
                let d = d.rem_euclid(per);
                let (x, y, a, along, len) = if d < side { (x0 + d, y0, 0.0, d, side) } else if d < side + deep { (x0 + side, y0 + d - side, FRAC_PI_2, d - side, deep) } else if d < side * 2.0 + deep { (x0 + side * 2.0 + deep - d, y0 + deep, PI, d - side - deep, side) } else { (x0, y0 + per - d, -FRAC_PI_2, d - side * 2.0 - deep, deep) };
                // turn the corners instead of snapping round them
                let into = along.min(len - along);
                let bend = if into < 9.0 { (1.0 - into / 9.0) * 0.785 * if along < len / 2.0 { -1.0 } else { 1.0 } } else { 0.0 };
                (x, y, a + bend + if sp > 0.0 { 0.0 } else { PI })
            };
            let d = r(3) * per + self.t * sp;
            let (x, y, a) = spot(d);
            if areas::block_at(x, y) != (bx, by) || m.fog_at(x, y) > 0.4 {
                continue;
            }
            // people go indoors rather than walk through a building
            let s = self.solid.iter().map(|r| (r.x - x).max(x - r.x - r.w).max(r.y - y).max(y - r.y - r.h)).fold(99.0, f32::min);
            let s = ((s - 4.0) / 12.0).clamp(0.0, 1.0);
            if s < 0.1 {
                continue;
            }
            let v = self.cx();
            let who = seed + i as i32 * 3;
            m.alpha = s;
            m.disc(x, y, 6.0, 2.45, Color::new(0.0, 0.0, 0.0, 0.4), true);
            let t = scl(&yaw(&at(x, y, 2.0), a), 0.56);
            let step = Step::new(self.t * if role == 2 { 12.0 } else { 7.0 } + i as f32, if role == 2 { 0.95 } else { 0.6 });
            // near a fight they hurry past with their hands up
            let panic = self.scare.iter().any(|s| (s.0 - x).hypot(s.1 - y) < 260.0) && role != 4;
            let step = if panic { Step::new(self.t * 15.0 + i as f32, 0.9) } else { step };
            let hands = if panic { 2.7 + (self.t * 11.0 + i as f32).sin() * 0.25 } else { 0.0 };
            let (walk, step) = (step, step.s);
            match role {
                2 => doll(m, &v, &t, party(who), c(0x24262c), c(SKINS[i as usize % 4]), c(0x2a1c14), step, if panic { hands } else { 0.6 }),
                4 => {
                    m.b(&t, 0.0, 0.0, 1.6, 24.0, 5.0, 1.6, party(who));
                    m.b(&t, 11.0, 0.0, 2.0, 1.6, 1.6, 25.0, c(0x3a4048));
                    m.b(&t, 11.0, 0.0, 26.0, 1.8, 11.0, 1.6, c(0x24282e));
                    for x in [-10.0, 11.0] {
                        m.b(&t, x, 0.0, 0.0, 4.6, 1.8, 4.6, c(0x15171b));
                    }
                    mini(m, &v, &mv(&t, 0.0, 0.0, 3.2), who, 0.1, 1.0);
                }
                _ if self.lod == 2 => person_up(m, &t, who, walk, hands),
                _ => mini(m, &v, &t, who, step, hands),
            }
            match role {
                1 => {
                    let (px, py, pa) = spot(d + sp.signum() * 13.0);
                    let q = scl(&yaw(&at(px, py, 2.0), pa), 0.8);
                    dog(m, &q, pick(&[0x8a5a34, 0xe8dcc4, 0x2c2a2c, 0xc89858], r(5)), self.t + r(6));
                    m.bar(&at(0.0, 0.0, 0.0), (x, y, 10.0), (px, py, 7.0), 0.5, c(0xd04030), Mat::Plain);
                }
                3 => {
                    let (px, py, pa) = spot(d - sp.signum() * 9.0);
                    mini(m, &v, &scl(&yaw(&at(px, py, 2.0), pa), 0.36), who + 5, -step * 1.3, 0.9);
                    if r(7) < 0.5 {
                        let t = at(px, py, 2.0);
                        m.b(&t, 0.0, 0.0, 12.0, 0.4, 0.4, 14.0, WHITE);
                        m.ball(&t, (self.t * 2.0).sin(), 0.0, 28.0, 3.4, party(who), Mat::Plain);
                    }
                }
                5 => {
                    for s in [-1.0, 1.0] {
                        m.b(&t, 2.0, s * 11.0, 6.0, 7.0, 3.4, 8.0, party(who + s as i32));
                    }
                }
                _ => {}
            }
            if self.wet > 0.4 && role != 2 && role != 4 && r(8) < 0.75 {
                umbrella(m, &t, who);
            }
            m.alpha = 1.0;
        }
        self.kerb_life(m, bx, by);
    }

    /// One small scene on the near sidewalk.
    fn kerb_life(&self, m: &mut M, bx: i32, by: i32) {
        let what = self.scene(bx, by);
        let (x, y) = (bx as f32 * ROAD + 200.0, by as f32 * ROAD + 371.0);
        if what < 0 || m.fog_at(x, y) > 0.4 || !self.free(x, y, 24.0) {
            return;
        }
        let v = self.cx();
        let t = at(x, y, 2.0);
        let seed = bx * 7 + by * 13;
        let small = |x: f32, y: f32, a: f32| scl(&yaw(&mv(&t, x, y, 0.0), a), 0.56);
        match what {
            0 => {
                // busker with a guitar, hat out, two listeners
                let q = small(0.0, -1.0, FRAC_PI_2);
                mini(m, &v, &q, seed, 0.0, 1.2 + (self.t * 9.0).sin() * 0.2);
                m.b(&roll(&mv(&q, 6.0, 0.0, 14.0), 0.5), 0.0, 0.0, 0.0, 3.0, 12.0, 8.0, c(0xb86a2c));
                m.b(&roll(&mv(&q, 6.0, -3.0, 17.0), 0.5), 0.0, -13.0, 0.0, 1.8, 16.0, 2.0, c(0x4a2c18));
                m.b(&t, 0.0, 8.0, 0.0, 15.0, 5.0, 1.6, c(0x3a2430));
                for j in 0..3 {
                    m.b(&t, -4.0 + j as f32 * 4.0, 8.0, 1.6, 1.6, 1.6, 0.6, c(0xf0d040));
                }
                self.person_at(m, x - 22.0, y + 1.0, seed + 1, 0.0);
                self.person_at(m, x + 21.0, y - 1.0, seed + 2, PI);
                for j in 0..3 {
                    // notes floating off
                    let k = (self.t * 0.4 + j as f32 / 3.0).fract();
                    let (px, z) = (6.0 + k * 10.0 + (k * 9.0).sin() * 3.0, 24.0 + k * 24.0);
                    let col = rgba(party(j + seed), 1.0 - k);
                    m.b(&t, px, 0.0, z, 2.4, 1.0, 2.0, col);
                    m.b(&t, px + 1.0, 0.0, z + 2.0, 0.7, 0.8, 4.6, col);
                }
            }
            1 => {
                // hot dog cart
                let col = party(seed);
                m.b(&t, 0.0, 0.0, 4.0, 26.0, 11.0, 10.0, c(0xd8dce0));
                m.b(&t, 0.0, 5.8, 6.0, 26.0, 0.8, 5.0, col);
                for s in [-8.0, 8.0] {
                    m.b(&t, s, 5.0, 0.0, 7.0, 1.6, 7.0, c(0x1c1e22));
                }
                m.b(&t, 0.0, 0.0, 14.0, 1.4, 1.4, 16.0, c(0xe4e0d4));
                m.cone(&t, 0.0, 0.0, 28.0, 17.0, 1.0, 7.0, snowy(col), Mat::Plain);
                m.b(&t, -8.0, 0.0, 14.0, 9.0, 3.0, 2.4, c(0xe0a850));
                m.b(&t, -8.0, 0.0, 16.0, 10.0, 1.8, 1.8, c(0xc04a30));
                smoke(m, &t, 7.0, 0.0, 15.0, 2.4, 26.0, 4, Color::new(0.92, 0.93, 0.95, 0.35), self.t);
                mini(m, &v, &small(20.0, -3.0, PI), seed, 0.0, 0.8);
                self.person_at(m, x - 22.0, y + 1.0, seed + 1, 0.0);
                self.person_at(m, x - 33.0, y + 1.0, seed + 2, 0.0);
            }
            2 => {
                // street sweeper with a broom and a bin on wheels
                let u = (self.t * 0.12 + hsh(bx, by, 8310)).fract() * 2.0;
                let (p, a) = if u < 1.0 { (u, 0.0) } else { (2.0 - u, PI) };
                let q = small(p * 60.0 - 30.0, 0.0, a);
                let sw = (self.t * 3.0).sin();
                doll(m, &v, &q, c(0xff8a28), c(0x2a4a3a), c(SKINS[seed.rem_euclid(4) as usize]), c(0x2a4a3a), sw * 0.3, 0.9);
                m.bar(&q, (8.0, 6.0, 26.0), (18.0 + sw * 5.0, 2.0, 2.0), 1.4, c(0xc8a070), Mat::Plain);
                m.b(&q, 18.0 + sw * 5.0, 2.0, 0.0, 4.0, 11.0, 4.0, c(0x4a9a5a));
                m.cyl(&t, 40.0, 0.0, 1.0, 4.6, 12.0, c(0x3a7a4a));
            }
            3 => {
                // a cheerful protest
                for j in 0..5 {
                    let px = -28.0 + j as f32 * 14.0;
                    let up = (self.t * 4.0 + j as f32 * 1.3).sin().max(0.0) * 3.0;
                    let q = small(px, (j % 2) as f32 * 4.0 - 3.0, FRAC_PI_2);
                    mini(m, &v, &q, seed + j * 3, 0.0, 2.4);
                    m.b(&q, 2.0, 9.0, 24.0 + up, 1.4, 1.4, 26.0, c(0xc8a070));
                    if j % 2 == 0 {
                        let s = mv(&t, px - 5.0, (j % 2) as f32 * 4.0 - 1.4, 26.0 + up * 0.56);
                        m.b(&s, 0.0, 0.0, 0.0, 18.0, 1.0, 10.0, c(0xf4f0e4));
                        if let Some(wl) = Wall::facing(m, &v, &s, 18.0, 0.6) {
                            wl.text(m, &v, one(&["NAPS", "BIRDS", "MORE", "FUN", "SOUP"], hsh(seed, j, 3)), 0.0, 2.6, 0.95, 0.2, c(0xb02a2a), false);
                        }
                    }
                }
            }
            4 => {
                // skater going back and forth, with a hop in the middle
                let u = (self.t * 0.22 + hsh(bx, by, 8311)).fract() * 2.0;
                let (p, a) = if u < 1.0 { (u, 0.0) } else { (2.0 - u, PI) };
                let hop = ((p - 0.5).abs() < 0.12) as i32 as f32 * (((p - 0.38) / 0.24) * PI).sin() * 14.0;
                let q = mv(&small(p * 150.0 - 75.0, 0.0, a), 0.0, 0.0, hop.max(0.0));
                m.b(&q, 0.0, 0.0, 2.6, 24.0, 6.0, 1.4, party(seed));
                for s in [-7.0, 7.0] {
                    m.b(&q, s, 0.0, 0.0, 3.0, 6.0, 2.6, c(0xe8e8e0));
                }
                mini(m, &v, &yaw(&mv(&q, 0.0, 0.0, 4.0), 0.9), seed, 0.35, 0.9);
                m.b(&t, 0.0, 0.0, 0.0, 14.0, 3.0, 4.0, c(0x9aa2aa));
            }
            5 => {
                // living statue on a box, painted gold
                m.b(&t, 0.0, 0.0, 0.0, 12.0, 10.0, 8.0, c(0x8a3a3a));
                let keep = m.tint;
                m.tint = (0.9, c(0xe0b040));
                let pose = ((self.t * 0.25).floor() * 1.7).sin();
                mini(m, &v, &scl(&yaw(&mv(&t, 0.0, 0.0, 8.0), FRAC_PI_2 + pose * 0.5), 0.56), seed, pose * 0.4, 1.4 + pose);
                m.tint = keep;
                self.person_at(m, x - 20.0, y, seed + 1, 0.0);
                let q = scl(&yaw(&mv(&t, 18.0, 0.0, 0.0), PI), 0.36);
                mini(m, &v, &q, seed + 2, 0.0, 1.5);
            }
            6 => {
                // hand truck of boxes
                let u = (self.t * 0.1 + hsh(bx, by, 8312)).fract() * 2.0;
                let (p, a) = if u < 1.0 { (u, 0.0) } else { (2.0 - u, PI) };
                let q = small(p * 90.0 - 45.0, 0.0, a);
                doll(m, &v, &q, c(0xf0a030), c(0x2f3a58), c(SKINS[seed.rem_euclid(4) as usize]), c(0xf4d030), (self.t * 6.0).sin() * 0.5, 1.2);
                m.b(&q, 18.0, 0.0, 1.0, 14.0, 14.0, 1.6, c(0x5a626c));
                for j in 0..3 {
                    m.b(&q, 19.0, (j % 2) as f32 * 1.6 - 0.8, 2.6 + j as f32 * 9.0, 11.0, 12.0, 8.6, if j == 1 { c(0x98744a) } else { c(0xb08a54) });
                }
            }
            _ => {
                // lemonade stand
                m.b(&t, 0.0, 0.0, 0.0, 24.0, 8.0, 10.0, c(0xe8c060));
                m.b(&t, 0.0, 0.0, 10.0, 26.0, 10.0, 1.2, c(0xf4ecd4));
                for s in [-12.0, 12.0] {
                    m.b(&t, s, -3.0, 0.0, 1.2, 1.2, 25.0, c(0xf4ecd4));
                }
                m.b(&t, 0.0, -2.4, 19.0, 26.0, 1.2, 7.0, c(0xf4f0a0));
                if let Some(wl) = Wall::facing(m, &v, &t, 24.0, -1.6) {
                    wl.text(m, &v, "LEMON", 0.0, 20.4, 1.0, 0.3, c(0x3a8a3a), false);
                }
                m.b(&t, 6.0, 0.0, 11.2, 4.0, 4.0, 5.0, c(0xffe850));
                mini(m, &v, &scl(&yaw(&mv(&t, -3.0, -7.0, 0.0), FRAC_PI_2), 0.4), seed, 0.0, (self.t * 3.0).sin() * 0.4 + 2.2);
                self.person_at(m, x + 24.0, y + 1.0, seed + 2, PI);
            }
        }
    }
}

/// An umbrella over a toy person.
pub(crate) fn umbrella(m: &mut M, t: &T, seed: i32) {
    let col = if seed % 2 == 0 { party(seed) } else { c(0x2a2e3a) };
    m.b(t, 5.0, 5.0, 22.0, 1.0, 1.0, 22.0, c(0xc8ccd0));
    m.b(t, 3.0, 2.0, 41.0, 28.0, 28.0, 2.0, col);
    m.b(t, 3.0, 2.0, 43.0, 20.0, 20.0, 2.4, lighten(col, 0.08));
    m.b(t, 3.0, 2.0, 45.4, 9.0, 9.0, 2.0, lighten(col, 0.14));
}


pub fn dumpster(m: &mut M, t: &T) {
    m.b(t, 0.0, 0.0, 0.0, 22.0, 12.0, 11.0, c(0x2f6a48));
    m.b(t, 0.0, 0.0, 11.0, 23.0, 13.0, 1.6, c(0x24503a));
    for x in [-7.0, 0.0, 7.0] {
        m.b(t, x, 6.2, 1.0, 1.4, 1.0, 9.0, c(0x24503a));
    }
}

pub(crate) fn shipping_box(m: &mut M, t: &T, col: Color) {
    m.b(t, 0.0, 0.0, 0.0, 52.0, 20.0, 21.0, col);
    for j in 0..8 {
        m.b(t, -22.0 + j as f32 * 6.3, 10.2, 1.5, 2.2, 1.0, 18.0, darken(col, 0.22));
    }
    m.s(t, 0.0, 0.0, 21.0, 53.0, 21.0, 1.2, snowy(lighten(col, 0.1)));
}

pub fn truck(m: &mut M, t: &T, col: Color) {
    let k = c(0x17191c);
    for x in [-24.0, -15.0, 18.0] {
        for s in [-7.6, 7.6] {
            m.b(t, x, s, 0.0, 7.0, 3.0, 7.0, k);
        }
    }
    m.b(t, -10.0, 0.0, 5.0, 46.0, 17.0, 20.0, col);
    m.b(t, -10.0, 0.0, 24.6, 46.6, 17.6, 1.2, lighten(col, 0.12));
    m.b(t, 21.0, 0.0, 4.0, 14.0, 16.0, 15.0, c(0x2c5a9a));
    m.b(t, 25.0, 0.0, 11.5, 6.6, 16.4, 6.0, c(0x9fd0f0));
    for s in [-5.5, 5.5] {
        m.e(t, 28.2, s, 6.0, 0.8, 3.0, 2.4, c(0xfff3c0));
        m.e(t, -33.2, s, 6.0, 0.8, 3.0, 2.0, c(0xe03030));
    }
}

/// One train car; the engine is the yellow one.
pub fn train_car(m: &mut M, x: f32, y: f32, col: Color, engine: bool) {
    let t = at(x, y, 3.6);
    m.disc(x, y, 36.0, 2.2, Color::new(0.0, 0.0, 0.0, 0.4), true);
    for dx in [-22.0, -12.0, 12.0, 22.0] {
        m.b(&t, dx, 0.0, 0.0, 7.0, 15.0, 6.0, c(0x1c1e22));
    }
    m.b(&t, 0.0, 0.0, 5.0, 64.0, 19.0, 4.0, c(0x2c3036));
    m.b(&t, 0.0, 0.0, 9.0, 62.0, 18.0, if engine { 12.0 } else { 19.0 }, col);
    if engine {
        m.b(&t, -14.0, 0.0, 21.0, 24.0, 18.0, 11.0, col);
        m.e(&t, -1.6, 0.0, 24.0, 0.8, 14.0, 5.0, c(0xcfeaff));
        m.e(&t, -14.0, 9.4, 24.0, 18.0, 0.8, 5.0, c(0xffe6a0));
        m.b(&t, 10.0, 9.4, 13.0, 40.0, 0.8, 3.0, c(0x2a2e34));
        m.cyl(&t, 18.0, 0.0, 21.0, 3.6, 5.0, c(0x2c3036));
        m.e(&t, 31.6, 0.0, 14.0, 0.8, 6.0, 4.0, c(0xfff6d0));
    } else {
        for k in 0..7 {
            m.b(&t, -26.0 + k as f32 * 8.7, 9.4, 10.0, 2.0, 1.0, 17.0, darken(col, 0.25));
        }
        m.b(&t, 0.0, 9.8, 10.0, 15.0, 1.0, 15.0, darken(col, 0.35));
        m.s(&t, 0.0, 0.0, 28.0, 62.0, 18.0, 1.4, snowy(lighten(col, 0.1)));
    }
}

