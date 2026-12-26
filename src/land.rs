//! The country round the city: ground, water, mountains, woods, farms, hamlets and landmarks.
//! The lay of the land comes from `areas`; here it is coloured, planted and drawn. What moves about is in `animals`.
use crate::areas::{self, AK, Road, noise};
use crate::blocky::*;
use crate::city::{City, bench, fence, grass};
use crate::defs::*;
use crate::render::*;
use macroquad::prelude::*;
use std::sync::OnceLock;

/// Height of flat country ground (sidewalks are at 2, streets at 0).
pub const LOW: f32 = 1.2;
/// Height of the water's surface.
pub const WET: f32 = LOW + areas::WATER;

/// Spacing of the ground mesh, how far it is known past the map, and points along one side.
const RES: f32 = 20.0;
const EDGE: f32 = 1600.0;
const NV: usize = ((WW + EDGE * 2.0) / RES) as usize + 1;
const PI: f32 = std::f32::consts::PI;

pub(crate) fn mixc(a: Color, b: Color, k: f32) -> Color {
    Color::new(a.r + (b.r - a.r) * k, a.g + (b.g - a.g) * k, a.b + (b.b - a.b) * k, a.a + (b.a - a.a) * k)
}
/// Smooth noise 0 to 1 in rounded, wandering blots with no direction to them.
fn blot(x: f32, y: f32, k: i32) -> f32 {
    let (u, v) = (x * 0.8 - y * 0.6, x * 0.6 + y * 0.8);
    let (a, b) = (noise(u * 0.9 + 5.3, v * 0.9, k + 300), noise(u * 0.9, v * 0.9 + 8.1, k + 600));
    noise(u + a * 1.3, v + b * 1.3, k)
}
fn ease(a: f32, b: f32, x: f32) -> f32 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}
fn some(v: &[u32], r: f32) -> Color {
    c(v[((r * v.len() as f32) as usize).min(v.len() - 1)])
}
/// Work out a big table on several threads.
fn fill<V: Send + Clone>(n: usize, zero: V, f: impl Fn(usize) -> V + Sync) -> Vec<V> {
    let mut v = vec![zero; n];
    let per = n / 8 + 1;
    if crate::WEB {
        // a browser page has only the one thread
        v.iter_mut().enumerate().for_each(|(i, o)| *o = f(i));
        return v;
    }
    std::thread::scope(|s| {
        for (k, ch) in v.chunks_mut(per).enumerate() {
            let f = &f;
            s.spawn(move || {
                for (i, o) in ch.iter_mut().enumerate() {
                    *o = f(k * per + i);
                }
            });
        }
    });
    v
}

// ---------- the shape of the ground ----------

struct Shape {
    /// height as drawn, depth into water, which way it faces, distance to the nearest road
    g: Vec<f32>,
    w: Vec<f32>,
    n: Vec<Vec3>,
    rd: Vec<f32>,
}
fn street_at(axis: u8, i: i32, j: i32) -> bool {
    areas::road(axis, i, j) == Road::Street || (axis == 0 && j as f32 * ROAD == RAIL_Y && (areas::is_city(i, j) || areas::is_city(i, j - 1)))
}
/// Does a city street (44 wide, with its corners) cover this spot?
fn under_street(x: f32, y: f32) -> bool {
    let near = |v: f32| (v / ROAD).round();
    let span = |v: f32| [((v - 22.0) / ROAD).floor() as i32, ((v + 22.0) / ROAD).floor() as i32];
    ((x - near(x) * ROAD).abs() < 22.5 && span(y).iter().any(|&k| street_at(1, near(x) as i32, k)))
        || ((y - near(y) * ROAD).abs() < 22.5 && span(x).iter().any(|&k| street_at(0, k, near(y) as i32)))
}
fn spot(i: usize) -> (f32, f32) {
    ((i % NV) as f32 * RES - EDGE, (i / NV) as f32 * RES - EDGE)
}
fn shape() -> &'static Shape {
    static S: OnceLock<Shape> = OnceLock::new();
    S.get_or_init(|| {
        areas::hill(0.0, 0.0);
        let n = NV * NV;
        let w = fill(n, 0.0, |i| areas::water(spot(i).0, spot(i).1));
        let rd = fill(n, 0.0, |i| areas::road_dist(spot(i).0, spot(i).1));
        let g = fill(n, 0.0, |i| {
            let (x, y) = spot(i);
            let (bx, by) = areas::block_at(x, y);
            // where a hill stands in the river, the water has worn it down
            let worn = if w[i] > -20.0 { 8.0 - (w[i] + 20.0) * 0.5 } else { f32::MAX };
            let mut g = if areas::is_city(bx, by) { 1.8 } else { LOW } + areas::hill(x, y).min(worn);
            if rd[i] < 42.0 {
                g = g.min(LOW);
            }
            if under_street(x, y) { g.min(-2.0) } else { g }
        });
        let nn = fill(n, Vec3::Y, |i| {
            let (x, y) = spot(i);
            let d = |a: f32, b: f32| areas::hill(x - a, y - b) - areas::hill(x + a, y + b);
            vec3(d(24.0, 0.0) / 48.0, 1.0, d(0.0, 24.0) / 48.0).normalize()
        });
        Shape { g, w, n: nn, rd }
    })
}
/// Index of the mesh point nearest to a spot.
fn near(x: f32, y: f32) -> usize {
    let k = |v: f32| (((v + EDGE) / RES).round().max(0.0) as usize).min(NV - 1);
    k(y) * NV + k(x)
}
/// Depth into water, looked up from the table: cheap enough to ask every frame.
pub(crate) fn depth(x: f32, y: f32) -> f32 {
    shape().w[near(x, y)]
}
/// Height of the ground (or the bed under water) as drawn.
pub(crate) fn floor_at(x: f32, y: f32) -> f32 {
    LOW + areas::hill(x, y)
}
/// How much higher than a city street the road surface is here, for things that drive.
pub fn deck(x: f32, y: f32) -> f32 {
    let (bx, by) = (((x - 24.0) / ROAD).floor() as i32, ((y - 24.0) / ROAD).floor() as i32);
    let city = |i: i32, j: i32| areas::is_city(i, j);
    let (cx, cy) = (((x + 24.0) / ROAD).floor() as i32, ((y + 24.0) / ROAD).floor() as i32);
    if city(bx, by) || city(cx, by) || city(bx, cy) || city(cx, cy) { 0.0 } else { 1.5 }
}

// ---------- colours ----------

/// Two ground colours that mix, and one for bare patches.
fn palette(k: AK) -> (u32, u32, u32) {
    match k {
        AK::Meadow => (0x4a8a44, 0x669c4c, 0x7ea456),
        AK::Farm => (0x748e48, 0x8a944e, 0x8e7248),
        AK::Forest => (0x33683a, 0x447a40, 0x5f5236),
        AK::Swamp => (0x435c3a, 0x59683c, 0x4c4430),
        AK::Lavender => (0x7c74a0, 0x8a78b0, 0x748a62),
        AK::Orchard => (0x5a9046, 0x749c50, 0x909a56),
        AK::Lake => (0x4e8a50, 0x669a5a, 0x80a46a),
        AK::Canyon => (0xb8683a, 0xcc8650, 0x9c5230),
        AK::Dust => (0xc29e64, 0xb08a56, 0xd0b078),
        AK::Beach => (0x8c9c5a, 0xb2a870, 0xc6b684),
        AK::Cove => (0x6c9c5e, 0x8ca06c, 0xa49c82),
        AK::Timber => (0x3a6848, 0x4e7854, 0xb4c2cc),
        AK::Sawmill => (0x5a8242, 0x7c8c4c, 0xa88a5a),
        AK::Downs => (0x6c9a4c, 0x88a858, 0x9cac62),
        AK::Mountain => (0x5c8c50, 0x7a9466, 0x86867e),
        AK::Frost => (0xacbdcc, 0x9ab0c6, 0xbccad6),
        AK::Mine => (0x7c7a56, 0x90805e, 0x6a5e50),
        AK::Springs => (0x86a068, 0xb0aa7c, 0xd4c49a),
        AK::Amber => (0xa07c3c, 0xb8762e, 0x8a5428),
        AK::Delta => (0x609054, 0x82a058, 0x8c8458),
        AK::Trailer => (0x6e9650, 0x92985a, 0xa08c60),
        _ => (0x585e66, 0x5e646c, 0x585e66),
    }
}
/// Ground colour as the world's climate has it.
fn climate(col: Color, k: AK, b: usize) -> Color {
    let (to, w) = match b {
        1 => (0xc49a5c, match k { AK::Beach | AK::Canyon | AK::Dust => 0.1, AK::Lavender | AK::Swamp | AK::Delta | AK::Lake => 0.42, AK::Amber | AK::Mine => 0.45, _ => 0.66 }),
        2 => (0xbccad8, match k { AK::Springs | AK::Swamp | AK::Canyon => 0.55, AK::Amber | AK::Beach => 0.62, AK::Frost => 0.2, _ => 0.82 }),
        3 => (0x3d8c42, match k { AK::Beach => 0.1, AK::Canyon | AK::Dust | AK::Amber => 0.38, AK::Lavender => 0.3, AK::Frost => 0.78, _ => 0.5 }),
        _ => return col,
    };
    mixc(col, c(to), w)
}
/// The three stretches of country closest to a spot (borders wander), nearest first, with their shares.
fn round_about(x: f32, y: f32) -> [(usize, f32); 3] {
    let (px, py) = (x / ROAD, y / ROAD);
    let qx = px + (blot(px * 1.1, py * 1.1, 21) - 0.5) * 1.5 + (blot(px * 4.0, py * 4.0, 23) - 0.5) * 0.5;
    let qy = py + (blot(px * 1.1, py * 1.1, 22) - 0.5) * 1.5 + (blot(px * 4.0, py * 4.0, 24) - 0.5) * 0.5;
    let mut top = [(areas::CITY_N, f32::MAX); 3];
    for (i, a) in areas::AREAS.iter().enumerate().skip(areas::CITY_N) {
        let d = (qx - a.at.0).hypot(qy - a.at.1);
        if d < top[2].1 {
            top[2] = (i, d);
            if d < top[1].1 {
                top.swap(1, 2);
            }
            if top[1].1 < top[0].1 {
                top.swap(0, 1);
            }
        }
    }
    let d0 = top[0].1;
    let mut sum = 0.0;
    for t in &mut top {
        t.1 = (-(t.1 - d0) * 7.0).exp();
        sum += t.1;
    }
    top.map(|t| (t.0, t.1 / sum))
}
/// What sort of country a spot belongs to, with the same wandering borders as the ground colours.
pub(crate) fn kind_at(x: f32, y: f32) -> AK {
    areas::AREAS[round_about(x, y)[0].0].kind
}
fn is_sea(x: f32) -> bool {
    x > 30.2 * ROAD
}
/// Does still water freeze over here?
pub(crate) fn iced(x: f32, y: f32) -> bool {
    !is_sea(x) && (biome() == 2 || (x / ROAD - 6.5).hypot(y / ROAD - 3.4) < 1.0)
}
fn hot_pool(x: f32, y: f32) -> bool {
    let (px, py) = (x / ROAD, y / ROAD);
    (px - 3.4).hypot(py - 17.6) < 0.7 || (px - 2.8).hypot(py - 14.9) < 0.7
}
fn earth(i: usize, b: usize) -> Color {
    let s = shape();
    let (x, y) = spot(i);
    let (px, py) = (x / ROAD, y / ROAD);
    let (bx, by) = areas::block_at(x, y);
    let (w, h) = (s.w[i], areas::hill(x, y));
    let (n1, n2, n3) = (blot(px * 1.6, py * 1.6, 12), blot(px * 6.0, py * 6.0, 13), blot(px * 15.0, py * 15.0, 14));
    let town = areas::is_city(bx, by);
    let mut col = if town {
        if areas::river_block(bx, by) { mixc(grass(), lighten(grass(), 0.12), n2) } else { mixc(c([0x7a8896, 0x86708e, 0x8e6c62, 0x8a7a68, 0x74867a, 0x6e737a, 0x66808e, 0x76886c, 0x8a8a74, 0x86685c][areas::area_of(bx, by)]), c(0x5c626a), 0.45) }
    } else {
        let mut out = Color::new(0.0, 0.0, 0.0, 1.0);
        for (a, share) in round_about(x, y) {
            let k = areas::AREAS[a].kind;
            let (p, q, r) = palette(k);
            let mut one = mixc(c(p), c(q), ease(0.25, 0.75, n1 * 0.6 + n2 * 0.4));
            one = mixc(one, c(r), ease(0.60, 0.74, blot(px * 2.7 + 9.0, py * 2.7, 15) * 0.75 + n3 * 0.25) * 0.85);
            if k == AK::Beach {
                one = mixc(one, c(0xc6b482), ease(29.0, 30.3, px + (n2 - 0.5) * 0.7));
            }
            let one = climate(one, k, b);
            out = Color::new(out.r + one.r * share, out.g + one.g * share, out.b + one.b * share, 1.0);
        }
        // the player's plot is clean meadow from end to end
        let off = ((px - 5.0).abs() - 2.0).max(0.0).hypot(((py - 27.0).abs() - 2.0).max(0.0)) + (n2 - 0.5) * 0.3;
        let (p, q, _) = palette(AK::Meadow);
        let lawn = climate(mixc(c(p), c(q), ease(0.25, 0.75, n1 * 0.6 + n2 * 0.4)), AK::Meadow, b);
        out = mixc(out, lawn, ease(0.75, 0.1, off));
        out
    };
    // trodden trails between the sights
    if !town {
        let tr = trail(x, y);
        col = mixc(col, c(if b == 2 { 0xb4b6b8 } else { 0xb09468 }), ease(17.0, 7.0, tr) * 0.8);
    }
    let red = !town && (b == 1 || matches!(kind_at(x, y), AK::Canyon | AK::Dust));
    if h > 6.0 {
        let steep = (1.0 / s.n[i].y.max(0.2).powi(2) - 1.0).max(0.0).sqrt();
        let rock = if red {
            some(&[0xb4552c, 0xd88a50, 0x964426, 0xe2ae78, 0xc06a3a], ((h * 0.055 + n1 * 1.2).fract() + n3 * 0.15).fract())
        } else {
            mixc(c(0x75736e), c(0x94928c), n2)
        };
        let rk = ease(0.22, 0.46, steep + (n2 - 0.5) * 0.3 + (h - 90.0) * 0.0016) * ease(6.0, 22.0, h);
        // woods cover the lower slopes
        if !red {
            col = mixc(col, climate(c(0x3f7044), AK::Timber, b), ease(8.0, 30.0, h) * 0.55);
        }
        col = mixc(col, rock, if red { ease(5.0, 18.0, h) } else { rk });
        if !red && b != 1 {
            let line = if b == 2 { 25.0 } else if b == 3 { 190.0 } else { 96.0 };
            col = mixc(col, c(0xb6c6d4), ease(line, line + 34.0, h + (n2 - 0.5) * 60.0 + (n3 - 0.5) * 24.0 - steep * 34.0));
        }
    }
    // shores
    let k = kind_at(x, y);
    let shore = if is_sea(x) || k == AK::Beach { c(0xc8b684) } else { match k { AK::Swamp => c(0x4a4632), AK::Springs => c(0xd89a50), AK::Canyon | AK::Dust => c(0xa86a42), _ => c(0xb09c70) } };
    let shore = if iced(x, y) { mixc(shore, c(0xc4d2de), 0.8) } else { shore };
    let reach = if is_sea(x) { -150.0 } else { -34.0 };
    if !town || w > -14.0 {
        col = mixc(col, shore, ease(reach, reach * 0.3, w + (n2 - 0.5) * 24.0) * 0.92);
    }
    col = darken(col, 0.24 * ease(-9.0, 5.0, w));
    // dust along the roads
    if s.rd[i] < 48.0 && !town && w < 0.0 {
        col = mixc(col, climate(c(0x9a8760), AK::Mine, b), ease(46.0, 20.0, s.rd[i] + (n3 - 0.5) * 18.0) * 0.8);
    }
    let v = 0.93 + 0.14 * n3;
    Color::new(col.r * v, col.g * v, col.b * v, 1.0)
}
fn water_color(i: usize, b: usize) -> Color {
    let (x, y) = spot(i);
    let w = shape().w[i];
    let (px, py) = (x / ROAD, y / ROAD);
    let n = blot(px * 5.0, py * 5.0, 16);
    if iced(x, y) {
        return mixc(c(0x8cb8d0), c(0xb4d0e0), n * 0.7 + 0.3 * ease(30.0, 0.0, w));
    }
    let (sh, dp) = if hot_pool(x, y) {
        (0xf0b45a, 0x2cc6c4)
    } else if is_sea(x) {
        (0x74d8cc, 0x1c6aa2)
    } else {
        match kind_at(x, y) {
            AK::Swamp => (0x6a7a40, 0x2e4c38),
            AK::Delta => (0x66a894, 0x2f7480),
            _ => (0x62b4bc, 0x24699a),
        }
    };
    let far = if is_sea(x) { 330.0 } else { 62.0 };
    let deep = mixc(c(sh), c(dp), ease(0.0, far, w + (n - 0.5) * far * 0.3));
    if b == 3 { mixc(deep, c(0x1c8c78), 0.25) } else { deep }
}
struct Paint {
    land: Vec<[u8; 3]>,
    water: Vec<[u8; 3]>,
}
fn bytes(v: Color) -> [u8; 3] {
    [(v.r.clamp(0.0, 1.0) * 255.0) as u8, (v.g.clamp(0.0, 1.0) * 255.0) as u8, (v.b.clamp(0.0, 1.0) * 255.0) as u8]
}
fn color3(v: [u8; 3]) -> Color {
    Color::from_rgba(v[0], v[1], v[2], 255)
}
fn paint() -> &'static Paint {
    static P: [OnceLock<Paint>; 4] = [const { OnceLock::new() }; 4];
    let b = biome().min(3);
    P[b].get_or_init(|| {
        let s = shape();
        Paint { land: fill(NV * NV, [0; 3], |i| bytes(earth(i, b))), water: fill(NV * NV, [0; 3], |i| if s.w[i] > -60.0 { bytes(water_color(i, b)) } else { [0; 3] }) }
    })
}

/// Ground colour of a spot, also used for the minimap.
pub fn map_color(x: f32, y: f32) -> Color {
    let (s, p) = (shape(), paint());
    // blend between mesh points, so nothing looks like tiles
    let (fx, fy) = (((x + EDGE) / RES).clamp(0.0, NV as f32 - 1.01), ((y + EDGE) / RES).clamp(0.0, NV as f32 - 1.01));
    let i = fy as usize * NV + fx as usize;
    let (u, v) = (fx.fract(), fy.fract());
    let one = |i: usize| {
        let k = 0.55 + 0.5 * s.n[i].dot(vec3(-0.53, 0.68, -0.5)).max(0.0) / 0.68 * 0.9;
        let l = color3(p.land[i]);
        let l = Color::new((l.r * k).min(1.0), (l.g * k).min(1.0), (l.b * k).min(1.0), 1.0);
        if s.w[i] > -40.0 { mixc(l, color3(p.water[i]), ease(3.0, 10.0, s.w[i])) } else { l }
    };
    mixc(mixc(one(i), one(i + 1), u), mixc(one(i + NV), one(i + NV + 1), u), v)
}

// ---------- drawing the ground ----------

/// Past the known land the picture repeats mirrored, so the mountains and the sea never end.
fn fold(i: i32, j: i32) -> usize {
    let n = NV as i32 - 1;
    let m = |v: i32| if v < 0 { -v } else if v > n { 2 * n - v } else { v }.clamp(0, n);
    let jj = m(j) as usize;
    let ii = if i > n && shape().w[jj * NV + n as usize] > 0.0 { n } else { m(i) } as usize;
    jj * NV + ii
}
#[cfg_attr(feature = "clip", track_caller)]
fn quad(m: &mut M, p: [Vec3; 4], col: [[u8; 4]; 4], studs: bool) {
    #[cfg(feature = "clip")]
    crate::clip::note(p, col[0]);
    let list = if col.iter().any(|c| c[3] < 255) { &mut m.a } else { &mut m.v };
    for i in 0..4 {
        let uv = if studs { vec2(p[i].x / 9.0, p[i].z / 9.0) } else { vec2(0.02, 0.02) };
        list.push(Vertex { position: p[i], uv, color: col[i], normal: Vec4::ZERO });
    }
}
/// Half the width of the view along a row of the map, plus a margin. `wr` is what the camera sees.
fn half_view(eye: Vec3, wr: Rect, y: f32) -> f32 {
    let (s, k) = (tilt().sin(), tilt().cos());
    let dep = |y: f32| (eye.y * s + (eye.z - y) * k).max(1.0);
    wr.w / 2.0 * dep(y) / dep(wr.y) + 90.0
}

/// The ground mesh, water and everything past the edge of the map. `wr` is what the camera sees.
pub fn terrain(m: &mut M, wr: Rect, t: f32, lod: u8) {
    let k = if lod > 0 { 1 } else if wr.w < 7600.0 { 2 } else { 4 };
    let d = RES * k as f32;
    let eye = m.eye;
    let cx = eye.x;
    let (j0, j1) = ((((wr.y - 160.0).max(-3900.0) + EDGE) / d).floor() as i32, (((wr.y + wr.h + 330.0).min(WH + 3900.0) + EDGE) / d).ceil() as i32);
    ground_mesh(m, k, t, lod, (j0, j1), |j| {
        let half = half_view(eye, wr, j as f32 * d - EDGE);
        (((cx - half + EDGE) / d).floor() as i32, ((cx + half + EDGE) / d).ceil() as i32)
    });
    // the parts of the picture past the last block
    beyond(m, t, lod, |x, y, r| y > wr.y - r && y < wr.y + wr.h + r + 100.0 && (x - cx).abs() < half_view(eye, wr, y) + r);
}
/// The same for one tile of the Low graphics.
pub fn tile(m: &mut M, r: Rect, t: f32, lod: u8) {
    let k = if lod > 0 { 2 } else { 4 };
    let n = |v: f32| ((v + EDGE) / (RES * k as f32)).round() as i32;
    let (a, b) = (n(r.x), n(r.x + r.w));
    ground_mesh(m, k, t, lod, (n(r.y), n(r.y + r.h)), |_| (a, b));
    beyond(m, t, lod, |x, y, _| r.contains(vec2(x, y)));
}
/// Bare ground for a tile that is not made yet, so a jump across the map never shows a black hole.
pub fn stand_in(m: &mut M, r: Rect, t: f32) {
    let n = |v: f32| ((v + EDGE) / (RES * 4.0)).round() as i32;
    let (a, b) = (n(r.x), n(r.x + r.w));
    ground_mesh(m, 4, t, 0, (n(r.y), n(r.y + r.h)), |_| (a, b));
}
/// Would a square of `k` steps bury a road that runs through it, if it were drawn as one flat piece?
fn rough(i: i32, j: i32, k: i32) -> bool {
    static ROUGH: OnceLock<[Vec<bool>; 2]> = OnceLock::new();
    let n = NV as i32 - 1;
    let (x, y) = (i * k, j * k);
    if k < 2 || x < 0 || y < 0 || x + k > n || y + k > n {
        return false;
    }
    let of = |k: i32| {
        let s = shape();
        let m = n / k;
        fill((m * m) as usize, false, move |at| {
            let (x, y) = (at as i32 % m * k, at as i32 / m * k);
            let g = |a: i32, b: i32| ((y + b) * NV as i32 + x + a) as usize;
            let c = [(0, 0), (k, 0), (0, k), (k, k)].map(|(a, b)| s.g[g(a, b)]);
            (0..=k).any(|b| {
                (0..=k).any(|a| {
                    let (u, v) = (a as f32 / k as f32, b as f32 / k as f32);
                    let flat = (c[0] * (1.0 - u) + c[1] * u) * (1.0 - v) + (c[2] * (1.0 - u) + c[3] * u) * v;
                    let q = g(a, b);
                    s.rd[q] < 34.0 && flat - s.g[q] > 0.2
                })
            })
        })
    };
    let m = n / k;
    x / k < m && y / k < m && ROUGH.get_or_init(|| [of(2), of(4)])[(k > 2) as usize][(y / k * m + x / k) as usize]
}
/// Ground and water in squares of `k` steps, for some rows and the columns `span` gives for each.
fn ground_mesh(m: &mut M, k: i32, t: f32, lod: u8, (j0, j1): (i32, i32), span: impl Fn(i32) -> (i32, i32)) {
    let (s, p) = (shape(), paint());
    let d = RES * k as f32;
    let pos = |i: i32, j: i32| {
        let q = fold(i * k, j * k);
        (vec3(i as f32 * d - EDGE, s.g[q], j as f32 * d - EDGE), q)
    };
    let row = |m: &M, j: i32, a: i32, b: i32| -> Vec<(Vec3, usize, [u8; 4])> {
        (a..=b)
            .map(|i| {
                let (v, q) = pos(i, j);
                (v, q, m.paint(v, color3(p.land[q]), s.n[q]))
            })
            .collect()
    };
    // seen from far away the mesh is coarse, but squares that a shore runs through keep the full detail
    let shore = |i: i32, j: i32| {
        let w = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(a, b)| s.w[fold((i + a) * k, (j + b) * k)]);
        k > 1 && w.iter().any(|&w| w > -32.0) && w.iter().any(|&w| w < 40.0)
    };
    let split = |i: i32, j: i32| shore(i, j) || rough(i, j, k);
    let fine = |i: i32, j: i32| {
        let q = fold(i, j);
        (vec3(i as f32 * RES - EDGE, s.g[q], j as f32 * RES - EDGE), q)
    };
    let mut old: Option<(i32, Vec<(Vec3, usize, [u8; 4])>)> = None;
    let mut pools: Vec<(i32, i32, i32)> = vec![];
    for j in j0..j1 {
        let (a, b) = span(j);
        let (oa, top) = old.take().unwrap_or_else(|| (a, row(m, j, a, b)));
        let low = row(m, j + 1, a, b);
        for i in a..b {
            let (n, o) = ((i - a) as usize, (i - oa) as usize);
            if o + 1 >= top.len() {
                break;
            }
            let (x, y) = (i as f32 * d - EDGE, j as f32 * d - EDGE);
            let (bx, by) = areas::block_at(x + d / 2.0, y + d / 2.0);
            if areas::is_city(bx, by) && !areas::river_block(bx, by) {
                continue;
            }
            let v = [&top[o], &top[o + 1], &low[n + 1], &low[n]];
            if split(i, j) {
                // beside a road the colours stay those of the big square, so it blends in with the ones around it
                let plain = !shore(i, j);
                // sides shared with a coarse square stay straight, so no gap opens between the two
                let flat = [!split(i, j - 1), !split(i + 1, j), !split(i, j + 1), !split(i - 1, j)];
                let point = |a: i32, b: i32| {
                    let (mut p0, q) = fine(i * k + a, j * k + b);
                    let (u, w) = (a as f32 / k as f32, b as f32 / k as f32);
                    let side = |e: usize, r: f32| v[e].0.y + (v[(e + 1) % 4].0.y - v[e].0.y) * r;
                    if b == 0 && flat[0] {
                        p0.y = side(0, u);
                    } else if a == k && flat[1] {
                        p0.y = side(1, w);
                    } else if b == k && flat[2] {
                        p0.y = side(2, 1.0 - u);
                    } else if a == 0 && flat[3] {
                        p0.y = side(3, 1.0 - w);
                    }
                    if plain {
                        let mix = |e: usize| {
                            let c = |n: usize| v[n].2[e] as f32;
                            ((c(0) * (1.0 - u) + c(1) * u) * (1.0 - w) + (c(3) * (1.0 - u) + c(2) * u) * w) as u8
                        };
                        return (p0, [mix(0), mix(1), mix(2), 255]);
                    }
                    (p0, m.paint(p0, color3(p.land[q]), s.n[q]))
                };
                let net: Vec<(Vec3, [u8; 4])> = (0..=k).flat_map(|b| (0..=k).map(move |a| (a, b))).map(|(a, b)| point(a, b)).collect();
                for b in 0..k {
                    for a in 0..k {
                        let o = (b * (k + 1) + a) as usize;
                        let c = [net[o], net[o + 1], net[o + k as usize + 2], net[o + k as usize + 1]];
                        if c.iter().any(|v| v.0.y < WET + 0.4) {
                            pools.push((i * k + a, j * k + b, 1));
                        }
                        quad(m, c.map(|v| v.0), c.map(|v| v.1), lod > 0 && c.iter().all(|v| v.0.y > WET + 0.4));
                    }
                }
                continue;
            }
            let deep = v.iter().fold(f32::MAX, |a, v| a.min(s.w[v.1]));
            if v.iter().any(|v| v.0.y < WET + 0.4) {
                pools.push((i * k, j * k, k));
                // the bed is only left out where the water above it is no longer see-through
                if deep > if is_sea(x) { 152.0 } else { 70.0 } {
                    continue;
                }
            }
            quad(m, v.map(|v| v.0), v.map(|v| v.2), lod > 0);
        }
        old = Some((a, low));
    }
    for (i, j, k) in pools {
        pool(m, [fine(i, j), fine(i + k, j), fine(i + k, j + k), fine(i, j + k)], t, lod, i, j);
    }
}
/// What stands past the edge of the map, where `seen` (x, y, reach) says so.
fn beyond(m: &mut M, t: f32, lod: u8, seen: impl Fn(f32, f32, f32) -> bool) {
    let mut far = vec![];
    for by in -OUT..areas::LN as i32 + OUT {
        for bx in -OUT..areas::LN as i32 + OUT {
            let inside = (0..32).contains(&bx) && (0..32).contains(&by);
            if !inside && seen(bx as f32 * ROAD + 200.0, by as f32 * ROAD + 200.0, 230.0) {
                far.push((bx, by));
            }
        }
    }
    for (bx, by) in far {
        for o in &plants(bx, by).big {
            grow(m, o, t, lod, false);
        }
        if by == RAIL_Y as i32 / 400 {
            rail(m, bx, by, lod);
        }
    }
    // the railway goes on over the sea until it is out of sight
    for bx in areas::LN as i32 + OUT..areas::LN as i32 + 14 {
        if seen(bx as f32 * ROAD + 200.0, RAIL_Y, 230.0) {
            rail(m, bx, RAIL_Y as i32 / 400, lod);
        }
    }
    let (fx, fy) = (13.03 * ROAD, -110.0);
    if seen(fx, fy, 260.0) {
        waterfall(m, fx, fy, t, lod);
    }
    let (ix, iy) = (33.1 * ROAD, 20.2 * ROAD);
    if seen(ix, iy, 160.0) {
        treasure_island(m, ix, iy, t, lod);
    }
}

/// One patch of water: the surface, foam along the shore and glints.
fn pool(m: &mut M, v: [(Vec3, usize); 4], t: f32, lod: u8, i: i32, j: i32) {
    let (s, p) = (shape(), paint());
    let (x, y) = (v[0].0.x, v[0].0.z);
    let ice = iced(x, y);
    let sea = is_sea(x);
    let col = v.map(|(q, i)| {
        let mut c = color3(p.water[i]);
        if !ice {
            let g = (q.x * 0.023 + t * 0.8 + (q.z * 0.017).sin() * 2.0).sin() * (q.z * 0.031 - t * 0.55 + q.x * 0.009).sin();
            c = if g > 0.0 { lighten(c, g * g * 0.13) } else { darken(c, g * g * 0.09) };
            c.a = 0.55 + 0.45 * ease(2.0, if sea { 150.0 } else { 60.0 }, s.w[i]);
        }
        m.paint(vec3(q.x, WET, q.z), c, Vec3::Y)
    });
    let q = v.map(|v| vec3(v.0.x, WET, v.0.z));
    quad(m, q, col, ice && lod > 0);
    let at_w = |k: usize| s.w[v[k].1];
    let (lo, hi) = (0..4).fold((f32::MAX, f32::MIN), |a, k| (a.0.min(at_w(k)), a.1.max(at_w(k))));
    if ice {
        // cracks and swept snow
        if lod > 0 && lo > 14.0 && hsh(i, j, 61) < 0.10 {
            let a = hsh(i, j, 62) * PI;
            m.line((x, y), (x + a.cos() * 34.0, y + a.sin() * 34.0), 1.2, WET + 0.3, Color::new(1.0, 1.0, 1.0, 0.6));
        }
        return;
    }
    let foam = |m: &mut M, lvl: f32, wide: f32, a: f32| {
        if a < 0.03 || lvl < lo || lvl > hi {
            return;
        }
        let mut cut: Vec<(f32, f32)> = vec![];
        for e in 0..4 {
            let (a, b) = (at_w(e), at_w((e + 1) % 4));
            if (a < lvl) != (b < lvl) {
                let k = (lvl - a) / (b - a);
                let (u, v) = (v[e].0, v[(e + 1) % 4].0);
                cut.push((u.x + (v.x - u.x) * k, u.z + (v.z - u.z) * k));
            }
        }
        if cut.len() >= 2 {
            m.line(cut[0], cut[1], wide, WET + 0.25, Color::new(1.0, 1.0, 1.0, a));
        }
    };
    let big = if lod == 0 { 1.7 } else { 1.0 };
    let lap = (t * 0.9 + x * 0.004 + y * 0.006).sin();
    foam(m, 11.0 + lap * 2.5, 3.0 * big, 0.5);
    if sea {
        for k in 0..3 {
            let f = (t * 0.06 + k as f32 / 3.0).fract();
            let gust = blot(y * 0.012, k as f32 * 7.0 + (t * 0.06 + k as f32 / 3.0).floor(), 63);
            foam(m, 12.0 + (1.0 - f) * 130.0, (3.0 + 5.0 * f) * big, (f * PI).sin() * 0.75 * ease(0.25, 0.6, gust));
        }
    }
    if lod > 0 && lo > 16.0 && hsh(i, j, 64) < if sea { 0.10 } else { 0.07 } {
        let ph = (t * 0.25 + hsh(i, j, 65)).fract();
        let (gx, gy) = (x + 10.0 + ph * 14.0, y + 10.0 + hsh(i, j, 66) * 8.0);
        m.line((gx - 7.0, gy), (gx + 7.0, gy), 1.5, WET + 0.3, Color::new(1.0, 1.0, 1.0, (ph * PI).sin() * 0.5));
    }
}

// ---------- roads ----------

/// Lay a strip along a line of points, `side` units to each side with these colours, following the ground.
fn strip(m: &mut M, pts: &[(Vec3, Vec2)], cross: &[(f32, Color)], blend: bool) {
    let p = paint();
    let mut old: Vec<(Vec3, [u8; 4])> = vec![];
    for (q, n) in pts {
        let row: Vec<(Vec3, [u8; 4])> = cross
            .iter()
            .enumerate()
            .map(|(i, (d, col))| {
                let v = vec3(q.x + n.x * d, q.y, q.z + n.y * d);
                let col = if blend && (i == 0 || i == cross.len() - 1) { color3(p.land[near(v.x, v.z)]) } else { *col };
                (v, m.paint(v, col, Vec3::Y))
            })
            .collect();
        for i in 1..old.len() {
            quad(m, [old[i - 1].0, old[i].0, row[i].0, row[i - 1].0], [old[i - 1].1, old[i].1, row[i].1, row[i - 1].1], false);
        }
        old = row;
    }
}
fn on_road(axis: u8, line: i32, along: f32) -> (f32, f32, f32) {
    let (o, sl) = areas::bend(axis, line, along);
    let v = line as f32 * ROAD + o;
    if axis == 0 { (along, v, sl) } else { (v, along, sl) }
}
/// Country roads and tracks along the top and left of a block, with bridges, and the rail line in the country.
pub fn roads(m: &mut M, bx: i32, by: i32, lod: u8) {
    let b = biome();
    let tar = c([0x4a4d50, 0x5c5248, 0x5e6872, 0x40494a][b.min(3)]);
    let arms = |i: i32, j: i32| [areas::road(0, i - 1, j), areas::road(0, i, j), areas::road(1, i, j - 1), areas::road(1, i, j)];
    let wild = |r: Road| matches!(r, Road::Country | Road::Dirt);
    let is_street = |i: i32, j: i32| street_at(0, i - 1, j) || street_at(0, i, j) || street_at(1, i, j - 1) || street_at(1, i, j);
    for axis in [0u8, 1] {
        let r = areas::road(axis, bx, by);
        if r == Road::Rail && !street_at(0, bx, by) {
            rail(m, bx, by, lod);
        }
        if !wild(r) {
            continue;
        }
        let (line, k) = if axis == 0 { (by, bx) } else { (bx, by) };
        let s0 = k as f32 * ROAD;
        // where the strip starts and stops, and whether it slopes down to a city street there
        let end = |i: i32, j: i32| {
            let a = arms(i, j);
            let side = if axis == 0 { [a[2], a[3]] } else { [a[0], a[1]] };
            if is_street(i, j) { (22.0, true) } else if side.iter().any(|r| wild(*r)) { (20.0, false) } else { (0.0, false) }
        };
        let (e0, d0) = end(bx, by);
        let (e1, d1) = if axis == 0 { end(bx + 1, by) } else { end(bx, by + 1) };
        let n = [8, 16, 24][lod as usize];
        let dirt = r == Road::Dirt;
        let mut along: Vec<f32> = (0..=n).map(|q| s0 + e0 + (ROAD - e0 - e1) * q as f32 / n as f32).collect();
        if d0 {
            along.insert(1, s0 + 31.0);
        }
        if d1 {
            along.insert(along.len() - 1, s0 + ROAD - 31.0);
        }
        let last = along.len() - 1;
        let pts: Vec<(Vec3, Vec2)> = along
            .iter()
            .enumerate()
            .map(|(q, &a)| {
                let (x, y, sl) = on_road(axis, line, a);
                let h = if (q == 0 && d0) || (q == last && d1) { 0.1 } else { 1.55 };
                let l = (1.0 + sl * sl).sqrt();
                (vec3(x, h, y), if axis == 0 { vec2(-sl / l, 1.0 / l) } else { vec2(1.0 / l, -sl / l) })
            })
            .collect();
        if dirt {
            let (mud, rut, mid) = (climate(c(0x9c7e52), AK::Mine, b), climate(c(0x72583a), AK::Mine, b), climate(c(0x8a8a50), AK::Farm, b));
            if lod == 0 {
                strip(m, &pts, &[(-17.0, mud), (-9.0, mud), (0.0, mid), (9.0, mud), (17.0, mud)], true);
            } else {
                strip(m, &pts, &[(-17.0, mud), (-11.0, mud), (-7.0, rut), (-3.5, mud), (0.0, mid), (3.5, mud), (7.0, rut), (11.0, mud), (17.0, mud)], true);
            }
        } else {
            let edge = mixc(tar, c(0x9a8f78), 0.45);
            if lod == 0 {
                strip(m, &pts, &[(-20.5, edge), (0.0, tar), (20.5, edge)], false);
            } else {
                strip(m, &pts, &[(-20.5, edge), (-16.0, tar), (0.0, lighten(tar, 0.05)), (16.0, tar), (20.5, edge)], false);
                // twelve dashes to a block, so they run on evenly from one to the next
                let step = ROAD / 12.0;
                for q in 0..12 {
                    let a = s0 + q as f32 * step;
                    if (e0 > 0.0 && q == 0) || (e1 > 0.0 && q == 11) {
                        continue;
                    }
                    for (o, len, w, col) in [(0.0, 15.0, 1.7, c(0xd8b44c)), (-17.6, step, 1.0, c(0xcfcabc)), (17.6, step, 1.0, c(0xcfcabc))] {
                        let seg: Vec<(Vec3, Vec2)> = [a, a + len]
                            .iter()
                            .map(|&a| {
                                let (x, y, sl) = on_road(axis, line, a);
                                let l = (1.0 + sl * sl).sqrt();
                                (vec3(x, 1.86, y), if axis == 0 { vec2(-sl / l, 1.0 / l) } else { vec2(1.0 / l, -sl / l) })
                            })
                            .collect();
                        strip(m, &seg, &[(o - w / 2.0, col), (o + w / 2.0, col)], false);
                    }
                }
            }
        }
        // bridge where the ground falls away
        for q in 0..16 {
            let len = ROAD / 16.0;
            let (x, y, sl) = on_road(axis, line, s0 + (q as f32 + 0.5) * len);
            if depth(x, y) < -20.0 {
                continue;
            }
            let ang = if axis == 0 { sl.atan() } else { PI / 2.0 - sl.atan() };
            // leave the railing open where another road joins, and do not lay a track's planks across a crossing
            let mut open = [false; 2];
            if (q == 0 && e0 > 0.0) || (q == 15 && e1 > 0.0) {
                if dirt {
                    continue;
                }
                let a = if q == 0 { arms(bx, by) } else if axis == 0 { arms(bx + 1, by) } else { arms(bx, by + 1) };
                open = if axis == 0 { [wild(a[2]), wild(a[3])] } else { [wild(a[1]), wild(a[0])] };
            }
            bridge(m, &yaw(&at(x, y, 0.0), ang), len + 0.6, q, dirt, lod, open);
        }
    }
    // the crossing in the corner of the block
    let a = arms(bx, by);
    let (h, v) = (a[..2].iter().any(|r| wild(*r)), a[2..].iter().any(|r| wild(*r)));
    let (x, y) = (bx as f32 * ROAD, by as f32 * ROAD);
    if h && v && !is_street(bx, by) {
        let paved = a.contains(&Road::Country);
        let mud = climate(c(0x9c7e52), AK::Mine, b);
        let mut put = |p: [(f32, f32); 4], h: f32, col: Color| {
            let q = p.map(|p| vec3(x + p.0, h, y + p.1));
            let cs = q.map(|q| m.paint(q, col, Vec3::Y));
            quad(m, q, cs, false);
        };
        put([(-20.4, -20.4), (20.4, -20.4), (20.4, 20.4), (-20.4, 20.4)], 1.7, if paved { tar } else { mud });
        for (sx, sy, p, q) in [(-1.0, -1.0, 0, 2), (1.0, -1.0, 1, 2), (1.0, 1.0, 1, 3), (-1.0, 1.0, 0, 3)] {
            if wild(a[p]) && wild(a[q]) {
                let col = if a[p] == Road::Country && a[q] == Road::Country { tar } else { mud };
                put([(sx * 20.0, sy * 20.0), (sx * 38.0, sy * 20.0), (sx * 27.0, sy * 27.0), (sx * 20.0, sy * 38.0)], 1.45, col);
            }
        }
        if lod > 0 {
            // finger post on the corner
            let t = at(x + 36.0, y + 36.0, 2.0);
            m.b(&t, 0.0, 0.0, 0.0, 2.2, 2.2, 28.0, c(0x7a5a38));
            for (k, s) in [(0, 1.0), (1, -1.0), (2, 1.0)] {
                let q = yaw(&mv(&t, 0.0, 0.0, 14.0 + k as f32 * 4.6), k as f32 * 0.8 - 0.4);
                m.b(&q, s * 7.0, 0.0, 0.0, 15.0, 1.4, 3.8, c([0xe8dcc0, 0xc8b48c, 0xe8dcc0][k]));
            }
        }
    }
}
fn bridge(m: &mut M, t: &T, len: f32, q: i32, wood: bool, lod: u8, open: [bool; 2]) {
    let (side, rail_c) = if wood { (c(0x6a4c30), c(0x8a6540)) } else { (c(0x8e8a80), c(0xb4afa2)) };
    for s in [-1.0, 1.0] {
        let o = s * if wood { 16.0 } else { 20.8 };
        if open[(s > 0.0) as usize] {
            continue;
        }
        m.b(t, 0.0, o, -4.4, len, 2.4, 6.6, side);
        if wood {
            m.b(t, 0.0, o, 9.0, len, 1.4, 1.6, rail_c);
            m.b(t, 0.0, o, 5.2, len, 1.0, 1.2, rail_c);
            m.b(t, len / 2.0 - 1.0, o, 2.0, 2.2, 2.2, 9.6, side);
        } else {
            m.b(t, 0.0, o, 2.2, len, 2.0, 4.6, rail_c);
            m.b(t, 0.0, o, 6.8, len, 3.0, 1.3, lighten(rail_c, 0.12));
            if q % 4 == 0 {
                m.b(t, 0.0, o, 2.0, 5.0, 4.6, 9.0, lighten(rail_c, 0.05));
                if lod > 0 {
                    m.b(t, 0.0, o, 11.0, 1.6, 1.6, 15.0, c(0x33383e));
                    m.e(t, 0.0, o, 26.0, 4.4, 4.4, 4.6, if m.night > 0.05 { c(0xffe0a0) } else { c(0xd8d4c4) });
                }
            }
        }
        if q % 2 == 0 {
            m.b(t, 0.0, o * 0.72, -13.0, if wood { 3.4 } else { 7.0 }, 5.0, 11.0, darken(side, 0.15));
        }
    }
    if wood && lod > 0 {
        for k in 0..3 {
            m.b(t, (k as f32 - 1.0) * len / 3.0, 0.0, 1.5, len / 3.0 - 1.2, 30.0, 0.7, if (k + q) % 2 == 0 { c(0x96744a) } else { c(0x84643e) });
        }
    }
}
/// A block's length of country rail, on gravel or on a trestle over water.
fn rail(m: &mut M, bx: i32, by: i32, lod: u8) {
    let (x0, y) = (bx as f32 * ROAD, by as f32 * ROAD);
    let crossing = matches!(areas::road(1, bx, by), Road::Country | Road::Dirt) || matches!(areas::road(1, bx, by - 1), Road::Country | Road::Dirt);
    let start = if crossing { 21.0 } else { 0.0 };
    let gr = climate(c(0x7c776e), AK::Mine, biome());
    let n = 10;
    let mut pts = vec![];
    for k in 0..=n {
        pts.push((vec3(x0 + start + (ROAD - start) * k as f32 / n as f32, 1.5, y), vec2(0.0, 1.0)));
    }
    let edge = lighten(gr, 0.12);
    let wet = |k: i32| depth(x0 + (k as f32 + 0.5) * 40.0, y) > -20.0;
    if !(0..10).any(wet) {
        strip(m, &pts, &[(-21.0, gr), (-15.0, edge), (0.0, gr), (15.0, edge), (21.0, gr)], true);
    } else {
        // timber trestle standing in the water
        for k in 0..10 {
            let t = at(x0 + (k as f32 + 0.5) * 40.0, y, 0.0);
            if !wet(k) {
                let q = [k, k + 1].map(|k| (vec3(x0 + k as f32 * 40.0, 1.5, y), vec2(0.0, 1.0)));
                strip(m, &q, &[(-21.0, gr), (-15.0, edge), (15.0, edge), (21.0, gr)], true);
                continue;
            }
            let (w, d) = (c(0x5c422a), c(0x745536));
            for s in [-1.0, 1.0] {
                m.b(&t, 0.0, s * 10.0, -3.0, 40.0, 3.0, 4.0, d);
                m.b(&t, 0.0, s * 19.0, 9.0, 40.0, 1.2, 1.4, d);
                m.b(&t, 0.0, s * 19.0, 0.0, 1.8, 1.8, 10.0, w);
                m.bar(&t, (0.0, s * 9.0, 0.0), (0.0, s * 17.0, -12.0), 3.0, w, Mat::Plain);
                m.b(&t, 0.0, s * 19.5, 0.0, 3.0, 1.0, 1.6, w);
            }
            if lod > 0 {
                m.bar(&t, (0.0, -14.0, -9.0), (0.0, 12.0, 0.0), 1.8, w, Mat::Plain);
                m.b(&t, 0.0, 17.0, 0.6, 40.0, 5.0, 1.0, d);
            }
        }
    }
    let k = [10, 20, 33][lod as usize];
    for i in 0..k {
        let x = (i as f32 + 0.5) * ROAD / k as f32;
        if x > start {
            m.b(&at(x0 + x, y, 0.0), 0.0, 0.0, 0.4, 6.0, 26.0, 1.7, c(0x6e5032));
        }
    }
    for j in 0..4 {
        for s in [-6.5, 6.5] {
            m.b(&at(x0 + 50.0 + j as f32 * 100.0, y + s, 0.0), 0.0, 0.0, 1.8, 100.0, 1.8, 2.0, c(0xb4bcc4));
        }
    }
    if crossing && lod > 0 {
        for (dx, dy, s) in [(-31.0, 31.0, 1.0), (31.0, -31.0, -1.0)] {
            let t = at(x0 + dx, y + dy, 2.0);
            m.b(&t, 0.0, 0.0, 0.0, 2.0, 2.0, 26.0, c(0xd8dce0));
            for a in [0.7, -0.7] {
                let q = mv(&t, 0.0, 1.4 * s, 25.0);
                m.bar(&q, (-7.0, 0.0, -7.0 * a), (7.0, 0.0, 7.0 * a), 2.2, c(0xf0f0f0), Mat::Plain);
            }
            m.e(&t, 0.0, 1.6, 16.0, 3.0, 1.0, 3.0, c(0xd03030));
        }
    }
    if bx == -1 {
        // the tunnel into the western mountains
        let t = at(x0 + 60.0, y, 0.0);
        let g = c(0x7e7a74);
        for s in [-1.0, 1.0] {
            m.b(&t, 0.0, s * 27.0, 0.0, 26.0, 12.0, 44.0, g);
        }
        m.b(&t, 0.0, 0.0, 42.0, 28.0, 68.0, 12.0, lighten(g, 0.08));
        m.b(&t, -8.0, 0.0, 1.0, 6.0, 44.0, 42.0, c(0x121418));
        m.b(&t, -50.0, 0.0, 0.0, 90.0, 74.0, 50.0, darken(g, 0.1));
        for k in 0..7 {
            let q = yaw(&at(x0 + 40.0 - k as f32 * 16.0, y + (hsh(k, 3, 9) - 0.5) * 90.0, 44.0), k as f32);
            m.s(&q, 0.0, 0.0, 0.0, 34.0, 30.0, 10.0 + hsh(k, 4, 9) * 14.0, some(&[0x5f8050, 0x74786e, 0x6c8a58], hsh(k, 5, 9)));
        }
    }
}

// ---------- what grows and lies where ----------

/// Things that stand about in numbers.
#[derive(Clone, Copy, PartialEq, Debug)]
enum K {
    Pine,
    Fir,
    Birch,
    Oak,
    Willow,
    Dead,
    Palm,
    Cactus,
    Jungle,
    Fruit,
    Cypress,
    Rock,
    Boulder,
    Butte,
    Stump,
    Log,
    Bush,
    Fern,
    Reed,
    Lily,
    Tuft,
    Flower,
    Pebble,
    Shroom,
    Bulb,
    Lavender,
    Corn,
    Wheat,
    Cabbage,
    Sunny,
    Pumpkin,
    Bale,
    Rail,
    Umbrella,
    Board,
    Bones,
    Tire,
    Barrel,
    Flamingo,
    Vent,
    Leaves,
    Pole,
    Post,
}
#[derive(Clone, Copy)]
struct Item {
    k: K,
    x: f32,
    y: f32,
    h: f32,
    s: f32,
    a: f32,
    /// a number 0 to 1 that picks colour and shape
    r: f32,
    snow: bool,
}
#[derive(Default, Clone)]
struct Patch {
    big: Vec<Item>,
    small: Vec<Item>,
    glow: Vec<(f32, f32, f32, u32, f32)>,
}
/// How many blocks past the edge of the map still have trees.
const OUT: i32 = 3;

/// Paths people have worn between sights, in blocks.
const TRAILS: [(f32, f32, f32, f32); 22] = [
    (3.1, 25.0, 2.3, 23.9),
    (2.3, 23.9, 2.3, 22.7),
    (2.3, 23.9, 1.3, 24.3),
    (2.6, 25.2, 1.7, 28.0),
    (1.7, 28.0, 4.3, 30.2),
    (8.0, 26.4, 10.5, 26.3),
    (13.0, 28.6, 16.3, 28.2),
    (13.0, 25.6, 17.6, 25.7),
    (17.6, 25.7, 18.2, 30.1),
    (16.3, 28.2, 20.6, 28.7),
    (20.6, 28.7, 20.3, 30.0),
    (27.0, 28.9, 30.9, 30.4),
    (27.0, 24.9, 28.8, 25.9),
    (29.8, 17.6, 30.9, 17.6),
    (28.8, 8.0, 29.3, 3.4),
    (22.4, 8.0, 23.4, 6.5),
    (10.4, 8.0, 10.3, 6.4),
    (10.3, 6.4, 9.3, 4.4),
    (5.0, 11.2, 2.2, 12.7),
    (5.0, 16.0, 2.4, 16.4),
    (8.0, 20.6, 5.0, 19.6),
    (4.2, 4.4, 2.5, 2.7),
];
fn trail(x: f32, y: f32) -> f32 {
    let (px, py) = (x / ROAD, y / ROAD);
    let (qx, qy) = (px + (blot(px * 2.4, py * 2.4, 71) - 0.5) * 0.4, py + (blot(px * 2.4, py * 2.4, 72) - 0.5) * 0.4);
    TRAILS.iter().map(|l| seg(qx, qy, *l)).fold(f32::MAX, f32::min) * ROAD
}
fn seg(px: f32, py: f32, l: (f32, f32, f32, f32)) -> f32 {
    let (dx, dy) = (l.2 - l.0, l.3 - l.1);
    let k = (((px - l.0) * dx + (py - l.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    (px - l.0 - dx * k).hypot(py - l.1 - dy * k)
}
/// The plot in Green Valley that waits for the player's labs.
fn plot(x: f32, y: f32) -> bool {
    x > 3.0 * ROAD - 30.0 && x < 7.0 * ROAD + 30.0 && y > 25.0 * ROAD && y < 29.0 * ROAD
}
/// The racetrack at Dust Flats: middle and reach.
pub(crate) const TRACK: (f32, f32, f32, f32) = (28.05 * ROAD, 21.35 * ROAD, 430.0, 250.0);
fn track_dist(x: f32, y: f32) -> f32 {
    let (dx, dy) = ((x - TRACK.0) / TRACK.2, (y - TRACK.1) / TRACK.3);
    let l = dx.hypot(dy).max(0.01);
    (l - 1.0).abs() * (x - TRACK.0).hypot(y - TRACK.1) / l
}

/// How far from everything that should stay clear: roads, turfs, sights, houses. Below 0 is inside.
fn room(x: f32, y: f32) -> f32 {
    let mut d = shape().rd[near(x, y)] - 26.0;
    for t in TURFS {
        d = d.min((x - t.1).hypot(y - t.2) - 82.0);
    }
    for s in SIGHTS {
        d = d.min((x - s.0 * ROAD).hypot(y - s.1 * ROAD) - s.2);
    }
    for h in HOUSES {
        d = d.min((x - h.0 * ROAD).hypot(y - h.1 * ROAD) - 50.0);
    }
    let (bx, by) = areas::block_at(x, y);
    if areas::hamlet(bx, by).is_some() {
        d = d.min((x - (bx as f32 + 0.5) * ROAD).abs().max((y - (by as f32 + 0.5) * ROAD).abs()) - 74.0);
    }
    d = d.min(track_dist(x, y) - 48.0);
    d.min(trail(x, y) - 13.0)
}

/// Room for an animal to stand: dry, off the road and not inside something.
pub(crate) fn open_ground(x: f32, y: f32) -> bool {
    depth(x, y) < -22.0 && !plot(x, y) && room(x, y) > 4.0
}
fn plants(bx: i32, by: i32) -> &'static Patch {
    static ALL: [OnceLock<Vec<Patch>>; 4] = [const { OnceLock::new() }; 4];
    let n = areas::LN as i32 + OUT * 2;
    let all = ALL[biome().min(3)].get_or_init(|| {
        shape();
        fill((n * n) as usize, Patch::default(), |i| sow(i as i32 % n - OUT, i as i32 / n - OUT))
    });
    &all[((by + OUT) * n + bx + OUT) as usize]
}

/// Swap trees for what grows in this climate.
fn adapt(k: K, r: f32) -> K {
    match (biome(), k) {
        (1, K::Pine | K::Fir) => if r < 0.35 { K::Cactus } else if r < 0.55 { K::Palm } else if r < 0.8 { K::Oak } else { K::Dead },
        (1, K::Birch | K::Willow) => if r < 0.6 { K::Palm } else { K::Oak },
        (1, K::Fern) => K::Tuft,
        (3, K::Pine | K::Fir | K::Birch) => if r < 0.55 { K::Jungle } else if r < 0.8 { K::Palm } else { K::Oak },
        (3, K::Oak | K::Willow) => if r < 0.45 { K::Jungle } else { k },
        (3, K::Dead) => K::Jungle,
        (3, K::Cactus) => if r < 0.6 { K::Palm } else { K::Jungle },
        (2, K::Palm) => K::Pine,
        (2, K::Cactus) => if r < 0.5 { K::Pine } else { K::Cactus },
        _ => k,
    }
}

fn sow(bx: i32, by: i32) -> Patch {
    let mut out = Patch::default();
    if areas::is_city(bx, by) {
        return out;
    }
    let s = shape();
    let b = biome();
    let (x0, y0) = (bx as f32 * ROAD, by as f32 * ROAD);
    let mine = |x: f32, y: f32| areas::block_at(x, y) == (bx, by);
    let add = |list: &mut Vec<Item>, k: K, x: f32, y: f32, sz: f32, a: f32, r: f32| {
        let h = areas::hill(x, y);
        let snow = b == 2 || (b != 1 && (h > if b == 3 { 200.0 } else { 85.0 } || (kind_at(x, y) == AK::Frost && b == 0)));
        list.push(Item { k, x, y, h: if k == K::Lily { WET + 0.2 } else { LOW + h }, s: sz, a, r, snow });
    };

    // --- things in rows: crops, lavender, orchards ---
    let open = |x: f32, y: f32, r: f32| mine(x, y) && depth(x, y) < -16.0 && !near_home(x, y) && !plot(x, y) && room(x, y) > r;
    for k in (y0 / 25.0) as i32 - 3..=((y0 + ROAD) / 25.0) as i32 + 3 {
        for i in (x0 / 36.0) as i32 - 1..=((x0 + ROAD) / 36.0) as i32 + 1 {
            let x = i as f32 * 36.0;
            let bow = |x: f32| k as f32 * 25.0 + 30.0 * (x / 260.0).sin() + 14.0 * (x / 97.0 + 1.0).sin();
            let y = bow(x);
            if k % 9 == 0 || !open(x, y, 10.0) || kind_at(x, y) != AK::Lavender || blot(x / 330.0, y / 330.0, 51) < 0.24 {
                continue;
            }
            let a = ((bow(x + 9.0) - bow(x - 9.0)) / 18.0).atan();
            add(&mut out.big, K::Lavender, x, y, if k % 2 == 0 { 1.0 } else { 2.0 }, a, blot(x / 210.0, y / 210.0, 52));
        }
    }
    for k in (y0 / 60.0) as i32 - 2..=((y0 + ROAD) / 60.0) as i32 + 2 {
        for i in (x0 / 54.0) as i32 - 2..=((x0 + ROAD) / 54.0) as i32 + 2 {
            let x = i as f32 * 54.0 + if k % 2 == 0 { 0.0 } else { 27.0 };
            let y = k as f32 * 60.0 + 34.0 * (x / 310.0).sin();
            if open(x, y, 12.0) && kind_at(x, y) == AK::Orchard && blot(x / 420.0, y / 420.0, 53) > 0.27 {
                let r = hsh(i, k, 54);
                add(&mut out.big, K::Fruit, x + r * 6.0, y + r * 5.0, 10.0 + r * 2.5, r * 6.0, (blot(x / 500.0, y / 500.0, 55) - 0.5) * 1.7 + 0.5);
            }
        }
    }
    // farm fields lie at their own angle, each with its own crop
    let (sa, ca) = 0.23f32.sin_cos();
    let (fw, fd) = (330.0, 250.0);
    let (cu, cv) = ((x0 + 200.0) * ca + (y0 + 200.0) * sa, -(x0 + 200.0) * sa + (y0 + 200.0) * ca);
    for kv in ((cv - 300.0) / 20.0) as i32..=((cv + 300.0) / 20.0) as i32 {
        for ku in ((cu - 300.0) / 34.0) as i32..=((cu + 300.0) / 34.0) as i32 {
            let (u, v) = (ku as f32 * 34.0, kv as f32 * 20.0);
            let (x, y) = (u * ca - v * sa, u * sa + v * ca);
            let (fu, fv) = ((u / fw).floor(), ((v + (u / fw).floor() * 90.0) / fd).floor());
            let (du, dv) = (u - fu * fw, v + fu * 90.0 - fv * fd);
            if !open(x, y, 14.0) || kind_at(x, y) != AK::Farm {
                continue;
            }
            let crop = (hsh(fu as i32, fv as i32, 56) * 8.0) as i32;
            if !(26.0..=fw - 26.0).contains(&du) || !(26.0..=fd - 26.0).contains(&dv) {
                if crop > 5 && (du < 34.0 && kv % 2 == 0 || dv < 20.0) && du > 8.0 {
                    add(&mut out.big, K::Rail, x, y, if dv < 20.0 { 34.0 } else { 40.0 }, if dv < 20.0 { 0.23 } else { 0.23 + PI / 2.0 }, 0.5);
                }
                continue;
            }
            let k = match crop {
                0 | 1 => K::Corn,
                2 => K::Wheat,
                3 => K::Cabbage,
                4 => K::Sunny,
                5 => K::Pumpkin,
                6 => {
                    if hsh(ku, kv, 57) < 0.05 {
                        add(&mut out.big, K::Bale, x, y, 11.0, hsh(ku, kv, 58) * 3.0, 0.5);
                    }
                    continue;
                }
                _ => continue,
            };
            if hsh(ku, kv, 59) < if k == K::Pumpkin { 0.35 } else { 0.96 } {
                add(&mut out.big, k, x, y, if kv % 2 == 0 { 1.0 } else { 2.0 }, 0.23, hsh(ku, kv, 60));
            }
        }
    }

    // --- everything scattered ---
    const S: f32 = 33.0;
    let outside = !(0..32).contains(&bx) || !(0..32).contains(&by);
    for iy in (y0 / S).floor() as i32 - 1..=((y0 + ROAD) / S) as i32 + 1 {
        for ix in (x0 / S).floor() as i32 - 1..=((x0 + ROAD) / S) as i32 + 1 {
            let h = |k: u32| hsh(ix, iy, 100 + k);
            let (x, y) = ((ix as f32 + 0.5 + (h(0) - 0.5) * 0.95) * S, (iy as f32 + 0.5 + (h(1) - 0.5) * 0.95) * S);
            if !mine(x, y) {
                continue;
            }
            let i = near(x, y);
            let (w, hi, rm) = (s.w[i], areas::hill(x, y), if outside { 99.0 } else { room(x, y) });
            let k = kind_at(x, y);
            let marsh = matches!(k, AK::Swamp | AK::Delta | AK::Lake);
            let (r, z) = (h(2), h(3));
            if w > -16.0 {
                if is_sea(x) || s.rd[i] < 34.0 {
                    continue;
                }
                if w < 9.0 && r < if marsh { 0.75 } else { 0.22 } && !iced(x, y) {
                    add(&mut out.big, K::Reed, x, y, 8.0 + z * 5.0, h(4) * 6.0, h(5));
                } else if w > 18.0 && r < if k == AK::Swamp { 0.32 } else if marsh { 0.10 } else { 0.0 } && !iced(x, y) {
                    add(&mut out.small, K::Lily, x, y, 4.0 + z * 4.0, h(4) * 6.0, h(5));
                }
                continue;
            }
            let bare = near_home(x, y) || plot(x, y);
            let steep = 1.0 - s.n[i].y;
            let clump = blot(x / 420.0, y / 420.0, 31);
            // how thick the woods are, and what grows in them
            let (thick, trees): (f32, &[K]) = match k {
                AK::Meadow => (if clump > 0.62 { 0.35 } else { 0.03 }, &[K::Oak, K::Oak, K::Birch, K::Bush]),
                AK::Farm => (0.035, &[K::Oak, K::Bush, K::Birch]),
                AK::Forest => (if clump < 0.24 { 0.15 } else { 0.85 }, &[K::Pine, K::Pine, K::Pine, K::Fir, K::Oak, K::Oak, K::Oak, K::Birch, K::Birch, K::Pine, K::Fir, K::Fern, K::Fern, K::Log, K::Stump, K::Rock]),
                AK::Swamp => (0.42, &[K::Willow, K::Willow, K::Willow, K::Dead, K::Dead, K::Shroom, K::Shroom, K::Fern, K::Fern, K::Log, K::Bush, K::Bush]),
                AK::Lavender => (0.03, &[K::Cypress, K::Cypress, K::Bush]),
                AK::Orchard => (0.03, &[K::Bush, K::Bale, K::Oak]),
                AK::Lake => (if clump > 0.5 { 0.5 } else { 0.10 }, &[K::Birch, K::Birch, K::Willow, K::Oak, K::Rock, K::Bush]),
                AK::Canyon => (0.20, &[K::Cactus, K::Cactus, K::Cactus, K::Rock, K::Rock, K::Rock, K::Boulder, K::Boulder, K::Dead, K::Dead, K::Bush, K::Bones, K::Butte, K::Butte]),
                AK::Dust => (0.09, &[K::Cactus, K::Cactus, K::Rock, K::Rock, K::Dead, K::Bush, K::Tire, K::Barrel]),
                AK::Beach => if x > 30.12 * ROAD { (if clump > 0.45 && w > -210.0 { 0.34 } else { 0.05 }, &[K::Umbrella, K::Umbrella, K::Umbrella, K::Board, K::Palm, K::Rock]) } else { (0.24, &[K::Palm, K::Palm, K::Palm, K::Bush, K::Rock]) },
                AK::Cove => (0.26, &[K::Pine, K::Pine, K::Rock, K::Boulder, K::Bush, K::Log, K::Barrel]),
                AK::Timber => (if clump < 0.2 { 0.2 } else { 0.8 }, &[K::Fir, K::Fir, K::Fir, K::Pine, K::Rock, K::Log]),
                AK::Sawmill => (0.62, &[K::Pine, K::Pine, K::Fir, K::Stump, K::Stump, K::Log, K::Birch]),
                AK::Downs => (if clump > 0.66 { 0.32 } else { 0.03 }, &[K::Oak, K::Birch, K::Rock]),
                AK::Mountain => (0.42, &[K::Fir, K::Fir, K::Pine, K::Rock, K::Boulder]),
                AK::Frost => (0.5, &[K::Pine, K::Fir, K::Fir, K::Rock, K::Dead]),
                AK::Mine => (0.28, &[K::Dead, K::Rock, K::Rock, K::Boulder, K::Pine, K::Barrel]),
                AK::Springs => (0.26, &[K::Birch, K::Pine, K::Rock, K::Vent, K::Bush]),
                AK::Amber => (if clump < 0.2 { 0.25 } else { 0.82 }, &[K::Oak, K::Oak, K::Oak, K::Birch, K::Leaves, K::Log]),
                AK::Delta => (if clump > 0.5 { 0.7 } else { 0.16 }, &[K::Willow, K::Reed, K::Reed, K::Reed, K::Reed, K::Reed, K::Bush, K::Birch]),
                _ => (0.16, &[K::Oak, K::Oak, K::Pine, K::Pine, K::Birch, K::Bush, K::Bush, K::Flamingo, K::Tire, K::Barrel]),
            };
            let thick = if b == 1 && matches!(k, AK::Forest | AK::Timber | AK::Sawmill) { thick * 0.5 } else { thick };
            let thick = thick * if hi > 130.0 { 0.15 } else if hi > 75.0 { 0.5 } else { 1.0 };
            if r < thick && !bare && rm > 8.0 {
                let mut k2 = adapt(trees[((z * trees.len() as f32) as usize).min(trees.len() - 1)], h(4));
                if hi > 8.0 && (k2 == K::Umbrella || steep > 0.2) {
                    k2 = if h(5) < 0.5 { K::Rock } else { K::Boulder };
                }
                if k2 == K::Butte && (rm < 50.0 || hi > 4.0 || h(10) < 0.5) || k2 == K::Bones && h(10) < 0.6 {
                    k2 = K::Rock;
                }
                // here and there a real giant
                let giant = if h(11) < 0.12 { 1.45 } else { 1.0 };
                let sz = match k2 {
                    K::Pine | K::Birch => (9.5 + h(5) * 5.5) * giant,
                    K::Fir => (10.0 + h(5) * 6.0) * giant,
                    K::Oak | K::Willow | K::Jungle => (10.5 + h(5) * 6.0) * giant,
                    K::Butte => 30.0 + h(5) * 18.0,
                    K::Boulder => 16.0 + h(5) * 14.0,
                    K::Rock => 7.0 + h(5) * 8.0,
                    K::Umbrella => 14.0,
                    _ => 9.0 + h(5) * 4.0,
                };
                // autumn leaves count from 2, spring green from 0
                let v = if k == AK::Amber && matches!(k2, K::Oak | K::Birch) { 2.0 + h(6) } else { h(6) };
                add(&mut out.big, k2, x, y, sz, h(7) * 6.28, v);
                if k2 == K::Shroom {
                    out.glow.push((x, y, 95.0, 0x40f0c0, 0.75));
                }
                continue;
            }
            // little things on the ground
            if rm < -8.0 || hi > 110.0 || outside {
                continue;
            }
            let drift = blot(x / 170.0, y / 170.0, 33);
            let hue = blot(x / 260.0 + 7.0, y / 260.0, 34);
            let q = h(8);
            let (fl, tu, pe) = match k {
                AK::Meadow | AK::Lake | AK::Downs => (0.75, 0.55, 0.03),
                AK::Orchard | AK::Trailer | AK::Delta => (0.35, 0.5, 0.03),
                AK::Forest | AK::Amber | AK::Sawmill | AK::Timber | AK::Swamp => (0.15, 0.5, 0.08),
                AK::Farm | AK::Lavender => (0.12, 0.3, 0.03),
                AK::Canyon | AK::Dust | AK::Mine => (0.0, 0.18, 0.30),
                AK::Beach => (0.0, if x > 30.1 * ROAD { 0.05 } else { 0.4 }, 0.12),
                AK::Frost => (0.0, 0.08, 0.10),
                _ => (0.25, 0.3, 0.16),
            };
            if b != 2 && drift > 0.55 && q < fl {
                for j in 0..2 {
                    add(&mut out.small, K::Flower, x + (h(20 + j) - 0.5) * 26.0, y + (h(22 + j) - 0.5) * 26.0, 3.2 + h(24 + j) * 1.6, h(9), (hue * 1.5 - 0.25 + h(26 + j) * 0.16).clamp(0.0, 0.99));
                }
            } else if q < tu {
                add(&mut out.small, if k == AK::Swamp && z < 0.3 { K::Bulb } else { K::Tuft }, x, y, 3.6 + z * 3.4, h(9) * 6.0, h(6));
            } else if q > 1.0 - pe {
                add(&mut out.small, K::Pebble, x, y, 2.4 + z * 3.0, h(9) * 6.0, h(6));
            }
        }
    }

    // --- along the roads: poles with wires, posts ---
    for axis in [0u8, 1] {
        if areas::road(axis, bx, by) == Road::Country {
            let line = if axis == 0 { by } else { bx };
            let from = if axis == 0 { x0 } else { y0 };
            for q in 0..2 {
                let a = from + 100.0 + q as f32 * 200.0;
                let (x, y, sl) = on_road(axis, line, a);
                let (px, py) = if axis == 0 { (x, y - 33.0) } else { (x - 33.0, y) };
                if depth(px, py) < -10.0 && !under_street(px, py) {
                    out.big.push(Item { k: K::Pole, x: px, y: py, h: 2.0, s: 1.0, a: if axis == 0 { sl.atan() } else { PI / 2.0 - sl.atan() }, r: axis as f32, snow: false });
                }
            }
            for q in 0..9 {
                let a = from + 40.0 + q as f32 * 40.0;
                let (x, y, _) = on_road(axis, line, a);
                let (px, py) = if axis == 0 { (x, y + 29.0) } else { (x + 29.0, y) };
                if depth(px, py) < -20.0 && !plot(px, py) {
                    out.small.push(Item { k: K::Post, x: px, y: py, h: 1.4, s: 1.0, a: 0.0, r: hsh(q, line, 5), snow: false });
                }
            }
        }
    }
    // --- lights of homes and sights ---
    for (x, y, _, id) in SIGHTS {
        let (x, y) = (x * ROAD, y * ROAD);
        if mine(x, y) {
            for (dx, dy, r, col, k) in sight_glow(id) {
                out.glow.push((x + dx, y + dy, *r, *col, *k));
            }
        }
    }
    for (x, y, kind, _) in HOUSES {
        let (x, y) = (x * ROAD, y * ROAD);
        if mine(x, y) {
            let col = match kind { H::Bar => 0xff70c0, H::Gas => 0xe0f4ff, H::Diner => 0xff8050, H::Screen => 0x90b8ff, _ => 0xffc878 };
            out.glow.push((x, y + 46.0, 125.0, col, 0.95));
        }
    }
    out
}

// ---------- drawing the small stuff ----------

/// A soft shadow thrown up and to the right.
fn shade(m: &mut M, x: f32, y: f32, r: f32, tall: f32) {
    let k = Color::new(0.0, 0.02, 0.03, 0.30 * (1.0 - m.night * 0.45));
    let (dx, dy) = (tall * 0.5, -tall * 0.36);
    m.drape = true;
    m.decal([(x - r * 0.8, y + r * 0.5), (x - r * 0.5, y - r * 0.8), (x + dx + r * 0.5, y + dy - r * 0.6), (x + dx + r * 0.8, y + dy + r * 0.5)], 2.6, k);
    m.drape = false;
}
fn leaf(b: usize, r: f32) -> Color {
    if r >= 2.0 {
        let r = r - 2.0;
        return match b {
            3 => some(&[0xe86a9a, 0xf08ab0, 0xd8508a, 0xf0a060, 0xe8c050], r),
            1 => some(&[0xc88a34, 0xb06a28, 0xd8a848, 0xa85a28], r),
            _ => some(&[0xc8501e, 0xe08428, 0xe0b030, 0xa83a22, 0xd86a24, 0xb8902c], r),
        };
    }
    match b {
        1 => some(&[0x7c8a48, 0x8a9050, 0x6c7c42], r),
        3 => some(&[0x2a8a3e, 0x3a9c44, 0x1f7a3c, 0x56a83e], r),
        _ => some(&[0x3a8040, 0x4a9046, 0x2f7240, 0x5c9a48], r),
    }
}
/// Draw one plant, rock or prop. `low` when it must keep down so as not to hide someone.
fn grow(m: &mut M, o: &Item, time: f32, lod: u8, low: bool) {
    let b = biome();
    let (s, r) = (o.s, o.r);
    let t = yaw(&at(o.x, o.y, o.h), o.a);
    let far = lod == 0;
    let ice = c(0xd2dee8);
    let sway = if far { 0.0 } else { (time * 1.3 + o.x * 0.02 + o.y * 0.013).sin() * 0.05 * s };
    if low && matches!(o.k, K::Pine | K::Fir | K::Birch | K::Oak | K::Willow | K::Dead | K::Palm | K::Cactus | K::Jungle | K::Fruit | K::Cypress | K::Pole) {
        // cut down to a stump of green while someone stands behind it
        if o.k != K::Pole {
            m.s(&t, 0.0, 0.0, 0.0, s * 1.3, s * 1.2, 7.0, if o.k == K::Cactus { c(0x4a8a42) } else { leaf(b, r) });
        }
        return;
    }
    let tree = matches!(o.k, K::Pine | K::Fir | K::Birch | K::Oak | K::Willow | K::Dead | K::Palm | K::Cactus | K::Jungle | K::Fruit | K::Cypress);
    if tree {
        shade(m, o.x, o.y, s * 0.9, s * 2.2);
    }
    let bark = c(0x6a4a30);
    match o.k {
        K::Pine | K::Fir => {
            let col = some(&[0x2c6a44, 0x347448, 0x265e40, 0x3e7c4a], r);
            let n = if o.k == K::Fir { 5 } else { 4 };
            let tall = s * if o.k == K::Fir { 4.6 } else { 3.6 };
            if far {
                m.b(&t, 0.0, 0.0, s * 0.3, s * 2.0, s * 2.0, tall * 0.36, col);
                m.b(&t, 0.0, 0.0, s * 0.3 + tall * 0.36, s * 1.4, s * 1.4, tall * 0.26, if o.snow { ice } else { lighten(col, 0.05) });
                m.b(&t, 0.0, 0.0, s * 0.3 + tall * 0.62, s * 0.7, s * 0.7, tall * 0.26, if o.snow { ice } else { lighten(col, 0.12) });
                return;
            }
            m.b(&t, 0.0, 0.0, 0.0, s * 0.42, s * 0.42, s, bark);
            for j in 0..n {
                let k = j as f32 / n as f32;
                let w = s * (2.15 - 1.75 * k);
                let q = yaw(&mv(&t, sway * k * 2.0, 0.0, s * 0.65 + (tall - s) * k), j as f32 * 0.5);
                let th = (tall - s) / n as f32;
                m.s(&q, 0.0, 0.0, 0.0, w, w, th * 0.82, lighten(col, k * 0.13));
                if o.snow {
                    m.s(&q, 0.0, 0.0, th * 0.82, w * 0.88, w * 0.88, s * 0.14, ice);
                }
            }
        }
        K::Birch => {
            let g = if r >= 2.0 { leaf(b, 2.0 + (r - 2.0) * 0.4 + 0.3) } else { mixc(leaf(b, r), c(0xa8c85a), 0.35) };
            let g = if o.snow { mixc(g, ice, 0.6) } else { g };
            m.b(&t, 0.0, 0.0, 0.0, s * 0.32, s * 0.32, s * 2.0, c(0xe8e6de));
            if !far {
                for j in 0..3 {
                    m.b(&t, 0.0, 0.0, s * (0.35 + j as f32 * 0.45), s * 0.35, s * 0.35, s * 0.1, c(0x2c2c2c));
                }
                m.s(&t, sway - s * 0.3, s * 0.25, s * 1.3, s * 0.8, s * 0.8, s * 1.1, darken(g, 0.08));
            }
            m.s(&t, sway, 0.0, s * 1.6, s * 1.35, s * 1.35, s * 1.5, g);
            m.s(&t, sway * 1.6, 0.0, s * 3.1, s * 0.8, s * 0.8, s * 0.6, lighten(g, 0.1));
        }
        K::Oak => {
            let g = if o.snow && r < 2.0 { mixc(leaf(b, r), ice, 0.7) } else { leaf(b, r) };
            m.b(&t, 0.0, 0.0, 0.0, s * 0.5, s * 0.5, s * 1.4, bark);
            m.s(&t, sway, 0.0, s * 1.1, s * 2.1, s * 1.9, s * 1.15, darken(g, 0.06));
            m.s(&t, s * 0.15 + sway * 1.5, -s * 0.1, s * 2.25, s * 1.45, s * 1.4, s * 0.85, if o.snow { ice } else { lighten(g, 0.06) });
            if !far {
                m.s(&t, -s * 0.75 + sway, s * 0.55, s * 1.35, s * 1.0, s * 1.0, s * 0.95, lighten(g, 0.03));
                m.s(&t, s * 0.85 + sway, s * 0.35, s * 1.5, s * 0.9, s * 0.9, s * 0.8, g);
            }
        }
        K::Willow => {
            let g = mixc(leaf(b, r), c(0x8aa04a), 0.4);
            m.b(&t, 0.0, 0.0, 0.0, s * 0.55, s * 0.55, s * 1.8, c(0x54452f));
            m.s(&t, 0.0, 0.0, s * 1.8, s * 2.2, s * 2.2, s * 0.9, g);
            m.s(&t, 0.0, 0.0, s * 2.7, s * 1.3, s * 1.3, s * 0.5, lighten(g, 0.08));
            if !far {
                for j in 0..8 {
                    let a = j as f32 * 0.785;
                    let len = s * (1.0 + hsh(j, o.x as i32, 3) * 0.6);
                    m.b(&t, a.cos() * s * 1.1 + sway * 2.0, a.sin() * s * 1.1, s * 1.9 - len, s * 0.35, s * 0.35, len, darken(g, 0.1));
                }
            }
        }
        K::Dead => {
            let w = if o.snow { c(0xa8a29a) } else { c(0x7a6650) };
            m.b(&t, 0.0, 0.0, 0.0, s * 0.4, s * 0.4, s * 2.2, w);
            m.bar(&t, (0.0, 0.0, s * 1.4), (s * 1.1, 0.0, s * 2.3), s * 0.24, w, Mat::Plain);
            m.bar(&t, (0.0, 0.0, s * 1.9), (-s * 0.9, s * 0.3, s * 3.0), s * 0.22, w, Mat::Plain);
            if !far {
                m.bar(&t, (s * 0.7, 0.0, s * 2.0), (s * 0.8, 0.0, s * 2.9), s * 0.16, w, Mat::Plain);
                m.bar(&t, (0.0, 0.0, s * 2.1), (s * 0.3, -s * 0.5, s * 3.1), s * 0.18, w, Mat::Plain);
            }
        }
        K::Palm => {
            let n = if far { 2 } else { 5 };
            for k in 0..n {
                let f = k as f32 / n as f32;
                m.b(&t, f * f * s * 0.9, 0.0, f * s * 3.4, s * 0.38, s * 0.38, s * 3.5 / n as f32, if k % 2 == 0 { c(0x967244) } else { c(0x846238) });
            }
            for j in 0..if far { 4 } else { 7 } {
                let f = yaw(&mv(&t, s * 0.85 + sway, 0.0, s * 3.4), j as f32 * if far { 1.57 } else { 0.9 });
                m.bar(&f, (0.0, 0.0, 0.0), (s, 0.0, s * 0.3), s * 0.3, c(0x48a84a), Mat::Plain);
                m.bar(&f, (s, 0.0, s * 0.3), (s * 1.8, 0.0, -s * 0.35), s * 0.26, c(0x369040), Mat::Plain);
            }
            if !far {
                m.b(&t, s * 0.75, s * 0.25, s * 3.1, s * 0.36, s * 0.36, s * 0.36, c(0x6b4a2a));
            }
        }
        K::Cactus => {
            let g = some(&[0x4c8c46, 0x5a964c, 0x3f7e42], r);
            m.b(&t, 0.0, 0.0, 0.0, s * 0.72, s * 0.72, s * 2.9, g);
            m.b(&t, s * 0.8, 0.0, s * 1.1, s * 1.0, s * 0.46, s * 0.46, g);
            m.b(&t, s * 1.08, 0.0, s * 1.1, s * 0.46, s * 0.46, s * 1.2, lighten(g, 0.06));
            if !far {
                m.b(&t, -s * 0.72, 0.0, s * 0.8, s * 0.9, s * 0.42, s * 0.42, g);
                m.b(&t, -s * 0.98, 0.0, s * 0.8, s * 0.42, s * 0.42, s * 1.3, lighten(g, 0.06));
                m.b(&t, 0.0, 0.0, s * 2.9, s * 0.4, s * 0.4, s * 0.22, if o.snow { ice } else { c(0xff7ab8) });
            }
        }
        K::Jungle => {
            let g = leaf(3, r.fract());
            m.b(&t, 0.0, 0.0, 0.0, s * 0.5, s * 0.5, s * 3.0, c(0x6e5638));
            m.s(&t, sway, 0.0, s * 2.9, s * 2.7, s * 2.5, s * 0.6, g);
            m.s(&t, sway, 0.0, s * 3.5, s * 1.7, s * 1.6, s * 0.55, lighten(g, 0.08));
            if !far {
                m.b(&t, 0.0, 0.0, 0.0, s * 1.3, s * 0.3, s * 0.6, c(0x6e5638));
                m.b(&t, 0.0, 0.0, 0.0, s * 0.3, s * 1.3, s * 0.6, c(0x6e5638));
                m.s(&t, s * 0.7, s * 0.5, s * 1.9, s * 1.3, s * 1.1, s * 0.45, darken(g, 0.08));
                for j in 0..4 {
                    m.b(&t, (j as f32 - 1.5) * s * 0.6, s * 1.05, s * (1.6 + (j % 2) as f32 * 0.4), 0.9, 0.9, s * 1.3, c(0x3f7a34));
                }
            }
        }
        K::Fruit => {
            let kind = (r.clamp(0.0, 0.99) * 4.0) as usize;
            let g = if kind == 2 { c(0xf4a8c8) } else { leaf(b, 0.3) };
            let g = if o.snow { mixc(g, ice, 0.65) } else { g };
            m.b(&t, 0.0, 0.0, 0.0, s * 0.4, s * 0.4, s, bark);
            m.s(&t, sway, 0.0, s * 0.8, s * 1.8, s * 1.8, s * 1.1, g);
            m.s(&t, sway, 0.0, s * 1.9, s * 1.2, s * 1.2, s * 0.5, lighten(g, 0.08));
            let f = c([0xe23a2c, 0xf08a24, 0xffe0ee, 0xf4d83a][kind]);
            for j in 0..if far { 2 } else { 7 } {
                let a = j as f32 * 0.9 + 0.4;
                m.b(&t, a.cos() * s * 0.92, a.sin() * s * 0.92, s * (1.0 + (j % 3) as f32 * 0.3), s * 0.26, s * 0.26, s * 0.26, f);
            }
        }
        K::Cypress => {
            m.b(&t, 0.0, 0.0, 0.0, s * 0.3, s * 0.3, s * 0.5, bark);
            m.s(&t, 0.0, 0.0, s * 0.4, s * 0.95, s * 0.95, s * 2.6, c(0x2c6040));
            m.s(&t, sway, 0.0, s * 3.0, s * 0.6, s * 0.6, s * 1.1, c(0x37704a));
        }
        K::Rock | K::Boulder => {
            let col = if b == 1 || matches!(areas::area_at(o.x, o.y).kind, AK::Canyon | AK::Dust) { some(&[0xb0603a, 0xc47a4a, 0x9a5030], r) } else { some(&[0x84827c, 0x74746f, 0x949088], r) };
            let q = roll(&t, 0.12);
            m.b(&q, 0.0, 0.0, -s * 0.2, s * 1.5, s * 1.15, s * 0.95, col);
            m.b(&yaw(&q, 0.7), s * 0.5, s * 0.3, -s * 0.2, s * 0.9, s * 0.8, s * 0.62, darken(col, 0.09));
            if o.k == K::Boulder {
                shade(m, o.x, o.y, s * 0.8, s * 1.2);
                m.b(&yaw(&q, 0.4), -s * 0.1, -s * 0.1, s * 0.7, s * 0.95, s * 0.8, s * 0.55, lighten(col, 0.07));
            }
            if o.snow {
                m.s(&q, 0.0, 0.0, s * 0.75, s * 1.4, s * 1.05, 1.6, ice);
            }
        }
        K::Butte => {
            // a tower of banded rock
            let red = b == 1 || matches!(areas::area_at(o.x, o.y).kind, AK::Canyon | AK::Dust);
            let n = if far { 3 } else { 5 };
            shade(m, o.x, o.y, s * 0.8, s * 1.7);
            for j in 0..n {
                let k = j as f32 / n as f32;
                let col = if o.snow { c(0x8a8680) } else if red { some(&[0xb0532c, 0xcc7c46, 0x9a4526, 0xd89a60, 0xba6236], (k * 1.7 + r).fract()) } else { some(&[0x84827c, 0x74746f, 0x949088], (k * 1.7 + r).fract()) };
                let w = s * (1.5 - k * 0.5 + if j % 2 == 0 { 0.12 } else { 0.0 });
                m.b(&yaw(&t, j as f32 * 0.22), s * k * 0.12, 0.0, s * 1.9 * k - 1.0, w, w * 0.82, s * 1.9 / n as f32 + 1.0, col);
            }
            m.s(&yaw(&t, 0.9), 0.0, 0.0, s * 1.9, s * 0.9, s * 0.74, 2.0, if o.snow { ice } else { c(0xd09058) });
        }
        K::Stump => {
            m.b(&t, 0.0, 0.0, 0.0, s * 0.8, s * 0.8, s * 0.6, c(0x6a4c32));
            m.b(&t, 0.0, 0.0, s * 0.6, s * 0.72, s * 0.72, 0.8, c(0xd8b27c));
        }
        K::Log => {
            m.b(&t, 0.0, 0.0, 0.0, s * 3.0, s * 0.62, s * 0.62, c(0x6e4e32));
            m.b(&t, 0.0, 0.0, 0.1, s * 3.06, s * 0.46, s * 0.46, c(0xd0a870));
            if !far {
                m.b(&t, s * 0.4, 0.0, s * 0.6, s * 0.9, s * 0.5, 1.0, if o.snow { ice } else { c(0x6a9a48) });
            }
        }
        K::Bush => {
            let g = if o.snow { mixc(leaf(b, r), ice, 0.7) } else { leaf(b, r) };
            m.s(&t, 0.0, 0.0, 0.0, s * 1.5, s * 1.2, s * 0.8, g);
            m.s(&t, s * 0.4, s * 0.25, s * 0.5, s * 0.8, s * 0.8, s * 0.6, lighten(g, 0.07));
        }
        K::Fern => {
            for j in 0..if far { 3 } else { 6 } {
                let q = yaw(&t, j as f32 * 1.05);
                m.bar(&q, (0.0, 0.0, 1.0), (s * 0.9, 0.0, s * 0.55), s * 0.24, c(0x4c9a44), Mat::Plain);
            }
        }
        K::Reed => {
            let g = if b == 1 { c(0xb0a058) } else { some(&[0x7a9a48, 0x90a450, 0x6a8a44], r) };
            for j in 0..if far { 3 } else { 6 } {
                let (dx, dy) = ((hsh(j, o.x as i32, 1) - 0.5) * s * 2.0, (hsh(j, o.y as i32, 2) - 0.5) * s * 1.6);
                let tall = s * (1.4 + hsh(j, o.x as i32, 4));
                m.b(&t, dx + sway, dy, 0.0, 1.3, 1.3, tall, g);
                if j % 2 == 0 {
                    m.b(&t, dx + sway, dy, tall * 0.85, 2.4, 2.4, 5.0, c(0x7a4c2a));
                }
            }
        }
        K::Lily => {
            let bob = (time * 1.1 + r * 9.0).sin() * 0.2;
            m.b(&t, 0.0, 0.0, bob, s * 1.6, s * 1.5, 0.6, some(&[0x4c9a4a, 0x5caa4c, 0x3f8a44], r));
            if r < 0.45 {
                m.b(&t, s * 0.2, 0.0, 0.6 + bob, s * 0.6, s * 0.6, 1.6, c(0xf6b0d4));
                m.b(&t, s * 0.2, 0.0, 2.2 + bob, s * 0.3, s * 0.3, 1.2, c(0xffe27a));
            }
        }
        K::Tuft => {
            let g = color3(paint().land[near(o.x, o.y)]);
            let g = if o.snow { darken(g, 0.18) } else { mixc(lighten(g, 0.12), c(0x8cbc4c), 0.2) };
            for j in 0..3 {
                m.b(&t, (j as f32 - 1.0) * s * 0.42 + sway * 2.0, (j % 2) as f32 * s * 0.4, 0.0, 1.5, 1.5, s * (0.7 + (j % 2) as f32 * 0.5), g);
            }
        }
        K::Flower => {
            let col = some(&[0xe8483a, 0xff7a4a, 0xffd23e, 0xfdf4e0, 0xf494c4, 0xb878e8, 0x6c8cf0], r);
            m.b(&t, sway * 2.0, 0.0, 0.0, 0.9, 0.9, s, c(0x4a8a3c));
            m.b(&t, sway * 2.0, 0.0, s, s * 0.95, s * 0.95, 1.6, col);
            if lod > 1 {
                m.b(&t, sway * 2.0, 0.0, s + 1.6, s * 0.4, s * 0.4, 0.8, c(0xffe070));
            }
        }
        K::Pebble => {
            let g = color3(paint().land[near(o.x, o.y)]);
            m.b(&t, 0.0, 0.0, -0.4, s * 1.3, s, s * 0.65, if r < 0.3 { lighten(g, 0.25) } else { darken(g, 0.22) });
        }
        K::Shroom => {
            let (col, sp) = if r < 0.5 { (c(0x38d8b8), c(0xb8ffe8)) } else { (c(0x9a6aff), c(0xe0ccff)) };
            m.cone(&t, 0.0, 0.0, 0.0, s * 0.3, s * 0.2, s * 1.5, c(0xd8d0b8), Mat::Plain);
            let night = if m.night > 0.15 { Mat::Glow } else { Mat::Plain };
            m.cone(&t, 0.0, 0.0, s * 1.4, s * 1.0, s * 0.35, s * 0.6, col, night);
            if !far {
                m.b(&t, s * 0.4, s * 0.5, s * 1.65, 2.2, 2.2, 1.6, sp);
                m.cone(&t, s * 1.1, s * 0.5, 0.0, s * 0.14, s * 0.12, s * 0.6, c(0xd8d0b8), Mat::Plain);
                m.cone(&t, s * 1.1, s * 0.5, s * 0.55, s * 0.5, s * 0.15, s * 0.3, col, night);
            }
        }
        K::Bulb => {
            m.b(&t, 0.0, 0.0, 0.0, 1.2, 1.2, s * 0.7, c(0xd8d0b8));
            m.part(&t, 0.0, 0.0, s * 0.7, s * 0.8, s * 0.8, s * 0.4, if r < 0.5 { c(0x50e8c8) } else { c(0xa880ff) }, if m.night > 0.15 { Mat::Glow } else { Mat::Plain });
        }
        // crops: every second row is left out far away and its neighbour drawn wider
        K::Lavender | K::Corn | K::Wheat | K::Cabbage | K::Sunny | K::Pumpkin => {
            if far && s > 1.5 && o.k != K::Pumpkin {
                return;
            }
            let wide = if far { 2.3 } else { 1.0 };
            let tip = |g: Color| if o.snow { mixc(g, ice, 0.45) } else { g };
            match o.k {
                K::Lavender => {
                    let col = tip(some(&[0x7a52b8, 0x8c62c8, 0x9a72d4, 0x6c4aa8, 0xa884dc], r));
                    m.b(&t, 0.0, 0.0, 0.0, 37.0, 9.0 * wide, 3.4, c(0x6a8a58));
                    // (each shade a little taller, so rows that run into each other do not flicker)
                    let k = (r * 5.0).floor();
                    m.s(&t, 0.0, 0.0, 3.4, 37.0, 11.0 * wide + k * 0.3, 4.4 + k * 0.2, col);
                    if lod > 1 {
                        for j in 0..3 {
                            m.b(&t, -12.0 + j as f32 * 12.0 + r * 4.0, (j % 2) as f32 * 4.0 - 2.0, 7.8, 5.0, 4.0, 2.2, lighten(col, 0.12));
                        }
                    }
                }
                K::Corn => {
                    let g = tip(some(&[0x4c9038, 0x5a9c3e, 0x43843a], r));
                    m.s(&t, 0.0, 0.0, 0.0, 33.0, 8.0 * wide, 13.0 + r * 4.0, g);
                    for j in 0..if far { 1 } else { 3 } {
                        m.b(&t, -11.0 + j as f32 * 11.0, 0.0, 12.0 + r * 4.0, 3.0, 3.0, 6.0, c(0xf0cc48));
                    }
                }
                K::Wheat => {
                    let g = tip(some(&[0xc89c40, 0xbc9038, 0xd0a84a], r));
                    m.s(&t, sway * 3.0, 0.0, 0.0, 34.4, 17.0 * wide + (r * 3.0).floor() * 0.4, 8.0 + r * 2.0, g);
                }
                K::Cabbage => {
                    m.b(&t, 0.0, 0.0, -0.4, 34.0, 11.0 * wide, 1.6, c(0x7a5836));
                    for j in 0..if far { 2 } else { 3 } {
                        m.b(&yaw(&mv(&t, -11.0 + j as f32 * 11.0, 0.0, 1.0), j as f32), 0.0, 0.0, 0.0, 7.4, 7.4, 5.0, tip(if r < 0.5 { c(0x7ac060) } else { c(0x9ad07a) }));
                    }
                }
                K::Sunny => {
                    for j in 0..2 {
                        let q = mv(&t, -8.0 + j as f32 * 17.0, 0.0, 0.0);
                        m.b(&q, 0.0, 0.0, 0.0, 1.5, 1.5, 17.0, c(0x4a8a3a));
                        m.b(&q, sway, 1.0, 14.0, 10.0, 2.0, 10.0, c(0xf8c828));
                        m.b(&q, sway, 2.2, 16.8, 4.6, 1.0, 4.6, c(0x5a3818));
                    }
                }
                K::Pumpkin => {
                    m.b(&t, 0.0, 0.0, 0.0, 9.0 + r * 4.0, 9.0 + r * 3.0, 7.0, some(&[0xe87a20, 0xf09030, 0xd86a1c], r));
                    m.b(&t, 0.0, 0.0, 7.0, 1.8, 1.8, 2.6, c(0x4a7a30));
                }
                _ => {}
            }
        }
        K::Bale => {
            m.cyl(&roll(&mv(&t, 0.0, -s * 0.5, s * 0.62), PI / 2.0), 0.0, 0.0, 0.0, s * 0.7, s * 1.1, if o.snow { c(0xe8e4d0) } else { c(0xdcb850) });
        }
        K::Rail => {
            for z in [4.0, 9.0] {
                m.b(&t, 0.0, 0.0, z, s, 1.2, 1.6, c(0xd8d0bc));
            }
            m.b(&t, -s / 2.0, 0.0, 0.0, 2.0, 2.0, 12.0, c(0xc8bea6));
        }
        K::Umbrella => {
            let col = some(&[0xe84a3e, 0x3a8ae0, 0xf4c030, 0xf070b0, 0x30b8a0], r);
            m.b(&t, 6.0, 5.0, 0.2, 9.0, 20.0, 0.6, some(&[0xf0f0f0, 0x60c0e0, 0xf0a0c0, 0xf0d860], (r * 3.7).fract()));
            m.b(&t, 0.0, 0.0, 0.0, 1.4, 1.4, 19.0, c(0xf0ead8));
            m.cone(&t, 0.0, 0.0, 17.0, s, 1.0, 6.0, col, Mat::Plain);
            if !far {
                m.cone(&t, 0.0, 0.0, 19.4, s * 0.62, 1.0, 4.4, c(0xf6f2e8), Mat::Plain);
                if (r * 9.0).fract() < 0.4 && b != 2 {
                    crate::builds::person(m, &scl(&yaw(&mv(&t, 17.0, 4.0, 0.0), r * 9.0), 0.56), (r * 90.0) as i32, 0.0);
                }
            }
        }
        K::Board => {
            for j in 0..3 {
                let q = roll(&mv(&t, j as f32 * 9.0 - 9.0, 0.0, 0.0), -0.18);
                m.b(&q, 0.0, 0.0, 0.0, 6.0, 1.6, 27.0 - (j % 2) as f32 * 4.0, some(&[0x40c0d8, 0xf0603a, 0xf4d040], j as f32 / 3.0));
                m.b(&q, 0.0, 0.9, 2.0, 1.2, 0.6, 22.0, c(0xffffff));
            }
            m.b(&t, 0.0, -3.4, 14.0, 32.0, 1.6, 1.6, c(0x8a6540));
        }
        K::Bones => {
            let w = c(0xeee6d2);
            m.b(&t, 13.0, 0.0, 0.0, 9.0, 8.0, 7.0, w);
            m.b(&t, 18.0, 0.0, 0.0, 5.0, 5.0, 4.0, w);
            for sd in [-1.0, 1.0] {
                m.bar(&t, (12.0, sd * 4.0, 6.0), (15.0, sd * 11.0, 11.0), 1.8, w, Mat::Plain);
            }
            m.b(&t, -4.0, 0.0, 6.6, 26.0, 1.8, 1.8, w);
            for j in 0..4 {
                for sd in [-1.0, 1.0] {
                    m.bar(&t, (-j as f32 * 5.0 + 5.0, 0.0, 7.0), (-j as f32 * 5.0 + 5.0, sd * 6.5, 0.0), 1.3, w, Mat::Plain);
                }
            }
        }
        K::Tire => {
            for j in 0..(1 + (r * 3.0) as i32) {
                m.cyl(&t, j as f32 * 0.8, 0.0, j as f32 * 4.0, 7.0, 3.8, c(0x26282c));
            }
            m.cyl(&t, 0.0, 0.0, 0.1 + (r * 3.0).floor() * 4.0 + 3.8, 3.2, 0.3, c(0x5a5e64));
        }
        K::Barrel => {
            m.cyl(&t, 0.0, 0.0, 0.0, 4.6, 11.0, some(&[0xc05a30, 0x3a6a9a, 0x8a6a40, 0x4a8a5a], r));
            m.cyl(&t, 0.0, 0.0, 5.0, 4.9, 1.2, c(0x50545a));
            if r < 0.5 {
                crate_box(m, &t, 11.0, 2.0, 0.0, 9.0, c(0xa8804c));
            }
        }
        K::Flamingo => {
            let p = c(0xff7ab4);
            m.b(&t, 0.0, 0.0, 0.0, 0.8, 0.8, 7.0, c(0x9aa0a6));
            m.b(&t, 0.0, 0.0, 7.0, 8.0, 4.0, 4.4, p);
            m.b(&t, 4.4, 0.0, 9.0, 1.6, 1.6, 6.4, p);
            m.b(&t, 5.6, 0.0, 14.4, 3.4, 2.0, 2.0, p);
            m.b(&t, 7.6, 0.0, 14.2, 1.4, 1.2, 1.4, c(0x22252a));
        }
        K::Vent => {
            m.cone(&t, 0.0, 0.0, 0.0, s * 0.9, s * 0.5, 3.0, c(0xd8b080), Mat::Plain);
            m.cyl(&t, 0.0, 0.0, 3.0, s * 0.4, 0.3, c(0x3cc8c0));
            for j in 0..if far { 1 } else { 3 } {
                let p = (time * 0.22 + j as f32 / 3.0 + r).fract();
                m.ball(&at(o.x, o.y, o.h), p * 9.0, 0.0, 4.0 + p * 36.0, 3.0 + p * 7.0, Color::new(0.95, 0.97, 1.0, 0.26 * (1.0 - p)), Mat::Plain);
            }
        }
        K::Leaves => {
            m.s(&t, 0.0, 0.0, 0.0, s * 1.9, s * 1.6, s * 0.35, leaf(b, 2.0 + r));
            m.s(&t, 1.0, 0.0, s * 0.35, s * 1.1, s, s * 0.3, leaf(b, 2.0 + (r * 3.0).fract()));
        }
        K::Pole => {
            let w = c(0x6e5236);
            m.b(&t, 0.0, 0.0, 0.0, 2.6, 2.6, 46.0, w);
            m.b(&t, 0.0, 0.0, 40.0, 1.8, 20.0, 1.8, w);
            for sd in [-8.0, 8.0] {
                m.b(&t, 0.0, sd, 41.8, 1.4, 1.4, 2.4, c(0xc8e0e8));
            }
            if !far {
                // wires sag to the next pole
                let (axis, line, a) = if r < 0.5 { (0, (o.y / ROAD).round() as i32, o.x) } else { (1, (o.x / ROAD).round() as i32, o.y) };
                let (nx, ny, _) = on_road(axis, line, a + 200.0);
                let k = (nx / ROAD, ny / ROAD);
                let more = if axis == 0 { areas::road(0, k.0.floor() as i32, line) } else { areas::road(1, line, k.1.floor() as i32) };
                let (nx, ny) = if axis == 0 { (nx, ny - 33.0) } else { (nx - 33.0, ny) };
                if more == Road::Country && depth(nx, ny) < -10.0 && !under_street(nx, ny) {
                    let w = at(0.0, 0.0, 0.0);
                    let mid = ((o.x + nx) / 2.0, (o.y + ny) / 2.0, 36.0);
                    for sd in [-8.0, 8.0] {
                        let (dx, dy) = if axis == 0 { (0.0, sd) } else { (sd, 0.0) };
                        m.bar(&w, (o.x + dx, o.y + dy, 46.0), (mid.0 + dx, mid.1 + dy, mid.2), 0.7, c(0x24262a), Mat::Plain);
                        m.bar(&w, (mid.0 + dx, mid.1 + dy, mid.2), (nx + dx, ny + dy, 46.0), 0.7, c(0x24262a), Mat::Plain);
                    }
                }
            }
        }
        K::Post => {
            m.b(&t, 0.0, 0.0, 0.0, 2.0, 2.0, 8.0, c(0xe8e4d8));
            m.b(&t, 0.0, 0.0, 5.4, 2.2, 2.2, 1.6, c(0xd04030));
        }
    }
}

// ---------- homes in the hamlets ----------

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum H {
    /// a house: number picks its colours
    Home(u8),
    Shack,
    Cabin,
    Van,
    Tent,
    Barn,
    Gas,
    Diner,
    Screen,
    Coach,
    Boats,
    Tank,
    Mill,
    Fish,
    Bar,
    Truck,
    Office,
}
/// Buildings of the hamlets: place in blocks, what it is, which way it is turned. Blocks keep their middles free.
pub(crate) const HOUSES: [(f32, f32, H, f32); 56] = [
    // Miller's Farm
    (7.2, 24.2, H::Home(0), 0.05),
    (7.62, 24.12, H::Barn, 0.0),
    (7.18, 24.72, H::Home(3), -0.1),
    (6.8, 24.45, H::Shack, 0.2),
    // Gas & Go
    (8.3, 27.18, H::Gas, 0.0),
    (8.84, 27.22, H::Home(1), 0.1),
    (8.86, 27.78, H::Cabin, -0.1),
    (8.5, 27.92, H::Truck, 0.2),
    // The Roadhouse
    (6.18, 21.26, H::Home(2), 0.1),
    (6.85, 21.3, H::Diner, 0.0),
    (6.18, 21.78, H::Cabin, -0.15),
    (6.84, 21.8, H::Truck, 0.4),
    // Drive-in
    (11.45, 28.13, H::Screen, 0.0),
    (11.85, 28.42, H::Office, 0.0),
    (11.2, 28.8, H::Home(4), 0.1),
    (11.84, 28.76, H::Home(1), -0.1),
    // Rail camp
    (16.32, 28.16, H::Coach, 0.05),
    (16.84, 28.26, H::Home(2), 0.0),
    (16.24, 28.84, H::Coach, -0.08),
    (16.82, 28.8, H::Shack, 0.2),
    // Marina
    (20.2, 28.22, H::Home(5), 0.0),
    (20.62, 28.12, H::Boats, 0.0),
    (20.16, 28.76, H::Home(1), 0.1),
    (20.8, 28.85, H::Office, 0.0),
    // Water tower village
    (10.4, 6.14, H::Tank, 0.0),
    (10.84, 6.2, H::Home(3), 0.1),
    (10.2, 6.82, H::Home(0), -0.1),
    (10.84, 6.78, H::Cabin, 0.1),
    (9.7, 6.5, H::Home(5), 0.0),
    // Sawmill
    (22.5, 6.14, H::Mill, 0.0),
    (22.86, 6.5, H::Cabin, 0.1),
    (22.2, 6.82, H::Cabin, -0.1),
    (22.84, 6.86, H::Home(2), 0.0),
    // Fish market
    (29.4, 10.16, H::Fish, 0.0),
    (29.76, 10.22, H::Home(5), 0.0),
    (29.24, 10.86, H::Shack, 0.1),
    (29.74, 10.82, H::Home(1), -0.1),
    // Trailer park
    (2.14, 2.16, H::Van, 0.3),
    (2.84, 2.2, H::Van, -0.3),
    (2.14, 2.82, H::Van, -0.2),
    (2.84, 2.84, H::Van, 0.25),
    (1.72, 2.5, H::Van, 1.4),
    // Truck stop
    (25.18, 21.42, H::Truck, 0.1),
    (25.84, 21.3, H::Diner, 0.0),
    (25.2, 21.84, H::Home(4), 0.0),
    (25.82, 21.82, H::Truck, -0.15),
    // Racetrack
    (29.4, 22.12, H::Office, 0.0),
    (29.78, 22.3, H::Van, 0.2),
    (29.42, 22.88, H::Home(4), 0.0),
    (29.78, 22.84, H::Barn, 0.0),
    // Mining camp
    (3.32, 10.16, H::Tent, 0.2),
    (3.84, 10.2, H::Shack, -0.1),
    (3.26, 10.86, H::Cabin, 0.1),
    (3.84, 10.82, H::Tent, -0.3),
    // Beach bar
    (29.44, 15.15, H::Bar, 0.0),
    (29.2, 15.82, H::Shack, 0.1),
];
/// Where the homes of a hamlet have their front doors, for whoever lives there.
#[allow(dead_code)]
pub fn doors(bx: i32, by: i32) -> Vec<(f32, f32)> {
    HOUSES.iter().filter(|h| (h.0 as i32, h.1 as i32) == (bx, by) && !matches!(h.2, H::Tank | H::Truck | H::Screen | H::Boats)).map(|h| (h.0 * ROAD, h.1 * ROAD + 48.0)).collect()
}

fn window(m: &mut M, t: &T, x: f32, y: f32, h: f32, w: f32, d: f32, tall: f32) {
    let (col, mat) = if m.night > 0.15 { (c(0xffd68a), Mat::Glow) } else { (c(0x3a5468), Mat::Plain) };
    m.part(t, x, y, h, w, d, tall, col, mat);
}
fn smoke(m: &mut M, x: f32, y: f32, h: f32, time: f32) {
    for j in 0..3 {
        let p = (time * 0.18 + j as f32 * 0.33 + x * 0.01).fract();
        m.ball(&at(x, y, 0.0), p * 14.0, -p * 5.0, h + p * 34.0, 2.6 + p * 5.0, Color::new(0.85, 0.87, 0.9, 0.28 * (1.0 - p)), Mat::Plain);
    }
}
fn cap(col: Color) -> Color {
    if biome() == 2 { c(0xe8f0f7) } else { col }
}
/// A pitched-roof house w wide and d deep with a porch, door, windows and chimney.
fn cottage(m: &mut M, t: &T, w: f32, d: f32, tall: f32, wall: Color, roof: Color, lod: u8) {
    m.b(t, 0.0, 0.0, 0.0, w + 3.0, d + 3.0, 2.4, c(0x7c7870));
    m.b(t, 0.0, 0.0, 2.0, w, d, tall, wall);
    m.gable(t, 0.0, 0.0, tall + 2.0, w + 8.0, d + 9.0, d * 0.36, cap(roof), lighten(wall, 0.08));
    m.b(t, w * 0.28, -d * 0.12, tall + 4.0, 6.0, 6.0, d * 0.36 + 4.0, c(0x8a5a4a));
    if lod == 0 {
        window(m, t, 0.0, d / 2.0 + 0.5, 9.0, w * 0.6, 1.0, 7.0);
        return;
    }
    let trim = c(0xf0ebde);
    m.b(t, 0.0, d / 2.0 + 0.6, 2.0, 11.0, 1.6, 17.0, trim);
    m.b(t, 0.0, d / 2.0 + 1.2, 2.0, 8.4, 1.6, 15.0, darken(roof, 0.2));
    for s in [-1.0, 1.0] {
        m.b(t, s * w * 0.31, d / 2.0 + 0.4, 8.0, 13.0, 1.4, 11.0, trim);
        window(m, t, s * w * 0.31, d / 2.0 + 0.9, 9.2, 10.6, 1.4, 8.6);
        m.b(t, s * w * 0.31, d / 2.0 + 2.4, 5.6, 12.0, 3.6, 2.6, c(0x8a6540));
        for j in 0..3 {
            m.b(t, s * w * 0.31 - 4.0 + j as f32 * 4.0, d / 2.0 + 2.4, 8.2, 2.4, 2.4, 2.0, c([0xf05a5a, 0xffd050, 0xf08ac0][j]));
        }
        window(m, t, s * (w / 2.0 + 0.3), 0.0, 9.0, 1.2, 10.0, 8.6);
        m.b(t, s * 9.0, d / 2.0 + 9.6, 2.0, 1.8, 1.8, 15.6, trim);
    }
    m.s(t, 0.0, d / 2.0 + 6.0, 0.0, 24.0, 10.0, 2.4, c(0xa07a50));
    m.b(t, 0.0, d / 2.0 + 5.6, 17.6, 25.0, 12.0, 1.8, cap(roof));
}
fn wheel(m: &mut M, t: &T, x: f32, y: f32, r: f32) {
    let w = roll(&mv(t, x, y, r), PI / 2.0);
    m.cyl(&w, 0.0, 0.0, -1.6, r, 3.2, c(0x1c1e22));
    m.cyl(&w, 0.0, 0.0, -2.0, r * 0.5, 4.0, c(0xa8b0b8));
}
/// Fairy lights strung between two points.
fn lights_on_string(m: &mut M, a: (f32, f32, f32), b: (f32, f32, f32), n: i32, time: f32) {
    let o = at(0.0, 0.0, 0.0);
    let p = |k: f32| (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k, a.2 + (b.2 - a.2) * k - (k * PI).sin() * 9.0);
    for i in 0..n {
        let (u, v) = (p(i as f32 / n as f32), p((i + 1) as f32 / n as f32));
        m.bar(&o, u, v, 0.6, c(0x2a2a2e), Mat::Plain);
        let on = (time * 1.5 + i as f32 * 0.4).sin() > -0.6;
        m.e(&o, v.0, v.1, v.2 - 2.6, 2.4, 2.4, 2.8, if on { c([0xffe08a, 0xff7a6a, 0x7affc0, 0x8ab8ff][(i % 4) as usize]) } else { c(0x8a7a60) });
    }
}

/// How wide, deep and tall a hamlet building is.
fn bulk(k: H) -> (f32, f32, f32) {
    match k {
        H::Barn => (84.0, 62.0, 56.0),
        H::Gas => (84.0, 66.0, 34.0),
        H::Diner => (78.0, 50.0, 40.0),
        H::Screen => (128.0, 22.0, 78.0),
        H::Coach => (92.0, 32.0, 30.0),
        H::Boats => (72.0, 56.0, 34.0),
        H::Tank => (46.0, 46.0, 92.0),
        H::Mill => (100.0, 60.0, 46.0),
        H::Fish => (84.0, 48.0, 34.0),
        H::Bar => (90.0, 56.0, 36.0),
        H::Truck => (74.0, 26.0, 26.0),
        H::Van => (58.0, 32.0, 26.0),
        H::Tent => (46.0, 38.0, 26.0),
        H::Shack => (46.0, 40.0, 30.0),
        _ => (62.0, 48.0, 42.0),
    }
}
fn house(m: &mut M, t: &T, k: H, time: f32, lod: u8, x: f32, y: f32) {
    let near = lod > 0;
    let wood = c(0x8a6238);
    match k {
        H::Home(i) => {
            let i = i as usize % 6;
            let wall = c([0xe8dcc0, 0x8ab0c4, 0xc88a5c, 0xd8c070, 0xb0c49a, 0xe0eef0][i]);
            let roof = c([0xa84a38, 0x4a5a74, 0x5a4634, 0x7a4a38, 0x4a6a50, 0x3a7a9a][i]);
            cottage(m, t, 54.0, 38.0, 21.0, wall, roof, lod);
            if near {
                smoke(m, x + 15.0, y - 5.0, 44.0, time);
            }
        }
        H::Cabin => {
            let log = c(0x7e5634);
            for j in 0..5 {
                m.b(t, 0.0, 0.0, j as f32 * 4.0, 48.0 + (j % 2) as f32 * 2.0, 36.0 + (j % 2) as f32 * 2.0, 4.0, if j % 2 == 0 { log } else { darken(log, 0.14) });
            }
            m.gable(t, 0.0, 0.0, 20.0, 56.0, 46.0, 17.0, cap(c(0x4c6a44)), log);
            m.b(t, -15.0, -6.0, 18.0, 8.0, 8.0, 26.0, c(0x84807a));
            m.b(t, 6.0, 19.6, 0.0, 10.0, 1.4, 15.0, c(0x4a3222));
            window(m, t, -11.0, 19.6, 6.0, 12.0, 1.6, 8.0);
            if near {
                m.b(t, 30.0, 6.0, 0.0, 9.0, 22.0, 9.0, c(0xa87c4c));
                m.b(t, 6.0, 26.0, 0.0, 22.0, 10.0, 1.8, wood);
                smoke(m, x - 15.0, y - 6.0, 46.0, time);
            }
        }
        H::Shack => {
            let w = c(0x8f7c62);
            m.b(t, 0.0, 0.0, 0.0, 36.0, 30.0, 20.0, w);
            let q = roll(&mv(t, 0.0, 0.0, 21.0), 0.16);
            m.b(&q, 0.0, 0.0, 0.0, 44.0, 40.0, 2.0, cap(c(0x8a5a40)));
            m.b(t, 7.0, 15.6, 0.0, 9.0, 1.4, 14.0, c(0x4c5a52));
            window(m, t, -9.0, 15.6, 7.0, 10.0, 1.4, 7.0);
            if near {
                for j in 0..5 {
                    m.b(t, -15.0 + j as f32 * 7.5, 15.2, 0.0, 1.0, 0.8, 19.0, darken(w, 0.2));
                }
                m.cyl(t, 12.0, -6.0, 20.0, 2.0, 10.0, c(0x5a5e64));
                m.b(t, 24.0, 8.0, 0.0, 9.0, 9.0, 9.0, c(0xa8804c));
            }
        }
        H::Van => {
            let col = some(&[0xf0eee4, 0x9ad0d0, 0xf0c8a0, 0xc8d8a0], hsh(x as i32, y as i32, 7));
            let stripe = some(&[0xe0683a, 0x3a9a9a, 0xd04a6a, 0xe0b030], hsh(x as i32, y as i32, 8));
            m.b(t, 0.0, 0.0, 4.0, 52.0, 24.0, 18.0, col);
            m.b(t, 0.0, 0.0, 9.0, 52.6, 24.6, 3.0, stripe);
            m.s(t, 0.0, 0.0, 22.0, 48.0, 20.0, 2.0, cap(lighten(col, 0.1)));
            for sx in [-13.0, 13.0] {
                for sd in [-11.0, 11.0] {
                    wheel(m, t, sx, sd, 5.0);
                }
            }
            window(m, t, -14.0, 12.4, 12.0, 13.0, 1.0, 7.0);
            window(m, t, 15.0, 12.4, 12.0, 11.0, 1.0, 7.0);
            m.b(t, 1.0, 12.6, 3.0, 8.0, 1.0, 16.0, darken(col, 0.18));
            if near {
                let q = roll(&mv(t, -4.0, 12.0, 21.0), 0.25);
                m.b(&q, 0.0, 8.0, 0.0, 34.0, 17.0, 1.0, stripe);
                for sx in [-20.0, 12.0] {
                    m.b(t, sx, 27.0, 0.0, 1.2, 1.2, 17.0, c(0xc0c4c8));
                }
                m.b(t, 1.0, 17.0, 0.0, 10.0, 6.0, 2.4, c(0x8a8e94));
                m.cyl(t, -16.0, 22.0, 0.0, 6.0, 7.0, c(0xe8e4d8));
                m.b(t, 18.0, -4.0, 24.0, 7.0, 7.0, 3.0, c(0xb8c0c8));
            }
        }
        H::Tent => {
            m.gable(t, 0.0, 0.0, 0.0, 40.0, 34.0, 24.0, cap(c(0xc8b07a)), c(0xb89c64));
            m.b(t, 20.4, 0.0, 0.0, 0.8, 10.0, 13.0, c(0x3a3024));
            if near {
                m.b(t, 28.0, 10.0, 0.0, 9.0, 7.0, 6.0, c(0x5c7a4a));
                m.b(t, 0.0, 22.0, 0.0, 14.0, 6.0, 5.0, wood);
            }
        }
        H::Barn => barn(m, t, lod),
        H::Gas => {
            m.ground(x - 44.0, y - 34.0, 88.0, 72.0, 2.35, c(0x4e5256), false, 40.0);
            m.b(t, 0.0, -20.0, 0.0, 62.0, 22.0, 20.0, c(0xf0ece0));
            m.b(t, 0.0, -20.0, 18.0, 66.0, 26.0, 5.0, c(0xd8402e));
            window(m, t, -8.0, -8.6, 4.0, 36.0, 1.0, 12.0);
            m.b(t, 20.0, -8.6, 0.0, 9.0, 1.2, 15.0, c(0x3a6a8a));
            for sx in [-28.0, 28.0] {
                m.b(t, sx, 18.0, 0.0, 3.0, 3.0, 27.0, c(0xd8dce0));
            }
            m.b(t, 0.0, 18.0, 27.0, 74.0, 26.0, 4.0, c(0xf4f4f0));
            m.b(t, 0.0, 31.3, 27.0, 74.4, 1.0, 4.3, c(0xd8402e));
            for sx in [-13.0, 13.0] {
                m.b(t, sx, 18.0, 0.0, 6.0, 5.0, 12.0, c(0xd8402e));
                m.e(t, sx, 20.8, 7.0, 4.0, 0.8, 3.0, c(0xd8f0ff));
                m.e(t, sx, 18.0, 26.0, 14.0, 5.0, 0.9, c(0xf4faff));
            }
            if near {
                m.b(t, 40.0, 28.0, 0.0, 2.4, 2.4, 34.0, c(0xb8c0c8));
                m.e(t, 40.0, 28.0, 32.0, 20.0, 4.0, 12.0, c(0xffd040));
                m.b(t, 40.0, 30.2, 35.0, 13.0, 1.0, 6.0, c(0xd8402e));
            }
        }
        H::Diner => {
            m.b(t, 0.0, 0.0, 0.0, 70.0, 34.0, 20.0, c(0xc4ccd4));
            m.b(t, 0.0, 0.0, 5.0, 70.8, 34.8, 2.4, c(0xe04848));
            m.b(t, 0.0, 0.0, 17.0, 73.0, 37.0, 4.0, c(0xe04848));
            m.s(t, 0.0, 0.0, 21.0, 64.0, 28.0, 2.0, cap(c(0x9aa4ae)));
            window(m, t, -14.0, 17.4, 8.0, 34.0, 1.0, 8.0);
            window(m, t, 24.0, 17.4, 8.0, 14.0, 1.0, 8.0);
            m.b(t, 10.0, 17.6, 0.0, 8.0, 1.0, 15.0, c(0x3a4a5a));
            m.b(t, 0.0, 8.0, 23.0, 44.0, 3.0, 14.0, c(0x1c2026));
            let on = (time * 0.7).fract() > 0.08;
            m.e(t, 0.0, 9.8, 25.0, 38.0, 0.8, 4.0, if on { c(0xff5a7a) } else { c(0x6a2a3a) });
            m.e(t, 0.0, 9.8, 31.0, 26.0, 0.8, 3.6, c(0x6affe0));
            if near {
                for sx in [-24.0, 0.0, 26.0] {
                    m.b(t, sx, 27.0, 0.0, 12.0, 6.0, 6.0, c(0xb87a48));
                }
            }
        }
        H::Screen => {
            for sx in [-44.0, 0.0, 44.0] {
                m.b(t, sx, -6.0, 0.0, 4.0, 6.0, 40.0, c(0x5a6068));
                m.bar(t, (sx, -8.0, 30.0), (sx, -20.0, 0.0), 2.4, c(0x5a6068), Mat::Plain);
            }
            m.b(t, 0.0, 0.0, 16.0, 122.0, 5.0, 60.0, c(0x2a2e36));
            // the film: a chase through the desert that never ends
            let night = m.night > 0.15;
            let mat = if night { Mat::Glow } else { Mat::Plain };
            let z = |m: &mut M, sx: f32, h: f32, w: f32, tall: f32, col: u32, d: f32| m.part(t, sx, 3.0 + d, h, w, 0.6, tall, c(col), mat);
            z(m, 0.0, 19.0, 114.0, 54.0, 0xf0a060, 0.0);
            z(m, 0.0, 19.0, 114.0, 18.0, 0xa85a38, 0.4);
            z(m, 26.0, 48.0, 14.0, 14.0, 0xfff0b0, 0.4);
            for j in 0..3 {
                let p = ((j as f32 / 3.0 - time * 0.12).rem_euclid(1.0) - 0.5) * 96.0;
                z(m, p, 37.0, 14.0, 12.0 + j as f32 * 5.0, 0x7a3a28, 0.5);
            }
            let hop = (time * 9.0).sin().abs() * 1.6;
            z(m, -12.0 + (time * 0.6).sin() * 12.0, 27.0 + hop, 20.0, 6.0, 0x2a6ad0, 1.0);
            z(m, -13.0 + (time * 0.6).sin() * 12.0, 33.0 + hop, 11.0, 5.0, 0x1c2a40, 1.0);
        }
        H::Office => {
            cottage(m, t, 40.0, 30.0, 18.0, c(0xe4b860), c(0x3a5a7a), lod);
            if near {
                m.b(t, 0.0, 6.0, 34.0, 30.0, 2.0, 9.0, c(0x1c2026));
                m.e(t, 0.0, 7.4, 36.0, 25.0, 0.8, 5.0, c(0xffd84a));
            }
        }
        H::Coach => {
            let col = if hsh(x as i32, 1, 1) < 0.5 { c(0x8a2f34) } else { c(0x2f5a48) };
            for s in [-7.0, 7.0] {
                m.b(t, 0.0, s, 0.4, 92.0, 2.0, 2.0, c(0x9aa2aa));
            }
            for sx in [-30.0, -20.0, 20.0, 30.0] {
                for sd in [-8.0, 8.0] {
                    wheel(m, t, sx, sd, 4.4);
                }
            }
            m.b(t, 0.0, 0.0, 7.0, 84.0, 24.0, 16.0, col);
            m.b(t, 0.0, 0.0, 7.0, 84.8, 24.8, 2.4, c(0xe0c060));
            m.s(t, 0.0, 0.0, 23.0, 86.0, 22.0, 3.0, cap(c(0x4a4e54)));
            for j in 0..5 {
                window(m, t, -32.0 + j as f32 * 13.0, 12.4, 12.0, 8.4, 1.0, 7.4);
            }
            m.b(t, 34.0, 12.4, 7.0, 8.0, 1.0, 14.0, c(0xe0c060));
            if near {
                m.b(t, 34.0, 18.0, 0.0, 12.0, 8.0, 4.0, wood);
                m.cyl(t, -34.0, 0.0, 26.0, 2.0, 9.0, c(0x3a3e44));
                smoke(m, x - 34.0, y, 38.0, time);
                m.b(t, -10.0, 20.0, 0.0, 20.0, 6.0, 5.0, c(0x8a5a30));
            }
        }
        H::Boats => {
            m.b(t, 0.0, -8.0, 0.0, 60.0, 34.0, 22.0, c(0x4a86a8));
            m.gable(t, 0.0, -8.0, 22.0, 68.0, 42.0, 12.0, cap(c(0xe8e8e4)), c(0x4a86a8));
            m.b(t, -12.0, 9.4, 0.0, 26.0, 1.4, 17.0, c(0x1c2830));
            window(m, t, 18.0, 9.4, 7.0, 12.0, 1.4, 8.0);
            crate::animals::rowboat(m, &mv(t, -12.0, 24.0, 2.0), c(0xd84a3a));
            crate::animals::rowboat(m, &mv(t, 20.0, 26.0, 2.0), c(0xf0d050));
        }
        H::Tank => {
            for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                m.bar(t, (a * 17.0, b * 17.0, 0.0), (a * 10.0, b * 10.0, 52.0), 3.0, c(0x8a929c), Mat::Plain);
                if near {
                    m.bar(t, (a * 17.0, b * 17.0, 2.0), (-a * 12.0, b * 12.0, 38.0), 1.2, c(0x8a929c), Mat::Plain);
                }
            }
            m.cyl(t, 0.0, 0.0, 50.0, 25.0, 2.6, c(0x6a727c));
            m.cyl(t, 0.0, 0.0, 52.6, 21.0, 22.0, c(0xe8ece8));
            m.cyl(t, 0.0, 0.0, 60.0, 21.4, 6.0, c(0xe0503a));
            m.cone(t, 0.0, 0.0, 74.6, 23.0, 2.0, 11.0, cap(c(0xe0503a)), Mat::Plain);
            m.b(t, 0.0, 0.0, 0.0, 4.0, 4.0, 52.0, c(0x9aa2aa));
        }
        H::Mill => {
            m.b(t, 0.0, -10.0, 0.0, 88.0, 34.0, 25.0, c(0x9a6a3c));
            for j in 0..9 {
                m.b(t, -40.0 + j as f32 * 10.0, 7.4, 0.0, 1.0, 0.8, 24.0, c(0x7e5430));
            }
            m.gable(t, 0.0, -10.0, 25.0, 96.0, 44.0, 17.0, cap(c(0x6a7a84)), c(0x9a6a3c));
            m.b(t, -18.0, 7.8, 0.0, 34.0, 1.2, 19.0, c(0x24201c));
            window(m, t, 22.0, 7.8, 8.0, 14.0, 1.2, 9.0);
            // the saw bench: a log creeping through a spinning blade
            m.b(t, -18.0, 20.0, 0.0, 70.0, 9.0, 6.0, c(0x5a6068));
            let p = (time * 0.12).fract();
            m.b(t, -44.0 + p * 40.0, 20.0, 6.0, 26.0, 6.0, 6.0, c(0x8a5c34));
            let q = pitch(&mv(t, -14.0, 20.0, 8.0), time * 11.0);
            for j in 0..4 {
                m.b(&pitch(&q, j as f32 * 0.785), 0.0, 0.0, -10.0, 4.0, 1.2, 20.0, c(0xd8dee4));
            }
            m.cone(t, 34.0, 24.0, 0.0, 14.0, 2.0, 10.0, c(0xe4c48a), Mat::Plain);
        }
        H::Fish => {
            m.b(t, 0.0, -8.0, 0.0, 76.0, 26.0, 18.0, c(0xd8e4e4));
            m.gable(t, 0.0, -4.0, 20.0, 84.0, 46.0, 12.0, cap(c(0x2f8a9a)), c(0xd8e4e4));
            for j in 0..4 {
                let sx = -30.0 + j as f32 * 20.0;
                m.b(t, sx, 11.0, 0.0, 17.0, 9.0, 6.0, c(0x9a7248));
                m.b(t, sx, 11.0, 6.0, 15.0, 7.0, 1.2, c(0xdff2fa));
                for i in 0..3 {
                    m.b(t, sx - 4.0 + i as f32 * 4.0, 11.0, 7.2, 2.0, 5.0, 1.2, some(&[0x8ab0c8, 0xf09078, 0xc8d0a0], ((i + j) % 3) as f32 / 3.0));
                }
                m.b(t, sx + 9.0, 18.0, 0.0, 1.6, 1.6, 20.0, c(0xf0ece0));
            }
            let q = mv(t, 0.0, 19.0, 26.0);
            m.b(&q, 0.0, 0.0, 0.0, 24.0, 2.0, 9.0, c(0xf0903a));
            m.b(&q, -16.0, 0.0, 1.0, 7.0, 2.0, 7.0, c(0xf0903a));
            m.b(&q, 7.0, 1.2, 4.6, 2.0, 1.0, 2.0, c(0x202020));
        }
        H::Bar => {
            let thatch = cap(c(0xd8b060));
            m.s(t, 0.0, 0.0, 0.0, 84.0, 52.0, 2.0, c(0xb88a58));
            m.b(t, 0.0, -14.0, 2.0, 60.0, 14.0, 20.0, c(0xa07040));
            m.b(t, 0.0, 4.0, 2.0, 58.0, 6.0, 11.0, c(0x8a5a34));
            m.b(t, 0.0, 4.0, 13.0, 62.0, 9.0, 1.4, c(0xe0b070));
            for j in 0..5 {
                m.e(t, -20.0 + j as f32 * 10.0, -6.8, 15.0, 3.0, 1.0, 6.0, c([0x50e0c0, 0xff7a9a, 0xffd050, 0x7aa8ff, 0x9aff7a][j as usize]));
                m.cyl(t, -22.0 + j as f32 * 11.0, 13.0, 2.0, 2.8, 7.0, c(0xd04a4a));
            }
            for (a, b) in [(-34.0, -20.0), (34.0, -20.0), (-34.0, 18.0), (34.0, 18.0)] {
                m.b(t, a, b, 2.0, 2.6, 2.6, 22.0, c(0x7a5230));
            }
            m.gable(t, 0.0, 0.0, 23.0, 86.0, 54.0, 17.0, thatch, darken(thatch, 0.15));
            if near {
                lights_on_string(m, (x - 36.0, y + 22.0, 25.0), (x + 36.0, y + 22.0, 25.0), 9, time);
                let col = c(0xff70c0);
                m.e(t, 0.0, 28.0, 25.0, 36.0, 1.4, 6.0, col);
            }
        }
        H::Truck => {
            let col = some(&[0xd84a3a, 0x3a78c8, 0xe8b030, 0x3a9a6a], hsh(x as i32, y as i32, 9));
            for sx in [-26.0, -17.0, 20.0, 29.0] {
                for sd in [-9.0, 9.0] {
                    wheel(m, t, sx, sd, 4.6);
                }
            }
            m.b(t, -10.0, 0.0, 6.0, 48.0, 20.0, 21.0, c(0xe8ecee));
            m.b(t, -10.0, 0.0, 13.0, 48.6, 20.6, 4.0, col);
            m.b(t, 25.0, 0.0, 4.0, 17.0, 19.0, 17.0, col);
            m.b(t, 28.0, 0.0, 12.0, 11.6, 19.4, 6.4, c(0x24323e));
            m.e(t, 33.8, 0.0, 6.0, 0.8, 15.0, 2.4, c(0xfff0c0));
            m.cyl(t, 15.6, 8.0, 10.0, 1.2, 20.0, c(0xc0c8d0));
        }
    }
}
fn barn(m: &mut M, t: &T, lod: u8) {
    let red = c(0xb23a2c);
    let white = c(0xf2ece0);
    m.b(t, 0.0, 0.0, 0.0, 66.0, 48.0, 26.0, red);
    // a roof that breaks in the middle
    m.gable(t, 0.0, 0.0, 26.0, 72.0, 56.0, 14.0, cap(c(0x6e4038)), red);
    m.gable(t, 0.0, 0.0, 32.0, 73.0, 34.0, 15.0, cap(c(0x7c4a40)), red);
    m.b(t, 0.0, 24.6, 0.0, 24.0, 1.4, 21.0, white);
    m.b(t, 0.0, 25.2, 0.0, 20.0, 1.4, 19.0, darken(red, 0.18));
    if lod > 0 {
        for s in [-1.0, 1.0] {
            m.bar(t, (s * 9.0, 26.4, 1.0), (-s * 9.0, 26.4, 18.0), 1.6, white, Mat::Plain);
            window(m, t, s * 23.0, 24.6, 9.0, 9.0, 1.2, 8.0);
            m.b(t, s * 32.6, 24.4, 0.0, 2.0, 1.4, 26.0, white);
        }
        m.b(t, 0.0, 0.0, 47.0, 8.0, 8.0, 7.0, white);
        m.gable(t, 0.0, 0.0, 54.0, 11.0, 11.0, 5.0, c(0x6e4038), white);
    }
}

// ---------- sights ----------

/// The one-off places worth finding: spot in blocks, how much room they need, which one.
const SIGHTS: [(f32, f32, f32, u8); 45] = [
    (1.7, 28.0, 82.0, 1),
    (10.55, 25.85, 100.0, 2),
    (11.25, 25.7, 34.0, 3),
    (9.6, 26.35, 34.0, 4),
    (12.05, 26.3, 20.0, 5),
    (2.3, 22.6, 84.0, 6),
    (1.3, 24.4, 52.0, 7),
    (4.35, 30.45, 62.0, 8),
    (12.35, 30.2, 58.0, 9),
    (9.3, 30.6, 56.0, 10),
    (17.6, 25.45, 60.0, 11),
    (18.2, 30.45, 120.0, 12),
    (20.05, 30.35, 50.0, 13),
    (28.95, 25.75, 72.0, 14),
    (31.05, 30.55, 104.0, 15),
    (30.7, 28.75, 90.0, 16),
    (28.05, 20.35, 74.0, 17),
    (26.35, 22.95, 66.0, 18),
    (31.1, 17.6, 60.0, 19),
    (30.55, 18.6, 58.0, 20),
    (30.5, 16.4, 24.0, 21),
    (31.35, 13.35, 70.0, 22),
    (31.55, 9.4, 60.0, 23),
    (31.5, 10.75, 60.0, 24),
    (29.4, 3.1, 46.0, 25),
    (23.55, 6.35, 60.0, 26),
    (21.5, 5.3, 50.0, 27),
    (14.7, 1.95, 30.0, 28),
    (18.6, 2.05, 30.0, 29),
    (16.6, 0.95, 30.0, 30),
    (19.4, 5.5, 30.0, 31),
    (14.45, 6.2, 30.0, 32),
    (9.15, 4.5, 70.0, 33),
    (5.95, 2.6, 46.0, 34),
    (6.3, 2.72, 20.0, 35),
    (1.95, 12.62, 80.0, 36),
    (2.25, 16.35, 62.0, 37),
    (4.85, 19.4, 64.0, 38),
    (24.75, 25.6, 56.0, 39),
    (2.5, 3.35, 46.0, 40),
    (7.4, 30.7, 40.0, 41),
    (14.2, 25.3, 40.0, 42),
    (12.0, 4.7, 34.0, 43),
    (6.55, 9.6, 46.0, 44),
    (26.2, 3.35, 42.0, 45),
];
fn sight_glow(id: u8) -> &'static [(f32, f32, f32, u32, f32)] {
    match id {
        1 => &[(0.0, 0.0, 130.0, 0x9ab0ff, 0.6)],
        2 => &[(-20.0, 40.0, 120.0, 0xffc878, 0.8)],
        6 => &[(0.0, 8.0, 170.0, 0xff8a30, 1.5)],
        7 | 9 | 10 | 11 | 39 => &[(0.0, 36.0, 110.0, 0xffc878, 0.9)],
        8 => &[(0.0, 30.0, 140.0, 0x60ffb0, 0.9)],
        13 => &[(0.0, 20.0, 100.0, 0xffc878, 0.8)],
        16 => &[(0.0, 20.0, 150.0, 0xff6040, 0.7)],
        17 => &[(-60.0, 90.0, 190.0, 0xfff4d8, 1.0), (70.0, 90.0, 190.0, 0xfff4d8, 1.0)],
        18 => &[(0.0, 0.0, 180.0, 0x60ff90, 1.2)],
        19 => &[(40.0, 0.0, 150.0, 0xffc0e0, 0.9)],
        22 => &[(0.0, 0.0, 150.0, 0xfff0b0, 1.0)],
        23 | 24 => &[(0.0, 30.0, 110.0, 0xffc878, 0.9)],
        33 => &[(0.0, 40.0, 130.0, 0xffa040, 1.2)],
        34 => &[(0.0, 20.0, 90.0, 0xffc070, 0.8)],
        36 => &[(20.0, 20.0, 130.0, 0xffb050, 1.2)],
        38 => &[(0.0, 20.0, 130.0, 0xffc060, 1.0)],
        40 => &[(0.0, 0.0, 160.0, 0xff8a30, 1.4)],
        44 => &[(0.0, 10.0, 130.0, 0xff50a0, 0.9)],
        _ => &[],
    }
}
/// How wide, deep and tall a sight stands, for keeping it out of the way.
fn size_of(id: u8) -> (f32, f32, f32) {
    match id {
        2 => (150.0, 80.0, 60.0),
        3 => (20.0, 20.0, 78.0),
        9 => (44.0, 44.0, 84.0),
        12 => (200.0, 190.0, 14.0),
        14 => (120.0, 34.0, 78.0),
        15 => (190.0, 60.0, 44.0),
        16 => (150.0, 70.0, 92.0),
        17 => (200.0, 60.0, 44.0),
        22 => (40.0, 40.0, 110.0),
        25 => (40.0, 40.0, 100.0),
        28..=32 => (14.0, 14.0, 128.0),
        33 => (130.0, 60.0, 66.0),
        36 => (110.0, 60.0, 50.0),
        38 => (70.0, 60.0, 90.0),
        19 => (30.0, 40.0, 30.0),
        _ => (56.0, 48.0, 30.0),
    }
}
fn fire(m: &mut M, t: &T, time: f32, k: f32) {
    for j in 0..6 {
        let q = yaw(t, j as f32 * 1.047);
        m.b(&q, 9.0 * k, 0.0, 0.0, 4.0 * k, 4.4 * k, 3.0 * k, c(0x807c76));
    }
    for j in 0..3 {
        let q = yaw(t, j as f32 * 1.05);
        m.b(&q, 0.0, 0.0, 0.6, 14.0 * k, 2.6 * k, 2.6 * k, c(0x5a3c24));
    }
    for j in 0..5 {
        let p = (time * 1.6 + j as f32 * 0.2).fract();
        let w = (1.0 - p) * 6.0 * k;
        m.part(&yaw(t, j as f32 + time), (j as f32 * 2.1).sin() * 2.0, (j as f32 * 1.3).cos() * 2.0, 2.0 + p * 15.0 * k, w, w, w, if p < 0.3 { c(0xfff0a0) } else if p < 0.65 { c(0xffa030) } else { c(0xe85020) }, Mat::Glow);
    }
}
fn folk(m: &mut M, t: &T, x: f32, y: f32, a: f32, seed: i32, time: f32) {
    let sway = (time * 1.5 + seed as f32).sin() * 0.1;
    crate::builds::person(m, &scl(&yaw(&mv(t, x, y, 0.8), a + sway), 0.56), seed, sway);
}
fn turbine(m: &mut M, t: &T, time: f32) {
    let w = c(0xf0f3f6);
    m.b(t, 0.0, 0.0, 0.0, 20.0, 20.0, 2.0, c(0x9a9e9a));
    m.cone(t, 0.0, 0.0, 0.0, 5.4, 2.8, 104.0, w, Mat::Plain);
    m.b(t, 0.0, -1.0, 102.0, 8.0, 17.0, 8.0, w);
    let hub = mv(t, 0.0, 9.0, 106.0);
    m.b(&hub, 0.0, 0.0, -3.0, 6.0, 4.0, 6.0, c(0xd84838));
    for j in 0..3 {
        let a = time * 1.1 + j as f32 * 2.094;
        let (s, k) = a.sin_cos();
        m.bar(&hub, (k * 3.0, 0.6, s * 3.0), (k * 30.0, 0.6, s * 30.0), 4.6, w, Mat::Plain);
        m.bar(&hub, (k * 30.0, 0.6, s * 30.0), (k * 54.0, 0.6, s * 54.0), 2.8, lighten(w, 0.4), Mat::Plain);
    }
}
fn sight(m: &mut M, id: u8, t: &T, x: f32, y: f32, time: f32, lod: u8) {
    let near = lod > 0;
    let night = m.night > 0.15;
    let stone = c(0x8c8a84);
    let wood = c(0x8a6238);
    match id {
        1 => {
            // the stone circle; its runes wake up after dark
            for j in 0..10 {
                let a = j as f32 * 0.628;
                let q = yaw(&mv(t, a.cos() * 62.0, a.sin() * 54.0, 0.0), a + PI / 2.0);
                let tall = 30.0 + hsh(j, 1, 3) * 10.0;
                if j != 7 {
                    m.b(&q, 0.0, 0.0, 0.0, 14.0, 9.0, tall, if j % 3 == 0 { darken(stone, 0.1) } else { stone });
                    m.part(&q, 0.0, 4.8, tall * 0.4, 3.0, 0.8, 9.0, if night { c(0x80a8ff) } else { c(0x6a6a70) }, if night { Mat::Glow } else { Mat::Plain });
                } else {
                    m.b(&q, 0.0, 14.0, 0.0, 14.0, 32.0, 9.0, stone);
                }
            }
            for a in [0.0f32, 1.884, 3.77] {
                let q = yaw(&mv(t, (a + 0.31).cos() * 62.0, (a + 0.31).sin() * 54.0, 38.0), a + 0.31 + PI / 2.0);
                m.b(&q, 0.0, 0.0, 0.0, 50.0, 10.0, 7.0, lighten(stone, 0.05));
            }
            m.s(t, 0.0, 0.0, 0.0, 26.0, 16.0, 9.0, stone);
            if night {
                m.ball(t, 0.0, 0.0, 22.0 + (time * 1.2).sin() * 3.0, 4.0, c(0xa8c8ff), Mat::Glow);
            }
        }
        2 => {
            let q = mv(t, -24.0, 0.0, 0.0);
            barn(m, &q, lod);
            for (sx, tall) in [(38.0, 62.0), (62.0, 50.0)] {
                m.cyl(t, sx, -8.0, 0.0, 11.0, tall, c(0xc8d0d6));
                m.cyl(t, sx, -8.0, tall * 0.3, 11.4, 1.6, c(0x8a949c));
                m.cyl(t, sx, -8.0, tall * 0.7, 11.4, 1.6, c(0x8a949c));
                m.cone(t, sx, -8.0, tall, 11.6, 2.0, 7.0, c(0xb23a2c), Mat::Plain);
            }
            if near {
                for (a, b, z) in [(-74.0, 26.0, 0.0), (-62.0, 30.0, 0.0), (-68.0, 27.0, 9.0)] {
                    m.b(t, a, b, z, 13.0, 10.0, 9.0, c(0xdcb850));
                }
                fence(m, x + 20.0, y + 46.0, x + 84.0, y + 40.0, 11.0, c(0xe8e0d0));
                folk(m, t, -26.0, 42.0, 1.4, 31, time);
            }
        }
        3 => {
            // the little wind pump by the barn
            for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                m.bar(t, (a * 9.0, b * 9.0, 0.0), (a * 2.0, b * 2.0, 58.0), 1.8, c(0x9a8a70), Mat::Plain);
            }
            for z in [18.0, 38.0] {
                m.b(t, 0.0, 0.0, z, 14.0 - z * 0.17, 14.0 - z * 0.17, 1.2, c(0x9a8a70));
            }
            let hub = mv(t, 0.0, 5.0, 60.0);
            for j in 0..8 {
                let (s, k) = (time * 1.7 + j as f32 * 0.785).sin_cos();
                m.bar(&hub, (k * 3.0, 0.0, s * 3.0), (k * 16.0, 0.0, s * 16.0), 4.0, if j % 2 == 0 { c(0xe8ecf0) } else { c(0xd04a3a) }, Mat::Plain);
            }
            m.b(&hub, 0.0, -12.0, -4.0, 1.4, 12.0, 8.0, c(0xd04a3a));
        }
        4 => {
            // a tractor that shakes when its engine runs
            let q = mv(t, 0.0, 0.0, (time * 22.0).sin().abs() * 0.3);
            let g = c(0x3a9a44);
            for sd in [-11.0, 11.0] {
                wheel(m, t, -9.0, sd, 10.0);
                wheel(m, t, 14.0, sd * 0.8, 5.6);
            }
            m.b(&q, 8.0, 0.0, 8.0, 24.0, 11.0, 10.0, g);
            m.b(&q, -9.0, 0.0, 8.0, 14.0, 15.0, 7.0, darken(g, 0.1));
            for (a, b) in [(-15.0, -7.0), (-3.0, -7.0), (-15.0, 7.0), (-3.0, 7.0)] {
                m.b(&q, a, b, 15.0, 1.4, 1.4, 15.0, c(0x2c3036));
            }
            m.b(&q, -9.0, 0.0, 30.0, 17.0, 18.0, 2.0, c(0xf0d040));
            m.b(&q, 14.0, 4.0, 18.0, 1.8, 1.8, 10.0, c(0x2c3036));
            m.b(&q, 20.4, 0.0, 9.0, 1.0, 9.0, 7.0, c(0xf0d040));
            smoke(m, x + 14.0, y + 4.0, 30.0, time * 2.4);
            m.b(t, -34.0, 0.0, 4.0, 26.0, 20.0, 7.0, c(0xb87a40));
            wheel(m, t, -34.0, 10.0, 5.0);
            m.s(t, -34.0, 0.0, 11.0, 22.0, 16.0, 6.0, c(0xdcb850));
        }
        5 => {
            m.b(t, 0.0, 0.0, 0.0, 2.0, 2.0, 24.0, wood);
            m.b(t, 0.0, 0.0, 13.0, 8.0, 5.0, 10.0, c(0x4a6ab0));
            m.b(t, 0.0, 0.0, 18.0, 26.0, 3.0, 3.4, c(0xc85a3a));
            m.b(t, 0.0, 0.0, 23.0, 7.0, 6.0, 7.0, c(0xe8c880));
            m.cone(t, 0.0, 0.0, 29.0, 8.0, 7.0, 1.2, c(0x9a7038), Mat::Plain);
            m.cone(t, 0.0, 0.0, 30.0, 4.4, 2.0, 6.0, c(0x9a7038), Mat::Plain);
            for (a, b) in [(-9.0, 20.0), (10.0, 21.4)] {
                m.b(t, a, 0.0, b + 1.0, 5.0, 2.4, 3.0, c(0x1c1c22));
                m.b(t, a + 3.0, 0.0, b + 2.6, 2.0, 1.2, 1.0, c(0xe0a030));
            }
        }
        6 => {
            for (a, b, r, col) in [(-42.0, -22.0, 0.5, 0xe08030), (44.0, -18.0, -0.5, 0x3a8ac0), (-8.0, -50.0, 0.0, 0x7ab040)] {
                let q = yaw(&mv(t, a, b, 0.0), r + PI / 2.0);
                shade(m, x + a, y + b, 16.0, 18.0);
                m.gable(&q, 0.0, 0.0, 0.0, 34.0, 28.0, 21.0, cap(c(col)), darken(c(col), 0.2));
                m.b(&q, 17.2, 0.0, 0.0, 0.6, 8.0, 12.0, c(0x201c18));
                m.e(&q, 17.4, 0.0, 2.0, 0.4, 5.0, 6.0, if night { c(0xffd890) } else { c(0x3a3430) });
            }
            fire(m, &mv(t, 0.0, 8.0, 0.0), time, 1.0);
            for (a, b, r) in [(-24.0, 14.0, 1.5), (22.0, 16.0, 1.7), (0.0, 34.0, 0.0)] {
                m.b(&yaw(&mv(t, a, b, 0.0), r), 0.0, 0.0, 0.0, 24.0, 6.0, 5.4, c(0x7a5434));
            }
            if near {
                folk(m, t, -25.0, 22.0, -0.4, 41, time);
                folk(m, t, 23.0, 9.0, 3.1, 42, time);
                folk(m, t, 5.0, 36.0, -1.6, 43, time);
                smoke(m, x, y + 8.0, 18.0, time);
                m.b(t, 52.0, 26.0, 0.0, 12.0, 10.0, 7.0, c(0xe04a4a));
                m.b(t, 52.0, 26.0, 7.0, 12.0, 10.0, 2.0, c(0xf4f4f4));
            }
        }
        7 => {
            house(m, t, H::Cabin, time, lod, x, y);
            if near {
                m.b(t, -36.0, 20.0, 0.0, 9.0, 9.0, 6.0, c(0x6a4c32));
                m.bar(t, (-36.0, 20.0, 6.0), (-30.0, 20.0, 15.0), 1.4, wood, Mat::Plain);
                m.b(t, -36.6, 20.0, 6.0, 2.0, 1.4, 4.0, c(0xb8c0c8));
                folk(m, t, -24.0, 28.0, 2.4, 47, time);
            }
        }
        8 => {
            // the crooked shack on stilts
            for (a, b) in [(-19.0, -14.0), (19.0, -14.0), (-19.0, 16.0), (19.0, 16.0)] {
                m.bar(t, (a * 1.2, b * 1.2, -6.0), (a, b, 15.0), 3.0, c(0x4c3c2a), Mat::Plain);
            }
            m.s(t, 0.0, 4.0, 13.0, 52.0, 46.0, 2.4, c(0x6a563c));
            let q = roll(&pitch(&mv(t, 0.0, -3.0, 15.4), 0.07), -0.05);
            m.b(&q, 0.0, 0.0, 0.0, 34.0, 26.0, 21.0, c(0x6e6450));
            let g = if night { (c(0x90ffb0), Mat::Glow) } else { (c(0x3c5a4a), Mat::Plain) };
            m.part(&q, -9.0, 13.4, 7.0, 8.0, 1.0, 8.0, g.0, g.1);
            m.b(&q, 7.0, 13.4, 0.0, 9.0, 1.0, 15.0, c(0x3a2c20));
            m.gable(&yaw(&q, 0.08), 0.0, 0.0, 21.0, 44.0, 36.0, 19.0, cap(c(0x4a5a3a)), c(0x6e6450));
            m.b(&pitch(&q, -0.12), 10.0, -4.0, 26.0, 5.0, 5.0, 21.0, c(0x5a5a58));
            for j in 0..3 {
                let p = (time * 0.2 + j as f32 * 0.33).fract();
                m.ball(t, 15.0 + p * 8.0, -8.0, 62.0 + p * 30.0, 3.0 + p * 5.0, Color::new(0.5, 1.0, 0.7, 0.3 * (1.0 - p)), if night { Mat::Glow } else { Mat::Plain });
            }
            if near {
                for j in 0..6 {
                    m.b(t, -30.0 - j as f32 * 9.0, 14.0, 3.0, 7.6, 14.0, 1.6, if j % 2 == 0 { c(0x6a563c) } else { c(0x5a4832) });
                }
                m.cyl(t, 18.0, 20.0, 15.4, 6.0, 6.0, c(0x2c3034));
                m.cyl(t, 18.0, 20.0, 21.0, 5.0, 0.6, c(0x7aff6a));
            }
        }
        9 => {
            // the old windmill among the lavender
            m.cone(t, 0.0, 0.0, 0.0, 21.0, 14.0, 54.0, c(0xf0e8d8), Mat::Plain);
            m.cyl(t, 0.0, 0.0, 18.0, 23.0, 2.4, wood);
            m.cone(t, 0.0, 0.0, 54.0, 16.0, 4.0, 14.0, cap(c(0x7a4a3a)), Mat::Plain);
            m.b(t, 0.0, 19.0, 0.0, 11.0, 5.0, 17.0, c(0x5a7a9a));
            window(m, t, 0.0, 16.6, 34.0, 7.0, 1.6, 9.0);
            let hub = mv(t, 0.0, 19.0, 55.0);
            m.b(&hub, 0.0, -3.0, -3.0, 6.0, 9.0, 6.0, c(0x5a4030));
            for j in 0..4 {
                let (s, k) = (time * 0.55 + j as f32 * PI / 2.0).sin_cos();
                m.bar(&hub, (0.0, 1.0, 0.0), (k * 42.0, 1.0, s * 42.0), 2.0, c(0x6a4c30), Mat::Plain);
                let (ox, oz) = (-s * 5.0, k * 5.0);
                m.bar(&hub, (k * 11.0 + ox, 1.0, s * 11.0 + oz), (k * 41.0 + ox, 1.0, s * 41.0 + oz), 7.6, c(0xf8f2e4), Mat::Plain);
            }
        }
        10 => {
            cottage(m, t, 60.0, 40.0, 24.0, c(0xf0dcb4), c(0xc06a40), lod);
            if near {
                for sx in [-40.0, 40.0] {
                    m.cyl(t, sx, 18.0, 0.0, 5.0, 7.0, c(0xc06a40));
                    m.s(t, sx, 18.0, 7.0, 10.0, 10.0, 7.0, c(0x8c62c8));
                }
                folk(m, t, 22.0, 38.0, 1.0, 52, time);
            }
        }
        11 => {
            // fruit stand and cider press
            m.b(t, 0.0, 0.0, 0.0, 50.0, 20.0, 9.0, wood);
            for j in 0..4 {
                let col = c([0xe23a2c, 0xf08a24, 0x8ac040, 0xf4d83a][j]);
                for i in 0..4 {
                    m.b(t, -18.0 + j as f32 * 12.0 + (i % 2) as f32 * 4.6 - 2.0, (i / 2) as f32 * 5.0 - 1.0, 9.0, 4.2, 4.2, 4.0, col);
                }
            }
            for (a, b) in [(-24.0, -11.0), (24.0, -11.0), (-24.0, 12.0), (24.0, 12.0)] {
                m.b(t, a, b, 0.0, 2.0, 2.0, 25.0, c(0xe8e0d0));
            }
            for j in 0..6 {
                let q = roll(&mv(t, -22.5 + j as f32 * 9.0, 1.0, 25.0), 0.16);
                m.b(&q, 0.0, 0.0, 0.0, 9.0, 34.0, 1.6, if j % 2 == 0 { c(0xd84a3a) } else { c(0xf6f0e4) });
            }
            m.cyl(t, 44.0, -4.0, 0.0, 11.0, 15.0, c(0x9a6c40));
            m.cyl(t, 44.0, -4.0, 7.0, 11.4, 1.6, c(0x4a4e54));
            m.b(t, 44.0, -4.0, 15.0, 2.4, 2.4, 13.0, c(0x4a4e54));
            m.b(&yaw(&mv(t, 44.0, -4.0, 27.0), time * 0.5), 0.0, 0.0, 0.0, 24.0, 2.0, 2.0, wood);
            if near {
                folk(m, t, -6.0, -8.0, 1.57, 55, time);
                folk(m, t, 8.0, 24.0, -1.57, 56, time);
            }
        }
        12 => {
            // hedge maze with a fountain in the middle
            let g = if biome() == 2 { c(0xc8dcd4) } else { c(0x3a7e3e) };
            for (r, gap) in [(92.0f32, 0i32), (70.0, 2), (48.0, 1), (27.0, 3)] {
                for side in 0..4 {
                    let q = yaw(t, side as f32 * PI / 2.0);
                    let n = 4;
                    for j in 0..n {
                        if side == gap && j == n / 2 {
                            continue;
                        }
                        let w = 2.0 * r / n as f32;
                        m.s(&q, -r + (j as f32 + 0.5) * w, r, 0.0, w + if j == n - 1 { 7.0 } else { 0.0 }, 7.0, 13.0, if (j + side) % 2 == 0 { g } else { darken(g, 0.07) });
                    }
                }
            }
            for (a, b, w, d) in [(-81.0, 20.0, 17.0, 7.0), (30.0, -59.0, 7.0, 17.0), (59.0, 10.0, 17.0, 7.0), (-10.0, 81.0, 7.0, 17.0), (-37.0, -12.0, 17.0, 7.0)] {
                m.s(t, a, b, 0.0, w, d, 13.0, g);
            }
            m.cyl(t, 0.0, 0.0, 0.0, 12.0, 4.0, c(0xb8b4ac));
            m.cyl(t, 0.0, 0.0, 4.0, 10.0, 0.4, c(0x4ab0d8));
            m.cyl(t, 0.0, 0.0, 4.0, 2.4, 9.0, c(0xb8b4ac));
            m.b(t, 0.0, 0.0, 13.0, 5.0, 5.0, 5.0, c(0xf0c840));
        }
        13 => {
            // jetty and boathouse on Mirror Lake
            house(m, &mv(t, -14.0, -20.0, 0.0), H::Boats, time, lod, x - 14.0, y - 20.0);
            for j in 0..12 {
                let sx = 24.0 + j as f32 * 11.0;
                m.b(t, sx, 0.0, 1.6, 10.0, 18.0, 1.6, if j % 2 == 0 { c(0x9a7448) } else { c(0x8a663e) });
                if j % 3 == 2 {
                    for sd in [-9.0, 9.0] {
                        m.b(t, sx, sd, -12.0, 2.6, 2.6, 20.0, c(0x5e4630));
                    }
                }
            }
            m.b(t, 150.0, -3.0, 2.0, 1.6, 1.6, 20.0, c(0x5e4630));
            m.e(t, 150.0, -3.0, 22.0, 4.0, 4.0, 5.0, if night { c(0xffe0a0) } else { c(0xd8d4c4) });
        }
        14 => {
            // the great red arch
            let r = |j: i32| some(&[0xb8582e, 0xcc7440, 0xa04a28, 0xd88a54], hsh(j, 2, 14));
            for (a, w) in [(-44.0, 1.0), (44.0, 0.85)] {
                for j in 0..5 {
                    let q = yaw(&mv(t, a * (1.0 - j as f32 * 0.05), 0.0, j as f32 * 11.0 - 2.0), j as f32 * 0.35);
                    m.b(&q, 0.0, 0.0, 0.0, (32.0 - j as f32 * 2.4) * w, (30.0 - j as f32 * 2.0) * w, 11.6, r(j + a as i32));
                }
            }
            for j in 0..7 {
                let k = j as f32 / 6.0;
                let q = pitch(&mv(t, -40.0 + k * 80.0, 0.0, 50.0 + (k * PI).sin() * 16.0), (k - 0.5) * 0.8);
                m.b(&q, 0.0, 0.0, 0.0, 18.0, 24.0 - (k - 0.5).abs() * 6.0, 15.0, r(j + 20));
            }
            for j in 0..5 {
                let q = yaw(&mv(t, hsh(j, 1, 6) * 120.0 - 60.0, 20.0 + hsh(j, 2, 6) * 16.0, 0.0), j as f32);
                m.b(&q, 0.0, 0.0, -1.0, 9.0, 8.0, 6.0, r(j + 30));
            }
        }
        15 => {
            // bones of something enormous
            let w = if biome() == 2 { c(0xf4f8fc) } else { c(0xeee4cc) };
            let q = yaw(t, -0.2);
            m.b(&q, 74.0, 0.0, 0.0, 34.0, 24.0, 20.0, w);
            m.b(&q, 96.0, 0.0, 0.0, 18.0, 18.0, 11.0, w);
            m.b(&q, 92.0, 0.0, -2.0, 28.0, 20.0, 4.0, darken(w, 0.1));
            for sd in [-1.0, 1.0] {
                m.b(&q, 80.0, sd * 11.6, 10.0, 8.0, 2.0, 7.0, c(0x4a3a2c));
                m.b(&q, 102.0, sd * 7.0, -1.0, 2.6, 2.6, 5.0, c(0xffffff));
                m.bar(&q, (66.0, sd * 8.0, 18.0), (60.0, sd * 22.0, 36.0), 4.0, w, Mat::Plain);
            }
            for j in 0..17 {
                let a = 50.0 - j as f32 * 9.4;
                let k = j as f32 / 16.0;
                m.b(&q, a, (j as f32 * 0.4).sin() * 5.0, 14.0 * (1.0 - k) + (1.0 - (k * 2.4 - 0.7).abs()).max(0.0) * 14.0, 7.0, 6.4 - k * 3.0, 6.0 - k * 2.6, w);
            }
            for j in 0..7 {
                let a = 42.0 - j as f32 * 10.6;
                let big = 1.0 - (j as f32 - 2.6).abs() * 0.13;
                for sd in [-1.0, 1.0] {
                    m.bar(&q, (a, 0.0, 26.0 * big), (a, sd * 25.0 * big, 22.0 * big), 3.2, w, Mat::Plain);
                    m.bar(&q, (a, sd * 25.0 * big, 22.0 * big), (a, sd * 21.0 * big, -2.0), 3.0, w, Mat::Plain);
                }
            }
            if near {
                for (a, b) in [(-10.0, 44.0), (30.0, 48.0)] {
                    m.b(&q, a, b, 0.0, 2.0, 2.0, 8.0, wood);
                    m.b(&q, a + 10.0, b, 5.0, 40.0, 0.8, 1.0, c(0xf0d040));
                }
                folk(m, &q, 50.0, 34.0, 4.6, 61, time);
            }
        }
        16 => {
            // the power plant: cooling towers, turbine hall
            for a in [-42.0, 14.0] {
                m.cone(t, a, -12.0, 0.0, 27.0, 18.0, 46.0, c(0xc8c8c0), Mat::Plain);
                m.cone(t, a, -12.0, 46.0, 18.0, 21.0, 22.0, c(0xd4d4cc), Mat::Plain);
                m.cyl(t, a, -12.0, 60.0, 20.8, 4.0, c(0xd04a3a));
                for j in 0..if near { 5 } else { 2 } {
                    let p = (time * 0.09 + j as f32 * 0.2 + a * 0.01).fract();
                    m.ball(t, a + p * 34.0, -12.0 - p * 10.0, 72.0 + p * 60.0, 13.0 + p * 18.0, Color::new(0.96, 0.97, 1.0, 0.36 * (1.0 - p)), Mat::Plain);
                }
            }
            m.b(t, 62.0, 4.0, 0.0, 44.0, 36.0, 26.0, c(0x7a8894));
            m.s(t, 62.0, 4.0, 26.0, 46.0, 38.0, 2.0, cap(c(0x5a6670)));
            window(m, t, 62.0, 22.6, 12.0, 36.0, 1.2, 6.0);
            m.cyl(t, 74.0, -6.0, 26.0, 4.0, 40.0, c(0xd8dce0));
            m.cyl(t, 74.0, -6.0, 54.0, 4.4, 5.0, c(0xd04a3a));
            m.bar(t, (14.0, 14.0, 7.0), (42.0, 14.0, 7.0), 5.0, c(0xb0a060), Mat::Plain);
            m.e(t, 74.0, -6.0, 66.0, 3.0, 3.0, 3.0, if blink(time, 0.7, 0.0) { c(0xff3030) } else { c(0x501414) });
        }
        17 => {
            // grandstand at the racetrack
            for j in 0..5 {
                let z = 4.0 + j as f32 * 5.0;
                m.b(t, 0.0, 16.0 - j as f32 * 8.0, 0.0, 150.0, 8.4, z, if j % 2 == 0 { c(0xa8aeb6) } else { c(0x969ca4) });
                for i in 0..if near { 15 } else { 5 } {
                    let k = hsh(i, j, 17);
                    if k < 0.75 {
                        let hop = (time * 5.0 + k * 40.0).sin().max(0.0) * 1.6;
                        let step = 146.0 / if near { 15.0 } else { 5.0 };
                        m.b(t, -70.0 + i as f32 * step + k * 4.0, 16.0 - j as f32 * 8.0, z + hop, 4.6, 3.6, 7.0, some(&[0xe04a3a, 0x3a7ae0, 0xf0c030, 0xf4f4f4, 0x40a860], (k * 7.0).fract()));
                        m.b(t, -70.0 + i as f32 * step + k * 4.0, 16.0 - j as f32 * 8.0, z + 7.0 + hop, 3.4, 3.4, 3.4, some(&[0xe8bd94, 0x8d5a3b, 0xc99a74], (k * 13.0).fract()));
                    }
                }
            }
            for a in [-72.0, 0.0, 72.0] {
                m.b(t, a, -22.0, 0.0, 3.0, 3.0, 42.0, c(0x6a727c));
            }
            m.b(&roll(&mv(t, 0.0, -8.0, 42.0), -0.1), 0.0, 0.0, 0.0, 160.0, 42.0, 2.4, c(0xd84838));
            for a in [-92.0, 92.0] {
                flag(m, t, a, 16.0, 0.0, 36.0, if a < 0.0 { c(0xf0c030) } else { c(0x3a7ae0) }, time);
            }
        }
        18 => {
            // the saucer that came down in the desert
            m.drape = true;
            m.disc(x, y, 62.0, 2.45, Color::new(0.12, 0.08, 0.05, 0.75), true);
            m.drape = false;
            let q = roll(&pitch(&mv(t, 0.0, 0.0, 5.0), 0.28), 0.16);
            let s = c(0xb4bec8);
            m.cone(&q, 0.0, 0.0, -4.0, 18.0, 38.0, 7.0, darken(s, 0.12), Mat::Plain);
            m.cone(&q, 0.0, 0.0, 3.0, 38.0, 15.0, 8.0, s, Mat::Plain);
            m.cone(&q, 0.0, 0.0, 10.0, 14.0, 7.0, 10.0, Color::new(0.5, 1.0, 0.75, 0.75), Mat::Glow);
            for j in 0..10 {
                let a = j as f32 * 0.628;
                let on = ((time * 3.0) as i32 + j) % 3 == 0;
                m.e(&q, a.cos() * 35.0, a.sin() * 35.0, 2.4, 4.0, 4.0, 3.0, if on { c(0x90ffb0) } else { c(0x3a7a58) });
            }
            smoke(m, x + 20.0, y, 14.0, time);
            smoke(m, x - 14.0, y - 8.0, 18.0, time + 2.0);
            if near {
                // its pilot, waiting for a lift home
                let p = yaw(&mv(t, 44.0, 32.0, 0.8), 1.2 + (time * 0.5).sin() * 0.5);
                let g = c(0x7ad888);
                m.b(&p, 0.0, 0.0, 0.0, 4.0, 6.0, 9.0, g);
                m.b(&p, 0.0, 0.0, 9.0, 8.0, 10.0, 8.0, g);
                for sd in [-2.4, 2.4] {
                    m.b(&p, 4.2, sd, 11.0, 0.8, 3.0, 3.6, c(0x101418));
                }
                let up = pitch(&mv(&p, 0.0, 5.0, 8.0), 2.4 + (time * 4.0).sin() * 0.3);
                m.b(&up, 0.0, 0.0, -7.0, 1.6, 1.6, 7.0, g);
                for j in 0..5 {
                    m.b(&yaw(&mv(t, -50.0 - j as f32 * 17.0, 10.0 + j as f32 * 4.0, 0.0), j as f32), 0.0, 0.0, -0.8, 9.0, 6.0, 2.6, darken(s, 0.25));
                }
            }
        }
        19 => {
            // the pier, with a little big wheel at its end
            for j in 0..15 {
                let a = -50.0 + j as f32 * 15.0;
                m.b(t, a, 0.0, 3.4, 14.2, 30.0, 1.8, if j % 2 == 0 { c(0xa88254) } else { c(0x98744a) });
                if j % 3 == 1 {
                    for sd in [-13.0, 13.0] {
                        m.b(t, a, sd, -14.0, 3.0, 3.0, 28.0, c(0xece6d8));
                    }
                }
                for sd in [-14.4, 14.4] {
                    m.b(t, a, sd, 11.6, 15.0, 1.2, 1.4, c(0xf4f0e6));
                }
            }
            m.s(t, 188.0, 0.0, 3.4, 60.0, 58.0, 2.0, c(0xa88254));
            for (a, b) in [(166.0, -24.0), (210.0, -24.0), (166.0, 24.0), (210.0, 24.0)] {
                m.b(t, a, b, -14.0, 4.0, 4.0, 18.0, c(0xece6d8));
            }
            let hub = mv(t, 188.0, 0.0, 46.0);
            for sd in [-7.0, 7.0] {
                m.bar(&hub, (-15.0, sd, -41.0), (0.0, sd, 0.0), 2.4, c(0xf0f0f0), Mat::Plain);
                m.bar(&hub, (15.0, sd, -41.0), (0.0, sd, 0.0), 2.4, c(0xf0f0f0), Mat::Plain);
            }
            for j in 0..10 {
                let (s, k) = (time * 0.35 + j as f32 * 0.628).sin_cos();
                let (s2, k2) = (time * 0.35 + (j + 1) as f32 * 0.628).sin_cos();
                m.bar(&hub, (0.0, 0.0, 0.0), (k * 31.0, 0.0, s * 31.0), 1.2, c(0xe0e4e8), Mat::Plain);
                m.bar(&hub, (k * 31.0, 0.0, s * 31.0), (k2 * 31.0, 0.0, s2 * 31.0), 1.8, c(0xff70b0), if night { Mat::Glow } else { Mat::Plain });
                let col = c([0xf04a4a, 0xf0c030, 0x40b0e0, 0x50c870, 0xb070e0][j as usize % 5]);
                m.b(&hub, k * 31.0, 0.0, s * 31.0 - 9.0, 8.0, 9.0, 6.0, col);
            }
            m.b(t, -30.0, 0.0, 5.0, 3.0, 30.0, 0.8, c(0xffffff));
            m.b(t, -44.0, -15.0, 3.0, 4.0, 4.0, 26.0, c(0x3a8ae0));
            m.b(t, -44.0, 15.0, 3.0, 4.0, 4.0, 26.0, c(0x3a8ae0));
            m.e(t, -44.0, 0.0, 27.0, 3.0, 40.0, 7.0, c(0xffd050));
            if near {
                folk(m, &mv(t, 0.0, 0.0, 4.4), 40.0, 6.0, 0.4, 66, time);
                folk(m, &mv(t, 0.0, 0.0, 4.4), 110.0, -5.0, 2.0, 67, time);
                folk(m, &mv(t, 0.0, 0.0, 4.4), 150.0, 9.0, 0.0, 68, time);
            }
        }
        20 => {
            // volleyball with a game going
            m.b(t, 0.0, -26.0, 0.0, 2.0, 2.0, 19.0, c(0xf0f0f0));
            m.b(t, 0.0, 26.0, 0.0, 2.0, 2.0, 19.0, c(0xf0f0f0));
            m.b(t, 0.0, 0.0, 10.0, 0.6, 52.0, 8.0, Color::new(1.0, 1.0, 1.0, 0.4));
            m.b(t, 0.0, 0.0, 18.0, 1.0, 52.0, 1.2, c(0xf0c030));
            for (a, b, w, d) in [(0.0, -28.0, 96.0, 1.4), (0.0, 28.0, 96.0, 1.4), (-48.0, 0.0, 1.4, 56.0), (48.0, 0.0, 1.4, 56.0)] {
                m.b(t, a, b, 0.2, w, d, 1.0, c(0x3a8ae0));
            }
            let k = (time * 0.45).fract();
            let back = (time * 0.45) as i32 % 2 == 0;
            let sx = (if back { k } else { 1.0 - k } - 0.5) * 54.0;
            m.ball(t, sx, (time * 0.7).sin() * 12.0, 13.0 + (k * PI).sin() * 27.0, 3.4, c(0xf8f4ea), Mat::Plain);
            if near {
                for (a, b, r, i) in [(-28.0, -10.0, 0.0, 71), (-34.0, 13.0, 0.0, 72), (28.0, 10.0, PI, 73), (34.0, -13.0, PI, 74)] {
                    let hop = if (a < 0.0) != back && k > 0.85 || (a < 0.0) == back && k < 0.12 { 5.0 } else { 0.0 };
                    folk(m, &mv(t, 0.0, 0.0, hop), a, b + (time * 0.9 + i as f32).sin() * 4.0, r, i, time);
                }
            }
        }
        21 => {
            // lifeguard tower
            for (a, b) in [(-8.0, -8.0), (8.0, -8.0), (-8.0, 8.0), (8.0, 8.0)] {
                m.b(t, a, b, 0.0, 2.0, 2.0, 17.0, c(0xf4f0e6));
            }
            m.b(t, 0.0, 0.0, 16.0, 24.0, 24.0, 1.8, c(0xf4f0e6));
            m.b(t, 0.0, -2.0, 18.0, 17.0, 15.0, 13.0, c(0xe84a3e));
            window(m, t, 0.0, 5.8, 22.0, 12.0, 1.0, 6.0);
            m.gable(t, 0.0, 0.0, 31.0, 26.0, 26.0, 7.0, c(0xf4f0e6), c(0xe84a3e));
            m.bar(t, (0.0, 12.0, 17.0), (0.0, 30.0, 0.0), 7.0, c(0xd8c8a8), Mat::Plain);
            flag(m, t, 13.0, -10.0, 30.0, 20.0, c(0xf0c030), time);
        }
        22 => {
            // the lighthouse on its rock
            for j in 0..9 {
                let a = j as f32 * 0.7;
                let q = yaw(&at(x + a.cos() * 36.0, y + a.sin() * 32.0, -12.0), a);
                m.b(&q, 0.0, 0.0, 0.0, 32.0, 28.0, 13.0 + hsh(j, 3, 22) * 8.0, some(&[0x7a7872, 0x8a8880, 0x6a6964], hsh(j, 4, 22)));
            }
            let q = at(x, y, 0.0);
            m.cyl(&q, 0.0, 0.0, -12.0, 34.0, 18.0, c(0x84827a));
            for j in 0..5 {
                m.cone(&q, 0.0, 0.0, 6.0 + j as f32 * 15.0, 16.0 - j as f32 * 1.4, 14.6 - j as f32 * 1.4, 15.0, if j % 2 == 0 { c(0xf6f4ee) } else { c(0xd83a34) }, Mat::Plain);
            }
            m.cyl(&q, 0.0, 0.0, 81.0, 13.0, 2.4, c(0x2c3036));
            m.cyl(&q, 0.0, 0.0, 83.0, 7.4, 11.0, c(0xfff0a8));
            m.e(&q, 0.0, 0.0, 85.0, 9.0, 9.0, 7.0, c(0xfff4c0));
            m.cone(&q, 0.0, 0.0, 94.0, 11.0, 1.0, 9.0, c(0xd83a34), Mat::Plain);
            m.b(&q, 0.0, 15.6, 6.0, 9.0, 2.0, 14.0, c(0x4a5a6a));
            m.b(&q, 30.0, 8.0, 5.0, 24.0, 20.0, 14.0, c(0xf0ece0));
            m.gable(&q, 30.0, 8.0, 19.0, 28.0, 25.0, 8.0, c(0xd83a34), c(0xf0ece0));
            if night {
                for s in [0.0, PI] {
                    let b = pitch(&yaw(&at(x, y, 88.0), time * 0.5 + s), PI / 2.0 - 0.04);
                    m.cone(&b, 0.0, 0.0, 6.0, 4.0, 52.0, 420.0, Color::new(1.0, 0.95, 0.7, 0.10), Mat::Glow);
                }
            }
        }
        23 | 24 => {
            // fishing hut on stilts with a walkway back to the beach
            let col = if id == 23 { c(0x5aa0b8) } else { c(0xd88a5a) };
            for (a, b) in [(-22.0, -18.0), (22.0, -18.0), (-22.0, 22.0), (22.0, 22.0), (0.0, 22.0)] {
                m.b(t, a, b, -16.0, 3.4, 3.4, 26.0, c(0x5e4630));
            }
            m.s(t, 0.0, 3.0, 8.0, 56.0, 52.0, 2.2, c(0x9a7448));
            m.b(t, -4.0, -6.0, 10.0, 34.0, 26.0, 18.0, col);
            m.gable(t, -4.0, -6.0, 28.0, 42.0, 34.0, 12.0, cap(c(0x5a5e66)), col);
            window(m, t, -12.0, 7.4, 16.0, 9.0, 1.2, 7.0);
            m.b(t, 4.0, 7.4, 10.0, 8.0, 1.2, 14.0, c(0xf0ece0));
            for j in 0..7 {
                m.b(t, -32.0 - j as f32 * 9.0, 14.0, 7.4 - j as f32 * 0.9, 8.4, 14.0, 1.6, if j % 2 == 0 { c(0x9a7448) } else { c(0x8a663e) });
            }
            if near {
                // nets, buoys and someone with a rod
                for j in 0..3 {
                    m.b(t, 26.0, -8.0 + j as f32 * 7.0, 14.0, 1.6, 5.0, 5.0, c([0xe84a3e, 0xf0c030, 0xf4f4f4][j]));
                }
                folk(m, &mv(t, 0.0, 0.0, 9.4), 20.0, 22.0, 1.2, 81, time);
                m.bar(t, (22.0, 26.0, 19.0), (34.0, 48.0, 30.0), 0.9, c(0x3a2c20), Mat::Plain);
                m.b(t, 34.0, 48.0, WET, 0.4, 0.4, 30.0 - WET, c(0xe0e4e8));
                m.b(t, -24.0, 24.0, 10.0, 10.0, 8.0, 7.0, c(0x6a8a50));
            }
        }
        25 => {
            // fire lookout high over the firs
            for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                m.bar(t, (a * 17.0, b * 17.0, 0.0), (a * 10.0, b * 10.0, 66.0), 3.0, c(0x74512f), Mat::Plain);
                if near {
                    m.bar(t, (a * 16.0, b * 16.0, 6.0), (-a * 13.0, b * 13.0, 34.0), 1.6, c(0x74512f), Mat::Plain);
                    m.bar(t, (a * 13.0, b * 13.0, 34.0), (-a * 11.0, b * 11.0, 62.0), 1.6, c(0x74512f), Mat::Plain);
                }
            }
            m.b(t, 0.0, 0.0, 66.0, 40.0, 40.0, 2.4, c(0x8a6238));
            m.b(t, 0.0, 0.0, 68.0, 24.0, 24.0, 8.0, c(0x9a4a34));
            window(m, t, 0.0, 0.0, 76.0, 23.0, 23.0, 7.0);
            m.b(t, 0.0, 0.0, 83.0, 32.0, 32.0, 2.0, cap(c(0x4a6a50)));
            m.gable(t, 0.0, 0.0, 85.0, 28.0, 28.0, 8.0, cap(c(0x4a6a50)), c(0x9a4a34));
            for sd in [-19.0, 19.0] {
                m.b(t, 0.0, sd, 75.0, 40.0, 1.2, 1.4, c(0x8a6238));
                m.b(t, sd, 0.0, 75.0, 1.2, 40.0, 1.4, c(0x8a6238));
            }
        }
        26 | 27 => {
            // stacked trunks held by stakes, and the loader that stacked them
            for (px, py) in [(-20.0, -26.0), (-14.0, 26.0)] {
                for row in 0..3 {
                    for j in 0..4 - row {
                        let (b, z) = (py - 14.0 + (j as f32 + row as f32 * 0.5) * 9.4, row as f32 * 8.0);
                        m.b(t, px, b, z, 64.0, 8.4, 8.0, if (j + row) % 2 == 0 { c(0x7e5634) } else { c(0x8c6240) });
                        for sx in [-32.2, 32.2] {
                            m.b(t, px + sx, b, z + 1.4, 0.8, 5.6, 5.4, c(0xe0bc86));
                        }
                    }
                }
                for sx in [-20.0, 20.0] {
                    m.b(t, px + sx, py + 20.0, 0.0, 2.6, 2.6, 21.0, c(0x5a4030));
                }
            }
            if id == 26 {
                let q = mv(t, 44.0, 6.0, 0.0);
                for (a, b) in [(-8.0, -9.0), (9.0, -9.0), (-8.0, 9.0), (9.0, 9.0)] {
                    wheel(m, &q, a, b, 6.0);
                }
                m.b(&q, 0.0, 0.0, 7.0, 28.0, 14.0, 9.0, c(0xf0b020));
                m.b(&q, 2.0, 0.0, 16.0, 12.0, 12.0, 11.0, c(0x2c3a46));
                m.b(&q, 2.0, 0.0, 27.0, 14.0, 14.0, 1.6, c(0xf0b020));
                let z = 8.0 + (time * 0.5).sin() * 5.0;
                m.bar(&q, (-12.0, 0.0, 12.0), (-26.0, 0.0, z), 4.0, c(0x5a6068), Mat::Plain);
                m.b(&q, -30.0, 0.0, z - 3.0, 9.0, 36.0, 7.0, c(0x8c6240));
            }
        }
        28..=32 => turbine(m, t, time + id as f32 * 1.7),
        33 => {
            // the mouth of the cave, torches either side
            for (a, b, w, d, z) in [(-52.0, -4.0, 44.0, 44.0, 40.0), (52.0, -6.0, 46.0, 42.0, 46.0), (0.0, -14.0, 80.0, 34.0, 62.0), (-30.0, -20.0, 50.0, 40.0, 74.0), (34.0, -24.0, 48.0, 38.0, 70.0)] {
                m.b(&yaw(&mv(t, a, b, -4.0), a * 0.006), 0.0, 0.0, 0.0, w, d, z, some(&[0x74726c, 0x82807a, 0x66655f], hsh(a as i32, 1, 33)));
            }
            m.b(t, 0.0, 3.6, 0.0, 46.0, 1.4, 38.0, c(0x0c0e12));
            m.b(t, 0.0, 3.8, 38.0, 32.0, 1.4, 7.0, c(0x0c0e12));
            for (j, a) in [-15.0, -5.0, 6.0, 15.0].iter().enumerate() {
                m.cone(t, *a, 5.0, 32.0 - (j % 2) as f32 * 4.0, 0.2, 2.4, 9.0 + (j % 2) as f32 * 4.0, c(0x5c5a55), Mat::Plain);
            }
            if night {
                // something is watching
                let bl = (time * 0.4).fract() > 0.06;
                for a in [-4.0, 4.0] {
                    m.e(t, a, 5.0, 17.0, 2.6, 0.8, if bl { 2.6 } else { 0.4 }, c(0xffd040));
                }
            }
            for a in [-30.0, 30.0] {
                m.b(t, a, 16.0, 0.0, 2.4, 2.4, 21.0, wood);
                for j in 0..3 {
                    let p = (time * 1.8 + j as f32 / 3.0 + a).fract();
                    let w = 6.0 * (1.0 - p);
                    m.e(t, a, 16.0, 20.0 + p * 10.0, w, w, w, if p < 0.4 { c(0xffe890) } else { c(0xff8a28) });
                }
            }
            for j in 0..6 {
                m.b(&yaw(&mv(t, -60.0 + j as f32 * 24.0, 24.0 + hsh(j, 2, 33) * 14.0, 0.0), j as f32), 0.0, 0.0, -1.0, 11.0, 9.0, 7.0, c(0x7c7a74));
            }
        }
        34 => {
            // igloo
            let w = c(0xeaf4fb);
            for (j, (r0, r1, h)) in [(24.0, 23.0, 8.0), (23.0, 18.0, 7.0), (18.0, 9.0, 5.0), (9.0, 0.6, 2.4)].iter().enumerate() {
                let z = [0.0, 8.0, 15.0, 20.0][j];
                m.cone(t, 0.0, 0.0, z, *r0, *r1, *h, if j % 2 == 0 { w } else { c(0xd4e6f2) }, Mat::Plain);
            }
            m.b(t, 0.0, 24.0, 0.0, 19.0, 16.0, 13.0, w);
            let g = if night { (c(0xffc070), Mat::Glow) } else { (c(0x28343e), Mat::Plain) };
            m.part(t, 0.0, 32.2, 0.0, 11.0, 0.8, 9.0, g.0, g.1);
            if near {
                m.b(t, 36.0, 14.0, 0.0, 2.0, 2.0, 18.0, wood);
                for j in 0..3 {
                    m.b(t, 32.0 + j as f32 * 4.0, 15.4, 8.0, 2.4, 1.0, 7.0, c(0x8ab0c8));
                }
                m.b(t, 36.0, 14.0, 15.0, 14.0, 1.6, 1.6, wood);
            }
        }
        35 => {
            // snowman
            let w = c(0xf4f9fd);
            m.ball(t, 0.0, 0.0, 8.0, 10.0, w, Mat::Plain);
            m.ball(t, 0.0, 0.0, 20.0, 7.4, w, Mat::Plain);
            m.ball(t, 0.0, 0.0, 30.0, 5.4, w, Mat::Plain);
            m.b(t, 0.0, 6.4, 29.0, 1.6, 7.0, 1.6, c(0xf08a24));
            for a in [-2.0, 2.0] {
                m.b(t, a, 5.0, 31.6, 1.2, 1.0, 1.2, c(0x18181c));
            }
            m.cyl(t, 0.0, 0.0, 34.0, 6.6, 1.0, c(0x24262c));
            m.cyl(t, 0.0, 0.0, 35.0, 4.2, 6.0, c(0x24262c));
            m.cyl(t, 0.0, 0.0, 24.0, 6.4, 2.4, c(0xd83a34));
            m.bar(t, (6.0, 0.0, 21.0), (17.0, 2.0, 27.0), 1.4, c(0x5a4030), Mat::Plain);
            m.bar(t, (-6.0, 0.0, 21.0), (-16.0, 2.0, 25.0), 1.4, c(0x5a4030), Mat::Plain);
        }
        36 => {
            // the old mine: a boarded hillside, rails and a cart that still rolls out by itself
            for (a, b, w, d, z) in [(-46.0, -6.0, 60.0, 60.0, 34.0), (-36.0, -34.0, 60.0, 44.0, 44.0), (-40.0, 30.0, 56.0, 36.0, 26.0)] {
                m.b(&yaw(&mv(t, a, b, -4.0), b * 0.01), 0.0, 0.0, 0.0, w, d, z, some(&[0x7c6c58, 0x8a7a64, 0x6e604e], hsh(b as i32, 2, 36)));
            }
            m.b(t, -15.6, 0.0, 0.0, 1.4, 26.0, 26.0, c(0x0c0c0e));
            for sd in [-14.0, 14.0] {
                m.b(t, -13.0, sd, 0.0, 5.0, 5.0, 28.0, c(0x7a5430));
            }
            m.b(t, -13.0, 0.0, 27.0, 6.0, 38.0, 5.0, c(0x7a5430));
            m.b(&roll(&mv(t, -10.4, 0.0, 16.0), 0.2), 0.0, 0.0, 0.0, 1.0, 32.0, 4.0, c(0x9a7448));
            m.e(t, -9.0, 16.0, 20.0, 3.0, 3.0, 5.0, c(0xffc860));
            for j in 0..9 {
                m.b(t, -8.0 + j as f32 * 10.0, 0.0, 0.2, 4.0, 18.0, 1.2, c(0x5e4630));
            }
            for sd in [-5.4, 5.4] {
                m.b(t, 32.0, sd, 1.4, 88.0, 1.4, 1.6, c(0x9a7a64));
            }
            let a = 20.0 + (time * 0.25).sin() * 30.0;
            for (k, gold) in [(a, true), (68.0, false)] {
                let q = mv(t, k, 0.0, 3.0);
                for (u, v) in [(-5.0, -6.0), (5.0, -6.0), (-5.0, 6.0), (5.0, 6.0)] {
                    wheel(m, &q, u, v, 2.6);
                }
                m.b(&q, 0.0, 0.0, 3.0, 18.0, 13.0, 9.0, c(0x8a5a40));
                m.b(&q, 0.0, 0.0, 12.0, 14.0, 9.0, 3.0, if gold { c(0xf0c83a) } else { c(0x3a3a3e) });
            }
            m.cone(t, 66.0, 30.0, 0.0, 19.0, 3.0, 14.0, c(0x6a6058), Mat::Plain);
        }
        37 => geyser(m, t, time, lod),
        38 => {
            // the great old tree with a house in it
            let o = leaf(biome(), 2.3);
            m.b(t, 0.0, 0.0, 0.0, 24.0, 22.0, 60.0, c(0x6a4a30));
            m.b(t, 0.0, 0.0, 0.0, 34.0, 14.0, 9.0, c(0x5e4028));
            m.b(t, 0.0, 0.0, 0.0, 14.0, 32.0, 9.0, c(0x5e4028));
            m.bar(t, (0.0, 0.0, 36.0), (-34.0, 4.0, 60.0), 8.0, c(0x6a4a30), Mat::Plain);
            m.bar(t, (0.0, 0.0, 38.0), (32.0, -6.0, 64.0), 8.0, c(0x6a4a30), Mat::Plain);
            for (a, b, z, w, k) in [(0.0, -10.0, 62.0, 66.0, 0.0), (-34.0, 4.0, 56.0, 38.0, 0.08), (34.0, -4.0, 58.0, 40.0, -0.06), (4.0, -8.0, 84.0, 42.0, 0.12)] {
                m.s(t, a, b, z, w, w * 0.9, 22.0, if k < 0.0 { darken(o, -k) } else { lighten(o, k) });
            }
            m.b(t, 4.0, 18.0, 32.0, 44.0, 30.0, 2.4, wood);
            m.b(t, 4.0, 14.0, 34.0, 28.0, 20.0, 16.0, c(0xa87848));
            window(m, t, -2.0, 24.6, 39.0, 8.0, 1.0, 7.0);
            m.b(t, 11.0, 24.6, 34.0, 7.0, 1.0, 12.0, c(0x4a6a8a));
            m.gable(t, 4.0, 14.0, 50.0, 36.0, 28.0, 10.0, c(0xb84a34), c(0xa87848));
            for j in 0..6 {
                m.b(t, 24.0, 34.0, 3.0 + j as f32 * 5.4, 8.0, 1.2, 1.4, c(0xd8b27c));
            }
            for a in [20.0, 28.0] {
                m.b(t, a, 34.0, 0.0, 1.0, 1.0, 33.0, c(0xc8b090));
            }
            // a tyre swing
            let q = pitch(&mv(t, -34.0, 4.0, 58.0), (time * 1.3).sin() * 0.25);
            m.b(&q, 0.0, 0.0, -44.0, 0.9, 0.9, 44.0, c(0xc8b090));
            m.cyl(&roll(&mv(&q, 0.0, -2.0, -48.0), PI / 2.0), 0.0, 0.0, 0.0, 6.0, 4.0, c(0x26282c));
            // falling leaves
            for j in 0..if near { 12 } else { 0 } {
                let p = (time * 0.12 + hsh(j, 1, 38)).fract();
                let a = hsh(j, 2, 38) * 90.0 - 45.0 + (time + j as f32).sin() * 6.0;
                m.b(&yaw(&mv(t, a, hsh(j, 3, 38) * 70.0 - 30.0, 60.0 * (1.0 - p)), time + j as f32), 0.0, 0.0, 0.0, 3.0, 2.0, 0.6, leaf(biome(), 2.0 + hsh(j, 4, 38)));
            }
        }
        39 => {
            house(m, &mv(t, 0.0, 0.0, 8.0), H::Shack, time, lod, x, y);
            m.s(t, 0.0, 4.0, 6.0, 58.0, 52.0, 2.0, c(0x9a7448));
            for (a, b) in [(-26.0, -18.0), (26.0, -18.0), (-26.0, 26.0), (26.0, 26.0)] {
                m.b(t, a, b, -8.0, 3.0, 3.0, 24.0, c(0x5e4630));
            }
            crate::animals::rowboat(m, &mv(t, 44.0, 22.0, 2.0), c(0x4a8a5a));
        }
        40 => {
            // evening fire at the trailer park
            fire(m, t, time, 1.2);
            for j in 0..5 {
                let a = 0.5 + j as f32 * 1.15;
                let q = yaw(&mv(t, a.cos() * 32.0, a.sin() * 28.0, 0.0), a + PI);
                m.b(&q, 0.0, 0.0, 4.0, 7.0, 8.0, 1.2, c([0xe04a4a, 0x3a8ae0, 0x50b060, 0xf0c030, 0xb070e0][j as usize]));
                m.b(&q, -3.4, 0.0, 5.0, 1.0, 8.0, 8.0, c([0xe04a4a, 0x3a8ae0, 0x50b060, 0xf0c030, 0xb070e0][j as usize]));
                if near && j < 3 {
                    folk(m, &q, 1.0, 0.0, 0.0, 90 + j, time);
                }
            }
            if near {
                for (a, b) in [((-52.0, -36.0), (52.0, -36.0)), ((-52.0, -36.0), (-52.0, 44.0)), ((52.0, -36.0), (52.0, 44.0))] {
                    lights_on_string(m, (x + a.0, y + a.1, 30.0), (x + b.0, y + b.1, 30.0), 10, time);
                }
                for (a, b) in [(-52.0, -36.0), (52.0, -36.0), (-52.0, 44.0), (52.0, 44.0)] {
                    m.b(t, a, b, 0.0, 2.0, 2.0, 30.0, wood);
                }
            }
        }
        41 => {
            // a wishing well
            m.cyl(t, 0.0, 0.0, 0.0, 13.0, 9.0, stone);
            m.cyl(t, 0.0, 0.0, 9.0, 10.0, 0.4, c(0x1c3a52));
            for s in [-12.0, 12.0] {
                m.b(t, s, 0.0, 0.0, 2.4, 2.4, 26.0, wood);
            }
            m.gable(t, 0.0, 0.0, 26.0, 34.0, 24.0, 10.0, cap(c(0xa84a38)), wood);
            m.b(t, 0.0, 0.0, 21.0, 24.0, 2.4, 2.4, wood);
            m.b(t, 0.0, 0.0, 13.0, 5.0, 5.0, 5.0, c(0x9aa2aa));
        }
        42 => {
            // picnic under the fruit trees
            for j in 0..4 {
                for i in 0..4 {
                    m.b(t, -13.5 + i as f32 * 9.0, -13.5 + j as f32 * 9.0, 0.3, 9.0, 9.0, 0.7, if (i + j) % 2 == 0 { c(0xe04a4a) } else { c(0xf8f4ec) });
                }
            }
            m.b(t, -4.0, 0.0, 1.0, 10.0, 7.0, 6.0, c(0xb8844c));
            m.cyl(t, 8.0, -5.0, 1.0, 3.6, 2.0, c(0xf0d8a0));
            m.b(t, 9.0, 6.0, 1.0, 2.0, 2.0, 7.0, c(0x4a7a4a));
            if near {
                folk(m, t, -18.0, 12.0, -0.6, 95, time);
                folk(m, t, 20.0, -4.0, 2.8, 96, time);
            }
        }
        43 => {
            // telescope and benches at the view point
            m.cyl(t, 0.0, 0.0, 0.0, 26.0, 2.0, c(0xa8a49a));
            m.b(t, 8.0, 0.0, 2.0, 3.0, 3.0, 15.0, c(0x4a525c));
            m.bar(t, (2.0, 0.0, 15.0), (16.0, -4.0, 21.0), 5.0, c(0x4a7a9a), Mat::Plain);
            bench(m, &mv(t, -8.0, 10.0, 2.0), 0.0, 0.0);
        }
        44 => {
            // a bus painted by people who never left
            let cols = [0xff6ab0, 0xffb03a, 0xffe860, 0x60d080, 0x50b0f0, 0xa070f0];
            for sx in [-18.0, 18.0] {
                for sd in [-10.0, 10.0] {
                    wheel(m, t, sx, sd, 5.6);
                }
            }
            for j in 0..6 {
                m.b(t, -25.0 + j as f32 * 10.0, 0.0, 5.0, 10.0, 22.0, 11.0, c(cols[j]));
            }
            m.b(t, 0.0, 0.0, 16.0, 58.0, 21.0, 8.0, c(0xf4f0e4));
            window(m, t, 0.0, 10.8, 17.0, 50.0, 0.8, 6.0);
            m.s(t, 0.0, 0.0, 24.0, 56.0, 20.0, 2.0, c(0xff6ab0));
            for j in 0..4 {
                m.cyl(t, -20.0 + j as f32 * 13.0, 11.2, 8.0, 0.1, 0.1, c(0xffffff));
                m.b(t, -20.0 + j as f32 * 13.0, 11.4, 8.4, 5.0, 0.8, 5.0, c(0xffffff));
                m.b(t, -20.0 + j as f32 * 13.0, 11.9, 9.8, 2.0, 0.8, 2.0, c(0xffc830));
            }
            fire(m, &mv(t, 4.0, 34.0, 0.0), time, 0.7);
            if near {
                folk(m, t, -12.0, 32.0, 0.2, 97, time);
                folk(m, t, 22.0, 34.0, 3.0, 98, time);
                lights_on_string(m, (x - 28.0, y + 11.0, 27.0), (x + 30.0, y + 44.0, 24.0), 9, time);
                m.b(t, 30.0, 44.0, 0.0, 1.8, 1.8, 24.0, wood);
            }
        }
        45 => {
            // valley station of the cable car
            m.b(t, 0.0, 0.0, 0.0, 44.0, 34.0, 24.0, c(0xe0d4bc));
            m.b(t, -14.0, -18.0, 5.0, 14.0, 2.0, 16.0, c(0x24282e));
            m.gable(t, 0.0, 0.0, 24.0, 54.0, 46.0, 15.0, cap(c(0x7a4a34)), c(0x8a6238));
            window(m, t, -9.0, 17.4, 7.0, 13.0, 1.0, 9.0);
            m.b(t, 10.0, 17.4, 0.0, 10.0, 1.0, 16.0, c(0x8a3a2c));
            m.b(t, 0.0, 22.0, 22.0, 34.0, 1.6, 8.0, c(0x24282e));
            m.e(t, 0.0, 23.2, 24.0, 28.0, 0.6, 4.0, c(0x7ad8ff));
        }
        _ => {}
    }
}
/// Blows every eleven seconds.
fn geyser(m: &mut M, t: &T, time: f32, lod: u8) {
    for (r, z, col) in [(46.0, 0.6, 0xe0b070), (36.0, 1.4, 0xf0d8a0), (26.0, 2.4, 0x50c8b8), (14.0, 3.2, 0xf4ead0)] {
        m.cone(t, 0.0, 0.0, 0.0, r, r * 0.94, z, c(col), Mat::Plain);
    }
    m.cone(t, 0.0, 0.0, 3.0, 11.0, 6.0, 7.0, c(0xe8d8b8), Mat::Plain);
    m.cyl(t, 0.0, 0.0, 10.0, 4.4, 0.3, c(0x2a5a60));
    let p = (time / 11.0).fract();
    let k = ease(0.60, 0.66, p) * (1.0 - ease(0.88, 0.98, p));
    let n = if lod == 0 { 9 } else { 22 };
    if k > 0.02 {
        for j in 0..n {
            let f = (time * 1.1 + j as f32 / n as f32).fract();
            let a = j as f32 * 2.4;
            let r = f * f * 17.0;
            let z = 10.0 + (1.0 - (1.0 - f) * (1.0 - f)) * 92.0 * k * if j % 3 == 0 { 0.7 } else { 1.0 };
            let w = 5.0 + f * 7.0;
            m.part(&yaw(t, a), r, 0.0, z, w, w, w * 1.3, Color::new(0.86, 0.96, 1.0, 0.85 * (1.0 - f * 0.7)), Mat::Plain);
        }
    }
    for j in 0..4 {
        let f = (time * 0.16 + j as f32 * 0.25).fract();
        m.ball(t, f * 20.0, -f * 6.0, 12.0 + f * (44.0 + 60.0 * k), 5.0 + f * 13.0, Color::new(0.96, 0.98, 1.0, 0.30 * (1.0 - f)), Mat::Plain);
    }
}
/// Where the river drops out of the northern mountains.
fn waterfall(m: &mut M, x: f32, y: f32, time: f32, lod: u8) {
    let top = 58.0;
    let rock = |j: i32| some(&[0x74726c, 0x84827a, 0x66655f, 0x7a7c70], hsh(j, 5, 77));
    // shelf the river runs along up there, and broken cliffs either side
    m.b(&at(x + 4.0, y - 150.0, -14.0), 0.0, 0.0, 0.0, 190.0, 290.0, top + 13.0, rock(1));
    for j in 0..14 {
        let s = if j % 2 == 0 { -1.0 } else { 1.0 };
        let q = yaw(&at(x + s * (54.0 + hsh(j, 1, 78) * 50.0), y - 8.0 - (j / 2) as f32 * 40.0, -14.0), hsh(j, 2, 78) - 0.5);
        m.b(&q, 0.0, 0.0, 0.0, 46.0, 40.0, top + 4.0 + hsh(j, 3, 78) * 30.0, rock(j));
        m.s(&q, 0.0, 0.0, top + 4.0 + hsh(j, 3, 78) * 30.0, 42.0, 36.0, 3.0, if biome() == 2 { c(0xf0f6fb) } else { c(0x5c8a4c) });
    }
    for j in 0..6 {
        let q = yaw(&at(x - 60.0 + j as f32 * 24.0, y + 14.0 + hsh(j, 6, 78) * 10.0, -10.0), j as f32);
        m.b(&q, 0.0, 0.0, 0.0, 15.0, 13.0, 9.0 + hsh(j, 7, 78) * 6.0, rock(j + 30));
    }
    let ice = biome() == 2;
    let blue = if ice { c(0xbcdcec) } else { c(0x4a9cc0) };
    m.b(&at(x, y - 145.0, top - 2.0), 0.0, 0.0, 0.0, 62.0, 290.0, 2.4, blue);
    m.b(&at(x, y + 1.0, WET), 0.0, 0.0, 0.0, 62.0, 6.0, top + 2.6, blue);
    let n = if lod == 0 { 7 } else { 14 };
    for j in 0..n {
        let sx = x - 28.0 + 56.0 * j as f32 / (n - 1) as f32;
        for i in 0..3 {
            let p = if ice { hsh(j, i, 80) } else { (time * 0.7 + hsh(j, i, 80)).fract() };
            m.b(&at(sx, y + 4.6, 0.0), 0.0, 0.0, WET + (1.0 - p) * (top - 8.0), 3.4, 1.2, 12.0, c(0xe6f6fc));
        }
    }
    if !ice {
        for j in 0..n {
            let p = (time * 0.5 + hsh(j, 9, 80)).fract();
            m.ball(&at(x - 34.0 + hsh(j, 8, 80) * 68.0, y + 10.0 + p * 16.0, 0.0), 0.0, 0.0, WET + 4.0 + p * 13.0, 5.0 + p * 8.0, Color::new(0.95, 0.99, 1.0, 0.36 * (1.0 - p)), Mat::Plain);
        }
    }
}
fn treasure_island(m: &mut M, x: f32, y: f32, time: f32, lod: u8) {
    let sand = c(0xc8b482);
    let q = at(x, y, 0.0);
    for (r, h) in [(104.0, 5.2), (84.0, 7.6), (60.0, 10.0), (34.0, 12.0)] {
        m.cone(&q, 0.0, 0.0, -9.0, r + 8.0, r, h + 3.0, sand, Mat::Plain);
    }
    let g = 5.8;
    for (i, (a, b)) in [(-30.0, -14.0), (-14.0, -34.0), (30.0, -26.0)].iter().enumerate() {
        grow(m, &Item { k: K::Palm, x: x + a, y: y + b, h: g - 2.0, s: 13.0 + i as f32, a: i as f32 * 2.0, r: 0.3, snow: false }, time, lod, false);
    }
    // the chest, the cross that marks it and a ship that did not make it
    let t = yaw(&mv(&q, 18.0, 16.0, g - 2.0), 0.4);
    m.b(&t, 0.0, 0.0, 0.0, 18.0, 12.0, 8.0, c(0x8a5a30));
    m.b(&t, 0.0, 0.0, 8.0, 16.0, 10.0, 3.0, c(0xffd040));
    m.b(&roll(&mv(&t, 0.0, -6.0, 8.0), 1.0), 0.0, 6.0, 0.0, 18.0, 12.0, 4.0, c(0x9a6a3a));
    for a in [0.78, -0.78] {
        m.b(&yaw(&mv(&q, -22.0, 26.0, g - 1.6), a), 0.0, 0.0, 0.0, 26.0, 4.0, 1.0, c(0xd83a34));
    }
    let s = roll(&yaw(&at(x + 86.0, y + 34.0, -4.0), 0.5), 0.3);
    m.b(&s, 0.0, 0.0, 0.0, 74.0, 24.0, 15.0, c(0x6a4a30));
    m.b(&s, -28.0, 0.0, 15.0, 20.0, 24.0, 11.0, c(0x7a5838));
    m.b(&s, 4.0, 0.0, 15.0, 3.6, 3.6, 52.0, c(0x5a4028));
    m.b(&s, 4.0, 1.0, 36.0, 40.0, 1.4, 20.0, c(0xd8d0bc));
    m.b(&s, 4.0, 2.0, 42.0, 9.0, 1.0, 9.0, c(0x24262c));
}

/// Is anything about that this thing would have to make way for? Gives how tall it may stand.
fn up(city: &mut City, id: (i32, i32, i32), x: f32, y: f32, w: f32, d: f32, h: f32) -> Option<f32> {
    if city.solid.is_empty() && city.hot.is_empty() { Some(1.0) } else { city.stand(id, x, y, w, d, h) }
}

/// Everything standing on one country block (trees, rocks, crops, hamlets, landmarks).
/// `city` carries the helpers that keep scenery clear of buildings (`free`, `stand`).
pub fn wild(city: &mut City, m: &mut M, bx: i32, by: i32) {
    let (t, lod) = (city.t, city.lod);
    let mine = |x: f32, y: f32| (x as i32, y as i32) == (bx, by);
    // the dirt oval, a piece at a time
    if track_dist((bx as f32 + 0.5) * ROAD, (by as f32 + 0.5) * ROAD) < 420.0 {
        track(m, bx, by, lod);
    }
    for (i, (x, y, k, a)) in HOUSES.iter().enumerate() {
        if mine(*x, *y) {
            let (x, y) = (x * ROAD, y * ROAD);
            let (w, d, h) = bulk(*k);
            if let Some(s) = up(city, (bx, by, 4000 + i as i32), x, y, w, d, h) {
                m.drape = true;
                m.shadow(x - w * 0.42, y - d * 0.42, w * 0.84, d * 0.84, h * 0.7 * s);
                m.drape = false;
                house(m, &scl_h(&yaw(&at(x, y, floor_at(x, y)), *a), s), *k, t, lod, x, y);
            }
        }
    }
    for (x, y, _, id) in SIGHTS {
        if mine(x, y) {
            let (x, y) = (x * ROAD, y * ROAD);
            let (w, d, h) = size_of(id);
            if let Some(s) = up(city, (bx, by, 4200 + id as i32), x, y, w, d, h) {
                if matches!(id, 2 | 7 | 8 | 10 | 11 | 16 | 17 | 34 | 38 | 44 | 45) {
                    m.drape = true;
                    m.shadow(x - w * 0.4, y - d * 0.4, w * 0.8, d * 0.8, h * 0.7 * s);
                    m.drape = false;
                }
                let base = floor_at(x, y).max(if matches!(id, 8 | 19 | 23 | 24 | 39) { LOW } else { -99.0 });
                sight(m, id, &scl_h(&at(x, y, base), s), x, y, t, lod);
            }
        }
    }
    let quiet = city.solid.is_empty() && city.hot.is_empty();
    let p = plants(bx, by);
    for (i, o) in p.big.iter().enumerate() {
        if quiet {
            grow(m, o, t, lod, false);
            continue;
        }
        let tall = match o.k {
            K::Pine | K::Fir | K::Jungle | K::Palm => o.s * 4.0,
            K::Oak | K::Birch | K::Willow | K::Dead | K::Cactus | K::Cypress | K::Boulder | K::Butte => o.s * 2.8,
            K::Fruit => o.s * 2.4,
            K::Pole => 46.0,
            _ => 0.0,
        };
        if tall > 0.0 {
            let w = if o.k == K::Pole { 5.0 } else { o.s * 1.7 };
            if let Some(s) = city.stand((bx, by, 5000 + i as i32), o.x, o.y, w, w, tall) {
                grow(m, o, t, lod, s < 0.6);
            }
        } else if city.free(o.x, o.y, if matches!(o.k, K::Lavender | K::Corn | K::Wheat | K::Cabbage | K::Sunny) { 17.0 } else { o.s }) {
            grow(m, o, t, lod, false);
        }
    }
    if areas::area(bx, by).kind == AK::Swamp && areas::area_of(bx, by) >= areas::CITY_N {
        // mist creeping over the bog
        for j in 0..2 {
            let k = hsh(bx, by, 40 + j);
            let (x, y) = ((bx as f32 + 0.5) * ROAD + (t * 0.05 + k * 30.0).sin() * 170.0, (by as f32 + 0.3 + 0.5 * j as f32) * ROAD + (t * 0.07 + k * 9.0).cos() * 60.0);
            m.disc(x, y, 140.0, 16.0, Color::new(0.80, 0.92, 0.86, 0.20), true);
        }
    }
    if lod > 0 {
        for o in &p.small {
            if quiet || city.free(o.x, o.y, 4.0) {
                grow(m, o, t, lod, false);
            }
        }
    }
}
fn track(m: &mut M, bx: i32, by: i32, lod: u8) {
    let (cx, cy, rx, ry) = TRACK;
    let n = 72;
    let p = |k: i32| {
        let (s, c) = (k as f32 / n as f32 * PI * 2.0).sin_cos();
        let (x, y) = (cx + c * rx, cy + s * ry);
        (vec3(x, floor_at(x, y).max(LOW) + 0.35, y), vec2(c * ry, s * rx).normalize())
    };
    let mud = climate(c(0x8a6440), AK::Dust, biome());
    let lite = lighten(mud, 0.12);
    for k in 0..n {
        let (a, b) = (p(k), p(k + 1));
        if areas::block_at((a.0.x + b.0.x) / 2.0, (a.0.z + b.0.z) / 2.0) != (bx, by) {
            continue;
        }
        strip(m, &[a, b], &[(-36.0, mud), (-28.0, lite), (-14.0, mud), (0.0, lite), (14.0, darken(mud, 0.12)), (28.0, lite), (36.0, mud)], true);
        for (d, col) in [(-34.0, if k % 2 == 0 { 0xe04a3a } else { 0xf6f2ea }), (35.0, if k % 2 == 0 { 0xf6f2ea } else { 0x3a7ae0 })] {
            let (u, v) = (a.0 + vec3(a.1.x, 0.0, a.1.y) * d, b.0 + vec3(b.1.x, 0.0, b.1.y) * d);
            if lod > 0 || k % 2 == 0 {
                m.bar(&at(0.0, 0.0, 0.0), (u.x, u.z, u.y + 1.4), (v.x, v.z, v.y + 1.4), 4.0, c(col), Mat::Plain);
            }
        }
        if k == 54 {
            // chequered line under a banner
            for i in 0..12 {
                for j in 0..2 {
                    m.b(&at(a.0.x + 3.0 + j as f32 * 5.6, a.0.z - 30.0 + i as f32 * 5.4, a.0.y), 0.0, 0.0, 0.0, 5.6, 5.4, 0.35, if (i + j) % 2 == 0 { WHITE } else { c(0x18181c) });
                }
            }
            for s in [-42.0, 42.0] {
                m.b(&at(a.0.x + 6.0, a.0.z + s, 1.0), 0.0, 0.0, 0.0, 3.4, 3.4, 40.0, c(0x4a525c));
            }
            m.b(&at(a.0.x + 6.0, a.0.z, 32.0), 0.0, 0.0, 0.0, 3.0, 84.0, 10.0, c(0xe04a3a));
        }
    }
}

/// Light from country things (campfires, hamlet windows, mushrooms) on one block.
pub fn lights(m: &mut M, bx: i32, by: i32, t: f32) {
    for (x, y, r, col, k) in &plants(bx, by).glow {
        let warm = *col == 0xff8a30;
        // by day only the fires are worth it
        if m.night > 0.05 || warm {
            m.light(*x, *y, *r, c(*col), k * if warm { 1.0 + 0.12 * (t * 13.0 + x).sin() } else { 1.0 });
        }
    }
    if (bx, by) == (31, 13) && m.night > 0.15 {
        // the lighthouse beam sweeping over the shore
        for s in [0.0, PI] {
            let a = t * 0.5 + s;
            m.light(31.35 * ROAD + a.cos() * 330.0, 13.35 * ROAD + a.sin() * 330.0, 150.0, c(0xfff0b8), 1.1);
        }
    }
}

/// Animals roaming the country, and boats on the water.
pub fn animals(m: &mut M, wr: Rect, t: f32, lod: u8) {
    crate::animals::draw(m, wr, t, lod);
}
