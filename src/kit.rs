//! Building kit for the city: walls that hold windows and signs as single flat pieces (cheap enough for
//! whole skylines), blocky lettering, and small props the districts share.
use crate::blocky::*;
use crate::city::*;
use crate::defs::*;
use crate::render::*;
use macroquad::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// What drawing helpers need to know about this frame.
#[derive(Clone, Copy)]
pub struct Cx {
    pub t: f32,
    pub lod: u8,
    pub eye: Vec3,
}

/// The space between the sidewalks of one block: `x`, `y` is its top left corner, `W` its size.
#[derive(Clone, Copy)]
pub struct Bk {
    pub bx: i32,
    pub by: i32,
    pub x: f32,
    pub y: f32,
}
pub const W: f32 = ROAD - 68.0;
impl Bk {
    pub fn new(bx: i32, by: i32) -> Bk {
        Bk { bx, by, x: bx as f32 * ROAD + 34.0, y: by as f32 * ROAD + 34.0 }
    }
    /// A steady random number for this block, 0 to 1.
    pub fn h(&self, k: u32) -> f32 {
        hsh(self.bx, self.by, 20_000 + k)
    }
    pub fn seed(&self) -> i32 {
        self.bx * 37 + self.by * 91
    }
}

pub fn pick(v: &[u32], r: f32) -> Color {
    c(v[((r * v.len() as f32) as usize).min(v.len() - 1)])
}
pub fn one<'a>(v: &[&'a str], r: f32) -> &'a str {
    v[((r * v.len() as f32) as usize).min(v.len() - 1)]
}
pub fn mix(a: Color, b: Color, k: f32) -> Color {
    Color::new(a.r + (b.r - a.r) * k, a.g + (b.g - a.g) * k, a.b + (b.b - a.b) * k, a.a + (b.a - a.a) * k)
}

// ---------- flat pieces ----------

/// Colour of a flat piece facing `n`, by the light of the sky only.
fn sky_lit(m: &M, col: Color, n: Vec3, fog: f32, glow: bool) -> [u8; 4] {
    let k = m.lamp();
    let sh = 0.60 + 0.52 * n.dot(vec3(-0.478, 0.765, 0.431)).max(0.0);
    let v = |v: f32, day: f32, dark: f32| if glow { v * 1.1 } else { v * (day + (dark - day) * k) * sh * 1.13 };
    let (r, g, b) = (v(col.r, 1.02, 0.46), v(col.g, 1.04, 0.52), v(col.b, 1.08, 0.76));
    // the same haze and gray the rest of the world gets
    let (dim, u) = (fog.min(0.5), ((fog - 0.5) * 2.0).clamp(0.0, 1.0));
    let lum = (r * 0.30 + g * 0.59 + b * 0.11).min(1.0);
    let ash = if glow { lum * 0.30 } else { lum * (0.45 + 0.40 * k) } + 0.04 + 0.03 * k;
    let out = |v: f32, haze: f32| {
        let v = v * (1.0 - dim) + haze * dim;
        ((v + (ash - v) * u).clamp(0.0, 1.0) * 255.0) as u8
    };
    [out(r, 0.022), out(g, 0.03), out(b, 0.045), ((col.a * m.alpha).clamp(0.0, 1.0) * 255.0) as u8]
}
#[cfg_attr(feature = "clip", track_caller)]
fn quad(m: &mut M, p: [Vec3; 4], col: [u8; 4]) {
    #[cfg(feature = "clip")]
    crate::clip::note(p, col);
    let out = if col[3] < 255 { &mut m.a } else { &mut m.v };
    for p in p {
        out.push(Vertex { position: p, uv: vec2(0.02, 0.02), color: col, normal: Vec4::ZERO });
    }
}
/// A flat four-cornered patch of ground or water at height `h`.
#[cfg_attr(feature = "clip", track_caller)]
pub fn patch(m: &mut M, p: [(f32, f32); 4], h: f32, col: Color, glow: bool) {
    let fog = m.fog_at(p[0].0, p[0].1);
    let k = sky_lit(m, col, Vec3::Y, fog, glow);
    quad(m, p.map(|p| vec3(p.0, h, p.1)), k);
}
/// An upright strip of wall between two spots, from height z0 to z1, seen from the side `n` points to.
pub fn curtain(m: &mut M, eye: Vec3, a: (f32, f32), b: (f32, f32), z0: f32, z1: f32, n: (f32, f32), col: Color) {
    let nn = vec3(n.0, 0.0, n.1);
    if !toward(eye, nn, vec3(a.0, z0, a.1)) {
        return;
    }
    let fog = m.fog_at(a.0, a.1);
    let k = sky_lit(m, col, nn, fog, false);
    quad(m, [vec3(a.0, z1, a.1), vec3(b.0, z1, b.1), vec3(b.0, z0, b.1), vec3(a.0, z0, a.1)], k);
}

/// One side of a building, to hang windows and signs on. None when it faces away from the camera.
pub struct Wall {
    o: Vec3,
    r: Vec3,
    u: Vec3,
    n: Vec3,
    fog: f32,
    pub w: f32,
}
impl Wall {
    /// Side 0 (front, +y), 1, 2 (back) or 3 of a w x d box standing at `t`.
    pub fn new(m: &M, v: &Cx, t: &T, side: usize, w: f32, d: f32) -> Option<Wall> {
        let (ww, out) = if side % 2 == 0 { (w, d / 2.0) } else { (d, w / 2.0) };
        Wall::facing(m, v, &yaw(t, side as f32 * FRAC_PI_2), ww, out)
    }
    /// A wall `w` wide facing the +y of `t`, `out` in front of it.
    pub fn facing(m: &M, v: &Cx, t: &T, w: f32, out: f32) -> Option<Wall> {
        let o = t.transform_point3(vec3(0.0, 0.0, out));
        let n = t.transform_vector3(Vec3::Z).normalize_or_zero();
        if !toward(v.eye, n, o) {
            return None;
        }
        Some(Wall { o, r: t.transform_vector3(Vec3::X), u: t.transform_vector3(Vec3::Y), n, fog: m.fog_at(o.x, o.z), w })
    }
    /// A flat rectangle centred on x, standing at height z, `out` proud of the wall.
    pub fn q(&self, m: &mut M, x: f32, z: f32, w: f32, h: f32, out: f32, col: Color, glow: bool) {
        let p = self.o + self.r * x + self.u * z + self.n * out;
        let (a, b, u) = (p - self.r * (w / 2.0), p + self.r * (w / 2.0), self.u * h);
        let k = sky_lit(m, col, self.n, self.fog, glow);
        quad(m, [a + u, b + u, b, a], k);
    }
    /// Blocky lettering centred on x; every letter is 5 dots high, a dot is `px`.
    pub fn text(&self, m: &mut M, v: &Cx, s: &str, x: f32, z: f32, px: f32, out: f32, col: Color, glow: bool) {
        let n = s.len() as f32;
        let full = (n * 4.0 - 1.0) * px;
        if v.lod == 0 {
            self.q(m, x, z + px, full, px * 3.0, out, darken(col, 0.2), glow);
            return;
        }
        let mut lx = x - full / 2.0;
        for ch in s.bytes() {
            self.letter(m, ch, lx, z, px, out, col, glow);
            lx += 4.0 * px;
        }
    }
    /// The same running down the wall, one letter under the other, starting at height z.
    pub fn down(&self, m: &mut M, v: &Cx, s: &str, x: f32, z: f32, px: f32, out: f32, col: Color, glow: bool) {
        if v.lod == 0 {
            let h = s.len() as f32 * px * 6.0;
            self.q(m, x, z - h, px * 3.0, h, out, darken(col, 0.2), glow);
            return;
        }
        for (i, ch) in s.bytes().enumerate() {
            self.letter(m, ch, x - px * 1.5, z - (i as f32 + 1.0) * px * 6.0, px, out, col, glow);
        }
    }
    fn letter(&self, m: &mut M, ch: u8, x: f32, z: f32, px: f32, out: f32, col: Color, glow: bool) {
        let g = glyph(ch);
        for row in 0..5 {
            let bits = (g >> ((4 - row) * 3)) & 7;
            let zz = z + (4 - row) as f32 * px;
            let mut i = 0;
            while i < 3 {
                let mut n = 0;
                while i + n < 3 && bits >> (2 - i - n) & 1 == 1 {
                    n += 1;
                }
                if n > 0 {
                    self.q(m, x + (i as f32 + n as f32 / 2.0) * px, zz, n as f32 * px, px, out, col, glow);
                }
                i += n + 1;
            }
        }
    }
}
fn glyph(ch: u8) -> u16 {
    match ch {
        b'A' => 0b010_101_111_101_101,
        b'B' => 0b110_101_110_101_110,
        b'C' => 0b011_100_100_100_011,
        b'D' => 0b110_101_101_101_110,
        b'E' => 0b111_100_110_100_111,
        b'F' => 0b111_100_110_100_100,
        b'G' => 0b011_100_101_101_011,
        b'H' => 0b101_101_111_101_101,
        b'I' => 0b111_010_010_010_111,
        b'J' => 0b001_001_001_101_010,
        b'K' => 0b101_101_110_101_101,
        b'L' => 0b100_100_100_100_111,
        b'M' => 0b101_111_111_101_101,
        b'N' => 0b110_101_101_101_101,
        b'O' => 0b010_101_101_101_010,
        b'P' => 0b110_101_110_100_100,
        b'Q' => 0b010_101_101_110_011,
        b'R' => 0b110_101_110_101_101,
        b'S' => 0b011_100_010_001_110,
        b'T' => 0b111_010_010_010_010,
        b'U' => 0b101_101_101_101_111,
        b'V' => 0b101_101_101_101_010,
        b'W' => 0b101_101_111_111_101,
        b'X' => 0b101_101_010_101_101,
        b'Y' => 0b101_101_010_010_010,
        b'Z' => 0b111_001_010_100_111,
        b'0' => 0b111_101_101_101_111,
        b'1' => 0b010_110_010_010_111,
        b'2' => 0b110_001_010_100_111,
        b'3' => 0b110_001_010_001_110,
        b'4' => 0b101_101_111_001_001,
        b'5' => 0b111_100_110_001_110,
        b'6' => 0b011_100_110_101_010,
        b'7' => 0b111_001_010_010_010,
        b'8' => 0b010_101_010_101_010,
        b'9' => 0b010_101_011_001_110,
        b'!' => 0b010_010_010_000_010,
        b'*' => 0b000_010_111_010_000,
        b'-' => 0b000_000_111_000_000,
        b':' => 0b000_010_000_010_000,
        b'+' => 0b000_010_111_010_000,
        _ => 0,
    }
}

// ---------- windows ----------

#[derive(Clone, Copy, PartialEq)]
pub enum Sty {
    /// single windows in a wall
    Punch,
    /// long bands of glass
    Ribbon,
    /// all glass, reflecting the sky
    Glass,
    /// tall narrow strips
    Fins,
}

/// Is this window lit? A few by day, about half at night, coming on one by one at dusk.
pub fn lit(m: &M, a: i32, b: i32, k: u32) -> bool {
    hsh(a, b, k) < 0.10 + 0.42 * m.night
}
fn sky(r: f32, h: f32) -> Color {
    mix(c(0x2e5d86), c(0xa4d8ee), (r * 0.65 + h * 0.4).min(1.0))
}

/// Windows on every side of a w x d box that the camera can see, between heights z0 and z1.
pub fn windows(m: &mut M, v: &Cx, t: &T, w: f32, d: f32, z0: f32, z1: f32, floor: f32, cw: f32, seed: i32, sty: Sty, glow: Color) {
    for s in 0..4 {
        if let Some(wl) = Wall::new(m, v, t, s, w, d) {
            panes(m, v, &wl, z0, z1, floor, cw, seed + s as i32 * 57, sty, glow);
        }
    }
}
/// Windows on one wall.
pub fn panes(m: &mut M, v: &Cx, wl: &Wall, z0: f32, z1: f32, floor: f32, cw: f32, seed: i32, sty: Sty, glow: Color) {
    if z1 - z0 < 6.0 {
        return;
    }
    let rows = ((z1 - z0) / floor).round().max(1.0) as i32;
    let fl = (z1 - z0) / rows as f32;
    let cols = ((wl.w - 4.0) / cw).floor().max(1.0) as i32;
    let cw = (wl.w - 4.0) / cols as f32;
    let x0 = -wl.w / 2.0 + 2.0;
    let dark = mix(c(0x4a6478), c(0x232c3a), m.night);
    if sty == Sty::Fins && v.lod > 0 {
        for i in 0..cols {
            wl.q(m, x0 + (i as f32 + 0.5) * cw, z0 + 1.0, cw * 0.5, z1 - z0 - 2.0, 0.5, dark, false);
        }
    }
    for r in 0..rows {
        let z = z0 + r as f32 * fl;
        let up = r as f32 / rows as f32;
        if v.lod == 0 {
            // from far away: one band a floor, with a lit stretch in it
            let col = if sty == Sty::Glass { sky(up, hsh(seed, r / 3, 6)) } else { dark };
            let (zz, hh) = if sty == Sty::Glass { (z + fl * 0.08, fl * 0.84) } else { (z + fl * 0.22, fl * 0.55) };
            wl.q(m, 0.0, zz, wl.w * 0.9, hh, 0.7, col, false);
            let a = hsh(seed, r, 5);
            if a < 0.15 + 0.65 * m.night {
                let ww = wl.w * (0.16 + 0.3 * hsh(seed, r, 8));
                wl.q(m, (hsh(seed, r, 9) - 0.5) * (wl.w * 0.88 - ww), zz, ww, hh, 1.2, darken(glow, 0.12), true);
            }
            continue;
        }
        match sty {
            Sty::Punch | Sty::Fins => {
                for i in 0..cols {
                    let x = x0 + (i as f32 + 0.5) * cw;
                    let on = lit(m, seed + i * 13, r, 5);
                    if sty == Sty::Fins {
                        if on {
                            wl.q(m, x, z + fl * 0.15, cw * 0.5, fl * 0.7, 0.8, glow, true);
                        }
                        continue;
                    }
                    if v.lod == 2 {
                        wl.q(m, x, z + fl * 0.18, cw * 0.70, fl * 0.62, 0.4, c(0xcfd2d0), false);
                    }
                    wl.q(m, x, z + fl * 0.22, cw * 0.56, fl * 0.54, 0.7, if on { glow } else { dark }, on);
                }
            }
            Sty::Ribbon => {
                wl.q(m, 0.0, z + fl * 0.24, wl.w - 3.0, fl * 0.54, 0.5, dark, false);
                for i in 0..(cols + 1) / 2 {
                    if lit(m, seed + i * 13, r, 5) {
                        wl.q(m, x0 + (i as f32 * 2.0 + 1.0) * cw, z + fl * 0.24, cw * 1.8, fl * 0.54, 0.8, glow, true);
                    }
                }
            }
            Sty::Glass => {
                for i in 0..cols {
                    let x = x0 + (i as f32 + 0.5) * cw;
                    let on = lit(m, seed + i * 13, r, 5) && hsh(seed + i, r, 7) < 0.6;
                    let col = if on { glow } else { sky(up, hsh(seed + (i + r) / 2, r / 3, 6)) };
                    wl.q(m, x, z + fl * 0.07, cw * 0.90, fl * 0.86, 0.6, col, on);
                }
            }
        }
    }
}

/// A lit shop along the front of a building: glass, door, awning and a sign with its name.
pub fn shop(m: &mut M, v: &Cx, t: &T, w: f32, d: f32, name: &str, col: Color, wall: Color) {
    let Some(wl) = Wall::new(m, v, t, 0, w, d) else { return };
    let day = 1.0 - m.night;
    wl.q(m, 0.0, 3.0, w - 8.0, 15.0, 0.8, darken(c(0xffe4b0), 0.22 * day), true);
    if v.lod == 0 {
        wl.q(m, 0.0, 19.5, w - 5.0, 5.0, 1.2, darken(col, 0.1), true);
        return;
    }
    let n = (w / 15.0).max(2.0) as i32;
    for j in 0..=n {
        wl.q(m, -w / 2.0 + 4.0 + j as f32 * (w - 8.0) / n as f32, 3.0, 1.8, 15.0, 1.1, darken(wall, 0.45), false);
        if j < n && v.lod == 2 {
            let g = pick(&[0xb0483a, 0x3a70a8, 0xd0a040, 0x4a8a50, 0x8a5aa0], hsh(j, name.len() as i32 + w as i32, 3));
            wl.q(m, -w / 2.0 + 4.0 + (j as f32 + 0.5) * (w - 8.0) / n as f32, 3.4, 7.0, 6.0, 1.0, g, false);
        }
    }
    wl.q(m, (w * 0.5 - 14.0) * if name.len() % 2 == 0 { 1.0 } else { -1.0 }, 1.0, 8.0, 15.0, 1.5, c(0x2c2622), false);
    let q = roll(&mv(t, 0.0, d / 2.0, 19.0), 0.4);
    m.b(&q, 0.0, 4.4, 0.0, w - 3.0, 9.6, 1.3, darken(col, 0.42));
    if v.lod == 2 {
        for j in 0..(w / 14.0) as i32 {
            m.b(&q, -w / 2.0 + 8.0 + j as f32 * 14.0, 4.5, 0.4, 5.0, 9.8, 1.3, c(0xefe8da));
        }
    }
    let px = ((w - 10.0) / (name.len() as f32 * 4.0)).min(1.7);
    m.b(t, 0.0, d / 2.0 + 1.0, 21.0, w * 0.86, 2.6, px * 5.0 + 3.0, c(0x14161b));
    wl.text(m, v, name, 0.0, 22.5, px, 2.6, col, true);
}

pub fn rim(m: &mut M, t: &T, w: f32, d: f32, h: f32, col: Color, up: f32) {
    m.b(t, 0.0, d / 2.0 - 1.4, h, w, 2.8, up, col);
    m.b(t, 0.0, -d / 2.0 + 1.4, h, w, 2.8, up, col);
    m.b(t, -w / 2.0 + 1.4, 0.0, h, 2.8, d - 5.6, up, col);
    m.b(t, w / 2.0 - 1.4, 0.0, h, 2.8, d - 5.6, up, col);
}

/// A gable roof, or a plain slab while the building is sunk (a squashed gable catches the light wrongly).
pub fn gab(m: &mut M, t: &T, x: f32, y: f32, h: f32, sx: f32, sy: f32, sh: f32, col: Color, end: Color) {
    let (up, side) = (t.transform_vector3(Vec3::Y).length(), t.transform_vector3(Vec3::X).length());
    if up < side * 0.7 { m.s(t, x, y, h, sx, sy, sh * 0.5, col) } else { m.gable(t, x, y, h, sx, sy, sh, col, end) }
}

// ---------- props ----------

/// Blocky smoke or steam rising from a spot.
pub fn smoke(m: &mut M, t: &T, x: f32, y: f32, h: f32, r: f32, rise: f32, n: i32, col: Color, time: f32) {
    for i in 0..n {
        let k = (time * 0.16 + i as f32 / n as f32).fract();
        let q = yaw(&mv(t, x + k * rise * 0.35, y - k * rise * 0.12, h + k * rise), k * 2.0 + i as f32);
        let s = r * (0.7 + k * 1.8);
        m.b(&q, 0.0, 0.0, 0.0, s, s, s, rgba(col, col.a * (1.0 - k) * (k * 8.0).min(1.0)));
    }
}

/// Water with a bright surface: pools and basins. Freezes in the snow city.
pub fn pool_col(m: &M) -> (Color, bool) {
    if biome() == 2 { (c(0x7fb4d4), false) } else { (c(0x34b4dc), m.night > 0.3) }
}
pub fn pool(m: &mut M, v: &Cx, x: f32, y: f32, w: f32, d: f32) {
    let t = at(x, y, 2.0);
    m.b(&t, 0.0, 0.0, 0.0, w + 10.0, d + 10.0, 1.0, c(0xd8d2c4));
    let (col, glow) = pool_col(m);
    m.part(&t, 0.0, 0.0, 0.0, w, d, 1.4, col, if glow { Mat::Glow } else { Mat::Plain });
    if v.lod > 0 && biome() != 2 {
        for i in 0..4 {
            let u = (v.t * 0.08 + i as f32 * 0.25).fract();
            m.e(&t, -w * 0.42 + u * w * 0.84, (i as f32 - 1.5) * d * 0.2, 1.5, w * 0.14 * (u * PI).sin() + 0.2, 1.0, 0.2, c(0xb0f0ff));
        }
    }
}

pub fn hedge(m: &mut M, x0: f32, y0: f32, x1: f32, y1: f32, h: f32) {
    let col = match biome() {
        1 => c(0x7a8444),
        2 => c(0x2c5a40),
        3 => c(0x2a7a38),
        _ => c(0x2f7038),
    };
    let t = at((x0 + x1) / 2.0, (y0 + y1) / 2.0, 2.0);
    let (w, d) = ((x1 - x0).abs().max(6.0), (y1 - y0).abs().max(6.0));
    m.s(&t, 0.0, 0.0, 0.0, w, d, h, col);
    if snow_on() > 0.3 {
        m.b(&t, 0.0, 0.0, h, w - 1.0, d - 1.0, 1.0, c(0xf0f6fc));
    }
}

/// Parasol, round table and two chairs.
pub fn parasol(m: &mut M, v: &Cx, x: f32, y: f32, col: Color) {
    let t = at(x, y, 2.0);
    m.b(&t, 0.0, 0.0, 0.0, 1.2, 1.2, 20.0, c(0xe4e0d4));
    m.cone(&t, 0.0, 0.0, 17.0, 11.5, 1.0, 5.0, col, Mat::Plain);
    if v.lod > 0 {
        m.b(&t, 0.0, 0.0, 6.0, 9.0, 9.0, 1.0, c(0xf0ece2));
        for s in [-1.0, 1.0] {
            m.b(&t, s * 9.0, 1.0, 0.0, 4.4, 4.4, 4.0, c(0x5a4632));
            m.b(&t, s * 11.0, 1.0, 4.0, 0.9, 4.4, 5.0, c(0x5a4632));
        }
    }
}

/// A round stone fountain with spraying water.
pub fn fountain(m: &mut M, v: &Cx, x: f32, y: f32, k: f32) {
    let t = scl(&at(x, y, 2.0), k);
    let st = c(0xaeb2b4);
    m.cyl(&t, 0.0, 0.0, 0.0, 34.0, 5.0, st);
    let (col, glow) = pool_col(m);
    m.cone(&t, 0.0, 0.0, 5.0, 30.0, 30.0, 0.3, col, if glow { Mat::Glow } else { Mat::Plain });
    m.cyl(&t, 0.0, 0.0, 5.0, 5.0, 12.0, st);
    m.cyl(&t, 0.0, 0.0, 17.0, 12.0, 2.4, st);
    if v.lod > 0 && biome() != 2 {
        for j in 0..8 {
            let a = j as f32 * 0.785;
            for p in 0..2 {
                let k = (v.t * 0.8 + p as f32 * 0.5 + j as f32 * 0.1).fract();
                let r = 2.0 + k * 20.0;
                m.b(&t, a.cos() * r, a.sin() * r, 21.0 + (k * PI).sin() * 9.0 - k * 16.0, 2.4, 2.4, 2.4, Color::new(0.8, 0.93, 1.0, 0.8));
            }
        }
    }
}

/// Tree with a round coloured crown: blossom, maple, autumn. Falls back to the city's own trees where those don't grow.
pub fn bloom(m: &mut M, x: f32, y: f32, r: f32, seed: f32, col: Color) {
    if matches!(biome(), 1 | 2) {
        tree(m, x, y, r, seed);
        return;
    }
    let t = yaw(&at(x, y, 2.0), seed);
    m.shadow(x - r * 0.5, y - r * 0.5, r, r, r * 2.6);
    m.b(&t, 0.0, 0.0, 0.0, r * 0.36, r * 0.36, r * 1.5, c(0x54382a));
    m.s(&t, 0.0, 0.0, r * 1.2, r * 1.9, r * 1.6, r * 0.9, darken(col, 0.12));
    m.s(&t, r * 0.2, -r * 0.1, r * 2.0, r * 1.2, r * 1.3, r * 0.7, col);
    m.s(&t, -r * 0.6, r * 0.4, r * 1.7, r * 0.9, r * 0.9, r * 0.7, lighten(col, 0.1));
}

/// Bronze or stone figure on a plinth.
pub fn statue(m: &mut M, v: &Cx, x: f32, y: f32, k: f32, col: Color) {
    let t = scl(&at(x, y, 2.0), k);
    m.b(&t, 0.0, 0.0, 0.0, 26.0, 26.0, 4.0, c(0x9a9c9e));
    m.b(&t, 0.0, 0.0, 4.0, 17.0, 17.0, 14.0, c(0xb4b6b6));
    m.b(&t, 0.0, 0.0, 18.0, 20.0, 20.0, 2.0, c(0x9a9c9e));
    let keep = m.tint;
    m.tint = (0.88, col);
    mini(m, v, &yaw(&mv(&t, 0.0, 0.0, 20.0), FRAC_PI_2), 5, 0.3, 1.9);
    m.tint = keep;
}

/// Clothes on a line between two spots.
pub fn laundry(m: &mut M, v: &Cx, t: &T, a: (f32, f32, f32), b: (f32, f32, f32), seed: i32) {
    m.bar(t, a, b, 0.6, c(0xd8d8d0), Mat::Plain);
    let len = (b.0 - a.0).hypot(b.1 - a.1);
    let n = (len / 8.0) as i32;
    let ang = (b.1 - a.1).atan2(b.0 - a.0);
    for i in 1..n {
        if hsh(seed, i, 31) < 0.2 {
            continue;
        }
        let k = i as f32 / n as f32;
        let q = yaw(&mv(t, a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k, a.2 + (b.2 - a.2) * k), ang);
        let q = roll(&q, (v.t * 1.7 + i as f32 * 0.8).sin() * 0.16);
        let h = 6.0 + hsh(seed, i, 32) * 4.0;
        m.b(&q, 0.0, 0.0, -h, 5.6, 0.7, h, pick(&[0xf0ece0, 0xd05040, 0x4a80c0, 0xe0b040, 0x6aa870, 0xc070a0], hsh(seed, i, 33)));
    }
}

/// Paper lanterns on a sagging string.
pub fn lanterns(m: &mut M, v: &Cx, t: &T, a: (f32, f32, f32), b: (f32, f32, f32), n: i32) {
    for i in 0..n {
        let k = (i as f32 + 0.5) / n as f32;
        let sag = (k * PI).sin() * 7.0;
        let sw = (v.t * 1.3 + i as f32).sin() * 0.7;
        let (x, y, z) = (a.0 + (b.0 - a.0) * k + sw, a.1 + (b.1 - a.1) * k, a.2 + (b.2 - a.2) * k - sag);
        let col = if i % 3 == 1 { c(0xffc850) } else { c(0xff5038) };
        m.e(t, x, y, z - 5.6, 5.4, 5.4, 5.6, col);
        if v.lod > 0 {
            m.b(t, x, y, z, 3.0, 3.0, 1.0, c(0x4a2018));
            m.b(t, x, y, z - 8.0, 1.0, 1.0, 2.4, c(0xffd060));
        }
    }
}

/// Cheap toy person facing +x: seven boxes. `arm` is how far the right arm is raised. Used at middle distance.
pub fn mini(m: &mut M, v: &Cx, t: &T, seed: i32, step: f32, arm: f32) {
    let r = |k: u32| hsh(seed, 17, k);
    let shirt = pick(&[0x3f78c8, 0xc84848, 0x6a6f78, 0xd8a040, 0x46a070, 0xe8e4da, 0x8a5ac0], r(1));
    let pants = pick(&[0x2f3a58, 0x2a2c32, 0x6a5840], r(2));
    doll(m, v, t, shirt, pants, c(SKINS[(r(3) * 3.99) as usize]), pick(&[0x2a1c14, 0x5a3a20, 0xd8b060, 0x15151a], r(4)), step, arm);
}
/// The same in chosen clothes.
pub fn doll(m: &mut M, v: &Cx, t: &T, shirt: Color, pants: Color, skin: Color, hair: Color, step: f32, arm: f32) {
    if v.lod == 0 {
        m.b(t, 0.0, 0.0, 0.0, 6.0, 9.0, 13.0, pants);
        m.b(t, 0.0, 0.0, 13.0, 6.4, 15.0, 13.0, shirt);
        m.b(t, 0.0, 0.0, 27.0, 8.6, 8.6, 9.0, skin);
        return;
    }
    let sw = step * 0.75;
    // (the feet stay on the ground as the legs spread)
    let t = &mv(t, 0.0, 0.0, -13.0 * (1.0 - sw.cos()));
    for (s, a) in [(1.0, sw), (-1.0, -sw)] {
        m.b(&pitch(&mv(t, 0.0, s * 3.1, 13.0), a), 0.0, 0.0, -13.0, 5.8, 5.8, 13.0, pants);
    }
    m.b(t, 0.0, 0.0, 13.0, 6.2, 12.4, 13.0, shirt);
    for (s, a) in [(1.0, arm - step * 0.8), (-1.0, step * 0.8)] {
        m.b(&pitch(&mv(t, 0.0, s * 9.0, 25.0), a), 0.0, 0.0, -12.0, 5.2, 5.0, 13.0, darken(shirt, 0.08));
    }
    m.b(t, 0.0, 0.0, 27.0, 8.8, 8.8, 7.6, skin);
    m.b(t, -0.6, 0.0, 34.6, 9.8, 9.8, 2.6, hair);
    m.b(t, -4.2, 0.0, 28.6, 2.2, 9.8, 6.0, hair);
    if v.lod == 2 {
        for s in [-1.0, 1.0] {
            m.b(t, 4.2, s * 1.9, 30.8, 0.8, 1.2, 2.0, c(0x17130f));
        }
        m.b(t, 4.2, 0.0, 28.4, 0.8, 3.0, 0.8, c(0x17130f));
    }
}

/// A box roof that steps inwards, with tips turned up at the corners.
pub fn pagoda_roof(m: &mut M, t: &T, w: f32, d: f32, h: f32, col: Color, lod: u8) {
    m.b(t, 0.0, 0.0, h, w + 16.0, d + 16.0, 2.4, darken(col, 0.25));
    m.s(t, 0.0, 0.0, h + 2.4, w + 10.0, d + 10.0, 2.8, snowy(col));
    m.s(t, 0.0, 0.0, h + 5.2, w + 1.0, d + 1.0, 2.8, snowy(lighten(col, 0.05)));
    m.s(t, 0.0, 0.0, h + 8.0, (w - 9.0).max(6.0), (d - 9.0).max(6.0), 3.0, snowy(lighten(col, 0.1)));
    if lod > 0 {
        for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            m.b(t, a * (w / 2.0 + 7.0), b * (d / 2.0 + 7.0), h + 1.0, 4.6, 4.6, 5.0, darken(col, 0.1));
            m.b(t, a * (w / 2.0 + 8.6), b * (d / 2.0 + 8.6), h + 5.0, 2.6, 2.6, 3.4, c(0xe8b840));
        }
    }
}

/// Barrel, or a row of them.
pub fn barrels(m: &mut M, x: f32, y: f32, n: i32, seed: i32) {
    for j in 0..n {
        m.cyl(&at(x + j as f32 * 9.6, y + (j % 2) as f32 * 4.0, 2.0), 0.0, 0.0, 0.0, 4.4, 12.5, pick(&[0xc84030, 0x3a78b0, 0x6a7078, 0xd0a030], hsh(seed, j, 21)));
    }
}

pub fn cone_mark(m: &mut M, x: f32, y: f32) {
    let t = at(x, y, 0.2);
    m.b(&t, 0.0, 0.0, 0.0, 6.0, 6.0, 1.0, c(0xe06a20));
    m.b(&t, 0.0, 0.0, 1.0, 3.6, 3.6, 3.0, c(0xff7a28));
    m.b(&t, 0.0, 0.0, 4.0, 2.6, 2.6, 2.0, c(0xf4f4f0));
    m.b(&t, 0.0, 0.0, 6.0, 1.8, 1.8, 2.6, c(0xff7a28));
}

/// Wavy bunting between two points.
pub fn bunting(m: &mut M, t: &T, a: (f32, f32, f32), b: (f32, f32, f32), n: i32, time: f32) {
    for i in 0..n {
        let k = (i as f32 + 0.5) / n as f32;
        let z = a.2 + (b.2 - a.2) * k - (k * PI).sin() * 6.0;
        let q = roll(&mv(t, a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k, z), (time * 3.0 + i as f32).sin() * 0.25);
        m.b(&q, 0.0, 0.0, -5.0, 3.6, 1.2, 5.0, crate::more::party(i));
    }
}

/// Points evenly round a circle: (x, y, angle).
pub fn round(n: i32, r: f32) -> impl Iterator<Item = (f32, f32, f32)> {
    (0..n).map(move |i| {
        let a = i as f32 / n as f32 * TAU;
        (a.cos() * r, a.sin() * r, a)
    })
}

/// A straight path of slabs from one spot to another, at any angle.
pub fn path(m: &mut M, a: (f32, f32), b: (f32, f32), w: f32, h: f32, col: Color) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = dx.hypot(dy);
    let n = (len / 60.0).ceil().max(1.0) as i32;
    let t = yaw(&at(a.0, a.1, 0.0), dy.atan2(dx));
    for i in 0..n {
        m.b(&t, (i as f32 + 0.5) * len / n as f32, 0.0, h - 0.4, len / n as f32, w, 0.4, col);
    }
}

// ---------- shapes on a grid ----------

/// Ground that follows a curved edge: whole strips, clipped corner pieces, and the edge itself.
pub struct Shape {
    pub full: Vec<Rect>,
    pub part: Vec<[(f32, f32); 4]>,
    /// edge pieces (from, to), and the way out of the shape
    pub edge: Vec<((f32, f32), (f32, f32), (f32, f32))>,
}
/// Everything inside the w x w square at (x, y) where f is above 0.
pub fn trace(x: f32, y: f32, w: f32, n: usize, f: impl Fn(f32, f32) -> f32) -> Shape {
    let s = w / n as f32;
    let g: Vec<f32> = (0..(n + 1) * (n + 1)).map(|i| f(x + (i % (n + 1)) as f32 * s, y + (i / (n + 1)) as f32 * s)).collect();
    let mut out = Shape { full: vec![], part: vec![], edge: vec![] };
    for j in 0..n {
        let mut run: Option<usize> = None;
        for i in 0..=n {
            let v = if i < n { [g[j * (n + 1) + i], g[j * (n + 1) + i + 1], g[(j + 1) * (n + 1) + i + 1], g[(j + 1) * (n + 1) + i]] } else { [-1.0; 4] };
            let whole = v.iter().all(|&a| a > 0.0);
            if whole {
                run.get_or_insert(i);
                continue;
            }
            if let Some(a) = run.take() {
                out.full.push(Rect::new(x + a as f32 * s, y + j as f32 * s, (i - a) as f32 * s, s));
            }
            if i == n || v.iter().all(|&a| a <= 0.0) {
                continue;
            }
            let (px, py) = (x + i as f32 * s, y + j as f32 * s);
            let p = [(px, py), (px + s, py), (px + s, py + s), (px, py + s)];
            let mut poly: Vec<(f32, f32)> = vec![];
            let mut cut: Vec<(f32, f32)> = vec![];
            for k in 0..4 {
                let (a, b) = (v[k], v[(k + 1) % 4]);
                if a > 0.0 {
                    poly.push(p[k]);
                }
                if (a > 0.0) != (b > 0.0) {
                    let u = a / (a - b);
                    let q = (p[k].0 + (p[(k + 1) % 4].0 - p[k].0) * u, p[k].1 + (p[(k + 1) % 4].1 - p[k].1) * u);
                    poly.push(q);
                    cut.push(q);
                }
            }
            for k in (1..poly.len().max(2) - 1).step_by(2) {
                out.part.push([poly[0], poly[k], poly[k + 1], poly[(k + 2).min(poly.len() - 1)]]);
            }
            if cut.len() == 2 {
                let (a, b) = (cut[0], cut[1]);
                let (mx, my) = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
                let (gx, gy) = (f(mx + 2.0, my) - f(mx - 2.0, my), f(mx, my + 2.0) - f(mx, my - 2.0));
                let l = gx.hypot(gy).max(1e-4);
                out.edge.push((a, b, (-gx / l, -gy / l)));
            }
        }
    }
    out
}
impl Shape {
    pub fn fill(&self, m: &mut M, h: f32, col: Color, studs: bool, step: f32) {
        for r in &self.full {
            m.ground(r.x, r.y, r.w, r.h, h, col, studs, step);
        }
        for p in &self.part {
            // light the piece like any other bit of ground, then pull its corners into shape
            m.ground(p[0].0 - 1.0, p[0].1 - 1.0, 2.0, 2.0, h, col, false, 500.0);
            let n = m.v.len();
            let ink = m.v[n - 4].color;
            for k in 0..4 {
                let q = &mut m.v[n - 4 + k];
                q.position = vec3(p[k].0, h, p[k].1);
                q.color = ink;
                if studs {
                    q.uv = vec2(p[k].0 / 9.0, p[k].1 / 9.0);
                }
            }
        }
    }
}
