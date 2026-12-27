//! The 3D toy-brick renderer: builds lit, studded plastic parts into meshes, plus the crew figures.
//! Game space is (x, y) on the ground with y pointing down the screen; here that is X and Z, and Y is height.
use crate::defs::*;
use crate::render::*;
use macroquad::prelude::*;
use std::cell::RefCell;

pub type T = Affine3A;
/// One stud is this many world units.
const STUD: f32 = 9.0;
/// Light grid cell size and count.
const LC: f32 = 200.0;
const LG: usize = (WW / LC) as usize + 1;

pub fn at(x: f32, y: f32, h: f32) -> T {
    Affine3A::from_translation(vec3(x, h, y))
}
/// Turn around the up axis the way the 2D game does (clockwise on screen).
pub fn yaw(t: &T, a: f32) -> T {
    *t * Affine3A::from_rotation_y(-a)
}
/// Move inside the current frame.
pub fn mv(t: &T, x: f32, y: f32, h: f32) -> T {
    *t * Affine3A::from_translation(vec3(x, h, y))
}
/// Swing something hanging down forward (+) or back (-).
pub fn pitch(t: &T, a: f32) -> T {
    *t * Affine3A::from_rotation_z(a)
}
pub fn roll(t: &T, a: f32) -> T {
    *t * Affine3A::from_rotation_x(a)
}
pub fn scl(t: &T, s: f32) -> T {
    *t * Affine3A::from_scale(Vec3::splat(s))
}
pub fn scl_h(t: &T, s: f32) -> T {
    *t * Affine3A::from_scale(vec3(1.0, s, 1.0))
}

#[derive(Clone, Copy, PartialEq)]
pub enum Mat {
    Plain,
    Studs,
    Glow,
}

/// Set while a tile is made for the Low graphics: the camera's tilt.
static TILE_TILT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(u32::MAX);
pub fn bake_for(tilt: Option<f32>) {
    TILE_TILT.store(tilt.map_or(u32::MAX, f32::to_bits), std::sync::atomic::Ordering::Relaxed);
}
/// Can the camera see a surface at `o` that faces `n`? For a tile: can it from any place it may be used from?
pub fn toward(eye: Vec3, n: Vec3, o: Vec3) -> bool {
    let b = TILE_TILT.load(std::sync::atomic::Ordering::Relaxed);
    if b == u32::MAX {
        return n.dot(eye - o) > 0.0;
    }
    // the camera only slides about, so it is always south of what it sees (half a view of 0.31 either way, and some room)
    let (far, near) = (1.0 / (f32::from_bits(b) - 0.38).max(0.1).tan(), 1.0 / (f32::from_bits(b) + 0.38).tan());
    n.x.abs() * 1.8 + n.y + (n.z * far).max(n.z * near) > 0.001
}

/// Mesh builder. Solid parts go to `v`, see-through ones to `a` (drawn afterwards, in order).
pub struct M {
    pub v: Vec<Vertex>,
    pub a: Vec<Vertex>,
    pub eye: Vec3,
    env: [f32; 3],
    fog: Option<Vec<f32>>,
    lights: Vec<Vec<(Vec2, f32, [f32; 3])>>,
    /// 0 by day, 1 at deep night
    pub night: f32,
    /// how strongly the lamps shine: like `night`, but the tiles of low.rs are worked out for day and night both
    lamp: f32,
    /// draw everything see-through with this opacity
    pub alpha: f32,
    /// white (or red) flash mixed into every part
    pub tint: (f32, Color),
    /// Set while drawing plain city scenery: it still shows, in gray, where nobody has explored.
    /// Everything else (gangs, buildings, crew) stays hidden there.
    pub scenery: bool,
    /// Set while drawing marks on the ground: they follow the hills.
    pub drape: bool,
    /// Leave out bricks smaller than this and make round things rougher (0: draw everything).
    pub rough: f32,
}

impl M {
    /// For models shown inside the interface: even light, no fog.
    pub fn studio(eye: Vec3) -> M {
        M { v: vec![], a: vec![], eye, env: [1.12; 3], fog: None, lights: vec![], night: 0.5, lamp: 0.5, alpha: 1.0, tint: (0.0, WHITE), scenery: false, drape: false, rough: 0.0 }
    }
    pub fn world(eye: Vec3, dark: f32, fog: Vec<f32>) -> M {
        let n = (dark / 0.6).clamp(0.0, 1.0);
        let mix = |a: f32, b: f32| a + (b - a) * n;
        M {
            v: Vec::with_capacity(200_000),
            a: Vec::with_capacity(20_000),
            eye,
            env: [mix(1.02, 0.64), mix(1.04, 0.70), mix(1.08, 0.92)],
            fog: Some(fog),
            lights: vec![vec![]; LG * LG],
            night: n,
            lamp: n,
            alpha: 1.0,
            tint: (0.0, WHITE),
            scenery: false,
            drape: false,
            rough: 0.0,
        }
    }
    /// One tile of scenery for the Low graphics (low.rs), by day or by night. `night` is what lamps and windows go by.
    /// `v` and `a` are lists to use again.
    pub fn tile(eye: Vec3, night: f32, dark: bool, v: Vec<Vertex>, a: Vec<Vertex>) -> M {
        let mut m = M::live(eye, if dark { 0.6 } else { 0.0 }, v, a);
        m.night = night;
        m.env = if dark { [0.64, 0.70, 0.92] } else { [1.02, 1.04, 1.08] };
        m
    }
    /// What moves on Low graphics. There is no fog to look up, and after dark it is a little lighter, since fewer lamps
    /// are counted.
    pub fn live(eye: Vec3, dark: f32, v: Vec<Vertex>, a: Vec<Vertex>) -> M {
        let n = (dark / 0.6).clamp(0.0, 1.0);
        let mix = |a: f32, b: f32| a + (b - a) * n;
        M { v, a, eye, env: [mix(1.02, 0.80), mix(1.04, 0.84), mix(1.08, 1.0)], fog: Some(vec![]), lights: vec![vec![]; LG * LG], night: n, lamp: n, alpha: 1.0, tint: (0.0, WHITE), scenery: false, drape: false, rough: 0.0 }
    }
    /// How strongly the lamps shine, 0 by day.
    pub fn lamp(&self) -> f32 {
        self.lamp
    }
    pub fn light(&mut self, x: f32, y: f32, r: f32, col: Color, k: f32) {
        let k = k * (0.25 + 0.75 * self.lamp);
        let lo = |v: f32| ((v / LC).floor().max(0.0) as usize).min(LG - 1);
        for gy in lo(y - r)..=lo(y + r) {
            for gx in lo(x - r)..=lo(x + r) {
                self.lights[gy * LG + gx].push((vec2(x, y), r, [col.r * k, col.g * k, col.b * k]));
            }
        }
    }
    /// How hidden a spot is: 0 in sight, about 1 never explored.
    pub fn fog_at(&self, x: f32, y: f32) -> f32 {
        let Some(f) = self.fog.as_ref().filter(|f| !f.is_empty()) else { return 0.0 };
        let (fx, fy) = ((x / CELL - 0.5).clamp(0.0, GN as f32 - 1.001), (y / CELL - 0.5).clamp(0.0, GN as f32 - 1.001));
        let (ix, iy) = (fx as usize, fy as usize);
        let (u, v) = (fx - ix as f32, fy - iy as f32);
        let g = |x: usize, y: usize| f[y * GN + x];
        (g(ix, iy) * (1.0 - u) + g(ix + 1, iy) * u) * (1.0 - v) + (g(ix, iy + 1) * (1.0 - u) + g(ix + 1, iy + 1) * u) * v
    }
    fn hidden(&self, fog: f32) -> bool {
        fog > 0.97 && !self.scenery
    }
    /// How gray a spot is: 0 explored, 1 never explored.
    fn gray(fog: f32) -> f32 {
        ((fog - 0.5) * 2.0).clamp(0.0, 1.0)
    }
    fn lit(&self, p: Vec3) -> [f32; 3] {
        let mut l = self.env;
        if !self.lights.is_empty() {
            let gx = ((p.x / LC).max(0.0) as usize).min(LG - 1);
            let gy = ((p.z / LC).max(0.0) as usize).min(LG - 1);
            for (c, r, col) in &self.lights[gy * LG + gx] {
                // light pools fade with height too
                let d = ((p.x - c.x).powi(2) + (p.z - c.y).powi(2) + (p.y * 0.8).powi(2)).sqrt();
                if d < *r {
                    let k = (1.0 - d / r).powi(2) * 1.5;
                    for i in 0..3 {
                        l[i] += col[i] * k;
                    }
                }
            }
        }
        l
    }
    fn shade(n: Vec3) -> f32 {
        0.60 + 0.52 * n.dot(vec3(-0.478, 0.765, 0.431)).max(0.0)
    }
    fn color(&self, c: Color, l: &[f32; 3], sh: f32, fog: f32, glow: bool) -> [u8; 4] {
        let (tk, tc) = self.tint;
        let c = Color::new(c.r + (tc.r - c.r) * tk, c.g + (tc.g - c.g) * tk, c.b + (tc.b - c.b) * tk, c.a);
        let v = |v: f32, l: f32| if glow { v * 1.1 } else { v * l * sh * 1.13 };
        let (r, g, b) = (v(c.r, l[0]), v(c.g, l[1]), v(c.b, l[2]));
        // seen before: darker. Never explored: colour drains out, leaving a gray city.
        let (dim, u) = (fog.min(0.5), Self::gray(fog));
        let lum = (r * 0.30 + g * 0.59 + b * 0.11).min(1.0);
        // a little lift after dark, so it stays readable
        let ash = if glow { lum * 0.30 } else { lum * (0.45 + 0.40 * self.night) } + 0.04 + 0.03 * self.night;
        let out = |v: f32, haze: f32| {
            let v = v * (1.0 - dim) + haze * dim;
            ((v + (ash - v) * u).clamp(0.0, 1.0) * 255.0) as u8
        };
        [out(r, 0.022), out(g, 0.03), out(b, 0.045), ((c.a * self.alpha).clamp(0.0, 1.0) * 255.0) as u8]
    }
    /// The final colour of one corner of a surface facing `n`, for meshes that push their own vertices.
    pub fn paint(&self, p: Vec3, col: Color, n: Vec3) -> [u8; 4] {
        self.color(col, &self.lit(p), Self::shade(n), self.fog_at(p.x, p.z), false)
    }
    #[cfg_attr(feature = "clip", track_caller)]
    fn put(&mut self, p: [Vec3; 4], uv: [Vec2; 4], col: [u8; 4]) {
        #[cfg(feature = "clip")]
        crate::clip::note(p, col);
        let out = if col[3] < 255 { &mut self.a } else { &mut self.v };
        for i in 0..4 {
            out.push(Vertex { position: p[i], uv: uv[i], color: col, normal: Vec4::ZERO });
        }
    }
    #[cfg_attr(feature = "clip", track_caller)]
    fn face(&mut self, p: [Vec3; 4], n: Vec3, col: Color, l: &[f32; 3], fog: f32, mat: Mat) {
        let mid = (p[0] + p[2]) * 0.5;
        if !toward(self.eye, n, mid) {
            return;
        }
        let c = self.color(col, l, Self::shade(n), fog, mat == Mat::Glow);
        let uv = if mat == Mat::Studs {
            let (w, d) = (((p[1] - p[0]).length() / STUD).round().max(1.0), ((p[3] - p[0]).length() / STUD).round().max(1.0));
            [vec2(0.0, 0.0), vec2(w, 0.0), vec2(w, d), vec2(0.0, d)]
        } else {
            [vec2(0.02, 0.02); 4]
        };
        self.put(p, uv, c);
    }
    /// A box centred on (x, y) standing on height h.
    #[cfg_attr(feature = "clip", track_caller)]
    pub fn part(&mut self, t: &T, x: f32, y: f32, h: f32, sx: f32, sy: f32, sh: f32, col: Color, mat: Mat) {
        if self.rough > 0.0 && sx.max(sy).max(sh) < self.rough {
            return;
        }
        let c = t.transform_point3(vec3(x, h + sh / 2.0, y));
        let fog = self.fog_at(c.x, c.z);
        if self.hidden(fog) {
            return;
        }
        let ax = t.transform_vector3(vec3(sx / 2.0, 0.0, 0.0));
        let ay = t.transform_vector3(vec3(0.0, sh / 2.0, 0.0));
        let az = t.transform_vector3(vec3(0.0, 0.0, sy / 2.0));
        let l = self.lit(c);
        let side = if mat == Mat::Studs { Mat::Plain } else { mat };
        let (nx, ny, nz) = (ax.normalize_or_zero(), ay.normalize_or_zero(), az.normalize_or_zero());
        self.face([c + ay - ax - az, c + ay + ax - az, c + ay + ax + az, c + ay - ax + az], ny, col, &l, fog, mat);
        self.face([c - ay - ax - az, c - ay + ax - az, c - ay + ax + az, c - ay - ax + az], -ny, col, &l, fog, side);
        for (a, n, b) in [(ax, nx, az), (-ax, -nx, az), (az, nz, ax), (-az, -nz, ax)] {
            self.face([c + a - b + ay, c + a + b + ay, c + a + b - ay, c + a - b - ay], n, col, &l, fog, side);
        }
    }
    /// Smooth plastic box.
    #[cfg_attr(feature = "clip", track_caller)]
    pub fn b(&mut self, t: &T, x: f32, y: f32, h: f32, sx: f32, sy: f32, sh: f32, col: Color) {
        self.part(t, x, y, h, sx, sy, sh, col, Mat::Plain);
    }
    /// Box with studs on top.
    #[cfg_attr(feature = "clip", track_caller)]
    pub fn s(&mut self, t: &T, x: f32, y: f32, h: f32, sx: f32, sy: f32, sh: f32, col: Color) {
        self.part(t, x, y, h, sx, sy, sh, col, Mat::Studs);
    }
    /// Glowing box (neon, lamps, lit windows).
    #[cfg_attr(feature = "clip", track_caller)]
    pub fn e(&mut self, t: &T, x: f32, y: f32, h: f32, sx: f32, sy: f32, sh: f32, col: Color) {
        self.part(t, x, y, h, sx, sy, sh, col, Mat::Glow);
    }
    /// Upright cylinder (or cone, with a smaller top radius).
    #[cfg_attr(feature = "clip", track_caller)]
    pub fn cone(&mut self, t: &T, x: f32, y: f32, h: f32, r0: f32, r1: f32, sh: f32, col: Color, mat: Mat) {
        let c = t.transform_point3(vec3(x, h + sh / 2.0, y));
        let fog = self.fog_at(c.x, c.z);
        if self.hidden(fog) {
            return;
        }
        let l = self.lit(c);
        let n = if self.rough > 0.0 { 6 } else { 10 };
        let pt = |i: usize, r: f32, hh: f32| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            t.transform_point3(vec3(x + a.cos() * r, hh, y + a.sin() * r))
        };
        let top = t.transform_point3(vec3(x, h + sh, y));
        let up = t.transform_vector3(vec3(0.0, 1.0, 0.0)).normalize_or_zero();
        for i in 0..n {
            let (a0, a1, b0, b1) = (pt(i, r0, h), pt(i + 1, r0, h), pt(i, r1, h + sh), pt(i + 1, r1, h + sh));
            let am = (i as f32 + 0.5) / n as f32 * std::f32::consts::TAU;
            let nn = t.transform_vector3(vec3(am.cos(), (r0 - r1) / sh.max(0.1), am.sin())).normalize_or_zero();
            self.face([b0, b1, a1, a0], nn, col, &l, fog, mat);
            if r1 > 0.05 {
                self.face([top, b0, b1, b1], up, col, &l, fog, mat);
            }
        }
    }
    #[cfg_attr(feature = "clip", track_caller)]
    pub fn cyl(&mut self, t: &T, x: f32, y: f32, h: f32, r: f32, sh: f32, col: Color) {
        self.cone(t, x, y, h, r, r, sh, col, Mat::Plain);
    }
    /// Low-poly ball centred at height h.
    #[cfg_attr(feature = "clip", track_caller)]
    pub fn ball(&mut self, t: &T, x: f32, y: f32, h: f32, r: f32, col: Color, mat: Mat) {
        let c = t.transform_point3(vec3(x, h, y));
        let fog = self.fog_at(c.x, c.z);
        if self.hidden(fog) {
            return;
        }
        let l = self.lit(c);
        let (la, lo) = if self.rough > 0.0 { (3, 5) } else { (5, 8) };
        let dir = |i: usize, j: usize| {
            let p = i as f32 / la as f32 * std::f32::consts::PI;
            let a = j as f32 / lo as f32 * std::f32::consts::TAU;
            vec3(p.sin() * a.cos(), p.cos(), p.sin() * a.sin())
        };
        for i in 0..la {
            for j in 0..lo {
                let d = [dir(i, j), dir(i, j + 1), dir(i + 1, j + 1), dir(i + 1, j)];
                let n = t.transform_vector3(d[0] + d[1] + d[2] + d[3]).normalize_or_zero();
                let p = d.map(|d| t.transform_point3(vec3(x, h, y) + d * r));
                // the culling test needs a point on the face, which p[0]..p[2] gives
                self.face(p, n, col, &l, fog, mat);
            }
        }
    }
    /// Gable roof with the ridge running along x.
    #[cfg_attr(feature = "clip", track_caller)]
    pub fn gable(&mut self, t: &T, x: f32, y: f32, h: f32, sx: f32, sy: f32, sh: f32, col: Color, end: Color) {
        let p = |dx: f32, dy: f32, hh: f32| t.transform_point3(vec3(x + dx * sx / 2.0, h + hh, y + dy * sy / 2.0));
        let c = p(0.0, 0.0, sh / 2.0);
        let fog = self.fog_at(c.x, c.z);
        if self.hidden(fog) {
            return;
        }
        let l = self.lit(c);
        let nn = |v: Vec3| t.transform_vector3(v).normalize_or_zero();
        let (a, b) = (p(-1.0, 0.0, sh), p(1.0, 0.0, sh));
        self.face([a, b, p(1.0, 1.0, 0.0), p(-1.0, 1.0, 0.0)], nn(vec3(0.0, sy / 2.0, sh)), col, &l, fog, Mat::Studs);
        self.face([a, b, p(1.0, -1.0, 0.0), p(-1.0, -1.0, 0.0)], nn(vec3(0.0, sy / 2.0, -sh)), col, &l, fog, Mat::Studs);
        self.face([b, p(1.0, 1.0, 0.0), p(1.0, -1.0, 0.0), p(1.0, -1.0, 0.0)], nn(Vec3::X), end, &l, fog, Mat::Plain);
        self.face([a, p(-1.0, 1.0, 0.0), p(-1.0, -1.0, 0.0), p(-1.0, -1.0, 0.0)], nn(-Vec3::X), end, &l, fog, Mat::Plain);
    }
    /// A bar between two points in the local frame.
    #[cfg_attr(feature = "clip", track_caller)]
    pub fn bar(&mut self, t: &T, a: (f32, f32, f32), b: (f32, f32, f32), w: f32, col: Color, mat: Mat) {
        let (p, q) = (vec3(a.0, a.2, a.1), vec3(b.0, b.2, b.1));
        let d = q - p;
        let len = d.length();
        if len < 0.01 {
            return;
        }
        let rot = Quat::from_rotation_arc(Vec3::Y, d / len);
        let f = *t * Affine3A::from_rotation_translation(rot, p);
        self.part(&f, 0.0, 0.0, 0.0, w, w, len, col, mat);
    }

    // ----- flat things on the ground -----

    /// Ground slab from (x, y), lit per corner so light pools look smooth.
    #[cfg_attr(feature = "clip", track_caller)]
    pub fn ground(&mut self, x: f32, y: f32, w: f32, d: f32, h: f32, col: Color, studs: bool, step: f32) {
        let (nx, ny) = ((w / step).ceil().max(1.0) as usize, (d / step).ceil().max(1.0) as usize);
        let (dx, dy) = (w / nx as f32, d / ny as f32);
        let mut row: Vec<[u8; 4]> = vec![];
        let sh = Self::shade(Vec3::Y);
        let mut grid: Vec<Vec<[u8; 4]>> = vec![];
        for j in 0..=ny {
            row.clear();
            for i in 0..=nx {
                let p = vec3(x + i as f32 * dx, h, y + j as f32 * dy);
                let l = self.lit(p);
                let f = self.fog_at(p.x, p.z);
                row.push(self.color(col, &l, sh, f, false));
            }
            grid.push(row.clone());
        }
        let k = 1.0 / STUD;
        for j in 0..ny {
            for i in 0..nx {
                let (x0, y0) = (x + i as f32 * dx, y + j as f32 * dy);
                #[cfg(feature = "clip")]
                crate::clip::note([(0.0, 0.0), (dx, 0.0), (dx, dy), (0.0, dy)].map(|o| vec3(x0 + o.0, h, y0 + o.1)), grid[j][i]);
                let out = if col.a < 1.0 { &mut self.a } else { &mut self.v };
                for (u, v) in [(0, 0), (1, 0), (1, 1), (0, 1)] {
                    let p = vec3(x0 + u as f32 * dx, h, y0 + v as f32 * dy);
                    let uv = if studs { vec2(p.x * k, p.z * k) } else { vec2(0.02, 0.02) };
                    out.push(Vertex { position: p, uv, color: grid[j + v][i + u], normal: Vec4::ZERO });
                }
            }
        }
    }
    fn flat(&mut self, p: [Vec3; 4], cols: [Color; 4]) {
        for i in 0..4 {
            let fog = self.fog_at(p[i].x, p[i].z);
            let mut p = p;
            if self.drape {
                p[i].y += crate::areas::lift(p[i].x, p[i].z);
            }
            let mut c = cols[i];
            let f = if self.scenery {
                let (u, l) = (Self::gray(fog), (c.r * 0.30 + c.g * 0.59 + c.b * 0.11) * 0.5);
                c = Color::new(c.r + (l - c.r) * u, c.g + (l - c.g) * u, c.b + (l - c.b) * u, c.a);
                1.0 - fog * 0.5
            } else {
                1.0 - fog
            };
            self.a.push(Vertex { position: p[i], uv: vec2(0.02, 0.02), color: Color::new(c.r, c.g, c.b, c.a * f).into(), normal: Vec4::ZERO });
        }
    }
    /// See-through quad on the ground.
    pub fn decal(&mut self, p: [(f32, f32); 4], h: f32, col: Color) {
        self.flat(p.map(|p| vec3(p.0, h, p.1)), [col; 4]);
    }
    /// A reflection on wet ground: bright at the near end of the light, fading towards the camera.
    pub fn streak(&mut self, x: f32, y: f32, w: f32, len: f32, h: f32, col: Color) {
        let off = Color::new(col.r, col.g, col.b, 0.0);
        let mid = y + len * 0.22;
        for s in [-1.0, 1.0] {
            let p = |dx: f32, yy: f32| vec3(x + s * dx, h, yy);
            self.flat([p(0.0, y), p(w / 2.0, y), p(w / 2.0, mid), p(0.0, mid)], [off, off, off, col]);
            self.flat([p(0.0, mid), p(w / 2.0, mid), p(w / 2.0, y + len), p(0.0, y + len)], [col, off, off, off]);
        }
    }
    /// Lightning: lifts all the light in the scene for a moment.
    pub fn flash(&mut self, k: f32) {
        for (e, a) in self.env.iter_mut().zip([0.75, 0.85, 1.0]) {
            *e += a * k;
        }
    }
    /// Filled circle, solid to the edge or fading out.
    pub fn disc(&mut self, x: f32, y: f32, r: f32, h: f32, col: Color, fade: bool) {
        // big ones get rings, so fog edges and fades stay round
        let (n, rings) = if r > 150.0 { (48, (r / 110.0).ceil().min(10.0) as usize) } else if r < 14.0 { (12, 1) } else { (24, 1) };
        let shade = |q: usize| if fade { Color::new(col.r, col.g, col.b, col.a * (1.0 - q as f32 / rings as f32)) } else { col };
        for i in 0..n {
            let a = |k: usize| k as f32 / n as f32 * std::f32::consts::TAU;
            let p = |k: usize, q: usize| vec3(x + a(k).cos() * r * q as f32 / rings as f32, h, y + a(k).sin() * r * q as f32 / rings as f32);
            for q in 0..rings {
                self.flat([p(i, q), p(i, q + 1), p(i + 1, q + 1), p(i + 1, q)], [shade(q), shade(q + 1), shade(q + 1), shade(q)]);
            }
        }
    }
    /// Circle outline from angle a0, covering `part` of a turn; `dash` leaves gaps.
    pub fn arc(&mut self, x: f32, y: f32, r: f32, w: f32, h: f32, col: Color, a0: f32, part: f32, dash: bool) {
        let n = ((r * 0.4).clamp(20.0, 96.0) * part).ceil().max(1.0) as usize;
        for i in 0..n {
            if dash && i % 2 == 1 {
                continue;
            }
            let a = |k: usize| a0 + k as f32 / n as f32 * part * std::f32::consts::TAU;
            let p = |k: usize, rr: f32| vec3(x + a(k).cos() * rr, h, y + a(k).sin() * rr);
            self.flat([p(i, r - w / 2.0), p(i + 1, r - w / 2.0), p(i + 1, r + w / 2.0), p(i, r + w / 2.0)], [col; 4]);
        }
    }
    pub fn ring(&mut self, x: f32, y: f32, r: f32, w: f32, h: f32, col: Color) {
        self.arc(x, y, r, w, h, col, 0.0, 1.0, false);
    }
    /// Line on the ground.
    pub fn line(&mut self, a: (f32, f32), b: (f32, f32), w: f32, h: f32, col: Color) {
        let d = vec2(b.0 - a.0, b.1 - a.1);
        let n = d.normalize_or_zero().perp() * w / 2.0;
        self.decal([(a.0 - n.x, a.1 - n.y), (b.0 - n.x, b.1 - n.y), (b.0 + n.x, b.1 + n.y), (a.0 + n.x, a.1 + n.y)], h, col);
    }
    /// Rectangle outline on the ground.
    pub fn frame(&mut self, x: f32, y: f32, w: f32, d: f32, th: f32, h: f32, col: Color) {
        for (a, b) in [((x, y), (x + w, y)), ((x + w, y), (x + w, y + d)), ((x + w, y + d), (x, y + d)), ((x, y + d), (x, y))] {
            self.line(a, b, th, h, col);
        }
    }
    /// The shadow a box with this footprint and height throws up and to the right.
    pub fn shadow(&mut self, x: f32, y: f32, w: f32, d: f32, hgt: f32) {
        if self.fog.is_none() {
            return;
        }
        let k = 0.34 * (1.0 - self.night * 0.45);
        let (dx, dy) = (hgt * 0.55, -hgt * 0.4);
        let (x0, y0, x1, y1) = (x, y, x + w, y + d);
        let c = Color::new(0.0, 0.0, 0.02, k);
        self.decal([(x0, y1), (x0, y0), (x0 + dx, y0 + dy), (x1 + dx, y0 + dy)], 2.6, c);
        self.decal([(x0, y1), (x1 + dx, y0 + dy), (x1 + dx, y1 + dy), (x1, y1)], 2.6, c);
    }

    /// Send everything to the GPU.
    pub fn flush(&mut self, tex: &Texture2D) {
        for (i, list) in [&self.v, &self.a].into_iter().enumerate() {
            // see-through parts test depth but leave it alone, so overlapping shadows and smoke never flicker
            depth_writes(i == 0);
            for ch in list.chunks(3200) {
                let mut idx: Vec<u16> = Vec::with_capacity(ch.len() / 4 * 6);
                for q in 0..(ch.len() / 4) as u16 {
                    let o = q * 4;
                    idx.extend_from_slice(&[o, o + 1, o + 2, o, o + 2, o + 3]);
                }
                draw_mesh(&Mesh { vertices: ch.to_vec(), indices: idx, texture: Some(tex.clone()) });
            }
        }
        depth_writes(true);
        self.v.clear();
        self.a.clear();
    }
}

/// Draw what's queued, then switch depth writing for what comes next.
fn depth_writes(on: bool) {
    unsafe {
        get_internal_gl().flush();
        miniquad::gl::glDepthMask(on as _);
    }
}

/// One stud on a plate, tiled over every studded surface. The corner is plain so smooth parts can share it.
pub fn make_studs() -> Texture2D {
    let n = 64usize;
    let mut px = vec![0u8; n * n * 4];
    for y in 0..n {
        for x in 0..n {
            let (u, v) = ((x as f32 + 0.5) / n as f32 - 0.5, (y as f32 + 0.5) / n as f32 - 0.5);
            let d = (u * u + v * v).sqrt();
            let base = 0.885;
            let mut k = base;
            // drop shadow up and to the right of the stud
            let ds = ((u - 0.05).powi(2) + (v + 0.05).powi(2)).sqrt();
            if ds < 0.33 {
                k = base * 0.80;
            }
            if d < 0.30 {
                k = 0.95;
            }
            if d > 0.25 && d < 0.30 {
                // rim catches the light on the lower left
                k = if v - u > 0.0 { 1.0 } else { 0.80 };
            }
            let i = (y * n + x) * 4;
            let b = (k * 255.0) as u8;
            px[i] = b;
            px[i + 1] = b;
            px[i + 2] = b;
            px[i + 3] = 255;
        }
    }
    let tex = Texture2D::from_rgba8(n as u16, n as u16, &px);
    let id = tex.raw_miniquad_id();
    unsafe {
        let gl = get_internal_gl();
        gl.quad_context.texture_set_wrap(id, miniquad::TextureWrap::Repeat, miniquad::TextureWrap::Repeat);
        gl.quad_context.texture_generate_mipmaps(id);
        gl.quad_context.texture_set_min_filter(id, miniquad::FilterMode::Linear, miniquad::MipmapFilterMode::Linear);
        gl.quad_context.texture_set_mag_filter(id, miniquad::FilterMode::Linear);
    }
    tex
}

// ---------- small shared props ----------

pub fn tree(m: &mut M, x: f32, y: f32, r: f32, seed: f32) {
    let t = yaw(&at(x, y, 2.0), seed);
    m.shadow(x - r * 0.5, y - r * 0.5, r, r, r * 3.0);
    match biome() {
        1 => {
            // saguaro
            let g = c(0x4a8a42);
            m.b(&t, 0.0, 0.0, 0.0, r * 0.7, r * 0.7, r * 3.2, g);
            m.b(&t, r * 0.75, 0.0, r * 1.2, r * 0.9, r * 0.45, r * 0.45, g);
            m.b(&t, r * 1.0, 0.0, r * 1.2, r * 0.45, r * 0.45, r * 1.1, lighten(g, 0.06));
            m.b(&t, -r * 0.7, 0.0, r * 0.9, r * 0.8, r * 0.4, r * 0.4, g);
            m.b(&t, -r * 0.95, 0.0, r * 0.9, r * 0.4, r * 0.4, r * 1.3, lighten(g, 0.06));
            m.b(&t, 0.0, 0.0, r * 3.2, r * 0.3, r * 0.3, r * 0.2, c(0xff7ab8));
        }
        2 => {
            // pine with snowy tiers
            m.b(&t, 0.0, 0.0, 0.0, r * 0.4, r * 0.4, r, c(0x5a4030));
            for k in 0..3 {
                let w = r * (2.0 - k as f32 * 0.55);
                let h = r * (0.8 + k as f32 * 0.95);
                m.b(&t, 0.0, 0.0, h, w, w, r * 0.7, c(0x24573c));
                m.s(&t, 0.0, 0.0, h + r * 0.7, w * 0.86, w * 0.86, r * 0.2, c(0xeef4fa));
            }
        }
        3 => {
            // palm
            for k in 0..5 {
                m.b(&t, k as f32 * r * 0.10, 0.0, k as f32 * r * 0.65, r * 0.38, r * 0.38, r * 0.66, if k % 2 == 0 { c(0x8a6a3a) } else { c(0x7a5a30) });
            }
            for j in 0..7 {
                let f = mv(&t, r * 0.45, 0.0, r * 3.25);
                let a = j as f32 * 0.9;
                let f = yaw(&f, a);
                m.bar(&f, (0.0, 0.0, 0.0), (r * 1.0, 0.0, r * 0.25), r * 0.28, c(0x3fa048), Mat::Plain);
                m.bar(&f, (r * 1.0, 0.0, r * 0.25), (r * 1.7, 0.0, -r * 0.4), r * 0.24, c(0x2f8a3a), Mat::Plain);
            }
            m.b(&t, r * 0.3, r * 0.2, r * 2.95, r * 0.3, r * 0.3, r * 0.3, c(0x6b4a2a));
        }
        _ => {
            m.b(&t, 0.0, 0.0, 0.0, r * 0.45, r * 0.45, r * 1.5, c(0x6b4a30));
            m.s(&t, 0.0, 0.0, r * 1.2, r * 1.9, r * 1.9, r * 1.1, c(0x2c6e38));
            m.s(&t, r * 0.12, -r * 0.1, r * 2.3, r * 1.35, r * 1.35, r * 0.8, c(0x358243));
            m.s(&t, -r * 0.45, r * 0.55, r * 1.6, r * 0.9, r * 0.9, r * 0.9, c(0x3d914c));
        }
    }
}

/// Just the car body, standing at `t`.
pub fn car_t(m: &mut M, t: &T, col: Color) {
    let dark = c(0x15171b);
    for (wx, wy) in [(-9.5, -7.4), (9.5, -7.4), (-9.5, 7.4), (9.5, 7.4)] {
        m.b(t, wx, wy, 0.0, 6.4, 2.6, 6.0, dark);
        m.b(t, wx, wy * 1.04, 1.8, 2.6, 2.6, 2.6, c(0x9aa1a8));
    }
    m.b(t, 0.0, 0.0, 2.6, 33.0, 15.0, 5.4, col);
    m.s(t, 11.0, 0.0, 8.0, 10.0, 13.6, 0.8, lighten(col, 0.05));
    let glass = c(0x243240);
    m.b(t, -2.0, 0.0, 8.0, 17.0, 12.8, 5.2, glass);
    m.b(t, -2.0, 0.0, 13.2, 14.0, 12.0, 1.2, col);
    for s in [-1.0, 1.0] {
        m.e(t, 16.6, s * 5.2, 4.6, 0.8, 3.0, 2.0, c(0xfff3c0));
        m.e(t, -16.6, s * 5.2, 4.6, 0.8, 3.0, 1.8, c(0xe03030));
    }
    m.b(t, 16.7, 0.0, 2.8, 0.8, 13.0, 1.4, c(0xb0b8c0));
    m.b(t, -16.7, 0.0, 2.8, 0.8, 13.0, 1.4, c(0xb0b8c0));
}

/// A car on the street at height h, with a ground shadow and headlight beams.
pub fn car(m: &mut M, x: f32, y: f32, h: f32, a: f32, col: Color, lights: bool) {
    car_s(m, x, y, h, a, col, lights, 1.0, 0.0);
}
/// The same at scale k, leaning by `lean` (parked with two wheels on the kerb).
pub fn car_s(m: &mut M, x: f32, y: f32, h: f32, a: f32, col: Color, lights: bool, k: f32, lean: f32) {
    m.disc(x, y, 21.0 * k, 0.7 + h, Color::new(0.0, 0.0, 0.0, 0.45), true);
    car_t(m, &scl(&roll(&yaw(&at(x, y, h), a), lean), k), col);
    if lights && m.night > 0.1 {
        let (ca, sa) = (a.cos(), a.sin());
        let p = |f: f32, s: f32| (x + ca * f - sa * s, y + sa * f + ca * s);
        let k = 0.16 * m.night;
        let n = Color::new(1.0, 0.95, 0.7, k);
        let z = Color::new(1.0, 0.95, 0.7, 0.0);
        let q = [p(17.0, -5.0), p(17.0, 5.0), p(82.0, 20.0), p(82.0, -20.0)].map(|p| vec3(p.0, 3.0, p.1));
        m.flat(q, [n, n, z, z]);
    }
}

#[cfg_attr(feature = "clip", track_caller)]
pub fn crate_box(m: &mut M, t: &T, x: f32, y: f32, h: f32, s: f32, col: Color) {
    m.b(t, x, y, h, s, s, s, col);
    let e = darken(col, 0.25);
    m.b(t, x, y, h + s * 0.82, s * 1.06, s * 1.06, s * 0.21, e);
    m.b(t, x, y, h, s * 1.06, s * 1.06, s * 0.16, e);
}

pub fn flag(m: &mut M, t: &T, x: f32, y: f32, h: f32, pole: f32, col: Color, time: f32) {
    m.b(t, x, y, h, 1.8, 1.8, pole, c(0xb8c0c8));
    m.ball(t, x, y, h + pole + 1.0, 1.8, c(0xffcf4a), Mat::Plain);
    for k in 0..4 {
        let w = (time * 4.0 - k as f32 * 0.9).sin() * (0.5 + k as f32 * 0.7);
        m.b(t, x + 3.6 + k as f32 * 5.0, y + w, h + pole - 12.0, 5.2, 1.2, 11.0, if k % 2 == 0 { col } else { darken(col, 0.12) });
    }
}

// ---------- crew figures ----------

pub struct Body {
    pub shirt: Color,
    pub pants: Color,
    pub skin: Color,
    pub sleeve: Color,
    pub shoe: Color,
}
/// Where someone is in their stride: how far the right leg is forward, and how fast it is getting there (that one
/// bends its knee). A plain number does for people who hardly move.
#[derive(Clone, Copy, Default)]
pub struct Step {
    pub s: f32,
    pub c: f32,
}
impl Step {
    pub fn new(phase: f32, size: f32) -> Step {
        Step { s: phase.sin() * size, c: phase.cos() * size }
    }
}
impl From<f32> for Step {
    fn from(s: f32) -> Step {
        Step { s, c: 0.0 }
    }
}
/// Arm angles: 0 hangs down, about 1.57 points straight ahead.
#[derive(Clone, Copy, Default)]
pub struct Pose {
    pub walk: Step,
    pub right: f32,
    pub left: f32,
    /// upper body: leaning forward, and turned at the waist
    pub lean: f32,
    pub twist: f32,
}

/// A toy figure facing +x, feet at height 0, with knees, elbows and a waist. Returns the frames of the right and left
/// hands, and of the upper body: whatever is worn above the belt goes in that one, at the heights it has standing up.
pub fn figure(m: &mut M, t: &T, b: &Body, p: &Pose) -> (T, T, T) {
    let sw = p.walk.s * 0.75;
    // the hips sink as the legs spread, so the foot on the ground stays on the ground
    let hips = 13.0 * sw.cos();
    for (s, a, up) in [(1.0, sw, p.walk.c), (-1.0, -sw, -p.walk.c)] {
        let bend = up.max(0.0) * 1.0;
        let hip = pitch(&mv(t, 0.0, s * 3.1, hips), a + bend * 0.5);
        m.b(&hip, 0.0, 0.0, -6.8, 5.8, 5.8, 6.8, b.pants);
        let knee = pitch(&mv(&hip, 0.0, 0.0, -6.5), -bend);
        m.b(&knee, 0.0, 0.0, -6.5, 5.6, 5.6, 6.7, b.pants);
        m.b(&knee, 0.5, 0.0, -6.5, 7.2, 6.2, 2.4, b.shoe);
    }
    // the shoulders turn against the hips
    let t = &mv(&pitch(&yaw(&mv(t, 0.0, 0.0, hips), p.twist + p.walk.s * 0.16), -p.lean), 0.0, 0.0, -13.0);
    m.b(t, 0.0, 0.0, 13.0, 6.2, 12.4, 13.0, b.shirt);
    let mut hands = [*t, *t];
    for (i, (s, a)) in [(1.0, p.right), (-1.0, p.left)].iter().enumerate() {
        let sh = pitch(&mv(t, 0.0, s * 9.0, 25.0), *a);
        m.b(&sh, 0.0, 0.0, -6.8, 5.4, 5.2, 7.8, b.sleeve);
        // an arm that points at something is straight, one that swings is not
        let bend = (0.12 + p.walk.s.abs().max(p.walk.c.abs()) * 0.75) * (1.0 - a / 1.1).clamp(0.0, 1.0);
        let elbow = pitch(&mv(&sh, 0.0, 0.0, -6.4), bend);
        m.b(&elbow, 0.0, 0.0, -5.6, 5.2, 5.0, 5.8, b.skin);
        hands[i] = mv(&elbow, 0.0, 0.0, -5.6);
    }
    // head with a simple face
    m.b(t, 0.0, 0.0, 26.0, 4.0, 4.0, 1.4, darken(b.skin, 0.12));
    m.cone(t, 0.0, 0.0, 27.0, 4.6, 4.9, 1.4, b.skin, Mat::Plain);
    m.cyl(t, 0.0, 0.0, 28.4, 4.9, 6.0, b.skin);
    m.cone(t, 0.0, 0.0, 34.4, 4.9, 4.2, 1.2, b.skin, Mat::Plain);
    let ink = c(0x17130f);
    for s in [-1.0, 1.0] {
        m.b(t, 4.6, s * 1.8, 31.2, 1.0, 1.2, 2.0, ink);
        m.b(t, 4.5, s * 1.9, 28.9, 1.0, 1.4, 0.8, ink);
    }
    m.b(t, 4.7, 0.0, 28.5, 1.0, 3.0, 0.8, ink);
    (hands[0], hands[1], *t)
}

/// Gun held in a hand frame (the hand's "down" is the way the arm points).
fn gun(m: &mut M, hand: &T, len: f32, col: Color, flash: f32) {
    m.b(hand, 1.0, 0.0, -len, 2.4, 2.2, len + 2.0, col);
    m.b(hand, -2.0, 0.0, -2.0, 5.0, 2.0, 2.6, darken(col, 0.2));
    if flash > 0.0 {
        m.ball(hand, 1.0, 0.0, -len - 3.0, 3.6, c(0xfff0a0), Mat::Glow);
    }
}
fn hammer(m: &mut M, hand: &T, len: f32, head: f32) {
    m.b(hand, len / 2.0 - 4.0, 0.0, -1.5, len, 2.0, 2.0, c(0x6b4a2a));
    m.b(hand, len - 4.0, 0.0, -head / 2.0 - 0.5, head * 0.8, head * 0.8, head * 1.4, c(0x8a939e));
}

pub const SKINS: [u32; 4] = [0xe8bd94, 0xc99a74, 0x8d5a3b, 0xf1d0b0];

/// How far a blow is: (0 to 1 raised, 0 to 1 landed).
fn blow(lk: &UnitLook) -> (f32, f32) {
    let ease = |p: f32| p * p * (3.0 - 2.0 * p);
    let p = 1.0 - (lk.swing / 0.25).clamp(0.0, 1.0);
    (ease((p / 0.28).min(1.0)), ease(((p - 0.28) / 0.6).clamp(0.0, 1.0)))
}
/// Melee arm: raised over the head, then slammed down.
fn swing_arm(lk: &UnitLook, step: f32) -> f32 {
    let rest = 0.5 - step * 0.3;
    if lk.swing > 0.0 {
        let (up, down) = blow(lk);
        rest + (2.9 - rest) * up - down * 2.3
    } else {
        rest
    }
}
/// What the upper body does in a fight and on the move: (lean, twist).
fn effort(lk: &UnitLook) -> (f32, f32) {
    let run = 0.13 * lk.run;
    if lk.swing > 0.0 {
        // wind up, then put the shoulder into it
        let (up, k) = blow(lk);
        (run - 0.12 * up + 0.42 * k, 0.45 * up - 0.85 * k)
    } else {
        // a shot kicks, a hit knocks back
        (run - 1.1 * lk.flash.min(0.1) - 1.6 * lk.hurt.max(0.0), lk.look)
    }
}

// what people do when they have nothing to do
pub const STRETCH: u8 = 1;
pub const PHONE: u8 = 2;
pub const DANCE: u8 = 3;
pub const WAVE: u8 = 4;
pub const CHEER: u8 = 5;
/// knocked out
pub const LIMP: u8 = 6;
/// Put a pose into one of these, `k` 0 to 1 of the way through. Returns how high they hop.
pub fn act(p: &mut Pose, (what, k): (u8, f32), time: f32) -> f32 {
    if what == 0 {
        return 0.0;
    }
    // ease in and out
    let e = if what == LIMP { 1.0 } else { (k.min(1.0 - k) * 6.0).clamp(0.0, 1.0) };
    let e = e * e * (3.0 - 2.0 * e);
    let (beat, side) = ((time * 7.0).sin(), (time * 3.5).sin());
    let (right, left, lean, twist, hop) = match what {
        STRETCH => (2.95, 2.95, -0.16, 0.12 * side, 0.0),
        PHONE => (0.2, 1.35, 0.1, -0.15, 0.0),
        DANCE => (1.5 + 0.9 * beat, 1.5 - 0.9 * beat, 0.06 * beat, 0.5 * side, 1.6 * beat.abs()),
        WAVE => (0.1, 2.7 + 0.3 * beat, 0.0, 0.1, 0.0),
        CHEER => (2.7 + 0.3 * beat, 2.7 - 0.3 * beat, -0.08, 0.15 * side, 5.0 * (time * 7.0).sin().max(0.0)),
        _ => (2.3, 1.9, -0.1, 0.2, 0.0),
    };
    let to = |v: &mut f32, w: f32| *v += (w - *v) * e;
    to(&mut p.right, right);
    to(&mut p.left, left);
    to(&mut p.lean, lean);
    to(&mut p.twist, twist);
    if what == DANCE {
        p.walk = Step { s: 0.22 * side * e, c: 0.0 };
    }
    hop * e
}

/// Any crew member or leader standing at `t` (already placed and turned).
pub fn unit(m: &mut M, t: &T, ut: UT, f: usize, lk: &UnitLook, time: f32, id: u32) {
    let fc = FAC[f].c;
    let fd = FAC[f].d;
    let stride = Step::new(lk.walk * 0.22, lk.run);
    let step = stride.s;
    if ut == UT::Chem {
        leader_fig(m, t, leader(), stride, lk, time, None);
        return;
    }
    let k = ut.d().r / 10.0;
    let k = 0.55 + k * 0.5;
    let t = &scl(t, k);
    let skin = c(SKINS[(id % 4) as usize]);
    let black = c(0x1b1b1f);
    let jean = [c(0x2b3550), c(0x33343a), c(0x4a3f33)][(id % 3) as usize];
    let aim = if lk.flash > 0.0 { 1.75 } else { 1.5 };
    // a gun hangs low until there is someone to point it at
    let aim = 0.35 - step * 0.35 + (aim - 0.35 + step * 0.35) * lk.alert.clamp(0.0, 1.0);
    let (lean, twist) = effort(lk);
    let mut b = Body { shirt: lighten(fd, 0.08), pants: jean, skin, sleeve: fd, shoe: black };
    match ut {
        UT::Biker => {
            // chunky dirt bike with the rider on it
            let dk = c(0x22252a);
            for wx in [-15.0, 15.0] {
                let w = roll(&mv(t, wx, 0.0, 6.5), std::f32::consts::FRAC_PI_2);
                m.cyl(&w, 0.0, 0.0, -2.0, 6.8, 4.0, c(0x121315));
                m.cyl(&w, 0.0, 0.0, -2.3, 3.0, 4.6, c(0x9aa1a8));
                // spokes, so you can see it roll
                let w = pitch(&mv(t, wx, 0.0, 6.5), -lk.walk / 6.8);
                m.b(&w, 0.0, 0.0, -4.9, 1.2, 4.9, 9.8, c(0x7c838a));
                m.b(&w, 0.0, 0.0, -0.6, 9.8, 4.9, 1.2, c(0x7c838a));
            }
            m.b(t, 0.0, 0.0, 6.0, 20.0, 5.0, 6.0, dk);
            m.b(t, 4.0, 0.0, 11.0, 12.0, 6.0, 5.0, fc);
            m.b(t, -8.0, 0.0, 11.0, 13.0, 5.6, 2.6, black);
            m.bar(t, (13.0, 0.0, 7.0), (9.0, 0.0, 21.0), 2.4, c(0xb0b8c0), Mat::Plain);
            m.b(t, 9.0, 0.0, 20.0, 2.4, 15.0, 2.0, dk);
            m.e(t, 13.0, 0.0, 15.0, 2.0, 4.0, 3.6, c(0xfff3c0));
            m.bar(t, (-4.0, 4.0, 6.0), (-17.0, 5.0, 9.0), 2.2, c(0xb0b8c0), Mat::Plain);
            b.pants = black;
            b.shirt = c(0x26282d);
            b.sleeve = fd;
            let r = mv(t, -5.0, 0.0, 3.5);
            // seated: legs forward
            for s in [-1.0, 1.0] {
                let hip = pitch(&mv(&r, 0.0, s * 4.4, 13.0), 1.0);
                m.b(&hip, 0.0, 0.0, -11.0, 5.0, 5.0, 11.0, b.pants);
            }
            let up = mv(&pitch(&mv(&r, 0.0, 0.0, 12.0), -0.12 - 0.2 * lk.run - (lean - 0.13 * lk.run) * 0.6), 0.0, 0.0, -13.0);
            m.b(&up, 0.0, 0.0, 12.0, 6.2, 12.0, 13.0, b.shirt);
            m.b(&up, -3.3, 0.0, 15.0, 0.6, 8.0, 7.0, fc);
            let swing = if lk.swing > 0.0 { swing_arm(lk, 0.0) } else { 1.25 };
            for (s, a) in [(1.0, swing), (-1.0, 1.25)] {
                let sh = pitch(&mv(&up, 0.0, s * 8.6, 24.0), a);
                m.b(&sh, 0.0, 0.0, -11.0, 5.0, 5.0, 12.0, b.sleeve);
                if s > 0.0 && lk.swing > 0.0 {
                    for j in 0..6 {
                        m.b(&sh, (time * 40.0 + j as f32).sin() * 1.5, 0.0, -14.0 - j as f32 * 3.0, 2.0, 2.0, 2.4, c(0xb8c0c8));
                    }
                }
            }
            m.cyl(&up, 0.0, 0.0, 25.5, 6.0, 8.0, fc);
            m.cone(&up, 0.0, 0.0, 33.5, 6.0, 4.0, 1.8, fc, Mat::Plain);
            m.b(&up, 4.6, 0.0, 28.5, 3.2, 8.6, 3.4, c(0x101216));
        }
        UT::Enforcer => {
            b.shirt = fd;
            b.pants = c(0x2c2f35);
            let a = if lk.swing > 0.0 { swing_arm(lk, 0.0) } else { 1.0 };
            let mut p = Pose { walk: stride, right: a, left: step * 0.6, lean, twist };
            let hop = act(&mut p, lk.act, time);
            let (r, _, t) = figure(m, &mv(t, 0.0, 0.0, hop), &b, &p);
            let t = &t;
            m.b(t, 0.0, 0.0, 14.5, 8.4, 13.0, 10.5, c(0x3a3f47));
            m.b(t, 4.4, 0.0, 17.0, 0.6, 8.0, 5.0, fc);
            m.b(t, -4.4, 0.0, 17.0, 0.6, 8.0, 5.0, fc);
            for s in [-1.0, 1.0] {
                m.b(t, 0.0, s * 9.2, 22.5, 7.4, 6.8, 4.2, c(0x4a515b));
            }
            m.cyl(t, 0.0, 0.0, 29.4, 5.8, 5.4, c(0x2f3338));
            m.cone(t, 0.0, 0.0, 34.8, 5.8, 3.8, 1.8, c(0x2f3338), Mat::Plain);
            m.b(t, 4.6, 0.0, 30.4, 2.8, 8.0, 2.4, c(0x101114));
            hammer(m, &r, 24.0, 9.0);
        }
        _ => {
            let coat = match ut {
                UT::Medic => c(0xe6eaee),
                UT::Sniper => c(0x45543a),
                UT::Cop => c(0x27386e),
                UT::Swat => c(0x2a2f37),
                UT::Spy => c(0x1d2026),
                UT::Engineer => c(0xe08a20),
                _ => lighten(fd, 0.08),
            };
            b.shirt = coat;
            b.sleeve = darken(coat, 0.08);
            match ut {
                UT::Cop => b.pants = c(0x1a2548),
                UT::Swat | UT::Spy => b.pants = c(0x17191d),
                UT::Medic => b.pants = c(0xc8d0d8),
                UT::Sniper => b.pants = c(0x353f2b),
                _ => {}
            }
            let (ra, la) = match ut {
                UT::Shooter | UT::Cop | UT::Spy => (aim, step * 0.8),
                UT::Sniper | UT::Swat => (aim, (aim - 0.1).max(0.3)),
                UT::Firebug => (if lk.swing > 0.0 || lk.flash > 0.0 { 2.8 } else { 1.1 }, step * 0.8),
                UT::Thug => (swing_arm(lk, step), step * 0.8),
                _ => (0.8 - step * 0.3, step * 0.8),
            };
            let mut p = Pose { walk: stride, right: ra, left: la, lean, twist };
            let hop = act(&mut p, lk.act, time);
            let (r, l, t) = figure(m, &mv(t, 0.0, 0.0, hop), &b, &p);
            let t = &t;
            if lk.act.0 == PHONE {
                m.e(&l, 1.2, 0.0, -3.0, 1.0, 2.6, 4.4, c(0x9fe0ff));
            }
            // gang colours: a band across the chest and back
            m.b(t, 0.0, 0.0, 15.0, 6.6, 12.7, 2.2, fc);
            let blk = c(0x15171a);
            match ut {
                UT::Shooter => {
                    gun(m, &r, 7.0, blk, lk.flash);
                    m.b(t, -0.4, 0.0, 33.4, 10.2, 10.2, 2.4, black);
                    m.b(t, -5.0, 0.0, 29.0, 1.2, 8.0, 5.0, black);
                }
                UT::Sniper => {
                    gun(m, &r, 22.0, blk, lk.flash);
                    m.b(&r, 3.4, 0.0, -10.0, 2.4, 2.4, 7.0, c(0x2a2e33));
                    m.cyl(t, 0.0, 0.0, 33.0, 7.6, 1.0, c(0x4a5a3a));
                    m.cyl(t, 0.0, 0.0, 34.0, 5.4, 2.8, c(0x4a5a3a));
                }
                UT::Firebug => {
                    m.cyl(&r, 0.0, 0.0, -6.0, 2.0, 6.0, c(0x2d8a3a));
                    let fl = 2.6 + (time * 20.0 + id as f32).sin().abs() * 1.8;
                    m.ball(&r, 0.0, 0.0, -8.5, fl, c(0xffa030), Mat::Glow);
                    m.ball(&r, 0.0, 0.0, -8.5, fl * 0.55, c(0xffee90), Mat::Glow);
                    m.b(t, 4.6, 0.0, 28.2, 1.6, 8.0, 3.4, fc);
                    m.cyl(t, 0.0, 0.0, 33.6, 5.2, 2.6, c(0x8a3a1a));
                }
                UT::Cop => {
                    gun(m, &r, 7.0, blk, lk.flash);
                    m.b(t, 3.4, -3.2, 20.5, 0.8, 2.6, 2.8, c(0xe0b020));
                    m.cyl(t, 0.0, 0.0, 33.8, 5.6, 2.2, c(0x16234a));
                    m.cyl(t, 0.0, 0.0, 36.0, 6.6, 1.8, c(0x1d2d5e));
                    m.b(t, 5.4, 0.0, 33.8, 3.6, 8.0, 0.9, c(0x0b1022));
                    m.b(t, 6.0, 0.0, 35.2, 0.9, 2.2, 2.2, c(0xe0b020));
                }
                UT::Swat => {
                    gun(m, &r, 14.0, blk, lk.flash);
                    let sh = mv(t, 12.0, -6.0, 4.0);
                    m.part(&sh, 0.0, 0.0, 0.0, 1.6, 14.0, 24.0, Color::new(0.7, 0.82, 0.95, 0.55), Mat::Plain);
                    m.b(&sh, 0.9, 0.0, 14.0, 0.6, 10.0, 4.0, c(0xe8eef5));
                    m.b(t, 0.0, 0.0, 15.0, 7.8, 13.0, 9.0, c(0x1d2127));
                    m.cyl(t, 0.0, 0.0, 30.0, 5.9, 5.4, c(0x15171a));
                    m.cone(t, 0.0, 0.0, 35.4, 5.9, 4.0, 1.6, c(0x15171a), Mat::Plain);
                    m.b(t, 4.8, 0.0, 30.4, 2.4, 8.4, 3.0, c(0x4a7aaa));
                }
                UT::Spy => {
                    gun(m, &r, 12.0, c(0x0d0d0f), lk.flash);
                    m.b(t, -1.2, 0.0, 5.0, 6.8, 13.0, 9.0, c(0x17191e));
                    m.cyl(t, 0.0, 0.0, 33.4, 8.4, 1.0, c(0x0d0d0f));
                    m.cyl(t, 0.0, 0.0, 34.4, 5.0, 4.4, c(0x202226));
                    m.cyl(t, 0.0, 0.0, 34.5, 5.2, 1.2, fc);
                    m.b(t, 4.6, 0.0, 31.0, 1.6, 7.4, 2.2, c(0x08080a));
                }
                UT::Courier => {
                    m.b(t, -6.8, 0.0, 13.0, 7.6, 12.0, 14.0, c(0x7a5430));
                    m.b(t, -6.8, 0.0, 19.0, 8.0, 12.4, 2.4, c(0x8dff5a));
                    m.cyl(t, 0.0, 0.0, 33.6, 5.3, 2.8, fc);
                    m.b(t, 6.0, 0.0, 33.6, 4.6, 7.4, 0.9, darken(fc, 0.15));
                }
                UT::Engineer => {
                    m.b(&r, 0.0, 0.0, -9.0, 2.0, 1.8, 10.0, c(0xaab2ba));
                    m.b(&r, 0.0, 0.0, -12.0, 5.0, 1.8, 3.4, c(0xaab2ba));
                    m.b(t, 0.0, 0.0, 13.0, 7.2, 13.0, 2.4, c(0x5a3a1c));
                    for s in [-1.0, 1.0] {
                        m.b(t, 0.0, s * 3.6, 15.4, 6.7, 2.0, 10.8, c(0xf4e04a));
                    }
                    m.cyl(t, 0.0, 0.0, 33.0, 6.6, 0.9, c(0xffd040));
                    m.cone(t, 0.0, 0.0, 33.9, 5.6, 4.2, 3.4, c(0xffd040), Mat::Plain);
                    m.b(t, 0.0, 0.0, 34.0, 10.0, 1.8, 3.8, c(0xe0b020));
                }
                UT::Medic => {
                    let g = c(0x19c2b0);
                    for side in [3.4, -3.4] {
                        m.b(t, side, 0.0, 18.5, 0.7, 7.0, 2.4, g);
                        m.b(t, side, 0.0, 16.4, 0.7, 2.4, 6.6, g);
                    }
                    m.b(&l, 0.0, 0.0, -7.0, 7.0, 3.6, 6.0, WHITE);
                    m.b(&l, 0.0, 0.0, -5.4, 2.0, 3.9, 3.4, g);
                    m.cyl(t, 0.0, 0.0, 33.4, 5.2, 2.8, g);
                }
                _ => {
                    // thug with a bat, cap in gang colours
                    m.b(&r, 9.0, 0.0, -1.6, 20.0, 2.6, 2.6, c(0xb08a5a));
                    m.b(&r, 15.0, 0.0, -2.0, 9.0, 3.6, 3.6, c(0xc49a66));
                    m.cyl(t, 0.0, 0.0, 33.4, 5.3, 3.0, darken(fc, 0.1));
                    m.b(t, 6.0, 0.0, 33.4, 4.6, 7.4, 0.9, darken(fc, 0.3));
                }
            }
        }
    }
}

/// One of the six playable leaders. `raise` overrides the weapon arm (0 down .. 1 aimed, below 0 = overhead).
pub fn leader_fig(m: &mut M, t: &T, who: usize, stride: Step, lk: &UnitLook, time: f32, raise: Option<f32>) {
    let step = stride.s;
    let t = &scl(t, if who == 4 { 1.5 } else { 1.28 });
    let black = c(0x17181c);
    let (shirt, pants, skin) = match who {
        1 => (c(0x66763f), c(0x465230), c(0xc99a74)),
        2 => (c(0x2c2f38), c(0x23252c), c(0xd9a77c)),
        3 => (c(0x202229), c(0x2a2d36), c(0xe8bd94)),
        4 => (c(0xd8d2c8), c(0x2b2f38), c(0xb07a58)),
        5 => (c(0xf4f4f4), c(0xe6e6e6), c(0xf1d0b0)),
        _ => (HERO_ORANGE, c(0xe07410), c(0xe8bd94)),
    };
    let b = Body { shirt, pants, skin, sleeve: if who == 4 { skin } else { darken(shirt, 0.06) }, shoe: black };
    let melee = who == 4;
    let right = match raise {
        Some(r) if r >= 0.0 => 0.15 + r * 1.42,
        Some(r) => 0.15 - r * 1.3,
        None if melee => swing_arm(lk, step),
        None if who == 0 => if lk.flash > 0.0 || lk.swing > 0.0 { 2.6 } else { 1.0 },
        None => 0.35 - step * 0.35 + (1.15 + step * 0.35) * lk.alert.clamp(0.0, 1.0),
    };
    let left = if who == 2 || (who == 1 && raise.is_none()) { right.min(1.5) } else { step * 0.8 };
    let (lean, twist) = if raise.is_some() { (0.0, 0.0) } else { effort(lk) };
    let mut p = Pose { walk: stride, right, left, lean, twist };
    let hop = act(&mut p, lk.act, time);
    let (r, l, t) = figure(m, &mv(t, 0.0, 0.0, hop), &b, &p);
    let t = &t;
    match who {
        1 => {
            // vest with pouches, beret, long rifle
            m.b(t, 0.0, 0.0, 14.5, 7.6, 12.8, 10.5, c(0x3a4428));
            for s in [-3.6, 0.0, 3.6] {
                m.b(t, 4.2, s, 15.0, 1.6, 3.0, 4.0, c(0x2a301c));
            }
            gun(m, &r, 18.0, black, lk.flash);
            m.b(&r, 3.2, 0.0, -7.0, 2.2, 2.2, 5.0, c(0x2a2e33));
            m.cyl(t, -0.4, 0.0, 33.6, 5.4, 1.6, c(0x7a1c1c));
            m.cyl(t, -1.0, -1.2, 35.2, 6.2, 2.0, c(0x9a2424));
            m.b(t, 5.0, -2.0, 34.4, 0.9, 2.0, 2.2, c(0xe0c040));
            m.b(t, -5.2, 0.0, 28.0, 1.4, 4.0, 5.0, c(0x3a2418));
        }
        2 => {
            // pinstripes, tie, fedora, twin pistols
            for s in [-4.8, -2.9, 2.9, 4.8] {
                m.b(t, 0.0, s, 13.2, 6.5, 0.5, 12.6, c(0x6a6f7a));
            }
            m.b(t, 3.2, 0.0, 17.0, 0.6, 4.0, 9.0, c(0xf0f0f0));
            m.b(t, 3.6, 0.0, 15.0, 0.6, 1.8, 10.5, c(0x9a1c1c));
            gun(m, &r, 7.0, black, if (time * 8.0).sin() > 0.0 { lk.flash } else { 0.0 });
            gun(m, &l, 7.0, black, if (time * 8.0).sin() > 0.0 { 0.0 } else { lk.flash });
            m.cyl(t, 0.0, 0.0, 33.2, 8.2, 1.0, c(0x3a3026));
            m.cone(t, 0.0, 0.0, 34.2, 5.4, 4.6, 5.0, c(0x3a3026), Mat::Plain);
            m.cyl(t, 0.0, 0.0, 34.3, 5.6, 1.4, c(0xd8c070));
        }
        3 => {
            // hood up, neon visor, taser
            m.b(t, -1.6, 0.0, 26.0, 8.6, 11.4, 10.6, c(0x22242a));
            m.b(t, -1.6, 0.0, 36.6, 6.4, 9.0, 1.4, c(0x22242a));
            m.b(t, 2.9, 0.0, 27.6, 1.0, 8.6, 6.6, skin);
            m.e(t, 4.4, 0.0, 30.6, 1.6, 9.4, 2.8, c(0x5be0ff));
            m.e(t, 3.2, 0.0, 14.0, 0.6, 9.0, 0.8, c(0x5be0ff));
            m.b(t, -4.4, 0.0, 14.0, 3.4, 9.0, 10.0, c(0x2a2d36));
            m.e(t, -6.2, 0.0, 20.0, 0.6, 6.0, 1.2, c(0xff4df0));
            m.b(&r, 1.0, 0.0, -6.0, 3.0, 3.0, 7.0, c(0x2a2e33));
            m.ball(&r, 1.0, 0.0, -8.0, 1.6 + (time * 30.0).sin().abs() * 1.3, c(0x8eeaff), Mat::Glow);
        }
        4 => {
            // leather vest, beard, shades, sledgehammer
            for s in [-1.0, 1.0] {
                m.b(t, 0.0, s * 4.6, 13.0, 7.2, 3.8, 13.2, c(0x4a3222));
            }
            m.b(t, -3.3, 0.0, 13.0, 0.8, 12.6, 13.0, c(0x4a3222));
            m.b(t, -3.9, 0.0, 17.0, 0.6, 7.0, 6.0, LEADERS[4].col);
            m.b(t, 3.8, 0.0, 26.0, 3.4, 7.6, 4.0, c(0x6a4a30));
            m.b(t, 4.6, 0.0, 31.0, 1.4, 8.4, 2.4, c(0x111111));
            m.cyl(t, 0.0, 0.0, 33.4, 5.2, 2.6, LEADERS[4].col);
            m.b(t, -5.6, 0.0, 26.0, 2.0, 3.0, 7.0, c(0x6a4a30));
            hammer(m, &r, 24.0, 9.0);
        }
        5 => {
            // white suit, dark hair, gold pistol
            m.b(t, 3.2, 0.0, 16.0, 0.6, 4.6, 10.0, c(0x202020));
            m.b(t, 3.6, 0.0, 22.5, 0.6, 1.8, 2.6, c(0xd8b040));
            m.b(t, 0.0, 0.0, 13.0, 6.6, 12.8, 1.8, c(0xd8b040));
            gun(m, &r, 8.0, c(0xe0b84a), lk.flash);
            m.b(t, -1.4, 0.0, 33.8, 9.0, 10.8, 2.8, c(0x3a2218));
            m.b(t, -4.2, 0.0, 22.0, 3.4, 10.8, 12.6, c(0x3a2218));
            for s in [-1.0, 1.0] {
                m.b(t, -0.6, s * 5.0, 26.5, 5.0, 1.4, 8.0, c(0x3a2218));
            }
        }
        _ => {
            // hazmat suit, air tank, goggles, glowing flask
            m.b(t, 0.0, 0.0, 18.0, 6.7, 12.8, 1.8, c(0xfff0c0));
            m.b(t, 3.3, 0.0, 13.0, 0.6, 1.4, 13.0, c(0x8a4400));
            for s in [-2.6, 2.6] {
                m.cyl(t, -5.2, s, 13.5, 2.4, 12.0, c(0x3a3f46));
                m.cyl(t, -5.2, s, 25.5, 1.2, 1.4, c(0xe0c040));
            }
            m.b(t, 3.8, 0.0, 30.6, 2.4, 10.2, 3.4, c(0x16191c));
            for s in [-2.3, 2.3] {
                m.e(t, 5.0, s, 31.0, 0.9, 3.0, 2.4, c(0x5be0ff));
            }
            m.cone(&r, 0.0, 0.0, -8.0, 3.4, 1.4, 5.4, ACID, Mat::Glow);
            m.cyl(&r, 0.0, 0.0, -2.6, 1.3, 2.4, c(0xd8f0e0));
        }
    }
}

// ---------- models inside the interface ----------

thread_local! {
    static STUDIO: RefCell<Option<(RenderTarget, Texture2D)>> = const { RefCell::new(None) };
    static ICONS: RefCell<std::collections::HashMap<BT, RenderTarget>> = RefCell::new(std::collections::HashMap::new());
}
pub fn init_studio(studs: &Texture2D) {
    let rt = render_target_ex(512, 512, RenderTargetParams { sample_count: 4, depth: true });
    rt.texture.set_filter(FilterMode::Linear);
    STUDIO.with(|s| *s.borrow_mut() = Some((rt, studs.clone())));
}

/// Render a model into a square texture. `span` is how many units fit across, `look` the height aimed at.
fn shoot(rt: &RenderTarget, studs: &Texture2D, span: f32, look: f32, tilt: f32, build: impl FnOnce(&mut M)) {
    let dir = vec3(0.0, tilt.sin(), tilt.cos());
    let target = vec3(0.0, look, 0.0);
    let eye = target + dir * span * 6.0;
    let mut m = M::studio(eye);
    build(&mut m);
    let clip = unsafe { get_internal_gl().quad_gl.stash() };
    set_camera(&Camera3D {
        position: eye,
        target,
        up: Vec3::Y,
        fovy: span,
        projection: Projection::Orthographics,
        aspect: Some(1.0),
        render_target: Some(rt.clone()),
        z_near: span * 0.5,
        z_far: span * 14.0,
        ..Default::default()
    });
    clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
    m.flush(studs);
    set_default_camera();
    unsafe { get_internal_gl().quad_gl.unstash(clip) };
}

/// Draw a live model in the interface, filling the s x s square at (x, y).
pub fn show(x: f32, y: f32, s: f32, alpha: f32, span: f32, look: f32, tilt: f32, build: impl FnOnce(&mut M)) {
    STUDIO.with(|st| {
        let st = st.borrow();
        let Some((rt, studs)) = st.as_ref() else { return };
        shoot(rt, studs, span, look, tilt, build);
        draw_texture_ex(&rt.texture, x, y, Color::new(1.0, 1.0, 1.0, alpha), DrawTextureParams { dest_size: Some(vec2(s, s)), flip_y: true, ..Default::default() });
    });
}

/// Build-menu icon: rendered once per building, then reused.
pub fn icon(bt: BT, x: f32, y: f32, s: f32, alpha: f32) {
    let studs = STUDIO.with(|st| st.borrow().as_ref().map(|s| s.1.clone()));
    let Some(studs) = studs else { return };
    ICONS.with(|ic| {
        let mut ic = ic.borrow_mut();
        let rt = ic.entry(bt).or_insert_with(|| {
            let rt = render_target_ex(128, 128, RenderTargetParams { sample_count: 4, depth: true });
            rt.texture.set_filter(FilterMode::Linear);
            let span = bt.d().s * 1.75 + 14.0;
            shoot(&rt, &studs, span, span * 0.2, 0.62, |m| {
                let t = yaw(&at(0.0, 0.0, 0.0), -0.5);
                crate::builds::building(m, &t, &crate::builds::Look { bt, f: 0, lvl: 1, done: true, prog: 1.0, ang: 0.9, flash: 0.0, boosts: 0, time: 0.0 });
            });
            rt
        });
        draw_texture_ex(&rt.texture, x, y, Color::new(1.0, 1.0, 1.0, alpha), DrawTextureParams { dest_size: Some(vec2(s, s)), flip_y: true, ..Default::default() });
    });
}
