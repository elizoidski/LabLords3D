//! The part of the neon city that stands still: brick buildings, signs, stalls, lamps, and the light they throw.
use super::kit::*;

#[derive(Clone, Copy, PartialEq)]
enum Side {
    /// facing the viewer
    F,
    R,
    L,
}
use Side::*;

const PINK: u32 = 0xff2fb4;
const CYAN: u32 = 0x22d8ff;
const ACID: u32 = 0x6bff3a;
const GOLD: u32 = 0xffb01f;
const RED: u32 = 0xff2d4a;
const VIO: u32 = 0x9a3dff;
const ORANGE: u32 = 0xff6a1f;
const WHITE: u32 = 0xf4f0ff;
pub const PARTY: [u32; 6] = [0xff4d5e, 0xffc63d, 0x4de0ff, 0x8dff5a, 0xff6ad8, 0xff8a1f];

/// A building. `win` is the size of one window with the wall around it.
#[derive(Clone, Copy)]
struct Bld {
    x: f32,
    z: f32,
    w: f32,
    d: f32,
    h: f32,
    col: C3,
    seed: f32,
    kind: f32,
    win: [f32; 2],
    rim: Option<u32>,
    pulse: bool,
}
impl Bld {
    fn rim(mut self, c: u32) -> Bld {
        self.rim = Some(c);
        self
    }
    fn win(mut self, w: f32, h: f32) -> Bld {
        self.win = [w, h];
        self
    }
    fn kind(mut self, k: f32) -> Bld {
        self.kind = k;
        self
    }
    /// A smaller storey on top.
    fn step(mut self, k: f32, h: f32) -> Bld {
        self.w *= k;
        self.d *= k;
        self.h += h;
        self.seed += 1.0;
        self.rim = None;
        self
    }
}
#[allow(clippy::too_many_arguments)]
fn b(x: f32, z: f32, w: f32, d: f32, h: f32, col: u32, seed: i32) -> Bld {
    Bld { x, z, w, d, h, col: c(col), seed: seed as f32, kind: 2.0, win: [13.0, 17.0], rim: None, pulse: false }
}

/// A lamp of the light volume: place, colour, reach, strength.
pub struct Light(C3, C3, f32, f32);

#[derive(Default)]
pub struct City {
    pub s: Still,
    pub lights: Vec<Light>,
    /// the strings of bulbs over the market, from and to
    pub bulbs: Vec<[C3; 2]>,
}

fn spot(b: &Bld, side: Side, u: f32, y: f32, out: f32) -> C3 {
    match side {
        F => [b.x - b.w / 2.0 + u, y, b.z + b.d / 2.0 + out],
        R => [b.x + b.w / 2.0 + out, y, b.z + b.d / 2.0 - u],
        L => [b.x - b.w / 2.0 - out, y, b.z - b.d / 2.0 + u],
    }
}

impl City {
    fn light(&mut self, p: C3, col: C3, r: f32, k: f32) {
        self.lights.push(Light(p, col, r, k));
    }
    /// A flat piece on a wall. `u` runs left to right as you read it.
    #[allow(clippy::too_many_arguments)]
    fn on(&mut self, b: &Bld, side: Side, u: f32, y: f32, w: f32, h: f32, out: f32, col: C3, m: V4) {
        let p = spot(b, side, u, y, out / 2.0);
        self.s.boxm(p, if side == F { [w, h, out] } else { [out, h, w] }, col, m);
    }
    /// A sign in lights, centred on `u`, `y` its bottom.
    #[allow(clippy::too_many_arguments)]
    fn words(&mut self, b: &Bld, side: Side, s: &str, u: f32, y: f32, px: f32, out: f32, col: C3, k: f32, back: Option<u32>) {
        let w = (s.len() as f32 * 4.0 - 1.0) * px;
        if let Some(bk) = back {
            self.on(b, side, u, y - px * 1.6, w + px * 3.4, px * 8.2, out - 1.0, c(bk), PLAIN);
            for dy in [-px * 2.2, px * 6.4] {
                self.on(b, side, u, y + dy, w + px * 3.4, px * 0.6, out, col, [1.0, 1.7, 0.0, 4.0]);
            }
        }
        let seed = rnd(s.len() as i32, s.as_bytes()[0] as i32, 0);
        for (cx, r, n) in runs(s) {
            self.on(b, side, u - w / 2.0 + (cx + n / 2.0) * px, y + (4.0 - r) * px, n * px, px, out, col, [1.0, k, seed, 1.0]);
        }
    }
    /// A tall sign with the letters under each other, `y` its top.
    #[allow(clippy::too_many_arguments)]
    fn down(&mut self, b: &Bld, side: Side, s: &str, y: f32, px: f32, col: u32, back: u32) {
        // sticks out from the corner, so it reads from the street
        let k = if side == R { 1.0 } else { -1.0 };
        self.s.boxy([b.x + k * (b.w / 2.0 + 2.0), y - 10.0, b.z + b.d / 2.0 - 10.0], [5.0, 3.0, 3.0], c(0x50507a));
        let b = Bld { x: b.x + k * (b.w / 2.0 + px * 3.0 + 3.0), z: b.z + b.d / 2.0 - 14.0, w: 0.0, d: 8.0, ..*b };
        let (col, out) = (c(col), 3.0);
        let h = s.len() as f32 * px * 6.2 + px * 2.0;
        self.on(&b, F, 0.0, y - h, px * 6.0, h, out, c(back), PLAIN);
        for (du, dy, w, h) in [(0.0, -0.7 * px, px * 6.0, 0.7 * px), (0.0, -h, px * 6.0, 0.7 * px), (-px * 2.65, -h, 0.7 * px, h), (px * 2.65, -h, 0.7 * px, h)] {
            self.on(&b, F, du, y + dy, w, h, out + 0.9, col, [1.0, 1.8, 0.0, 4.0]);
        }
        for (i, ch) in s.chars().enumerate() {
            for (cx, r, n) in runs(&ch.to_string()) {
                self.on(&b, F, -1.5 * px + (cx + n / 2.0) * px, y - px * 1.6 - i as f32 * px * 6.2 - (r + 1.0) * px, n * px, px, out + 1.0, c(WHITE), [1.0, 2.4, rnd(i as i32, s.len() as i32, 0), 0.0]);
            }
        }
        let p = spot(&b, F, 0.0, y - h / 2.0, 16.0);
        self.light(p, col, 120.0, 1.1);
        self.light([p[0], y - h + 5.0, p[2]], col, 90.0, 0.6);
    }
    /// A tube of light around the top of something.
    #[allow(clippy::too_many_arguments)]
    fn rim(&mut self, [x, z, w, d]: [f32; 4], y: f32, col: u32, k: f32, anim: f32, th: f32) {
        for (dx, dz, w, d) in [(0.0, d / 2.0, w + th, th), (0.0, -d / 2.0, w + th, th), (w / 2.0, 0.0, th, d), (-w / 2.0, 0.0, th, d)] {
            self.s.glow([x + dx, y, z + dz], [w, th, d], c(col), k, 0.3, anim);
        }
    }
    fn shop(&mut self, b: &Bld, side: Side, name: &str, col: u32, wall: u32) {
        let (w, col, wall) = (if side == F { b.w } else { b.d }, c(col), c(wall));
        let len = name.len() as f32;
        self.on(b, side, w / 2.0, 0.0, w, 34.0, 1.5, wall, [7.0, 0.3, 0.0, 0.0]);
        self.on(b, side, w / 2.0, 0.0, w, 3.0, 2.6, mul(wall, 1.7), PLAIN);
        self.on(b, side, w / 2.0, 3.0, w - 10.0, 19.0, 2.2, c(0xffb050), [5.0, rnd(name.len() as i32, name.as_bytes()[1] as i32, 0), 0.0, 0.0]);
        // a striped awning
        let n = ((w / 9.0).round() as i32).max(4) | 1;
        let aw = (w - 4.0) / n as f32;
        for i in 0..n {
            let u = 2.0 + aw * (i as f32 + 0.5);
            let k = if i % 2 == 1 { c(WHITE) } else { col };
            self.on(b, side, u, 23.4, aw, 2.0, 8.4, k, PLAIN);
            self.on(b, side, u, 20.4, aw, 3.2, 8.8, mul(k, 0.8), PLAIN);
        }
        let px = ((w - 14.0) / (len * 4.0)).min(2.5);
        self.on(b, side, w / 2.0, 26.0, len * 4.0 * px + 6.0, 5.0 * px + 3.0, 2.6, c(0x120a24), PLAIN);
        self.words(b, side, name, w / 2.0, 27.5, px, 3.6, mix(col, c(WHITE), 0.25), 2.6, None);
        let n = (w / 60.0).ceil().max(1.0);
        for i in 0..n as i32 {
            let p = spot(b, side, w / n * (i as f32 + 0.5), 16.0, 20.0);
            self.light(p, mix(c(0xffa040), col, 0.35), 74.0, 0.75);
        }
    }
    // ---- on the roofs
    fn tower(&mut self, x: f32, y: f32, z: f32) {
        for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            self.s.boxy([x + a * 7.0, y, z + b * 7.0], [2.0, 14.0, 2.0], c(0x5a4a3a));
        }
        for (h, r0, r1, th, k) in [(13.0, 12.0, 12.0, 18.0, 0xb0602c), (17.0, 12.4, 12.4, 1.6, 0x4a2c20), (25.0, 12.4, 12.4, 1.6, 0x4a2c20), (31.0, 13.0, 1.0, 9.0, 0x7a3a24)] {
            self.s.tube([x, y + h, z], r0, r1, th, c(k), 20);
        }
    }
    fn garden(&mut self, x: f32, y: f32, z: f32, w: f32, d: f32) {
        self.s.boxy([x, y, z], [w, 2.0, d], c(0x1f8a4a));
        self.s.studs([x, y + 2.0, z], w, d, c(0x2aa85a), 8.0);
        for i in 0..4 {
            let (px, pz) = (x + (rnd(i, w as i32, 3) - 0.5) * (w - 14.0), z + (rnd(i, d as i32, 4) - 0.5) * (d - 14.0));
            let (lo, hi) = if i % 3 != 0 { (0x25b05c, 0x35cc6c) } else { (0xff8ad0, 0xffa8de) };
            self.s.boxy([px, y + 2.0, pz], [2.0, 7.0, 2.0], c(0x6a4a30));
            self.s.boxy([px, y + 8.0, pz], [12.0, 9.0, 12.0], c(lo));
            self.s.boxy([px, y + 16.0, pz], [7.0, 4.0, 7.0], c(hi));
        }
    }
    fn mast(&mut self, x: f32, y: f32, z: f32, h: f32) {
        self.s.boxy([x, y, z], [2.6, h, 2.6], c(0xb8c0d0));
        self.s.boxy([x, y + h * 0.45, z], [9.0, 1.4, 1.4], c(0xb8c0d0));
        self.s.glow([x, y + h, z], [4.0; 3], c(RED), 4.0, rnd(x as i32, z as i32, 0), 3.0);
    }
    fn vent(&mut self, x: f32, y: f32, z: f32) {
        self.s.boxy([x, y, z], [13.0, 8.0, 11.0], c(0xa0a8c0));
        self.s.tube([x, y + 8.0, z], 4.6, 4.6, 0.8, c(0x24283a), 20);
    }
    fn helipad(&mut self, x: f32, y: f32, z: f32) {
        self.s.boxy([x, y, z], [42.0, 3.0, 42.0], c(0x343a50));
        for (a, b, w, d) in [(0.0, 17.0, 36.0, 2.4), (0.0, -17.0, 36.0, 2.4), (17.0, 0.0, 2.4, 36.0), (-17.0, 0.0, 2.4, 36.0)] {
            self.s.glow([x + a, y + 3.0, z + b], [w, 0.8, d], c(GOLD), 1.4, 0.0, 0.0);
        }
    }
    fn bld(&mut self, b: Bld) -> Bld {
        self.s.block([b.x, 0.0, b.z], [b.w, b.h, b.d], b.col, [b.kind, b.seed, b.win[0], b.win[1]], mul(b.col, 0.7), true);
        let lip = mix(b.col, c(WHITE), 0.18);
        for (x, z, w, d) in [(0.0, b.d / 2.0 - 1.5, b.w + 3.0, 4.0), (0.0, -b.d / 2.0 + 1.5, b.w + 3.0, 4.0), (b.w / 2.0 - 1.5, 0.0, 4.0, b.d), (-b.w / 2.0 + 1.5, 0.0, 4.0, b.d)] {
            self.s.boxy([b.x + x, b.h - 1.0, b.z + z], [w, 6.0, d], lip);
        }
        if let Some(r) = b.rim {
            self.rim([b.x, b.z, b.w, b.d], b.h + 5.0, r, 2.2, if b.pulse { 4.0 } else { 0.0 }, 2.2);
        }
        b
    }
    /// A storey that dances like the bars of a music player.
    fn bars(&mut self, b: &Bld, y: f32, h: f32, col: u32, cw: f32, fh: f32) {
        self.s.block([b.x, y, b.z], [b.w - 4.0, h, b.d - 4.0], c(0x10123a), [4.0, b.seed / 16.0, cw, fh], c(0x181a4a), true);
        self.rim([b.x, b.z, b.w - 4.0, b.d - 4.0], y + h, col, 2.2, 4.0, 3.0);
    }
    fn lamp(&mut self, x: f32, z: f32, dir: f32, col: u32) {
        let (dark, col) = (c(0x3a3a55), c(col));
        self.s.boxy([x, 0.0, z], [5.0, 3.0, 5.0], dark);
        self.s.boxy([x, 3.0, z], [3.4, 5.0, 3.4], c(0x4a4a6a));
        self.s.boxy([x, 3.0, z], [2.2, 56.0, 2.2], dark);
        self.s.boxy([x + dir * 9.0, 57.0, z], [20.0, 2.2, 2.6], dark);
        self.s.glow([x + dir * 16.0, 55.0, z], [9.0, 2.2, 4.4], col, 3.4, 0.0, 0.0);
        self.light([x + dir * 16.0, 40.0, z], col, 74.0, 0.9);
        self.light([x + dir * 16.0, 6.0, z], col, 56.0, 0.55);
    }
    /// A market stall; `face` 1 looks right, -1 left.
    fn stall(&mut self, x: f32, z: f32, seed: usize, face: f32) {
        let col = c(PARTY[seed % 6]);
        let mut bx = |a: f32, b: f32, y: f32, w: f32, d: f32, h: f32, k: C3| self.s.boxy([x + face * b, y, z + a], [d, h, w], k);
        bx(0.0, 4.0, 0.0, 30.0, 8.0, 9.0, c(0x9a5a30));
        for (a, b) in [(-15.0, -9.0), (15.0, -9.0), (-15.0, 9.0), (15.0, 9.0)] {
            bx(a, b, 0.0, 1.6, 1.6, 33.0, c(0x5a3a2c));
        }
        for i in 0..6 {
            let k = if i % 2 == 1 { c(WHITE) } else { col };
            bx(-13.5 + i as f32 * 5.4, 0.0, 33.0, 5.4, 24.0, 2.0, k);
            bx(-13.5 + i as f32 * 5.4, 11.6, 29.4, 5.4, 1.0, 4.0, mul(k, 0.85));
        }
        for i in 0..5 {
            bx(-11.0 + i as f32 * 5.5, 4.0, 9.0, 4.4, 5.6, 2.4 + rnd(seed as i32, i, 0) * 3.0, c(PARTY[(seed * 3 + i as usize) % 6]));
        }
        self.s.glow([x + face * 5.0, 28.6, z], [4.0, 3.4, 4.0], c(0xffdc90), 3.0, 0.0, 0.0);
        self.light([x + face * 13.0, 20.0, z], c(0xffb050), 56.0, 1.1);
    }
    /// Leaves in courses of bricks, each a slightly different shade; `y0` is where they start.
    fn tree(&mut self, x: f32, z: f32, k: f32, seed: i32, leaf: u32, y0: f32) {
        let l = c(leaf);
        self.s.boxy([x, 0.0, z], [9.0 * k, 2.4, 9.0 * k], c(0x4a3a5a));
        self.s.boxy([x, 0.0, z], [3.6 * k, (y0 + 4.0) * k, 3.6 * k], c(0x7a4a2c));
        for (j, (n, up)) in [(4, 0.0), (4, 6.0), (3, 12.0), (2, 18.0), (1, 23.0)].into_iter().enumerate() {
            let s = if j % 2 == 1 { 5.6 * k } else { 6.0 * k };
            let h = if j < 4 { 6.0 * k } else { 4.6 * k };
            for i in 0..n {
                for q in 0..n {
                    if n == 4 && i % 3 == 0 && q % 3 == 0 && j == 0 {
                        continue;
                    }
                    let r = rnd(i + seed * 7, q + j as i32 * 5, seed);
                    let mid = (n - 1) as f32 / 2.0;
                    let (px, pz, y) = (x + (i as f32 - mid) * s, z + (q as f32 - mid) * s, y0 * k + up * k);
                    let g = mix(mul(l, 0.62 + r * 0.5), c(WHITE), if r > 0.8 { 0.2 } else { 0.0 });
                    self.s.boxy([px, y, pz], [s - 0.25, h, s - 0.25], g);
                    if n < 4 || i % 3 == 0 || q % 3 == 0 {
                        self.s.tube([px, y + h, pz], s * 0.3, s * 0.3, s * 0.2, g, 10);
                    }
                }
            }
        }
    }
    fn crate_(&mut self, x: f32, z: f32, s: f32, col: u32, y: f32) {
        self.s.boxy([x, y, z], [s; 3], c(col));
        self.s.studs([x, y + s, z], s, s, c(col), s / 2.0);
    }

    pub fn build() -> City {
        let mut m = City::default();
        m.left();
        m.right();
        m.headquarters();
        m.streets();
        m
    }
    fn left(&mut self) {
        let a = self.bld(b(-198.0, -140.0, 142.0, 116.0, 172.0, 0x5a1fb0, 11).rim(PINK).win(14.0, 17.0));
        self.shop(&a, F, "NIGHT LAB", PINK, 0x2a1060);
        self.shop(&a, R, "BREW", GOLD, 0x2a1060);
        self.down(&a, R, "POTIONS", 160.0, 3.1, CYAN, 0x0c1240);
        self.words(&a, F, "OPEN 24H", 71.0, 143.0, 3.0, 4.0, c(CYAN), 2.4, Some(0x0a0c38));
        self.bld(Bld { col: c(0x3a5cff), ..a.step(0.66, 34.0) }.rim(CYAN));
        self.mast(-215.0, 206.0, -150.0, 52.0);
        self.garden(-150.0, 177.0, -100.0, 34.0, 28.0);
        self.vent(-250.0, 177.0, -100.0);
        let a = self.bld(b(-196.0, -228.0, 128.0, 42.0, 168.0, 0x141a4a, 12));
        self.bars(&a, 168.0, 98.0, ACID, 12.0, 9.4);
        self.mast(-196.0, 266.0, -228.0, 50.0);
        let a = self.bld(b(-338.0, -150.0, 130.0, 130.0, 262.0, 0x0c4a8a, 13).kind(3.0).win(17.0, 14.0).rim(CYAN));
        self.shop(&a, F, "ARCADE", ACID, 0x0a2050);
        self.bld(a.step(0.7, 40.0).rim(PINK));
        self.helipad(-338.0, 302.0, -150.0);
        self.words(&a, F, "LUCKY", 100.0, 236.0, 2.2, 4.0, c(PINK), 2.4, Some(0x1a0c40));
        self.words(&a, F, "777", 100.0, 206.0, 4.0, 4.0, c(GOLD), 2.6, Some(0x1a0c40));
        self.light([-300.0, 226.0, -70.0], c(GOLD), 90.0, 0.9);
        let a = self.bld(b(-480.0, -150.0, 140.0, 130.0, 158.0, 0xa8243a, 14).rim(ORANGE));
        self.shop(&a, F, "NOODLES", RED, 0x40101c);
        self.tower(-500.0, 158.0, -130.0);
        self.garden(-445.0, 163.0, -120.0, 44.0, 40.0);
        self.down(&a, R, "GOOD", 150.0, 3.0, ORANGE, 0x30101c);
        let a = self.bld(b(-624.0, -160.0, 130.0, 130.0, 296.0, 0x4a2a9a, 15).kind(3.0).win(15.0, 15.0).rim(VIO));
        self.shop(&a, F, "BANK", GOLD, 0x241250);
        self.mast(-624.0, 296.0, -160.0, 44.0);
        let a = self.bld(b(-766.0, -150.0, 136.0, 130.0, 190.0, 0x0f6a72, 16).rim(ACID));
        self.shop(&a, F, "DELI", ACID, 0x08333a);
        self.tower(-770.0, 190.0, -130.0);
        let a = self.bld(b(-920.0, -160.0, 150.0, 130.0, 270.0, 0x8a2a8a, 17).rim(PINK));
        self.shop(&a, F, "CINEMA", PINK, 0x3a1040);
    }
    fn right(&mut self) {
        // a low club, so the big wheel shows over it
        let a = self.bld(b(192.0, -136.0, 130.0, 108.0, 92.0, 0xd0205c, 21).rim(CYAN).win(16.0, 19.0));
        self.shop(&a, F, "CLUB 88", CYAN, 0x4a0c3a);
        self.shop(&a, L, "CASINO", GOLD, 0x4a0c3a);
        for i in 0..9 {
            self.s.glow([135.0 + i as f32 * 14.0, 40.0, -80.6], [6.0, 6.0, 2.0], c(if i % 2 == 1 { GOLD } else { PINK }), 2.6, i as f32, 2.0);
        }
        // the screen on its roof
        for x in [150.0, 192.0, 234.0] {
            self.s.boxy([x, 92.0, -96.0], [4.0, 16.0, 4.0], c(0x4a4a70));
        }
        self.s.boxy([192.0, 104.0, -98.0], [126.0, 38.0, 6.0], c(0x151030));
        let (x, y, z, w, h) = (192.0, 107.5, -94.6, 116.0, 31.0);
        self.s.quad([[x - w / 2.0, y, z], [x + w / 2.0, y, z], [x + w / 2.0, y + h, z], [x - w / 2.0, y + h, z]], [0.0, 0.0, 1.0], [0.0; 3], w, h, [6.0, 1.0, 0.0, 0.0]);
        for (x, y, w, h) in [(192.0, 141.0, 128.0, 2.4), (192.0, 103.0, 128.0, 2.4), (129.0, 104.0, 2.4, 38.0), (255.0, 104.0, 2.4, 38.0)] {
            self.s.glow([x, y, -95.5], [w, h, 3.0], c(PINK), 2.4, 0.0, 4.0);
        }
        self.light([192.0, 122.0, -70.0], c(0x9a5cff), 110.0, 1.2);
        let a = self.bld(b(198.0, -228.0, 130.0, 42.0, 128.0, 0x1a3ab8, 22).rim(GOLD).win(12.0, 15.0));
        self.down(&a, L, "LOANS", 122.0, 3.0, PINK, 0x1a0c3a);
        self.tower(170.0, 128.0, -230.0);
        let a = self.bld(b(330.0, -146.0, 118.0, 124.0, 118.0, 0x14808e, 23).win(13.0, 16.0));
        self.bars(&a, 118.0, 92.0, ORANGE, 11.0, 9.4);
        self.shop(&a, F, "TACOS", ORANGE, 0x0a3440);
        self.down(&a, L, "INN", 206.0, 3.7, RED, 0x300c20);
        self.garden(315.0, 215.0, -120.0, 50.0, 40.0);
        self.tower(355.0, 215.0, -170.0);
        self.bld(Bld { pulse: true, ..b(462.0, -150.0, 126.0, 130.0, 284.0, 0x2a2fa8, 24).kind(4.0).win(13.0, 12.0).rim(PINK) });
        self.mast(462.0, 284.0, -150.0, 60.0);
        let a = self.bld(b(596.0, -150.0, 126.0, 130.0, 168.0, 0xc0601c, 25).rim(GOLD));
        self.shop(&a, F, "PIZZA", RED, 0x40200c);
        self.garden(580.0, 173.0, -110.0, 60.0, 40.0);
        self.down(&a, L, "JAZZ", 158.0, 3.4, CYAN, 0x101c3a);
        let a = self.bld(b(738.0, -160.0, 140.0, 130.0, 262.0, 0x7a1f9a, 26).kind(3.0).win(16.0, 14.0).rim(CYAN));
        self.shop(&a, F, "TOYS", CYAN, 0x300c40);
        let a = self.bld(b(894.0, -150.0, 150.0, 130.0, 200.0, 0x1c4aa0, 27).rim(ACID));
        self.shop(&a, F, "GARAGE", GOLD, 0x0c1c40);
        self.tower(880.0, 200.0, -130.0);
    }
    fn headquarters(&mut self) {
        let wall = |s: f32| [7.0, s, 0.0, 0.0];
        self.s.block([0.0, 0.0, -430.0], [292.0, 26.0, 158.0], c(0x4a28a8), wall(0.2), c(0x5a34c0), true);
        self.s.studs([0.0, 26.0, -358.0], 286.0, 12.0, c(0x5a34c0), 12.0);
        self.rim([0.0, -430.0, 292.0, 158.0], 24.0, ACID, 1.7, 4.0, 2.2);
        self.s.block([0.0, 26.0, -430.0], [256.0, 130.0, 130.0], c(0x22106a), wall(0.6), c(0x4a24a8), true);
        self.rim([0.0, -430.0, 256.0, 130.0], 156.0, ACID, 2.2, 4.0, 3.0);
        self.s.studs([0.0, 156.0, -400.0], 240.0, 60.0, c(0x4a24a8), 15.0);
        for s in [-1.0, 1.0] {
            // gold corner towers with flags
            let x = s * 132.0;
            self.s.block([x, 0.0, -366.0], [26.0, 170.0, 26.0], c(0xf0a020), wall(0.8), c(0xffc040), true);
            self.s.studs([x, 170.0, -366.0], 26.0, 26.0, c(0xffc040), 13.0);
            for i in 0..8 {
                self.s.glow([x, 20.0 + i as f32 * 18.0, -352.6], [12.0, 9.0, 1.0], c(if i % 2 == 1 { CYAN } else { PINK }), 1.9, i as f32, 2.0);
            }
            self.s.boxy([x, 172.0, -366.0], [2.4, 50.0, 2.4], c(0xd8dcf0));
            self.light([x, 70.0, -330.0], c(GOLD), 110.0, 0.8);
        }
        // the door
        self.s.glow([0.0, 0.0, -350.4], [40.0, 21.0, 1.0], c(0xffc060), 1.5, 0.0, 0.0);
        self.s.boxy([0.0, 0.0, -349.6], [1.6, 21.0, 1.6], c(0x2a1460));
        for s in [-1.0, 1.0] {
            self.s.boxy([s * 21.0, 0.0, -349.0], [3.0, 23.0, 3.0], c(0xffc040));
            self.s.boxy([s * 10.5, 13.0, -349.6], [18.0, 1.4, 1.4], c(0x2a1460));
            self.s.boxy([s * 3.0, 9.0, -349.0], [1.0, 4.0, 2.0], c(0xffc040));
            self.s.boxy([s * 32.0, 0.0, -344.0], [9.0, 7.0, 9.0], c(0x6a3aff));
            self.s.boxy([s * 32.0, 7.0, -344.0], [11.0, 10.0, 11.0], c(0x25b05c));
        }
        self.s.boxy([0.0, 21.0, -349.0], [46.0, 3.0, 3.4], c(0xffc040));
        self.light([0.0, 14.0, -330.0], c(0xffb050), 90.0, 1.0);
        self.light([0.0, 80.0, -330.0], c(0xff7a30), 190.0, 1.1);
        // a greenhouse on the left of it, like in the game
        let lx = -232.0;
        self.s.boxy([lx, 0.0, -400.0], [120.0, 8.0, 100.0], c(0x3a4a60));
        self.s.boxy([lx, 8.0, -400.0], [110.0, 5.0, 90.0], c(0x5a4028));
        for r in 0..4 {
            for k in 0..7 {
                let h = 9.0 + rnd(r, k, 0) * 9.0;
                let (x, z) = (lx - 45.0 + k as f32 * 15.0, -432.0 + r as f32 * 22.0);
                self.s.boxy([x, 13.0, z], [9.0, h, 9.0], c(0x1f8a3a));
                self.s.glow([x, 13.0 + h, z], [5.5, 4.0, 5.5], c(ACID), 0.9, 0.0, 0.0);
            }
        }
        let pane = c(0xdff4ff);
        for k in 0..6 {
            let x = lx - 54.0 + k as f32 * 21.6;
            for z in [-355.0, -445.0] {
                self.s.boxy([x, 8.0, z], [2.4, 40.0, 2.4], pane);
            }
            self.s.boxy([x, 58.0, -400.0], [2.4, 2.4, 4.0], pane);
        }
        for (y, z) in [(47.0, -355.0), (47.0, -445.0), (58.0, -400.0)] {
            self.s.boxy([lx, y, z], [112.0, 2.6, 2.6], pane);
        }
        for z in [-385.0, -415.0] {
            self.s.glow([lx, 44.0, z], [100.0, 2.0, 3.0], c(0xff6ae8), 2.6, 0.0, 0.0);
        }
        self.light([lx, 30.0, -380.0], c(0xff5ae0), 120.0, 1.4);
        self.light([lx, 20.0, -340.0], c(ACID), 90.0, 1.0);
        // and vats on the right
        let vx = 240.0;
        self.s.boxy([vx, 0.0, -400.0], [124.0, 8.0, 100.0], c(0x5a3a6a));
        for (dx, dz, h, g) in [(-38.0, -14.0, 78.0, 0xff4ac8), (4.0, 12.0, 62.0, 0x22d8ff), (42.0, -10.0, 70.0, 0xffb01f)] {
            let (x, z) = (vx + dx, -400.0 + dz);
            self.s.tube([x, 8.0, z], 19.0, 19.0, h, c(0xc8d0ec), 14);
            for i in 0..3 {
                self.s.tube([x, 14.0 + i as f32 * h * 0.33, z], 20.0, 20.0, 3.0, c(0x6a5090), 14);
            }
            self.s.tube([x, 8.0 + h, z], 19.0, 8.0, 12.0, c(0xe8ecff), 14);
            self.s.tubem([x, 20.0 + h, z], 5.0, 5.0, 4.0, c(g), 10, [1.0, 2.0, 0.0, 0.0]);
            self.s.glow([x, 18.0, z + 19.0], [5.0, h * 0.66, 3.0], c(g), 2.6, 0.0, 4.0);
            self.light([x, 40.0, z + 40.0], c(g), 90.0, 1.1);
        }
        // the far skyline behind everything
        for i in 0..46i32 {
            let s = if i % 2 == 1 { 1.0 } else { -1.0 };
            let (x, z) = (s * (190.0 + (i >> 1) as f32 * 47.0 + rnd(i, 1, 0) * 24.0), -600.0 - rnd(i, 2, 0) * 340.0);
            let (h, w) = (150.0 + rnd(i, 3, 0) * 210.0 + i.min(14) as f32 * 5.0, 54.0 + rnd(i, 4, 0) * 40.0);
            let col = [0x4a1f9a, 0x1f3ab0, 0x8a1f7a, 0x14708a, 0x5a2ac0][i as usize % 5];
            let mut a = b(x, z, w, 54.0, h, col, 60 + i).kind(if i % 7 == 3 { 4.0 } else if i % 3 == 0 { 3.0 } else { 2.0 }).win(10.0, 13.0);
            if i % 2 == 0 {
                a = a.rim(PARTY[i as usize % 6]);
            }
            self.bld(a);
            if i % 3 == 0 {
                self.mast(x, h, z, 40.0);
            }
        }
        for i in 0..7 {
            let col = [0x5a1f9a, 0x8a1f7a, 0x2f3ab0][i as usize % 3];
            self.bld(b(-126.0 + i as f32 * 42.0, -760.0 - (i % 2) as f32 * 40.0, 40.0, 40.0, 96.0 + rnd(i, 8, 0) * 50.0, col, 90 + i).win(9.0, 12.0));
        }
    }
    fn streets(&mut self) {
        for z in [-96.0, -166.0, -236.0] {
            self.lamp(-54.0, z, 1.0, 0xff9a5a);
            self.lamp(54.0, z, -1.0, 0xff9a5a);
        }
        for x in [-560, -400, -240, -100, 100, 240, 400, 560] {
            self.lamp(x as f32, -49.5, if x < 0 { 1.0 } else { -1.0 }, if x % 80 != 0 { 0xffc070 } else { 0xff8ad0 });
        }
        for (s, z, k) in [(-1.0, -112.0, 0), (-1.0, -150.0, 2), (-1.0, -196.0, 4), (1.0, -112.0, 3), (1.0, -150.0, 1), (1.0, -200.0, 5)] {
            self.stall(s * 92.0, z, k, -s);
        }
        let (green, pink) = (0x2ac060, 0xff6ac0);
        let trees = [(-94.0, -232.0, green, 13.0), (94.0, -234.0, pink, 13.0), (-275.0, -50.0, pink, 40.0), (-134.0, -50.0, green, 40.0), (136.0, -50.0, pink, 40.0), (282.0, -50.0, green, 40.0), (-460.0, -50.0, green, 40.0), (470.0, -50.0, pink, 40.0), (-150.0, -336.0, green, 13.0), (156.0, -336.0, pink, 13.0)];
        for (i, (x, z, l, y)) in trees.into_iter().enumerate() {
            self.tree(x, z, if y > 20.0 { 0.9 } else { 0.95 + rnd(i as i32, 3, 0) * 0.1 }, i as i32, l, y);
        }
        for s in [-1.0, 1.0] {
            for i in 0..3 {
                let i = i as f32;
                self.bulbs.push([[s * 54.0, 52.0, -96.0 - i * 70.0], [s * 122.0, 62.0, -110.0 - i * 60.0]]);
            }
        }
        for z in [-96.0, -166.0, -236.0] {
            self.bulbs.push([[-54.0, 56.0, z], [54.0, 56.0, z]]);
        }
        for x in [-330.0, -200.0, 205.0, 350.0] {
            self.s.tube([x, 0.0, -49.5], 2.8, 2.4, 8.0, c(RED), 20);
            self.s.boxy([x, 5.0, -49.5], [7.0, 2.6, 2.6], c(0xffd040));
            self.s.tube([x, 8.0, -49.5], 2.8, 1.0, 3.0, c(0xffd040), 20);
        }
        for (x, z) in [(-142.0, -77.0), (160.0, -77.0)] {
            self.crate_(x, z, 7.0, 0xc07838, 0.0);
            self.crate_(x + 8.0, z, 7.0, 0xd89048, 0.0);
            self.crate_(x + 4.0, z, 6.0, 0xe0a050, 8.4);
        }
        // the crew's own corner: crates and barrels
        for (x, z, s, k, y) in [(-268.0, 70.0, 24.0, 0xd86a14, 0.0), (-296.0, 66.0, 22.0, 0x1f8a48, 0.0), (-272.0, 70.0, 19.0, 0xe0a428, 24.0), (214.0, 66.0, 26.0, 0x6a2ac8, 0.0), (240.0, 74.0, 22.0, 0xc83068, 0.0), (222.0, 70.0, 19.0, 0x1a88d0, 26.0)] {
            self.crate_(x, z, s, k, y);
        }
        for (x, z, k) in [(-238.0, 84.0, 0x3ae06a), (186.0, 90.0, 0xff5ac0), (-290.0, 92.0, 0x22c8ff), (262.0, 96.0, 0xffb01f)] {
            let k = c(k);
            self.s.tube([x, 0.0, z], 7.5, 7.5, 19.0, k, 12);
            for y in [5.0, 13.0] {
                self.s.tube([x, y, z], 7.9, 7.9, 1.6, mul(k, 0.5), 12);
            }
            self.s.tubem([x, 19.0, z], 5.0, 5.0, 0.8, c(ACID), 12, [1.0, 2.4, 0.0, 4.0]);
            self.light([x, 26.0, z + 6.0], c(ACID), 50.0, 0.7);
        }
        for (x, k) in [(-300.0, 0xffb0e0), (-120.0, 0xffb0e0), (0.0, 0xffe0c0), (120.0, 0xb0e4ff), (300.0, 0xb0e4ff)] {
            self.light([x, 40.0, 170.0], c(k), 150.0, 0.5);
        }
    }
}

/// The light volume: where it is, how big, and how many cells. `COLS` slices lie next to each other in its picture.
pub const VMIN: C3 = [-430.0, 0.0, -480.0];
pub const VSIZE: C3 = [860.0, 340.0, 680.0];
pub const VN: [usize; 3] = [96, 40, 76];
pub const COLS: usize = 10;
pub const ROWS: usize = 8;

/// All that light, worked out once into a small picture of the air: colour, and in alpha how closed-in a spot is.
pub fn bake(m: &City) -> Vec<u8> {
    let [nx, ny, nz] = VN;
    let cell = [0, 1, 2].map(|i| VSIZE[i] / VN[i] as f32);
    let mut out = vec![[0f32; 3]; nx * ny * nz];
    for Light(p, col, r, k) in &m.lights {
        let lo = [0, 1, 2].map(|i| ((p[i] - r - VMIN[i]) / cell[i]).floor().max(0.0) as usize);
        let hi = [0, 1, 2].map(|i| ((p[i] + r - VMIN[i]) / cell[i]).ceil().min(VN[i] as f32 - 1.0) as i32);
        for a in lo[2] as i32..=hi[2] {
            for b in lo[1] as i32..=hi[1] {
                for q in lo[0] as i32..=hi[0] {
                    let at = [q, b, a];
                    let d2: f32 = (0..3).map(|i| (VMIN[i] + (at[i] as f32 + 0.5) * cell[i] - p[i]).powi(2)).sum();
                    let d = d2.sqrt() / r;
                    if d < 1.0 {
                        let w = k * (1.0 - d) * (1.0 - d) * 1.5;
                        let o = &mut out[(a as usize * ny + b as usize) * nx + q as usize];
                        (0..3).for_each(|i| o[i] += col[i] * w);
                    }
                }
            }
        }
    }
    let mut occ = vec![0f32; nx * ny * nz];
    for s in &m.s.solids {
        // (halves round up, also below zero)
        let cut = |i: usize, v: f32| ((v - VMIN[i]) / cell[i] + 0.5).floor().clamp(0.0, VN[i] as f32) as usize;
        for a in cut(2, s[2])..cut(2, s[5]) {
            for b in cut(1, s[1])..cut(1, s[4]) {
                for q in cut(0, s[0])..cut(0, s[3]) {
                    occ[(a * ny + b) * nx + q] = 1.0;
                }
            }
        }
    }
    for (st, len) in [(1, nx), (nx, ny), (nx * ny, nz), (1, nx), (nx, ny), (nx * ny, nz)] {
        occ = (0..occ.len()).map(|i| {
            let p = i / st % len;
            (occ[i] * 2.0 + if p > 0 { occ[i - st] } else { occ[i] } + if p < len - 1 { occ[i + st] } else { occ[i] }) / 4.0
        }).collect();
    }
    let wide = COLS * nx;
    let mut by = vec![0u8; wide * ROWS * ny * 4];
    for (i, (o, a)) in out.iter().zip(&occ).enumerate() {
        let (q, b, s) = (i % nx, i / nx % ny, i / nx / ny);
        let at = ((s / COLS * ny + b) * wide + s % COLS * nx + q) * 4;
        (0..3).for_each(|k| by[at + k] = ((o[k] / 6.0).sqrt() * 255.0).min(255.0) as u8);
        by[at + 3] = (a * 255.0).min(255.0) as u8;
    }
    by
}

