//! The brick kit of the neon city: frames, a builder for what stands still, and lists for everything that moves.
use std::f32::consts::TAU;

pub type C3 = [f32; 3];
pub type V4 = [f32; 4];
/// No special surface: plain plastic.
pub const PLAIN: V4 = [0.0; 4];

pub fn clamp(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}
pub fn smooth(x: f32) -> f32 {
    let x = clamp(x);
    x * x * (3.0 - 2.0 * x)
}
pub fn lerp(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}
pub fn fract(x: f32) -> f32 {
    x - x.floor()
}
/// The same "random" number 0..1 for the same whole numbers.
pub fn rnd(a: i32, b: i32, c: i32) -> f32 {
    let mut h = (a as u32).wrapping_mul(374761393).wrapping_add((b as u32).wrapping_mul(668265263)).wrapping_add((c as u32).wrapping_mul(2147483647 ^ 0x5bd1e995));
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^= h >> 16;
    h = h.wrapping_mul(2246822519);
    (h ^ (h >> 13)) as f32 / 4294967296.0
}
/// A colour as light (linear), from the usual 0xrrggbb.
pub fn c(h: u32) -> C3 {
    [16, 8, 0].map(|s| {
        let v = (h >> s & 255) as f32 / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    })
}
pub fn mul(a: C3, k: f32) -> C3 {
    a.map(|v| v * k)
}
pub fn mix(a: C3, b: C3, k: f32) -> C3 {
    [0, 1, 2].map(|i| lerp(a[i], b[i], k))
}

// ---------- frames ----------
/// Where a part is and how it is turned: forward, up, to the side, then the place itself.
#[derive(Clone, Copy)]
pub struct Fr(pub [f32; 12]);
pub fn at(x: f32, z: f32, h: f32) -> Fr {
    Fr([1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, x, h, z])
}
impl Fr {
    /// `x` forward, `y` to the side, `h` up.
    pub fn mv(mut self, x: f32, y: f32, h: f32) -> Fr {
        let t = self.0;
        for i in 0..3 {
            self.0[9 + i] += t[i] * x + t[6 + i] * y + t[3 + i] * h;
        }
        self
    }
    fn turn(mut self, a: usize, b: usize, ang: f32) -> Fr {
        let t = self.0;
        let (s, co) = ang.sin_cos();
        for i in 0..3 {
            self.0[a + i] = t[a + i] * co + t[b + i] * s;
            self.0[b + i] = t[b + i] * co - t[a + i] * s;
        }
        self
    }
    pub fn yaw(self, a: f32) -> Fr {
        self.turn(0, 6, a)
    }
    pub fn pitch(self, a: f32) -> Fr {
        self.turn(0, 3, a)
    }
    pub fn roll(self, a: f32) -> Fr {
        self.turn(3, 6, a)
    }
    pub fn scl(mut self, s: f32) -> Fr {
        self.0[..9].iter_mut().for_each(|v| *v *= s);
        self
    }
    pub fn pos(&self) -> C3 {
        [self.0[9], self.0[10], self.0[11]]
    }
}

// ---------- what stands still ----------
/// A corner of the still city. `f` is the place on its face and the size of that face, `m` the kind of surface
/// (see the shader), a glow or a seed, and two more numbers.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Corner {
    pub p: C3,
    pub n: C3,
    pub c: C3,
    pub f: V4,
    pub m: V4,
}
#[derive(Default)]
pub struct Still {
    pub v: Vec<Corner>,
    pub ix: Vec<u32>,
    /// boxes that keep the light out
    pub solids: Vec<[f32; 6]>,
}
impl Still {
    pub fn quad(&mut self, ps: [C3; 4], n: C3, col: C3, w: f32, h: f32, m: V4) {
        let k = self.v.len() as u32;
        for (p, uv) in ps.into_iter().zip([[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]]) {
            self.v.push(Corner { p, n, c: col, f: [uv[0], uv[1], w, h], m });
        }
        self.ix.extend([0, 1, 2, 0, 2, 3].map(|i| k + i));
    }
    /// `x`, `z` the middle, `y` the bottom, `side` what the walls are, `top` the colour of the roof.
    pub fn block(&mut self, [x, y, z]: C3, [w, h, d]: C3, col: C3, side: V4, top: C3, solid: bool) {
        let (a, b, e, f, g) = (x - w / 2.0, x + w / 2.0, y + h, z + d / 2.0, z - d / 2.0);
        let plain = if side[0] == 1.0 { side } else { PLAIN };
        self.quad([[a, y, f], [b, y, f], [b, e, f], [a, e, f]], [0.0, 0.0, 1.0], col, w, h, side);
        self.quad([[b, y, f], [b, y, g], [b, e, g], [b, e, f]], [1.0, 0.0, 0.0], col, d, h, side);
        self.quad([[a, y, g], [a, y, f], [a, e, f], [a, e, g]], [-1.0, 0.0, 0.0], col, d, h, side);
        self.quad([[a, e, f], [b, e, f], [b, e, g], [a, e, g]], [0.0, 1.0, 0.0], top, w, d, plain);
        if y > 30.0 {
            self.quad([[a, y, g], [b, y, g], [b, y, f], [a, y, f]], [0.0, -1.0, 0.0], col, w, d, plain);
        }
        if solid {
            self.solids.push([a, y, g, b, e, f]);
        }
    }
    pub fn boxm(&mut self, p: C3, s: C3, col: C3, m: V4) {
        self.block(p, s, col, m, col, false);
    }
    pub fn boxy(&mut self, p: C3, s: C3, col: C3) {
        self.block(p, s, col, PLAIN, col, false);
    }
    pub fn glow(&mut self, p: C3, s: C3, col: C3, k: f32, seed: f32, anim: f32) {
        self.boxm(p, s, col, [1.0, k, seed, anim]);
    }
    /// A tube or cone from radius `r0` at the bottom to `r1` at the top.
    pub fn tubem(&mut self, [x, y, z]: C3, r0: f32, r1: f32, h: f32, col: C3, seg: usize, m: V4) {
        let f = [500.0, 500.0, 1000.0, 1000.0];
        let sl = (r0 - r1) / h.max(1.0);
        for i in 0..seg {
            let (a0, a1) = (i as f32 / seg as f32 * TAU, (i + 1) as f32 / seg as f32 * TAU);
            let (n0, n1) = ([a0.cos(), sl, a0.sin()], [a1.cos(), sl, a1.sin()]);
            let p = |a: f32, r: f32, yy: f32| [x + a.cos() * r, yy, z + a.sin() * r];
            let k = self.v.len() as u32;
            for (p, n) in [(p(a1, r0, y), n1), (p(a0, r0, y), n0), (p(a0, r1, y + h), n0), (p(a1, r1, y + h), n1)] {
                self.v.push(Corner { p, n, c: col, f, m });
            }
            for p in [[x, y + h, z], p(a1, r1, y + h), p(a0, r1, y + h)] {
                self.v.push(Corner { p, n: [0.0, 1.0, 0.0], c: col, f, m });
            }
            self.ix.extend([0, 1, 2, 0, 2, 3, 4, 5, 6].map(|i| k + i));
        }
    }
    pub fn tube(&mut self, p: C3, r0: f32, r1: f32, h: f32, col: C3, seg: usize) {
        self.tubem(p, r0, r1, h, col, seg, PLAIN);
    }
    pub fn studs(&mut self, [x, y, z]: C3, w: f32, d: f32, col: C3, step: f32) {
        let (nx, nz) = ((w / step).floor() as i32, (d / step).floor() as i32);
        for i in 0..nx {
            for j in 0..nz {
                self.tube([x + (i as f32 - (nx - 1) as f32 / 2.0) * step, y, z + (j as f32 - (nz - 1) as f32 / 2.0) * step], step * 0.29, step * 0.29, step * 0.2, col, 12);
            }
        }
    }
}

// ---------- what moves ----------
/// One moving brick or tube: three axes with their lengths and the middle, colour, glow, and how much a tube narrows.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Brick {
    pub x: C3,
    pub y: C3,
    pub z: C3,
    pub o: C3,
    pub c: C3,
    pub m: [f32; 2],
}
/// A soft light, a shadow or a puff: place and kind, size with angle and strength, colour and softness.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Spr {
    pub a: V4,
    pub b: V4,
    pub c: V4,
}
#[derive(Default)]
pub struct Live {
    pub b: Vec<Brick>,
    pub r: Vec<Brick>,
    pub s: Vec<Spr>,
}
fn brick(t: Fr, x: f32, y: f32, h: f32, s: C3, c: C3, glow: f32, taper: f32) -> Brick {
    let t = t.0;
    let ax = |k: usize, s: f32| [t[k] * s, t[k + 1] * s, t[k + 2] * s];
    let hh = h + s[2] / 2.0;
    Brick { x: ax(0, s[0]), y: ax(3, s[2]), z: ax(6, s[1]), o: [0, 1, 2].map(|k| t[9 + k] + t[k] * x + t[6 + k] * y + t[3 + k] * hh), c, m: [glow, taper] }
}
impl Live {
    pub fn clear(&mut self) {
        self.b.clear();
        self.r.clear();
        self.s.clear();
    }
    /// A brick in frame `t`: forward, side and height of its bottom, then its size the same way round.
    #[allow(clippy::too_many_arguments)]
    pub fn b(&mut self, t: Fr, x: f32, y: f32, h: f32, sx: f32, sy: f32, sh: f32, col: C3) {
        self.b.push(brick(t, x, y, h, [sx, sy, sh], col, 0.0, 1.0));
    }
    /// The same, glowing.
    #[allow(clippy::too_many_arguments)]
    pub fn e(&mut self, t: Fr, x: f32, y: f32, h: f32, sx: f32, sy: f32, sh: f32, col: C3, k: f32) {
        self.b.push(brick(t, x, y, h, [sx, sy, sh], col, k, 1.0));
    }
    #[allow(clippy::too_many_arguments)]
    pub fn cyl(&mut self, t: Fr, x: f32, y: f32, h: f32, r: f32, sh: f32, col: C3) {
        self.r.push(brick(t, x, y, h, [r, r, sh], col, 0.0, 1.0));
    }
    #[allow(clippy::too_many_arguments)]
    pub fn cone(&mut self, t: Fr, x: f32, y: f32, h: f32, r0: f32, r1: f32, sh: f32, col: C3, k: f32) {
        self.r.push(brick(t, x, y, h, [r0, r0, sh], col, k, r1 / r0));
    }
    /// A bar between two places in the world.
    pub fn bar(&mut self, a: C3, b: C3, w: f32, col: C3, k: f32) {
        let cross = |a: C3, b: C3| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        let len = |a: C3| (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
        let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let l = len(d).max(0.001);
        let y = mul(d, 1.0 / l);
        let r = if y[1].abs() > 0.95 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
        let x = cross(y, r);
        let x = mul(x, 1.0 / len(x));
        let z = cross(x, y);
        self.b.push(brick(Fr([x[0], x[1], x[2], y[0], y[1], y[2], z[0], z[1], z[2], a[0], a[1], a[2]]), 0.0, 0.0, 0.0, [w, w, l], col, k, 1.0));
    }
    /// `kind`: 0 a disc on the ground, 1 a beam on the ground, 2 a soft ball, 3 a square. Negative strength only adds light.
    #[allow(clippy::too_many_arguments)]
    pub fn spr(&mut self, kind: u8, p: C3, w: f32, h: f32, col: C3, a: f32, ang: f32, soft: f32) {
        self.s.push(Spr { a: [p[0], p[1], p[2], kind as f32], b: [w, h, ang, a], c: [col[0], col[1], col[2], soft] });
    }
    pub fn shadow(&mut self, x: f32, z: f32, r: f32, a: f32) {
        self.spr(0, [x, 0.35, z], r * 2.0, r * 1.7, [0.0, 0.0, 0.004], a, 0.0, 0.1);
    }
}

// ---------- the 3 by 5 letters ----------
fn letter(ch: char) -> Option<&'static str> {
    Some(match ch.to_ascii_uppercase() {
        'A' => "010101111101101", 'B' => "110101110101110", 'C' => "011100100100011", 'D' => "110101101101110", 'E' => "111100110100111",
        'F' => "111100110100100", 'G' => "011100101101011", 'H' => "101101111101101", 'I' => "111010010010111", 'J' => "001001001101010",
        'K' => "101101110101101", 'L' => "100100100100111", 'M' => "101111111101101", 'N' => "110101101101101", 'O' => "010101101101010",
        'P' => "110101110100100", 'Q' => "010101101110011", 'R' => "110101110101101", 'S' => "011100010001110", 'T' => "111010010010010",
        'U' => "101101101101111", 'V' => "101101101101010", 'W' => "101101111111101", 'X' => "101101010101101", 'Y' => "101101010010010",
        'Z' => "111001010100111", '0' => "111101101101111", '1' => "010110010010111", '2' => "110001010100111", '3' => "110001010001110",
        '4' => "101101111001001", '5' => "111100110001110", '6' => "011100110101010", '7' => "111001010010010", '8' => "010101010101010",
        '9' => "010101011001110", '!' => "010010010000010", '-' => "000000111000000", ':' => "000010000010000", '+' => "000010111010000",
        '$' => "011110111011110", '.' => "000000000000010", ',' => "000000000010100", '?' => "110001010000010",
        _ => return None,
    })
}
/// Runs of lit cells: column, row from the top, length.
pub fn runs(s: &str) -> Vec<(f32, f32, f32)> {
    let mut o = vec![];
    for (i, g) in s.chars().enumerate().filter_map(|(i, ch)| Some((i, letter(ch)?.as_bytes()))) {
        for r in 0..5 {
            let mut k = 0;
            while k < 3 {
                let n = (k..3).take_while(|&k| g[r * 3 + k] == b'1').count();
                if n > 0 {
                    o.push(((i * 4 + k) as f32, r as f32, n as f32));
                }
                k += n + 1;
            }
        }
    }
    o
}
