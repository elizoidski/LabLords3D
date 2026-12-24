//! What stands in the city: the typical building of every district, and the special places.
//! Which block gets what is decided in town.rs.
use crate::areas::AK;
use crate::blocky::*;
use crate::city::*;
use crate::defs::*;
use crate::kit::*;
use crate::more::*;
use crate::render::*;
use macroquad::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const NEON: [u32; 6] = [0xff4df0, 0x4dfff0, 0xffc63d, 0x9a6aff, 0xff5a5a, 0x7aff6a];
pub const TERRA: [u32; 4] = [0xc06038, 0xb0502e, 0xcc7444, 0xa84a34];

impl City<'_> {
    pub(crate) fn cx(&self) -> Cx {
        Cx { t: self.t, lod: self.lod, eye: self.eye }
    }
    /// Claim a spot for something tall and give the frame to build it in, already sunk if it would hide
    /// play. None when something real stands there. Also lowers giants when the camera comes down close.
    pub(crate) fn seat(&mut self, m: &mut M, b: &Bk, i: i32, x: f32, y: f32, w: f32, d: f32, h: f32) -> Option<T> {
        let k = self.stand((b.bx, b.by, i), x, y, w, d, h)?.min(self.eye.y * 0.62 / h);
        m.shadow(x - w / 2.0, y - d / 2.0, w, d, (h * k).min(130.0));
        Some(scl_h(&at(x, y, 2.0), k))
    }
    /// A street or garden tree that steps aside and sinks like everything else.
    pub(crate) fn tre(&mut self, m: &mut M, b: &Bk, i: i32, x: f32, y: f32, r: f32) {
        if let Some(s) = self.stand((b.bx, b.by, i), x, y, 16.0, 14.0, r * 3.0) {
            if s > 0.6 { tree(m, x, y, r, i as f32) } else { bush(m, x, y, r * 0.6) }
        }
    }
    pub(crate) fn blossom(&mut self, m: &mut M, b: &Bk, i: i32, x: f32, y: f32, r: f32, col: Color) {
        if let Some(s) = self.stand((b.bx, b.by, i), x, y, 16.0, 14.0, r * 3.0) {
            if s > 0.6 { bloom(m, x, y, r, i as f32, col) } else { bush(m, x, y, r * 0.6) }
        }
    }

    // ---------- typical buildings ----------

    /// The usual building of this kind of district, filling w x d round (x, y).
    pub(crate) fn unit(&mut self, m: &mut M, b: &Bk, k: AK, i: i32, x: f32, y: f32, w: f32, d: f32) {
        let r = hsh(b.seed() + i, i, 1);
        match k {
            AK::Core => {
                let h = 46.0 + sky_line(b.bx, b.by) * (90.0 + 170.0 * r) + r * 22.0;
                self.tall(m, b, i, x, y, w, d, h);
            }
            AK::Neon => self.club(m, b, i, x, y, w, d),
            AK::Lantern => self.shophouse(m, b, i, x, y, w, d),
            AK::Old => self.crooked(m, b, i, x, y, w, d),
            AK::Campus => self.hall(m, b, i, x, y, w, d),
            AK::Iron => self.shed(m, b, i, x, y, w, d),
            AK::Docks => self.dockhouse(m, b, i, x, y, w, d),
            AK::Villas => self.villa(m, b, i, x, y, w, d),
            AK::Brick => self.walkup(m, b, i, x, y, w, d),
            _ => self.house(m, (b.bx, b.by, i), x, y, w.min(d * 1.3) * 1.14),
        }
    }

    /// Tower of any height: glass, steel, stone or brick, in several shapes, with something on the roof.
    pub(crate) fn tall(&mut self, m: &mut M, b: &Bk, i: i32, x: f32, y: f32, w: f32, d: f32, h: f32) {
        let r = |k: u32| hsh(b.bx * 13 + i * 5, b.by * 29 + i, 4200 + k);
        let Some(t) = self.seat(m, b, i, x, y, w + 4.0, d + 4.0, h + 10.0) else { return };
        let v = self.cx();
        let seed = b.seed() + i * 7;
        let sty = [Sty::Glass, Sty::Punch, Sty::Ribbon, Sty::Fins, Sty::Glass][(r(1) * 4.99) as usize];
        let wall = match sty {
            Sty::Glass => pick(&[0x34506e, 0x2c5a68, 0x3c4470, 0x48606c], r(2)),
            Sty::Punch => pick(&[0x9a5c44, 0xb4a890, 0xc8bca4, 0x8a6a5a, 0x7a4238], r(2)),
            Sty::Ribbon => pick(&[0xc8ccd0, 0x8a96a4, 0xd4c8b0, 0x5c6a7c], r(2)),
            Sty::Fins => pick(&[0xa8adb4, 0x5a5048, 0x3c444e, 0xb89a78], r(2)),
        };
        let glow = if sty == Sty::Glass { c(0xc8e8ff) } else { c(0xffd890) };
        let (fl, cw) = if sty == Sty::Glass { (12.0, 12.0) } else { (14.0, 13.0) };
        let col = pick(&NEON, r(3));
        let shape = if h < 70.0 { 0 } else { (r(5) * 6.0) as i32 };
        let base = 30.0f32.min(h * 0.5);
        m.b(&t, 0.0, 0.0, 0.0, w, d, base, if shape == 0 { wall } else { darken(wall, 0.12) });
        shop(m, &v, &t, w, d, one(&["CAFE", "BANK", "DELI", "GYM", "TAILOR", "BOOKS", "LOANS", "PRESS", "SUSHI", "BREW", "OPTICS"], r(4)), col, wall);
        // tiers: (width, depth, bottom, top, x, y)
        let mut tiers: Vec<(f32, f32, f32, f32, f32, f32)> = vec![];
        match shape {
            1 | 2 => {
                let (a, bb) = (base + (h - base) * 0.45, base + (h - base) * 0.78);
                tiers.push((w - 2.0, d - 2.0, base, a, 0.0, 0.0));
                tiers.push((w * 0.78, d * 0.78, a, bb, 0.0, 0.0));
                tiers.push((w * 0.56, d * 0.56, bb, h, 0.0, 0.0));
            }
            3 => {
                // two slabs pushed into each other
                tiers.push((w * 0.62, d * 0.94, base, h * 0.8, -w * 0.18, 0.0));
                tiers.push((w * 0.60, d * 0.62, base, h, w * 0.17, -d * 0.1));
            }
            4 => {
                // eight-sided shaft
                let (ra, n) = (w.min(d) * 0.5, 8);
                m.s(&t, 0.0, 0.0, base, w, d, 1.4, snowy(darken(wall, 0.2)));
                let side = ra * 2.0 * (PI / n as f32).tan() * 0.97;
                for j in 0..n {
                    let q = yaw(&t, j as f32 / n as f32 * TAU);
                    if let Some(wl) = Wall::facing(m, &v, &q, side, ra) {
                        wl.q(m, 0.0, base, side * 1.04, h - base, 0.0, wall, false);
                        panes(m, &v, &wl, base + 3.0, h - 3.0, fl, cw, seed + j, sty, glow);
                    }
                }
                for j in 0..2 {
                    let q = yaw(&t, j as f32 * PI / 4.0);
                    let s = ra * 1.0;
                    for a in 0..2 {
                        let (sw, sd) = if a == 0 { (s * 2.0, s * 0.82) } else { (s * 0.82, s * 2.0) };
                        m.b(&q, 0.0, 0.0, h - 1.0 + j as f32 * 0.3 + a as f32 * 0.15, sw, sd, 2.0, snowy(lighten(wall, 0.1)));
                    }
                }
                self.crown(m, &t, ra * 1.3, ra * 1.3, h + 1.0, seed, col);
            }
            5 => {
                // leaning top: a shaft with a slanted glass cap
                tiers.push((w - 2.0, d - 2.0, base, h * 0.86, 0.0, 0.0));
                let n = 5;
                for j in 0..n {
                    let k = j as f32 / n as f32;
                    m.b(&t, 0.0, -d * 0.5 * k, h * 0.86, w - 4.0 - j as f32 * 0.4, (d - 4.0) * (1.0 - k), h * 0.14 * (j + 1) as f32 / n as f32, mix(wall, c(0x9cd8f0), 0.25 + k * 0.3));
                }
            }
            _ => tiers.push((w, d, base, h, 0.0, 0.0)),
        }
        let last = tiers.len();
        for (j, &(tw, td, z0, z1, dx, dy)) in tiers.iter().enumerate() {
            let q = mv(&t, dx, dy, 0.0);
            if z0 > 0.0 {
                m.b(&q, 0.0, 0.0, z0, tw, td, z1 - z0, wall);
            }
            windows(m, &v, &q, tw, td, z0 + 2.0, z1 - 3.0, fl, cw, seed + j as i32 * 11, sty, glow);
            if shape != 5 {
                m.s(&q, 0.0, 0.0, z1, tw, td, 1.2, snowy(darken(wall, 0.25)));
                if v.lod > 0 || j + 1 == last {
                    rim(m, &q, tw + 1.6, td + 1.6, z1, lighten(wall, 0.12), 4.0);
                }
                if j + 1 == last {
                    self.crown(m, &q, tw, td, z1 + 1.2, seed, col);
                } else if v.lod > 0 && shape < 3 {
                    // terrace gardens on the setbacks
                    for s in [-1.0, 1.0] {
                        m.b(&q, s * tw * 0.3, td / 2.0 - 5.0, z1 + 1.0, tw * 0.3, 5.0, 4.4, snowy(c(0x3f8a44)));
                    }
                }
            }
        }
        // a name running down the corner
        if v.lod > 0 && r(6) < 0.45 && h > 64.0 && shape != 4 {
            let name = one(&["HOTEL", "PLAZA", "TOWER", "OFFICE", "INVEST", "MEDIA"], r(7));
            let px = 1.7;
            let z = h.min(120.0) * 0.8;
            let sx = w / 2.0 - 7.0;
            if (name.len() as f32) * px * 6.0 < z - base {
                m.b(&t, sx, d / 2.0 + 2.6, z - name.len() as f32 * px * 6.0 - 2.0, 8.6, 5.0, name.len() as f32 * px * 6.0 + 4.0, c(0x14161b));
                if let Some(wl) = Wall::new(m, &v, &t, 0, w, d) {
                    wl.down(m, &v, name, sx, z, px, 5.4, pick(&NEON, r(8)), true);
                }
            }
        }
    }

    /// Something on the roof: helipad, garden, tank, sign, spire, pool or plant room.
    fn crown(&self, m: &mut M, t: &T, w: f32, d: f32, h: f32, seed: i32, col: Color) {
        let v = self.cx();
        let r = |k: u32| hsh(seed, 77, k);
        let hut = c(0x8a9098);
        if v.lod == 0 {
            m.b(t, w * 0.18, -d * 0.18, h, w * 0.3, d * 0.28, 9.0, hut);
        }
        match (r(1) * 8.0) as i32 {
            0 if w > 44.0 => {
                m.b(t, 0.0, 0.0, h, 36.0, 36.0, 3.0, c(0x3c424a));
                m.e(t, 0.0, 0.0, h + 3.0, 30.0, 30.0, 0.2, c(0xe8c040));
                m.b(t, 0.0, 0.0, h + 3.0, 26.0, 26.0, 0.5, c(0x3c424a));
                for s in [-6.0, 6.0] {
                    m.b(t, s, 0.0, h + 3.0, 3.0, 16.0, 0.9, c(0xf0f0ea));
                }
                m.b(t, 0.0, 0.0, h + 3.0, 10.0, 3.0, 0.9, c(0xf0f0ea));
                if v.lod > 0 {
                    for (a, b) in [(-17.0, -17.0), (17.0, -17.0), (-17.0, 17.0), (17.0, 17.0)] {
                        m.e(t, a, b, h + 3.0, 2.0, 2.0, 2.0, if blink(v.t, 0.8, 0.0) { c(0xff4030) } else { c(0x601818) });
                    }
                }
            }
            1 | 2 => {
                // roof garden
                m.s(t, 0.0, 0.0, h, w - 10.0, d - 10.0, 1.6, lawn(m));
                for j in 0..4u32 {
                    let (px, py) = ((r(10 + j) - 0.5) * (w - 24.0), (r(20 + j) - 0.5) * (d - 24.0));
                    m.b(t, px, py, h + 1.6, 2.0, 2.0, 6.0, c(0x6a4a30));
                    m.s(t, px, py, h + 6.0, 10.0, 10.0, 7.0, snowy(c(0x3a8a48)));
                }
                if v.lod > 0 {
                    m.b(t, 0.0, d * 0.28, h + 1.6, w * 0.4, 4.0, 2.0, c(0x9a6c40));
                }
            }
            3 => water_tower(m, t, -w * 0.18, -d * 0.12, h),
            4 if w > 54.0 => billboard(m, &mv(t, 0.0, d * 0.28, h), r(3), v.t),
            5 if h > 90.0 => {
                m.cone(t, 0.0, 0.0, h, w.min(d) * 0.42, 1.5, w.min(d) * 0.7, mix(col, c(0xd8c070), 0.6), Mat::Plain);
                m.b(t, 0.0, 0.0, h + w.min(d) * 0.6, 2.0, 2.0, 30.0, c(0xc8d0d8));
            }
            6 => {
                // a pool up here, why not
                let (pc, g) = pool_col(m);
                m.b(t, 0.0, d * 0.1, h, w * 0.6, d * 0.4, 1.6, c(0xe0dccc));
                m.part(t, 0.0, d * 0.1, h, w * 0.5, d * 0.3, 2.0, pc, if g { Mat::Glow } else { Mat::Plain });
                if v.lod > 0 {
                    for j in 0..3 {
                        m.b(t, -w * 0.2 + j as f32 * w * 0.2, d * 0.36, h, 5.0, 9.0, 2.0, party(j));
                    }
                }
            }
            _ => {
                m.b(t, w * 0.2, -d * 0.2, h, w * 0.32, d * 0.3, 12.0, hut);
                if v.lod > 0 {
                    ac(m, t, -w * 0.24, -d * 0.2, h, v.t + r(5));
                    ac(m, t, -w * 0.1, d * 0.2, h, v.t + r(6));
                }
            }
        }
        if h > 105.0 {
            m.b(t, 0.0, -d * 0.1, h, 2.4, 2.4, 34.0, c(0x9aa2ac));
            m.e(t, 0.0, -d * 0.1, h + 34.0, 3.6, 3.6, 3.6, if blink(v.t, 0.6, r(13)) { c(0xff3030) } else { c(0x501414) });
        }
    }

    /// Neon Strip: a dark box edged in light with a big sign.
    fn club(&mut self, m: &mut M, b: &Bk, i: i32, x: f32, y: f32, w: f32, d: f32) {
        let r = |k: u32| hsh(b.seed() + i * 3, i, 4400 + k);
        let h = 34.0 + r(1) * 46.0;
        let Some(t) = self.seat(m, b, i, x, y, w, d, h + 26.0) else { return };
        let v = self.cx();
        let wall = pick(&[0x4a3478, 0x34407c, 0x742e58, 0x2a5a68, 0x5e2a54, 0x3a3a44, 0x7a4430], r(2));
        let (a, bb) = (pick(&NEON, r(3)), pick(&NEON, (r(3) + 0.4).fract()));
        m.b(&t, 0.0, 0.0, 0.0, w, d, h, wall);
        m.s(&t, 0.0, 0.0, h, w, d, 1.2, snowy(darken(wall, 0.1)));
        let run = (v.t * 6.0) as i32;
        if h > 52.0 {
            windows(m, &v, &t, w, d, 34.0, h - 6.0, 13.0, 13.0, b.seed() + i, Sty::Punch, lighten(bb, 0.35));
        }
        // light along the edges of the roof, chasing
        let n = if v.lod == 0 { 2 } else { (w / 9.0) as i32 };
        for j in 0..n {
            let on = v.lod == 0 || (j + run) % 4 != 0;
            m.part(&t, -w / 2.0 + (j as f32 + 0.5) * w / n as f32, d / 2.0 + 0.6, h - 1.0, w / n as f32 - 1.0, 2.0, 2.6, if on { a } else { darken(a, 0.6) }, if on { Mat::Glow } else { Mat::Plain });
        }
        for s in [-1.0, 1.0] {
            m.e(&t, s * (w / 2.0 + 0.4), d / 2.0 + 0.4, 0.0, 2.0, 2.0, h, a);
            m.e(&t, s * (w / 2.0 + 0.4), 0.0, h - 1.0, 1.6, d, 2.6, a);
        }
        let name = one(&["CLUB", "BAR", "DISCO", "LUCKY", "WOW", "DICE", "KARAOKE", "777", "LOUNGE", "LASER", "RETRO", "VELVET", "TIKI", "BINGO", "FEVER", "MOON", "ECHO", "JACKPOT", "ZEBRA"], r(4));
        if let Some(wl) = Wall::new(m, &v, &t, 0, w, d) {
            // doors, and an equaliser jumping to the beat
            wl.q(m, 0.0, 0.0, 22.0, 17.0, 0.7, lighten(bb, 0.2), true);
            wl.q(m, 0.0, 0.0, 14.0, 14.0, 1.0, c(0x181420), false);
            if v.lod > 0 {
                let e = ((w - 34.0) / 2.0 / 6.0) as i32;
                for s in [-1.0, 1.0] {
                    for j in 0..e {
                        let k = 3.0 + ((v.t * 5.0 + j as f32 * 1.3 + r(5) * 9.0).sin().abs()) * 13.0;
                        wl.q(m, s * (15.0 + j as f32 * 6.0), 2.0, 4.0, k, 0.8, mix(a, bb, k / 16.0), true);
                    }
                }
            }
            let px = ((w * 0.86) / (name.len() as f32 * 4.0)).min(3.0);
            m.b(&t, 0.0, d / 2.0 + 1.6, 20.0, w * 0.94, 3.4, px * 5.0 + 4.0, c(0x120e1c));
            let fl = if (v.t * 9.0 + r(7) * 50.0).sin() > 0.97 { 0.5 } else { 0.0 };
            wl.text(m, &v, name, 0.0, 22.0, px, 3.6, darken(a, fl), true);
            m.b(&t, 0.0, d / 2.0 + 6.0, 17.6, 28.0, 12.0, 1.4, darken(bb, 0.35));
        }
        // roof toy: star, dice, cocktail glass or a spinning disc
        match (r(8) * 8.0) as i32 {
            5 | 6 => {
                // open-air dance floor with its squares changing colour
                let (nx, ny) = if v.lod == 0 { (3, 2) } else { (5, 4) };
                let (sx, sy) = (w * 0.74 / nx as f32, d * 0.6 / ny as f32);
                for j in 0..nx * ny {
                    let (a, b) = ((j % nx) as f32 - (nx - 1) as f32 / 2.0, (j / nx) as f32 - (ny - 1) as f32 / 2.0);
                    let col = party(j * 5 + j / nx + (v.t * 1.5) as i32);
                    m.e(&t, a * sx, b * sy, h + 1.2, sx - 1.0, sy - 1.0, 0.8, darken(col, 0.25));
                }
                if v.lod > 0 {
                    for j in 0..4 {
                        let hop = (v.t * 5.0 + j as f32 * 1.7).sin().abs() * 2.0;
                        let q = scl(&yaw(&mv(&t, (j as f32 - 1.5) * w * 0.17, (j % 2) as f32 * d * 0.2 - d * 0.1, h + 2.0 + hop), v.t + j as f32 * 2.0), 0.56);
                        mini(m, &v, &q, b.seed() + i + j, 0.4, 2.2 + hop * 0.2);
                    }
                }
            }
            7 => {
                // pool deck with parasols
                m.b(&t, 0.0, 0.0, h + 1.2, w * 0.6, d * 0.44, 1.4, c(0xe8e0f0));
                m.e(&t, 0.0, 0.0, h + 2.0, w * 0.52, d * 0.34, 1.0, c(0x38c0e8));
                for s in [-1.0, 1.0] {
                    m.b(&t, s * w * 0.36, d * 0.26, h, 1.4, 1.4, 14.0, WHITE);
                    m.cone(&t, s * w * 0.36, d * 0.26, h + 13.0, 11.0, 1.0, 5.0, bb, Mat::Plain);
                }
            }
            0 => {
                let q = yaw(&mv(&t, 0.0, 0.0, h + 1.0), v.t * 0.8);
                m.b(&q, 0.0, 0.0, 0.0, 3.0, 3.0, 8.0, c(0x4a5058));
                m.e(&q, 0.0, 0.0, 13.0, 22.0, 4.0, 5.0, bb);
                m.e(&q, 0.0, 0.0, 7.0, 5.0, 4.0, 18.0, bb);
            }
            1 => {
                let q = yaw(&mv(&t, w * 0.1, 0.0, h + 1.0), 0.5);
                m.b(&q, 0.0, 0.0, 0.0, 17.0, 17.0, 17.0, c(0xf4f0e8));
                for (px, z) in [(-5.0, 3.0), (5.0, 3.0), (0.0, 7.5), (-5.0, 12.0), (5.0, 12.0)] {
                    m.b(&q, px, 8.6, z, 2.6, 0.6, 2.6, c(0xc02838));
                }
                m.b(&q, 0.0, 0.0, 17.0, 4.0, 4.0, 0.5, c(0xc02838));
            }
            2 => {
                m.b(&t, 0.0, 0.0, h + 1.0, 14.0, 14.0, 1.6, bb);
                m.e(&t, 0.0, 0.0, h + 2.6, 2.4, 2.4, 10.0, bb);
                m.cone(&t, 0.0, 0.0, h + 12.0, 2.0, 11.0, 9.0, a, Mat::Glow);
                m.ball(&t, 6.0, 0.0, h + 22.0, 3.0, c(0xff5040), Mat::Glow);
            }
            3 => {
                ac(m, &t, -w * 0.2, 0.0, h + 1.2, v.t);
                m.b(&t, w * 0.2, -d * 0.15, h + 1.2, 20.0, 16.0, 9.0, darken(wall, 0.2));
            }
            _ => billboard(m, &mv(&t, 0.0, d * 0.2, h + 1.2), r(9), v.t),
        }
    }

    /// Lantern Row: tiled roofs with turned-up corners, balconies and hanging lanterns.
    fn shophouse(&mut self, m: &mut M, b: &Bk, i: i32, x: f32, y: f32, w: f32, d: f32) {
        let r = |k: u32| hsh(b.seed() + i * 3, i, 4500 + k);
        let floors = 1 + (r(1) * 2.6) as i32;
        let h = 20.0 + floors as f32 * 18.0 + i.rem_euclid(3) as f32 * 0.7;
        let Some(t) = self.seat(m, b, i, x, y, w + 6.0, d + 6.0, h + 14.0) else { return };
        let v = self.cx();
        let wall = pick(&[0xe4d4b4, 0xc84838, 0x3a8a80, 0xe0b060, 0xd8c8b8, 0xa83a34], r(2));
        let tile = pick(&[0x2f6a5c, 0x9a2c28, 0x34486a, 0x4a4440], r(3));
        let red = c(0xa82c26);
        m.b(&t, 0.0, 0.0, 0.0, w, d, h, wall);
        shop(m, &v, &t, w, d, one(&["NOODLES", "TEA", "DUMPLING", "WOK", "BAO", "SILK", "RICE", "SPICE", "HERBS", "SOUP"], r(4)), pick(&[0xff5038, 0xffc850, 0x5affc0], r(5)), wall);
        for f in 1..=floors {
            let z = 14.0 + f as f32 * 18.0;
            // little roof over each floor, then a balcony with a rail
            if f > 1 {
                m.b(&t, 0.0, d / 2.0 + 3.0, z - 5.0, w + 6.0, 8.0, 2.6, snowy(tile));
            }
            if let Some(wl) = Wall::new(m, &v, &t, 0, w, d) {
                panes(m, &v, &wl, z, z + 14.0, 14.0, 12.0, b.seed() + i * 5 + f, Sty::Punch, c(0xffc870));
            }
            if v.lod > 0 {
                m.b(&t, 0.0, d / 2.0 + 5.6, z + 2.4, w, 1.0, 1.2, red);
                for j in 0..=(w / 14.0) as i32 {
                    m.b(&t, -w / 2.0 + j as f32 * w / (w / 14.0).floor(), d / 2.0 + 5.6, z - 3.0, 1.4, 1.4, 6.0, red);
                }
            }
        }
        for s in 1..4 {
            if s != 2 {
                if let Some(wl) = Wall::new(m, &v, &t, s, w, d) {
                    panes(m, &v, &wl, 22.0, h - 4.0, 18.0, 16.0, b.seed() + i * 9, Sty::Punch, c(0xffc870));
                }
            }
        }
        if r(6) < 0.7 {
            pagoda_roof(m, &t, w, d, h, tile, v.lod);
            if r(6) < 0.25 {
                m.b(&t, 0.0, 0.0, h + 11.0, w * 0.42, d * 0.42, 12.0, wall);
                pagoda_roof(m, &t, w * 0.42, d * 0.42, h + 23.0, tile, v.lod);
            }
        } else {
            gab(m, &t, 0.0, 0.0, h, w + 10.0, d + 10.0, 14.0, snowy(tile), darken(wall, 0.1));
            m.b(&t, 0.0, 0.0, h + 13.0, w + 12.0, 3.4, 2.6, darken(tile, 0.2));
        }
        if v.lod > 0 {
            for s in [-1.0, 1.0] {
                m.e(&t, s * (w / 2.0 - 5.0), d / 2.0 + 8.0, 15.0, 5.0, 5.0, 6.0, c(0xff5038));
                m.b(&t, s * (w / 2.0 - 5.0), d / 2.0 + 8.0, 21.0, 2.6, 2.6, 1.0, c(0x4a2018));
            }
            // tall shop sign with made-up characters
            if r(7) < 0.6 {
                let sx = (w / 2.0 - 5.0) * if r(8) < 0.5 { 1.0 } else { -1.0 };
                m.b(&t, sx, d / 2.0 + 4.0, 26.0, 8.0, 3.0, 24.0, c(0x2a1614));
                if let Some(wl) = Wall::new(m, &v, &t, 0, w, d) {
                    let col = pick(&[0xff5038, 0xffd060, 0xff6ad8], r(9));
                    for j in 0..3 {
                        for q in 0..9 {
                            if hsh(b.seed() + i * 11 + j, q, 12) < 0.62 {
                                wl.q(m, sx + (q % 3 - 1) as f32 * 1.9, 28.0 + j as f32 * 7.2 + (q / 3) as f32 * 1.9, 1.9, 1.9, 5.8, col, true);
                            }
                        }
                    }
                }
            }
        }
    }

    /// Old Quarter: leaning plaster houses with timber frames and terracotta roofs.
    fn crooked(&mut self, m: &mut M, b: &Bk, i: i32, x: f32, y: f32, w: f32, d: f32) {
        let r = |k: u32| hsh(b.seed() + i * 3, i, 4600 + k);
        let floors = 2 + (r(1) * 1.7) as i32;
        let h = floors as f32 * 16.0 + 4.0;
        let Some(t) = self.seat(m, b, i, x, y, w, d, h + 20.0) else { return };
        let v = self.cx();
        let t = yaw(&t, (r(2) - 0.5) * 0.13);
        let (w, d) = (w - 5.0, d - 6.0);
        let wall = pick(&[0xe8d8b8, 0xe0b888, 0xd8a090, 0xc8d0b8, 0xe8c870, 0xb8c8d0], r(3));
        let beam = c(0x5a3c28);
        let tile = snowy(pick(&TERRA, r(4)));
        // each floor hangs a little further over the street
        for f in 0..floors {
            let o = f as f32 * 1.6;
            let z = if f == 0 { 0.0 } else { f as f32 * 16.0 + 2.0 };
            let q = mv(&t, 0.0, o * 0.5, 0.0);
            m.b(&q, 0.0, 0.0, z, w + o, d + o, 16.0 + if f == 0 { 2.0 } else { 0.0 }, if f == 0 { darken(wall, 0.12) } else { wall });
            if f == 0 {
                continue;
            }
            for s in 0..4 {
                let Some(wl) = Wall::new(m, &v, &q, s, w + o, d + o) else { continue };
                if v.lod > 0 {
                    wl.q(m, 0.0, z, wl.w, 1.8, 0.4, beam, false);
                    if r(5) < 0.6 {
                        let n = (wl.w / 15.0) as i32;
                        for j in 0..=n {
                            wl.q(m, -wl.w / 2.0 + 0.9 + j as f32 * (wl.w - 1.8) / n as f32, z, 1.8, 16.0, 0.5, beam, false);
                        }
                    }
                }
                let n = (wl.w / 15.0).max(1.0) as i32;
                for j in 0..n {
                    let px = -wl.w / 2.0 + (j as f32 + 0.5) * wl.w / n as f32;
                    let on = lit(m, b.seed() + i * 7 + j, f, 5 + s as u32);
                    wl.q(m, px, z + 5.0, 6.4, 7.6, 0.8, if on { c(0xffd080) } else { c(0x3a4652) }, on);
                    if v.lod > 0 && s == 0 {
                        let sh = pick(&[0x3a6a5a, 0x8a3a30, 0x3a5a8a], r(6));
                        for a in [-4.6, 4.6] {
                            wl.q(m, px + a, z + 4.6, 2.4, 8.4, 0.9, sh, false);
                        }
                        if hsh(b.seed() + j, i + f, 9) < 0.6 {
                            m.b(&q, px, (d + o) / 2.0 + 1.6, z + 3.0, 8.0, 2.6, 2.0, c(0x7a5434));
                            m.b(&q, px, (d + o) / 2.0 + 1.6, z + 5.0, 7.4, 2.4, 1.8, party(j + i));
                        }
                    }
                }
            }
        }
        if r(7) < 0.5 {
            shop(m, &v, &t, w, d, one(&["BAKERY", "CAFE", "CHEESE", "WINE", "BOOKS", "TOYS", "CLOCKS", "CANDLES", "HATS"], r(8)), pick(&[0xe8b050, 0xd86848, 0x70b088, 0x6a98c8], r(9)), wall);
        } else if let Some(wl) = Wall::new(m, &v, &t, 0, w, d) {
            wl.q(m, 0.0, 0.0, 10.0, 14.0, 0.6, pick(&[0x8a3a30, 0x3a5a4a, 0x4a4a78], r(10)), false);
            for s in [-1.0, 1.0] {
                wl.q(m, s * w * 0.3, 5.0, 9.0, 8.0, 0.6, c(0xffd890), true);
            }
        }
        let o = (floors - 1) as f32 * 1.6;
        let along = r(11) < 0.6;
        let q = if along { mv(&t, 0.0, o * 0.5, 0.0) } else { yaw(&mv(&t, 0.0, o * 0.5, 0.0), FRAC_PI_2) };
        let (gw, gd) = if along { (w, d) } else { (d, w) };
        let gh = 16.0 + r(12) * 8.0;
        gab(m, &q, 0.0, 0.0, h - 2.0, gw + o + 5.0, gd + o + 7.0, gh, tile, darken(wall, 0.05));
        m.b(&t, w * 0.26, -d * 0.2, h + 2.0, 6.0, 6.0, gh + 2.0, c(0xa06a50));
        if v.lod > 0 && along {
            // dormer window
            m.b(&t, -w * 0.18, d * 0.26, h + 2.0, 10.0, 10.0, 8.0, wall);
            m.e(&t, -w * 0.18, d * 0.26 + 5.2, h + 3.4, 5.0, 0.5, 5.0, c(0xffd890));
            m.b(&t, -w * 0.18, d * 0.26, h + 10.0, 12.0, 12.0, 2.0, tile);
        }
        if v.lod > 0 && r(13) < 0.4 {
            smoke(m, &t, w * 0.26, -d * 0.2, h + gh + 5.0, 3.0, 30.0, 4, Color::new(0.8, 0.8, 0.82, 0.3), v.t + r(14) * 5.0);
        }
    }

    /// University Hill: long brick halls with stone trim, slate roofs and ivy.
    fn hall(&mut self, m: &mut M, b: &Bk, i: i32, x: f32, y: f32, w: f32, d: f32) {
        let r = |k: u32| hsh(b.seed() + i * 3, i, 4700 + k);
        let h = 36.0 + (r(1) * 2.4).floor() * 14.0;
        let Some(t) = self.seat(m, b, i, x, y, w + 4.0, d + 4.0, h + 26.0) else { return };
        let v = self.cx();
        let wall = pick(&[0x9c4a38, 0xa85a40, 0x8a4434], r(2));
        let stone = c(0xe0d6c0);
        m.b(&t, 0.0, 0.0, 0.0, w, d, h, wall);
        m.b(&t, 0.0, 0.0, 0.0, w + 2.0, d + 2.0, 5.0, stone);
        m.b(&t, 0.0, 0.0, h - 3.0, w + 2.0, d + 2.0, 2.8, stone);
        windows(m, &v, &t, w, d, 8.0, h - 4.0, 14.0, 14.0, b.seed() + i, Sty::Punch, c(0xffdf9c));
        let long = w >= d;
        let q = if long { t } else { yaw(&t, FRAC_PI_2) };
        let (gw, gd) = if long { (w, d) } else { (d, w) };
        gab(m, &q, 0.0, 0.0, h, gw + 5.0, gd + 5.0, 17.0, snowy(c(0x4a5868)), wall);
        // porch with columns and a little pediment
        if w > 60.0 {
            m.b(&t, 0.0, d / 2.0 + 5.0, 0.0, 34.0, 12.0, 3.0, stone);
            for s in [-13.0, -5.0, 5.0, 13.0] {
                m.b(&t, s, d / 2.0 + 8.0, 3.0, 3.0, 3.0, 20.0, stone);
            }
            m.b(&t, 0.0, d / 2.0 + 5.0, 23.0, 34.0, 12.0, 3.0, stone);
            gab(m, &yaw(&mv(&t, 0.0, d / 2.0 + 5.0, 26.0), FRAC_PI_2), 0.0, 0.0, 0.0, 12.0, 36.0, 8.0, snowy(stone), stone);
            m.e(&t, 0.0, d / 2.0 + 0.8, 3.0, 11.0, 1.0, 15.0, c(0xffdf9c));
        }
        if v.lod > 0 {
            if r(3) < 0.5 {
                // cupola
                m.b(&t, 0.0, 0.0, h + 12.0, 14.0, 14.0, 14.0, stone);
                m.b(&t, 0.0, 7.3, h + 16.0, 6.0, 0.6, 7.0, c(0x4a5868));
                m.cone(&t, 0.0, 0.0, h + 26.0, 10.0, 0.6, 12.0, c(0x5a9a88), Mat::Plain);
            }
            if biome() != 1 {
                // ivy climbing one corner
                if let Some(wl) = Wall::new(m, &v, &t, 0, w, d) {
                    for j in 0..7u32 {
                        wl.q(m, -w / 2.0 + 4.0 + r(20 + j) * 16.0, r(30 + j) * h * 0.7, 6.0 + r(40 + j) * 6.0, 7.0, 1.0 + j as f32 * 0.06, snowy(c(0x3c7a3c)), false);
                    }
                }
            }
        }
    }

    /// Ironworks: sheds with sawtooth roofs, rust and pipes.
    fn shed(&mut self, m: &mut M, b: &Bk, i: i32, x: f32, y: f32, w: f32, d: f32) {
        let r = |k: u32| hsh(b.seed() + i * 3, i, 4800 + k);
        let h = 30.0 + r(1) * 18.0;
        let Some(t) = self.seat(m, b, i, x, y, w, d, h + 40.0) else { return };
        let v = self.cx();
        let wall = pick(&[0x7a5444, 0x5a6670, 0x8a6a4a, 0x6a4a44, 0x4e5a58], r(2));
        m.b(&t, 0.0, 0.0, 0.0, w, d, h, wall);
        if let Some(wl) = Wall::new(m, &v, &t, 0, w, d) {
            if v.lod > 0 {
                let n = (w / 8.0) as i32;
                for j in 0..n {
                    wl.q(m, -w / 2.0 + (j as f32 + 0.5) * w / n as f32, 0.0, 2.0, h, 0.4, darken(wall, 0.18), false);
                }
                for j in 0..3u32 {
                    wl.q(m, (r(10 + j) - 0.5) * w * 0.8, h * 0.55, 6.0, h * 0.45, 0.6, c(0x9a5a30), false);
                }
            }
            wl.q(m, -w * 0.22, 0.0, 26.0, 22.0, 0.8, c(0x2c2622), false);
            wl.q(m, -w * 0.22, 0.0, 22.0, 9.0 + (v.t * 3.0 + r(4) * 9.0).sin() * 1.5, 1.0, c(0xff8a30), true);
            wl.q(m, w * 0.22, 10.0, w * 0.34, 9.0, 0.8, c(0xffc870), true);
            m.b(&t, -w * 0.22, d / 2.0 + 2.0, 22.0, 30.0, 4.0, 2.0, c(0xe0b030));
            wl.text(m, &v, one(&["UNIT 3", "FORGE", "NO 9", "STEEL", "UNIT 7"], r(5)), w * 0.2, 21.0, 1.4, 0.8, c(0xe8e0c8), false);
        }
        // sawtooth roof with glass on the steep side
        let n = (w / 26.0).max(1.0) as i32;
        let s = w / n as f32;
        for j in 0..n {
            let q = mv(&t, -w / 2.0 + (j as f32 + 0.5) * s, 0.0, h);
            for a in 0..3 {
                let k = (a + 1) as f32 / 3.0;
                m.b(&q, s * 0.5 * (k - 1.0), 0.0, a as f32 * 4.0, s * k, d, 4.0, snowy(lighten(wall, 0.08 * a as f32)));
            }
            if v.lod > 0 {
                m.part(&q, s * 0.5 - 0.2, 0.0, 1.0, 0.8, d - 6.0, 9.0, c(0xa8c8d0), if m.night > 0.3 { Mat::Glow } else { Mat::Plain });
            }
        }
        // chimney
        if r(6) < 0.7 {
            let sh = 44.0 + r(7) * 34.0;
            let (px, py) = (w * 0.34, -d * 0.3);
            m.cone(&t, px, py, 0.0, 8.0, 5.6, h + sh, c(0x9a5a48), Mat::Plain);
            for z in [0.82, 0.92] {
                m.cyl(&t, px, py, (h + sh) * z, 7.0, 4.0, c(0xe8e0d0));
            }
            smoke(m, &t, px, py, h + sh, 8.0, 70.0, if v.lod == 0 { 4 } else { 8 }, Color::new(0.62, 0.62, 0.66, 0.42), v.t + r(8) * 9.0);
        }
    }

    /// The Docks: gabled warehouses with bold stripes and numbers.
    fn dockhouse(&mut self, m: &mut M, b: &Bk, i: i32, x: f32, y: f32, w: f32, d: f32) {
        let r = |k: u32| hsh(b.seed() + i * 3, i, 4900 + k);
        if r(0) < 0.4 {
            self.stacks(m, b, i, x, y, w, d);
            return;
        }
        let h = 32.0 + r(1) * 14.0;
        let Some(t) = self.seat(m, b, i, x, y, w, d, h + 18.0) else { return };
        let v = self.cx();
        let wall = pick(&[0x3a6a8a, 0xb04a3a, 0xd8d0bc, 0x3a7a6a, 0xc89a3a], r(2));
        m.b(&t, 0.0, 0.0, 0.0, w, d, h, wall);
        if let Some(wl) = Wall::new(m, &v, &t, 0, w, d) {
            wl.q(m, 0.0, h * 0.62, w, h * 0.2, 0.4, lighten(wall, 0.55), false);
            wl.text(m, &v, one(&["DOCK 4", "DOCK 7", "FISH", "CARGO", "PIER 2", "ROPES"], r(3)), 0.0, h * 0.62 + 1.0, 1.2, 0.8, darken(wall, 0.5), false);
            for j in 0..(w / 40.0).max(1.0) as i32 {
                let n = (w / 40.0).max(1.0).floor();
                let px = -w / 2.0 + (j as f32 + 0.5) * w / n;
                wl.q(m, px, 0.0, 26.0, 18.0, 0.6, c(0x24282e), false);
                wl.q(m, px, if hsh(i, j, 4) < 0.4 { 11.0 } else { 0.0 }, 23.0, if hsh(i, j, 4) < 0.4 { 7.0 } else { 17.0 }, 0.9, c(0xb4bac2), false);
            }
        }
        let q = yaw(&t, FRAC_PI_2);
        gab(m, &q, 0.0, 0.0, h, d + 4.0, w + 6.0, 15.0, snowy(pick(&[0x86909a, 0x6a4a40, 0x4a6470], r(4))), wall);
        if v.lod > 0 {
            for (j, s) in [-0.25, 0.25].into_iter().enumerate() {
                m.cyl(&t, 0.0, s * d, h + 13.0, 4.0, 6.0, c(0x9aa2aa));
                let q = yaw(&mv(&t, 0.0, s * d, h + 19.0), v.t * 3.0 + j as f32);
                m.b(&q, 0.0, 0.0, 0.0, 9.0, 2.0, 2.0, c(0xc8ced4));
            }
        }
    }
    /// A pile of shipping containers.
    pub(crate) fn stacks(&mut self, m: &mut M, b: &Bk, i: i32, x: f32, y: f32, w: f32, d: f32) {
        let (nx, ny) = (((w + 4.0) / 58.0).max(1.0) as i32, ((d + 2.0) / 25.0).max(1.0) as i32);
        let top = 3;
        let Some(t) = self.seat(m, b, i, x, y, w, d, 21.0 * top as f32) else { return };
        let v = self.cx();
        for a in 0..nx {
            for e in 0..ny {
                let n = (hsh(b.seed() + a * 7 + i, e, 61) * 3.7) as i32;
                for l in 0..n.min(top) {
                    let col = pick(&[0xd04434, 0x2e86c1, 0xf39c12, 0x27ae60, 0x9a52c0, 0xe0e0d8, 0x24608a], hsh(b.seed() + a + i * 3, e * 5 + l, 62));
                    let q = mv(&t, -w / 2.0 + 27.0 + a as f32 * 58.0, -d / 2.0 + 12.0 + e as f32 * 25.0, l as f32 * 21.0);
                    m.b(&q, 0.0, 0.0, 0.0, 52.0, 20.0, 20.4, col);
                    if l + 1 == n.min(top) {
                        m.s(&q, 0.0, 0.0, 20.4, 52.6, 20.6, 0.7, snowy(lighten(col, 0.1)));
                    }
                    if v.lod > 0 {
                        if let Some(wl) = Wall::new(m, &v, &q, 0, 52.0, 20.0) {
                            for j in 0..7 {
                                wl.q(m, -21.0 + j as f32 * 7.0, 1.5, 2.6, 17.0, 0.4, darken(col, 0.2), false);
                            }
                        }
                    }
                }
            }
        }
    }

    /// Silver Heights: white boxes, big glass, warm wood.
    pub(crate) fn villa(&mut self, m: &mut M, b: &Bk, i: i32, x: f32, y: f32, w: f32, d: f32) {
        let r = |k: u32| hsh(b.seed() + i * 3, i, 5000 + k);
        let Some(t) = self.seat(m, b, i, x, y, w, d, 46.0) else { return };
        let v = self.cx();
        let white = pick(&[0xd8d4ca, 0xc4c8cc, 0xd0b898, 0x9a8a7a, 0xb0563c, 0x6a7480], r(1));
        let deck = snowy(pick(&[0xa8a49a, 0x8a6a4c, 0x6a7078, 0xb8a88c], r(5)));
        let wood = pick(&[0x9a6a42, 0x7a5236, 0x4a4e54, 0xd8d4ca, 0xb88450], r(2));
        let f = if r(3) < 0.5 { 1.0 } else { -1.0 };
        let glow = c(0xffe2a4);
        // ground floor, and an upper box pushed out over the garden
        m.b(&t, 0.0, -d * 0.08, 0.0, w, d * 0.84, 20.0, white);
        m.b(&t, 0.0, -d * 0.08, 20.0, w + 5.0, d * 0.84 + 5.0, 2.4, deck);
        let q = mv(&t, f * w * 0.2, d * 0.04, 22.4);
        m.b(&q, 0.0, 0.0, 0.0, w * 0.56, d * 0.8, 17.0, wood);
        m.b(&q, 0.0, 0.0, 17.0, w * 0.56 + 5.0, d * 0.8 + 5.0, 2.4, snowy(pick(&[0xb8b4aa, 0x5a6068, 0x9a9488, 0x4a6a48], r(6))));
        if v.lod > 0 {
            m.b(&q, f * w * 0.1, -d * 0.1, 19.4, 16.0, 12.0, 1.0, c(0x24406a));
            m.b(&q, f * w * 0.1 - 18.0, -d * 0.1, 19.4, 16.0, 12.0, 1.0, c(0x24406a));
        }
        let night = m.night;
        let glass = |on: bool| if on { glow } else { mix(c(0x7ab8d4), c(0x26364a), night) };
        if let Some(wl) = Wall::new(m, &v, &mv(&t, 0.0, -d * 0.08, 0.0), 0, w, d * 0.84) {
            let n = (w / 17.0) as i32;
            for j in 0..n {
                let on = hsh(b.seed() + i, j, 3) < 0.25 + 0.5 * night;
                wl.q(m, -w / 2.0 + (j as f32 + 0.5) * w / n as f32, 1.0, w / n as f32 - 1.6, 17.0, 0.5, glass(on), on);
            }
        }
        if let Some(wl) = Wall::new(m, &v, &q, 0, w * 0.56, d * 0.8) {
            for j in 0..3 {
                let on = hsh(b.seed() + i, j, 4) < 0.2 + 0.5 * night;
                wl.q(m, (j as f32 - 1.0) * w * 0.18, 2.0, w * 0.17, 13.0, 0.5, glass(on), on);
            }
        }
        for s in [1, 3] {
            if let Some(wl) = Wall::new(m, &v, &q, s, w * 0.56, d * 0.8) {
                wl.q(m, 0.0, 6.0, d * 0.4, 6.0, 0.5, glass(night > 0.5), night > 0.5);
            }
        }
        // roof terrace on the low side
        if v.lod > 0 {
            let tx = -f * w * 0.3;
            m.b(&t, tx, d * 0.3, 22.4, w * 0.34, 1.0, 5.0, Color::new(0.7, 0.9, 1.0, 0.4));
            m.b(&t, tx, -d * 0.1, 22.4, 14.0, 7.0, 3.0, c(0x4a6a8a));
            m.b(&t, tx + 12.0, d * 0.1, 22.4, 5.0, 5.0, 3.0, c(0x6a5a4a));
            m.s(&t, tx + 12.0, d * 0.1, 25.4, 7.0, 7.0, 6.0, snowy(c(0x3a8a48)));
        }
    }

    /// The Brickyards: narrow walk-up flats side by side, with stoops and fire escapes.
    pub(crate) fn walkup(&mut self, m: &mut M, b: &Bk, i: i32, x: f32, y: f32, w: f32, d: f32) {
        let r = |k: u32| hsh(b.seed() + i * 3, i, 5100 + k);
        let floors = 3 + (r(1) * 2.2) as i32;
        let h = floors as f32 * 15.0 + 6.0;
        let Some(t) = self.seat(m, b, i, x, y, w, d, h + 12.0) else { return };
        let v = self.cx();
        let wall = pick(&[0x9a4a38, 0xb0603c, 0x7c4034, 0xa8764c, 0x8c5a4c, 0xc08a5c], r(2));
        let trim = pick(&[0xd8c8a8, 0x4a3a34, 0xb8b0a0], r(3));
        m.b(&t, 0.0, 0.0, 0.0, w, d, h, wall);
        m.s(&t, 0.0, 0.0, h, w, d, 1.0, snowy(pick(&[0x6a5a50, 0x8a4a3a, 0x7a7e80, 0x4e6a4c, 0x9a7a58, 0x56606a], r(10))));
        m.b(&t, 0.0, d / 2.0 + 1.6, h - 2.0, w + 2.0, 5.0, 5.0, trim);
        if v.lod > 0 {
            for j in 0..(w / 10.0) as i32 {
                m.b(&t, -w / 2.0 + 5.0 + j as f32 * 10.0, d / 2.0 + 1.6, h - 5.0, 2.6, 4.0, 3.0, trim);
            }
        }
        let corner = r(4) < 0.4;
        if corner {
            shop(m, &v, &t, w, d, one(&["PAWN", "DELI", "BARBER", "LAUNDRY", "TYRES", "PIZZA", "GYM", "VINYL", "DONUTS"], r(5)), pick(&NEON, r(6)), wall);
        }
        windows(m, &v, &t, w, d, if corner { 33.0 } else { 20.0 }, h - 5.0, 15.0, 13.0, b.seed() + i * 5, Sty::Punch, c(0xffd890));
        if !corner {
            // stoop: steps up to the door
            for j in 0..3 {
                m.b(&t, -w * 0.22, d / 2.0 + 3.0 + j as f32 * 4.0, 0.0, 14.0, 6.0, 7.5 - j as f32 * 2.4, c(0xa49a8c));
            }
            if let Some(wl) = Wall::new(m, &v, &t, 0, w, d) {
                wl.q(m, -w * 0.22, 7.5, 9.0, 13.0, 0.6, pick(&[0x3a5a3a, 0x2c4a7a, 0x8a2c2c, 0x2a2a2e], r(7)), false);
                wl.q(m, w * 0.18, 7.0, w * 0.34, 10.0, 0.6, c(0xffd890), true);
            }
        }
        if v.lod > 0 && r(8) < 0.65 {
            let fx = w * 0.2;
            let iron = c(0x2a2e34);
            for j in 0..floors - 1 {
                let z = 20.0 + j as f32 * 15.0;
                m.b(&t, fx, d / 2.0 + 4.0, z, 22.0, 6.0, 1.0, iron);
                m.b(&t, fx, d / 2.0 + 6.8, z + 5.0, 22.0, 0.8, 0.8, iron);
                if j + 1 < floors - 1 {
                    let s = if j % 2 == 0 { 1.0 } else { -1.0 };
                    m.bar(&t, (fx - s * 8.0, d / 2.0 + 5.0, z), (fx + s * 8.0, d / 2.0 + 5.0, z + 15.0), 1.4, iron, Mat::Plain);
                }
            }
        }
        // roof life: tank, washing, pigeon loft
        match (r(9) * 4.0) as i32 {
            0 => water_tower(m, &t, -w * 0.1, -d * 0.2, h + 1.0),
            1 if v.lod > 0 => {
                for s in [-1.0, 1.0] {
                    m.b(&t, s * w * 0.38, 0.0, h, 1.4, 1.4, 14.0, c(0x5a4a3a));
                }
                laundry(m, &v, &t, (-w * 0.38, 0.0, h + 13.0), (w * 0.38, 0.0, h + 13.0), b.seed() + i);
            }
            2 => {
                m.b(&t, w * 0.1, -d * 0.2, h + 1.0, 18.0, 12.0, 9.0, c(0x8a6a4a));
                m.b(&t, w * 0.1, -d * 0.2, h + 10.0, 20.0, 14.0, 1.4, snowy(c(0x4a5a4a)));
            }
            _ => m.b(&t, w * 0.18, -d * 0.25, h + 1.0, 14.0, 12.0, 11.0, darken(wall, 0.2)),
        }
    }

    // ---------- Downtown Core ----------

    pub(crate) fn spire(&mut self, m: &mut M, b: &Bk) {
        let (cx, cy) = (b.x + W / 2.0, b.y + 128.0);
        let v = self.cx();
        self.floor(m, b.x, b.y, W, c(0x727c88), true);
        m.ground(b.x + 40.0, b.y + 226.0, W - 80.0, 96.0, 2.25, c(0x8a94a0), true, 60.0);
        let h = 330.0;
        if let Some(t) = self.seat(m, b, 100, cx, cy, 170.0, 170.0, h) {
            let wall = c(0x2f4a68);
            m.b(&t, 0.0, 0.0, 0.0, 168.0, 168.0, 24.0, c(0xaab2ba));
            m.s(&t, 0.0, 0.0, 24.0, 172.0, 172.0, 3.0, snowy(c(0xc8ced4)));
            if let Some(wl) = Wall::new(m, &v, &t, 0, 168.0, 168.0) {
                wl.q(m, 0.0, 2.0, 156.0, 18.0, 0.6, c(0xffecc4), true);
                for j in 0..12 {
                    m.b(&t, -77.0 + j as f32 * 14.0, 85.0, 0.0, 3.0, 5.0, 24.0, c(0xd4dae0));
                }
                wl.text(m, &v, "APEX TOWER", 0.0, 27.5, 2.6, 2.4, c(0x7ae0ff), true);
            }
            // the shaft turns a little with every tier and gets slimmer
            let tiers = [(124.0, 27.0, 100.0), (104.0, 100.0, 168.0), (82.0, 168.0, 226.0), (60.0, 226.0, 270.0)];
            for (j, (w, z0, z1)) in tiers.into_iter().enumerate() {
                let q = yaw(&t, j as f32 * 0.2);
                m.b(&q, 0.0, 0.0, z0, w, w, z1 - z0, wall);
                windows(m, &v, &q, w, w, z0 + 1.0, z1 - 2.0, 12.0, 12.0, 700 + j as i32 * 9, Sty::Glass, c(0xd0ecff));
                m.s(&q, 0.0, 0.0, z1, w + 3.0, w + 3.0, 2.4, snowy(c(0xb4c0cc)));
                m.e(&q, 0.0, w / 2.0 + 1.6, z1 + 0.4, w + 3.4, 0.6, 1.6, c(0x7ae0ff));
            }
            m.cone(&t, 0.0, 0.0, 272.0, 26.0, 4.0, 30.0, c(0x9ad0ea), Mat::Plain);
            m.b(&t, 0.0, 0.0, 300.0, 3.4, 3.4, 28.0, c(0xd0d8e0));
            m.e(&t, 0.0, 0.0, 328.0, 5.0, 5.0, 5.0, if blink(self.t, 0.5, 0.0) { c(0xff3030) } else { c(0x601818) });
            if v.lod > 0 {
                // glass lift sliding up the front
                let z = 30.0 + ((self.t * 0.12).sin() * 0.5 + 0.5) * 62.0;
                m.e(&t, 30.0, 64.0, z, 11.0, 6.0, 9.0, c(0xfff0c0));
            }
        }
        if self.free(cx, b.y + 274.0, 40.0) {
            fountain(m, &v, cx, b.y + 274.0, 1.0);
        }
        for s in [-1.0, 1.0] {
            for j in 0..3 {
                self.tre(m, b, 40 + j + if s > 0.0 { 5 } else { 0 }, cx + s * (70.0 + j as f32 * 34.0), b.y + 296.0, 10.0);
            }
            if self.free(cx + s * 100.0, b.y + 246.0, 16.0) {
                flag(m, &at(cx + s * 100.0, b.y + 246.0, 2.0), 0.0, 0.0, 0.0, 50.0, if s > 0.0 { c(0x3a8ae0) } else { c(0xe8b040) }, self.t);
            }
        }
        self.person_at(m, cx - 52.0, b.y + 280.0, b.seed(), 0.2);
        self.person_at(m, cx + 56.0, b.y + 260.0, b.seed() + 1, 2.8);
    }

    pub(crate) fn twin(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.floor(m, b.x, b.y, W, c(0x5c6672), true);
        let cx = b.x + W / 2.0;
        let h = 120.0 + 120.0 * sky_line(b.bx, b.by);
        let col = pick(&[0x3a5a80, 0x346070, 0x5a5480], b.h(1));
        let y = b.y + 110.0;
        let mut up = 0;
        for (i, s) in [-1.0, 1.0].into_iter().enumerate() {
            let x = cx + s * 92.0;
            if let Some(t) = self.seat(m, b, 100 + i as i32, x, y, 96.0, 110.0, h) {
                up += 1;
                m.b(&t, 0.0, 0.0, 0.0, 92.0, 106.0, h, col);
                shop(m, &v, &t, 92.0, 106.0, if s < 0.0 { "EAST ONE" } else { "WEST ONE" }, c(0x7ae0ff), col);
                windows(m, &v, &t, 92.0, 106.0, 32.0, h - 4.0, 12.0, 12.0, b.seed() + i as i32 * 5, Sty::Glass, c(0xd8f0ff));
                for q in [-1.0, 1.0] {
                    m.b(&t, q * 46.0, 53.0, 0.0, 5.0, 5.0, h + 6.0, c(0xd8dee4));
                }
                m.s(&t, 0.0, 0.0, h, 94.0, 108.0, 2.0, snowy(c(0x9aa6b2)));
                self.crown(m, &t, 80.0, 90.0, h + 2.0, b.seed() + 3 + i as i32 * 4, c(0x7ae0ff));
                if s > 0.0 && up == 2 {
                    // the bridge between them
                    for z in [h * 0.55, h * 0.55 + 15.0] {
                        m.b(&t, -92.0, 0.0, z, 96.0, 26.0, 13.0, c(0xb8c4d0));
                        m.e(&t, -92.0, 13.4, z + 3.0, 90.0, 0.8, 7.0, c(0xfff0cc));
                    }
                }
            }
        }
        // front square with a mirrored ball
        m.ground(b.x + 60.0, b.y + 196.0, W - 120.0, 110.0, 2.25, c(0x7a848e), true, 60.0);
        if self.free(cx, b.y + 250.0, 30.0) {
            let t = at(cx, b.y + 250.0, 2.0);
            m.cyl(&t, 0.0, 0.0, 0.0, 22.0, 3.0, c(0x9aa2aa));
            m.ball(&t, 0.0, 0.0, 19.0, 17.0, c(0xc4dcec), Mat::Plain);
            m.b(&t, -5.0, 10.0, 24.0, 6.0, 5.0, 5.0, c(0xf4fbff));
        }
        for s in [-1.0, 1.0] {
            for j in 0..2 {
                let (x, y) = (cx + s * (76.0 + j as f32 * 46.0), b.y + 230.0);
                if self.free(x, y, 18.0) {
                    m.b(&at(x, y, 2.0), 0.0, 0.0, 0.0, 26.0, 26.0, 5.0, c(0xa8aeb4));
                }
                self.tre(m, b, 40 + j + if s > 0.0 { 4 } else { 0 }, x, y, 11.0);
            }
            if self.free(cx + s * 60.0, b.y + 292.0, 12.0) {
                bench(m, &at(cx + s * 60.0, b.y + 292.0, 2.0), 0.0, 0.0);
            }
        }
        self.person_at(m, cx + 34.0, b.y + 276.0, b.seed(), 3.4);
        self.person_at(m, cx - 100.0, b.y + 280.0, b.seed() + 2, 0.4);
    }

    /// Big moving screens round a square full of people.
    pub(crate) fn screens(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.floor(m, b.x, b.y, W, c(0x3c424e), true);
        let cx = b.x + W / 2.0;
        let s = sky_line(b.bx, b.by);
        for (i, (x, y, w, d, h)) in [(60.0, 80.0, 96.0, 130.0, 110.0 + s * 70.0), (166.0, 56.0, 100.0, 84.0, 84.0), (272.0, 80.0, 96.0, 130.0, 96.0 + s * 90.0), (46.0, 232.0, 68.0, 120.0, 56.0), (286.0, 232.0, 68.0, 120.0, 62.0)].into_iter().enumerate() {
            let (px, py) = (b.x + x, b.y + y);
            let Some(t) = self.seat(m, b, 100 + i as i32, px, py, w, d, h) else { continue };
            let wall = [c(0x3a4254), c(0x2c3240), c(0x46405a)][i % 3];
            m.b(&t, 0.0, 0.0, 0.0, w, d, h, wall);
            m.s(&t, 0.0, 0.0, h, w, d, 1.4, snowy(darken(wall, 0.1)));
            shop(m, &v, &t, w, d, ["MEGA", "TICKETS", "BURGERS", "SHOES", "MUSIC"][i], pick(&NEON, i as f32 / 5.0), wall);
            if i > 2 {
                windows(m, &v, &t, w, d, 32.0, h - 3.0, 13.0, 13.0, b.seed() + i as i32, Sty::Ribbon, c(0xffd890));
                self.crown(m, &t, w, d, h + 1.4, b.seed() + i as i32, c(0xff4df0));
                continue;
            }
            for sd in [1, 3] {
                if let Some(wl) = Wall::new(m, &v, &t, sd, w, d) {
                    panes(m, &v, &wl, 32.0, h - 3.0, 13.0, 14.0, b.seed() + i as i32, Sty::Ribbon, c(0xffd890));
                }
            }
            // the screen: a grid of coloured tiles playing a loop
            if let Some(wl) = Wall::new(m, &v, &t, 0, w, d) {
                let (z0, sh) = (34.0, h - 42.0);
                m.b(&t, 0.0, d / 2.0 + 1.0, z0 - 2.0, w - 6.0, 3.0, sh + 4.0, c(0x101218));
                self.screen(m, &wl, w - 10.0, z0, sh, i as i32 + b.seed(), 3.0);
            }
            if v.lod > 0 {
                m.b(&t, 0.0, 0.0, h + 1.4, w * 0.5, 14.0, 10.0, darken(wall, 0.2));
            }
        }
        // red steps to sit on, with a ticket booth
        if self.free(cx, b.y + 176.0, 40.0) {
            let t = at(cx, b.y + 176.0, 2.0);
            for j in 0..5 {
                m.b(&t, 0.0, j as f32 * 7.0 - 16.0, 0.0, 74.0, 7.0, 22.0 - j as f32 * 4.4, if j % 2 == 0 { c(0xd8302c) } else { c(0xe8443c) });
            }
        }
        if v.lod > 0 {
            for j in 0..5u32 {
                self.person_at(m, cx - 60.0 + j as f32 * 30.0 + b.h(20 + j) * 14.0, b.y + 226.0 + b.h(30 + j) * 70.0, b.seed() + j as i32, b.h(40 + j) * TAU);
            }
            for s in [-1.0, 1.0] {
                self.lamp_lot(m, cx + s * 66.0, b.y + 300.0);
            }
        }
    }
    /// Picture tiles that change every few seconds.
    pub(crate) fn screen(&self, m: &mut M, wl: &Wall, w: f32, z: f32, h: f32, seed: i32, out: f32) {
        let show = (self.t / 5.0 + hsh(seed, 1, 90)).floor() as i32;
        let k = (self.t / 5.0 + hsh(seed, 1, 90)).fract();
        let (a, bb) = (pick(&NEON, hsh(seed, show, 91)), pick(&[0x2a2a78, 0x781a4a, 0x0f5a5a, 0x5a2a0f], hsh(seed, show, 92)));
        wl.q(m, 0.0, z, w, h, out, bb, true);
        if self.lod == 0 {
            wl.q(m, (k - 0.5) * w * 0.4, z + h * 0.3, w * 0.5, h * 0.4, out + 0.6, a, true);
            return;
        }
        match show.rem_euclid(4) {
            0 => {
                // rings racing outwards
                for j in 0..3 {
                    let u = (k * 2.0 + j as f32 / 3.0).fract();
                    let (rw, rh) = (w * u, h * u);
                    let col = mix(a, WHITE, j as f32 * 0.2);
                    for s in [-1.0, 1.0] {
                        wl.q(m, s * rw / 2.0 * 0.96, z + h / 2.0 - rh / 2.0, w * 0.05, rh, out + 0.5, col, true);
                        wl.q(m, 0.0, z + h / 2.0 + s * rh / 2.0 * 0.92 - 1.5, rw, 3.0, out + 0.5, col, true);
                    }
                }
            }
            1 => {
                let word = one(&["SALE", "WOW", "NEW", "FRESH", "LIVE", "PLAY"], hsh(seed, show, 93));
                let px = (w * 0.84 / (word.len() as f32 * 4.0)).min(h * 0.12);
                wl.text(m, &self.cx(), word, 0.0, z + h * 0.35, px, out + 0.5, if blink(self.t, 2.0, 0.0) { WHITE } else { a }, true);
                wl.q(m, 0.0, z + h * 0.15, w * 0.8 * k, 4.0, out + 0.5, a, true);
            }
            2 => {
                for j in 0..8 {
                    let u = (self.t * 2.4 + j as f32 * 0.9).sin() * 0.4 + 0.5;
                    wl.q(m, (j as f32 - 3.5) * w / 8.6, z + 3.0, w / 11.0, (h - 8.0) * u, out + 0.5, mix(a, c(0xffe060), j as f32 / 8.0), true);
                }
            }
            _ => {
                // a smiling face that winks
                let s = w.min(h) * 0.8;
                wl.q(m, 0.0, z + h / 2.0 - s / 2.0, s, s, out + 0.5, c(0xffd84a), true);
                wl.q(m, -s * 0.2, z + h / 2.0 + s * 0.06, s * 0.13, s * 0.2, out + 0.8, c(0x2a1a10), true);
                let wink = k > 0.5 && k < 0.7;
                wl.q(m, s * 0.2, z + h / 2.0 + s * 0.06, s * 0.13, if wink { s * 0.05 } else { s * 0.2 }, out + 0.8, c(0x2a1a10), true);
                wl.q(m, 0.0, z + h / 2.0 - s * 0.28, s * 0.5, s * 0.1, out + 0.8, c(0x2a1a10), true);
                for q in [-1.0, 1.0] {
                    wl.q(m, q * s * 0.28, z + h / 2.0 - s * 0.2, s * 0.09, s * 0.1, out + 0.8, c(0x2a1a10), true);
                }
            }
        }
    }

    pub(crate) fn heli(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.floor(m, b.x, b.y, W, c(0x646e78), true);
        let s = sky_line(b.bx, b.by);
        let h = 70.0 + s * 60.0;
        // hospital with a helipad and a waiting helicopter
        if let Some(t) = self.seat(m, b, 100, b.x + 104.0, b.y + 100.0, 176.0, 150.0, h) {
            let wall = c(0xe4e8ea);
            m.b(&t, 0.0, 0.0, 0.0, 172.0, 146.0, h, wall);
            windows(m, &v, &t, 172.0, 146.0, 24.0, h - 4.0, 14.0, 14.0, b.seed(), Sty::Ribbon, c(0xd8f4ff));
            if let Some(wl) = Wall::new(m, &v, &t, 0, 172.0, 146.0) {
                wl.q(m, 0.0, 1.0, 60.0, 16.0, 0.7, c(0xe8fbff), true);
                m.b(&t, 0.0, 80.0, 17.0, 70.0, 16.0, 3.0, c(0xd83a3a));
                wl.text(m, &v, "HOSPITAL", 0.0, 21.0, 2.0, 1.4, c(0xd83a3a), true);
                wl.q(m, 66.0, h - 32.0, 8.0, 24.0, 1.4, c(0xff4a4a), true);
                wl.q(m, 66.0, h - 24.0, 24.0, 8.0, 1.5, c(0xff4a4a), true);
            }
            m.s(&t, 0.0, 0.0, h, 174.0, 148.0, 2.0, snowy(c(0xb8bec4)));
            m.cyl(&t, -30.0, 0.0, h + 2.0, 40.0, 3.0, c(0x3c434c));
            m.b(&t, -30.0, 0.0, h + 5.0, 6.0, 40.0, 0.4, WHITE);
            m.b(&t, -30.0, 0.0, h + 5.0, 26.0, 6.0, 0.5, WHITE);
            // helicopter
            let q = yaw(&mv(&t, -30.0, 0.0, h + 8.0), 0.6);
            m.b(&q, 0.0, 0.0, 0.0, 26.0, 13.0, 12.0, c(0xe04038));
            m.b(&q, 11.0, 0.0, 3.0, 9.0, 11.0, 9.0, c(0x8ad8f0));
            m.b(&q, -24.0, 0.0, 5.0, 26.0, 3.6, 4.0, c(0xf0f0ec));
            m.b(&q, -36.0, 0.0, 5.0, 4.0, 2.0, 11.0, c(0xe04038));
            let q = yaw(&mv(&q, 0.0, 0.0, 14.0), v.t * 1.4);
            m.b(&q, 0.0, 0.0, 0.0, 62.0, 2.6, 0.8, c(0x2a2c30));
            m.b(&q, 0.0, 0.0, 0.0, 2.6, 62.0, 0.8, c(0x2a2c30));
            m.b(&t, 56.0, -30.0, h + 2.0, 34.0, 40.0, 14.0, c(0xc8ced2));
        }
        self.tall(m, b, 101, b.x + 266.0, b.y + 92.0, 100.0, 130.0, 80.0 + s * 130.0);
        // ambulance bay and garden
        m.ground(b.x + 30.0, b.y + 196.0, 150.0, 44.0, 2.25, c(0x3a3e46), false, 60.0);
        for j in 0..2 {
            let (x, y) = (b.x + 66.0 + j as f32 * 62.0, b.y + 218.0);
            if self.free(x, y, 24.0) {
                let q = at(x, y, 2.3);
                for a in [-11.0, 11.0] {
                    m.b(&q, a, 0.0, 0.0, 7.0, 17.0, 6.0, c(0x15171b));
                }
                m.b(&q, 0.0, 0.0, 3.0, 40.0, 15.0, 15.0, c(0xf4f4f0));
                m.b(&q, 0.0, 0.0, 8.0, 40.4, 15.4, 3.0, c(0xd83a3a));
                m.b(&q, 17.0, 0.0, 10.0, 7.0, 15.6, 6.0, c(0x243240));
                m.e(&q, 8.0, 0.0, 18.0, 4.0, 12.0, 2.4, if blink(v.t, 1.4, j as f32 * 0.5) { c(0xff4040) } else { c(0x4080ff) });
            }
        }
        m.ground(b.x + 40.0, b.y + 262.0, W - 80.0, 52.0, 2.25, lawn(m), true, 60.0);
        for j in 0..5 {
            self.tre(m, b, 40 + j, b.x + 60.0 + j as f32 * 53.0, b.y + 288.0, 10.0);
        }
        self.person_at(m, b.x + 104.0, b.y + 250.0, b.seed(), 1.4);
        self.person_at(m, b.x + 226.0, b.y + 234.0, b.seed() + 3, 0.0);
    }

    /// Columned bank with a bull out front and protesters or suits on the steps.
    pub(crate) fn bank(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.floor(m, b.x, b.y, W, c(0x8c8a84), true);
        let cx = b.x + W / 2.0;
        let s = sky_line(b.bx, b.by);
        self.tall(m, b, 101, b.x + 52.0, b.y + 82.0, 78.0, 130.0, 80.0 + s * 150.0);
        self.tall(m, b, 102, b.x + 280.0, b.y + 82.0, 78.0, 130.0, 70.0 + s * 190.0);
        if let Some(t) = self.seat(m, b, 100, cx, b.y + 104.0, 140.0, 150.0, 78.0) {
            let st = c(0xe4dcc8);
            m.b(&t, 0.0, -8.0, 0.0, 130.0, 118.0, 54.0, darken(st, 0.06));
            for j in 0..4 {
                m.b(&t, 0.0, 58.0 + j as f32 * 5.0, 0.0, 128.0 + j as f32 * 4.0, 8.0, 8.0 - j as f32 * 2.0, st);
            }
            for j in 0..7 {
                m.cyl(&t, -54.0 + j as f32 * 18.0, 56.0, 8.0, 4.4, 38.0, st);
                if j < 6 && v.lod > 0 {
                    m.e(&t, -45.0 + j as f32 * 18.0, 51.4, 12.0, 9.0, 0.6, 24.0, c(0xffe0a0));
                }
            }
            m.b(&t, 0.0, 50.0, 46.0, 134.0, 24.0, 9.0, st);
            if let Some(wl) = Wall::facing(m, &v, &t, 134.0, 62.0) {
                wl.text(m, &v, "FIRST BANK", 0.0, 47.6, 1.3, 0.5, c(0x5a4a30), false);
            }
            let g = yaw(&mv(&t, 0.0, 0.0, 55.0), FRAC_PI_2);
            gab(m, &g, 0.0, 0.0, 0.0, 126.0, 138.0, 22.0, snowy(c(0x7a9a8c)), st);
            m.e(&t, 0.0, 63.6, 60.0, 10.0, 0.6, 10.0, c(0xffd860));
        }
        // golden bull
        if self.free(cx, b.y + 254.0, 24.0) {
            let t = yaw(&at(cx, b.y + 254.0, 2.0), 0.35);
            let g = c(0xd8a830);
            m.b(&t, 0.0, 0.0, 0.0, 46.0, 26.0, 5.0, c(0x9a9890));
            for (a, e) in [(-11.0, -5.0), (-11.0, 5.0), (10.0, -5.0), (10.0, 5.0)] {
                m.b(&t, a, e, 5.0, 4.4, 4.4, 9.0, g);
            }
            m.b(&t, 0.0, 0.0, 13.0, 30.0, 14.0, 13.0, g);
            m.b(&t, 12.0, 0.0, 20.0, 12.0, 12.0, 10.0, g);
            m.b(&t, 20.0, 0.0, 15.0, 9.0, 9.0, 10.0, lighten(g, 0.1));
            for q in [-1.0, 1.0] {
                m.b(&t, 20.0, q * 6.5, 24.0, 3.0, 6.0, 3.0, c(0xf4ecd8));
            }
        }
        for q in [-1.0, 1.0] {
            for j in 0..2 {
                self.tre(m, b, 40 + j + if q > 0.0 { 3 } else { 0 }, cx + q * (90.0 + j as f32 * 46.0), b.y + 268.0, 10.0);
            }
        }
        // a small protest with signs
        if v.lod > 0 && b.h(9) < 0.7 {
            for j in 0..6 {
                let (x, y) = (cx - 96.0 + (j % 3) as f32 * 17.0, b.y + 214.0 + (j / 3) as f32 * 18.0);
                self.person_at(m, x, y, b.seed() + j, -1.2);
                if self.free(x, y, 6.0) {
                    let up = (v.t * 3.0 + j as f32 * 1.7).sin() * 1.6;
                    let q = at(x + 5.0, y, 2.0);
                    m.b(&q, 0.0, 0.0, 10.0 + up, 1.0, 1.0, 16.0, c(0x8a6a44));
                    m.b(&q, 0.0, 0.0, 24.0 + up, 13.0, 1.2, 9.0, [c(0xf4f0e4), c(0xffe070), c(0xff9a8a)][j as usize % 3]);
                    m.b(&q, 0.0, 0.8, 27.0 + up, 9.0, 0.4, 1.6, c(0x2a2a2e));
                }
            }
        }
    }

    /// Shopping mall with a glass vault, roof garden and a car park on stilts.
    pub(crate) fn mall(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.floor(m, b.x, b.y, W, c(0x5a6068), true);
        if let Some(t) = self.seat(m, b, 100, b.x + 126.0, b.y + 116.0, 224.0, 190.0, 72.0) {
            let wall = c(0xd8d0c4);
            m.b(&t, 0.0, 0.0, 0.0, 220.0, 186.0, 44.0, wall);
            m.s(&t, 0.0, 0.0, 44.0, 220.0, 186.0, 1.6, lawn(m));
            rim(m, &t, 222.0, 188.0, 44.0, c(0xeae4da), 5.0);
            if let Some(wl) = Wall::new(m, &v, &t, 0, 220.0, 186.0) {
                wl.q(m, 0.0, 1.0, 200.0, 18.0, 0.6, c(0xffecc8), true);
                for (j, s) in ["SHOES", "TOYS", "PHONES", "FASHION"].into_iter().enumerate() {
                    let px = -78.0 + j as f32 * 52.0;
                    wl.q(m, px, 21.0, 46.0, 9.0, 1.0, c(0x1a1c22), false);
                    wl.text(m, &v, s, px, 22.6, 1.2, 1.4, party(j as i32), true);
                    if v.lod > 0 {
                        for a in 0..5 {
                            wl.q(m, px - 20.0 + a as f32 * 10.0, 1.0, 1.6, 18.0, 0.9, c(0x6a6e74), false);
                        }
                    }
                }
                wl.text(m, &v, "GRAND MALL", 0.0, 33.0, 1.8, 0.8, c(0xe0483a), true);
            }
            // barrel vault of glass
            for j in 0..7 {
                let a = (j as f32 - 3.0) * 0.42;
                let q = roll(&mv(&t, 0.0, -20.0 + a.sin() * 30.0, 44.0 + a.cos() * 26.0), a);
                m.part(&q, 0.0, 0.0, -1.0, 150.0, 13.4, 2.0, mix(c(0x8ac8e4), WHITE, 0.1 * (j % 2) as f32), if m.night > 0.4 { Mat::Glow } else { Mat::Plain });
            }
            for s in [-75.0, 75.0] {
                m.b(&t, s, -20.0, 45.0, 3.0, 56.0, 14.0, c(0xa8c4d0));
            }
            for j in 0..6 {
                let (x, y) = (-90.0 + j as f32 * 36.0, 60.0);
                m.b(&t, x, y, 45.6, 2.4, 2.4, 6.0, c(0x6a4a30));
                m.s(&t, x, y, 50.0, 12.0, 12.0, 9.0, snowy(c(0x3a8a48)));
            }
        }
        // parking deck
        if let Some(t) = self.seat(m, b, 101, b.x + 284.0, b.y + 116.0, 78.0, 190.0, 60.0) {
            for f in 0..4 {
                let z = f as f32 * 15.0;
                m.b(&t, 0.0, 0.0, z, 76.0, 186.0, 3.0, c(0x9aa0a4));
                m.b(&t, 0.0, 92.0, z + 3.0, 76.0, 2.0, 5.0, c(0xb4b8ba));
                for s in [-1.0, 1.0] {
                    m.b(&t, s * 37.0, 0.0, z + 3.0, 2.0, 186.0, 5.0, c(0xb4b8ba));
                    if f < 3 {
                        m.b(&t, s * 30.0, 88.0, z + 3.0, 5.0, 5.0, 12.0, c(0x8a9094));
                    }
                }
                if f < 3 {
                    m.e(&t, 0.0, 80.0, z + 13.0, 40.0, 2.0, 1.2, c(0xfff0c8));
                    m.b(&t, 0.0, 60.0, z + 3.0, 70.0, 1.0, 12.0, c(0x2a2e34));
                }
            }
            for j in 0..5 {
                for s in [-1.0, 1.0] {
                    if hsh(b.seed(), j, 14 + s as u32) < 0.7 {
                        car_t(m, &mv(&yaw(&t, 0.0), s * 18.0, -66.0 + j as f32 * 30.0, 48.0), pick(&[0xcc3333, 0x3366cc, 0xdddddd, 0x555555, 0xdd9933], hsh(b.seed(), j, 16)));
                    }
                }
            }
        }
        m.ground(b.x + 10.0, b.y + 222.0, W - 20.0, 100.0, 2.25, c(0x8a8c88), true, 60.0);
        for j in 0..4 {
            let x = b.x + 48.0 + j as f32 * 78.0;
            if self.free(x, b.y + 270.0, 16.0) {
                parasol(m, &v, x, b.y + 262.0, party(j + b.bx));
            }
            self.tre(m, b, 40 + j, x + 36.0, b.y + 296.0, 9.0);
        }
        self.person_at(m, b.x + 60.0, b.y + 292.0, b.seed(), 0.0);
        self.person_at(m, b.x + 170.0, b.y + 240.0, b.seed() + 1, 3.0);
        self.person_at(m, b.x + 230.0, b.y + 284.0, b.seed() + 2, 1.0);
    }

    // ---------- Neon Strip ----------

    pub(crate) fn casino(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.floor(m, b.x, b.y, W, c(0x3a2c4a), true);
        let cx = b.x + W / 2.0;
        let gold = c(0xffc840);
        let pyramid = b.h(1) < 0.45;
        if let Some(t) = self.seat(m, b, 100, cx, b.y + 104.0, 250.0, 180.0, 130.0) {
            if pyramid {
                let n = 9;
                for j in 0..n {
                    let k = 1.0 - j as f32 / n as f32;
                    let (w, d) = (210.0 * k + 6.0, 160.0 * k + 6.0);
                    let z = j as f32 * 12.5;
                    m.b(&t, 0.0, 0.0, z, w, d, 12.5, c(0x241c38));
                    if let Some(wl) = Wall::new(m, &v, &t, 0, w, d) {
                        let on = (j + (v.t * 5.0) as i32) % n < 4;
                        wl.q(m, 0.0, 9.0, 0.0, 0.0, 0.5, gold, true);
                        wl.q(m, 0.0, z + 9.6, w, 2.4, 0.6, if on { gold } else { c(0x8a5a20) }, true);
                    }
                    for s in [1, 3] {
                        if let Some(wl) = Wall::new(m, &v, &t, s, w, d) {
                            wl.q(m, 0.0, z + 9.6, d, 2.4, 0.6, c(0xb07a28), true);
                        }
                    }
                }
                m.e(&t, 0.0, 0.0, 112.0, 9.0, 9.0, 9.0, c(0xfff4c0));
                if m.night > 0.3 {
                    m.cone(&t, 0.0, 0.0, 120.0, 4.0, 16.0, 190.0, Color::new(1.0, 0.95, 0.7, 0.16 * m.night), Mat::Glow);
                }
            } else {
                // curved front made of nine turned slabs
                let wall = pick(&[0xb03a5a, 0x5a3a9a, 0x2a6a8a], b.h(2));
                for j in 0..9 {
                    let a = (j as f32 - 4.0) * 0.2;
                    let q = yaw(&mv(&t, a.sin() * 130.0, (a.cos() - 1.0) * 90.0 + 40.0, 0.0), -a * 0.75);
                    let h = 96.0 - (j as f32 - 4.0).abs() * 7.0;
                    m.b(&q, 0.0, -40.0, 0.0, 30.0, 86.0, h, wall);
                    if let Some(wl) = Wall::facing(m, &v, &mv(&q, 0.0, -40.0, 0.0), 28.0, 43.0) {
                        panes(m, &v, &wl, 38.0, h - 5.0, 11.0, 9.0, b.seed() + j, Sty::Punch, c(0xffe090));
                        wl.q(m, 0.0, h - 3.0, 28.0, 3.0, 1.0, if (j + (v.t * 6.0) as i32) % 3 != 0 { gold } else { c(0x8a5a20) }, true);
                        wl.q(m, 0.0, 1.0, 24.0, 17.0, 0.8, c(0xffe0a0), true);
                    }
                    m.b(&q, 0.0, -40.0, h, 30.0, 86.0, 1.6, snowy(darken(wall, 0.3)));
                }
            }
            // the big sign over the doors
            let w = 128.0;
            m.b(&t, 0.0, 92.0, 21.0, w, 6.0, 26.0, c(0x1a0e24));
            m.b(&t, 0.0, 92.0, 0.0, 6.0, 5.0, 21.0, c(0x5a4a30));
            if let Some(wl) = Wall::facing(m, &v, &t, w, 95.2) {
                wl.text(m, &v, one(&["CASINO", "GOLDEN", "JACKPOT", "ROYALE"], b.h(3)), 0.0, 25.5, 3.6, 0.4, c(0xff4ad0), true);
                let n = if v.lod == 0 { 0 } else { 22 };
                for j in 0..n {
                    let on = (j + (v.t * 8.0) as i32) % 3 != 0;
                    for z in [22.0, 44.0] {
                        wl.q(m, -w / 2.0 + 3.0 + j as f32 * (w - 6.0) / (n - 1) as f32, z, 2.4, 2.4, 0.5, if on { gold } else { c(0x6a4a18) }, true);
                    }
                }
            }
        }
        // drive with a fountain and long cars
        m.ground(b.x + 20.0, b.y + 226.0, W - 40.0, 90.0, 2.25, c(0x5a2434), false, 60.0);
        if self.free(cx, b.y + 270.0, 34.0) {
            fountain(m, &v, cx, b.y + 270.0, 0.85);
        }
        for s in [-1.0, 1.0] {
            let x = cx + s * 92.0;
            if self.free(x, b.y + 288.0, 30.0) {
                car_t(m, &scl(&at(x - 8.0, b.y + 288.0, 2.4), 1.1), if s < 0.0 { c(0xf0f0ea) } else { c(0x1c1c22) });
            }
            for j in 0..2 {
                let (px, py) = (cx + s * (60.0 + j as f32 * 74.0), b.y + 238.0);
                if self.free(px, py, 8.0) {
                    let q = at(px, py, 2.0);
                    m.b(&q, 0.0, 0.0, 0.0, 9.0, 9.0, 5.0, gold);
                    palm(m, px, py, 9.0, j as f32);
                }
            }
        }
        for j in 0..4u32 {
            self.person_at(m, cx - 40.0 + j as f32 * 26.0, b.y + 224.0 + b.h(20 + j) * 10.0, b.seed() + j as i32, b.h(30 + j) * TAU);
        }
    }

    pub(crate) fn theatre(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.floor(m, b.x, b.y, W, c(0x40304e), true);
        let cx = b.x + 140.0;
        if let Some(t) = self.seat(m, b, 100, cx, b.y + 100.0, 200.0, 170.0, 92.0) {
            let wall = c(0x9a2c3c);
            m.b(&t, 0.0, 0.0, 0.0, 196.0, 166.0, 58.0, wall);
            m.b(&t, 0.0, -40.0, 58.0, 150.0, 80.0, 26.0, darken(wall, 0.15));
            m.s(&t, 0.0, 0.0, 58.0, 198.0, 168.0, 1.6, snowy(c(0x5a2430)));
            // stepped front with fins of light
            for j in 0..5 {
                let h = 88.0 - (j as f32 - 2.0).abs() * 13.0;
                m.b(&t, (j as f32 - 2.0) * 20.0, 85.0, 0.0, 18.0, 8.0, h, c(0xe8d4b0));
                m.e(&t, (j as f32 - 2.0) * 20.0, 89.4, 42.0, 4.0, 0.8, h - 46.0, if (j + (v.t * 3.0) as i32) % 5 == 0 { WHITE } else { c(0xff5ac8) });
            }
            // marquee
            m.b(&t, 0.0, 98.0, 20.0, 120.0, 26.0, 16.0, c(0xf4ecd8));
            if let Some(wl) = Wall::facing(m, &v, &t, 120.0, 111.0) {
                wl.text(m, &v, one(&["TONIGHT", "LIVE SHOW", "MUSICAL", "PREMIERE"], b.h(3)), 0.0, 24.5, 2.0, 0.6, c(0xc02848), false);
                for j in 0..if v.lod == 0 { 0 } else { 20 } {
                    let on = (j + (v.t * 7.0) as i32) % 2 == 0;
                    for z in [20.4, 34.0] {
                        wl.q(m, -57.0 + j as f32 * 6.0, z, 2.6, 2.0, 0.5, if on { c(0xffe890) } else { c(0x9a7a30) }, true);
                    }
                }
            }
            m.e(&t, 0.0, 98.0, 19.0, 112.0, 20.0, 1.0, c(0xfff0c0));
            m.e(&t, 0.0, 89.6, 0.0, 80.0, 0.6, 16.0, c(0xffe0a0));
            for s in [-1.0, 1.0] {
                for j in 0..2 {
                    m.b(&t, s * (62.0 + j as f32 * 24.0), 83.8, 18.0, 16.0, 1.2, 24.0, party(j + b.bx));
                    m.b(&t, s * (62.0 + j as f32 * 24.0), 84.4, 24.0, 8.0, 0.8, 10.0, c(0xf4ecd8));
                }
            }
        }
        // red carpet with posts, stars and photographers
        m.ground(cx - 15.0, b.y + 188.0, 30.0, 134.0, 2.3, c(0xc02030), false, 60.0);
        if v.lod > 0 {
            for s in [-1.0, 1.0] {
                for j in 0..5 {
                    let (x, y) = (cx + s * 18.0, b.y + 216.0 + j as f32 * 24.0);
                    if self.free(x, y, 3.0) {
                        m.b(&at(x, y, 2.0), 0.0, 0.0, 0.0, 2.0, 2.0, 9.0, c(0xe8c050));
                        if j > 0 {
                            m.b(&at(x, y - 12.0, 2.0), 0.0, 0.0, 6.4, 1.0, 22.0, 1.4, c(0x8a1c2c));
                        }
                    }
                }
                for j in 0..3 {
                    let (x, y) = (cx + s * 28.0, b.y + 226.0 + j as f32 * 26.0);
                    self.person_at(m, x, y, b.seed() + j + if s > 0.0 { 4 } else { 0 }, if s > 0.0 { PI } else { 0.0 });
                    if (v.t * 1.3 + j as f32 * 2.7 + s).sin() > 0.985 && self.free(x, y, 6.0) {
                        m.ball(&at(x - s * 6.0, y, 2.0), 0.0, 0.0, 16.0, 6.0, WHITE, Mat::Glow);
                    }
                }
            }
            self.person_at(m, cx, b.y + 224.0 + (v.t * 0.2).sin().abs() * 60.0, b.seed() + 11, -FRAC_PI_2);
        }
        self.club(m, b, 101, b.x + 284.0, b.y + 74.0, 76.0, 112.0);
        self.club(m, b, 102, b.x + 284.0, b.y + 212.0, 76.0, 96.0);
        for s in [-1.0, 1.0] {
            let (x, y) = (cx + s * 74.0, b.y + 292.0);
            self.beam(m, b, x, y, s);
        }
    }
    /// A searchlight waving at the sky.
    pub(crate) fn beam(&self, m: &mut M, b: &Bk, x: f32, y: f32, s: f32) {
        if !self.free(x, y, 10.0) {
            return;
        }
        let t = at(x, y, 2.0);
        m.cyl(&t, 0.0, 0.0, 0.0, 7.0, 6.0, c(0x3a3f48));
        let q = pitch(&roll(&mv(&t, 0.0, 0.0, 8.0), (self.t * 0.6 + s).sin() * 0.3), (self.t * 0.45 + s * 2.0).cos() * 0.4);
        m.cone(&q, 0.0, 0.0, 0.0, 5.0, 6.0, 7.0, c(0x8a929c), Mat::Plain);
        m.cone(&q, 0.0, 0.0, 7.0, 5.0, 5.0, 0.5, c(0xfff8e0), Mat::Glow);
        if m.night > 0.25 {
            m.cone(&q, 0.0, 0.0, 7.0, 4.0, 17.0, 210.0, rgba(party(b.seed() + s as i32), 0.13 * m.night), Mat::Glow);
        }
    }

    /// Arcade hall with a cabinet the size of a house, and crazy golf next to it.
    pub(crate) fn arcade(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.floor(m, b.x, b.y, W, c(0x2c3050), true);
        if let Some(t) = self.seat(m, b, 100, b.x + 118.0, b.y + 96.0, 200.0, 160.0, 96.0) {
            let wall = c(0x28285a);
            m.b(&t, 0.0, 0.0, 0.0, 196.0, 156.0, 50.0, wall);
            m.s(&t, 0.0, 0.0, 50.0, 198.0, 158.0, 1.4, snowy(c(0x3a3a78)));
            if let Some(wl) = Wall::new(m, &v, &t, 0, 196.0, 156.0) {
                wl.q(m, 0.0, 1.0, 180.0, 15.0, 0.6, c(0xb8f0ff), true);
                wl.text(m, &v, "ARCADE", -30.0, 22.0, 4.0, 0.8, c(0xffe04a), true);
                // little invaders marching along the front
                let step = ((v.t * 1.5) as i32 % 6) as f32 * 3.0;
                let bits = [0b0010100, 0b0111110, 0b1101011, 0b1111111, 0b1011101, 0b0100010u32];
                for a in 0..if v.lod > 0 { 2 } else { 0 } {
                    for (r, row) in bits.iter().enumerate() {
                        for q in 0..7 {
                            if row >> q & 1 == 1 {
                                wl.q(m, 34.0 + a as f32 * 24.0 + step + q as f32 * 2.4, 40.0 - r as f32 * 2.4, 2.4, 2.4, 0.8, party(a + 2), true);
                            }
                        }
                    }
                }
            }
            // giant cabinet on the roof
            let q = yaw(&mv(&t, 56.0, -10.0, 51.4), -0.25);
            m.b(&q, 0.0, 0.0, 0.0, 40.0, 34.0, 20.0, c(0xe03a5a));
            m.b(&q, 0.0, -9.0, 20.0, 40.0, 16.0, 30.0, c(0xe03a5a));
            m.b(&q, 0.0, 12.0, 20.0, 40.0, 10.0, 3.0, c(0x1c1c2c));
            m.b(&q, -10.0, 12.0, 23.0, 2.0, 2.0, 7.0, c(0xd0d0d8));
            m.ball(&q, -10.0, 12.0, 31.0, 3.4, c(0xffe04a), Mat::Plain);
            for j in 0..3 {
                m.e(&q, 4.0 + j as f32 * 6.0, 13.0, 23.0, 4.0, 4.0, 1.4, party(j));
            }
            if let Some(wl) = Wall::facing(m, &v, &q, 34.0, -0.8) {
                self.screen(m, &wl, 33.0, 22.0, 24.0, b.seed(), 0.4);
            }
        }
        self.club(m, b, 101, b.x + 280.0, b.y + 78.0, 84.0, 120.0);
        // crazy golf
        m.ground(b.x + 14.0, b.y + 196.0, 190.0, 120.0, 2.25, c(0x2f8a4c), true, 60.0);
        for (j, (x, y)) in [(54.0, 226.0), (120.0, 286.0), (168.0, 226.0)].into_iter().enumerate() {
            let (x, y) = (b.x + x, b.y + y);
            if !self.free(x, y, 24.0) {
                continue;
            }
            let t = at(x, y, 2.0);
            m.b(&t, 0.0, 0.0, 0.0, 52.0, 18.0, 1.4, c(0x54c06a));
            m.b(&t, 20.0, 0.0, 1.0, 5.0, 5.0, 0.6, c(0x101410));
            m.b(&t, 20.0, 0.0, 1.0, 1.0, 1.0, 18.0, WHITE);
            m.b(&t, 23.6, 0.0, 14.0, 7.0, 0.8, 5.0, party(j as i32));
            if j == 1 {
                // windmill
                m.cone(&t, -6.0, 0.0, 0.0, 9.0, 6.0, 26.0, c(0xf0e8d8), Mat::Plain);
                m.cone(&t, -6.0, 0.0, 26.0, 8.0, 1.0, 7.0, c(0xd0483a), Mat::Plain);
                let q = roll(&mv(&t, -6.0, 7.6, 22.0), 0.0);
                for a in 0..4 {
                    let q = pitch(&q, v.t + a as f32 * FRAC_PI_2);
                    m.b(&q, 0.0, 0.0, 0.0, 3.0, 1.0, 16.0, c(0x8a5a34));
                }
            } else {
                m.b(&t, 0.0, 0.0, 1.4, 6.0, 18.0, 7.0, party(j as i32 + 3));
            }
        }
        self.person_at(m, b.x + 92.0, b.y + 250.0, b.seed(), 0.4);
        self.person_at(m, b.x + 190.0, b.y + 270.0, b.seed() + 1, 2.4);
        // neon palm trees along the front
        for j in 0..4 {
            let (x, y) = (b.x + 226.0 + j as f32 * 28.0, b.y + 296.0 - (j % 2) as f32 * 40.0);
            if self.free(x, y, 10.0) {
                let t = at(x, y, 2.0);
                let col = pick(&NEON, j as f32 / 4.0);
                m.e(&t, 0.0, 0.0, 0.0, 2.6, 2.6, 26.0, c(0xffa040));
                for a in 0..5 {
                    let q = yaw(&mv(&t, 0.0, 0.0, 26.0), a as f32 * TAU / 5.0);
                    m.bar(&q, (0.0, 0.0, 0.0), (9.0, 0.0, 3.0), 2.0, col, Mat::Glow);
                    m.bar(&q, (9.0, 0.0, 3.0), (15.0, 0.0, -3.0), 2.0, col, Mat::Glow);
                }
            }
        }
    }

    // ---------- Lantern Row ----------

    pub(crate) fn temple(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.floor(m, b.x, b.y, W, lawn(m), true);
        let red = c(0xb83028);
        let tile = c(0x2f6a5c);
        // wall round the garden
        for (x0, y0, x1, y1) in [(10.0, 12.0, 322.0, 12.0), (12.0, 12.0, 12.0, 318.0), (320.0, 12.0, 320.0, 318.0), (12.0, 318.0, 126.0, 318.0), (206.0, 318.0, 320.0, 318.0)] {
            let (x, y) = (b.x + (x0 + x1) / 2.0, b.y + (y0 + y1) / 2.0);
            let (w, d) = ((x1 - x0).max(6.0), (y1 - y0).max(6.0));
            if self.free(x, y, 14.0) {
                let t = at(x, y, 2.0);
                m.b(&t, 0.0, 0.0, 0.0, w, d, 12.0, c(0xe8dcc4));
                m.b(&t, 0.0, 0.0, 12.0, w + 5.0, d + 5.0, 2.4, snowy(tile));
            }
        }
        path(m, (b.x + 166.0, b.y + 326.0), (b.x + 166.0, b.y + 150.0), 26.0, 2.35, c(0xb8ac94));
        // pagoda
        if let Some(t) = self.seat(m, b, 100, b.x + 166.0, b.y + 84.0, 110.0, 100.0, 128.0) {
            m.b(&t, 0.0, 0.0, 0.0, 108.0, 96.0, 6.0, c(0xb4aa98));
            for f in 0..5 {
                let w = 78.0 - f as f32 * 11.0;
                let z = 6.0 + f as f32 * 22.0;
                m.b(&t, 0.0, 0.0, z, w, w, 13.0, red);
                if let Some(wl) = Wall::new(m, &v, &t, 0, w, w) {
                    let n = 5 - f / 2;
                    for j in 0..n {
                        wl.q(m, (j as f32 - (n - 1) as f32 / 2.0) * w / n as f32, z + 1.0, w / n as f32 * 0.6, 10.0, 0.5, c(0xffcc70), true);
                    }
                }
                pagoda_roof(m, &t, w, w, z + 13.0, tile, v.lod);
            }
            m.b(&t, 0.0, 0.0, 122.0, 4.0, 4.0, 16.0, c(0xe8b840));
            m.ball(&t, 0.0, 0.0, 139.0, 4.0, c(0xffd860), Mat::Plain);
        }
        // koi pond with a red bridge
        let (px, py) = (b.x + 84.0, b.y + 222.0);
        if self.free(px, py, 50.0) {
            let t = at(px, py, 2.0);
            m.cyl(&t, 0.0, 0.0, 0.0, 50.0, 1.4, c(0x8a8e8a));
            m.cyl(&t, 22.0, 18.0, 0.0, 34.0, 1.4, c(0x8a8e8a));
            let (col, g) = pool_col(m);
            let mt = if g { Mat::Glow } else { Mat::Plain };
            m.cone(&t, 0.0, 0.0, 0.0, 45.0, 45.0, 1.8, darken(col, 0.3), mt);
            m.cone(&t, 22.0, 18.0, 0.0, 29.0, 29.0, 1.9, darken(col, 0.3), mt);
            for j in 0..7 {
                let s = j as f32 / 6.0 * PI;
                m.b(&t, -40.0 + j as f32 * 13.0, 0.0, s.sin() * 9.0, 13.6, 16.0, 2.4, red);
                for a in [-8.0, 8.0] {
                    m.b(&t, -40.0 + j as f32 * 13.0, a, s.sin() * 9.0 + 2.4, 2.0, 1.4, 6.0, red);
                }
            }
            if v.lod > 0 && biome() != 2 {
                for j in 0..4 {
                    let a = v.t * 0.35 + j as f32 * 1.6;
                    let q = yaw(&mv(&t, a.cos() * (24.0 + j as f32 * 3.0), 20.0 + a.sin() * 14.0, 1.9), a + FRAC_PI_2);
                    m.b(&q, 0.0, 0.0, 0.0, 7.0, 2.6, 0.7, if j % 2 == 0 { c(0xff7a30) } else { c(0xf4ece0) });
                    m.b(&q, -4.4, 0.0, 0.0, 3.0, 3.6, 0.6, c(0xff9a50));
                }
            }
        }
        // stone garden with raked lines
        m.ground(b.x + 212.0, b.y + 190.0, 92.0, 104.0, 2.3, c(0xd8d0bc), false, 60.0);
        if v.lod > 0 {
            for j in 0..8 {
                m.ground(b.x + 216.0, b.y + 196.0 + j as f32 * 12.5, 84.0, 1.4, 2.42, c(0xb8ae98), false, 200.0);
            }
        }
        for (j, (x, y, r)) in [(240.0, 220.0, 13.0), (280.0, 252.0, 9.0), (250.0, 272.0, 7.0)].into_iter().enumerate() {
            if self.free(b.x + x, b.y + y, r) {
                m.b(&yaw(&at(b.x + x, b.y + y, 2.0), j as f32), 0.0, 0.0, 0.0, r * 1.4, r, r * (0.8 + j as f32 * 0.2), c(0x6a6e70));
            }
        }
        for (j, (x, y)) in [(44.0, 60.0), (52.0, 140.0), (290.0, 60.0), (276.0, 146.0), (40.0, 292.0), (134.0, 292.0), (300.0, 306.0)].into_iter().enumerate() {
            self.blossom(m, b, 40 + j as i32, b.x + x, b.y + y, 12.0, if j % 2 == 0 { c(0xf49ac0) } else { c(0xd84a34) });
        }
        for s in [-1.0, 1.0] {
            for j in 0..3 {
                let (x, y) = (b.x + 166.0 + s * 19.0, b.y + 180.0 + j as f32 * 46.0);
                if self.free(x, y, 5.0) {
                    let t = at(x, y, 2.0);
                    m.b(&t, 0.0, 0.0, 0.0, 4.0, 4.0, 8.0, c(0x9a9c98));
                    m.e(&t, 0.0, 0.0, 8.0, 5.0, 5.0, 5.0, c(0xffc060));
                    m.b(&t, 0.0, 0.0, 13.0, 9.0, 9.0, 2.0, snowy(c(0x7a7c78)));
                }
            }
        }
        self.gate(m, b, 101, b.x + 166.0, b.y + 314.0, 70.0);
        self.person_at(m, b.x + 160.0, b.y + 250.0, b.seed(), -1.5);
        self.person_at(m, b.x + 176.0, b.y + 200.0, b.seed() + 1, 1.5);
    }
    /// A painted gate with two roofs.
    pub(crate) fn gate(&mut self, m: &mut M, b: &Bk, i: i32, x: f32, y: f32, w: f32) {
        let Some(t) = self.seat(m, b, i, x, y, w + 10.0, 10.0, 54.0) else { return };
        let red = c(0xc03028);
        for s in [-1.0, 1.0] {
            m.b(&t, s * w / 2.0, 0.0, 0.0, 6.0, 6.0, 40.0, red);
            m.b(&t, s * w / 2.0, 0.0, 0.0, 9.0, 9.0, 5.0, c(0x9a9c98));
            m.b(&t, s * w * 0.36, 0.0, 40.0, w * 0.4, 14.0, 3.0, snowy(c(0x2f6a5c)));
        }
        m.b(&t, 0.0, 0.0, 30.0, w, 4.0, 4.0, red);
        m.b(&t, 0.0, 0.0, 34.0, w * 0.5, 4.0, 10.0, c(0x24406a));
        m.e(&t, 0.0, 2.4, 36.0, w * 0.4, 0.6, 6.0, c(0xffd060));
        m.b(&t, 0.0, 0.0, 44.0, w * 0.7, 16.0, 3.0, snowy(c(0x2f6a5c)));
        m.b(&t, 0.0, 0.0, 47.0, w * 0.52, 10.0, 3.0, snowy(c(0x3a7a6a)));
    }

    /// A square of food stalls and shared tables under strings of lanterns.
    pub(crate) fn food(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.floor(m, b.x, b.y, W, c(0x6a4c3e), true);
        for (i, x) in [54.0, 128.0, 204.0, 278.0].into_iter().enumerate() {
            self.shophouse(m, b, 100 + i as i32, b.x + x, b.y + 56.0, 70.0, 84.0);
        }
        for s in 0..2 {
            for j in 0..3 {
                let (x, y) = (b.x + if s == 0 { 36.0 } else { W - 36.0 }, b.y + 144.0 + j as f32 * 58.0);
                if self.free(x, y, 18.0) {
                    let q = yaw(&at(x, y, 2.0), if s == 0 { -FRAC_PI_2 } else { FRAC_PI_2 });
                    stall(m, &q, b.seed() + s * 5 + j * 3, v.t, v.lod);
                }
            }
        }
        for j in 0..9 {
            let (x, y) = (b.x + 106.0 + (j % 3) as f32 * 60.0, b.y + 150.0 + (j / 3) as f32 * 52.0);
            if !self.free(x, y, 16.0) {
                continue;
            }
            let t = at(x, y, 2.0);
            m.b(&t, 0.0, 0.0, 5.0, 28.0, 10.0, 1.6, c(0xa8683c));
            m.b(&t, 0.0, 0.0, 0.0, 4.0, 4.0, 5.0, c(0x4a3224));
            if v.lod > 0 {
                for s in [-1.0, 1.0] {
                    m.b(&t, 0.0, s * 10.0, 2.0, 28.0, 4.0, 1.4, c(0xc83a30));
                }
                m.b(&t, -6.0, 0.0, 6.6, 4.0, 4.0, 2.0, c(0xf0ece0));
                m.b(&t, 7.0, 1.0, 6.6, 3.0, 3.0, 3.6, c(0x4a9a5a));
                if hsh(b.seed(), j, 5) < 0.6 {
                    self.sitter(m, x - 6.0, y + 10.0, b.seed() + j, -FRAC_PI_2);
                }
                if hsh(b.seed(), j, 6) < 0.5 {
                    self.sitter(m, x + 6.0, y - 10.0, b.seed() + j + 20, FRAC_PI_2);
                }
            }
        }
        let t = at(b.x, b.y, 2.0);
        for j in 0..4 {
            let y = 124.0 + j as f32 * 58.0;
            if self.free(b.x + 70.0, b.y + y, 5.0) && self.free(b.x + 262.0, b.y + y, 5.0) {
                for x in [70.0, 262.0] {
                    m.b(&t, x, y, 0.0, 2.4, 2.4, 38.0, c(0x8a2a24));
                }
                lanterns(m, &v, &t, (70.0, y, 38.0), (262.0, y, 38.0), if v.lod == 0 { 6 } else { 12 });
            }
        }
        self.gate(m, b, 110, b.x + W / 2.0, b.y + 312.0, 96.0);
    }
    /// Someone sitting (or squatting) here.
    pub(crate) fn sitter(&self, m: &mut M, x: f32, y: f32, seed: i32, a: f32) {
        if self.lod > 0 && self.free(x, y, 6.0) {
            let v = self.cx();
            let t = scl(&yaw(&at(x, y, 2.0), a), 0.56);
            mini(m, &v, &mv(&t, 0.0, 0.0, -6.5), seed, 0.0, 1.0 + (self.t * 2.0 + seed as f32).sin() * 0.3);
        }
    }

    // ---------- Old Quarter ----------

    pub(crate) fn clock(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.cobbles(m, b);
        for (i, (x, y, w, d)) in [(46.0, 58.0, 70.0, 88.0), (118.0, 50.0, 66.0, 72.0), (222.0, 50.0, 66.0, 72.0), (288.0, 58.0, 68.0, 88.0), (42.0, 154.0, 62.0, 78.0), (290.0, 154.0, 62.0, 78.0), (44.0, 260.0, 66.0, 90.0), (290.0, 260.0, 64.0, 90.0)].into_iter().enumerate() {
            self.crooked(m, b, 100 + i as i32, b.x + x, b.y + y, w, d);
        }
        let (cx, cy) = (b.x + W / 2.0, b.y + 176.0);
        if let Some(t) = self.seat(m, b, 120, cx, cy, 54.0, 54.0, 140.0) {
            let st = c(0xd0bc98);
            let dk = c(0x9a8464);
            m.b(&t, 0.0, 0.0, 0.0, 50.0, 50.0, 14.0, dk);
            m.b(&t, 0.0, 0.0, 14.0, 38.0, 38.0, 84.0, st);
            for z in [40.0, 68.0, 98.0] {
                m.b(&t, 0.0, 0.0, z, 42.0, 42.0, 3.0, dk);
            }
            // the time of day in the game: noon is straight up
            let hour = v.t * 0.05;
            for s in 0..4 {
                if let Some(wl) = Wall::new(m, &v, &t, s, 38.0, 38.0) {
                    wl.q(m, 0.0, 74.0, 24.0, 22.0, 0.6, c(0xf8f0d8), true);
                    if v.lod > 0 {
                        for (a, l, w) in [(hour, 7.0, 2.6), (hour * 12.0, 10.0, 1.6)] {
                            for k in 1..6 {
                                let u = k as f32 / 5.0 * l;
                                wl.q(m, a.sin() * u, 85.0 + a.cos() * u - w / 2.0, w, w, 0.9, c(0x2a2420), false);
                            }
                        }
                    }
                    wl.q(m, 0.0, 46.0, 8.0, 16.0, 0.6, c(0x3a3430), false);
                    wl.q(m, 0.0, 1.0, 14.0, 22.0, 6.6, c(0x5a3a24), false);
                }
            }
            for (a, e) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                m.b(&t, a * 15.0, e * 15.0, 101.0, 5.0, 5.0, 15.0, st);
            }
            let q = pitch(&mv(&t, 0.0, 0.0, 115.0), (v.t * 1.8).sin() * 0.3);
            m.cone(&q, 0.0, 0.0, -11.0, 6.0, 3.0, 10.0, c(0xe0b040), Mat::Plain);
            m.b(&t, 0.0, 0.0, 116.0, 42.0, 42.0, 3.0, dk);
            m.cone(&t, 0.0, 0.0, 119.0, 24.0, 1.0, 30.0, snowy(c(0x5a9a88)), Mat::Plain);
            m.b(&t, 0.0, 0.0, 147.0, 1.6, 1.6, 12.0, c(0xffd870));
        }
        self.cafe(m, b, cx - 62.0, cy + 74.0, 0);
        self.cafe(m, b, cx + 62.0, cy + 74.0, 1);
        for s in [-1.0, 1.0] {
            if self.free(cx + s * 48.0, cy + 26.0, 10.0) {
                bench(m, &at(cx + s * 48.0, cy + 26.0, 2.0), 0.0, 0.0);
            }
            self.lamp_lot(m, cx + s * 40.0, cy + 122.0);
        }
        self.person_at(m, cx, cy + 52.0, b.seed(), -1.6);
        self.person_at(m, cx + 14.0, cy + 58.0, b.seed() + 1, -1.9);
    }
    /// Beige paving with a pattern of darker stones.
    pub(crate) fn cobbles(&mut self, m: &mut M, b: &Bk) {
        let col = match biome() {
            1 => c(0xb8966c),
            2 => c(0xa8a8a8),
            _ => c(0x9a8868),
        };
        self.floor(m, b.x, b.y, W, frost(col, 0.5), true);
    }
    /// Three parasols and people having coffee.
    pub(crate) fn cafe(&mut self, m: &mut M, b: &Bk, x: f32, y: f32, k: i32) {
        let v = self.cx();
        let col = pick(&[0xd8483a, 0xf0e4c8, 0x3a7a9a, 0xe0a030, 0x5a9a5a], b.h(60 + k as u32));
        for j in 0..3 {
            let (px, py) = (x - 26.0 + j as f32 * 27.0, y + (j % 2) as f32 * 22.0);
            if self.free(px, py, 13.0) {
                parasol(m, &v, px, py, if j == 1 { c(0xf4ecdc) } else { col });
                if hsh(b.seed() + j, k, 7) < 0.8 {
                    self.sitter(m, px - 9.0, py + 1.0, b.seed() + j * 3 + k, 0.0);
                }
                if hsh(b.seed() + j, k, 8) < 0.5 {
                    self.sitter(m, px + 9.0, py + 1.0, b.seed() + j * 3 + k + 40, PI);
                }
            }
        }
    }

    pub(crate) fn cafes(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.cobbles(m, b);
        for i in 0..4 {
            let w = 66.0 + b.h(i) * 12.0;
            self.crooked(m, b, 100 + i as i32, b.x + 46.0 + i as f32 * 79.0, b.y + 52.0, w, 76.0);
        }
        for i in 0..2 {
            self.crooked(m, b, 104 + i, b.x + 42.0, b.y + 138.0 + i as f32 * 90.0, 62.0, 74.0);
        }
        let (cx, cy) = (b.x + 196.0, b.y + 204.0);
        if self.free(cx, cy, 44.0) {
            let t = at(cx, cy, 2.0);
            m.cyl(&t, 0.0, 0.0, 0.0, 56.0, 0.5, c(0xb8a684));
            fountain(m, &v, cx, cy, 1.15);
            statue(m, &v, cx, cy - 2.0, 0.55, c(0x6aa08a));
        }
        self.cafe(m, b, b.x + 116.0, b.y + 132.0, 0);
        self.cafe(m, b, b.x + 276.0, b.y + 134.0, 1);
        self.cafe(m, b, b.x + 120.0, b.y + 278.0, 2);
        self.cafe(m, b, b.x + 268.0, b.y + 278.0, 3);
        for j in 0..3 {
            self.tre(m, b, 40 + j, b.x + 304.0, b.y + 176.0 + j as f32 * 50.0, 11.0);
        }
        // pigeons that hop
        if v.lod > 0 {
            for j in 0..7u32 {
                let (x, y) = (cx + 50.0 + b.h(20 + j) * 40.0, cy - 30.0 + b.h(30 + j) * 60.0);
                if self.free(x, y, 3.0) {
                    let hop = ((v.t * 2.0 + j as f32).sin() - 0.8).max(0.0) * 10.0;
                    let q = yaw(&at(x, y, 2.0 + hop), b.h(40 + j) * TAU);
                    m.b(&q, 0.0, 0.0, 0.0, 4.0, 2.4, 2.6, c(0x8a929c));
                    m.b(&q, 2.2, 0.0, 2.0, 1.8, 1.8, 2.0, c(0x5a7a78));
                }
            }
        }
        let t = at(b.x, b.y, 2.0);
        if v.lod > 0 {
            bunting(m, &t, (80.0, 100.0, 34.0), (300.0, 100.0, 34.0), 22, v.t);
        }
    }

    /// Covered market hall with glass roof and stalls outside.
    pub(crate) fn covered(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.cobbles(m, b);
        if let Some(t) = self.seat(m, b, 100, b.x + 166.0, b.y + 82.0, 260.0, 120.0, 64.0) {
            let st = c(0xc89a6a);
            let iron = c(0x3a6a58);
            m.b(&t, 0.0, 0.0, 0.0, 256.0, 116.0, 26.0, st);
            for j in 0..10 {
                m.b(&t, -117.0 + j as f32 * 26.0, 59.0, 0.0, 6.0, 5.0, 34.0, iron);
                if j < 9 {
                    m.e(&t, -104.0 + j as f32 * 26.0, 58.4, 1.0, 17.0, 0.8, 20.0, c(0xffe0a0));
                    m.b(&t, -104.0 + j as f32 * 26.0, 63.0, 21.0, 20.0, 10.0, 1.6, party(j));
                }
            }
            m.b(&t, 0.0, 0.0, 26.0, 260.0, 122.0, 4.0, iron);
            gab(m, &t, 0.0, 0.0, 30.0, 256.0, 118.0, 18.0, mix(c(0x9cc8d0), c(0xf0f8ff), snow_on()), iron);
            m.b(&t, 0.0, 0.0, 42.0, 200.0, 36.0, 10.0, iron);
            gab(m, &t, 0.0, 0.0, 52.0, 206.0, 42.0, 10.0, snowy(c(0x86b4bc)), iron);
            if let Some(wl) = Wall::facing(m, &v, &t, 200.0, 18.2) {
                wl.text(m, &v, "OLD MARKET", 0.0, 43.0, 1.5, 0.3, c(0xffe0a0), true);
            }
        }
        for j in 0..10 {
            let (x, y) = (b.x + 42.0 + (j % 5) as f32 * 62.0, b.y + 190.0 + (j / 5) as f32 * 62.0);
            if hsh(b.seed(), j, 3) < 0.85 && self.free(x, y, 18.0) {
                stall(m, &at(x, y, 2.0), b.seed() + j, v.t, v.lod);
            }
        }
        for j in 0..6u32 {
            self.person_at(m, b.x + 40.0 + j as f32 * 50.0, b.y + 218.0 + b.h(j) * 12.0, b.seed() + j as i32, b.h(10 + j) * TAU);
        }
        for s in [18.0, 314.0] {
            self.tre(m, b, 40 + s as i32, b.x + s, b.y + 302.0, 11.0);
        }
    }

    // ---------- University Hill ----------

    pub(crate) fn dome(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.floor(m, b.x, b.y, W, lawn(m), true);
        let (cx, cy) = (b.x + 150.0, b.y + 126.0);
        // the hill it stands on
        if let Some(t) = self.seat(m, b, 100, cx, cy, 190.0, 170.0, 92.0) {
            for j in 0..3 {
                m.cyl(&t, 0.0, 0.0, 0.0, 98.0 - j as f32 * 16.0, 5.0 + j as f32 * 5.0, mix(lawn(m), WHITE, j as f32 * 0.03));
            }
            let q = mv(&t, 0.0, 0.0, 15.0);
            m.cyl(&q, 0.0, 0.0, 0.0, 44.0, 26.0, c(0xe8e4d8));
            m.cyl(&q, 0.0, 0.0, 24.0, 46.0, 4.0, c(0xb8b4a8));
            // dome in rings, with the slit and the telescope turning
            let turn = (v.t * 0.05).sin() * 0.8 + 1.2;
            for j in 0..5 {
                let (a, e) = (j as f32 / 5.0 * FRAC_PI_2, (j + 1) as f32 / 5.0 * FRAC_PI_2);
                m.cone(&yaw(&q, turn), 0.0, 0.0, 28.0 + a.sin() * 42.0, a.cos() * 43.0, e.cos() * 43.0 + 0.02, (e.sin() - a.sin()) * 42.0, snowy(c(0xa8bcc8)), Mat::Plain);
            }
            let s = yaw(&mv(&q, 0.0, 0.0, 30.0), turn);
            let s = pitch(&s, -0.9);
            m.b(&s, 0.0, 0.0, 20.0, 12.0, 12.0, 34.0, c(0x2a3440));
            m.cyl(&s, 0.0, 0.0, 40.0, 6.0, 22.0, c(0xf0f0ea));
            m.e(&s, 0.0, 0.0, 62.0, 8.0, 8.0, 0.6, c(0x8ad8ff));
            if let Some(wl) = Wall::facing(m, &v, &q, 40.0, 44.0) {
                wl.q(m, 0.0, 0.0, 16.0, 18.0, 0.4, c(0xffdf9c), true);
            }
            for j in 0..4 {
                m.b(&t, 0.0, 60.0 + j as f32 * 10.0, 0.0, 26.0, 10.0, 15.3 - j as f32 * 4.0, c(0xc8c4b8));
            }
        }
        path(m, (cx, cy + 96.0), (cx + 26.0, b.y + 326.0), 16.0, 2.35, c(0xb8a884));
        path(m, (cx + 14.0, b.y + 270.0), (b.x + 326.0, b.y + 200.0), 13.0, 2.3, c(0xb8a884));
        self.hall(m, b, 101, b.x + 286.0, b.y + 82.0, 66.0, 120.0);
        // star-gazers with telescopes and planets on posts
        for j in 0..4 {
            let (x, y) = (b.x + 50.0 + j as f32 * 34.0, b.y + 284.0);
            if self.free(x, y, 9.0) {
                let t = at(x, y, 2.0);
                m.b(&t, 0.0, 0.0, 0.0, 2.0, 2.0, 12.0, c(0x4a5058));
                m.ball(&t, 0.0, 0.0, 16.0, 4.0 + j as f32 * 1.2, [c(0xc0b0a0), c(0xe8b060), c(0x4a90d0), c(0xd8603a)][j as usize], Mat::Plain);
            }
        }
        if self.free(b.x + 252.0, b.y + 262.0, 10.0) {
            let t = yaw(&at(b.x + 252.0, b.y + 262.0, 2.0), -0.7);
            m.bar(&t, (0.0, 0.0, 0.0), (0.0, 0.0, 10.0), 1.4, c(0x4a5058), Mat::Plain);
            m.bar(&t, (-5.0, 0.0, 8.0), (9.0, 0.0, 15.0), 3.0, c(0xf0f0ea), Mat::Plain);
            self.person_at(m, b.x + 243.0, b.y + 270.0, b.seed(), -0.7);
        }
        for (j, (x, y)) in [(28.0, 30.0), (30.0, 230.0), (298.0, 176.0), (300.0, 300.0), (222.0, 306.0), (60.0, 312.0)].into_iter().enumerate() {
            self.tre(m, b, 40 + j as i32, b.x + x, b.y + y, 12.0);
        }
    }

    pub(crate) fn track(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.floor(m, b.x, b.y, W, lawn(m), true);
        let (cx, cy) = (b.x + W / 2.0, b.y + 176.0);
        // running track: straights and stepped ends
        let red = c(0xb0523a);
        m.ground(cx - 78.0, cy - 92.0, 156.0, 184.0, 2.25, red, false, 60.0);
        for s in [-1.0, 1.0] {
            let t = at(cx + s * 72.0, cy, 0.0);
            for k in 0..3 {
                m.cyl(&yaw(&t, k as f32 * 0.21), 0.0, 0.0, 2.0, 92.0, 0.22 - k as f32 * 0.02, red);
            }
        }
        m.ground(cx - 80.0, cy - 60.0, 160.0, 120.0, 2.45, c(0x3f8a48), true, 60.0);
        for s in [-1.0, 1.0] {
            m.cyl(&at(cx + s * 72.0, cy, 0.0), 0.0, 0.0, 2.0, 60.0, 0.4, c(0x3f8a48));
        }
        let ln = Color::new(1.0, 1.0, 1.0, 0.75 - m.night * 0.35);
        for r in [70.0, 81.0] {
            for s in [-1.0, 1.0] {
                m.line((cx - 72.0, cy + s * r), (cx + 72.0, cy + s * r), 1.0, 2.7, ln);
                m.arc(cx + s * 72.0, cy, r, 1.0, 2.7, ln, if s > 0.0 { -FRAC_PI_2 } else { FRAC_PI_2 }, 0.5, false);
            }
        }
        m.frame(cx - 70.0, cy - 46.0, 140.0, 92.0, 1.4, 2.75, ln);
        m.line((cx, cy - 46.0), (cx, cy + 46.0), 1.4, 2.75, ln);
        m.ring(cx, cy, 16.0, 1.4, 2.75, ln);
        for s in [-1.0, 1.0] {
            if self.free(cx + s * 72.0, cy, 8.0) {
                let t = at(cx + s * 72.0, cy, 2.0);
                for (a, h) in [(-11.0, 0.0), (11.0, 0.0)] {
                    m.b(&t, 0.0, a, h, 1.6, 1.6, 14.0, WHITE);
                }
                m.b(&t, 0.0, 0.0, 13.0, 1.6, 23.0, 1.6, WHITE);
            }
        }
        // stand along the top with rows of seats
        if let Some(t) = self.seat(m, b, 100, cx, b.y + 38.0, 190.0, 44.0, 30.0) {
            for j in 0..4 {
                m.b(&t, 0.0, -14.0 + j as f32 * 10.0, 0.0, 186.0, 10.0, 24.0 - j as f32 * 6.0, if j % 2 == 0 { c(0x3a6ab0) } else { c(0xe8e4da) });
            }
            m.b(&t, 0.0, -14.0, 44.0, 190.0, 26.0, 2.0, snowy(c(0xd84a3a)));
            for s in [-90.0, 0.0, 90.0] {
                m.b(&t, s, -22.0, 0.0, 2.4, 2.4, 44.0, c(0x6a7078));
            }
        }
        if v.lod > 0 {
            for k in 0..5 {
                // runners on the oval
                let p = (v.t * (26.0 + k as f32 * 2.0) + k as f32 * 170.0) % 765.0;
                let r = 76.0;
                let (x, y, a) = if p < 144.0 {
                    (cx - 72.0 + p, cy + r, 0.0)
                } else if p < 382.0 {
                    let a = FRAC_PI_2 - (p - 144.0) / r;
                    (cx + 72.0 + a.cos() * r, cy + a.sin() * r, a - FRAC_PI_2)
                } else if p < 526.0 {
                    (cx + 72.0 - (p - 382.0), cy - r, PI)
                } else {
                    let a = -FRAC_PI_2 - (p - 526.0) / r;
                    (cx - 72.0 + a.cos() * r, cy + a.sin() * r, a - FRAC_PI_2)
                };
                if self.free(x, y, 6.0) {
                    let t = scl(&yaw(&at(x, y, 2.3), a), 0.56);
                    mini(m, &v, &t, k * 7 + 3, (v.t * 11.0 + k as f32).sin() * 1.1, 0.9);
                }
            }
        }
        for (j, (x, y)) in [(20.0, 24.0), (312.0, 24.0), (20.0, 306.0), (312.0, 306.0), (100.0, 312.0), (232.0, 312.0)].into_iter().enumerate() {
            self.tre(m, b, 40 + j as i32, b.x + x, b.y + y, 11.0);
        }
        for s in [-1.0, 1.0] {
            self.flood(m, b, 110 + s as i32, cx + s * 148.0, b.y + 62.0, 74.0);
        }
    }
    /// Tall floodlight mast.
    pub(crate) fn flood(&mut self, m: &mut M, b: &Bk, i: i32, x: f32, y: f32, h: f32) {
        if let Some(t) = self.seat(m, b, i, x, y, 12.0, 10.0, h) {
            m.b(&t, 0.0, 0.0, 0.0, 7.0, 7.0, 4.0, c(0x5a626c));
            m.b(&t, 0.0, 0.0, 4.0, 3.0, 3.0, h - 14.0, c(0x8a929c));
            m.b(&t, 0.0, 0.0, h - 14.0, 26.0, 3.0, 13.0, c(0x3a4048));
            for a in 0..6 {
                m.e(&t, -8.0 + (a % 3) as f32 * 8.0, 2.0, h - 12.6 + (a / 3) as f32 * 5.6, 6.0, 1.0, 4.4, c(0xfffbe4));
            }
        }
    }

    /// Library, reading lawn and a pile of giant books.
    pub(crate) fn library(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.floor(m, b.x, b.y, W, lawn(m), true);
        let cx = b.x + W / 2.0;
        for (p, q) in [((20.0, 316.0), (312.0, 140.0)), ((312.0, 316.0), (20.0, 140.0))] {
            path(m, (b.x + p.0, b.y + p.1), (b.x + q.0, b.y + q.1), 13.0, if p.0 < 100.0 { 2.3 } else { 2.42 }, c(0xc0b08c));
        }
        self.hall(m, b, 100, cx, b.y + 62.0, 230.0, 92.0);
        self.hall(m, b, 101, b.x + 40.0, b.y + 170.0, 58.0, 96.0);
        self.hall(m, b, 102, b.x + 292.0, b.y + 170.0, 58.0, 96.0);
        if self.free(cx, b.y + 228.0, 26.0) {
            let t = at(cx, b.y + 228.0, 2.0);
            m.cyl(&t, 0.0, 0.0, 0.0, 30.0, 0.7, c(0xc0b08c));
            for (j, col) in [0xc04a3a, 0x3a6ab0, 0xe0b040, 0x4a9a5a].into_iter().enumerate() {
                let q = yaw(&mv(&t, 0.0, 0.0, 0.8 + j as f32 * 7.6), j as f32 * 0.5 - 0.6);
                m.b(&q, 0.0, 0.0, 0.0, 34.0 - j as f32 * 3.0, 24.0 - j as f32 * 2.0, 1.4, c(col));
                m.b(&q, 1.0, 0.5, 1.4, 31.0 - j as f32 * 3.0, 21.0 - j as f32 * 2.0, 4.6, c(0xf0e8d4));
                m.b(&q, 0.0, 0.0, 6.0, 34.0 - j as f32 * 3.0, 24.0 - j as f32 * 2.0, 1.4, c(col));
            }
        }
        for (j, (x, y)) in [(104.0, 150.0), (228.0, 150.0), (60.0, 256.0), (272.0, 256.0), (120.0, 306.0), (212.0, 306.0), (24.0, 300.0), (308.0, 300.0)].into_iter().enumerate() {
            self.blossom(m, b, 40 + j as i32, b.x + x, b.y + y, 12.0, if j % 3 == 0 { c(0xe0a040) } else { c(0x4a9a4c) });
        }
        // students on blankets
        for j in 0..4u32 {
            let (x, y) = (b.x + [92.0, 238.0, 150.0, 190.0][j as usize], b.y + [196.0, 200.0, 288.0, 180.0][j as usize]);
            if v.lod > 0 && self.free(x, y, 12.0) {
                m.b(&yaw(&at(x, y, 2.0), b.h(j) * 2.0), 0.0, 0.0, 0.0, 22.0, 15.0, 0.6, party(j as i32 + 1));
                self.sitter(m, x - 4.0, y, b.seed() + j as i32, b.h(j) * TAU);
                if j < 2 {
                    self.sitter(m, x + 8.0, y + 2.0, b.seed() + j as i32 + 9, PI + b.h(j) * 3.0);
                }
            }
        }
    }

    /// Dormitories round a yard with a barbecue, bikes and a band practising.
    pub(crate) fn dorms(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.floor(m, b.x, b.y, W, lawn(m), true);
        m.ground(b.x + 90.0, b.y + 112.0, 152.0, 210.0, 2.3, c(0xb0a080), true, 60.0);
        for (i, (x, y, w, d)) in [(84.0, 56.0, 140.0, 84.0), (248.0, 56.0, 140.0, 84.0), (44.0, 210.0, 66.0, 190.0), (288.0, 210.0, 66.0, 190.0)].into_iter().enumerate() {
            let h = 46.0 + b.h(i as u32) * 20.0;
            let Some(t) = self.seat(m, b, 100 + i as i32, b.x + x, b.y + y, w, d, h) else { continue };
            let wall = [c(0xb8603c), c(0xc87a4a), c(0x9c4a38), c(0xa85a40)][i];
            m.b(&t, 0.0, 0.0, 0.0, w, d, h, wall);
            m.s(&t, 0.0, 0.0, h, w, d, 1.4, snowy(c(0x6a6e74)));
            rim(m, &t, w + 1.4, d + 1.4, h, c(0xe0d6c0), 4.0);
            windows(m, &v, &t, w, d, 4.0, h - 3.0, 14.0, 13.0, b.seed() + i as i32 * 3, Sty::Punch, c(0xffdf9c));
            if v.lod > 0 {
                // posters and flags hung from the windows
                if let Some(wl) = Wall::new(m, &v, &t, 0, w, d) {
                    for j in 0..3 {
                        wl.q(m, (hsh(i as i32, j, 3) - 0.5) * w * 0.7, 18.0 + (j % 2) as f32 * 14.0, 9.0, 12.0, 1.2, party(j + i as i32), false);
                    }
                }
                m.b(&t, -w * 0.2, 0.0, h + 1.4, 12.0, 10.0, 6.0, c(0x9aa0a8));
            }
        }
        // the band
        let (cx, cy) = (b.x + W / 2.0, b.y + 146.0);
        if self.free(cx, cy, 34.0) {
            let t = at(cx, cy, 2.0);
            m.b(&t, 0.0, 0.0, 0.0, 74.0, 36.0, 4.0, c(0x8a6040));
            for s in [-1.0, 1.0] {
                m.b(&t, s * 32.0, 6.0, 4.0, 9.0, 8.0, 16.0, c(0x1c1e24));
                let beat = 1.0 + (v.t * 9.0).sin().abs() * 0.2;
                m.cyl(&roll(&mv(&t, s * 32.0, 10.0, 14.0), FRAC_PI_2), 0.0, 0.0, 0.0, 3.0 * beat, 0.8, c(0x6a7078));
            }
            m.cyl(&t, 0.0, -8.0, 4.0, 6.0, 6.0, c(0xd84a3a));
            m.cyl(&t, 9.0, -9.0, 9.0, 4.0, 0.6, c(0xe8c050));
            for (j, (x, y)) in [(-18.0, 4.0), (18.0, 4.0), (0.0, -14.0)].into_iter().enumerate() {
                if v.lod > 0 {
                    let q = scl(&yaw(&mv(&t, x, y, 4.0), FRAC_PI_2), 0.56);
                    mini(m, &v, &q, b.seed() + j as i32, (v.t * 8.0 + j as f32).sin() * 0.3, 1.0 + (v.t * 12.0 + j as f32).sin() * 0.4);
                    if j < 2 {
                        m.bar(&q, (6.0, -9.0, 20.0), (6.0, 12.0, 16.0), 3.0, [c(0xe04a30), c(0x3a80e0)][j], Mat::Plain);
                    }
                }
            }
        }
        for j in 0..5u32 {
            self.person_at(m, cx - 44.0 + j as f32 * 21.0, cy + 40.0 + b.h(10 + j) * 16.0, b.seed() + 20 + j as i32, -FRAC_PI_2);
        }
        // bikes
        if v.lod > 0 {
            for j in 0..6 {
                let (x, y) = (b.x + 108.0 + j as f32 * 9.0, b.y + 262.0);
                if self.free(x, y, 8.0) {
                    bike(m, &yaw(&at(x, y, 2.0), FRAC_PI_2 + 0.1), party(j));
                }
            }
        }
        if self.free(b.x + 214.0, b.y + 256.0, 10.0) {
            let t = at(b.x + 214.0, b.y + 256.0, 2.0);
            m.cyl(&t, 0.0, 0.0, 0.0, 5.0, 9.0, c(0x24262a));
            m.e(&t, 0.0, 0.0, 9.0, 7.0, 7.0, 0.5, c(0xff7a30));
            smoke(m, &t, 0.0, 0.0, 10.0, 3.0, 28.0, 4, Color::new(0.8, 0.8, 0.82, 0.3), v.t);
            self.person_at(m, b.x + 226.0, b.y + 254.0, b.seed() + 31, PI);
        }
        for (j, x) in [100.0, 166.0, 232.0].into_iter().enumerate() {
            self.tre(m, b, 40 + j as i32, b.x + x, b.y + 304.0, 10.0);
        }
    }

    /// Glasshouses full of plants, and a science block.
    pub(crate) fn glasshouse(&mut self, m: &mut M, b: &Bk) {
        self.floor(m, b.x, b.y, W, lawn(m), true);
        m.ground(b.x + 154.0, b.y + 20.0, 22.0, 302.0, 2.3, c(0xc0b08c), true, 60.0);
        for (i, (x, y)) in [(82.0, 82.0), (248.0, 82.0), (82.0, 226.0)].into_iter().enumerate() {
            let Some(t) = self.seat(m, b, 100 + i as i32, b.x + x, b.y + y, 126.0, 110.0, 54.0) else { continue };
            m.b(&t, 0.0, 0.0, 0.0, 122.0, 104.0, 4.0, c(0xe4e0d4));
            for j in 0..12u32 {
                let (px, py) = (-48.0 + (j % 4) as f32 * 32.0, -34.0 + (j / 4) as f32 * 34.0);
                let hh = 8.0 + hsh(i as i32, j as i32, 3) * 22.0;
                m.b(&t, px, py, 4.0, 3.0, 3.0, hh, c(0x6a4a30));
                m.s(&t, px, py, hh, 17.0, 17.0, 9.0, pick(&[0x3fa050, 0x2f8a40, 0xe06a90, 0x70b040, 0xf0a030], hsh(i as i32, j as i32, 4)));
            }
            let glass = Color::new(0.72, 0.92, 1.0, 0.26);
            let fr = c(0xf0f4f4);
            m.b(&t, 0.0, 52.0, 4.0, 122.0, 0.8, 30.0, glass);
            for s in [-1.0, 1.0] {
                m.b(&t, s * 61.0, 0.0, 4.0, 0.8, 104.0, 30.0, glass);
                let q = roll(&mv(&t, 0.0, s * 27.0, 43.0), s * 0.36);
                m.b(&q, 0.0, 0.0, 0.0, 122.0, 57.0, 0.8, glass);
            }
            for j in 0..6 {
                let px = -60.0 + j as f32 * 24.0;
                m.b(&t, px, 52.0, 4.0, 2.0, 2.0, 30.0, fr);
                m.bar(&t, (px, 52.0, 34.0), (px, 0.0, 53.0), 1.6, fr, Mat::Plain);
                m.bar(&t, (px, -52.0, 34.0), (px, 0.0, 53.0), 1.6, fr, Mat::Plain);
            }
            m.b(&t, 0.0, 0.0, 52.0, 122.0, 3.0, 2.4, fr);
        }
        self.hall(m, b, 104, b.x + 252.0, b.y + 218.0, 122.0, 88.0);
        for (j, (x, y)) in [(196.0, 300.0), (300.0, 300.0), (30.0, 306.0), (132.0, 306.0), (165.0, 40.0)].into_iter().enumerate() {
            if j < 4 {
                self.tre(m, b, 40 + j as i32, b.x + x, b.y + y, 11.0);
            }
        }
        self.person_at(m, b.x + 166.0, b.y + 180.0, b.seed(), 1.5);
        self.person_at(m, b.x + 160.0, b.y + 280.0, b.seed() + 1, 0.0);
    }

    // ---------- Ironworks ----------

    pub(crate) fn smelter(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.floor(m, b.x, b.y, W, c(0x403834), false);
        if let Some(t) = self.seat(m, b, 100, b.x + 130.0, b.y + 94.0, 226.0, 150.0, 74.0) {
            let wall = c(0x6a4438);
            m.b(&t, 0.0, 0.0, 0.0, 222.0, 146.0, 48.0, wall);
            m.b(&t, 0.0, -20.0, 48.0, 180.0, 70.0, 22.0, darken(wall, 0.15));
            m.s(&t, 0.0, 0.0, 48.0, 224.0, 148.0, 1.8, snowy(c(0x4a4644)));
            m.s(&t, 0.0, -20.0, 70.0, 184.0, 74.0, 1.8, snowy(c(0x5a5450)));
            if let Some(wl) = Wall::new(m, &v, &t, 0, 222.0, 146.0) {
                for j in 0..5 {
                    let px = -88.0 + j as f32 * 44.0;
                    wl.q(m, px, 0.0, 32.0, 26.0, 0.6, c(0x1c1614), false);
                    let f = 0.75 + 0.25 * (v.t * 3.0 + j as f32 * 1.9).sin();
                    wl.q(m, px, 0.0, 28.0, 22.0 * f, 0.9, mix(c(0xff5a10), c(0xffc040), f - 0.5), true);
                    wl.q(m, px, 32.0, 26.0, 8.0, 0.6, c(0xff9a40), true);
                }
            }
        }
        // three stacks
        for i in 0..3 {
            let (x, y, h) = (b.x + 272.0 + (i % 2) as f32 * 32.0, b.y + 34.0 + i as f32 * 52.0, 150.0 - i as f32 * 18.0);
            if let Some(t) = self.seat(m, b, 101 + i, x, y, 26.0, 26.0, h) {
                m.cone(&t, 0.0, 0.0, 0.0, 14.0, 8.5, h, c(0x9a5444), Mat::Plain);
                for z in [0.72, 0.86] {
                    m.cone(&t, 0.0, 0.0, h * z, 10.8, 10.4, 8.0, c(0xe8e0d0), Mat::Plain);
                }
                m.e(&t, 0.0, 0.0, h, 11.0, 11.0, 1.0, c(0xff7a30));
                smoke(m, &t, 0.0, 0.0, h, 12.0, 100.0, if v.lod == 0 { 5 } else { 10 }, Color::new(0.5, 0.48, 0.5, 0.45), v.t + i as f32 * 4.0);
            }
        }
        // ladle on rails pouring hot metal into moulds
        m.ground(b.x + 20.0, b.y + 196.0, 292.0, 8.0, 2.3, c(0x2a2624), false, 100.0);
        let p = (v.t * 0.25).sin();
        let x = b.x + 130.0 + p * 90.0;
        if self.free(x, b.y + 200.0, 20.0) {
            let t = at(x, b.y + 200.0, 2.0);
            m.b(&t, 0.0, 0.0, 0.0, 34.0, 20.0, 5.0, c(0x3a3e44));
            m.cone(&t, 0.0, 0.0, 5.0, 10.0, 13.0, 16.0, c(0x4a4644), Mat::Plain);
            m.cyl(&t, 0.0, 0.0, 20.0, 11.0, 1.4, c(0x4a4644));
            m.e(&t, 0.0, 0.0, 21.0, 14.0, 14.0, 0.8, c(0xffa030));
            smoke(m, &t, 0.0, 0.0, 22.0, 4.0, 30.0, 4, Color::new(1.0, 0.7, 0.4, 0.3), v.t);
        }
        for j in 0..6 {
            let (x, y) = (b.x + 40.0 + j as f32 * 34.0, b.y + 244.0);
            if self.free(x, y, 14.0) {
                let hot = (1.0 - ((v.t * 0.08 + j as f32 * 0.17).fract())).powi(2);
                m.b(&at(x, y, 2.0), 0.0, 0.0, 0.0, 26.0, 16.0, 5.0, c(0x3a3634));
                m.part(&at(x, y, 2.0), 0.0, 0.0, 5.0, 21.0, 11.0, 1.0, mix(c(0x6a5a54), c(0xff8a20), hot), if hot > 0.2 { Mat::Glow } else { Mat::Plain });
            }
        }
        for j in 0..2 {
            let (x, y) = (b.x + 270.0, b.y + 216.0 + j as f32 * 56.0);
            if self.free(x, y, 26.0) {
                m.cone(&at(x, y, 2.0), 0.0, 0.0, 0.0, 30.0, 5.0, 20.0, [c(0x2a2624), c(0x8a4a2c)][j as usize], Mat::Plain);
            }
        }
        barrels(m, b.x + 26.0, b.y + 286.0, 5, b.seed());
        self.person_at(m, b.x + 120.0, b.y + 276.0, b.seed(), -1.4);
        self.person_at(m, b.x + 204.0, b.y + 280.0, b.seed() + 1, 2.0);
    }

    pub(crate) fn tanks(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.floor(m, b.x, b.y, W, c(0x4a4640), false);
        let pipe = [c(0xd0a030), c(0x4a8ab0), c(0xb05040)];
        for i in 0..6 {
            let (x, y) = (b.x + 60.0 + (i % 3) as f32 * 106.0, b.y + 64.0 + (i / 3) as f32 * 122.0);
            let r = 38.0 - (i % 2) as f32 * 6.0;
            let h = 34.0 + hsh(b.seed(), i, 2) * 34.0;
            let Some(t) = self.seat(m, b, 100 + i, x, y, r * 2.0, r * 2.0, h + 8.0) else { continue };
            let col = pick(&[0xd8d4c8, 0xb8c0c4, 0xc89a6a, 0x8aa0a8], hsh(b.seed(), i, 3));
            if i % 3 == 2 {
                // a gas ball on legs
                for (px, py, _) in round(6, r * 0.8) {
                    m.b(&t, px, py, 0.0, 3.0, 3.0, h * 0.6, c(0x6a7078));
                }
                m.ball(&t, 0.0, 0.0, h * 0.7, r * 0.86, col, Mat::Plain);
                m.cyl(&t, 0.0, 0.0, h * 0.7 - 2.0, r * 0.9, 3.0, c(0xd84a3a));
            } else {
                m.cyl(&t, 0.0, 0.0, 0.0, r, h, col);
                m.cone(&t, 0.0, 0.0, h, r, r * 0.3, 6.0, snowy(lighten(col, 0.1)), Mat::Plain);
                m.cyl(&t, 0.0, 0.0, h * 0.72, r + 0.6, 6.0, pipe[(i % 3) as usize]);
                if v.lod > 0 {
                    for j in 0..6 {
                        m.b(&t, r * 0.7 - 1.0, r * 0.74 + 1.0, j as f32 * h / 6.0, 7.0, 3.0, 1.4, c(0x4a5058));
                    }
                }
            }
        }
        // pipe racks between them, with valves and leaks
        for j in 0..3 {
            let (y, z) = (b.y + 126.0 + j as f32 * 6.0, 14.0 + j as f32 * 5.0);
            for s in 0..4 {
                let x = b.x + 52.0 + s as f32 * 78.0;
                if self.free(x, y, 34.0) {
                    m.b(&at(x, y, 2.0), 0.0, 0.0, z, 78.0, 4.4, 4.4, pipe[j]);
                    if j == 0 {
                        m.b(&at(x, y + 5.0, 2.0), 0.0, 0.0, 0.0, 3.0, 16.0, 13.0, c(0x4a5058));
                    }
                }
            }
        }
        for j in 0..3 {
            let (x, y) = (b.x + 113.0 + j as f32 * 80.0, b.y + 258.0);
            if self.free(x, y, 20.0) {
                m.bar(&at(x, y, 2.0), (0.0, -60.0, 8.0), (0.0, 24.0, 8.0), 5.0, pipe[j], Mat::Plain);
                m.b(&at(x, y, 2.0), 0.0, 24.0, 0.0, 6.0, 6.0, 12.0, pipe[j]);
                let q = roll(&mv(&at(x, y, 2.0), 0.0, 28.0, 10.0), FRAC_PI_2);
                m.cyl(&yaw(&q, v.t * 0.4), 0.0, 0.0, 0.0, 5.0, 1.2, c(0xe03a30));
                smoke(m, &at(x, y, 2.0), 3.0, 0.0, 12.0, 2.6, 26.0, 4, Color::new(0.9, 0.92, 0.95, 0.35), v.t + j as f32 * 2.0);
            }
        }
        if self.free(b.x + 60.0, b.y + 290.0, 30.0) {
            truck(m, &at(b.x + 64.0, b.y + 294.0, 2.0), c(0xd8dce0));
        }
        self.person_at(m, b.x + 250.0, b.y + 296.0, b.seed(), -1.0);
        self.lamp_lot(m, b.x + 316.0, b.y + 300.0);
    }

    /// Quarry works: belts carrying rubble up to a hopper, over heaps.
    pub(crate) fn conveyor(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.floor(m, b.x, b.y, W, c(0x5a4c40), true);
        for (i, (x, y, r, col)) in [(60.0, 62.0, 46.0, 0x8a7a68), (150.0, 48.0, 36.0, 0x3a3634), (66.0, 270.0, 42.0, 0xb8844c), (270.0, 276.0, 40.0, 0x6a6460)].into_iter().enumerate() {
            if let Some(t) = self.seat(m, b, 100 + i as i32, b.x + x, b.y + y, r * 1.8, r * 1.8, r * 0.8) {
                m.cone(&t, 0.0, 0.0, 0.0, r, r * 0.12, r * 0.75, frost(c(col), 0.8), Mat::Plain);
            }
        }
        if let Some(t) = self.seat(m, b, 110, b.x + 256.0, b.y + 88.0, 96.0, 110.0, 96.0) {
            let col = c(0x7a8088);
            for (a, e) in [(-34.0, -34.0), (34.0, -34.0), (-34.0, 34.0), (34.0, 34.0)] {
                m.b(&t, a, e, 0.0, 6.0, 6.0, 42.0, c(0x4a5058));
            }
            m.cone(&t, 0.0, 0.0, 26.0, 12.0, 44.0, 26.0, col, Mat::Plain);
            m.b(&t, 0.0, 0.0, 52.0, 80.0, 80.0, 30.0, c(0xa86a3c));
            gab(m, &t, 0.0, 0.0, 82.0, 86.0, 86.0, 14.0, snowy(c(0x8a929a)), c(0xa86a3c));
            m.e(&t, 0.0, 40.6, 62.0, 30.0, 0.8, 10.0, c(0xffd070));
        }
        // the belt
        if self.free(b.x + 140.0, b.y + 170.0, 30.0) {
            let t = at(b.x, b.y, 2.0);
            let (p, q) = ((84.0, 236.0, 8.0), (236.0, 112.0, 74.0));
            m.bar(&t, p, q, 9.0, c(0xd8a030), Mat::Plain);
            for j in 0..3 {
                let k = 0.25 + j as f32 * 0.28;
                m.b(&t, p.0 + (q.0 - p.0) * k, p.1 + (q.1 - p.1) * k, 0.0, 4.0, 4.0, p.2 + (q.2 - p.2) * k - 3.0, c(0x4a5058));
            }
            for j in 0..if v.lod == 0 { 4 } else { 9 } {
                let k = (v.t * 0.09 + j as f32 / 9.0).fract();
                m.b(&mv(&t, p.0 + (q.0 - p.0) * k, p.1 + (q.1 - p.1) * k, p.2 + (q.2 - p.2) * k + 4.0), 0.0, 0.0, 0.0, 6.0, 6.0, 5.0, c(0x8a7a68));
            }
        }
        if self.free(b.x + 176.0, b.y + 270.0, 34.0) {
            truck(m, &yaw(&at(b.x + 176.0, b.y + 274.0, 2.0), 0.3), c(0xe0a030));
            m.cone(&yaw(&at(b.x + 168.0, b.y + 271.0, 2.0), 0.3), 0.0, 0.0, 25.0, 13.0, 3.0, 7.0, c(0x8a7a68), Mat::Plain);
        }
        self.person_at(m, b.x + 130.0, b.y + 292.0, b.seed(), 0.2);
        self.lamp_lot(m, b.x + 316.0, b.y + 200.0);
    }

    /// Scrapyard with a magnet crane that never stops.
    pub(crate) fn scrap(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.floor(m, b.x, b.y, W, c(0x544638), true);
        let cols = [0x8a4a3a, 0x4a6a80, 0x9a8a4a, 0x6a6e72, 0x4a7a5a, 0xa86a3a];
        for i in 0..7 {
            let (x, y) = [(44.0, 48.0), (116.0, 44.0), (190.0, 46.0), (40.0, 124.0), (46.0, 252.0), (120.0, 282.0), (290.0, 270.0)][i as usize];
            let n = 2 + (hsh(b.seed(), i, 4) * 4.0) as i32;
            if let Some(t) = self.seat(m, b, 100 + i, b.x + x, b.y + y, 60.0, 44.0, 12.0 * n as f32) {
                for l in 0..n {
                    for s in 0..2 {
                        let q = yaw(&mv(&t, s as f32 * 26.0 - 13.0, 0.0, l as f32 * 11.0), (hsh(i * 7 + l, s, 5) - 0.5) * 0.5 + FRAC_PI_2);
                        let col = c(cols[(hsh(i * 7 + l, s, 6) * 5.99) as usize]);
                        m.b(&q, 0.0, 0.0, 0.0, 38.0, 20.0, 7.0, col);
                        m.b(&q, -3.0, 0.0, 7.0, 18.0, 17.0, 4.0, darken(col, 0.4));
                    }
                }
            }
        }
        if let Some(t) = self.seat(m, b, 110, b.x + 220.0, b.y + 176.0, 54.0, 54.0, 90.0) {
            for s in [-1.0, 1.0] {
                m.b(&t, 0.0, s * 18.0, 0.0, 52.0, 12.0, 10.0, c(0x1f2226));
            }
            let q = yaw(&mv(&t, 0.0, 0.0, 10.0), (v.t * 0.3).sin() * 1.5 + 2.6);
            m.b(&q, -6.0, 0.0, 0.0, 40.0, 30.0, 18.0, c(0xe0a020));
            m.b(&q, 8.0, 9.0, 18.0, 14.0, 12.0, 14.0, c(0x9fd0e8));
            m.bar(&q, (10.0, -4.0, 16.0), (84.0, -4.0, 70.0), 6.0, c(0xe0a020), Mat::Plain);
            let drop = 34.0 + (v.t * 0.6).cos() * 10.0;
            m.b(&q, 84.0, -4.0, 70.0 - drop, 1.2, 1.2, drop, c(0x1c1e22));
            m.cyl(&q, 84.0, -4.0, 66.0 - drop, 11.0, 5.0, c(0x4a5058));
            if (v.t * 0.6).sin() > 0.0 {
                m.b(&q, 84.0, -4.0, 54.0 - drop, 30.0, 16.0, 10.0, c(0xa84a3a));
            }
        }
        // the crusher and its cubes
        if self.free(b.x + 292.0, b.y + 60.0, 34.0) {
            let t = at(b.x + 292.0, b.y + 60.0, 2.0);
            m.b(&t, 0.0, 0.0, 0.0, 58.0, 70.0, 6.0, c(0x3a3e44));
            for s in [-1.0, 1.0] {
                m.b(&t, s * 26.0, 0.0, 6.0, 6.0, 66.0, 34.0, c(0xd86a28));
            }
            let k = (v.t * 0.5).sin().max(0.0) * 14.0;
            m.b(&t, 0.0, 0.0, 26.0 - k, 46.0, 60.0, 8.0, c(0x8a929c));
            m.b(&t, 0.0, 0.0, 6.0, 36.0, 40.0, 8.0, c(0x6a5a80));
        }
        for j in 0..5 {
            let (x, y) = (b.x + 180.0 + (j % 3) as f32 * 18.0, b.y + 286.0 + (j / 3) as f32 * 4.0);
            if self.free(x, y, 8.0) {
                m.b(&at(x, y, 2.0), 0.0, 0.0, if j > 2 { 14.0 } else { 0.0 }, 14.0, 14.0, 14.0, c(cols[j as usize]));
            }
        }
        self.person_at(m, b.x + 160.0, b.y + 220.0, b.seed(), 0.0);
        // guard dog on a chain
        if v.lod > 0 && self.free(b.x + 240.0, b.y + 250.0, 8.0) {
            dog(m, &yaw(&at(b.x + 240.0 + (v.t * 0.8).sin() * 12.0, b.y + 250.0, 2.0), if (v.t * 0.8).cos() > 0.0 { 0.0 } else { PI }), c(0x4a3426), v.t);
        }
    }

    /// Power plant: two cooling towers, a turbine hall and a switchyard.
    pub(crate) fn cooling(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.floor(m, b.x, b.y, W, c(0x545850), false);
        for i in 0..2 {
            let (x, y) = (b.x + 88.0 + i as f32 * 148.0, b.y + 92.0);
            let h = 118.0;
            let Some(t) = self.seat(m, b, 100 + i, x, y, 126.0, 116.0, h) else { continue };
            let col = c(0xd0ccc0);
            for (z0, z1, a, e) in [(0.0, 0.3, 62.0, 50.0), (0.3, 0.6, 50.0, 42.0), (0.6, 0.85, 42.0, 41.0), (0.85, 1.0, 41.0, 45.0)] {
                m.cone(&t, 0.0, 0.0, z0 * h, a, e, (z1 - z0) * h, col, Mat::Plain);
            }
            m.cyl(&t, 0.0, 0.0, h * 0.9, 45.6, 5.0, c(0xd84a3a));
            m.cyl(&t, 0.0, 0.0, h, 40.0, 0.8, c(0x4a4c4c));
            smoke(m, &t, 0.0, 0.0, h, 34.0, 120.0, if v.lod == 0 { 4 } else { 8 }, Color::new(0.95, 0.96, 0.98, 0.34), v.t + i as f32 * 3.0);
        }
        self.shed(m, b, 104, b.x + 110.0, b.y + 226.0, 180.0, 80.0);
        for j in 0..6 {
            let (x, y) = (b.x + 232.0 + (j % 3) as f32 * 32.0, b.y + 206.0 + (j / 3) as f32 * 46.0);
            if self.free(x, y, 12.0) {
                let t = at(x, y, 2.0);
                m.b(&t, 0.0, 0.0, 0.0, 17.0, 14.0, 13.0, c(0x7a8a84));
                for s in [-5.0, 0.0, 5.0] {
                    m.cyl(&t, s, 0.0, 13.0, 1.6, 9.0, c(0xb86a44));
                }
                if v.lod > 0 && hsh(j, (v.t * 7.0) as i32, 8) < 0.08 {
                    m.bar(&t, (-5.0, 0.0, 22.0), (5.0, 1.0, 24.0), 1.2, c(0xbfe8ff), Mat::Glow);
                }
            }
        }
        fence(m, b.x + 214.0, b.y + 288.0, b.x + 316.0, b.y + 288.0, 14.0, c(0x8a929a));
        self.lamp_lot(m, b.x + 30.0, b.y + 296.0);
        self.person_at(m, b.x + 150.0, b.y + 296.0, b.seed(), 0.0);
    }

    // ---------- The Docks ----------

    /// Container yard under a rolling gantry crane.
    pub(crate) fn gantry(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.floor(m, b.x, b.y, W, c(0x54606a), false);
        for x in [16.0, 312.0] {
            m.ground(b.x + x, b.y + 8.0, 5.0, W - 16.0, 2.3, c(0xe0b030), false, 100.0);
        }
        for (i, (x, y)) in [(92.0, 66.0), (236.0, 66.0), (92.0, 176.0), (236.0, 176.0), (92.0, 280.0)].into_iter().enumerate() {
            self.stacks(m, b, 100 + i as i32, b.x + x, b.y + y, 112.0, 74.0);
        }
        let gy = b.y + 160.0 + (v.t * 0.07 + b.h(1) * 6.0).sin() * 100.0;
        if let Some(t) = self.seat(m, b, 110, b.x + W / 2.0, gy, 312.0, 40.0, 104.0) {
            let col = pick(&[0xe04838, 0x2e86c1, 0xf0b028], b.h(2));
            for s in [-1.0, 1.0] {
                for d in [-15.0, 15.0] {
                    m.b(&t, s * 148.0, d, 0.0, 7.0, 7.0, 82.0, col);
                    m.b(&t, s * 148.0, d, 0.0, 12.0, 12.0, 6.0, c(0x24282e));
                }
                m.b(&t, s * 148.0, 0.0, 30.0, 6.0, 34.0, 5.0, col);
            }
            for d in [-13.0, 13.0] {
                m.b(&t, 0.0, d, 80.0, 312.0, 7.0, 9.0, col);
            }
            let p = (v.t * 0.23).sin() * 104.0;
            let drop = 26.0 + (v.t * 0.41).sin() * 18.0;
            m.b(&t, p, 0.0, 88.0, 28.0, 30.0, 10.0, c(0x3a424c));
            m.b(&t, p + 18.0, 0.0, 70.0, 11.0, 11.0, 11.0, c(0x9fd0e8));
            for s in [-18.0, 18.0] {
                m.b(&t, p + s * 0.6, 0.0, 82.0 - drop, 1.0, 1.0, drop, c(0x1c1e22));
            }
            m.b(&t, p, 0.0, 60.0 - drop, 52.0, 20.0, 20.0, pick(&[0x27ae60, 0xf39c12, 0x9a52c0], b.h(3)));
            m.e(&t, 0.0, 17.4, 83.0, 40.0, 0.8, 3.0, c(0xfff4c8));
        }
        if self.free(b.x + 232.0, b.y + 286.0, 30.0) {
            truck(m, &at(b.x + 236.0, b.y + 288.0, 2.0), c(0x2e86c1));
        }
        self.person_at(m, b.x + 166.0, b.y + 300.0, b.seed(), 0.0);
    }

    /// A basin cut into the block with a ship in for repairs.
    pub(crate) fn drydock(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.floor(m, b.x, b.y, W, c(0x5e666c), false);
        let (x, y) = (b.x + W / 2.0, b.y + 126.0);
        m.ground(b.x + 22.0, b.y + 62.0, 288.0, 128.0, 2.25, c(0xc8a840), false, 60.0);
        let (col, g) = pool_col(m);
        let sea = darken(mix(col, c(0x2a6a94), 0.6), 0.1);
        let t = at(x, y, 2.0);
        m.part(&t, 0.0, 0.0, 0.0, 280.0, 120.0, 0.5, if g { darken(sea, 0.4) } else { sea }, if g { Mat::Glow } else { Mat::Plain });
        if let Some(t) = self.seat(m, b, 100, x, y, 250.0, 66.0, 96.0) {
            let bob = (v.t * 0.7).sin() * 0.6;
            let t = mv(&t, 0.0, 0.0, bob);
            let hull = pick(&[0xb83a30, 0x24406a, 0x2f6a4a], b.h(1));
            for (px, w, d) in [(0.0, 180.0, 58.0), (100.0, 24.0, 42.0), (116.0, 12.0, 24.0), (-96.0, 16.0, 50.0)] {
                m.b(&t, px, 0.0, 0.0, w, d, 20.0, hull);
                m.b(&t, px, 0.0, 20.0, w + 1.0, d + 1.0, 4.0, c(0xf0ece0));
            }
            m.b(&t, -62.0, 0.0, 24.0, 54.0, 42.0, 24.0, c(0xf4f0e6));
            m.b(&t, -66.0, 0.0, 48.0, 36.0, 34.0, 13.0, c(0xf4f0e6));
            if let Some(wl) = Wall::facing(m, &v, &mv(&t, -62.0, 0.0, 0.0), 50.0, 21.2) {
                panes(m, &v, &wl, 27.0, 46.0, 10.0, 10.0, b.seed(), Sty::Punch, c(0xffe0a0));
            }
            if let Some(wl) = Wall::facing(m, &v, &t, 180.0, 29.2) {
                wl.text(m, &v, one(&["LUCKY GULL", "MARY ANN", "BIG WAVE", "OLD SALT"], b.h(2)), 30.0, 8.0, 1.8, 0.4, c(0xf4f0e6), false);
            }
            m.cyl(&t, -66.0, 0.0, 61.0, 9.0, 20.0, hull);
            m.cyl(&t, -66.0, 0.0, 74.0, 9.6, 4.0, c(0xf4f0e6));
            smoke(m, &t, -66.0, 0.0, 82.0, 6.0, 50.0, 5, Color::new(0.6, 0.6, 0.64, 0.4), v.t);
            for a in 0..3 {
                for e in 0..2 {
                    m.b(&t, 4.0 + a as f32 * 34.0, -12.0 + e as f32 * 24.0, 24.0, 32.0, 20.0, 14.0, pick(&[0xf39c12, 0x27ae60, 0x2e86c1, 0xd04434], hsh(b.seed(), a * 2 + e, 5)));
                }
            }
            m.b(&t, 106.0, 0.0, 24.0, 2.4, 2.4, 34.0, c(0xf4f0e6));
        }
        // luffing crane on the quay
        if let Some(t) = self.seat(m, b, 101, b.x + 236.0, b.y + 232.0, 44.0, 44.0, 120.0) {
            let col = c(0xf0b028);
            for (a, e) in [(-15.0, -15.0), (15.0, -15.0), (-15.0, 15.0), (15.0, 15.0)] {
                m.b(&t, a, e, 0.0, 5.0, 5.0, 36.0, col);
            }
            m.b(&t, 0.0, 0.0, 34.0, 38.0, 38.0, 5.0, col);
            let q = yaw(&mv(&t, 0.0, 0.0, 39.0), -1.5 + (v.t * 0.17).sin() * 0.8);
            m.b(&q, -6.0, 0.0, 0.0, 34.0, 24.0, 18.0, col);
            m.b(&q, 9.0, 8.0, 4.0, 12.0, 10.0, 12.0, c(0x9fd0e8));
            m.bar(&q, (8.0, 0.0, 14.0), (84.0, 0.0, 74.0), 5.0, col, Mat::Plain);
            m.b(&q, 84.0, 0.0, 34.0, 1.0, 1.0, 40.0, c(0x1c1e22));
            m.b(&q, 84.0, 0.0, 28.0, 12.0, 12.0, 6.0, c(0x4a5058));
        }
        for j in 0..7 {
            let px = b.x + 34.0 + j as f32 * 44.0;
            if self.free(px, b.y + 196.0, 5.0) {
                m.cyl(&at(px, b.y + 197.0, 2.0), 0.0, 0.0, 0.0, 3.4, 6.0, c(0x2a2e34));
            }
        }
        self.dockhouse(m, b, 102, b.x + 76.0, b.y + 266.0, 120.0, 76.0);
        self.person_at(m, b.x + 176.0, b.y + 214.0, b.seed(), -1.5);
        self.person_at(m, b.x + 296.0, b.y + 280.0, b.seed() + 1, 2.0);
    }

    /// Lighthouse on rocks, a sailors' pub, nets and lobster pots.
    pub(crate) fn lighthouse(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.floor(m, b.x, b.y, W, c(0x7a7a70), true);
        let (x, y) = (b.x + 236.0, b.y + 112.0);
        if let Some(t) = self.seat(m, b, 100, x, y, 92.0, 92.0, 170.0) {
            for j in 0..8 {
                let a = j as f32 * 0.785;
                m.b(&yaw(&t, a), 38.0, 0.0, 0.0, 26.0, 28.0, 8.0 + hsh(b.seed(), j, 2) * 8.0, c(0x5e6264));
            }
            m.cyl(&t, 0.0, 0.0, 0.0, 40.0, 11.0, c(0x767a7c));
            for j in 0..6 {
                let k = j as f32 / 6.0;
                m.cone(&t, 0.0, 0.0, 11.0 + k * 114.0, 22.0 - k * 9.0, 22.0 - (k + 1.0 / 6.0) * 9.0, 19.1, if j % 2 == 0 { c(0xf4f0e6) } else { c(0xd83a30) }, Mat::Plain);
            }
            m.cyl(&t, 0.0, 0.0, 125.0, 18.0, 3.0, c(0x3a3f48));
            m.cyl(&t, 0.0, 0.0, 128.0, 9.0, 13.0, c(0xfff2b0));
            m.e(&t, 0.0, 0.0, 129.0, 15.0, 15.0, 11.0, c(0xfff2b0));
            m.cone(&t, 0.0, 0.0, 141.0, 14.0, 1.0, 12.0, c(0xd83a30), Mat::Plain);
            m.b(&t, 0.0, 22.0, 11.0, 10.0, 3.0, 15.0, c(0x3a5a7a));
            if m.night > 0.15 {
                for s in [0.0, PI] {
                    let q = pitch(&yaw(&mv(&t, 0.0, 0.0, 134.0), v.t * 0.7 + s), -FRAC_PI_2);
                    m.cone(&q, 0.0, 0.0, 6.0, 3.0, 30.0, 260.0, Color::new(1.0, 0.95, 0.7, 0.13 * m.night), Mat::Glow);
                }
            }
        }
        if let Some(t) = self.seat(m, b, 101, b.x + 88.0, b.y + 82.0, 136.0, 104.0, 56.0) {
            let wall = c(0x3a6a7a);
            m.b(&t, 0.0, 0.0, 0.0, 132.0, 100.0, 34.0, wall);
            shop(m, &v, &t, 132.0, 100.0, "THE ANCHOR", c(0xffc040), wall);
            gab(m, &t, 0.0, 0.0, 34.0, 140.0, 108.0, 22.0, snowy(c(0x7a4030)), wall);
            m.b(&t, 40.0, -20.0, 40.0, 9.0, 9.0, 24.0, c(0x8a5a4a));
            smoke(m, &t, 40.0, -20.0, 64.0, 3.4, 36.0, 4, Color::new(0.8, 0.8, 0.82, 0.3), v.t);
        }
        // boat sheds, upturned boats, pots and nets
        for j in 0..3 {
            let (x, y) = (b.x + 48.0 + j as f32 * 60.0, b.y + 232.0);
            if self.free(x, y, 24.0) {
                rowboat(m, &yaw(&at(x, y, 2.0), FRAC_PI_2 + 0.1 * j as f32), party(j + b.bx), v.lod);
            }
        }
        for j in 0..8 {
            let (x, y) = (b.x + 210.0 + (j % 4) as f32 * 22.0, b.y + 226.0 + (j / 4) as f32 * 24.0);
            if self.free(x, y, 9.0) && v.lod > 0 {
                let t = at(x, y, 2.0);
                m.b(&t, 0.0, 0.0, 0.0, 15.0, 11.0, 7.0, c(0x8a6a3c));
                m.b(&t, 0.0, 0.0, 7.0, 12.0, 8.0, 1.4, c(0x4a7a6a));
                m.ball(&t, 4.0, 5.0, 4.0, 2.6, c(0xff7a30), Mat::Plain);
            }
        }
        for s in 0..3 {
            let (x, y) = (b.x + 50.0 + s as f32 * 52.0, b.y + 292.0);
            if self.free(x, y, 24.0) && v.lod > 0 {
                let t = at(x, y, 2.0);
                for a in [-22.0, 22.0] {
                    m.b(&t, a, 0.0, 0.0, 2.0, 2.0, 20.0, c(0x6a4a30));
                }
                for a in 0..5 {
                    m.b(&t, 0.0, 0.0, 4.0 + a as f32 * 3.6, 44.0, 0.6, 0.6, c(0x4a8a8a));
                    m.b(&t, -17.0 + a as f32 * 8.6, 0.0, 3.0, 0.6, 0.6, 16.0, c(0x4a8a8a));
                }
            }
        }
        self.person_at(m, b.x + 88.0, b.y + 156.0, b.seed(), 0.3);
        self.person_at(m, b.x + 106.0, b.y + 160.0, b.seed() + 1, PI);
        self.person_at(m, b.x + 220.0, b.y + 292.0, b.seed() + 2, -1.0);
    }

    // ---------- Maple Court ----------

    /// Houses round a turning circle at the end of a little road.
    pub(crate) fn culdesac(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.floor(m, b.x, b.y, W, lawn(m), true);
        let (cx, cy) = (b.x + W / 2.0, b.y + 172.0);
        let tar = c(0x4a4e56);
        for k in 0..2 {
            m.cyl(&yaw(&at(cx, cy, 2.0), k as f32 * 0.314), 0.0, 0.0, 0.0, 58.0 + 5.0, 0.2 + k as f32 * 0.02, c(0xa8aaa6));
            m.cyl(&yaw(&at(cx, cy, 2.0), k as f32 * 0.314), 0.0, 0.0, 0.0, 58.0, 0.35 + k as f32 * 0.02, tar);
        }
        m.ground(cx - 20.0, cy + 40.0, 40.0, W - 212.0 + 0.0, 2.34, tar, false, 60.0);
        if self.free(cx, cy, 18.0) {
            m.cyl(&at(cx, cy, 2.0), 0.0, 0.0, 0.0, 19.0, 2.0, c(0xb8bab4));
            m.cyl(&at(cx, cy, 2.0), 0.0, 0.0, 0.0, 17.0, 2.6, lawn(m));
        }
        self.blossom(m, b, 40, cx, cy, 14.0, c(0xe08030));
        for (i, (x, y)) in [(54.0, 66.0), (166.0, 54.0), (278.0, 66.0), (50.0, 182.0), (284.0, 182.0), (56.0, 292.0), (278.0, 292.0)].into_iter().enumerate() {
            self.house(m, (b.bx, b.by, i as i32), b.x + x, b.y + y, 98.0);
        }
        for (j, (x, y)) in [(110.0, 26.0), (222.0, 26.0), (18.0, 124.0), (314.0, 124.0), (110.0, 262.0), (222.0, 262.0)].into_iter().enumerate() {
            self.blossom(m, b, 41 + j as i32, b.x + x, b.y + y, 11.0, pick(&[0x4a9a4c, 0xe08030, 0x6aa84a, 0xd8a030], b.h(j as u32)));
        }
        // kids playing in the circle
        if v.lod > 0 {
            for k in 0..3 {
                let a = v.t * 0.5 + k as f32 * 2.1;
                let (x, y) = (cx + a.cos() * 40.0, cy + a.sin() * 40.0);
                if self.free(x, y, 6.0) {
                    if k == 0 {
                        self.cyclist(m, x, y, a + FRAC_PI_2, b.seed(), 0.42);
                    } else {
                        mini(m, &v, &scl(&yaw(&at(x, y, 2.3), a + FRAC_PI_2), 0.42), b.seed() + k, (v.t * 11.0 + k as f32).sin(), 0.4);
                    }
                }
            }
            self.pickets(m, b);
        }
    }
    /// White picket fence along the front with a gap in the middle.
    fn pickets(&self, m: &mut M, b: &Bk) {
        for (x0, x1) in [(8.0, 132.0), (200.0, 324.0)] {
            if self.free(b.x + (x0 + x1) / 2.0, b.y + 322.0, 40.0) {
                fence(m, b.x + x0, b.y + 322.0, b.x + x1, b.y + 322.0, 8.0, c(0xf0ece2));
            }
        }
    }

    /// Two rows of houses with back gardens: pools, trampolines, sheds, washing.
    pub(crate) fn gardens(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.floor(m, b.x, b.y, W, lawn(m), true);
        for i in 0..6 {
            let (c3, row) = (i % 3, i / 3);
            let x = b.x + 56.0 + c3 as f32 * 110.0;
            self.house(m, (b.bx, b.by, i), x, b.y + if row == 0 { 58.0 } else { 270.0 }, 106.0);
            // back garden, between the rows
            let (gx, gy) = (x + (b.h(i as u32) - 0.5) * 16.0, b.y + if row == 0 { 144.0 } else { 194.0 });
            if !self.free(gx, gy, 24.0) {
                continue;
            }
            match (b.h(10 + i as u32) * 6.0) as i32 {
                0 | 1 => pool(m, &v, gx, gy, 44.0, 22.0),
                2 => {
                    let t = at(gx, gy, 2.0);
                    m.cyl(&t, 0.0, 0.0, 5.0, 16.0, 1.4, c(0x3a6ad0));
                    m.cyl(&t, 0.0, 0.0, 5.2, 13.0, 1.5, c(0x1c1e24));
                    for (px, py, _) in round(5, 15.0) {
                        m.b(&t, px, py, 0.0, 1.4, 1.4, 18.0, c(0x8a929c));
                    }
                    if v.lod > 0 {
                        let z = (v.t * 3.4).sin().abs() * 16.0;
                        mini(m, &v, &scl(&yaw(&mv(&t, 0.0, 0.0, 6.8 + z), v.t), 0.42), b.seed() + i, 0.2, 2.4);
                    }
                }
                3 => {
                    let t = at(gx, gy, 2.0);
                    m.b(&t, 0.0, 0.0, 0.0, 26.0, 20.0, 14.0, c(0x7a5a3c));
                    gab(m, &t, 0.0, 0.0, 14.0, 30.0, 24.0, 8.0, snowy(c(0x4a5a4a)), c(0x7a5a3c));
                }
                4 => {
                    let t = at(gx, gy, 2.0);
                    for s in [-22.0, 22.0] {
                        m.b(&t, s, 0.0, 0.0, 1.6, 1.6, 15.0, c(0xd0d4d8));
                    }
                    if v.lod > 0 {
                        laundry(m, &v, &t, (-22.0, 0.0, 14.0), (22.0, 0.0, 14.0), b.seed() + i);
                    }
                }
                _ => {
                    // vegetable patch
                    let t = at(gx, gy, 2.0);
                    for j in 0..3 {
                        m.b(&t, 0.0, j as f32 * 9.0 - 9.0, 0.0, 46.0, 6.0, 1.6, c(0x5a4028));
                        for k in 0..if v.lod > 0 { 6 } else { 0 } {
                            m.b(&t, -19.0 + k as f32 * 7.6, j as f32 * 9.0 - 9.0, 1.6, 4.0, 4.0, 3.0, [c(0x5aa84a), c(0xe07a2a), c(0x7ac05a)][j]);
                        }
                    }
                }
            }
        }
        for k in 0..2 {
            let x = b.x + 111.0 + k as f32 * 110.0;
            if self.free(x, b.y + 170.0, 30.0) {
                hedge(m, x - 3.0, b.y + 108.0, x + 3.0, b.y + 232.0, 9.0);
            }
        }
        if self.free(b.x + 60.0, b.y + 170.0, 20.0) {
            hedge(m, b.x + 8.0, b.y + 167.0, b.x + 108.0, b.y + 172.0, 8.0);
        }
        if self.free(b.x + 280.0, b.y + 170.0, 20.0) {
            hedge(m, b.x + 224.0, b.y + 167.0, b.x + 324.0, b.y + 172.0, 8.0);
        }
        self.tre(m, b, 40, b.x + 111.0, b.y + 26.0, 11.0);
        self.tre(m, b, 41, b.x + 222.0, b.y + 26.0, 11.0);
        self.pickets(m, b);
    }

    /// Village school with a yard, a yellow bus and a flag.
    pub(crate) fn school(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.floor(m, b.x, b.y, W, lawn(m), true);
        m.ground(b.x + 20.0, b.y + 160.0, 190.0, 120.0, 2.3, c(0x5a6068), false, 60.0);
        if let Some(t) = self.seat(m, b, 100, b.x + 160.0, b.y + 82.0, 280.0, 118.0, 64.0) {
            let wall = c(0xe0a868);
            m.b(&t, 0.0, -12.0, 0.0, 276.0, 80.0, 28.0, wall);
            gab(m, &t, 0.0, -12.0, 28.0, 284.0, 88.0, 16.0, snowy(c(0xa03c30)), wall);
            if let Some(wl) = Wall::facing(m, &v, &t, 270.0, 28.0) {
                panes(m, &v, &wl, 5.0, 25.0, 20.0, 20.0, b.seed(), Sty::Punch, c(0xffe8b0));
            }
            m.b(&t, 0.0, 10.0, 0.0, 54.0, 60.0, 36.0, lighten(wall, 0.1));
            gab(m, &yaw(&mv(&t, 0.0, 10.0, 36.0), FRAC_PI_2), 0.0, 0.0, 0.0, 66.0, 60.0, 16.0, snowy(c(0xa03c30)), lighten(wall, 0.1));
            m.b(&t, 0.0, 6.0, 48.0, 14.0, 14.0, 14.0, c(0xf0e8d8));
            m.cone(&t, 0.0, 6.0, 62.0, 11.0, 0.6, 11.0, c(0xa03c30), Mat::Plain);
            if let Some(wl) = Wall::facing(m, &v, &t, 54.0, 40.0) {
                wl.q(m, 0.0, 0.0, 16.0, 18.0, 0.6, c(0x3a5a8a), false);
                wl.text(m, &v, "SCHOOL", 0.0, 23.0, 1.9, 0.6, c(0x3a4a6a), false);
            }
        }
        // hopscotch and a map painted on the yard
        if v.lod > 0 {
            for j in 0..7 {
                m.b(&at(b.x + 50.0 + j as f32 * 11.0, b.y + 256.0 + (j % 2) as f32 * 5.0, 2.0), 0.0, 0.0, 0.0, 9.6, 9.6, 0.5, party(j));
            }
            for k in 0..6 {
                let a = v.t * (0.5 + k as f32 * 0.05) + k as f32;
                let (x, y) = (b.x + 116.0 + a.cos() * (30.0 + k as f32 * 8.0), b.y + 212.0 + (a * 1.4).sin() * 28.0);
                if self.free(x, y, 5.0) {
                    mini(m, &v, &scl(&yaw(&at(x, y, 2.3), a + FRAC_PI_2), 0.42), b.seed() + k * 5, (v.t * 11.0 + k as f32).sin(), 0.8);
                }
            }
        }
        if self.free(b.x + 256.0, b.y + 292.0, 40.0) {
            bus(m, &at(b.x + 256.0, b.y + 294.0, 2.0), c(0xf0b020), c(0x2a2c30));
        }
        if self.free(b.x + 230.0, b.y + 176.0, 10.0) {
            flag(m, &at(b.x + 232.0, b.y + 176.0, 2.0), 0.0, 0.0, 0.0, 44.0, c(0x3a7ad0), v.t);
        }
        for (j, (x, y)) in [(296.0, 176.0), (300.0, 230.0), (18.0, 180.0), (18.0, 300.0), (120.0, 308.0)].into_iter().enumerate() {
            self.tre(m, b, 40 + j as i32, b.x + x, b.y + y, 12.0);
        }
    }

    // ---------- Silver Heights ----------

    pub(crate) fn mansion(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.floor(m, b.x, b.y, W, lawn(m), true);
        let cx = b.x + W / 2.0;
        // oval drive
        let gravel = frost(c(0xa89a7c), 0.5);
        for k in 0..2 {
            m.cyl(&yaw(&at(cx, b.y + 226.0, 2.0), k as f32 * 0.314), 0.0, 0.0, 0.0, 66.0, 0.3 + k as f32 * 0.02, gravel);
            m.cyl(&yaw(&at(cx, b.y + 226.0, 2.0), k as f32 * 0.314), 0.0, 0.0, 0.0, 42.0, 0.45 + k as f32 * 0.02, lawn(m));
        }
        m.ground(cx - 13.0, b.y + 288.0, 26.0, 38.0, 2.3, gravel, false, 60.0);
        if self.free(cx, b.y + 226.0, 30.0) {
            fountain(m, &v, cx, b.y + 226.0, 0.75);
        }
        if let Some(t) = self.seat(m, b, 100, cx, b.y + 86.0, 240.0, 112.0, 82.0) {
            let wall = c(0xf0e6d4);
            let slate = snowy(c(0x52627a));
            for s in [-1.0, 1.0] {
                m.b(&t, s * 88.0, 0.0, 0.0, 60.0, 104.0, 36.0, wall);
                m.cone(&yaw(&mv(&t, s * 88.0, 0.0, 36.0), 0.314), 0.0, 0.0, 0.0, 52.0, 6.0, 22.0, slate, Mat::Plain);
            }
            m.b(&t, 0.0, -6.0, 0.0, 120.0, 84.0, 42.0, lighten(wall, 0.05));
            gab(m, &t, 0.0, -6.0, 42.0, 126.0, 92.0, 22.0, slate, wall);
            windows(m, &v, &mv(&t, 0.0, -6.0, 0.0), 120.0, 84.0, 3.0, 40.0, 18.0, 15.0, b.seed(), Sty::Punch, c(0xffe2a4));
            for s in [-1.0, 1.0] {
                windows(m, &v, &mv(&t, s * 88.0, 0.0, 0.0), 60.0, 104.0, 3.0, 34.0, 16.0, 15.0, b.seed() + 3, Sty::Punch, c(0xffe2a4));
            }
            for j in 0..4 {
                m.cyl(&t, -21.0 + j as f32 * 14.0, 46.0, 0.0, 3.0, 34.0, WHITE);
            }
            m.b(&t, 0.0, 42.0, 34.0, 54.0, 16.0, 4.0, WHITE);
            gab(m, &yaw(&mv(&t, 0.0, 42.0, 38.0), FRAC_PI_2), 0.0, 0.0, 0.0, 16.0, 56.0, 11.0, WHITE, wall);
            m.e(&t, 0.0, 36.8, 0.0, 15.0, 0.8, 22.0, c(0xffdc98));
        }
        for s in [-1.0, 1.0] {
            // clipped hedges, statues and gate posts
            for j in 0..3 {
                let (x, y) = (cx + s * (96.0 + j as f32 * 22.0), b.y + 196.0 + j as f32 * 34.0);
                if self.free(x, y, 9.0) {
                    let t = at(x, y, 2.0);
                    m.cone(&t, 0.0, 0.0, 0.0, 9.0, 1.0, 24.0, snowy(c(0x2f6e3a)), Mat::Plain);
                }
            }
            if self.free(cx + s * 76.0, b.y + 288.0, 12.0) {
                statue(m, &v, cx + s * 76.0, b.y + 286.0, 0.7, c(0xe8e4da));
            }
            if self.free(cx + s * 96.0, b.y + 318.0, 40.0) {
                hedge(m, cx + s * 20.0, b.y + 314.0, cx + s * 156.0, b.y + 322.0, 11.0);
                m.b(&at(cx + s * 17.0, b.y + 318.0, 2.0), 0.0, 0.0, 0.0, 7.0, 7.0, 18.0, c(0xe8e0d0));
                m.e(&at(cx + s * 17.0, b.y + 318.0, 2.0), 0.0, 0.0, 18.0, 5.0, 5.0, 5.0, c(0xffe2a4));
            }
            if self.free(cx + s * 162.0, b.y + 170.0, 10.0) {
                hedge(m, cx + s * 158.0, b.y + 10.0, cx + s * 164.0, b.y + 312.0, 11.0);
            }
        }
        if self.free(cx - 52.0, b.y + 210.0, 18.0) {
            car_t(m, &yaw(&at(cx - 54.0, b.y + 214.0, 2.3), -1.3), c(0xe03a30));
            car_t(m, &yaw(&at(cx + 54.0, b.y + 218.0, 2.3), 1.4), c(0x24262c));
        }
        self.tre(m, b, 40, b.x + 30.0, b.y + 292.0, 13.0);
        self.tre(m, b, 41, b.x + 302.0, b.y + 292.0, 13.0);
        self.person_at(m, cx + 30.0, b.y + 172.0, b.seed(), 1.6);
    }

    /// Two modern villas with long pools.
    pub(crate) fn modern(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.floor(m, b.x, b.y, W, lawn(m), true);
        let f = b.h(1) < 0.5;
        for i in 0..2 {
            let side = if (i == 0) == f { 0.0 } else { 1.0 };
            let x = b.x + 90.0 + i as f32 * 158.0;
            let y = b.y + 66.0 + side * 24.0;
            self.villa(m, b, 100 + i, x, y, 126.0, 96.0);
            m.ground(x - 60.0, y + 54.0, 120.0, 84.0, 2.3, c(0xd4c8b0), true, 60.0);
            if self.free(x, y + 92.0, 40.0) {
                pool(m, &v, x - 8.0, y + 92.0, 84.0, 34.0);
                if v.lod > 0 {
                    for j in 0..3 {
                        let t = at(x - 36.0 + j as f32 * 26.0, y + 126.0, 2.0);
                        m.b(&t, 0.0, 0.0, 0.0, 8.0, 15.0, 2.4, c(0xf4f0e6));
                        m.b(&roll(&mv(&t, 0.0, -7.0, 2.4), -0.5), 0.0, 0.0, 0.0, 8.0, 1.4, 7.0, party(j + i));
                    }
                    parasol(m, &v, x + 48.0, y + 118.0, party(i * 2 + b.bx));
                    self.sitter(m, x - 10.0, y + 127.0, b.seed() + i, FRAC_PI_2);
                    // someone doing lengths
                    let p = (v.t * 0.35 + i as f32).sin();
                    m.b(&at(x - 8.0 + p * 34.0, y + 90.0, 3.4), 0.0, 0.0, 0.0, 9.0, 4.0, 1.6, c(0xe0a880));
                }
            }
            // drive and garage at the front
            m.ground(x + 22.0, b.y + 256.0, 34.0, 66.0, 2.3, c(0x8a8c8e), false, 60.0);
            if self.free(x + 39.0, b.y + 286.0, 20.0) && b.h(20 + i as u32) < 0.8 {
                car_t(m, &yaw(&at(x + 39.0, b.y + 286.0, 2.4), FRAC_PI_2), pick(&[0x24262c, 0xe03a30, 0xf0f0ec, 0x3a70c0], b.h(30 + i as u32)));
            }
            self.garden_front(m, b, 50 + i * 4, x - 26.0, b.y + 290.0);
        }
        if self.free(b.x + W / 2.0 + 2.0, b.y + 160.0, 10.0) {
            hedge(m, b.x + 166.0, b.y + 12.0, b.x + 172.0, b.y + 318.0, 12.0);
        }
        hedge(m, b.x + 8.0, b.y + 10.0, b.x + W - 8.0, b.y + 15.0, 12.0);
    }
    /// A few shaped shrubs and a tree.
    fn garden_front(&mut self, m: &mut M, b: &Bk, i: i32, x: f32, y: f32) {
        self.tre(m, b, i, x - 22.0, y, 11.0);
        for j in 0..3 {
            let px = x + j as f32 * 13.0;
            if self.free(px, y + 14.0, 6.0) {
                m.ball(&at(px, y + 14.0, 2.0), 0.0, 0.0, 4.0, 5.4, snowy(c(0x3a7a40)), Mat::Plain);
            }
        }
    }

    pub(crate) fn tennis(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.floor(m, b.x, b.y, W, lawn(m), true);
        let ln = Color::new(1.0, 1.0, 1.0, 0.85 - m.night * 0.4);
        for i in 0..2 {
            let (x, y) = (b.x + 86.0 + i as f32 * 160.0, b.y + 214.0);
            let col = [c(0xb85a38), c(0x3a78a4)][((i + b.bx) % 2) as usize];
            m.ground(x - 66.0, y - 96.0, 132.0, 192.0, 2.25, darken(col, 0.2), false, 60.0);
            m.ground(x - 44.0, y - 76.0, 88.0, 152.0, 2.4, col, false, 60.0);
            m.frame(x - 44.0, y - 76.0, 88.0, 152.0, 1.6, 2.7, ln);
            for s in [-1.0, 1.0] {
                m.line((x + s * 34.0, y - 76.0), (x + s * 34.0, y + 76.0), 1.2, 2.7, ln);
                m.line((x - 34.0, y + s * 38.0), (x + 34.0, y + s * 38.0), 1.2, 2.7, ln);
            }
            m.line((x, y - 38.0), (x, y + 38.0), 1.2, 2.7, ln);
            if self.free(x, y, 40.0) {
                let t = at(x, y, 2.0);
                m.b(&t, 0.0, 0.0, 1.0, 100.0, 0.8, 8.0, Color::new(0.1, 0.12, 0.12, 0.6));
                m.b(&t, 0.0, 0.0, 9.0, 100.0, 1.2, 1.4, WHITE);
                for s in [-1.0, 1.0] {
                    m.b(&t, s * 50.0, 0.0, 0.0, 2.0, 2.0, 11.0, c(0x3a4048));
                }
                if v.lod > 0 {
                    // a rally: ball back and forth, players shuffle under it
                    let p = (v.t * 0.6 + i as f32 * 0.4).fract();
                    let u = if p < 0.5 { p * 2.0 } else { 2.0 - p * 2.0 };
                    let bx = (v.t * 0.9 + i as f32).sin() * 24.0;
                    m.ball(&t, bx, -62.0 + u * 124.0, 12.0 + (u * PI).sin() * 16.0, 2.2, c(0xd8f040), Mat::Plain);
                    for s in [-1.0, 1.0] {
                        let q = scl(&yaw(&mv(&t, bx * 0.8, s * 68.0, 0.4), -s * FRAC_PI_2), 0.56);
                        let hit = if (u > 0.85) == (s > 0.0) { 1.8 } else { 0.7 };
                        doll(m, &v, &q, c(0xf4f4f0), c(0xf4f4f0), c(SKINS[(i * 2 + if s > 0.0 { 1 } else { 0 }) as usize % 4]), c(0x3a2418), (v.t * 8.0).sin() * 0.5, hit);
                    }
                }
            }
        }
        // club house with a terrace
        if let Some(t) = self.seat(m, b, 100, b.x + W / 2.0, b.y + 58.0, 190.0, 72.0, 44.0) {
            let wall = c(0xf0ece0);
            m.b(&t, 0.0, 0.0, 0.0, 186.0, 68.0, 24.0, wall);
            if let Some(wl) = Wall::new(m, &v, &t, 0, 186.0, 68.0) {
                panes(m, &v, &wl, 2.0, 20.0, 18.0, 20.0, b.seed(), Sty::Glass, c(0xffe2a4));
            }
            gab(m, &t, 0.0, 0.0, 24.0, 194.0, 78.0, 17.0, snowy(c(0x3a6a50)), wall);
            m.b(&t, 0.0, 6.0, 30.0, 14.0, 60.0, 16.0, wall);
        }
        for j in 0..3 {
            let x = b.x + 90.0 + j as f32 * 76.0;
            if self.free(x, b.y + 106.0, 12.0) {
                parasol(m, &v, x, b.y + 104.0, c(0x3a8a5a));
            }
        }
        for (j, (x, y)) in [(24.0, 30.0), (306.0, 30.0), (24.0, 96.0), (306.0, 96.0)].into_iter().enumerate() {
            self.tre(m, b, 40 + j as i32, b.x + x, b.y + y, 12.0);
        }
    }

    pub(crate) fn golf(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.floor(m, b.x, b.y, W, lawn(m), true);
        let blob = |m: &mut M, x: f32, y: f32, r: f32, h: f32, col: Color| {
            for (a, e, k) in [(0.0, 0.0, 1.0), (0.6, 0.35, 0.75), (-0.55, 0.3, 0.7)] {
                m.cyl(&at(b.x + x + a * r, b.y + y + e * r, 2.0), 0.0, 0.0, 0.0, r * k, h + k * 0.06, col);
            }
        };
        let green = if biome() == 2 { c(0xe8f0f6) } else { c(0x6cc25e) };
        for (j, (x, y)) in [(78.0, 250.0), (120.0, 200.0), (170.0, 160.0), (220.0, 120.0)].into_iter().enumerate() {
            m.cyl(&at(b.x + x, b.y + y, 2.0), 0.0, 0.0, 0.0, 34.0, 0.12 + j as f32 * 0.02, if biome() == 2 { c(0xd8e4ee) } else { c(0x4f9a4c) });
        }
        blob(m, 246.0, 82.0, 38.0, 0.3, green);
        blob(m, 180.0, 58.0, 16.0, 0.3, c(0xe8d8a4));
        blob(m, 292.0, 156.0, 17.0, 0.3, c(0xe8d8a4));
        blob(m, 90.0, 118.0, 30.0, 0.3, c(0x8a9a8a));
        let (col, _) = pool_col(m);
        blob(m, 90.0, 118.0, 26.0, 0.6, col);
        if self.free(b.x + 252.0, b.y + 84.0, 10.0) {
            let t = at(b.x + 252.0, b.y + 84.0, 2.4);
            m.b(&t, 0.0, 0.0, 0.0, 4.0, 4.0, 0.3, c(0x101410));
            m.b(&t, 0.0, 0.0, 0.0, 1.2, 1.2, 30.0, WHITE);
            m.b(&t, 5.0, (v.t * 3.0).sin() * 0.6, 21.0, 10.0, 0.8, 8.0, c(0xe03a30));
        }
        self.villa(m, b, 100, b.x + 268.0, b.y + 256.0, 104.0, 84.0);
        if v.lod > 0 {
            // golfer teeing off
            let p = (v.t * 0.22).fract();
            let (x, y) = (b.x + 70.0, b.y + 270.0);
            if self.free(x, y, 8.0) {
                m.b(&at(x + 8.0, y, 2.0), 0.0, 0.0, 0.0, 20.0, 16.0, 0.8, c(0x3f8a44));
                mini(m, &v, &scl(&yaw(&at(x, y, 2.6), -0.7), 0.56), b.seed(), 0.0, if p < 0.1 { 2.6 - p * 20.0 } else { 0.6 });
                if p > 0.1 && p < 0.6 {
                    let u = (p - 0.1) / 0.5;
                    m.ball(&at(x + 10.0 + u * 170.0, y - u * 176.0, 2.0), 0.0, 0.0, 2.0 + (u * PI).sin() * 80.0, 2.0, WHITE, Mat::Plain);
                }
            }
            if self.free(b.x + 116.0, b.y + 286.0, 16.0) {
                let t = yaw(&at(b.x + 116.0, b.y + 288.0, 2.0), 0.4);
                m.b(&t, 0.0, 0.0, 2.0, 24.0, 13.0, 6.0, c(0xf0f0ea));
                m.b(&t, 0.0, 0.0, 20.0, 24.0, 14.0, 1.6, c(0x3a8a5a));
                for (a, e) in [(-9.0, -5.0), (9.0, -5.0), (-9.0, 5.0), (9.0, 5.0)] {
                    m.b(&t, a, e, 0.0, 5.0, 3.0, 5.0, c(0x1c1e22));
                    m.b(&t, a, e, 8.0, 1.2, 1.2, 12.0, c(0x8a929c));
                }
            }
        }
        for (j, (x, y)) in [(24.0, 28.0), (60.0, 44.0), (120.0, 24.0), (26.0, 180.0), (150.0, 246.0), (164.0, 296.0), (24.0, 306.0), (306.0, 30.0), (190.0, 214.0), (200.0, 306.0)].into_iter().enumerate() {
            self.tre(m, b, 40 + j as i32, b.x + x, b.y + y, 11.0 + (j % 3) as f32 * 2.0);
        }
    }

    /// A hedge maze with a gazebo in the middle and a villa behind it.
    pub(crate) fn maze(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.floor(m, b.x, b.y, W, lawn(m), true);
        self.villa(m, b, 100, b.x + W / 2.0, b.y + 54.0, 180.0, 82.0);
        let (cx, cy) = (b.x + W / 2.0, b.y + 214.0);
        m.ground(cx - 134.0, cy - 104.0, 268.0, 208.0, 2.3, c(0xd0c4a0), true, 60.0);
        for k in 0..4 {
            let (w, d) = (130.0 - k as f32 * 27.0, 100.0 - k as f32 * 21.0);
            for s in 0..4 {
                let gap = (hsh(b.seed() + k, s, 3) - 0.5) * 0.9;
                let open = (k + s) % 2 == 0 || k == 0 && s == 0;
                let (a, e, len) = match s {
                    0 => ((-w, d), (w, d), w),
                    1 => ((-w, -d), (w, -d), w),
                    2 => ((-w, -d), (-w, d), d),
                    _ => ((w, -d), (w, d), d),
                };
                let g = 11.0 / len;
                let at_k = |u: f32| (cx + a.0 + (e.0 - a.0) * (u * 0.5 + 0.5), cy + a.1 + (e.1 - a.1) * (u * 0.5 + 0.5));
                let runs: Vec<(f32, f32)> = if open { vec![(-1.0, gap - g), (gap + g, 1.0)] } else { vec![(-1.0, 1.0)] };
                for (u0, u1) in runs {
                    let (p, q) = (at_k(u0), at_k(u1));
                    if self.free((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0, 12.0) {
                        let h = 3.0;
                        if s < 2 { hedge(m, p.0 - h, p.1 - h, q.0 + h, q.1 + h, 13.0) } else { hedge(m, p.0 - h, p.1 + h + 0.1, q.0 + h, q.1 - h - 0.1, 12.6) }
                    }
                }
            }
        }
        if self.free(cx, cy, 20.0) {
            let t = at(cx, cy, 2.0);
            m.cyl(&t, 0.0, 0.0, 0.0, 17.0, 2.0, c(0xe8e4da));
            for (x, y, _) in round(6, 13.0) {
                m.b(&t, x, y, 2.0, 2.0, 2.0, 18.0, c(0xf4f0e8));
            }
            m.cone(&t, 0.0, 0.0, 20.0, 18.0, 1.0, 10.0, snowy(c(0x5a9a88)), Mat::Plain);
        }
        if v.lod > 0 {
            let p = v.t * 0.15;
            self.person_at(m, cx + (p.sin()) * 90.0, cy + 90.0, b.seed(), if p.cos() > 0.0 { 0.0 } else { PI });
        }
        for (j, x) in [20.0, 312.0].into_iter().enumerate() {
            self.tre(m, b, 40 + j as i32, b.x + x, b.y + 30.0, 13.0);
            self.tre(m, b, 42 + j as i32, b.x + x, b.y + 84.0, 12.0);
        }
    }

    // ---------- The Brickyards ----------

    /// Back-to-back flats with washing strung over the alley.
    pub(crate) fn alley(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.floor(m, b.x, b.y, W, c(0x54483f), true);
        let n = 5;
        for r in 0..2 {
            for i in 0..n {
                let w = (W - 24.0) / n as f32;
                self.walkup(m, b, 100 + r * 10 + i, b.x + 12.0 + (i as f32 + 0.5) * w, b.y + if r == 0 { 62.0 } else { 250.0 }, w - 0.6, 92.0);
            }
        }
        if v.lod > 0 {
            let t = at(b.x, b.y, 2.0);
            for i in 0..4 {
                let x = 44.0 + i as f32 * 78.0;
                if self.free(b.x + x, b.y + 156.0, 26.0) {
                    laundry(m, &v, &t, (x, 110.0, 36.0 + (i % 2) as f32 * 8.0), (x + 22.0, 202.0, 32.0), b.seed() + i);
                }
                if self.free(b.x + x + 30.0, b.y + 130.0, 14.0) {
                    if i % 2 == 0 {
                        dumpster(m, &at(b.x + x + 30.0, b.y + 126.0, 2.0));
                    } else {
                        for j in 0..3 {
                            m.b(&at(b.x + x + 22.0 + j as f32 * 8.0, b.y + 124.0, 2.0), 0.0, 0.0, 0.0, 7.0, 7.0, 6.0 + (j % 2) as f32 * 3.0, c(0x22252a));
                        }
                    }
                }
            }
            self.mural(m, b, b.x + 166.0, b.y + 176.0, 0);
            // kids with a ball against the wall
            for k in 0..3 {
                let p = v.t * 0.7 + k as f32 * 2.0;
                let (x, y) = (b.x + 130.0 + k as f32 * 36.0 + p.sin() * 12.0, b.y + 150.0 + p.cos() * 8.0);
                if self.free(x, y, 6.0) {
                    mini(m, &v, &scl(&yaw(&at(x, y, 2.0), p), 0.42), b.seed() + k, (v.t * 9.0 + k as f32).sin() * 0.8, 0.6);
                }
            }
        }
    }
    /// A free-standing painted wall.
    pub(crate) fn mural(&self, m: &mut M, b: &Bk, x: f32, y: f32, k: i32) {
        if !self.free(x, y, 34.0) {
            return;
        }
        let v = self.cx();
        let t = at(x, y, 2.0);
        m.b(&t, 0.0, 0.0, 0.0, 76.0, 5.0, 26.0, c(0xb08a70));
        let Some(wl) = Wall::new(m, &v, &t, 0, 76.0, 5.0) else { return };
        let r = |i: i32| hsh(b.seed() + k, i, 88);
        wl.q(m, 0.0, 1.0, 74.0, 24.0, 0.3, pick(&[0x2a4a8a, 0xe08a4a, 0x2a7a6a, 0x7a3a8a], r(1)), false);
        for j in 0..9 {
            let h = 4.0 + r(10 + j) * 12.0;
            wl.q(m, -32.0 + j as f32 * 8.0, 1.0, 7.0, h, 0.5, party(j + b.bx), false);
        }
        wl.q(m, 20.0, 15.0, 8.0, 8.0, 0.6, c(0xffe060), false);
        wl.text(m, &v, one(&["DREAM", "PEACE", "HOME", "RISE UP", "BLOCK"], r(2)), -8.0, 11.0, 2.0, 0.8, c(0xf8f4e8), false);
    }

    /// Community garden: raised beds, a shed, bees, neighbours.
    pub(crate) fn allotment(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.floor(m, b.x, b.y, W, c(0x6a5a40), true);
        for i in 0..3 {
            self.walkup(m, b, 100 + i, b.x + 50.0 + i as f32 * 80.0, b.y + 54.0, 78.0, 84.0);
        }
        for j in 0..12 {
            let (x, y) = (b.x + 40.0 + (j % 4) as f32 * 62.0, b.y + 140.0 + (j / 4) as f32 * 62.0);
            if !self.free(x, y, 24.0) {
                continue;
            }
            let t = at(x, y, 2.0);
            m.b(&t, 0.0, 0.0, 0.0, 48.0, 32.0, 5.0, c(0x8a6040));
            m.b(&t, 0.0, 0.0, 5.0, 44.0, 28.0, 0.5, c(0x4a3424));
            let g = (hsh(b.seed(), j, 4) * 5.0) as i32;
            for k in 0..if v.lod > 0 { 8 } else { 2 } {
                let (px, py) = if v.lod > 0 { (-16.0 + (k % 4) as f32 * 10.6, -7.0 + (k / 4) as f32 * 14.0) } else { (0.0, -7.0 + k as f32 * 14.0) };
                let w = if v.lod > 0 { 6.0 } else { 38.0 };
                match g {
                    0 => m.b(&t, px, py, 5.0, w, 6.0, 4.0, c(0x5ab04a)),
                    1 => {
                        m.b(&t, px, py, 5.0, w * 0.6, 3.0, 12.0, c(0x4a8a3a));
                        m.b(&t, px, py + 1.6, 9.0, w * 0.5, 2.0, 4.0, c(0xe04030));
                    }
                    2 => {
                        m.b(&t, px, py, 5.0, 1.4, 1.4, 12.0, c(0x4a8a3a));
                        m.b(&t, px, py + 0.6, 16.0, w, 2.0, 6.0, c(0xffd040));
                    }
                    3 => m.b(&t, px, py, 5.0, w, 7.0, 5.0, c(0xe08030)),
                    _ => m.b(&t, px, py, 5.0, w, 6.0, 5.0, party(j + k)),
                }
            }
        }
        if self.free(b.x + 290.0, b.y + 60.0, 24.0) {
            let t = at(b.x + 290.0, b.y + 62.0, 2.0);
            m.b(&t, 0.0, 0.0, 0.0, 44.0, 40.0, 20.0, c(0x4a7a8a));
            gab(m, &t, 0.0, 0.0, 20.0, 50.0, 46.0, 10.0, snowy(c(0x8a4a3a)), c(0x4a7a8a));
            m.b(&t, 0.0, 20.6, 0.0, 12.0, 1.0, 16.0, c(0xf0e8d8));
        }
        self.mural(m, b, b.x + 284.0, b.y + 112.0, 1);
        for j in 0..3u32 {
            self.person_at(m, b.x + 70.0 + j as f32 * 64.0, b.y + 171.0 + b.h(j) * 60.0, b.seed() + j as i32, b.h(j + 5) * TAU);
        }
        for j in 0..3 {
            self.tre(m, b, 40 + j, b.x + 300.0, b.y + 170.0 + j as f32 * 56.0, 11.0);
        }
        if v.lod > 0 {
            fence(m, b.x + 8.0, b.y + 322.0, b.x + W - 8.0, b.y + 322.0, 12.0, c(0x8a929a));
        }
    }

    /// Street ball: an asphalt court between flats, with murals and people watching.
    pub(crate) fn hoops(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.floor(m, b.x, b.y, W, c(0x50463f), true);
        for i in 0..4 {
            self.walkup(m, b, 100 + i, b.x + 50.0 + i as f32 * 78.0, b.y + 50.0, 77.0, 78.0);
        }
        let (cx, cy, w, d) = (b.x + W / 2.0, b.y + 212.0, 210.0, 122.0);
        let col = pick(&[0xc86a3a, 0x7a4a9a, 0x2a8a8a], b.h(1));
        m.ground(cx - w / 2.0 - 8.0, cy - d / 2.0 - 8.0, w + 16.0, d + 16.0, 2.25, darken(col, 0.45), false, 60.0);
        m.ground(cx - w / 2.0, cy - d / 2.0, w, d, 2.4, col, false, 60.0);
        let ln = Color::new(1.0, 1.0, 1.0, 0.8 - m.night * 0.35);
        m.frame(cx - w / 2.0, cy - d / 2.0, w, d, 2.0, 2.7, ln);
        m.line((cx, cy - d / 2.0), (cx, cy + d / 2.0), 2.0, 2.7, ln);
        m.ring(cx, cy, 17.0, 2.0, 2.7, ln);
        for s in [-1.0, 1.0] {
            let px = cx + s * (w / 2.0 - 4.0);
            m.arc(px, cy, 40.0, 2.0, 2.7, ln, if s > 0.0 { FRAC_PI_2 } else { -FRAC_PI_2 }, 0.5, false);
            if self.free(px, cy, 12.0) {
                let t = at(px, cy, 2.0);
                m.b(&t, s * 8.0, 0.0, 0.0, 4.0, 4.0, 36.0, c(0x3a424c));
                m.b(&t, s * 2.0, 0.0, 33.0, 12.0, 2.4, 2.4, c(0x3a424c));
                m.b(&t, -s * 4.0, 0.0, 28.0, 1.8, 25.0, 17.0, c(0xf0f2f4));
                m.b(&t, -s * 10.0, 0.0, 30.0, 9.0, 9.0, 1.2, c(0xff7a30));
            }
        }
        if v.lod > 0 {
            for k in 0..6 {
                let a = v.t * 0.4 + k as f32 * 1.05;
                let (px, py) = (cx + a.cos() * 58.0 + (v.t + k as f32).sin() * 12.0, cy + (a * 1.3).sin() * 38.0);
                if self.free(px, py, 6.0) {
                    let t = scl(&yaw(&at(px, py, 2.4), a + 1.6), 0.58);
                    doll(m, &v, &t, if k % 2 == 0 { c(0xf0ece2) } else { c(0xd03a34) }, c(0x2a2c32), c(SKINS[k as usize % 4]), c(0x15151a), (v.t * 7.0 + k as f32).sin() * 0.7, 0.6);
                    if k == 0 {
                        m.ball(&t, 10.0, 6.0, 4.0 + (v.t * 7.0).sin().abs() * 16.0, 4.4, c(0xe07828), Mat::Plain);
                    }
                }
            }
            for j in 0..5 {
                self.sitter(m, b.x + 70.0 + j as f32 * 48.0, b.y + 294.0, b.seed() + j, -FRAC_PI_2);
            }
        }
        if self.free(cx, b.y + 296.0, 60.0) {
            m.b(&at(cx, b.y + 298.0, 2.0), 0.0, 0.0, 0.0, 230.0, 8.0, 4.0, c(0x9a6c40));
        }
        self.mural(m, b, b.x + 60.0, b.y + 118.0, 2);
        self.mural(m, b, b.x + 270.0, b.y + 118.0, 5);
        self.lamp_lot(m, b.x + 20.0, b.y + 150.0);
        self.lamp_lot(m, b.x + 318.0, b.y + 290.0);
    }

    /// A bike with somebody on it.
    pub(crate) fn cyclist(&self, m: &mut M, x: f32, y: f32, a: f32, seed: i32, k: f32) {
        let v = self.cx();
        let t = scl(&yaw(&at(x, y, 2.2), a), k);
        bike(m, &t, party(seed));
        let ped = (v.t * 6.0 + seed as f32).sin();
        mini(m, &v, &mv(&t, -4.0, 0.0, 5.0), seed, ped * 0.7, 1.1);
    }
}

/// How far up the skyline reaches here: 1 in the very middle of downtown, 0 at its edge.
pub fn sky_line(bx: i32, by: i32) -> f32 {
    let d = (bx as f32 + 0.5 - 16.8).hypot(by as f32 + 0.5 - 15.8);
    (1.0 - d / 5.2).clamp(0.0, 1.0)
}

pub fn palm(m: &mut M, x: f32, y: f32, r: f32, seed: f32) {
    if biome() == 2 {
        tree(m, x, y, r, seed);
        return;
    }
    let t = yaw(&at(x, y, 2.0), seed);
    for k in 0..4 {
        m.b(&t, k as f32 * r * 0.10, 0.0, k as f32 * r * 0.8, r * 0.36, r * 0.36, r * 0.82, if k % 2 == 0 { c(0x8a6a3a) } else { c(0x7a5a30) });
    }
    for j in 0..6 {
        let f = yaw(&mv(&t, r * 0.4, 0.0, r * 3.2), j as f32 * TAU / 6.0);
        m.bar(&f, (0.0, 0.0, 0.0), (r, 0.0, r * 0.25), r * 0.26, c(0x3fa048), Mat::Plain);
        m.bar(&f, (r, 0.0, r * 0.25), (r * 1.7, 0.0, -r * 0.4), r * 0.22, c(0x2f8a3a), Mat::Plain);
    }
}

pub fn bike(m: &mut M, t: &T, col: Color) {
    for x in [-8.0, 8.0] {
        let q = roll(&mv(t, x, 0.0, 5.0), FRAC_PI_2);
        m.cyl(&q, 0.0, 0.0, -0.6, 5.0, 1.2, c(0x1a1c20));
    }
    m.bar(t, (-8.0, 0.0, 5.0), (5.0, 0.0, 12.0), 1.6, col, Mat::Plain);
    m.bar(t, (8.0, 0.0, 5.0), (5.0, 0.0, 14.0), 1.6, col, Mat::Plain);
    m.b(t, 5.0, 0.0, 14.0, 1.6, 9.0, 1.4, c(0x2a2e34));
    m.b(t, -4.0, 0.0, 10.0, 6.0, 3.0, 1.6, c(0x2a2e34));
}

pub fn dog(m: &mut M, t: &T, col: Color, time: f32) {
    for (x, y, s) in [(-3.4, -1.6, 1.0), (-3.4, 1.6, -1.0), (3.4, -1.6, -1.0), (3.4, 1.6, 1.0)] {
        m.b(&pitch(&mv(t, x, y, 3.6), (time * 10.0).sin() * 0.5 * s), 0.0, 0.0, -3.6, 1.6, 1.6, 3.6, darken(col, 0.15));
    }
    m.b(t, 0.0, 0.0, 3.4, 9.4, 4.4, 4.2, col);
    m.b(t, 5.8, 0.0, 5.6, 4.4, 4.0, 4.0, lighten(col, 0.06));
    m.b(t, 8.2, 0.0, 5.8, 2.2, 2.4, 2.0, darken(col, 0.3));
    m.b(&yaw(&mv(t, -4.8, 0.0, 6.4), (time * 9.0).sin() * 0.5), -1.6, 0.0, 0.0, 3.4, 1.2, 1.4, col);
}

pub fn rowboat(m: &mut M, t: &T, col: Color, lod: u8) {
    m.b(t, 0.0, 0.0, 0.0, 26.0, 11.0, 3.0, darken(col, 0.2));
    m.b(t, 16.0, 0.0, 0.6, 7.0, 6.0, 4.0, col);
    for s in [-1.0, 1.0] {
        m.b(t, 0.0, s * 5.6, 2.0, 27.0, 1.6, 4.0, col);
    }
    m.b(t, -13.4, 0.0, 2.0, 1.6, 11.0, 4.0, col);
    if lod > 0 {
        for x in [-6.0, 5.0] {
            m.b(t, x, 0.0, 4.4, 3.4, 10.0, 1.0, c(0xc8a070));
        }
    }
}

pub fn bus(m: &mut M, t: &T, col: Color, trim: Color) {
    for x in [-20.0, 20.0] {
        m.b(t, x, 0.0, 0.0, 9.0, 20.0, 8.0, c(0x15171b));
    }
    m.b(t, 0.0, 0.0, 4.0, 70.0, 18.0, 22.0, col);
    m.b(t, 0.0, 0.0, 15.0, 66.0, 18.6, 7.0, c(0x2a3a48));
    for j in 0..6 {
        m.b(t, -27.0 + j as f32 * 11.0, 0.0, 15.0, 1.6, 18.9, 7.3, col);
    }
    m.b(t, 0.0, 0.0, 9.0, 70.4, 18.4, 2.0, trim);
    m.b(t, 0.0, 0.0, 26.0, 68.0, 17.0, 1.4, snowy(lighten(col, 0.1)));
    m.e(t, 35.2, 5.0, 7.0, 0.8, 3.0, 2.6, c(0xfff3c0));
    m.e(t, 35.2, -5.0, 7.0, 0.8, 3.0, 2.6, c(0xfff3c0));
}
