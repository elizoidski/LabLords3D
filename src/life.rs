//! What moves in the streets between frames: traffic that follows the real roads, turns at crossings, brakes,
//! queues and obeys the lights, and crew that turn and stop smoothly. Looks only: nothing here feeds back into
//! the game's rules.
use crate::areas::{self, Road, AK};
use crate::blocky::*;
use crate::defs::*;
use crate::render::*;
use macroquad::prelude::*;
use std::collections::HashMap;
use std::sync::OnceLock;

/// Cars are a little smaller than the model so two lanes and a parked car fit side by side.
pub const CAR: f32 = 0.88;
pub const LANE: f32 = 6.9;
/// A car leaves its lane to turn this far before the middle of a crossing.
const REACH: f32 = 28.0;
const N: i32 = LN as i32;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ride {
    Car,
    Sport,
    Taxi,
    Limo,
    Van,
    Post,
    Truck,
    Bus,
    Pickup,
    Tractor,
    Scooter,
    IceCream,
    Ambulance,
    Camper,
}
/// How many of each drive around.
const FLEET: [(Ride, usize); 14] = [
    (Ride::Car, 112), (Ride::Sport, 16), (Ride::Taxi, 38), (Ride::Limo, 8), (Ride::Van, 24), (Ride::Post, 16), (Ride::Truck, 30),
    (Ride::Bus, 18), (Ride::Pickup, 30), (Ride::Tractor, 12), (Ride::Scooter, 22), (Ride::IceCream, 4), (Ride::Ambulance, 4), (Ride::Camper, 9),
];
const PAINT: [u32; 10] = [0xcc3333, 0x3366cc, 0xdddddd, 0x555555, 0xdd9933, 0x22aa66, 0x222222, 0xf2d230, 0x7a5ab0, 0x8ab8c8];

impl Ride {
    /// Half length and half width on the road.
    pub fn size(self) -> (f32, f32) {
        let (l, w) = match self {
            Ride::Limo => (24.0, 7.6),
            Ride::Van | Ride::Post | Ride::IceCream | Ride::Ambulance => (18.5, 7.8),
            Ride::Truck => (31.0, 8.0),
            Ride::Bus => (30.0, 8.2),
            Ride::Pickup => (18.0, 7.8),
            Ride::Tractor => (14.0, 7.6),
            Ride::Scooter => (8.0, 3.2),
            Ride::Camper => (21.0, 8.0),
            _ => (17.0, 7.6),
        };
        (l * CAR, w * CAR)
    }
    fn pace(self) -> f32 {
        match self {
            Ride::Tractor => 0.42,
            Ride::Truck | Ride::Bus | Ride::Camper => 0.8,
            Ride::IceCream => 0.6,
            Ride::Sport => 1.3,
            Ride::Ambulance => 1.45,
            _ => 1.0,
        }
    }
    /// How much this one likes to drive on such a road in such a place.
    fn likes(self, r: Road, k: AK) -> f32 {
        let town = r == Road::Street;
        let dirt = r == Road::Dirt;
        match self {
            Ride::Car => if dirt { 0.4 } else { 1.0 },
            Ride::Sport => if dirt { 0.0 } else if matches!(k, AK::Core | AK::Neon | AK::Villas | AK::Beach) { 2.0 } else { 0.7 },
            Ride::Taxi => if !town { 0.02 } else if matches!(k, AK::Core | AK::Neon | AK::Lantern) { 2.2 } else { 0.5 },
            Ride::Limo => if !town { 0.01 } else if matches!(k, AK::Core | AK::Neon | AK::Villas) { 3.0 } else { 0.15 },
            Ride::Van => if town { 1.0 } else { 0.4 },
            Ride::Post => if town { 1.2 } else { 0.2 },
            Ride::Truck => if matches!(k, AK::Iron | AK::Docks) { 4.0 } else if town { 0.18 } else if dirt { 0.3 } else { 1.0 },
            Ride::Bus => if town { 1.0 } else if dirt { 0.0 } else { 0.03 },
            Ride::Pickup => if town { 0.12 } else { 3.0 },
            Ride::Tractor => if town { 0.0 } else if matches!(k, AK::Farm | AK::Meadow | AK::Orchard | AK::Lavender) { 6.0 } else { 1.0 },
            Ride::Scooter => if !town { 0.04 } else if matches!(k, AK::Lantern | AK::Old | AK::Campus) { 3.0 } else { 0.6 },
            Ride::IceCream => if matches!(k, AK::Suburb | AK::Campus | AK::Beach) { 4.0 } else if town { 0.4 } else { 0.1 },
            Ride::Ambulance => if town { 1.0 } else { 0.05 },
            Ride::Camper => if town { 0.06 } else { 2.0 },
        }
    }
}

// ---------- the road map ----------

/// The four ways out of a crossing: right, down, left, up.
const WAYS: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

/// The road that leaves crossing (i, j) in direction d. Rails don't count.
fn leg(i: i32, j: i32, d: u8) -> Road {
    let r = match d {
        0 => areas::road(0, i, j),
        1 => areas::road(1, i, j),
        2 => areas::road(0, i - 1, j),
        _ => areas::road(1, i, j - 1),
    };
    if r == Road::Rail { Road::None } else { r }
}
fn key(i: i32, j: i32, d: u8) -> usize {
    ((j * (N + 1) + i) * 4) as usize + d as usize
}
struct Leg {
    road: Road,
    kind: AK,
    /// how busy it is; 0 keeps traffic out
    busy: f32,
}
/// Every piece of road in both directions, with how busy it is. City streets that lead nowhere get no traffic.
fn legs() -> &'static Vec<Leg> {
    static T: OnceLock<Vec<Leg>> = OnceLock::new();
    T.get_or_init(|| {
        let mut out = vec![];
        for j in 0..=N {
            for i in 0..=N {
                for d in 0..4u8 {
                    let road = leg(i, j, d);
                    // the two blocks beside it: a city one says more about the street
                    let (a, b) = match d {
                        0 => ((i, j), (i, j - 1)),
                        1 => ((i, j), (i - 1, j)),
                        2 => ((i - 1, j), (i - 1, j - 1)),
                        _ => ((i, j - 1), (i - 1, j - 1)),
                    };
                    let at = if areas::is_city(a.0, a.1) { a } else if areas::is_city(b.0, b.1) { b } else { a };
                    let kind = areas::area(at.0, at.1).kind;
                    let busy = match road {
                        Road::None | Road::Rail => 0.0,
                        Road::Dirt => 0.14,
                        Road::Country => 0.34,
                        Road::Street => match kind {
                            AK::Core => 1.7,
                            AK::Neon => 1.5,
                            AK::Lantern => 1.2,
                            AK::Brick | AK::Docks | AK::Campus => 1.0,
                            AK::Iron => 0.9,
                            AK::Old => 0.7,
                            AK::Suburb => 0.6,
                            _ => 0.5,
                        },
                    };
                    out.push(Leg { road, kind, busy });
                }
            }
        }
        // close city dead ends, again and again until none are left
        loop {
            let shut: Vec<usize> = (0..out.len())
                .filter(|&e| {
                    let (d, i, j) = ((e % 4) as u8, (e / 4) as i32 % (N + 1), (e / 4) as i32 / (N + 1));
                    let (x, y) = (i + WAYS[d as usize].0, j + WAYS[d as usize].1);
                    out[e].busy > 0.0 && out[e].road == Road::Street && !(0..4u8).any(|q| q != (d + 2) % 4 && out[key(x, y, q)].busy > 0.0)
                })
                .collect();
            if shut.is_empty() {
                break;
            }
            for e in shut {
                out[e].busy = 0.0;
                // and nobody comes out of it either
                let (d, i, j) = ((e % 4) as u8, (e / 4) as i32 % (N + 1), (e / 4) as i32 / (N + 1));
                out[key(i + WAYS[d as usize].0, j + WAYS[d as usize].1, (d + 2) % 4)].busy = 0.0;
            }
        }
        out
    })
}

/// A spot `s` units down the right-hand lane that leaves crossing (i, j) in direction d, and the heading there.
fn lane(i: i32, j: i32, d: u8, s: f32) -> (f32, f32, f32) {
    let (wx, wy) = WAYS[d as usize];
    let (axis, line, from, sg) = if wx != 0 { (0u8, j, i, wx as f32) } else { (1, i, j, wy as f32) };
    let along = from as f32 * ROAD + sg * s;
    // just inside this piece of road, so its own bend counts at both ends
    let (o, slope) = areas::bend(axis, line, along - sg * if s >= ROAD { 0.01 } else { 0.0 } - if s <= 0.0 && sg < 0.0 { 0.01 } else { 0.0 });
    let mid = line as f32 * ROAD + o;
    let (cx, cy, hx, hy) = if axis == 0 { (along, mid, sg, sg * slope) } else { (mid, along, sg * slope, sg) };
    let l = hx.hypot(hy);
    let (hx, hy) = (hx / l, hy / l);
    (cx - hy * LANE, cy + hx * LANE, hy.atan2(hx))
}
/// A spot `u` (0 to 1) of the way through crossing (i, j), coming in along direction a and leaving along b.
fn bow(i: i32, j: i32, a: u8, b: u8, u: f32) -> (f32, f32, f32) {
    let (fx, fy) = (i - WAYS[a as usize].0, j - WAYS[a as usize].1);
    let (p, q) = (lane(fx, fy, a, ROAD - REACH), lane(i, j, b, REACH));
    let far = (p.0 - q.0).hypot(p.1 - q.1);
    let k = if (a + 2) % 4 == b { 24.0 } else if a == b { far / 3.0 } else { far * 0.39 };
    let (p1, q1) = ((p.0 + p.2.cos() * k, p.1 + p.2.sin() * k), (q.0 - q.2.cos() * k, q.1 - q.2.sin() * k));
    let v = 1.0 - u;
    let (c0, c1, c2, c3) = (v * v * v, 3.0 * v * v * u, 3.0 * v * u * u, u * u * u);
    let (d0, d1, d2) = (v * v, 2.0 * v * u, u * u);
    let (dx, dy) = (d0 * (p1.0 - p.0) + d1 * (q1.0 - p1.0) + d2 * (q.0 - q1.0), d0 * (p1.1 - p.1) + d1 * (q1.1 - p1.1) + d2 * (q.1 - q1.1));
    (c0 * p.0 + c1 * p1.0 + c2 * q1.0 + c3 * q.0, c0 * p.1 + c1 * p1.1 + c2 * q1.1 + c3 * q.1, dy.atan2(dx))
}
/// Length of the way through a crossing.
fn bow_len(i: i32, j: i32, a: u8, b: u8) -> f32 {
    let mut l = 0.0;
    let mut p = bow(i, j, a, b, 0.0);
    for k in 1..=8 {
        let q = bow(i, j, a, b, k as f32 / 8.0);
        l += (p.0 - q.0).hypot(p.1 - q.1);
        p = q;
    }
    l.max(1.0)
}
/// Do two ways through a crossing get in each other's way?
fn cross(a: (u8, u8), b: (u8, u8)) -> bool {
    static T: OnceLock<Vec<bool>> = OnceLock::new();
    let t = T.get_or_init(|| {
        // any straight four-way crossing will do as the pattern: downtown streets have no bends
        let (i, j) = (16, 16);
        let line = |a: u8, b: u8| -> Vec<(f32, f32)> { (0..=14).map(|k| bow(i, j, a, b, k as f32 / 14.0)).map(|p| (p.0, p.1)).collect() };
        let all: Vec<Vec<(f32, f32)>> = (0..16).map(|k| line(k / 4, k % 4)).collect();
        (0..256).map(|k| all[k / 16].iter().any(|p| all[k % 16].iter().any(|q| (p.0 - q.0).hypot(p.1 - q.1) < 13.2))).collect()
    });
    a.0 != b.0 && t[(a.0 as usize * 4 + a.1 as usize) * 16 + b.0 as usize * 4 + b.1 as usize]
}
/// Are there traffic lights here? Only where at least three city streets meet.
fn has_lights(i: i32, j: i32) -> bool {
    (0..4u8).filter(|&d| leg(i, j, d) == Road::Street).count() >= 3
}
/// Height of the wheels on a country road (the road itself lies at about 1.5).
const DECK: f32 = 1.7;
/// Height of the ground under wheels: city streets, country roads, or open land.
pub fn ride(x: f32, y: f32) -> f32 {
    let (i, j) = ((x / ROAD).round() as i32, (y / ROAD).round() as i32);
    let (bx, by) = areas::block_at(x, y);
    let (dx, dy) = ((x - i as f32 * ROAD).abs(), (y - j as f32 * ROAD).abs());
    if (dx < 22.0 && dy < 22.0 && (0..4u8).any(|d| leg(i, j, d) == Road::Street)) || (dy < 22.0 && areas::road(0, bx, j) == Road::Street) || (dx < 22.0 && areas::road(1, i, by) == Road::Street) {
        0.2
    } else if areas::road_dist(x, y) < 24.0 {
        DECK
    } else {
        1.6 + areas::hill(x, y).max(0.0)
    }
}

// ---------- the cars ----------

pub struct Auto {
    pub x: f32,
    pub y: f32,
    pub kind: Ride,
    pub col: Color,
    pub show: f32,
    /// height of the road under it
    pub h: f32,
    ang: f32,
    v: f32,
    top: f32,
    wait: f32,
    /// on its way out, to turn up again somewhere else
    leave: bool,
    /// the piece of road it is on: from crossing (i, j) in direction d, s units along
    i: i32,
    j: i32,
    d: u8,
    s: f32,
    /// which way it goes at the next crossing
    next: u8,
    /// how far through that crossing it is, 0 to 1, and how long the way is
    turn: Option<(f32, f32)>,
    /// the crossing it may use: i, j, coming in along, leaving along
    held: Option<(i32, i32, u8, u8)>,
    /// standing at a stop for this much longer
    dwell: f32,
    called: bool,
    seed: i32,
    roll: i32,
}
impl Auto {
    pub fn ang(&self) -> f32 {
        self.ang
    }
    pub fn speed(&self) -> f32 {
        self.v
    }
    /// On a dirt track, throwing up dust?
    fn dusty(&self) -> bool {
        legs()[key(self.i, self.j, self.d)].road == Road::Dirt
    }
    pub fn rect(&self, pad: f32) -> Rect {
        let (l, w) = self.kind.size();
        let (c, s) = (self.ang.cos().abs(), self.ang.sin().abs());
        let (hx, hy) = (c * l + s * w + pad, s * l + c * w + pad);
        Rect::new(self.x - hx, self.y - hy, hx * 2.0, hy * 2.0)
    }
    /// Do two cars really touch? Checks the turned boxes, each shrunk by `slack`.
    pub fn touches(&self, o: &Auto, slack: f32) -> bool {
        let (dx, dy) = (o.x - self.x, o.y - self.y);
        [self.ang, self.ang + 1.5708, o.ang, o.ang + 1.5708].iter().all(|a| {
            let (c, s) = (a.cos(), a.sin());
            let half = |u: &Auto| {
                let (l, w) = u.kind.size();
                let r = u.ang - a;
                r.cos().abs() * (l - slack) + r.sin().abs() * (w - slack)
            };
            (dx * c + dy * s).abs() < half(self) + half(o)
        })
    }
    /// The same for a person at a point.
    pub fn over(&self, p: (f32, f32)) -> bool {
        let (dx, dy) = (p.0 - self.x, p.1 - self.y);
        let (c, s) = (self.ang.cos(), self.ang.sin());
        let (l, w) = self.kind.size();
        (dx * c + dy * s).abs() < l && (dy * c - dx * s).abs() < w
    }
    fn rnd(&mut self) -> f32 {
        self.roll += 1;
        hsh(self.seed, self.roll, 811)
    }
    fn head(&self) -> (i32, i32) {
        (self.i + WAYS[self.d as usize].0, self.j + WAYS[self.d as usize].1)
    }
    /// Pick the way to go at the next crossing.
    fn plan(&mut self) {
        let (x, y) = self.head();
        let r = self.rnd();
        let odds: Vec<f32> = (0..4u8)
            .map(|q| {
                let l = &legs()[key(x, y, q)];
                if q == (self.d + 2) % 4 || l.busy <= 0.0 {
                    return 0.0;
                }
                (l.busy * self.kind.likes(l.road, l.kind)).max(0.0005) * if q == self.d { 2.2 } else { 1.0 }
            })
            .collect();
        let mut r = r * odds.iter().sum::<f32>();
        // nowhere to go but back
        self.next = (self.d + 2) % 4;
        for (q, o) in odds.iter().enumerate() {
            if *o > 0.0 {
                self.next = q as u8;
                r -= o;
                if r < 0.0 {
                    break;
                }
            }
        }
    }
    fn settle(&mut self) {
        let p = match self.turn {
            Some((u, _)) => {
                let (x, y) = self.head();
                bow(x, y, self.d, self.next, u)
            }
            None => lane(self.i, self.j, self.d, self.s),
        };
        (self.x, self.y, self.ang) = p;
    }
    /// Start afresh on a road it likes. `pile` holds the cars on each piece of road.
    fn place(&mut self, pile: &HashMap<usize, Vec<Mark>>, clear: impl Fn(f32, f32) -> bool) -> bool {
        let all = legs();
        let total: f32 = all.iter().map(|l| l.busy * self.kind.likes(l.road, l.kind)).sum();
        for _ in 0..12 {
            let mut r = self.rnd() * total;
            let e = all.iter().position(|l| {
                r -= l.busy * self.kind.likes(l.road, l.kind);
                l.busy > 0.0 && r < 0.0
            });
            let Some(e) = e else { continue };
            let s = 50.0 + self.rnd() * (ROAD - 150.0);
            let half = self.kind.size().0;
            let (i, j, d) = ((e / 4) as i32 % (N + 1), (e / 4) as i32 / (N + 1), (e % 4) as u8);
            let p = lane(i, j, d, s);
            if pile.get(&e).is_some_and(|v| v.iter().any(|m| (m.s - s).abs() < half + m.half + 26.0)) || !clear(p.0, p.1) {
                continue;
            }
            (self.i, self.j, self.d, self.s) = (i, j, d, s);
            (self.turn, self.held, self.dwell, self.called) = (None, None, 0.0, false);
            self.plan();
            self.settle();
            self.h = ride(self.x, self.y);
            return true;
        }
        false
    }
}
/// Where a car is on its piece of road.
#[derive(Clone, Copy)]
struct Mark {
    n: usize,
    s: f32,
    half: f32,
    v: f32,
}

/// Lights at the crossing (i, j): 0 up and down may go, 1 nobody, 2 left and right may go, 3 nobody.
pub fn signal(i: i32, j: i32, t: f32) -> u8 {
    let p = (t / 16.0 + hsh(i, j - 1, 9001)).fract();
    if p < 0.4 { 0 } else if p < 0.5 { 1 } else if p < 0.9 { 2 } else { 3 }
}

pub fn fleet() -> Vec<Auto> {
    let mut out: Vec<Auto> = vec![];
    let mut pile: HashMap<usize, Vec<Mark>> = HashMap::new();
    for (kind, many) in FLEET {
        for k in 0..many {
            let n = out.len();
            let col = match kind {
                Ride::Taxi => c(0xf2c21e),
                Ride::Limo => c(if k % 3 == 0 { 0xe8e8ec } else { 0x16181c }),
                Ride::Bus => c([0xd03a34, 0x2f6fc0, 0x3a9a5a][k % 3]),
                Ride::Post => c([0x7a4a24, 0xe8e4da, 0x2c5cb0][k % 3]),
                Ride::Tractor => c([0x3a9a3a, 0xd03a2c, 0x3a6ac0][k % 3]),
                Ride::IceCream => c(0xf6eef0),
                Ride::Ambulance => c(0xf0f2f4),
                Ride::Camper => c([0xe8e0d0, 0xd8e4e8, 0xf0d8b0][k % 3]),
                _ => c(PAINT[(hsh(n as i32, 5, 3) * 9.99) as usize]),
            };
            let top = (72.0 + hsh(n as i32, 6, 1) * 50.0) * kind.pace();
            let mut a = Auto { x: 0.0, y: 0.0, kind, col, show: 1.0, h: 0.2, ang: 0.0, v: top * 0.6, top, wait: 0.0, leave: false, i: 0, j: 0, d: 0, s: 0.0, next: 0, turn: None, held: None, dwell: 0.0, called: false, seed: n as i32, roll: 0 };
            if a.place(&pile, |_, _| true) {
                pile.entry(key(a.i, a.j, a.d)).or_default().push(Mark { n, s: a.s, half: kind.size().0, v: a.v });
                out.push(a);
            }
        }
    }
    out
}

/// Move every car on by dt. `feet` are people, `walls` buildings that may have been put on a road.
pub fn drive(cars: &mut [Auto], dt: f32, t: f32, feet: &[(f32, f32)], walls: &[Rect], train: (f32, f32)) -> Option<(f32, f32)> {
    let mut horn = None;
    // who is on which piece of road, and who is using which crossing
    let mut pile: HashMap<usize, Vec<Mark>> = HashMap::new();
    // (car, in, out, how far through in units, half length)
    let mut held: HashMap<(i32, i32), Vec<(usize, u8, u8, f32, f32)>> = HashMap::new();
    for (n, a) in cars.iter().enumerate().filter(|(_, a)| a.show > 0.0) {
        let half = a.kind.size().0;
        if a.turn.is_none() {
            pile.entry(key(a.i, a.j, a.d)).or_default().push(Mark { n, s: a.s, half, v: a.v });
        }
        if let Some((x, y, from, to)) = a.held {
            let gone = match a.turn {
                Some((u, l)) => u * l,
                None if a.d == to && (a.i, a.j) == (x, y) => 900.0,
                None => a.s - (ROAD - REACH),
            };
            held.entry((x, y)).or_default().push((n, from, to, gone, half));
        }
    }
    let grid = |x: f32, y: f32| ((x / ROAD).floor() as i32, (y / ROAD).floor() as i32);
    let mut folk: HashMap<(i32, i32), Vec<(f32, f32)>> = HashMap::new();
    for &(x, y) in feet {
        folk.entry(grid(x, y)).or_default().push((x, y));
    }
    for (n, a) in cars.iter_mut().enumerate() {
        let (half, wide) = a.kind.size();
        let (dx, dy) = (a.ang.cos(), a.ang.sin());
        // distance ahead of a box, measured from the front bumper
        let ahead = |r: &Rect, side: f32| -> Option<f32> {
            let (mx, my) = (r.x + r.w / 2.0 - a.x, r.y + r.h / 2.0 - a.y);
            let (f, s) = (mx * dx + my * dy, (mx * dy - my * dx).abs());
            let (hf, hs) = ((r.w * dx.abs() + r.h * dy.abs()) / 2.0, (r.w * dy.abs() + r.h * dx.abs()) / 2.0);
            (f > 0.0 && s < hs + wide + side).then_some(f - hf - half)
        };
        let mut gap = 999.0f32;
        let mut blocked = false;
        let (gx, gy) = grid(a.x, a.y);
        for (kx, ky) in (-1..=1).flat_map(|u| (-1..=1).map(move |v| (gx + u, gy + v))) {
            for &(x, y) in folk.get(&(kx, ky)).into_iter().flatten() {
                if (x - a.x).abs() < 130.0 && (y - a.y).abs() < 130.0 {
                    if let Some(g) = ahead(&Rect::new(x - 9.0, y - 9.0, 18.0, 18.0), 1.0) {
                        if g > -half * 2.0 {
                            gap = gap.min(g - 4.0);
                            blocked |= g < 20.0;
                        }
                    }
                }
            }
        }
        let mut shut = false;
        for r in walls {
            if (r.x - a.x).abs() < 320.0 && (r.y - a.y).abs() < 320.0 {
                if let Some(g) = ahead(r, 0.0) {
                    if g < 160.0 {
                        gap = gap.min(g - 4.0);
                        shut |= g < 30.0;
                    }
                }
            }
        }
        let (hx, hy) = a.head();
        let back = a.next == (a.d + 2) % 4;
        // the end of the map: drive off it
        let edge = hx == 0 || hy == 0 || hx == N || hy == N;
        // the way left until this car is through the next crossing
        let rem = match a.turn {
            Some((u, l)) => (1.0 - u) * l,
            None if a.held.is_some_and(|h| (h.0, h.1) == (hx, hy)) => (ROAD - REACH - a.s).max(0.0) + bow_len(hx, hy, a.d, a.next),
            None => f32::MAX,
        };
        // whoever drives in front on the same road
        if a.turn.is_none() {
            for m in pile.get(&key(a.i, a.j, a.d)).into_iter().flatten() {
                if m.n != n && (m.s > a.s || (m.s == a.s && m.n > n)) {
                    gap = gap.min(m.s - a.s - m.half - half - 7.0);
                }
            }
        }
        if rem < 300.0 {
            for m in pile.get(&key(hx, hy, a.next)).into_iter().flatten() {
                if m.n != n {
                    gap = gap.min(rem + m.s - REACH - m.half - half - 7.0);
                }
            }
            // and whoever went into the crossing just before, on the same way in
            let mine = match a.turn {
                Some((u, l)) => u * l,
                None => a.s - (ROAD - REACH),
            };
            for &(k, from, to, gone, h) in held.get(&(hx, hy)).into_iter().flatten() {
                if k != n && from == a.d && gone > mine && gone < 800.0 && (to == a.next || gone < 34.0) {
                    gap = gap.min(gone - mine - h - half - 7.0);
                }
            }
        }
        // the next crossing: stop at the line unless it's our turn
        let line = ROAD - a.s - 30.0 - half;
        let mut slow = f32::MAX;
        if a.turn.is_none() && !a.leave {
            let bend = if back { 15.0 } else if a.next == a.d { 400.0 } else if a.next == (a.d + 1) % 4 { 34.0 } else { 44.0 };
            slow = (bend * bend + 2.0 * 110.0 * (ROAD - REACH - a.s).max(0.0)).sqrt();
            if back && edge {
                if a.s > ROAD - 90.0 {
                    a.leave = true;
                }
            } else if a.held.is_none_or(|h| (h.0, h.1) != (hx, hy)) && line < 90.0 {
                let light = !has_lights(hx, hy) || signal(hx, hy, t) == if a.d % 2 == 0 { 2 } else { 0 };
                let rail = hy as f32 * ROAD == RAIL_Y;
                let cx = hx as f32 * ROAD;
                let train_ok = !rail || cx < train.0 - 120.0 || cx > train.1 + 420.0;
                let users = held.entry((hx, hy)).or_default();
                let mine = (a.d, a.next);
                let free = !users.iter().any(|u| u.0 != n && cross(mine, (u.1, u.2)));
                // don't stop on the crossing: there must be room on the other side
                let room = !pile.get(&key(hx, hy, a.next)).into_iter().flatten().any(|m| m.n != n && m.v < 18.0 && m.s - m.half < REACH + half * 2.0 + 10.0);
                if light && train_ok && free && room && line > -8.0 && a.held.is_none() {
                    if line < a.v * a.v / 520.0 + 16.0 {
                        a.held = Some((hx, hy, a.d, a.next));
                        users.push((n, a.d, a.next, a.s - (ROAD - REACH), half));
                    }
                } else {
                    gap = gap.min(line);
                }
            }
        } else if a.turn.is_some() {
            slow = if back { 15.0 } else if a.next == a.d { 400.0 } else if a.next == (a.d + 1) % 4 { 36.0 } else { 46.0 };
        }
        // buses call at stops, the ice cream van where children live
        let at = 236.0;
        let here = &legs()[key(a.i, a.j, a.d)];
        let stop = here.road == Road::Street && match a.kind {
            Ride::Bus => hsh(key(a.i, a.j, a.d) as i32, 3, 812) < 0.45,
            Ride::IceCream => matches!(here.kind, AK::Suburb | AK::Campus) && hsh(key(a.i, a.j, a.d) as i32, 4, 812) < 0.5,
            _ => false,
        };
        if stop && !a.called && a.turn.is_none() && a.s < at + 4.0 {
            gap = gap.min(at + 2.0 - a.s);
            if a.s > at - 6.0 && a.v < 8.0 {
                a.called = true;
                a.dwell = if a.kind == Ride::Bus { 3.5 } else { 9.0 };
            }
        }
        a.dwell = (a.dwell - dt).max(0.0);
        let rough = match here.road { Road::Dirt => 0.6, Road::Country => 1.15, _ => 1.0 };
        let want = if gap < 2.0 || a.dwell > 0.0 { 0.0 } else { (a.top * rough).min(slow).min((gap * 2.0 * 150.0).sqrt() * 0.8) };
        a.v = if want < a.v { (a.v - 420.0 * dt).max(want) } else { (a.v + 80.0 * dt).min(want) };
        let mut step = a.v * dt;
        if a.turn.is_none() {
            if a.s + step >= ROAD - REACH && !a.leave && !(back && edge) {
                if a.held.is_some_and(|h| (h.0, h.1) == (hx, hy)) {
                    step -= ROAD - REACH - a.s;
                    a.turn = Some((0.0, bow_len(hx, hy, a.d, a.next)));
                } else {
                    // it never got leave to go: wait right here
                    step = 0.0;
                    a.v = 0.0;
                }
            } else {
                a.s = (a.s + step).min(ROAD - REACH);
            }
        }
        if let Some((u, l)) = a.turn {
            let u = u + step.max(0.0) / l;
            if u >= 1.0 {
                (a.i, a.j, a.d, a.s) = (hx, hy, a.next, REACH + (u - 1.0) * l);
                (a.turn, a.called) = (None, false);
                a.plan();
            } else {
                a.turn = Some((u, l));
            }
        } else if a.held.is_some_and(|h| (h.0, h.1) == (a.i, a.j)) && a.s > REACH + half + 4.0 {
            a.held = None;
        }
        a.settle();
        a.h += (ride(a.x, a.y) - a.h) * (dt * 9.0).min(1.0);
        let was = a.wait;
        a.wait = if a.v < 4.0 && a.dwell <= 0.0 { a.wait + dt } else { 0.0 };
        // someone is standing in the road
        if blocked && was < 2.2 && a.wait >= 2.2 {
            horn = Some((a.x, a.y));
        }
        if a.wait > 45.0 || (shut && a.v < 12.0) {
            a.leave = true;
        }
        if a.leave {
            a.show = (a.show - dt * 2.0).max(0.0);
            if a.show <= 0.0 {
                // turn up again on some other road with room
                let clear = |x: f32, y: f32| {
                    let me = Rect::new(x - 46.0, y - 46.0, 92.0, 92.0);
                    !walls.iter().any(|r| r.overlaps(&me)) && !feet.iter().any(|p| me.contains(vec2(p.0, p.1)))
                };
                if a.place(&pile, clear) {
                    pile.entry(key(a.i, a.j, a.d)).or_default().push(Mark { n, s: a.s, half, v: 0.0 });
                    (a.leave, a.wait, a.v) = (false, 0.0, 0.0);
                }
            }
        } else {
            a.show = (a.show + dt * 2.0).min(1.0);
        }
    }
    horn
}

// ---------- how they look ----------

/// Four wheels at the given distances from the middle.
fn wheels(m: &mut M, t: &T, xs: &[f32], y: f32, r: f32) {
    for &x in xs {
        for s in [-1.0, 1.0] {
            m.b(t, x, s * y, 0.0, r, 2.8, r, c(0x15171b));
        }
    }
}
/// Front and back lamps.
fn lamps(m: &mut M, t: &T, front: f32, back: f32, y: f32, h: f32) {
    for s in [-1.0, 1.0] {
        m.e(t, front, s * y, h, 0.8, 3.0, 2.2, c(0xfff3c0));
        m.e(t, back, s * y, h, 0.8, 3.0, 2.0, c(0xe03030));
    }
}
/// One vehicle standing at `t`, nose along x. `lod` 0 draws just the shape.
pub fn vehicle(m: &mut M, t: &T, k: Ride, col: Color, time: f32, lod: u8) {
    let glass = c(0x243240);
    if lod == 0 {
        let (l, w) = k.size();
        let (l, w) = (l / CAR * 1.94, w / CAR * 1.94);
        match k {
            Ride::Scooter => {
                m.b(t, 0.0, 0.0, 2.0, 14.0, 4.0, 5.0, col);
                m.b(t, -1.0, 0.0, 7.0, 5.0, 8.0, 12.0, c(0x3a4a6a));
            }
            Ride::Bus | Ride::Truck | Ride::Van | Ride::Post | Ride::IceCream | Ride::Ambulance | Ride::Camper => {
                let h = if matches!(k, Ride::Bus | Ride::Truck) { 21.0 } else { 16.0 };
                m.b(t, -l * 0.08, 0.0, 3.0, l * 0.84, w, h, col);
                m.b(t, l * 0.42, 0.0, 3.0, l * 0.16, w * 0.96, h * 0.7, if k == Ride::Truck { c(0x2c5a9a) } else { glass });
            }
            Ride::Pickup | Ride::Tractor => {
                m.b(t, 0.0, 0.0, 2.6, l, w * 0.9, 6.0, col);
                m.b(t, 2.0, 0.0, 8.0, l * 0.34, w * 0.84, 6.4, glass);
            }
            _ => {
                m.b(t, 0.0, 0.0, 2.0, l, w, 6.0, col);
                m.b(t, -2.0, 0.0, 8.0, l * 0.52, w * 0.85, 5.6, glass);
            }
        }
        return;
    }
    let dark = darken(col, 0.25);
    match k {
        Ride::Car => car_t(m, t, col),
        Ride::Taxi => {
            car_t(m, t, col);
            m.b(t, -2.0, 0.0, 14.4, 4.0, 9.0, 0.6, c(0x15171b));
            m.e(t, -2.0, 0.0, 15.0, 3.4, 8.0, 2.8, c(0xfff0a0));
            for s in [-1.0, 1.0] {
                for q in 0..5 {
                    m.b(t, -10.0 + q as f32 * 5.0, s * 7.5, 5.0, 2.5, 0.6, 1.8, c(0x15171b));
                }
            }
        }
        Ride::Sport => {
            wheels(m, t, &[-10.0, 10.0], 7.2, 5.9);
            m.b(t, 0.0, 0.0, 2.0, 34.0, 15.0, 4.2, col);
            m.b(t, 9.0, 0.0, 6.2, 14.0, 13.6, 1.2, lighten(col, 0.06));
            m.b(t, -3.0, 0.0, 6.2, 13.0, 12.0, 4.2, glass);
            m.b(t, -4.0, 0.0, 10.4, 9.0, 11.0, 0.9, col);
            m.b(t, 2.0, 0.0, 7.5, 28.6, 2.6, 0.3, c(0xf4f4f4));
            m.b(t, -15.5, 0.0, 9.0, 3.4, 15.0, 1.2, dark);
            for s in [-5.0, 5.0] {
                m.b(t, -15.5, s, 6.0, 1.6, 1.2, 3.2, dark);
            }
            lamps(m, t, 17.1, -17.1, 5.4, 3.6);
        }
        Ride::Limo => {
            wheels(m, t, &[-16.0, 16.0], 7.4, 6.0);
            m.b(t, 0.0, 0.0, 2.6, 47.0, 15.0, 5.4, col);
            m.b(t, -3.0, 0.0, 8.0, 32.0, 12.8, 5.2, glass);
            m.b(t, -3.0, 0.0, 13.2, 30.0, 12.0, 1.2, col);
            for q in [-10.0, 4.0] {
                m.b(t, q, 0.0, 8.0, 1.6, 13.2, 5.2, col);
            }
            m.b(t, 0.0, 0.0, 4.6, 47.4, 15.3, 0.8, c(0xc8ccd2));
            lamps(m, t, 23.7, -23.7, 5.2, 4.8);
            for s in [-1.0, 1.0] {
                m.b(t, 20.0, s * 6.5, 8.0, 0.6, 0.6, 4.0, c(0xb8c0c8));
                m.b(t, 18.6, s * 6.5, 10.2, 3.0, 0.5, 2.0, c(0xd03a34));
            }
        }
        Ride::Van | Ride::Post | Ride::IceCream | Ride::Ambulance => {
            wheels(m, t, &[-11.0, 11.0], 7.4, 6.4);
            m.b(t, -4.0, 0.0, 3.0, 28.0, 15.6, 15.0, col);
            m.b(t, 13.5, 0.0, 3.0, 8.0, 15.0, 6.6, col);
            m.b(t, 11.6, 0.0, 9.6, 5.6, 14.0, 6.6, glass);
            m.b(t, -4.0, 0.0, 18.0, 27.0, 14.8, 0.8, lighten(col, 0.1));
            lamps(m, t, 17.7, -18.2, 5.6, 5.0);
            match k {
                Ride::Post => {
                    m.b(t, -5.0, 0.0, 9.0, 20.0, 16.0, 3.0, c(0xf0b030));
                    m.b(t, -12.0, 3.0, 18.8, 6.0, 6.0, 4.0, c(0xb08850));
                }
                Ride::IceCream => {
                    m.b(t, -4.0, 0.0, 5.0, 28.4, 16.0, 2.0, c(0xff8ac0));
                    m.b(t, -5.0, 8.0, 9.0, 14.0, 0.6, 5.6, c(0x2a3a4a));
                    for q in 0..5 {
                        m.b(t, -11.0 + q as f32 * 3.2, 10.2, 15.0, 3.2, 4.6, 0.7, if q % 2 == 0 { c(0xff5a8a) } else { WHITE });
                    }
                    // a great big cone on the roof
                    let q = mv(t, -4.0, 0.0, 18.8);
                    m.cone(&q, 0.0, 0.0, 0.0, 1.2, 4.6, 8.0, c(0xd8a050), Mat::Plain);
                    m.ball(&q, 0.0, 0.0, 9.6, 5.2, c(0xffb0d0), Mat::Plain);
                    m.ball(&q, 0.0, 0.0, 14.2, 3.6, c(0xfff4e0), Mat::Plain);
                    m.ball(&q, 0.0, 0.0, 17.8, 1.4, c(0xe03040), Mat::Plain);
                }
                Ride::Ambulance => {
                    m.b(t, -4.0, 0.0, 8.0, 28.4, 16.0, 2.4, c(0xe04030));
                    m.b(t, -5.0, 0.0, 18.8, 10.0, 3.0, 0.5, c(0xe04030));
                    m.b(t, -5.0, 0.0, 18.8, 3.0, 10.0, 0.5, c(0xe04030));
                    let on = (time * 5.0) as i32 % 2 == 0;
                    m.e(t, 9.0, 3.6, 18.4, 3.4, 5.0, 2.6, if on { c(0xff3030) } else { c(0x601818) });
                    m.e(t, 9.0, -3.6, 18.4, 3.4, 5.0, 2.6, if on { c(0x182860) } else { c(0x3a78ff) });
                }
                _ => {
                    m.b(t, -4.0, 0.0, 19.0, 22.0, 1.2, 1.4, c(0xb0b8c0));
                    m.b(t, -4.0, 3.0, 20.0, 24.0, 1.6, 1.2, c(0xb08850));
                }
            }
        }
        Ride::Truck => {
            wheels(m, t, &[-24.0, -16.0, 18.0], 7.0, 7.0);
            m.b(t, 0.0, 0.0, 4.0, 58.0, 10.0, 2.4, c(0x2a2e34));
            m.b(t, 21.5, 0.0, 4.6, 14.0, 15.6, 14.0, col);
            m.b(t, 25.6, 0.0, 11.0, 6.2, 14.4, 6.0, c(0x9fd0f0));
            m.b(t, 13.0, 6.0, 6.0, 2.0, 2.0, 18.0, c(0xb0b8c0));
            // a container, a tipper of gravel or a load of logs
            match (col.r * 97.0 + col.g * 31.0) as i32 % 3 {
                0 => {
                    let bx = [c(0xc05030), c(0x3a7a9a), c(0x5a8a4a)][(col.b * 9.0) as usize % 3];
                    m.b(t, -9.0, 0.0, 6.4, 40.0, 16.0, 17.0, bx);
                    for q in 0..6 {
                        m.b(t, -26.0 + q as f32 * 6.8, 8.2, 7.4, 1.8, 0.8, 15.0, darken(bx, 0.2));
                    }
                    m.s(t, -9.0, 0.0, 23.4, 40.6, 16.6, 1.0, lighten(bx, 0.1));
                }
                1 => {
                    m.b(t, -9.0, 0.0, 6.4, 38.0, 16.0, 9.0, c(0xd89a30));
                    m.b(t, -9.0, 0.0, 15.4, 34.0, 12.0, 3.0, c(0x8a8078));
                    m.b(t, -12.0, 0.0, 18.4, 20.0, 7.0, 2.0, c(0x9a9088));
                }
                _ => {
                    for (y, h) in [(-5.0, 9.0), (0.0, 9.0), (5.0, 9.0), (-2.5, 13.4), (2.5, 13.4)] {
                        m.b(t, -9.0, y, h - 2.4, 42.0, 4.4, 4.4, c(0x8a5a34));
                        m.b(t, -30.2, y, h - 1.6, 0.5, 2.8, 2.8, c(0xe0b880));
                    }
                    for x in [-24.0, 6.0] {
                        for s in [-7.8, 7.8] {
                            m.b(t, x, s, 6.0, 1.4, 1.0, 12.0, c(0x2a2e34));
                        }
                    }
                }
            }
            lamps(m, t, 28.8, -29.4, 5.4, 6.0);
        }
        Ride::Bus => {
            wheels(m, t, &[-18.0, 18.0], 7.4, 7.2);
            m.b(t, 0.0, 0.0, 3.0, 58.0, 16.0, 8.0, col);
            m.b(t, 0.0, 0.0, 11.0, 57.4, 15.4, 8.0, if m.night > 0.3 { c(0x6a6040) } else { glass });
            for q in 0..7 {
                m.b(t, -27.0 + q as f32 * 9.0, 0.0, 11.0, 1.6, 16.0, 8.0, col);
            }
            m.b(t, 0.0, 0.0, 19.0, 58.0, 16.0, 2.6, lighten(col, 0.08));
            m.b(t, 0.0, 0.0, 4.6, 58.4, 16.4, 1.2, c(0xf4f0e0));
            m.b(t, -8.0, 0.0, 21.6, 14.0, 9.0, 2.0, c(0xd0d4d8));
            m.e(t, 28.9, 0.0, 17.6, 0.8, 11.0, 3.0, c(0xffc84a));
            lamps(m, t, 29.2, -29.2, 5.6, 5.0);
        }
        Ride::Pickup => {
            wheels(m, t, &[-10.5, 11.0], 7.4, 7.0);
            m.b(t, 0.0, 0.0, 3.6, 35.0, 15.0, 4.6, col);
            m.b(t, 13.0, 0.0, 8.2, 8.6, 14.0, 1.6, lighten(col, 0.05));
            m.b(t, 3.6, 0.0, 8.2, 11.0, 13.6, 5.6, glass);
            m.b(t, 3.2, 0.0, 13.8, 10.0, 13.0, 1.2, col);
            for s in [-1.0, 1.0] {
                m.b(t, -9.6, s * 6.8, 8.2, 15.4, 1.4, 3.6, col);
            }
            m.b(t, -16.9, 0.0, 8.2, 1.4, 14.7, 3.6, dark);
            // hay, crates or nothing
            match (col.g * 50.0) as i32 % 3 {
                0 => {
                    m.b(t, -10.5, -2.4, 8.2, 10.0, 6.0, 5.6, c(0xe0bc50));
                    m.b(t, -9.0, 3.8, 8.2, 8.0, 5.0, 4.6, c(0xd0a840));
                }
                1 => crate_box(m, t, -10.0, 1.0, 8.2, 8.0, c(0xb08850)),
                _ => m.b(t, -10.0, 0.0, 8.2, 12.0, 11.0, 0.8, c(0x2a2e34)),
            }
            lamps(m, t, 17.7, -17.8, 5.4, 5.6);
        }
        Ride::Tractor => {
            for s in [-1.0, 1.0] {
                m.cyl(&roll(&mv(t, -7.0, s * 6.4, 7.0), std::f32::consts::FRAC_PI_2), 0.0, 0.0, -1.8, 7.0, 3.6, c(0x15171b));
                m.b(t, -7.0, s * 8.4, 4.8, 4.4, 0.6, 4.4, c(0xf0c030));
                m.b(t, 9.0, s * 5.4, 0.0, 6.6, 2.6, 6.6, c(0x15171b));
            }
            m.b(t, 6.0, 0.0, 5.0, 15.0, 7.0, 7.4, col);
            m.b(t, 13.7, 0.0, 6.0, 0.6, 5.6, 5.0, c(0x2a2e34));
            m.b(t, -7.0, 0.0, 6.0, 11.0, 10.0, 5.0, col);
            m.b(t, 6.0, 2.0, 12.4, 1.6, 1.6, 7.0, c(0x4a4e54));
            for (x, y) in [(-12.0, -4.4), (-12.0, 4.4), (-2.0, -4.4), (-2.0, 4.4)] {
                m.b(t, x, y, 11.0, 1.0, 1.0, 11.0, c(0x2a2e34));
            }
            m.b(t, -7.0, 0.0, 22.0, 12.6, 11.4, 1.4, col);
            // the farmer
            m.b(t, -7.6, 0.0, 11.0, 4.0, 5.4, 6.0, c(0x3a5a9a));
            m.b(t, -7.4, 0.0, 17.0, 3.4, 3.4, 3.4, c(0xe8bd94));
            m.b(t, -7.2, 0.0, 20.0, 5.4, 5.4, 0.9, c(0xe0c070));
            m.e(t, 14.2, 2.4, 9.0, 0.6, 1.8, 1.8, c(0xfff3c0));
            m.e(t, 14.2, -2.4, 9.0, 0.6, 1.8, 1.8, c(0xfff3c0));
        }
        Ride::Scooter => {
            for x in [-5.4, 5.8] {
                m.b(t, x, 0.0, 0.0, 4.6, 1.6, 4.6, c(0x15171b));
            }
            m.b(t, -3.0, 0.0, 3.0, 8.0, 3.8, 4.2, col);
            m.b(t, 1.4, 0.0, 2.6, 5.0, 3.6, 1.2, col);
            m.b(t, 5.0, 0.0, 3.0, 1.6, 3.6, 8.0, col);
            m.b(t, 4.6, 0.0, 11.0, 1.0, 7.0, 1.3, c(0x2a2e34));
            m.e(t, 6.0, 0.0, 8.4, 0.8, 2.0, 2.0, c(0xfff3c0));
            // the rider, and a box of food behind
            m.b(t, -1.6, 0.0, 7.0, 3.6, 5.2, 6.8, darken(col, 0.4));
            m.b(t, 2.0, 0.0, 10.4, 5.0, 6.0, 1.6, darken(col, 0.4));
            m.b(t, 0.4, 0.0, 5.0, 4.4, 4.6, 2.2, c(0x2b3550));
            m.b(t, -1.2, 0.0, 13.8, 4.4, 4.4, 4.4, c(PAINT[(col.r * 9.0) as usize % 10]));
            m.b(t, -7.4, 0.0, 7.0, 5.0, 5.6, 5.0, c(0xe8453a));
        }
        Ride::Camper => {
            wheels(m, t, &[-12.0, 13.0], 7.6, 6.8);
            m.b(t, -4.0, 0.0, 3.4, 33.0, 16.0, 16.0, col);
            m.b(t, 15.6, 0.0, 3.4, 9.0, 15.2, 6.6, col);
            m.b(t, 14.4, 0.0, 10.0, 5.0, 14.0, 5.4, glass);
            m.b(t, 12.0, 0.0, 15.4, 10.0, 16.0, 5.0, col);
            m.b(t, -4.0, 0.0, 8.0, 33.4, 16.4, 1.6, c(0xd8703a));
            m.b(t, -4.0, 0.0, 6.2, 33.4, 16.4, 1.2, c(0x7a4a2a));
            m.e(t, -8.0, 8.1, 11.0, 9.0, 0.6, 4.4, if m.night > 0.3 { c(0xffd890) } else { c(0x3a5060) });
            m.b(t, -8.0, 0.0, 19.4, 8.0, 7.0, 1.6, c(0xc8ccd0));
            m.b(t, -17.0, 5.0, 19.4, 3.0, 3.0, 12.0 * 0.4, c(0x9aa0a8));
            lamps(m, t, 20.3, -20.6, 5.6, 5.2);
        }
    }
}

/// One car of the traffic: shadow, body, headlight beams after dark, dust behind it on a dirt track.
pub fn draw_auto(m: &mut M, a: &Auto, t: f32, lod: u8) {
    let (l, w) = a.kind.size();
    let (ca, sa) = (a.ang.cos(), a.ang.sin());
    let p = |f: f32, s: f32| (a.x + ca * f - sa * s, a.y + sa * f + ca * s);
    // a soft shadow under it, stretched for the long ones
    for f in if l > 22.0 { &[-0.5, 0.5][..] } else { &[0.0][..] } {
        let q = p(f * l, 0.0);
        m.disc(q.0, q.1, l.min(24.0).max(w + 3.0) * 1.2, a.h + 0.6, Color::new(0.0, 0.0, 0.0, 0.42), true);
    }
    vehicle(m, &scl(&yaw(&at(a.x, a.y, a.h), a.ang), CAR), a.kind, a.col, t + a.seed as f32 * 0.37, lod);
    if m.night > 0.1 && lod > 0 {
        let k = 0.17 * m.night * a.show;
        let (near, far) = (Color::new(1.0, 0.95, 0.7, k), Color::new(1.0, 0.95, 0.7, 0.0));
        let h = a.h + 2.8;
        let q = [p(l, -5.0), p(l, 5.0), p(l + 68.0, 20.0), p(l + 68.0, -20.0)].map(|p| (p.0, p.1, h));
        crate::weather::veil(m, q, [near, near, far, far]);
    }
    if lod > 0 && a.v > 25.0 && a.dusty() {
        for k in 0..5 {
            let f = (t * 1.6 + k as f32 / 5.0).fract();
            let q = p(-l - f * 34.0, (k as f32 * 2.4).sin() * 5.0);
            let s = 4.0 + f * 11.0;
            m.b(&yaw(&at(q.0, q.1, a.h + f * 9.0), k as f32 + t), 0.0, 0.0, 0.0, s, s, s, Color::new(0.72, 0.60, 0.44, 0.30 * (1.0 - f) * a.show));
        }
    }
}

/// A parked car or another thing along the kerb (see `make_decor`).
pub fn draw_decor(m: &mut M, d: &Decor, lod: u8) {
    match d.k {
        0 => {
            m.disc(d.x, d.y, 20.0, 2.2, Color::new(0.0, 0.0, 0.0, 0.4), true);
            vehicle(m, &scl(&roll(&yaw(&at(d.x, d.y, 1.0), d.a), 0.13), CAR), d.ride, d.c, 0.0, lod);
        }
        1 => crate::city::dumpster(m, &yaw(&at(d.x, d.y, 2.0), d.a)),
        3 => {
            // bicycles against a rack
            let q = yaw(&at(d.x, d.y, 2.0), d.a);
            m.b(&q, 0.0, 0.0, 0.0, 22.0, 1.2, 1.2, c(0x8a929c));
            for i in 0..3 {
                let x = -7.0 + i as f32 * 7.0;
                let col = c(PAINT[(d.c.r * 7.0) as usize % 7 + i]);
                for y in [-4.2, 4.2] {
                    m.b(&q, x, y, 0.0, 0.9, 5.2, 5.2, c(0x1c1e22));
                }
                m.b(&q, x, 0.0, 4.4, 1.0, 8.0, 1.2, col);
                m.b(&q, x, -3.4, 5.0, 2.4, 2.6, 2.6, c(0x2a2e34));
                m.b(&q, x, 3.8, 5.0, 5.6, 0.9, 3.0, c(0xb0b8c0));
            }
        }
        4 => {
            // road works: cones and a striped barrier
            let q = yaw(&at(d.x, d.y, 2.0), d.a);
            for x in [-12.0, 12.0] {
                m.b(&q, x, 0.0, 0.0, 4.4, 4.4, 0.8, c(0x2a2e34));
                m.cone(&q, x, 0.0, 0.8, 2.0, 0.5, 6.4, c(0xff7a28), Mat::Plain);
            }
            for i in 0..4 {
                m.b(&q, -6.0 + i as f32 * 4.0, 0.0, 5.0, 4.0, 1.2, 3.4, if i % 2 == 0 { c(0xf4f4f4) } else { c(0xe04030) });
            }
            for x in [-7.0, 7.0] {
                m.b(&q, x, 0.0, 0.0, 1.2, 3.6, 5.0, c(0x6a727c));
            }
        }
        _ => {
            let q = at(d.x, d.y, 2.0);
            m.cyl(&q, 0.0, 0.0, 0.0, 2.6, 8.0, c(0xe04030));
            m.b(&q, 0.0, 0.0, 4.4, 8.0, 2.4, 2.4, c(0xf0c030));
        }
    }
}
/// How a crew member is shown: eased position and heading, and how much their legs are going.
#[derive(Clone, Copy)]
pub struct Pose {
    pub x: f32,
    pub y: f32,
    pub ang: f32,
    pub run: f32,
    /// 0 at ease, 1 in a fight, eased
    pub alert: f32,
    /// how sharply they are turning
    pub turn: f32,
    /// seconds since they last moved or fought
    pub calm: f32,
    /// sideways nudge out of cars
    off: (f32, f32),
    last: (f32, f32),
    seen: f32,
}

impl Pose {
    pub fn still(x: f32, y: f32, ang: f32) -> Pose {
        Pose { x, y, ang, run: 0.0, alert: 0.0, turn: 0.0, calm: 0.0, off: (0.0, 0.0), last: (0.0, 0.0), seen: 0.0 }
    }
}

#[derive(Default)]
pub struct Poses(HashMap<u32, Pose>);

impl Poses {
    pub fn clear(&mut self) {
        self.0.clear();
    }
    pub fn get(&self, id: u32) -> Option<&Pose> {
        self.0.get(&id)
    }
    /// Follow the real unit at (x, y) facing `ang`; `cars` are boxes to keep out of.
    pub fn follow(&mut self, id: u32, x: f32, y: f32, ang: f32, walk: f32, fight: bool, dt: f32, now: f32, cars: &[Rect]) -> Pose {
        let fresh = Pose { x, y, ang, run: 0.0, alert: 0.0, turn: 0.0, calm: 0.0, off: (0.0, 0.0), last: (walk, 0.0), seen: now };
        let p = self.0.entry(id).or_insert(fresh);
        if (p.x - p.off.0 - x).hypot(p.y - p.off.1 - y) > 70.0 || now - p.seen > 0.5 || now < p.seen {
            *p = fresh;
        }
        p.seen = now;
        if dt <= 0.0 {
            return *p;
        }
        let k = |r: f32| 1.0 - (-r * dt).exp();
        let (bx, by) = (p.x - p.off.0, p.y - p.off.1);
        let (bx, by) = (bx + (x - bx) * k(26.0), by + (y - by) * k(26.0));
        // step round a car rather than through it
        let mut want = (0.0, 0.0);
        for r in cars {
            if r.contains(vec2(bx, by)) {
                let (l, rr, u, d) = (bx - r.x, r.x + r.w - bx, by - r.y, r.y + r.h - by);
                let m = l.min(rr).min(u).min(d);
                want = if m == l { (-l, 0.0) } else if m == rr { (rr, 0.0) } else if m == u { (0.0, -u) } else { (0.0, d) };
                break;
            }
        }
        p.off.0 += (want.0 - p.off.0) * k(11.0);
        p.off.1 += (want.1 - p.off.1) * k(11.0);
        (p.x, p.y) = (bx + p.off.0, by + p.off.1);
        let mut d = (ang - p.ang).rem_euclid(std::f32::consts::TAU);
        if d > std::f32::consts::PI {
            d -= std::f32::consts::TAU;
        }
        let d = d * k(13.0);
        p.ang += d;
        p.turn += (d / dt - p.turn) * k(8.0);
        // legs stop when the feet do, instead of freezing in mid stride
        let moving = walk - p.last.0 > 8.0 * dt;
        p.last.0 = walk;
        p.run += (if moving { 1.0 } else { 0.0 } - p.run) * k(10.0);
        // guns come up fast and go down slowly
        p.alert += (if fight { 1.0 } else { 0.0 } - p.alert) * if fight { k(16.0) } else { k(2.5) };
        p.calm = if moving || fight { 0.0 } else { p.calm + dt };
        *p
    }
    pub fn tidy(&mut self, now: f32) {
        self.0.retain(|_, p| (now - p.seen).abs() < 5.0);
    }
}
