//! The lay of the land: which block belongs to which district or stretch of country, where the river,
//! the hills and the roads run, and how high the ground is. Data and queries only, no drawing.
//! Coordinates: world units (0..12800), blocks are 400 across (0..32).
use crate::defs::*;
use std::sync::OnceLock;

/// Blocks along one side of the map.
pub const LN: usize = 32;

/// What sort of place an area is. The first ten are city districts, the rest is country.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum AK {
    // the city
    Core,
    Neon,
    Lantern,
    Old,
    Campus,
    Iron,
    Docks,
    Suburb,
    Villas,
    Brick,
    // the country
    Meadow,
    Farm,
    Forest,
    Swamp,
    Lavender,
    Orchard,
    Lake,
    Canyon,
    Dust,
    Beach,
    Cove,
    Timber,
    Sawmill,
    Downs,
    Mountain,
    Frost,
    Mine,
    Springs,
    Amber,
    Delta,
    Trailer,
}

pub struct Area {
    pub name: &'static str,
    pub kind: AK,
    /// centre in blocks
    pub at: (f32, f32),
    pub desc: &'static str,
}
impl Area {
    pub fn city(&self) -> bool {
        (self.kind as u8) < AK::Meadow as u8
    }
}

const fn ar(name: &'static str, kind: AK, x: f32, y: f32, desc: &'static str) -> Area {
    Area { name, kind, at: (x, y), desc }
}
/// How many of `AREAS` are city districts (they come first).
pub const CITY_N: usize = 10;
pub const AREAS: [Area; 31] = [
    ar("Downtown Core", AK::Core, 16.5, 15.0, "Glass towers, bankers and big spenders."),
    ar("Neon Strip", AK::Neon, 16.0, 20.5, "Clubs, casinos and people who never sleep."),
    ar("Lantern Row", AK::Lantern, 20.5, 12.0, "Night markets, noodle bars and red lanterns."),
    ar("Old Quarter", AK::Old, 12.0, 13.5, "Crooked lanes, cafes and a clock tower."),
    ar("University Hill", AK::Campus, 18.8, 9.5, "Students cramming, bands practising."),
    ar("Ironworks", AK::Iron, 21.0, 20.5, "Factories, pipes and night shifts."),
    ar("The Docks", AK::Docks, 22.5, 16.5, "Cranes, containers and sailors on leave."),
    ar("Maple Court", AK::Suburb, 11.0, 20.5, "Neat lawns, nosy neighbours, bored parents."),
    ar("Silver Heights", AK::Villas, 12.5, 9.0, "Villas with pools and people with secrets."),
    ar("The Brickyards", AK::Brick, 8.8, 16.5, "Walk-up flats, stoops and street ball."),
    ar("Green Valley", AK::Meadow, 5.0, 27.0, "Wide open grass. Plenty of room to build."),
    ar("Sunfield Farms", AK::Farm, 9.0, 25.0, "Corn, barns and long working days."),
    ar("Whisper Pines", AK::Forest, 2.5, 23.6, "Deep woods. Campers and hermits."),
    ar("Croaker Swamp", AK::Swamp, 3.0, 30.7, "Reeds, fog and glowing mushrooms."),
    ar("Lavender Fields", AK::Lavender, 11.0, 29.0, "Purple rows as far as you can see."),
    ar("Orchard Hills", AK::Orchard, 16.0, 27.0, "Fruit trees in tidy lines."),
    ar("Mirror Lake", AK::Lake, 21.5, 30.0, "Still water, rowing boats and a marina."),
    ar("Red Rock Canyon", AK::Canyon, 27.5, 27.5, "Mesas, arches and dust devils."),
    ar("Dust Flats", AK::Dust, 29.0, 22.0, "A dirt racetrack in the middle of nowhere."),
    ar("Palmetto Beach", AK::Beach, 30.0, 16.0, "Sand, surf and beach bars."),
    ar("Fisher's Cove", AK::Cove, 28.5, 10.0, "Fishing shacks and salty stories."),
    ar("Timberline", AK::Timber, 27.0, 5.0, "Tall firs up to the snow."),
    ar("Sawmill Woods", AK::Sawmill, 22.5, 6.0, "Stacked logs and sawdust."),
    ar("Windy Downs", AK::Downs, 16.0, 4.0, "Rolling hills full of wind turbines."),
    ar("Mount Hollow", AK::Mountain, 10.0, 3.0, "A real mountain, with a cave in it."),
    ar("Frostpine Ridge", AK::Frost, 5.0, 5.0, "Snow, wolves and a frozen pond."),
    ar("Old Mine Hills", AK::Mine, 4.0, 11.0, "Abandoned shafts and rusty carts."),
    ar("Steam Springs", AK::Springs, 4.5, 16.0, "Hot pools and geysers."),
    ar("Amber Woods", AK::Amber, 5.8, 20.6, "Autumn trees all year round."),
    ar("Reed Delta", AK::Delta, 24.8, 25.0, "Little islands, herons and reeds."),
    ar("Trailer Park", AK::Trailer, 2.2, 2.2, "Caravans, fairy lights and gossip."),
];

/// Little settlements out in the country: block, name.
pub const HAMLETS: [((i32, i32), &str); 14] = [
    ((7, 24), "Miller's Farm"),
    ((8, 27), "Gas & Go"),
    ((6, 21), "The Roadhouse"),
    ((11, 28), "Drive-in"),
    ((16, 28), "Rail camp"),
    ((20, 28), "Marina"),
    ((10, 6), "Water tower village"),
    ((22, 6), "Sawmill"),
    ((29, 10), "Fish market"),
    ((2, 2), "Trailer park"),
    ((25, 21), "Truck stop"),
    ((29, 22), "Racetrack"),
    ((3, 10), "Mining camp"),
    ((29, 15), "Beach bar"),
];

/// The river, from the northern hills through the city to the lake, in blocks.
const RIVER: [(f32, f32); 15] = [
    (13.2, -2.0),
    (12.6, 4.0),
    (13.4, 7.0),
    (13.45, 10.5),
    (14.45, 13.5),
    (14.5, 16.5),
    (15.4, 19.45),
    (17.5, 20.5),
    (20.0, 19.5),
    (22.3, 18.5),
    (24.3, 18.5),
    (24.5, 19.6),
    (23.5, 22.8),
    (23.4, 25.5),
    (22.0, 29.0),
];
/// Hills: centre and reach in blocks, top height.
const HILLS: [(f32, f32, f32, f32); 12] = [
    (9.8, 2.0, 2.7, 250.0),
    (7.7, 1.2, 1.7, 190.0),
    (21.8, 2.3, 2.5, 180.0),
    (24.4, 1.4, 1.8, 230.0),
    (0.6, 13.2, 1.7, 170.0),
    (0.3, 21.3, 1.9, 150.0),
    (0.7, 7.6, 1.7, 180.0),
    (24.7, 30.7, 1.6, 110.0),
    (30.8, 25.4, 1.4, 100.0),
    (31.0, 1.6, 2.2, 230.0),
    (14.7, 1.9, 1.3, 60.0),
    (18.6, 2.0, 1.3, 60.0),
];
/// Ponds and lakes: centre and radius in blocks.
const PONDS: [(f32, f32, f32); 9] = [
    (21.5, 30.4, 1.35),
    (2.6, 31.0, 0.8),
    (1.3, 29.8, 0.5),
    (6.5, 3.4, 0.5),
    (3.4, 17.6, 0.33),
    (2.8, 14.9, 0.3),
    (26.4, 24.2, 0.7),
    (9.6, 27.2, 0.3),
    (15.2, 30.3, 0.32),
];

fn hash(a: i32, b: i32, k: i32) -> f32 {
    let mut h = (a.wrapping_mul(374761393)).wrapping_add(b.wrapping_mul(668265263)).wrapping_add(k.wrapping_mul(1274126177)) as u32;
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    ((h ^ (h >> 16)) & 0xffffff) as f32 / 16777216.0
}
/// Smooth noise, 0 to 1. One unit of x is one bump.
pub fn noise(x: f32, y: f32, k: i32) -> f32 {
    let (ix, iy) = (x.floor(), y.floor());
    let s = |f: f32| f * f * (3.0 - 2.0 * f);
    let (fx, fy) = (s(x - ix), s(y - iy));
    let (ix, iy) = (ix as i32, iy as i32);
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    l(l(hash(ix, iy, k), hash(ix + 1, iy, k), fx), l(hash(ix, iy + 1, k), hash(ix + 1, iy + 1, k), fx), fy)
}
fn seg(px: f32, py: f32, a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let k = (((px - a.0) * dx + (py - a.1) * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
    (px - a.0 - dx * k).hypot(py - a.1 - dy * k)
}
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

// ---------- blocks ----------

fn table() -> &'static [u8; LN * LN] {
    static T: OnceLock<[u8; LN * LN]> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = [0u8; LN * LN];
        for by in 0..LN {
            for bx in 0..LN {
                let (x, y) = (bx as f32 + 0.5, by as f32 + 0.5);
                let a = (y - 16.0).atan2(x - 16.0);
                let edge = 8.0 + 0.55 * (a * 3.0 + 1.0).sin() + 0.4 * (a * 5.0).cos();
                let city = (x - 16.0).hypot(y - 16.0) < edge;
                let (lo, hi) = if city { (0, CITY_N) } else { (CITY_N, AREAS.len()) };
                let mut best = (f32::MAX, lo);
                for i in lo..hi {
                    let d = (x - AREAS[i].at.0).hypot(y - AREAS[i].at.1);
                    if d < best.0 {
                        best = (d, i);
                    }
                }
                t[by * LN + bx] = best.1 as u8;
            }
        }
        t
    })
}
/// Index into `AREAS` of the block (clamped to the map).
pub fn area_of(bx: i32, by: i32) -> usize {
    let n = LN as i32 - 1;
    table()[(by.clamp(0, n) as usize) * LN + bx.clamp(0, n) as usize] as usize
}
pub fn area(bx: i32, by: i32) -> &'static Area {
    &AREAS[area_of(bx, by)]
}
pub fn block_at(x: f32, y: f32) -> (i32, i32) {
    ((x / ROAD).floor() as i32, (y / ROAD).floor() as i32)
}
pub fn area_at(x: f32, y: f32) -> &'static Area {
    let (bx, by) = block_at(x, y);
    area(bx, by)
}
/// A block of the city. Outside the map counts as country.
pub fn is_city(bx: i32, by: i32) -> bool {
    (0..LN as i32).contains(&bx) && (0..LN as i32).contains(&by) && area_of(bx, by) < CITY_N
}
pub fn hamlet(bx: i32, by: i32) -> Option<usize> {
    HAMLETS.iter().position(|h| h.0 == (bx, by))
}
/// A city block the river runs through: no buildings, a riverside park instead.
pub fn river_block(bx: i32, by: i32) -> bool {
    static T: OnceLock<Vec<bool>> = OnceLock::new();
    let t = T.get_or_init(|| {
        (0..LN * LN)
            .map(|i| {
                let (bx, by) = ((i % LN) as f32, (i / LN) as f32);
                (0..=8).any(|a| (0..=8).any(|b| water((bx + 0.12 + a as f32 * 0.095) * ROAD, (by + 0.12 + b as f32 * 0.095) * ROAD) > -14.0))
            })
            .collect()
    });
    is_city(bx, by) && t[by as usize * LN + bx as usize]
}
/// One of the big places that fill several city blocks with no street between them.
/// Gives its number (0 Central Park, 1 Stadium, 2 University, 3 Grand Station) and its blocks (x0, y0, w, h).
pub fn superblock(bx: i32, by: i32) -> Option<(usize, (i32, i32, i32, i32))> {
    SUPER.iter().enumerate().find(|(_, s)| bx >= s.0 && bx < s.0 + s.2 && by >= s.1 && by < s.1 + s.3).map(|(i, s)| (i, *s))
}
pub const SUPER: [(i32, i32, i32, i32); 4] = [(17, 13, 3, 2), (10, 17, 2, 2), (18, 9, 2, 2), (17, 11, 2, 1)];

// ---------- roads ----------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Road {
    None,
    /// city street with sidewalks
    Street,
    /// paved, no sidewalks
    Country,
    Dirt,
    Rail,
}
/// The road along one side of a block. `axis` 0: running left to right along the top of block (i, j).
/// `axis` 1: running up and down along the left of block (i, j).
pub fn road(axis: u8, i: i32, j: i32) -> Road {
    let n = LN as i32;
    if i < 0 || j < 0 || i > n || j > n || (axis == 0 && i >= n) || (axis == 1 && j >= n) {
        return Road::None;
    }
    if axis == 0 && j as f32 * ROAD == RAIL_Y {
        return Road::Rail;
    }
    let (a, b) = if axis == 0 { ((i, j - 1), (i, j)) } else { ((i - 1, j), (i, j)) };
    if let (Some(p), Some(q)) = (superblock(a.0, a.1), superblock(b.0, b.1)) {
        if p.0 == q.0 {
            return Road::None;
        }
    }
    if is_city(a.0, a.1) || is_city(b.0, b.1) {
        return Road::Street;
    }
    if axis == 0 {
        match j {
            8 if (2..30).contains(&i) => Road::Country,
            25 if i < 13 => Road::Country,
            29 if (2..13).contains(&i) => Road::Dirt,
            18 if i < 12 => Road::Country,
            14 if i > 20 && i < 30 => Road::Country,
            24 if i >= 13 && i < 30 => Road::Country,
            _ => Road::None,
        }
    } else {
        match i {
            8 if (18..29).contains(&j) => Road::Country,
            13 if j > 20 => Road::Country,
            18 if j < 12 => Road::Country,
            5 if (8..18).contains(&j) => Road::Dirt,
            30 if (8..24).contains(&j) => Road::Country,
            27 if (24..29).contains(&j) => Road::Dirt,
            _ => Road::None,
        }
    }
}
/// Country roads wander a little between crossings. For the road along grid line `line` at distance
/// `along` down it: how far it has moved sideways, and its slope there. City streets are straight.
pub fn bend(axis: u8, line: i32, along: f32) -> (f32, f32) {
    let k = (along / ROAD).floor() as i32;
    let r = if axis == 0 { road(0, k, line) } else { road(1, line, k) };
    if !matches!(r, Road::Country | Road::Dirt) {
        return (0.0, 0.0);
    }
    let f = along / ROAD - k as f32;
    let amp = (hash(line, k, 40 + axis as i32) - 0.5) * 2.0 * if r == Road::Dirt { 60.0 } else { 46.0 };
    let p = std::f32::consts::PI;
    let s = (p * f).sin();
    (amp * s * s, amp * p / ROAD * (2.0 * p * f).sin())
}
/// How far from the middle of the nearest road or track, up to about 400.
pub fn road_dist(x: f32, y: f32) -> f32 {
    let mut best: f32 = 400.0;
    let (i, j) = ((x / ROAD).round() as i32, (y / ROAD).round() as i32);
    for q in j - 1..=j + 1 {
        let k = (x / ROAD).floor() as i32;
        if road(0, k, q) != Road::None {
            best = best.min((y - q as f32 * ROAD - bend(0, q, x).0).abs());
        }
    }
    for q in i - 1..=i + 1 {
        let k = (y / ROAD).floor() as i32;
        if road(1, q, k) != Road::None {
            best = best.min((x - q as f32 * ROAD - bend(1, q, y).0).abs());
        }
    }
    // the outer side of a bend or a dead end is near a road too, though none runs along it
    if [road(0, i - 1, j), road(0, i, j), road(1, i, j - 1), road(1, i, j)].iter().any(|r| *r != Road::None) {
        best = best.min((x - i as f32 * ROAD).hypot(y - j as f32 * ROAD));
    }
    best
}

// ---------- water and height ----------

/// Where the beach meets the sea on the east side, in blocks, or far away where there is none.
fn coast(by: f32) -> f32 {
    31.35 + 0.35 * (by * 0.9).sin() + 0.2 * (by * 2.3 + 1.0).sin() + smooth(7.0, 4.0, by) * 4.0 + smooth(25.0, 27.0, by) * 4.0
}
/// How deep into water a spot is, in units from the bank: above 0 is wet, below 0 is dry land.
/// Right for anything within about 200 of water. Bridges are not counted (see `bridge`).
pub fn water(x: f32, y: f32) -> f32 {
    let (px, py) = (x / ROAD, y / ROAD);
    let mut d = f32::MAX;
    let mut wide = 0.0;
    for k in 0..RIVER.len() - 1 {
        let s = seg(px, py, RIVER[k], RIVER[k + 1]);
        if s < d {
            d = s;
            wide = if (7..12).contains(&k) { 0.15 } else if k < 2 { 0.08 } else { 0.115 };
        }
    }
    let wob = if is_city(px.floor() as i32, py.floor() as i32) { 0.0 } else { (noise(px * 2.2, py * 2.2, 3) - 0.5) * 0.09 };
    let mut best = wide + wob - d;
    for (cx, cy, r) in PONDS {
        let a = (py - cy).atan2(px - cx);
        best = best.max(r * (1.0 + 0.12 * (a * 3.0 + cx).sin() + 0.07 * (a * 5.0 + cy).cos()) - (px - cx).hypot(py - cy));
    }
    // reed islands in the delta
    if best > 0.0 && (px - 26.4).hypot(py - 24.2) < 1.0 {
        best -= (noise(px * 5.0, py * 5.0, 8) - 0.45).max(0.0) * 1.6;
    }
    best = best.max(px - coast(py));
    best * ROAD
}
/// Is this spot on a road or rail deck (which crosses water on a bridge)?
pub fn bridge(x: f32, y: f32) -> bool {
    road_dist(x, y) < 32.0
}

pub const STEP: f32 = 40.0;
const PAD: f32 = 1600.0;
const N: usize = ((WW + PAD * 2.0) / STEP) as usize + 1;
fn heights() -> &'static Vec<f32> {
    static T: OnceLock<Vec<f32>> = OnceLock::new();
    T.get_or_init(|| {
        let mut out = vec![0.0; N * N];
        for iy in 0..N {
            for ix in 0..N {
                let (x, y) = (ix as f32 * STEP - PAD, iy as f32 * STEP - PAD);
                out[iy * N + ix] = raw(x, y);
            }
        }
        out
    })
}
/// How free the land is to rise here: 0 beside roads, homes, turfs, lots and the city, 1 out in the open.
fn loose(x: f32, y: f32) -> f32 {
    let mut k = smooth(45.0, 210.0, road_dist(x, y));
    for h in HOMES {
        k = k.min(smooth(640.0, 1000.0, (x - h.0).hypot(y - h.1)));
    }
    for t in TURFS {
        k = k.min(smooth(130.0, 330.0, (x - t.1).hypot(y - t.2)));
    }
    let (bx, by) = block_at(x, y);
    for j in by - 1..=by + 1 {
        for i in bx - 1..=bx + 1 {
            if is_city(i, j) || hamlet(i, j).is_some() {
                let (dx, dy) = ((i as f32 * ROAD - x).max(x - (i + 1) as f32 * ROAD).max(0.0), (j as f32 * ROAD - y).max(y - (j + 1) as f32 * ROAD).max(0.0));
                k = k.min(smooth(20.0, 260.0, dx.hypot(dy)));
            }
        }
    }
    k
}
fn raw(x: f32, y: f32) -> f32 {
    let (px, py) = (x / ROAD, y / ROAD);
    let mut h = 0.0f32;
    for (i, (cx, cy, r, top)) in HILLS.iter().enumerate() {
        let d = (px - cx).hypot(py - cy) / r;
        if d < 1.0 {
            // a ragged peak, or a flat-topped mesa in the canyon
            let v = if i == 7 || i == 8 { smooth(1.0, 0.62, d + (noise(px * 3.0, py * 3.0, 5) - 0.5) * 0.2) * (0.9 + 0.1 * noise(px * 6.0, py * 6.0, 6)) } else { (1.0 - d).powf(1.25) * (0.72 + 0.56 * noise(px * 3.1, py * 3.1, 7)) };
            h = h.max(top * v);
        }
    }
    let out = (-px).max(px - 32.0).max(-py).max(py - 32.0);
    let wild = loose(x, y);
    if out > 0.0 {
        // a ring of mountains past the edge of the map, open to the sea in the east
        let ring = smooth(0.05, 2.2, out) * (150.0 + 260.0 * noise(px * 0.9, py * 0.9, 9)) * (0.75 + 0.5 * noise(px * 3.0, py * 3.0, 10));
        h = h.max(ring * smooth(-0.3, 1.0, coast(py) + 1.2 - px.max(31.0)).max(if (6.0..26.0).contains(&py) { 0.0 } else { 0.6 }));
        h = h.max(0.0);
    } else {
        h *= wild;
    }
    // soft bumps everywhere that nothing needs to stand level
    h += wild * 0.8 * noise(px * 2.5, py * 2.5, 11);
    let w = water(x, y);
    if w > -46.0 && !(is_city(px.floor() as i32, py.floor() as i32) && w < -10.0) {
        let bank = smooth(-46.0, 0.0, w);
        h = h * (1.0 - bank) - 3.0 * bank - 9.0 * smooth(0.0, 40.0, w);
    }
    h
}
/// Height of the ground above the level of the sidewalks (which is 2). Below 0 under water.
/// Works a little way past the edges of the map too.
pub fn hill(x: f32, y: f32) -> f32 {
    let t = heights();
    let (fx, fy) = (((x + PAD) / STEP).clamp(0.0, (N - 2) as f32 + 0.999), ((y + PAD) / STEP).clamp(0.0, (N - 2) as f32 + 0.999));
    let (ix, iy) = (fx as usize, fy as usize);
    let (kx, ky) = (fx - ix as f32, fy - iy as f32);
    let g = |a: usize, b: usize| t[b * N + a];
    let (a, b) = (g(ix, iy) * (1.0 - kx) + g(ix + 1, iy) * kx, g(ix, iy + 1) * (1.0 - kx) + g(ix + 1, iy + 1) * kx);
    a * (1.0 - ky) + b * ky
}
/// Surface of the water, on the same scale as `hill`.
pub const WATER: f32 = -4.0;
/// How much higher than on a sidewalk someone standing here is. Bridges are level, waders sink to the waist.
pub fn lift(x: f32, y: f32) -> f32 {
    let h = hill(x, y);
    if h < 0.0 {
        if bridge(x, y) { 0.0 } else { h.max(WATER - 5.0) }
    } else if h < 1.0 {
        0.0
    } else {
        h
    }
}
/// Can something `half` wide to each side stand here? Not in water, not on a slope.
pub fn buildable(x: f32, y: f32, half: f32) -> bool {
    for a in [-1.0, 0.0, 1.0] {
        for b in [-1.0, 0.0, 1.0] {
            let (px, py) = (x + a * half, y + b * half);
            if water(px, py) > -8.0 || hill(px, py) > 5.0 {
                return false;
            }
        }
    }
    true
}
/// The share of a block that can be built on, 0 to 1.
pub fn usable(bx: i32, by: i32) -> f32 {
    static T: OnceLock<Vec<f32>> = OnceLock::new();
    let t = T.get_or_init(|| {
        (0..LN * LN)
            .map(|i| {
                let (x, y) = ((i % LN) as f32 * ROAD, (i / LN) as f32 * ROAD);
                (0..64).filter(|k| buildable(x + 60.0 + (k % 8) as f32 * 40.0, y + 60.0 + (k / 8) as f32 * 40.0, 30.0)).count() as f32 / 64.0
            })
            .collect()
    });
    let n = LN as i32;
    if (0..n).contains(&bx) && (0..n).contains(&by) { t[by as usize * LN + bx as usize] } else { 0.0 }
}
/// How many people can live on a block: none in open country, a few in hamlets, more downtown.
pub fn beds(bx: i32, by: i32) -> usize {
    if hamlet(bx, by).is_some() {
        return 3;
    }
    if !is_city(bx, by) || river_block(bx, by) || superblock(bx, by).is_some() || block_at(PRECINCT.0, PRECINCT.1) == (bx, by) {
        return 0;
    }
    match area(bx, by).kind {
        AK::Core | AK::Lantern | AK::Neon | AK::Brick => 2,
        _ => 1,
    }
}

#[cfg(test)]
mod tests {}

/// Startup checks used by the self-test: every home, turf and lot stands on firm level ground.
pub fn check(lots: &[(f32, f32)]) -> Result<(), String> {
    for (i, h) in HOMES.iter().enumerate() {
        for (dx, dy) in [(-300.0, -300.0), (0.0, 0.0), (300.0, -300.0), (-300.0, 300.0), (300.0, 300.0)] {
            if !buildable(h.0 + dx, h.1 + dy, 50.0) {
                return Err(format!("home {i} is not level at {dx},{dy}"));
            }
        }
    }
    for t in TURFS {
        if !buildable(t.1, t.2, 40.0) {
            return Err(format!("turf {} is not on level ground", t.0));
        }
    }
    if !buildable(PRECINCT.0, PRECINCT.1, 80.0) {
        return Err("precinct is not on level ground".into());
    }
    for l in lots {
        if !buildable(l.0, l.1, 50.0) {
            return Err(format!("lot at {},{} is not on level ground", l.0, l.1));
        }
    }
    Ok(())
}
