//! The people of the map: who they are, where they live, what they want, and the deals they bring.
use crate::areas::{self, AK, AREAS, HAMLETS};
use crate::blocky::*;
use crate::defs::*;
use crate::game::*;
use crate::render::{darken, hsh, lighten, View};
use crate::weather::WK;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::sync::OnceLock;

/// How close your land has to be to someone's block before you can meet them.
pub const REACH: i32 = 2;
/// From this much trust on a client is a loyal one.
pub const LOYAL: f32 = 70.0;
/// Undercover cops make their move after this many deals.
const STING_DEALS: u8 = 2;
/// Roughly how many people live on the map.
const CROWD: usize = 152;

/// Where you stand with someone.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum St {
    #[default]
    Stranger,
    /// talked to or looked into, but not buying from you
    Known,
    Client,
    Loyal,
    /// was a cop, or wants nothing more to do with you
    Burned,
    /// had to move out and lives somewhere else now
    Moved,
    /// left town for good
    Gone,
}
impl St {
    pub fn name(self) -> &'static str {
        match self {
            St::Stranger => "Stranger",
            St::Known => "Known",
            St::Client => "Client",
            St::Loyal => "Loyal client",
            St::Burned => "Burned",
            St::Moved => "New address",
            St::Gone => "Left town",
        }
    }
}

/// How someone looks: colours, what is on their head and what they carry.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub shirt: Color,
    pub pants: Color,
    pub skin: Color,
    pub hair: Color,
    pub shoe: Color,
    pub hat: u8,
    pub prop: u8,
}

/// A place to stand: a side of a block (0 top, 1 right, 2 bottom, 3 left) and how far along it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Spot {
    pub b: (i32, i32),
    pub s: u8,
    pub a: f32,
}
impl Spot {
    fn pos(&self) -> (f32, f32) {
        let (x, y) = (self.b.0 as f32 * ROAD, self.b.1 as f32 * ROAD);
        match self.s {
            0 => (x + self.a, y + LANE),
            1 => (x + ROAD - LANE, y + self.a),
            2 => (x + self.a, y + ROAD - NEAR),
            _ => (x + LANE, y + self.a),
        }
    }
    /// How far round the block, 0 to 4, clockwise from the top left corner.
    fn lap(&self) -> f32 {
        let k = self.a / ROAD;
        self.s as f32 + if self.s < 2 { k } else { 1.0 - k }
    }
}
/// People keep this far from the middle of the street (a bit more on the near side, behind the news stands).
const LANE: f32 = 36.0;
const NEAR: f32 = 43.0;

#[derive(Clone, Debug)]
pub struct Npc {
    pub name: String,
    pub job: &'static str,
    /// index into `AREAS` of where they live
    pub area: u8,
    pub home: (i32, i32),
    pub look: Look,
    pub mood: u8,
    /// index into `WHY`: what they want it for
    pub why: usize,
    pub fav: usize,
    /// you know their favourite
    pub told: bool,
    pub st: St,
    /// 0 to 100
    pub trust: f32,
    /// Undercover. Never show this to the player unless `checked`.
    pub cop: bool,
    /// what gives them away, if they are
    tell: u8,
    /// your people looked into them, so you know what they are
    pub checked: bool,
    /// you have spoken to them
    pub met: bool,
    /// close enough to your land to meet
    pub near: bool,
    /// a client introduced you, so distance does not matter
    pub intro: bool,
    pub starter: bool,
    /// a big name in town for one order
    pub vip: bool,
    pub deals: u32,
    pub spent: f32,
    /// what a loyal client orders every few minutes, and when the next one is due
    pub regular: Option<usize>,
    order_t: f32,
    chat_t: f32,
    ref_t: f32,
    /// no new orders before this time
    rest: f32,
    /// raw position on the sidewalk grid
    raw: (f32, f32),
    /// where they are now
    pub x: f32,
    pub y: f32,
    pub ang: f32,
    /// 0 indoors, 1 out on the street
    pub show: f32,
    pub walk: f32,
    pub moving: bool,
    at: Spot,
    path: Vec<(f32, f32)>,
    door: Spot,
    work: Spot,
    hang: Spot,
    /// stays up all night
    owl: bool,
    speed: f32,
    seed: i32,
    /// little sign over the head: 1 heart, 2 coin, 3 chatting, 4 angry, 5 wave; and seconds left
    pub emote: (u8, f32),
}
impl Npc {
    pub fn first(&self) -> &str {
        self.name.split(' ').next().unwrap_or(&self.name)
    }
    pub fn client(&self) -> bool {
        matches!(self.st, St::Client | St::Loyal)
    }
    /// Still around to be seen and talked to.
    pub fn here(&self) -> bool {
        self.st != St::Gone && !(self.st == St::Burned && self.cop)
    }
    pub fn place(&self) -> &'static str {
        match areas::hamlet(self.home.0, self.home.1) {
            Some(h) => HAMLETS[h].1,
            None => AREAS[self.area as usize].name,
        }
    }
    pub fn reason(&self) -> &'static Why {
        &WHY[self.why % WHY.len()]
    }
}

#[derive(Clone, Default)]
pub struct Folk {
    pub people: Vec<Npc>,
    /// per block (LN x LN): 0 left alone, 1 you own it, 2 you own it and built on it. Nobody lives on a 2 in the city.
    pub taken: Vec<u8>,
    /// which of `AREAS` you have reached
    pub met_areas: Vec<bool>,
    /// who the open talk card is about
    pub talk: Option<u16>,
    /// people who had to move because of you, and clients made so far
    pub displaced: u32,
    pub made: u32,
    pub busts: u32,
    pub moles: u32,
    reach: Vec<bool>,
    news: Vec<usize>,
    tick: f32,
    news_t: f32,
    perk_t: f32,
    rumor_t: f32,
    new_t: f32,
    vip_t: f32,
}

fn ri(n: usize) -> usize {
    if n < 2 { 0 } else { gen_range(0, n as i32) as usize }
}
fn chance(p: f32) -> bool {
    gen_range(0.0, 1.0) < p
}
fn cheb(a: (i32, i32), b: (i32, i32)) -> i32 {
    (a.0 - b.0).abs().max((a.1 - b.1).abs())
}
fn on_map(b: (i32, i32)) -> bool {
    let n = LN as i32;
    (0..n).contains(&b.0) && (0..n).contains(&b.1)
}
fn idx(b: (i32, i32)) -> usize {
    b.1 as usize * LN + b.0 as usize
}
/// Hour of the day, 0 to 24. A game starts a little after noon.
pub fn hour(t: f32) -> f32 {
    ((t + 40.0) / 360.0 * 24.0 + 12.0).rem_euclid(24.0)
}
/// How well people in a sort of area pay, compared to country folk.
pub fn wealth(k: AK) -> f32 {
    match k {
        AK::Core => 1.5,
        AK::Villas => 1.55,
        AK::Neon => 1.35,
        AK::Docks => 1.2,
        AK::Lantern => 1.2,
        AK::Old => 1.15,
        AK::Suburb => 1.15,
        AK::Iron => 1.1,
        AK::Campus => 1.05,
        AK::Brick => 1.05,
        AK::Beach => 1.05,
        _ => 1.0,
    }
}

// ---------- getting around ----------

/// Which sides of blocks people can walk along: [axis][j * (LN + 1) + i], like `areas::road`.
fn walks() -> &'static [Vec<bool>; 2] {
    static T: OnceLock<[Vec<bool>; 2]> = OnceLock::new();
    T.get_or_init(|| {
        let n = LN as i32;
        [0u8, 1].map(|ax| {
            (0..(LN + 1) * (LN + 1))
                .map(|k| {
                    let (i, j) = (k as i32 % (n + 1), k as i32 / (n + 1));
                    let (a, b) = if ax == 0 { ((i, j - 1), (i, j)) } else { ((i - 1, j), (i, j)) };
                    match areas::road(ax, i, j) {
                        areas::Road::Street | areas::Road::Country | areas::Road::Dirt => true,
                        areas::Road::Rail => areas::is_city(a.0, a.1) || areas::is_city(b.0, b.1),
                        areas::Road::None => {
                            let ham = (on_map(a) && areas::hamlet(a.0, a.1).is_some()) || (on_map(b) && areas::hamlet(b.0, b.1).is_some());
                            let mid = |f: f32| if ax == 0 { ((i as f32 + f) * ROAD, j as f32 * ROAD) } else { (i as f32 * ROAD, (j as f32 + f) * ROAD) };
                            ham && (0..=8).all(|q| {
                                let p = mid(q as f32 / 8.0);
                                areas::water(p.0, p.1) < -30.0
                            })
                        }
                    }
                })
                .collect()
        })
    })
}
/// Corner to corner along the streets, fewest blocks first.
fn streets(from: (i32, i32), to: (i32, i32)) -> Option<Vec<(i32, i32)>> {
    let w = LN as i32 + 1;
    let id = |p: (i32, i32)| (p.1 * w + p.0) as usize;
    if from == to {
        return Some(vec![from]);
    }
    let e = walks();
    let mut prev = vec![usize::MAX; (w * w) as usize];
    let mut q = std::collections::VecDeque::from([to]);
    prev[id(to)] = id(to);
    while let Some(p) = q.pop_front() {
        if p == from {
            let mut out = vec![from];
            let mut k = id(from);
            while k != id(to) {
                k = prev[k];
                out.push((k as i32 % w, k as i32 / w));
            }
            return Some(out);
        }
        for (nx, ny, ok) in [
            (p.0 + 1, p.1, p.0 + 1 < w && e[0][id(p)]),
            (p.0 - 1, p.1, p.0 > 0 && e[0][id((p.0 - 1, p.1))]),
            (p.0, p.1 + 1, p.1 + 1 < w && e[1][id(p)]),
            (p.0, p.1 - 1, p.1 > 0 && e[1][id((p.0, p.1 - 1))]),
        ] {
            if ok && prev[id((nx, ny))] == usize::MAX {
                prev[id((nx, ny))] = id(p);
                q.push_back((nx, ny));
            }
        }
    }
    None
}
/// The two corners at the ends of a side of a block.
fn ends(s: &Spot) -> [(i32, i32); 2] {
    let (x, y) = s.b;
    match s.s {
        0 => [(x, y), (x + 1, y)],
        1 => [(x + 1, y), (x + 1, y + 1)],
        2 => [(x, y + 1), (x + 1, y + 1)],
        _ => [(x, y), (x, y + 1)],
    }
}
/// The sidewalk corner of block `b` at street corner `c`.
fn corner(c: (i32, i32), q: (bool, bool)) -> (f32, f32) {
    (c.0 as f32 * ROAD + if q.0 { LANE } else { -LANE }, c.1 as f32 * ROAD + if q.1 { LANE } else { -NEAR })
}
/// Waypoints from one spot to another, last one first. None if there is no way on foot.
fn route(a: &Spot, b: &Spot) -> Option<Vec<(f32, f32)>> {
    let mut out = vec![];
    if a.b == b.b {
        // round the block, whichever way is shorter
        let (mut u, v) = (a.lap(), b.lap());
        let fwd = (v - u).rem_euclid(4.0);
        let cs = [(a.b, (true, true)), ((a.b.0 + 1, a.b.1), (false, true)), ((a.b.0 + 1, a.b.1 + 1), (false, false)), ((a.b.0, a.b.1 + 1), (true, false))];
        let (mut left, dir) = if fwd <= 2.0 { (fwd, 1.0) } else { (4.0 - fwd, -1.0) };
        loop {
            let next = if dir > 0.0 { u.floor() + 1.0 } else { u.ceil() - 1.0 };
            let d = (next - u).abs();
            if d > left || out.len() > 4 {
                break;
            }
            let c = cs[(next.rem_euclid(4.0) as usize) % 4];
            out.push(corner(c.0, c.1));
            left -= d;
            u = next;
        }
    } else {
        let far = |c: &(i32, i32), o: (i32, i32)| (c.0 as f32 - o.0 as f32 - 0.5).abs() + (c.1 as f32 - o.1 as f32 - 0.5).abs();
        let from = *ends(a).iter().min_by(|p, q| far(p, b.b).total_cmp(&far(q, b.b))).unwrap();
        let to = *ends(b).iter().min_by(|p, q| far(p, a.b).total_cmp(&far(q, a.b))).unwrap();
        let way = streets(from, to)?;
        let q1 = (from.0 == a.b.0, from.1 == a.b.1);
        let q2 = (to.0 == b.b.0, to.1 == b.b.1);
        for c in &way {
            out.push(corner(*c, q1));
        }
        out.push(corner(to, (q2.0, q1.1)));
        out.push(corner(to, q2));
    }
    out.push(b.pos());
    out.reverse();
    Some(out)
}
/// From a point on the walking grid to where they really stand: along bends, and onto the bridge over water.
fn settle(x: f32, y: f32) -> (f32, f32) {
    let (gx, gy) = ((x / ROAD).round(), (y / ROAD).round());
    let (dx, dy) = (x - gx * ROAD, y - gy * ROAD);
    let (b, city) = {
        let b = areas::block_at(x, y);
        (b, areas::is_city(b.0, b.1))
    };
    let (mut ox, mut oy) = (0.0, 0.0);
    if !city {
        if dy.abs() < 60.0 {
            oy += areas::bend(0, gy as i32, x).0;
        }
        if dx.abs() < 60.0 {
            ox += areas::bend(1, gx as i32, y).0;
        }
    }
    if !city || areas::river_block(b.0, b.1) {
        let k = ((areas::water(x + ox, y + oy) + 34.0) / 22.0).clamp(0.0, 1.0);
        if k > 0.0 {
            // closer to the road, where the bridge is
            if dy.abs() < 60.0 && dx.abs() > 60.0 {
                oy -= (dy.abs() - 26.0).max(0.0) * dy.signum() * k;
            } else if dx.abs() < 60.0 && dy.abs() > 60.0 {
                ox -= (dx.abs() - 26.0).max(0.0) * dx.signum() * k;
            }
        }
    }
    (x + ox, y + oy)
}
fn dry(s: &Spot) -> bool {
    let p = s.pos();
    areas::water(p.0, p.1) < -12.0 && areas::hill(p.0, p.1) < 12.0
}
/// Somewhere to stand on this block. `slot` 0..1 picks a gathering place, so people meet each other.
fn spot_on(b: (i32, i32), slot: Option<f32>) -> Spot {
    for k in 0..14 {
        let s = match slot {
            Some(r) => {
                let q = (r * 6.0) as i32 + k;
                Spot { b, s: (hsh(b.0, b.1, 300 + (q % 3) as u32) * 3.99) as u8, a: 110.0 + (q % 3) as f32 * 85.0 + if q % 2 == 0 { -9.0 } else { 9.0 } }
            }
            None => Spot { b, s: ri(4) as u8, a: gen_range(70.0, 330.0) },
        };
        if dry(&s) {
            return s;
        }
    }
    Spot { b, s: 0, a: 200.0 }
}

// ---------- making people ----------

fn job_list(b: (i32, i32)) -> &'static [Job] {
    if let Some(h) = areas::hamlet(b.0, b.1) {
        return HAMLET_JOBS[h];
    }
    match areas::area(b.0, b.1).kind {
        AK::Core => CORE,
        AK::Neon => NEON,
        AK::Lantern => LANTERN,
        AK::Old => OLD,
        AK::Campus => CAMPUS,
        AK::Iron => IRON,
        AK::Docks => DOCKS,
        AK::Suburb => SUBURB,
        AK::Villas => VILLAS,
        _ => BRICK,
    }
}
fn dress_up(j: &Job, cop: bool) -> Look {
    let pick = |v: &[u32]| c(v[ri(v.len())]);
    let shirt = if j.3 != 0 { c(j.3) } else { pick(&[0x3f78c8, 0xc84848, 0x6a6f78, 0xd8a040, 0x46a070, 0xe8e4da, 0x8a5ac0, 0xe07a9a, 0x2a8a92, 0xb8603a]) };
    Look {
        shirt,
        pants: pick(&[0x2f3a58, 0x2a2c32, 0x6a5840, 0x4a4f58, 0x3a5068]),
        skin: c(SKINS[ri(4)]),
        hair: pick(&[0x2a1c14, 0x5a3a20, 0xd8b060, 0x15151a, 0x8a3a1c, 0xb8b8b4]),
        shoe: if cop { c(0xf6f6f2) } else { pick(&[0x1c1c20, 0x4a3420, 0x33363c]) },
        hat: if j.1 == 0 { [0, 0, 8, 8, 1, 4][ri(6)] } else { j.1 },
        prop: j.2,
    }
}
fn new_name(people: &[Npc]) -> String {
    loop {
        let s = format!("{} {}", FIRST[ri(FIRST.len())], LAST[ri(LAST.len())]);
        if !people.iter().any(|p| p.name == s && p.st != St::Gone) {
            return s;
        }
    }
}
/// A block near `b` to work or hang out on.
fn block_near(b: (i32, i32), same: bool) -> (i32, i32) {
    if !areas::is_city(b.0, b.1) {
        return b;
    }
    let r = if same { 2 } else { 3 };
    for _ in 0..30 {
        let q = (b.0 + gen_range(-r, r + 1), b.1 + gen_range(-r, r + 1));
        if on_map(q) && areas::is_city(q.0, q.1) && (!same || areas::area_of(q.0, q.1) == areas::area_of(b.0, b.1)) {
            return q;
        }
    }
    b
}
fn new_person(people: &[Npc], b: (i32, i32), cop: bool) -> Npc {
    let js = job_list(b);
    // a job nobody on this block has yet, if there is one
    let mut j = &js[ri(js.len())];
    for _ in 0..12 {
        if !people.iter().any(|p| p.job == j.0 && cheb(p.home, b) <= 3 && p.st != St::Gone) {
            break;
        }
        j = &js[ri(js.len())];
    }
    let area = areas::area_of(b.0, b.1);
    let kind = AREAS[area].kind;
    let fits = |w: &Why| match w.2 {
        0 => true,
        1 => kind != AK::Mountain && areas::is_city(b.0, b.1),
        2 => !areas::is_city(b.0, b.1),
        _ => w.3 == kind,
    };
    let mut why = ri(WHY.len());
    let mut left = 200;
    while left > 0 && (!fits(&WHY[why]) || (left > 40 && people.iter().any(|p| p.why == why && p.st != St::Gone))) {
        why = ri(WHY.len());
        left -= 1;
    }
    let door = spot_on(b, None);
    let p = door.pos();
    let seed = gen_range(0, 100000);
    Npc {
        name: new_name(people),
        job: j.0,
        area: area as u8,
        home: b,
        look: dress_up(j, cop),
        mood: ri(MOODS.len()) as u8,
        why,
        fav: ri(ARMS0.min(28)),
        told: false,
        st: St::Stranger,
        trust: 20.0,
        cop,
        tell: ri(6) as u8,
        checked: false,
        met: false,
        near: false,
        intro: false,
        starter: false,
        vip: false,
        deals: 0,
        spent: 0.0,
        regular: None,
        order_t: 0.0,
        chat_t: 0.0,
        ref_t: 0.0,
        rest: 0.0,
        raw: p,
        x: p.0,
        y: p.1,
        ang: 1.57,
        show: 0.0,
        walk: gen_range(0.0, 6.0),
        moving: false,
        at: door,
        path: vec![],
        door,
        work: spot_on(block_near(b, true), None),
        hang: spot_on(block_near(b, false), Some(gen_range(0.0, 1.0))),
        owl: kind == AK::Neon && chance(0.6) || chance(0.1),
        speed: gen_range(24.0, 33.0),
        seed,
        emote: (0, 0.0),
    }
}
fn cop_odds(b: (i32, i32)) -> f32 {
    match areas::area(b.0, b.1).kind {
        AK::Core | AK::Villas | AK::Docks => 0.19,
        _ if areas::is_city(b.0, b.1) => 0.09,
        _ => 0.05,
    }
}

impl Game {
    // ---------- setup ----------
    pub fn init_folk(&mut self) {
        self.folk = Folk { taken: vec![0; LN * LN], met_areas: vec![false; AREAS.len()], reach: vec![false; LN * LN], perk_t: 200.0, rumor_t: 130.0, new_t: 90.0, vip_t: 480.0, ..Default::default() };
        self.folk_taken();
        // four friendly faces who live just outside your plot
        let mut ps: Vec<Npc> = vec![];
        for (name, job, look, b, why, fav) in STARTERS {
            let mut n = new_person(&ps, b, false);
            n.name = name.into();
            n.job = job;
            n.look = dress_up(&Job(job, look.0, look.1, look.2), false);
            n.why = WHY.iter().position(|w| w.0 == why).unwrap_or(0);
            n.fav = fav;
            n.told = true;
            n.owl = false;
            n.st = St::Client;
            n.trust = 35.0;
            n.checked = true;
            n.met = true;
            n.starter = true;
            ps.push(n);
        }
        // everyone else, spread over all the beds on the map
        let mut beds: Vec<(i32, i32)> = vec![];
        for by in 0..LN as i32 {
            for bx in 0..LN as i32 {
                if self.folk.taken[idx((bx, by))] == 0 && !self.rival_built((bx, by)) {
                    let n = areas::beds(bx, by).saturating_sub(ps.iter().filter(|p| p.home == (bx, by)).count());
                    beds.extend(std::iter::repeat((bx, by)).take(n));
                }
            }
        }
        for i in (1..beds.len()).rev() {
            beds.swap(i, ri(i + 1));
        }
        for b in beds.into_iter().take(CROWD - ps.len()) {
            let near = cheb(b, areas::block_at(HOMES[0].0, HOMES[0].1)) <= 5;
            let n = new_person(&ps, b, !near && chance(cop_odds(b)));
            ps.push(n);
        }
        self.folk.people = ps;
        self.folk_reach(true);
        // start the day where everyone would be by now
        let (h, wet) = (hour(self.t), 0.0);
        for (i, n) in self.folk.people.iter_mut().enumerate() {
            let (s, inside) = plan(n, i, h, self.t, wet, false);
            n.at = s;
            n.raw = s.pos();
            (n.x, n.y) = settle(n.raw.0, n.raw.1);
            n.show = if inside { 0.0 } else { 1.0 };
        }
    }

    // ---------- land and who lives on it ----------
    /// Does a rival have a building (not a shop) on this block?
    fn rival_built(&self, b: (i32, i32)) -> bool {
        self.ents.iter().any(|e| e.f != 0 && e.f < NG && e.is_b() && areas::block_at(e.x, e.y) == b && !matches!(e.bt(), Some(BT::Front(_)) | Some(BT::Market) | Some(BT::Wall)))
    }
    fn folk_taken(&mut self) {
        let mut t: Vec<u8> = self.land.iter().map(|&o| (o == 0) as u8).collect();
        for e in self.ents.iter().filter(|e| e.f == 0 && e.is_b() && e.hp > 0.0) {
            let Some(bt) = e.bt() else { continue };
            if matches!(bt, BT::Front(_) | BT::Market | BT::Lux(_)) {
                continue;
            }
            let h = bt.d().s / 2.0 - 4.0;
            for (dx, dy) in [(-h, -h), (h, -h), (-h, h), (h, h)] {
                if let Some((bx, by)) = bidx(e.x + dx, e.y + dy) {
                    if t[by * LN + bx] == 1 {
                        t[by * LN + bx] = 2;
                    }
                }
            }
        }
        self.folk.taken = t;
    }
    /// Who lives on this block now.
    pub fn residents(&self, bx: i32, by: i32) -> Vec<usize> {
        self.folk.people.iter().enumerate().filter(|(_, n)| n.home == (bx, by) && n.here()).map(|(i, _)| i).collect()
    }
    /// (people you have met, everyone who lives there) in one of `AREAS`.
    pub fn area_people(&self, a: usize) -> (usize, usize) {
        let v = self.folk.people.iter().filter(|n| n.area as usize == a && n.here());
        v.fold((0, 0), |s, n| (s.0 + n.met as usize, s.1 + 1))
    }
    pub fn n_clients(&self) -> usize {
        self.folk.people.iter().filter(|n| n.client()).count()
    }
    /// Can you talk to this person right now?
    pub fn can_meet(&self, i: usize) -> bool {
        self.folk.people.get(i).is_some_and(|n| n.here() && (n.near || n.client() || n.intro))
    }
    /// The offer this person has on the board, if any.
    pub fn offer_of(&self, i: usize) -> Option<usize> {
        self.offers.iter().position(|o| o.npc == Some(i as u16))
    }
    /// Which blocks are close enough to your land, and which people and areas that opens up.
    fn folk_reach(&mut self, quiet: bool) {
        let mut r = vec![false; LN * LN];
        for by in 0..LN as i32 {
            for bx in 0..LN as i32 {
                if self.land[idx((bx, by))] != 0 {
                    continue;
                }
                for y in by - REACH..=by + REACH {
                    for x in bx - REACH..=bx + REACH {
                        if on_map((x, y)) {
                            r[idx((x, y))] = true;
                        }
                    }
                }
            }
        }
        let mut seen: Vec<(i32, i32)> = vec![];
        for n in self.folk.people.iter_mut() {
            let now = r[idx(n.home)];
            if now && !n.near {
                seen.push(n.home);
            }
            n.near = now;
        }
        for (bx, by) in seen {
            // you get to know the neighbourhood: it shows on the map from now on
            for k in 0..25 {
                let p = Game::cell((bx as f32 + (k % 5) as f32 / 4.0) * ROAD, (by as f32 + (k / 5) as f32 / 4.0) * ROAD);
                self.explored[p] = 1;
            }
            let a = areas::area_of(bx, by);
            if !self.folk.met_areas[a] {
                self.folk.met_areas[a] = true;
                if !quiet {
                    self.folk.news.push(a);
                }
            }
        }
        for i in 0..LN * LN {
            let a = areas::area_of((i % LN) as i32, (i / LN) as i32);
            if self.land[i] == 0 && !self.folk.met_areas[a] {
                self.folk.met_areas[a] = true;
                if !quiet {
                    self.folk.news.push(a);
                }
            }
        }
        self.folk.reach = r;
    }
    /// A free bed as close as possible to `b`, away from you and the gangs.
    fn free_bed(&self, b: (i32, i32), want_city: bool) -> Option<(i32, i32)> {
        let mut best: Option<((i32, i32), f32)> = None;
        for by in 0..LN as i32 {
            for bx in 0..LN as i32 {
                let beds = areas::beds(bx, by);
                if beds == 0 || self.folk.taken[idx((bx, by))] != 0 || (want_city && !areas::is_city(bx, by)) {
                    continue;
                }
                let full = self.folk.people.iter().filter(|p| p.home == (bx, by) && p.here()).count();
                if full > beds || self.rival_built((bx, by)) {
                    continue;
                }
                let d = ((bx - b.0) as f32).hypot((by - b.1) as f32) + full as f32 * 1.5 + gen_range(0.0, 2.5);
                if best.map(|q| d < q.1).unwrap_or(true) {
                    best = Some(((bx, by), d));
                }
            }
        }
        best.map(|b| b.0)
    }
    /// Give someone a new address.
    fn rehome(&mut self, i: usize, b: (i32, i32)) {
        let door = spot_on(b, None);
        let (work, hang) = (spot_on(block_near(b, true), None), spot_on(block_near(b, false), Some(gen_range(0.0, 1.0))));
        let near = self.folk.reach.get(idx(b)).copied().unwrap_or(false);
        let n = &mut self.folk.people[i];
        n.home = b;
        n.area = areas::area_of(b.0, b.1) as u8;
        (n.door, n.work, n.hang) = (door, work, hang);
        n.near = near;
        n.path.clear();
        n.at = door;
        n.raw = door.pos();
        (n.x, n.y) = settle(n.raw.0, n.raw.1);
        n.show = 0.0;
    }
    /// Everyone whose home is under someone's new building has to go.
    fn folk_displace(&mut self) {
        let mut blocks: Vec<((i32, i32), bool)> = vec![];
        for n in self.folk.people.iter().filter(|n| n.here()) {
            if blocks.iter().any(|b| b.0 == n.home) {
                continue;
            }
            if self.folk.taken[idx(n.home)] == 2 {
                blocks.push((n.home, true));
            } else if self.rival_built(n.home) {
                blocks.push((n.home, false));
            }
        }
        for (b, mine) in blocks {
            let who = self.residents(b.0, b.1);
            let from = self.folk.people[who[0]].place();
            let (mut angry, mut glad, mut left, mut moved) = (0, 0, 0, 0);
            for &i in &who {
                let to = self.free_bed(b, areas::is_city(b.0, b.1));
                let r = gen_range(0.0, 1.0);
                let (name, starter) = (self.folk.people[i].name.clone(), self.folk.people[i].starter);
                if to.is_none() || (r > 0.86 && !starter) {
                    left += 1;
                    self.folk_leave(i);
                    if mine {
                        self.news(&format!("{} packed up and left town for good.", name));
                    }
                    continue;
                }
                self.rehome(i, to.unwrap());
                let place = self.folk.people[i].place();
                let n = &mut self.folk.people[i];
                if !n.client() && n.st != St::Burned {
                    n.st = St::Moved;
                }
                if !mine {
                    moved += 1;
                    continue;
                }
                if r < 0.3 && !starter {
                    angry += 1;
                    n.trust = (n.trust - 25.0).max(5.0);
                    n.emote = (4, 12.0);
                    self.news(&format!("{} is furious about losing their home and now lives in {}.", name, place));
                } else if r < 0.62 {
                    glad += 1;
                    n.trust = (n.trust + 10.0).min(100.0);
                    n.emote = (1, 12.0);
                    self.news(&format!("{} took the buy-out with a smile and moved to {}.", name, place));
                } else {
                    moved += 1;
                    self.news(&format!("{} moved from {} to {}.", name, from, place));
                }
            }
            let (x, y) = ((b.0 as f32 + 0.5) * ROAD, (b.1 as f32 + 0.5) * ROAD);
            if mine {
                self.folk.displaced += who.len() as u32;
                self.floats.push(Float { x, y, s: format!("-{} {}", who.len(), if who.len() == 1 { "resident" } else { "residents" }), t: 0.0 });
                let mut parts = vec![];
                for (n, s) in [(moved, "moved"), (glad, "took a buy-out"), (angry, "furious"), (left, "left town")] {
                    if n > 0 {
                        parts.push(format!("{} {}", n, s));
                    }
                }
                self.toast(&format!("Your building in {} pushed people out: {}.", from, parts.join(", ")), angry > 0);
            } else {
                self.news(&format!("A gang built in {}. The people there moved away.", from));
            }
        }
    }
    /// Someone goes away for good, and so do their orders.
    fn folk_leave(&mut self, i: usize) {
        self.folk.people[i].st = St::Gone;
        self.offers.retain(|o| o.npc != Some(i as u16));
    }
    /// What the player should know before buying or building on a block people live on.
    pub fn block_note(&self, bx: i32, by: i32) -> Option<String> {
        let v = self.residents(bx, by);
        if v.is_empty() {
            return None;
        }
        let mine: Vec<&str> = v.iter().map(|&i| &self.folk.people[i]).filter(|n| n.client()).map(|n| n.name.as_str()).collect();
        let place = self.folk.people[v[0]].place();
        Some(format!(
            "{}: {} {} here{}. Build on it and they must move out.",
            place,
            v.len(),
            if v.len() == 1 { "person lives" } else { "people live" },
            if mine.is_empty() { String::new() } else { format!(", {} your {}", mine.join(" and "), if mine.len() == 1 { "client" } else { "clients" }) }
        ))
    }

    // ---------- the tick ----------
    pub fn step_folk(&mut self, dt: f32) {
        if self.folk.people.is_empty() {
            return;
        }
        self.folk.tick -= dt;
        if self.folk.tick <= 0.0 {
            self.folk.tick = 1.0;
            self.folk_taken();
            self.folk_reach(self.v9.demo);
            self.folk_displace();
            self.folk_faces();
            if !self.v9.demo && self.alive[0] {
                self.folk_life();
            }
        }
        // everyone's day
        let mut out = vec![0u8; self.folk.people.len()];
        for d in &self.offers {
            if let Some(o) = d.npc.and_then(|i| out.get_mut(i as usize)) {
                *o = 1;
            }
        }
        for d in &self.active {
            if let Some(o) = d.npc.and_then(|i| out.get_mut(i as usize)) {
                *o = 2;
            }
        }
        let (t, h) = (self.t, hour(self.t));
        let wet = if matches!(self.wx.now, WK::Rain | WK::Storm | WK::Dust | WK::Snow) { self.wx.fall.max(self.wx.storm) } else { self.wx.storm };
        let boss = self.hero().map(|e| (e.x, e.y));
        for (i, n) in self.folk.people.iter_mut().enumerate() {
            n.emote.1 = (n.emote.1 - dt).max(0.0);
            if !n.here() {
                n.show = (n.show - dt).max(0.0);
                continue;
            }
            n.moving = !n.path.is_empty();
            let mut want = 1.0;
            if n.moving {
                let mut go = n.speed * dt * if out[i] == 2 { 1.6 } else if !(6.0..20.0).contains(&h) { 1.35 } else { 1.0 };
                while let Some(&(px, py)) = n.path.last() {
                    let (dx, dy) = (px - n.raw.0, py - n.raw.1);
                    let d = dx.hypot(dy);
                    if d > go {
                        n.raw.0 += dx / d * go;
                        n.raw.1 += dy / d * go;
                        turn(&mut n.ang, dy.atan2(dx), dt * 8.0);
                        break;
                    }
                    n.raw = (px, py);
                    go -= d;
                    n.path.pop();
                }
                n.walk += dt * n.speed * 0.28;
                (n.x, n.y) = settle(n.raw.0, n.raw.1);
            } else {
                let (s, inside) = plan(n, i, h, t, wet, out[i] == 2);
                if s != n.at {
                    match route(&n.at, &s) {
                        Some(p) => n.path = p,
                        None => {
                            n.raw = s.pos();
                            (n.x, n.y) = settle(n.raw.0, n.raw.1);
                            n.show = 0.0;
                        }
                    }
                    n.at = s;
                }
                if inside && n.path.is_empty() {
                    want = 0.0;
                }
                // your boss walks past: turn and wave
                if let Some((bx, by)) = boss.filter(|b| n.met && (b.0 - n.x).hypot(b.1 - n.y) < 130.0) {
                    turn(&mut n.ang, (by - n.y).atan2(bx - n.x), dt * 6.0);
                    if n.emote.1 <= 0.0 && n.client() {
                        n.emote = (5, 2.5);
                    }
                }
            }
            n.show += (want - n.show).clamp(-dt * 1.6, dt * 1.6);
        }
    }
    /// People standing together turn to each other and chat.
    fn folk_faces(&mut self) {
        let idle: Vec<(usize, f32, f32)> = self.folk.people.iter().enumerate().filter(|(_, n)| n.show > 0.8 && !n.moving && n.here()).map(|(i, n)| (i, n.x, n.y)).collect();
        for (k, &(i, x, y)) in idle.iter().enumerate() {
            for &(j, x2, y2) in &idle[k + 1..] {
                if (x - x2).abs() < 30.0 && (y - y2).abs() < 30.0 {
                    let a = (y2 - y).atan2(x2 - x);
                    self.folk.people[i].ang = a;
                    self.folk.people[j].ang = a + std::f32::consts::PI;
                    let who = if (self.t as i32 / 3) % 2 == 0 { i } else { j };
                    if self.folk.people[who].emote.1 <= 0.0 {
                        self.folk.people[who].emote = (3, 2.2);
                    }
                }
            }
        }
    }
    /// Once a second: news, favours, rumours, new faces and big names.
    fn folk_life(&mut self) {
        let f = &mut self.folk;
        for t in [&mut f.news_t, &mut f.perk_t, &mut f.rumor_t, &mut f.new_t, &mut f.vip_t] {
            *t -= 1.0;
        }
        if self.folk.news_t <= 0.0 && !self.folk.news.is_empty() {
            self.folk.news_t = 4.0;
            let a = self.folk.news.remove(0);
            let ar = &AREAS[a];
            let n = self.area_people(a).1;
            let who = if n == 0 { "Nobody lives here.".to_string() } else { format!("{} {} here. Click them to talk.", n, if n == 1 { "person lives" } else { "people live" }) };
            self.toast(&format!("NEW AREA: {}. {} {}", ar.name, ar.desc, who), false);
            self.news(&format!("Your people have reached {}.", ar.name));
            self.add_xp(30.0);
            self.sfx(Sfx::Done);
            // the first real city district is a big moment
            if ar.city() && self.folk.met_areas[..areas::CITY_N].iter().filter(|m| **m).count() == 1 {
                self.reveal("YOU REACHED THE CITY", &format!("{}. {} People here pay better than anyone out in the country.", ar.name, ar.desc), 0x7fd8ff);
            }
        }
        // regular orders from loyal clients
        let t = self.t;
        if self.offers.len() < 6 {
            let due = (0..self.folk.people.len()).find(|&i| {
                let n = &self.folk.people[i];
                n.st == St::Loyal && n.regular.is_some() && n.order_t <= t && !self.busy(i)
            });
            if let Some(i) = due {
                let lab = self.folk.people[i].regular.unwrap();
                self.folk.people[i].order_t = t + gen_range(300.0, 420.0);
                let d = self.client_offer(i, lab, 3);
                self.offers.push(d);
            }
        }
        if self.folk.perk_t <= 0.0 {
            self.folk.perk_t = gen_range(80.0, 130.0);
            self.folk_perk();
        }
        if self.folk.rumor_t <= 0.0 {
            self.folk.rumor_t = gen_range(110.0, 170.0);
            self.folk_rumor();
        }
        if self.folk.new_t <= 0.0 {
            self.folk.new_t = gen_range(70.0, 110.0);
            self.folk_newcomer();
        }
        if self.folk.vip_t <= 0.0 {
            self.folk.vip_t = gen_range(420.0, 620.0);
            if self.folk.met_areas[..areas::CITY_N].iter().any(|&m| m) && self.n_clients() >= 5 {
                self.folk_vip();
            }
        }
        // big names go home once they have what they came for, or got bored waiting
        for i in 0..self.folk.people.len() {
            if self.folk.people[i].vip && self.folk.people[i].here() && !self.busy(i) {
                let n = self.folk.people[i].clone();
                self.folk_leave(i);
                self.news(&if n.deals > 0 { format!("{} flew home happy. The tabloids know nothing.", n.name) } else { format!("{} left town without a deal.", n.name) });
            }
        }
    }
    /// Does this person have an offer up or a deal running?
    fn busy(&self, i: usize) -> bool {
        self.offers.iter().chain(&self.active).any(|d| d.npc == Some(i as u16))
    }
    fn any_loyal(&self) -> Option<usize> {
        let v: Vec<usize> = (0..self.folk.people.len()).filter(|&i| self.folk.people[i].st == St::Loyal && !self.folk.people[i].cop).collect();
        if v.is_empty() { None } else { Some(v[ri(v.len())]) }
    }
    /// Loyal clients do you a favour now and then.
    fn folk_perk(&mut self) {
        let Some(i) = self.any_loyal() else { return };
        let (name, place, cop) = {
            let n = &self.folk.people[i];
            (n.name.clone(), n.place(), (0..self.folk.people.len()).find(|&j| self.folk.people[j].cop && !self.folk.people[j].checked && self.can_meet(j)))
        };
        self.folk.people[i].emote = (1, 8.0);
        if self.heat >= 30.0 && self.pol_t < 60.0 && self.precinct().is_some() && self.bribe_t <= 0.0 && self.police_raiding() == 0 {
            self.toast(&format!("{} called: \"They're loading up vans at the precinct. You have about {} seconds.\"", name, self.pol_t.max(1.0) as i32), true);
            self.sfx(Sfx::Alarm);
            return;
        }
        match ri(4) {
            0 => {
                let v = (self.scale() * gen_range(0.12, 0.25) / 10.0).round() * 10.0;
                self.earn(v);
                self.toast(&format!("{} from {} sent a thank-you card with ${} in it.", name, place, v as i64), false);
            }
            1 if cop.is_some() => {
                let j = cop.unwrap();
                self.folk.people[j].checked = true;
                let c = &self.folk.people[j];
                let s = format!("{} says: \"{}, the {} in {}? Saw them eating lunch in a police car.\" You know now.", name, c.name, c.job, c.place());
                self.toast(&s, true);
            }
            2 => {
                self.heat = (self.heat - 8.0).max(0.0);
                self.toast(&format!("{} told the police you were at bingo all night. Heat is down.", name), false);
            }
            _ => {
                if let Some(s) = self.refer(i) {
                    self.toast(&s, false);
                }
            }
        }
    }
    /// Street talk. Some of it is even true: it can point at someone undercover.
    fn folk_rumor(&mut self) {
        let v: Vec<usize> = (0..self.folk.people.len()).filter(|&j| self.folk.people[j].cop && !self.folk.people[j].checked && self.can_meet(j)).collect();
        if !v.is_empty() && chance(0.65) {
            let n = &self.folk.people[v[ri(v.len())]];
            let s = [
                format!("Street talk: a {} in {} writes down number plates for fun.", n.job, n.place()),
                format!("Street talk: somebody in {} has very new shoes and very old jokes.", n.place()),
                format!("Street talk: that {} in {} asked three people for their full names today.", n.job, n.place()),
            ];
            self.news(&s[ri(3)]);
        } else {
            self.news(RUMORS[ri(RUMORS.len())]);
        }
    }
    /// Somebody moves to town. The hotter you are, the likelier it's the police.
    fn folk_newcomer(&mut self) {
        if self.folk.people.iter().filter(|n| n.here()).count() >= CROWD {
            return;
        }
        let near = areas::block_at(HOMES[0].0, HOMES[0].1);
        let b = (gen_range(6, 24), gen_range(6, 24));
        let Some(b) = self.free_bed(if chance(0.3) { near } else { b }, false) else { return };
        let cop = chance(cop_odds(b) + self.heat * 0.003);
        let n = new_person(&self.folk.people, b, cop);
        let s = format!("{} just moved to {}.", n.name, n.place());
        self.folk_add(n);
        self.news(&s);
    }
    /// Put someone on the map, in the place of somebody who left if possible.
    fn folk_add(&mut self, mut n: Npc) -> usize {
        n.near = self.folk.reach.get(idx(n.home)).copied().unwrap_or(false);
        let old = (0..self.folk.people.len()).find(|&i| !self.folk.people[i].here() && !self.busy(i) && self.folk.talk != Some(i as u16));
        match old {
            Some(i) => {
                self.folk.people[i] = n;
                i
            }
            None => {
                self.folk.people.push(n);
                self.folk.people.len() - 1
            }
        }
    }
    /// A star comes to town and wants a lot, now, at a silly price.
    fn folk_vip(&mut self) {
        let Some(b) = self.free_bed((13, 11), true) else { return };
        let mut n = new_person(&self.folk.people, b, false);
        let (name, job) = STARS[ri(STARS.len())];
        if self.folk.people.iter().any(|p| p.name == name && p.here()) {
            return;
        }
        n.name = name.into();
        n.job = job;
        n.look = Look { shirt: c(0xf4e8c8), pants: c(0x1c1c22), hat: 12, prop: 0, ..n.look };
        n.why = WHY.iter().position(|w| w.0 == "Yacht party").unwrap_or(0);
        n.vip = true;
        n.st = St::Client;
        n.trust = 50.0;
        n.checked = true;
        n.met = true;
        n.owl = true;
        let place = n.place();
        let i = self.folk_add(n);
        let lab = self.taste(i);
        let d = self.client_offer(i, lab, 5);
        self.toast(&format!("{} ({}) is in {} for one night and wants {} {} for ${}. Be quick!", name, job, place, d.qty as i32, prod_name(d.lab), d.pay as i64), false);
        self.news(&format!("{} spotted in {}. Autographs refused.", name, place));
        self.sfx(Sfx::Cash);
        self.offers.push(d);
    }

    // ---------- orders ----------
    /// Which client asks next. None: a walk-in who only knows somebody who knows you.
    fn next_client(&self) -> Option<usize> {
        let v: Vec<(usize, f32)> = (0..self.folk.people.len())
            .filter(|&i| {
                let n = &self.folk.people[i];
                n.client() && !n.vip && n.rest <= self.t && !self.busy(i)
            })
            .map(|i| {
                let n = &self.folk.people[i];
                // (undercover cops are keen: that is a hint too)
                (i, (1.0 + n.trust / 40.0 + (wealth(AREAS[n.area as usize].kind) - 1.0) * 5.0) * if n.cop { 3.0 } else { 1.0 })
            })
            .collect();
        if v.is_empty() || chance(if v.len() > 2 { 0.08 } else { 0.25 }) {
            return None;
        }
        let mut r = gen_range(0.0, v.iter().map(|p| p.1).sum::<f32>());
        for (i, w) in &v {
            if r < *w {
                return Some(*i);
            }
            r -= w;
        }
        Some(v[0].0)
    }
    /// What this person asks for: mostly things you make, their favourite if you have it.
    fn taste(&self, i: usize) -> usize {
        let fav = self.folk.people[i].fav;
        let owned: Vec<usize> = self.ents.iter().filter(|e| e.f == 0).filter_map(|e| match e.bt() { Some(BT::Lab(k)) if !is_arms(k as usize) => Some(k as usize), _ => None }).collect();
        let blends = self.mixed_known();
        if !blends.is_empty() && chance(0.35) {
            return blends[ri(blends.len())];
        }
        if !owned.is_empty() && chance(0.75) {
            return if owned.contains(&fav) && chance(0.5) { fav } else { owned[ri(owned.len())] };
        }
        let hq = self.hq_lvl(0).max(1);
        if LABS[fav].req <= hq && chance(0.4) {
            return fav;
        }
        let pool: Vec<usize> = (0..ARMS0).filter(|&k| LABS[k].req <= hq).collect();
        pool[ri(pool.len())]
    }
    /// An order from someone you know. Kinds are in `DEAL_KINDS`.
    fn client_offer(&self, i: usize, lab: usize, kind: u8) -> Deal {
        let n = &self.folk.people[i];
        let w = wealth(AREAS[n.area as usize].kind);
        // big spenders want a bit more of everything
        let (mut qk, mut pk) = (1.0 + (w - 1.0) * 0.3, w * (0.93 + 0.0025 * n.trust));
        if lab == n.fav {
            pk *= 1.1;
        }
        let mut life = gen_range(80.0, 140.0);
        match kind {
            1 => {
                pk *= 1.35;
                life = gen_range(38.0, 60.0);
            }
            2 => {
                qk *= 1.7;
                pk *= 1.08;
            }
            3 => pk *= 1.1,
            4 => qk *= 0.6,
            5 => {
                (qk, pk) = (1.6, 3.2);
                life = 120.0;
            }
            _ => {}
        }
        let mut d = self.street_deal(lab, qk, pk);
        d.npc = Some(i as u16);
        d.buyer = n.name.clone();
        d.life = life;
        d.kind = kind;
        d
    }
    pub fn gen_offer(&self) -> Deal {
        let arms: Vec<usize> = self.ents.iter().filter(|e| e.f == 0).filter_map(|e| match e.bt() { Some(BT::Lab(k)) if is_arms(k as usize) => Some(k as usize), _ => None }).collect();
        // nobody next door buys crates of rifles: those go to strangers passing through
        let who = if (!arms.is_empty() && chance(0.25)) || (chance(0.15) && !self.offers.iter().any(|d| Game::boss_of(d).is_some())) { None } else { self.next_client().map(|i| (i, false)) };
        if let Some((i, _)) = who {
            let r = gen_range(0.0, 1.0);
            let kind = if r < 0.1 { 1 } else if r < 0.18 { 2 } else if r < 0.24 { 4 } else { 0 };
            return self.client_offer(i, self.taste(i), kind);
        }
        let hq = self.hq_lvl(0).max(1);
        let owned: Vec<usize> = self.ents.iter().filter(|e| e.f == 0).filter_map(|e| match e.bt() { Some(BT::Lab(i)) => Some(i as usize), _ => None }).collect();
        let blends = self.mixed_known();
        let lab = if !blends.is_empty() && chance(0.35) {
            blends[ri(blends.len())]
        } else if !owned.is_empty() && chance(0.75) {
            owned[ri(owned.len())]
        } else {
            let pool: Vec<usize> = (0..LABS.len()).filter(|&i| LABS[i].req <= hq).collect();
            pool[ri(pool.len())]
        };
        let mut d = self.street_deal(lab, 1.0, 1.0);
        // strangers with that kind of money are gang bosses, buying for their own people
        let v: Vec<usize> = (1..NG).filter(|&f| self.alive[f] && self.att[f] > -40.0).collect();
        if !v.is_empty() {
            d.buyer = BOSS_NAMES[v[ri(v.len())]].to_string();
        }
        d
    }
    /// The gang whose boss made this offer, if it is one of theirs.
    pub fn boss_of(d: &Deal) -> Option<usize> {
        if d.npc.is_some() {
            return None;
        }
        (1..NG).find(|&f| BOSS_NAMES[f] == d.buyer)
    }
    /// A deal of this kind was finished. Returns false if it was a trap.
    pub fn folk_paid(&mut self, d: &mut Deal) -> bool {
        let Some(i) = d.npc.map(|i| i as usize).filter(|&i| i < self.folk.people.len()) else { return true };
        if self.folk.people[i].cop && self.folk.people[i].here() {
            if self.folk.people[i].deals >= STING_DEALS as u32 {
                self.folk_bust(i, d);
                return false;
            }
            // it all goes in the file
            self.add_heat(5.0);
        }
        let t = self.t;
        let n = &mut self.folk.people[i];
        n.deals += 1;
        n.rest = t + 12.0;
        n.emote = (2, 6.0);
        let up = 6.0 + if d.lab == n.fav { 2.0 } else { 0.0 } + if d.kind == 1 { 2.0 } else { 0.0 };
        n.trust = (n.trust + up).min(100.0);
        // happy regulars tip
        if n.st == St::Loyal && !n.cop && gen_range(0.0, 1.0) < 0.2 {
            d.pay = (d.pay * 1.1).round();
        }
        n.spent += d.pay;
        if n.st == St::Client && n.trust >= LOYAL && !n.vip {
            n.st = St::Loyal;
            n.regular = Some(d.lab);
            n.order_t = t + 60.0;
            n.emote = (1, 10.0);
            let s = format!("{} is now a loyal client: regular orders, tips and warnings.", n.name);
            self.toast(&s, false);
            self.add_xp(60.0);
            self.sfx(Sfx::Done);
        }
        true
    }
    /// The trap closes: no money, no product, and the police know where you live.
    fn folk_bust(&mut self, i: usize, d: &Deal) {
        let grab = (self.dirty * 0.25).min(self.scale() * 3.0).round();
        self.dirty = (self.dirty - grab).max(0.0);
        self.add_heat(28.0);
        self.folk.busts += 1;
        let n = &mut self.folk.people[i];
        n.st = St::Burned;
        n.checked = true;
        let (name, job) = (n.name.clone(), n.job);
        self.offers.retain(|o| o.npc != Some(i as u16));
        self.toast(&format!("STING! {} the {} was undercover. They took the {} {}, never paid{}.", name, job, d.qty as i32, prod_name(d.lab), if grab > 0.0 { format!(" and seized ${} of dirty cash", grab as i64) } else { String::new() }), true);
        self.news(&format!("Undercover officer {} gets a medal. You get a headache.", name));
        self.sfx(Sfx::Alarm);
        self.shake = 0.5;
        if self.police_raiding() == 0 && self.bribe_t <= 0.0 && chance(0.6) {
            self.police_raid(0);
        }
    }
    /// An offer ran out before you filled it.
    pub fn folk_missed(&mut self, d: &Deal) {
        let Some(i) = d.npc.map(|i| i as usize).filter(|&i| i < self.folk.people.len()) else { return };
        let could = self.ents.iter().any(|e| e.f == 0 && e.done && e.is(BT::Lab(d.lab.min(255) as u8))) || self.stock.get(d.lab).copied().unwrap_or(0.0) >= d.qty;
        let t = self.t;
        self.folk.people[i].rest = t + 25.0;
        if could {
            self.folk_trust(i, if d.kind == 1 { -3.0 } else { -1.5 });
        }
    }
    /// Trust goes up or down. At zero they stop calling.
    pub fn folk_trust(&mut self, i: usize, v: f32) {
        let Some(n) = self.folk.people.get_mut(i) else { return };
        n.trust = (n.trust + v).clamp(if n.starter { 15.0 } else { 0.0 }, 100.0);
        if v < -4.0 {
            n.emote = (4, 6.0);
        }
        if n.st == St::Loyal && n.trust < LOYAL - 20.0 {
            n.st = St::Client;
            n.regular = None;
        }
        if n.client() && n.trust <= 0.0 {
            n.st = St::Burned;
            let s = format!("{} wants nothing more to do with you.", n.name);
            self.offers.retain(|o| o.npc != Some(i as u16));
            self.toast(&s, true);
        }
    }

    // ---------- talking ----------
    pub fn check_cost(&self) -> f32 {
        ((120.0 + self.scale() * 0.08) / 10.0).round() * 10.0
    }
    /// Open the talk card. False if they are out of reach or something else is going on.
    pub fn talk_to(&mut self, i: usize) -> bool {
        if self.decision.is_some() || !self.can_meet(i) {
            return false;
        }
        let id = i as u16;
        self.folk.talk = Some(id);
        let t = self.t;
        let cost = self.check_cost();
        let slots = self.active.len() < self.deal_slots();
        let n = &self.folk.people[i];
        let mut opts: Vec<DOpt> = vec![];
        let mut add = |label: String, act: u8| opts.push(DOpt { label, outs: vec![Outcome { p: 1.0, effs: vec![Eff::Folk(id, act)], text: String::new() }] });
        let known_cop = n.cop && n.checked;
        let hi = MOODS[n.mood as usize % MOODS.len()].1[(n.seed as usize + n.deals as usize) % 3];
        let mut body;
        if n.st == St::Burned {
            body = "I have nothing to say to you. Walk on.".to_string();
            add("Walk away".into(), BYE);
        } else if known_cop {
            body = format!("{} {}", hi, "So. How is business? Speak clearly, please. No reason.");
            add("Feed them a made-up story".into(), FOOL);
            if n.client() {
                add("Drop them quietly".into(), DROP);
            }
            add("Walk away".into(), BYE);
        } else if n.client() {
            let offer = self.offer_of(i).map(|k| self.offers[k].clone());
            body = if n.trust >= LOYAL { ["There's my favourite person!", "For you I even put real shoes on.", "I told my mother about you. She approves."][n.seed as usize % 3].to_string() } else { hi.to_string() };
            if let Some(o) = &offer {
                body += &format!(" I could use {} {}. ${} in your hand. {}", o.qty as i32, prod_name(o.lab), o.pay as i64, ["", "And I need it fast, please.", "It's for a whole party.", "The usual, you know me.", "It's a present.", "Money is no object, darling."][o.kind.min(5) as usize]);
                let have = self.stock[o.lab] >= o.qty;
                if have && slots {
                    add(format!("\"Deal.\" {} {} for ${}", o.qty as i32, prod_name(o.lab), o.pay as i64), DEAL);
                    add("Haggle over the price".into(), HAGGLE);
                }
            } else {
                body += &format!(" {}", n.reason().1);
            }
            body = body.trim_end().to_string();
            if !n.vip {
                add(if n.told && self.stock[n.fav] >= 10.0 { format!("Give them 10 {} for free", prod_name(n.fav)) } else { format!("Give them a small gift (${})", cost as i64) }, GIFT);
                if n.trust >= 40.0 && n.ref_t <= t {
                    add("\"Know anyone else who needs me?\"".into(), REFER);
                }
            }
            add("Chat".into(), CHAT);
            if !n.checked {
                add(format!("Have them looked into (${})", cost as i64), CHECK);
            }
            if !n.vip {
                add("Drop them as a client".into(), DROP);
            }
            add("\"See you around.\"".into(), BYE);
        } else {
            body = format!("{} I'm {}, {} around here. {}", hi, n.first(), art(n.job), n.reason().1);
            if n.cop {
                body += " ";
                body += TELLS[n.tell as usize % TELLS.len()];
            } else if n.seed % 9 == 0 {
                body += " (They keep looking over their shoulder.)";
            }
            add("\"I can help with that. You're on my list.\"".into(), SUPPLY);
            if !n.checked {
                add(format!("Have them looked into first (${})", cost as i64), CHECK);
            }
            add("Chat".into(), CHAT);
            add("\"Not today.\"".into(), BYE);
        }
        self.folk.people[i].met = true;
        let n = &self.folk.people[i];
        let title = n.name.clone();
        self.decision = Some(Decision { title, body, opts, result: None, tag: 2 });
        true
    }
    /// Haggle with one of your own clients, face to face.
    pub fn folk_haggle(&mut self, k: usize) -> bool {
        let Some(d) = self.offers.get(k).cloned() else { return false };
        let Some(id) = d.npc.filter(|&i| (i as usize) < self.folk.people.len()) else { return false };
        let n = &self.folk.people[id as usize];
        let pay = d.pay as i64;
        let o = |p: f32, effs: Vec<Eff>, text: &str| Outcome { p, effs, text: text.to_string() };
        // people who trust you give in more easily
        let e = n.trust / 100.0 * 0.2;
        let opts = vec![
            DOpt { label: format!("\"Deal. ${} it is.\"", pay), outs: vec![o(1.0, vec![Eff::Deal(k, 1.0), Eff::Trust(id, 1.0)], "\"Thank you. You're a life saver.\"")] },
            DOpt {
                label: "\"Make it 25% more and it's yours.\"".into(),
                outs: vec![
                    o(0.58 + e, vec![Eff::Deal(k, 1.25), Eff::Trust(id, -1.0)], "\"...Fine. 25% more. But I'm eating toast this week.\""),
                    o(0.42 - e, vec![Eff::Deal(k, 0.0), Eff::Trust(id, -5.0)], "\"I can't do that. Forget it.\" They walked off."),
                ],
            },
            DOpt {
                label: "\"60% more. Look at my shoes, I have costs.\"".into(),
                outs: vec![
                    o(0.25 + e * 0.5, vec![Eff::Deal(k, 1.6), Eff::Trust(id, -5.0)], "\"That's robbery. ...Okay. Okay! 60%.\""),
                    o(0.3, vec![Eff::Deal(k, 1.2), Eff::Trust(id, -2.0)], "\"20% more. That's all I have on me.\" You took it."),
                    o(0.45 - e * 0.5, vec![Eff::Deal(k, 0.0), Eff::Trust(id, -10.0)], "\"I thought you were one of the nice ones.\" They left, and they'll remember."),
                ],
            },
        ];
        let body = format!("{} So, {} {}. I counted it out: ${}. {}", MOODS[n.mood as usize % MOODS.len()].1[n.seed as usize % 3], d.qty as i32, prod_name(d.lab), pay, n.reason().1);
        self.folk.talk = Some(id);
        self.folk.people[id as usize].met = true;
        self.decision = Some(Decision { title: self.folk.people[id as usize].name.clone(), body, opts, result: None, tag: 2 });
        true
    }
    /// Carry out what was picked on a talk card. Returns what happened, and whether it was good.
    pub fn folk_act(&mut self, id: u16, act: u8) -> (String, bool) {
        let i = id as usize;
        if i >= self.folk.people.len() || !self.folk.people[i].here() {
            return ("They already left.".into(), false);
        }
        let cost = self.check_cost();
        let t = self.t;
        let cash = self.cash[0];
        let n = &mut self.folk.people[i];
        let (name, first) = (n.name.clone(), n.first().to_string());
        match act {
            SUPPLY => {
                if n.client() || n.st == St::Burned {
                    return ("Nothing changes.".into(), true);
                }
                n.st = St::Client;
                n.trust = n.trust.max(25.0);
                n.rest = t;
                n.emote = (1, 8.0);
                self.folk.made += 1;
                self.add_xp(20.0);
                // an order right away, so it feels like it matters
                if self.offers.len() < 6 && !self.busy(i) {
                    let d = self.client_offer(i, self.taste(i), 0);
                    self.offers.push(d);
                }
                (format!("\"Really? You're the best.\" {} is a client now. Their orders show up under Deals.", name), true)
            }
            CHECK => {
                if cash < cost {
                    return (format!("Your people want ${} up front for that. You don't have it.", cost as i64), false);
                }
                n.checked = true;
                if n.st == St::Stranger || n.st == St::Moved {
                    n.st = St::Known;
                }
                let (cop, job) = (n.cop, n.job);
                self.cash[0] -= cost;
                if cop {
                    self.folk.moles += 1;
                    self.add_xp(40.0);
                    (format!("You had {} followed for an evening. No sign of any {} work, but they have their own parking space at the precinct. UNDERCOVER COP.", name, job), false)
                } else {
                    (format!("{} is exactly who they say they are: {} with {}. Clean.", name, art(job), QUIRKS[ri(QUIRKS.len())]), true)
                }
            }
            CHAT => {
                if n.chat_t > t {
                    return (format!("You already caught up. {} has to get going.", first), true);
                }
                n.chat_t = t + 90.0;
                n.trust = (n.trust + 3.0).min(100.0);
                n.emote = (3, 4.0);
                if n.st == St::Stranger {
                    n.st = St::Known;
                }
                let mut s = SMALL[(n.seed as usize + t as usize) % SMALL.len()].to_string();
                if n.cop && chance(0.6) {
                    s = COP_SMALL[n.tell as usize % COP_SMALL.len()].to_string();
                } else if !n.told {
                    n.told = true;
                    s += &format!(" \"Between us, I'm a {} person.\"", prod_name(n.fav));
                }
                self.add_xp(5.0);
                (s, true)
            }
            GIFT => {
                if n.chat_t > t + 60.0 && n.trust > 90.0 {
                    return ("\"You spoil me. Keep it, really.\"".into(), true);
                }
                let fav = n.fav;
                if n.told && self.stock[fav] >= 10.0 {
                    self.stock[fav] -= 10.0;
                } else if cash >= cost {
                    self.cash[0] -= cost;
                } else {
                    return ("You pat your pockets. Nothing in there but lint.".into(), false);
                }
                self.folk.people[i].emote = (1, 8.0);
                self.folk_trust(i, 8.0);
                (format!("\"For me? Nobody ever gives me anything.\" {} trusts you more.", first), true)
            }
            REFER => {
                if n.ref_t > t || n.trust < 40.0 {
                    return ("\"Let me ask around. Give it a few minutes.\"".into(), true);
                }
                n.ref_t = t + 240.0;
                match self.refer(i) {
                    Some(s) => (s, true),
                    None => ("\"Honestly? Everyone I know already knows you.\"".into(), true),
                }
            }
            DROP => {
                let (cop, sting) = (n.cop, n.deals);
                n.st = if cop { St::Burned } else { St::Known };
                n.regular = None;
                n.trust = (n.trust - 10.0).max(5.0);
                self.offers.retain(|o| o.npc != Some(id));
                if cop && self.folk.people[i].checked {
                    self.heat = (self.heat - 6.0).max(0.0);
                    self.add_xp(80.0);
                    (format!("You stop taking {}'s calls. {} \"evidence\" bags go nowhere. The case is closed.", first, sting), true)
                } else {
                    (format!("\"Oh. Okay.\" {} won't call again unless you ask.", first), true)
                }
            }
            FOOL => {
                n.st = St::Burned;
                self.offers.retain(|o| o.npc != Some(id));
                self.add_xp(80.0);
                if chance(0.7) {
                    self.heat = (self.heat - 15.0).max(0.0);
                    (format!("Tonight the police will raid a warehouse full of garden gnomes. {} is being moved to traffic duty.", name), true)
                } else {
                    self.add_heat(10.0);
                    (format!("{} didn't buy a word of it and wrote all of it down.", name), false)
                }
            }
            DEAL => match self.offer_of(i) {
                Some(k) if self.accept_deal(k) => (format!("\"Pleasure.\" {} is on the way to the meeting spot.", first), true),
                _ => ("That deal is off: not enough stock, or your hands are full.".into(), false),
            },
            _ => ("You nod and walk on.".into(), true),
        }
    }
    /// A client introduces you to someone in a part of town you can't reach yet.
    fn refer(&mut self, i: usize) -> Option<String> {
        let home = self.folk.people[i].home;
        let v: Vec<usize> = (0..self.folk.people.len()).filter(|&j| !self.can_meet(j) && self.folk.people[j].here() && self.folk.people[j].st != St::Burned).collect();
        // the nearest few, so it leads you on step by step
        let mut v: Vec<(i32, usize)> = v.into_iter().map(|j| (cheb(home, self.folk.people[j].home) + gen_range(0, 4), j)).collect();
        v.sort();
        let j = v.get(ri(v.len().min(5)))?.1;
        let from = self.folk.people[i].name.clone();
        let n = &mut self.folk.people[j];
        n.intro = true;
        n.trust = n.trust.max(30.0);
        Some(format!("{} put in a word for you with {}, {} in {}. You can call them any time (Empire > Clients).", from, n.name, art(n.job), n.place()))
    }
}

// what the options on a talk card do
pub const SUPPLY: u8 = 0;
pub const CHECK: u8 = 1;
pub const CHAT: u8 = 2;
pub const BYE: u8 = 3;
pub const GIFT: u8 = 4;
pub const REFER: u8 = 5;
pub const DROP: u8 = 6;
pub const FOOL: u8 = 7;
pub const DEAL: u8 = 8;
pub const HAGGLE: u8 = 9;

/// What `Deal.kind` means, for tags on the board.
pub const DEAL_KINDS: [&str; 6] = ["", "Rush", "Party order", "Regular", "A present", "VIP"];
/// A short tag for an offer: what is special about it, where they live and why they want it.
pub fn deal_note(g: &Game, d: &Deal) -> String {
    let kind = DEAL_KINDS[d.kind.min(5) as usize];
    let who = match d.npc.and_then(|i| g.folk.people.get(i as usize)) {
        Some(n) => format!("{}, {}. {}", n.job, n.place(), n.reason().0),
        None => Game::boss_of(d).map(|f| format!("Gang boss, buying for {}", fname(f))).unwrap_or("Passing through".to_string()),
    };
    if kind.is_empty() { who } else { format!("{}: {}", kind, who) }
}
fn art(job: &str) -> String {
    format!("{} {}", if job.starts_with(['a', 'e', 'i', 'o', 'u']) && !job.starts_with("un") { "an" } else { "a" }, job)
}
fn turn(a: &mut f32, to: f32, k: f32) {
    let mut d = (to - *a).rem_euclid(std::f32::consts::TAU);
    if d > std::f32::consts::PI {
        d -= std::f32::consts::TAU;
    }
    *a += d * k.min(1.0);
}
/// Where someone should be at this hour, and whether they are indoors there.
fn plan(n: &Npc, i: usize, h: f32, t: f32, wet: f32, meeting: bool) -> (Spot, bool) {
    if meeting {
        // on the corner of their block, looking around too much
        return (Spot { a: if n.door.a < 200.0 { 60.0 } else { 340.0 }, ..n.door }, false);
    }
    let j = hsh(i as i32, 5, 1) * 1.6 - 0.8;
    let h = (h + if n.owl { 11.0 } else { 0.0 } + j).rem_euclid(24.0);
    let slot = (t / (26.0 + (i % 7) as f32 * 4.0)) as i32;
    let r = hsh(i as i32, slot, 2);
    // most people wait out bad weather; a few enjoy it
    let hide = wet > 0.45 && hsh(i as i32, 5, 3) < 0.72;
    let drift = |s: Spot| {
        let a = (s.a + [0.0, 0.0, 26.0, -26.0][(r * 3.99) as usize]).clamp(60.0, 340.0);
        let q = Spot { a, ..s };
        if dry(&q) { q } else { s }
    };
    if !(6.6..22.6).contains(&h) {
        (n.door, true)
    } else if h < 8.4 {
        (n.door, hide || r < 0.3)
    } else if h < 16.6 {
        (drift(n.work), hide || r < 0.25)
    } else if h < 20.4 {
        (n.hang, hide)
    } else {
        (n.door, hide || r < 0.4)
    }
}

// ---------- drawing ----------

/// Draw the people in view.
pub fn draw(m: &mut M, g: &Game, wr: Rect, t: f32, lod: u8) {
    let rain = matches!(g.wx.now, WK::Rain | WK::Storm) && g.wx.fall > 0.3;
    m.scenery = true;
    for (i, n) in g.folk.people.iter().enumerate() {
        if n.show < 0.04 || n.x < wr.x - 20.0 || n.x > wr.x + wr.w + 20.0 || n.y < wr.y - 20.0 || n.y > wr.y + wr.h + 60.0 {
            continue;
        }
        let h = areas::lift(n.x, n.y);
        m.alpha = n.show.min(1.0);
        m.drape = true;
        m.disc(n.x, n.y, 6.0, 2.3, Color::new(0.0, 0.0, 0.0, 0.4), true);
        m.drape = false;
        let bob = if n.moving { 0.0 } else { (t * 2.1 + i as f32).sin().max(0.0) * 0.4 };
        let q = scl(&yaw(&at(n.x, n.y, 2.0 + h + bob), n.ang), 0.6);
        let step = Step::new(n.walk, if n.moving { 0.62 } else { 0.0 });
        let wave = if n.emote.0 == 5 && n.emote.1 > 0.0 { Some((t * 9.0).sin()) } else { None };
        person(m, &q, &n.look, step, wave, rain && hsh(i as i32, 5, 4) < 0.7, lod);
        m.alpha = 1.0;
    }
    m.scenery = false;
}

/// One dressed-up person with their feet at `t`, facing +x.
pub fn person(m: &mut M, t: &T, k: &Look, step: impl Into<Step>, wave: Option<f32>, brolly: bool, lod: u8) {
    let walk = step.into();
    let step = walk.s;
    if lod == 0 {
        // far away: four bricks and a hat
        m.b(t, 0.0, 0.0, 0.0, 5.8, 11.0, 13.0, k.pants);
        m.b(t, 0.0, 0.0, 13.0, 6.2, 16.0, 13.0, k.shirt);
        m.b(t, 0.0, 0.0, 26.0, 8.4, 8.4, 9.0, k.skin);
        m.b(t, 0.0, 0.0, 35.0, 9.6, 9.6, 2.6, hat_color(k));
        if brolly {
            m.cone(t, 0.0, 0.0, 46.0, 17.0, 1.0, 7.0, k.shirt, Mat::Plain);
        }
        return;
    }
    let left = match wave {
        Some(w) => 2.6 + w * 0.35,
        None => step * 0.8,
    };
    let right = if brolly { 2.2 } else if matches!(k.prop, 6 | 10) { 0.7 } else { -step * 0.8 };
    let (rh, lh, t) = figure(m, t, &Body { shirt: k.shirt, pants: k.pants, skin: k.skin, sleeve: darken(k.shirt, 0.06), shoe: k.shoe }, &Pose { walk, right, left, ..Default::default() });
    let t = &t;
    let w = c(0xf2efe6);
    match k.prop {
        1 => {
            m.b(&lh, 0.0, 0.0, -9.0, 9.0, 2.6, 6.5, c(0x5a3a20));
            m.b(&lh, 0.0, 0.0, -2.8, 3.0, 1.2, 1.4, c(0x2a1c10));
        }
        2 => {
            m.b(t, -5.4, 0.0, 14.0, 4.6, 9.0, 11.0, lighten(k.pants, 0.25));
            m.b(t, -7.6, 0.0, 15.5, 1.0, 6.0, 4.5, lighten(k.pants, 0.4));
        }
        3 => m.b(t, 3.3, 0.0, 8.0, 0.7, 9.4, 15.0, w),
        4 => {
            // tie and lapels
            m.b(t, 3.3, 0.0, 15.5, 0.6, 2.0, 9.0, c(0xb03038));
            m.b(t, 3.2, 0.0, 23.0, 0.5, 6.0, 2.6, w);
        }
        5 => {
            m.b(t, 0.0, 0.0, 14.5, 6.8, 12.9, 3.0, c(0xf0e040));
            m.b(t, 0.0, 0.0, 20.0, 6.8, 12.9, 2.2, c(0xf0e040));
        }
        6 => m.bar(&rh, (0.0, 0.0, 0.0), (6.0, 0.0, -30.0), 1.2, c(0x8a6a3a), Mat::Plain),
        7 => {
            // guitar on the back
            let q = roll(&mv(t, -5.2, 0.0, 12.0), 0.5);
            m.b(&q, 0.0, 0.0, 0.0, 3.4, 9.0, 11.0, c(0xa0582a));
            m.b(&q, 0.0, 0.0, 11.0, 2.0, 2.4, 13.0, c(0x4a2a16));
        }
        8 => {
            m.b(t, 5.0, -1.8, 31.0, 1.0, 3.2, 2.2, c(0x101216));
            m.b(t, 5.0, 1.8, 31.0, 1.0, 3.2, 2.2, c(0x101216));
        }
        9 => {
            for s in [-1.0, 1.0] {
                m.b(t, 3.3, s * 3.4, 13.0, 0.6, 1.8, 13.0, c(0x4a3420));
            }
        }
        10 => m.b(&rh, 1.0, 0.0, -13.0, 1.6, 1.6, 13.0, c(0x6b4a2a)),
        11 => {
            // camera round the neck
            m.b(t, 4.6, 0.0, 17.0, 2.6, 4.6, 3.2, c(0x202328));
            m.cyl(&pitch(&mv(t, 5.8, 0.0, 18.6), 1.57), 0.0, 0.0, 0.0, 1.3, 1.8, c(0x6a7078));
        }
        _ => {}
    }
    let hc = hat_color(k);
    match k.hat {
        1 => {
            m.cyl(t, 0.0, 0.0, 33.4, 5.3, 2.8, hc);
            m.b(t, 6.0, 0.0, 33.4, 4.4, 7.4, 0.9, darken(hc, 0.2));
        }
        2 | 9 | 10 | 11 => {
            // brimmed: straw, cowboy, ranger, sun hat
            let r = if k.hat == 11 { 10.5 } else { 8.8 };
            m.cyl(t, 0.0, 0.0, 33.6, r, 0.9, hc);
            m.cone(t, 0.0, 0.0, 34.4, 5.4, if k.hat == 10 { 2.6 } else { 4.2 }, 4.2, hc, Mat::Plain);
            m.cyl(t, 0.0, 0.0, 34.4, 5.5, 1.2, darken(hc, 0.4));
        }
        3 => {
            m.cyl(t, 0.0, 0.0, 33.0, 5.9, 2.4, hc);
            m.cone(t, 0.0, 0.0, 35.4, 5.9, 3.4, 2.2, hc, Mat::Plain);
            m.b(t, 5.4, 0.0, 33.0, 3.6, 8.0, 0.9, hc);
        }
        4 => {
            m.cone(t, 0.0, 0.0, 32.6, 5.4, 3.6, 5.0, hc, Mat::Plain);
            m.ball(t, 0.0, 0.0, 38.2, 1.7, lighten(hc, 0.4), Mat::Plain);
        }
        5 => {
            m.cyl(t, 0.0, 0.0, 33.8, 5.0, 3.4, w);
            m.cone(t, 0.0, 0.0, 37.2, 5.2, 6.4, 3.6, w, Mat::Plain);
        }
        6 => {
            m.cyl(t, 0.0, 0.0, 34.0, 7.4, 0.9, c(0x1c1c22));
            m.cyl(t, 0.0, 0.0, 34.9, 4.9, 6.4, c(0x1c1c22));
        }
        7 => {
            m.b(t, -1.2, 0.0, 33.6, 9.2, 10.4, 3.0, k.hair);
            m.b(t, 0.0, 0.0, 36.4, 2.0, 11.6, 1.2, c(0x202328));
            for s in [-1.0, 1.0] {
                m.b(t, 0.0, s * 5.8, 29.6, 3.6, 2.0, 4.6, c(0xe04838));
            }
        }
        12 => {
            // a star's big hair and dark glasses
            m.ball(t, -1.6, 0.0, 35.0, 7.2, k.hair, Mat::Plain);
            m.b(t, 5.0, 0.0, 30.8, 1.2, 8.6, 2.6, c(0x101216));
        }
        _ => {
            m.b(t, -1.2, 0.0, 33.6, 9.2, 10.4, 3.0, k.hair);
            m.b(t, -4.2, 0.0, if k.hat == 8 { 23.0 } else { 28.0 }, 2.4, 10.4, if k.hat == 8 { 11.0 } else { 6.0 }, k.hair);
        }
    }
    if brolly {
        m.b(t, 2.0, 7.0, 24.0, 1.0, 1.0, 22.0, c(0x2a2c32));
        m.cone(t, 1.0, 3.5, 44.0, 17.0, 0.6, 7.0, k.shirt, Mat::Plain);
    }
}
fn hat_color(k: &Look) -> Color {
    match k.hat {
        1 | 4 => darken(k.shirt, 0.15),
        2 => c(0xe0c070),
        3 => c(0xf0b020),
        5 => c(0xf2efe6),
        6 => c(0x1c1c22),
        9 => c(0x7a4a26),
        10 => c(0x6a5a34),
        11 => c(0xf0d8b0),
        _ => k.hair,
    }
}

/// The person drawn under this screen point, if any.
pub fn pick(g: &Game, v: &View, mx: f32, my: f32) -> Option<usize> {
    let mut best: Option<(f32, usize)> = None;
    for (i, n) in g.folk.people.iter().enumerate() {
        if n.show < 0.4 {
            continue;
        }
        let (ax, ay) = v.w2s(n.x, n.y);
        if (ax - mx).abs() > 60.0 || (ay - my).abs() > 90.0 {
            continue;
        }
        // the sign over their head counts too
        let (bx, by) = v.w2sh(n.x, n.y, 34.0);
        let k = (((mx - ax) * (bx - ax) + (my - ay) * (by - ay)) / ((bx - ax).powi(2) + (by - ay).powi(2)).max(1.0)).clamp(0.0, 1.0);
        let d = (mx - ax - (bx - ax) * k).hypot(my - ay - (by - ay) * k);
        if d < 9.0 * v.scale(n.x, n.y) + 4.0 && best.map(|b| d < b.0).unwrap_or(true) {
            best = Some((d, i));
        }
    }
    best.map(|b| b.1)
}

// ---------- who they are ----------

/// A job: name, hat, what they carry, shirt colour (0 any).
pub struct Job(&'static str, u8, u8, u32);

/// Name, job, (hat, carries, shirt), home, reason, favourite product.
type Starter = (&'static str, &'static str, (u8, u8, u32), (i32, i32), &'static str, usize);
const STARTERS: [Starter; 4] = [
    ("Walt Miller", "corn farmer", (2, 9, 0xc84848), (7, 24), "Corn maze", 0),
    ("Dot Hanley", "gas station owner", (1, 0, 0xe07a30), (8, 27), "Night shift", 4),
    ("Big Earl Tubbs", "roadhouse cook", (5, 3, 0x6a6f78), (6, 21), "Chilli contest", 2),
    ("June Pickett", "banjo player", (9, 7, 0x2a8a92), (6, 21), "Stage fright", 7),
];

const CORE: &[Job] = &[Job("banker", 0, 4, 0x2c3a5a), Job("stock trader", 0, 1, 0x3a3f48), Job("tower window cleaner", 3, 5, 0x3f78c8), Job("tax lawyer", 0, 1, 0x24262e), Job("hotel doorman", 6, 0, 0x8a2430), Job("coffee cart owner", 1, 3, 0), Job("news anchor", 0, 4, 0x4a5a9a), Job("lift mechanic", 3, 0, 0x4a6a8a), Job("retired general", 10, 10, 0x4a5a3a), Job("office temp", 0, 1, 0), Job("app designer", 7, 2, 0)];
const NEON: &[Job] = &[Job("dancer", 8, 0, 0xff4db0), Job("card dealer", 0, 4, 0x1f1f26), Job("nightclub DJ", 7, 0, 0x6a3ad0), Job("bouncer", 0, 8, 0x1c1c22), Job("wedding singer", 0, 4, 0xe8d060), Job("neon sign repairer", 3, 5, 0x3f78c8), Job("magician", 6, 0, 0x5a2a8a), Job("taxi driver", 1, 0, 0xe0b030), Job("cocktail inventor", 0, 3, 0xe07a9a), Job("slot machine tester", 0, 0, 0)];
const LANTERN: &[Job] = &[Job("noodle cook", 5, 3, 0xe8e4da), Job("lantern maker", 0, 3, 0xc83a30), Job("tea shop owner", 0, 3, 0x46a070), Job("night market seller", 2, 3, 0), Job("dumpling champion", 5, 3, 0xd8a040), Job("fortune teller", 8, 0, 0x6a3a8a), Job("kite builder", 0, 2, 0x4ab0d8), Job("scooter courier", 3, 2, 0xe05a30)];
const OLD: &[Job] = &[Job("clock tower keeper", 6, 10, 0x4a3a2a), Job("bookshop owner", 0, 3, 0x6a5840), Job("cafe poet", 4, 2, 0x24262e), Job("antique dealer", 6, 4, 0x6a4a5a), Job("street painter", 4, 3, 0xe8e4da), Job("violin teacher", 0, 7, 0x2a4a5a), Job("tour guide", 1, 11, 0xd84a3a), Job("retired opera singer", 11, 10, 0xb04a7a), Job("baker", 5, 3, 0xf0e8d8)];
const CAMPUS: &[Job] = &[Job("university student", 0, 2, 0), Job("maths professor", 0, 1, 0x6a5840), Job("student drummer", 7, 2, 0x1f1f26), Job("chess club president", 0, 2, 0x4a5a9a), Job("lab assistant", 0, 0, 0xf2efe6), Job("philosophy student", 4, 2, 0x3a3f48), Job("library night guard", 1, 0, 0x2c3a5a), Job("rowing coach", 1, 0, 0x3f78c8), Job("exchange student", 0, 2, 0)];
const IRON: &[Job] = &[Job("welder", 3, 9, 0x6a5040), Job("crane operator", 3, 5, 0), Job("steel mill worker", 3, 5, 0x4a5058), Job("forklift racer", 3, 5, 0x3f78c8), Job("boiler inspector", 1, 1, 0x4a6a4a), Job("night shift foreman", 3, 0, 0xe8e4da), Job("scrap sculptor", 0, 9, 0x8a5a3a), Job("canteen cook", 5, 3, 0xe8e4da)];
const DOCKS: &[Job] = &[Job("dockhand", 4, 5, 0x2f3a58), Job("sailor on leave", 1, 2, 0xf2efe6), Job("tugboat captain", 6, 0, 0x1f2a48), Job("customs clerk", 1, 1, 0x3a5068), Job("container stacker", 3, 5, 0), Job("fishmonger", 2, 3, 0x4ab0a0), Job("knot teacher", 4, 0, 0x8a3a2a), Job("lighthouse painter", 0, 9, 0xd84a3a)];
const SUBURB: &[Job] = &[Job("bored parent", 0, 0, 0), Job("lawn care fanatic", 2, 0, 0x46a070), Job("driving instructor", 1, 0, 0x3f78c8), Job("piano teacher", 8, 0, 0x8a5ac0), Job("dog groomer", 0, 3, 0xe07a9a), Job("neighbourhood watch captain", 1, 11, 0x4a5a3a), Job("swim coach", 1, 0, 0x4ab0d8), Job("retired postman", 1, 10, 0x2f4a78), Job("garden gnome collector", 4, 9, 0xc84848), Job("dentist", 0, 4, 0xe8f0f0)];
const VILLAS: &[Job] = &[Job("plastic surgeon", 0, 8, 0xe8e4da), Job("art collector", 6, 4, 0x24262e), Job("yacht salesman", 1, 8, 0xf2efe6), Job("retired pop star", 11, 8, 0xe04a9a), Job("butler", 0, 4, 0x1c1c22), Job("pool cleaner", 1, 0, 0x4ab0d8), Job("perfume heiress", 11, 8, 0xd8a0c0), Job("golf champion", 1, 0, 0x46a070), Job("horse trainer", 9, 9, 0x8a5a3a)];
const BRICK: &[Job] = &[Job("street ball coach", 1, 0, 0xe05a30), Job("barber", 0, 3, 0xe8e4da), Job("bus driver", 1, 4, 0x3f78c8), Job("rapper", 1, 8, 0), Job("laundromat philosopher", 0, 0, 0x8a5ac0), Job("sneaker seller", 1, 2, 0), Job("pigeon keeper", 4, 0, 0x6a6f78), Job("mural artist", 0, 9, 0xd8a040), Job("corner shop owner", 0, 3, 0x46a070), Job("night nurse", 0, 0, 0x7ac8d8)];
const HAMLET_JOBS: [&[Job]; 14] = [
    &[Job("scarecrow designer", 2, 9, 0xd8a040), Job("egg collector", 11, 9, 0xe07a9a), Job("tractor mechanic", 1, 9, 0x3f78c8)],
    &[Job("trucker", 1, 0, 0xc84848), Job("snack tester", 0, 0, 0), Job("windshield washer", 1, 3, 0x46a070)],
    &[Job("bartender", 0, 3, 0x24262e), Job("pool shark", 9, 0, 0x5a3a20), Job("biker granny", 0, 8, 0x1c1c22)],
    &[Job("projectionist", 0, 0, 0x4a3a6a), Job("popcorn maker", 5, 3, 0xe04838), Job("stunt driver", 3, 8, 0xe8e4da)],
    &[Job("rail worker", 3, 5, 0x4a5058), Job("train spotter", 1, 11, 0x4a6a4a), Job("hobo chef", 4, 3, 0x6a5840)],
    &[Job("boat builder", 2, 9, 0x3f78c8), Job("swan boat captain", 6, 0, 0xf2efe6), Job("fisherman", 2, 6, 0x4a6a4a)],
    &[Job("water tower guard", 1, 0, 0x2c3a5a), Job("beekeeper", 11, 3, 0xe8e4da), Job("village mayor", 6, 10, 0x24262e)],
    &[Job("lumberjack", 4, 9, 0xc84848), Job("chainsaw sculptor", 3, 9, 0x6a5840), Job("mill worker", 3, 5, 0)],
    &[Job("fisherman", 2, 6, 0xe0b030), Job("oyster diver", 0, 0, 0x24262e), Job("net mender", 4, 3, 0x3a5068)],
    &[Job("caravan DJ", 7, 0, 0x8a5ac0), Job("retired wrestler", 0, 8, 0xe04838), Job("fairy light collector", 8, 0, 0xe07a9a)],
    &[Job("long haul trucker", 1, 0, 0x3f78c8), Job("diner waitress", 8, 3, 0x7ac8d8), Job("tyre salesman", 1, 4, 0)],
    &[Job("dirt track racer", 3, 0, 0xe05a30), Job("pit crew mechanic", 1, 9, 0x2a8a92), Job("race announcer", 6, 0, 0xe8d060)],
    &[Job("gold prospector", 9, 9, 0x8a5a3a), Job("ghost tour guide", 6, 0, 0x4a3a6a), Job("park ranger", 10, 0, 0x6a7a4a)],
    &[Job("beach bum", 2, 8, 0xe0a030), Job("surf teacher", 0, 0, 0x4ab0d8), Job("coconut seller", 2, 3, 0x46a070)],
];
/// Big names who drop by. All made up.
const STARS: [(&str, &str); 7] = [("Vanna Sterling", "movie star"), ("Chip Rivers", "action hero"), ("Lola Fontaine", "opera diva"), ("Baz Thunder", "rock legend"), ("Prince Olaf of Smallia", "minor royalty"), ("Mimi Dazzle", "talk show queen"), ("Coach Hammer", "three-time champion")];

const FIRST: [&str; 92] = [
    "Ada", "Amir", "Ana", "Arlo", "Astrid", "Bea", "Benji", "Bo", "Bruna", "Cal", "Carmen", "Cedric", "Chika", "Clem", "Cora", "Dalia", "Dario", "Dev", "Dina", "Edgar", "Elif", "Enzo", "Esme", "Ezra", "Faye", "Felix", "Fern", "Finn", "Gita", "Gus", "Hana", "Hank", "Hector", "Hilda", "Ida", "Igor", "Imani", "Ines", "Ivo", "Jada", "Jonas", "Jun", "Kaya", "Kofi", "Lars", "Leila", "Leo", "Lin", "Lou", "Luz", "Mabel", "Magnus", "Marta", "Mei", "Milo", "Mina", "Nadia", "Nico", "Noor", "Olga", "Omar", "Otto", "Pablo", "Pearl", "Petra", "Priya", "Quentin", "Rafa", "Reba", "Remy", "Rosa", "Rufus", "Sana", "Selma", "Seth", "Sol", "Stella", "Sven", "Tariq", "Tess", "Tomas", "Uma", "Vera", "Viggo", "Wanda", "Wes", "Xenia", "Yara", "Yusuf", "Zane", "Zelda", "Zoltan",
];
const LAST: [&str; 84] = [
    "Abbot", "Adeyemi", "Alder", "Archer", "Ashby", "Bakshi", "Barlow", "Bell", "Birch", "Bloom", "Bramble", "Brook", "Cardoso", "Chandra", "Clay", "Cobb", "Costa", "Crane", "Cruz", "Dahl", "Dale", "Demir", "Diaz", "Drake", "Eklund", "Ellis", "Farrow", "Fenn", "Finch", "Flores", "Fontana", "Frost", "Garza", "Gill", "Grady", "Grant", "Haddad", "Hale", "Hart", "Hayashi", "Heron", "Holt", "Ibarra", "Iyer", "Jansen", "Kaminski", "Keita", "Kim", "Knox", "Kowal", "Lark", "Lopez", "Lund", "Marsh", "Mbeki", "Mendez", "Moss", "Nakano", "Nash", "Novak", "Okafor", "Olsen", "Park", "Penn", "Pereira", "Pike", "Quist", "Ramos", "Reed", "Rossi", "Sato", "Shaw", "Silva", "Singh", "Stone", "Tanaka", "Thorn", "Tran", "Vance", "Vega", "Wolfe", "Yates", "Yilmaz", "Zeller",
];
/// Personalities and how they greet you.
pub const MOODS: [(&str, [&str; 3]); 9] = [
    ("Cheerful", ["Hey hey! What a day!", "Oh, hello you!", "Look who it is!"]),
    ("Nervous", ["Is it safe to talk here?", "Oh! You scared me.", "Okay. Act natural. Hello."]),
    ("Grumpy", ["What.", "Make it quick.", "You're standing in my light."]),
    ("Chatty", ["Perfect timing, I was just telling this lamp post about you.", "Do you have a minute? Say yes.", "So! Where do I start?"]),
    ("Posh", ["Good day. One simply must be discreet.", "Ah. You must be the supplier.", "Charmed, I'm sure."]),
    ("Dreamy", ["Did you see that cloud? It looked like Tuesday.", "Mmm? Oh. Hi.", "I had a dream about this corner."]),
    ("Blunt", ["Let's talk business.", "I heard you sell. I buy.", "No small talk. Fine, hi."]),
    ("Dramatic", ["At last! My hour of need!", "Fate brought you here.", "You find me at my lowest. Well, second lowest."]),
    ("Shy", ["Um. Hello.", "Sorry. Is this a bad time?", "You can say no. People do."]),
];
/// What gives an undercover cop away, dropped into the first talk.
const TELLS: [&str; 6] = [
    "(Work clothes, ten years old. Shoes, straight out of the box.)",
    "How much of it, exactly? And who else works for you? First and last names are fine.",
    "(The same grey van is parked behind them again. Its window just closed.)",
    "Long day of work, doing the things we do at my job. You know. The job things.",
    "I am a normal person and I enjoy normal activities.",
    "(A thin wire curls out from behind one ear.)",
];
const COP_SMALL: [&str; 6] = [
    "You both look at their shoes. Not a scratch on them. \"I walk very carefully,\" they say.",
    "\"Nice weather. Where do you keep the goods? Just making conversation.\"",
    "They wave at a grey van across the street. The van flashes its lights. \"Friend of mine,\" they say.",
    "You ask how work is. They look at their hand, where something is written, and say \"busy\".",
    "\"Could you repeat that, a bit louder, toward my jacket?\"",
    "They touch their ear and say \"copy that\". Then they say it was a cough.",
];
const SMALL: [&str; 20] = [
    "They show you eleven photos of the same cat.",
    "They tell you about a cousin who once won a boat and has been scared of water ever since.",
    "You learn a lot about parking permits.",
    "They have a theory that pigeons run the bus company. It holds up better than you'd like.",
    "\"My neighbour sings. Badly. At four. In the morning.\"",
    "They teach you a handshake with nine steps. You remember four.",
    "\"I used to be tall,\" they say, and leave it there.",
    "They swear the river glows on Thursdays.",
    "You talk about soup for ten minutes. Good talk.",
    "\"Do you ever miss a place you've never been?\" You both look at the traffic.",
    "They recommend a bench. It's a very good bench, apparently.",
    "They ask what you do. You say \"sales\". They nod for a long time.",
    "\"My grandmother ran a card game for forty years. She'd like you.\"",
    "They are saving up for a hot air balloon. They have the basket.",
    "You both agree the new traffic light is too smug.",
    "They once shook hands with a mayor. Not this one. A better one.",
    "\"If you hear an accordion after midnight, that's me. Sorry in advance.\"",
    "They give you half a sandwich. It is an excellent half.",
    "They tell you a secret about the clock tower. It's five minutes fast on purpose.",
    "\"People think I'm lucky. I just say yes a lot.\"",
];
const QUIRKS: [&str; 10] = ["two cats and no secrets", "a library card and a clean record", "an overdue gym membership", "seven ukuleles", "a very proud mother", "a mortgage and a bad knee", "a prize-winning pumpkin", "an ex who still calls", "one parking ticket from years ago", "a shed they won't talk about, full of model trains"];
const RUMORS: [&str; 12] = [
    "Street talk: the noodle place in Lantern Row has a second, better noodle place behind it.",
    "Street talk: somebody painted a moustache on the mayor's statue. It suits him.",
    "Street talk: a goat got on the number 9 bus and paid.",
    "Street talk: people in Silver Heights pay double if you ring the back door.",
    "Street talk: the clock in the Old Quarter stopped, and nobody was late for once.",
    "Street talk: undercover cops never remember their own backstory twice.",
    "Street talk: a loyal client is worth more than ten strangers.",
    "Street talk: the swamp was glowing again last night.",
    "Street talk: if somebody seems off, have them looked into before you sell.",
    "Street talk: dockhands bet a whole crate of oranges on the swan boat race.",
    "Street talk: University Hill runs out of coffee every finals week.",
    "Street talk: a famous face checked in downtown under the name Mister Person.",
];

/// Why someone wants what you sell: short tag, what they say, who fits (0 anyone, 1 city, 2 country, 3 only the area kind).
pub struct Why(pub &'static str, pub &'static str, u8, AK);
const fn w(tag: &'static str, s: &'static str, who: u8) -> Why {
    Why(tag, s, who, AK::Core)
}
const fn wa(tag: &'static str, s: &'static str, k: AK) -> Why {
    Why(tag, s, 3, k)
}
pub const WHY: [Why; 86] = [
    w("Corn maze", "I built a corn maze and got lost in it for two days. I need something for the nerves before we open.", 2),
    w("Night shift", "I work nights and my eyelids file complaints. Help me make it to sunrise.", 0),
    w("Chilli contest", "The chilli cook-off is Sunday and my secret ingredient ran out on me. So did my confidence.", 2),
    w("Stage fright", "I play beautifully. At home. In the dark. There's a crowd on Friday.", 0),
    w("Sister's wedding", "My sister is getting married and I'm seated between both of my exes.", 0),
    w("Broken heart", "She left. She took the dog, the van and the good spoon. I'd like one quiet evening.", 0),
    w("Impress the neighbours", "The neighbours got a fountain. I want my garden party to make them forget the word fountain.", 0),
    w("Courage to sing", "Karaoke is on Thursday. I've been practising one song for nine years.", 0),
    w("Science project", "It's for science. Citizen science. I have a clipboard and everything.", 0),
    w("Old back", "Thirty years at the mill and my back tells the weather. I'd like it to talk about something else.", 0),
    w("Family reunion", "Forty relatives are coming. In one house. With one bathroom.", 0),
    w("First date", "I have a date on Saturday, my first in eleven years. I ironed a shirt already.", 0),
    w("Birthday surprise", "My best friend turns fifty and swears they've seen everything. Prove them wrong.", 0),
    w("Poker night", "I host poker night. If the snacks are better than my cards, nobody notices that I'm losing.", 0),
    w("Can't sleep", "I haven't slept since the new train timetable. I count sheep and they've started counting me.", 0),
    w("Writing a novel", "I'm on page three of my novel. I've been on page three since spring.", 0),
    w("Moving house", "I'm moving on Sunday and I promised my friends something better than pizza.", 0),
    w("Mother-in-law", "My mother-in-law is staying for a month. She brought her own curtains.", 0),
    w("Class reunion", "The class reunion is coming and I told everyone I own a helicopter.", 0),
    w("Lost a bet", "I lost a bet and have to dance on a table. I want to at least enjoy it.", 0),
    w("New hobby", "My doctor said to get a hobby. He didn't say which one.", 0),
    w("Quiet the parrot", "My parrot learned my ringtone. I need to be calm about it before I do something.", 0),
    w("Marathon", "I signed up for a marathon to impress someone. They moved away. The race didn't.", 0),
    w("Retirement party", "My boss retires on Friday. We've all waited for this and want to celebrate properly.", 0),
    w("Truce with the ex", "My ex and I share a boat. We need one afternoon without shouting.", 0),
    w("Feeling old", "Someone gave me their seat on the bus today. I'd like to feel twenty-five again, for an evening.", 0),
    w("Garage band", "My garage band has one fan and he's getting bored.", 0),
    w("Grandpa's recipe", "Grandpa left me a recipe with one word I can't read. I'm working through the options.", 0),
    w("Haunted flat", "My flat is haunted. The ghost is fine, honestly, but we both need to unwind.", 0),
    w("Apology gift", "I backed over my brother's mailbox. Again. Flowers won't cover it this time.", 0),
    w("Big promotion", "I got promoted and I don't know what my job is any more. Everyone calls me sir.", 1),
    w("Rent party", "Rent is due, so I'm throwing a party with a door fee. The party has to be good.", 1),
    w("Loud upstairs", "The man upstairs has taken up tap dancing. At my age you learn to float above it.", 1),
    w("Art opening", "My first gallery opening. The paintings are bad, so the evening has to be great.", 1),
    w("Rush hour", "I sit in traffic four hours a day. I know every song on the radio and I hate them all.", 1),
    w("Speed dating", "I'm hosting speed dating. Nobody is talking. Nobody. Please hurry.", 1),
    w("Rooftop party", "We finally got the key to the roof. It's now or never.", 1),
    w("Double shift", "Two jobs, one me. I need the second half of me to show up.", 1),
    w("Film night", "I'm showing a seven hour film without subtitles. People need support.", 1),
    w("Lift music", "They put the same song in every lift in my building. I hear it when I close my eyes.", 1),
    w("Harvest", "Harvest is late, the tractor is sulking and I've been up since three.", 2),
    w("Barn dance", "The barn dance is on Saturday. Last year it ended at nine. Never again.", 2),
    w("Long winter", "Winters are long out here. There's me, a stove and a cow with opinions.", 2),
    w("County fair", "My pumpkin takes second place every year. This year I want to be happy with second.", 2),
    w("Rooster trouble", "The rooster starts at four. I want us both to relax.", 2),
    w("Long haul", "Eleven hundred miles to go and the radio only gets one station. It's a sermon.", 2),
    w("Seen some lights", "I saw lights over the field. Nobody believes me. I'd like to see them again, or never.", 2),
    w("Old wounds", "The knee says rain, the shoulder says snow. I'd like them both to shut up.", 2),
    w("Quarterly results", "Quarterly results are on Monday. They are bad, and I have to say them with a smile.", 3),
    wa("Board meeting", "The board meets at eight. Six people who all hate each other, and me with the slides.", AK::Core),
    wa("Merger", "We're merging with a company I called a circus on television. I need to be very relaxed.", AK::Core),
    wa("Corner office", "I finally got the corner office. The plants in it are dying and so am I.", AK::Core),
    wa("Last set", "I dance till five and then I have to look fresh for the brunch show.", AK::Neon),
    wa("Losing streak", "I've lost thirty-one hands in a row. They're going to name a table after me.", AK::Neon),
    wa("New Year's plans", "I plan the wildest night of the year. Every night. My calendar is broken.", AK::Neon),
    wa("Festival food", "Lantern festival is coming: nine hundred bowls, two hands.", AK::Lantern),
    wa("Dumpling record", "I'm going for the dumpling record. One hundred and forty. My jaw needs to not care.", AK::Lantern),
    wa("Bad fortune", "My own fortune cookie said \"no comment\". I need cheering up.", AK::Lantern),
    wa("Writer's block", "The poem needs one more line. It has needed one more line since autumn.", AK::Old),
    wa("Clock bells", "I live under the clock tower. Every hour, friend. Every single hour.", AK::Old),
    wa("Encore", "One last concert before my voice retires. I want the back row to cry.", AK::Old),
    wa("Finals week", "It's finals week at the university. I read the whole library and remember a drawing of a horse.", AK::Campus),
    wa("Band tour", "We're touring four cities in a van with one seat. The drummer hums.", AK::Campus),
    wa("Thesis", "My thesis is due. It's four hundred pages on spoons. I've started to hear them.", AK::Campus),
    wa("Freshers' ball", "I'm organising the ball. Three hundred people, and the only thing booked is a balloon.", AK::Campus),
    wa("Furnace heat", "It's fifty degrees next to the furnace. After work I want to feel like a cold lake.", AK::Iron),
    wa("Night whistle", "The factory whistle blows at two, four and six. My dreams have a whistle in them now.", AK::Iron),
    wa("Crew party", "No accidents for a hundred days. The crew earned a proper party.", AK::Iron),
    wa("Shore leave", "Three days on land after five months at sea. I plan to remember none of the boat.", AK::Docks),
    wa("Seasick", "I'm a sailor who gets seasick. Please don't tell the others.", AK::Docks),
    wa("Card debts", "I owe the whole night crew a round of something good.", AK::Docks),
    wa("Book club", "Our book club hasn't opened a book in six years. We'd like to keep it that way.", AK::Suburb),
    wa("Lawn war", "The man across the street measures my grass. I need to become a calmer person.", AK::Suburb),
    wa("Kids are at camp", "The kids are at camp for one week. One week! We've got a list.", AK::Suburb),
    wa("Barbecue season", "I've got twenty-two people, one grill and a brother-in-law who gives speeches.", AK::Suburb),
    wa("Yacht party", "The party is on the yacht, the yacht is in the pool. Don't ask, just deliver.", AK::Villas),
    wa("Divorce number four", "I'm celebrating my fourth divorce. The cake has four little doors.", AK::Villas),
    wa("Secret painting", "I bought a painting that might be stolen. I'd like to stop thinking about that.", AK::Villas),
    wa("Charity gala", "It's a gala for shy horses. The guests are richer than they are interesting.", AK::Villas),
    wa("Block party", "Block party this weekend. Our block. Everybody's grandma is coming.", AK::Brick),
    wa("Mixtape", "I'm finishing my mixtape. Eleven tracks done, and the twelfth one hates me.", AK::Brick),
    wa("Championship", "We made the street ball final. Whatever happens, we party after.", AK::Brick),
    wa("Noisy pigeons", "I've got forty pigeons and one of them is a bad influence.", AK::Brick),
    w("Learning to paint", "I paint sunsets. They all come out as eggs. I'd like to see what I'm missing.", 0),
    w("Anniversary", "Thirty years married and we ran out of things to say in year four. We'd like to giggle again.", 0),
    w("Grandma asked", "It's for my grandma. She's ninety-one and nobody says no to her.", 0),
];

// ---------- self check (LL_FOLK=1) ----------

/// Plays through meeting people, deals, a sting and a building in town. Says "folk ok" if it all holds.
pub fn check() -> Result<(), String> {
    let ensure = |ok: bool, what: &str| if ok { Ok(()) } else { Err(what.to_string()) };
    macroquad::rand::srand(11);
    let mut g = Game::new(Diff::Easy);
    let f = &g.folk;
    let cops = f.people.iter().filter(|n| n.cop).count();
    println!("people {}, undercover {}, clients at the start {}, offers {}", f.people.len(), cops, g.n_clients(), g.offers.len());
    ensure((130..=170).contains(&f.people.len()), "about 150 people")?;
    ensure((6..=32).contains(&cops), "about one in ten undercover")?;
    ensure(g.n_clients() == 4 && g.offers.len() >= 3, "four clients and three offers at the start")?;
    let mut names: Vec<&String> = f.people.iter().map(|n| &n.name).collect();
    names.sort();
    names.dedup();
    ensure(names.len() == f.people.len(), "every name is unique")?;
    ensure(f.people.iter().all(|n| !(n.starter && n.cop)), "friends at the start are no cops")?;
    let calm = |g: &mut Game, secs: f32| {
        let end = g.t + secs;
        while g.t < end {
            g.step(1.0 / 20.0);
            g.decision = None;
            g.over = 0;
            g.v8.cines.clear();
        }
    };
    // a full day: nobody ends up in the river or far from the streets, most are out by day, few at night
    let (mut wet, mut seen, mut day, mut night) = (0, 0, 0, 0);
    for k in 0..36 {
        calm(&mut g, 10.0);
        for n in g.folk.people.iter().filter(|n| n.show > 0.5) {
            seen += 1;
            wet += (areas::lift(n.x, n.y) < 0.0) as i32;
        }
        let out = g.folk.people.iter().filter(|n| n.show > 0.5).count();
        if k == 1 { day = out }
        if k == 14 { night = out }
    }
    println!("a day: {seen} sightings, {wet} in the water, {day} out by day, {night} at midnight");
    ensure(wet * 100 < seen, "people stay out of the water")?;
    ensure(day > night, "people sleep at night")?;
    // out of reach, then in reach once land is bought
    let far = g.folk.people.iter().position(|n| n.here() && !n.near && !n.client() && !n.intro && !n.cop && areas::is_city(n.home.0, n.home.1) && areas::usable(n.home.0, n.home.1) > 0.8).ok_or("nobody lives in the city")?;
    ensure(!g.talk_to(far), "you can't talk to people far away")?;
    let home = g.folk.people[far].home;
    let known = g.folk.met_areas.iter().filter(|m| **m).count();
    g.land[idx((home.0 - 1, home.1))] = 0;
    calm(&mut g, 6.0);
    ensure(g.folk.met_areas.iter().filter(|m| **m).count() > known, "a new area was discovered")?;
    // make someone a client
    ensure(g.talk_to(far), "you can talk to people near your land")?;
    ensure(g.decision.as_ref().is_some_and(|d| d.tag == 2 && d.opts.len() >= 3), "the talk card is up")?;
    g.decide(0);
    g.decision = None;
    ensure(g.folk.people[far].client(), "they became a client")?;
    // a deal with them: pay arrives and trust grows
    let run = |g: &mut Game, i: usize| -> Result<(f32, f32), String> {
        g.stock.iter_mut().for_each(|s| *s = 5000.0);
        g.active.clear();
        g.offers.retain(|o| o.npc != Some(i as u16));
        let d = g.client_offer(i, 0, 0);
        let pay = d.pay;
        g.offers.insert(0, d);
        g.dirty = 100000.0;
        let done = g.deals_done;
        if !g.accept_deal(0) {
            return Err("the deal was not accepted".into());
        }
        g.active[0].t = g.active[0].dur;
        let before = g.dirty;
        g.step(1.0 / 60.0);
        g.decision = None;
        Ok((if g.deals_done > done { pay } else { 0.0 }, g.dirty - before))
    };
    let trust = g.folk.people[far].trust;
    let (pay, got) = run(&mut g, far)?;
    println!("a deal with {} paid ${pay:.0}, trust {trust:.0} -> {:.0}", g.folk.people[far].name, g.folk.people[far].trust);
    ensure(pay > 0.0 && got > pay * 0.9 && g.folk.people[far].trust > trust, "the deal paid and trust grew")?;
    // selling to an undercover cop: fine at first, then the trap closes
    let cop = g.folk.people.iter().position(|n| n.cop && n.here()).ok_or("no undercover cops")?;
    g.folk.people[cop].intro = true;
    ensure(g.talk_to(cop), "the cop will talk")?;
    g.decide(0);
    g.decision = None;
    let mut fine = 0;
    while g.folk.busts == 0 && fine < 6 {
        let (pay, got) = run(&mut g, cop)?;
        if pay > 0.0 && got > 0.0 {
            fine += 1;
        }
    }
    println!("sting: {fine} normal deals, then a bust. Heat {:.0}", g.heat);
    ensure(fine == STING_DEALS as i32 && g.folk.busts == 1 && g.folk.people[cop].st == St::Burned, "the sting ends in a bust")?;
    ensure(g.heat > 20.0, "a bust brings heat")?;
    // looking into someone finds the cop in time
    let cop2 = g.folk.people.iter().position(|n| n.cop && n.here()).ok_or("only one undercover cop")?;
    g.folk.people[cop2].intro = true;
    g.cash[0] = 1.0e6;
    ensure(g.talk_to(cop2), "the second cop will talk")?;
    g.decide(1);
    g.decision = None;
    ensure(g.folk.people[cop2].checked, "looking into them works")?;
    // buy a block people live on and build there
    let b = (0..LN * LN)
        .map(|i| ((i % LN) as i32, (i / LN) as i32))
        .find(|&b| areas::is_city(b.0, b.1) && !g.residents(b.0, b.1).is_empty() && areas::usable(b.0, b.1) > 0.9 && g.land_claim(b.0 as usize, b.1 as usize).is_none() && b.0 > 0)
        .ok_or("no lived-in block to buy")?;
    let note = g.block_note(b.0, b.1).ok_or("no warning about residents")?;
    println!("{note}");
    g.land[idx((b.0 - 1, b.1))] = 0;
    g.cash[0] = 1.0e7;
    ensure(g.buy_land(b.0 as usize, b.1 as usize), "the block can be bought")?;
    calm(&mut g, 2.5);
    ensure(!g.residents(b.0, b.1).is_empty(), "people stay until you build")?;
    let (x, y) = ((b.0 as f32 + 0.5) * ROAD, (b.1 as f32 + 0.5) * ROAD);
    g.add_b(BT::Lab(0), 0, x, y, true);
    calm(&mut g, 2.5);
    ensure(g.residents(b.0, b.1).is_empty() && g.folk.displaced > 0, "building there moved them out")?;
    ensure(g.folk.taken[idx(b)] == 2, "the block counts as built on")?;
    // ten minutes with offers always on the board, talking to everyone who comes along
    let mut low = 99;
    let mut talks = 0;
    let mut bosses = 0;
    let t0 = std::time::Instant::now();
    for k in 0..600 {
        calm(&mut g, 1.0);
        low = low.min(g.offers.len());
        bosses += g.offers.iter().any(|d| Game::boss_of(d).is_some()) as usize;
        if k % 5 == 0 {
            let i = ri(g.folk.people.len());
            if g.talk_to(i) {
                talks += 1;
                let n = g.decision.as_ref().unwrap().opts.len();
                g.decide(ri(n));
                g.decide(0);
            }
            g.decision = None;
        }
        ensure(g.offers.iter().all(|o| o.qty > 0.0 && o.pay > 0.0 && o.npc.map(|i| (i as usize) < g.folk.people.len()).unwrap_or(true)), "offers make sense")?;
    }
    println!("10 minutes: never fewer than {low} offers, {talks} talks, {} clients, {} areas, {:.1} s to run", g.n_clients(), g.folk.met_areas.iter().filter(|m| **m).count(), t0.elapsed().as_secs_f32());
    ensure(low >= 3, "always three offers")?;
    println!("a gang boss was on the board {} percent of the time", bosses / 6);
    ensure((60..480).contains(&bosses), "bosses come by, but clients are most of the business")?;
    // what the people alone cost per step
    let t0 = std::time::Instant::now();
    for _ in 0..2000 {
        g.step_folk(1.0 / 60.0);
    }
    println!("step_folk: {:.3} ms", t0.elapsed().as_secs_f32() / 2.0);
    Ok(())
}

// ---------- saving (see save.rs) ----------
save_enum!(St { Stranger = 0, Known = 1, Client = 2, Loyal = 3, Burned = 4, Moved = 5, Gone = 6 });
save_struct!(Look { shirt, pants, skin, hair, shoe, hat, prop });
save_struct!(Spot { b, s, a });
save_struct!(Npc { name, job, area, home, look, mood, why, fav, told, st, trust, cop, tell, checked, met, near, intro, starter, vip, deals, spent, regular, order_t, chat_t, ref_t, rest, raw, x, y, ang, show, walk, moving, at, path, door, work, hang, owl, speed, seed, emote });
save_struct!(Folk { people, taken, met_areas, talk, displaced, made, busts, moles, reach, news, tick, news_t, perk_t, rumor_t, new_t, vip_t });
