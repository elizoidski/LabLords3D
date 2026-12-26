//! Simulation: economy, units and their combat AI, turf, fog of war and the rival-gang AI.
use crate::defs::*;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::collections::HashMap;

/// Crew who just went down, for the drawing only (not in the saved game).
pub struct Fallen {
    pub ut: UT,
    pub f: usize,
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub ang: f32,
    pub t: f32,
}
pub static FALLEN: std::sync::Mutex<Vec<Fallen>> = std::sync::Mutex::new(Vec::new());
/// Burn marks and rubble where buildings fell: (x, y, size, game time). Looks only, no gameplay.
pub static SCARS: std::sync::Mutex<Vec<(f32, f32, f32, f32)>> = std::sync::Mutex::new(Vec::new());

#[path = "v7.rs"]
mod v7;
pub use v7::*;
#[path = "v8.rs"]
mod v8;
pub use v8::*;
#[path = "v9.rs"]
mod v9;
pub use v9::*;
#[path = "v10.rs"]
mod v10;
pub use v10::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    B(BT),
    U(UT),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Order {
    None,
    Move(f32, f32),
    AMove(f32, f32),
    Atk(u32),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Role {
    Guard,
    Raid,
    Turf,
}

#[derive(Clone, Debug)]
pub struct Ent {
    pub id: u32,
    pub kind: Kind,
    pub f: usize,
    pub x: f32,
    pub y: f32,
    pub hp: f32,
    pub mhp: f32,
    pub lvl: u8,
    pub done: bool,
    pub prog: f32,
    pub q: Vec<UT>,
    pub qt: f32,
    pub cd: f32,
    pub ang: f32,
    pub hit_t: f32,
    pub rally: Option<Vec2>,
    pub order: Order,
    pub tg: u32,
    pub scan: f32,
    pub ax: f32,
    pub ay: f32,
    pub role: Role,
    pub acd: f32,
    pub killer: Option<usize>,
    pub killer_id: u32,
    pub walk: f32,
    pub flash: f32,
    pub swing: f32,
    pub kills: i32,
    pub retreat: bool,
    /// hold position: fight only what comes into range
    pub hold: bool,
    /// fronts: security level and seconds left shut down by a police raid
    pub sec: u8,
    pub shut: f32,
    /// mixing labs: which blend they make
    pub recipe: u8,
    /// labs: bought boosts, one bit per BOOSTS entry
    pub boosts: u8,
    /// crew away on a covert op: ignore player orders
    pub op: bool,
    /// which way this walker last went round an obstacle (-1, 0, 1)
    pub side: f32,
    /// how far this one had walked when `separate` last looked
    walked: f32,
}

impl Ent {
    pub fn bt(&self) -> Option<BT> {
        if let Kind::B(b) = self.kind { Some(b) } else { None }
    }
    pub fn ut(&self) -> Option<UT> {
        if let Kind::U(u) = self.kind { Some(u) } else { None }
    }
    pub fn is_b(&self) -> bool {
        matches!(self.kind, Kind::B(_))
    }
    pub fn rad(&self) -> f32 {
        match self.kind {
            Kind::B(b) => b.d().s / 2.0,
            Kind::U(u) => u.d().r,
        }
    }
    pub fn name(&self) -> &'static str {
        match self.kind {
            Kind::B(b) => b.d().name,
            Kind::U(u) => u.d().name,
        }
    }
    pub fn is(&self, b: BT) -> bool {
        self.kind == Kind::B(b)
    }
    pub fn rank(&self) -> usize {
        RANKS.iter().filter(|&&k| self.kills >= k).count()
    }
    pub fn ranged(&self) -> bool {
        match self.kind {
            Kind::U(u) => u.d().range > 60.0,
            _ => false,
        }
    }
}

pub fn boost_hp(m: u8) -> f32 {
    if m & 4 != 0 { 1.6 } else { 1.0 }
}

/// Level multiplier: linear up to level 5, then compounding (k = 0.6 gives +21% a level).
pub fn lv(lvl: u8, k: f32) -> f32 {
    let l = lvl.min(5) as f32;
    let base = 1.0 + k * (l - 1.0);
    if lvl <= 5 { base } else { base * (1.0 + k * 0.2).powi(lvl as i32 - 5) }
}

/// Edge-to-edge distance from `a` to `t` (buildings are squares).
pub fn edge_d(a: &Ent, t: &Ent) -> f32 {
    let ar = if a.is_b() { 0.0 } else { a.rad() };
    match t.kind {
        Kind::B(b) => {
            let h = b.d().s / 2.0;
            let dx = ((a.x - t.x).abs() - h).max(0.0);
            let dy = ((a.y - t.y).abs() - h).max(0.0);
            (dx * dx + dy * dy).sqrt() - ar
        }
        Kind::U(u) => ((a.x - t.x).hypot(a.y - t.y)) - u.d().r - ar,
    }
}

#[derive(Clone, Debug)]
pub struct Turf {
    pub n: &'static str,
    pub x: f32,
    pub y: f32,
    pub o: i32,
    pub p: f32,
    pub c: i32,
}

#[derive(Clone, Debug, Default)]
pub struct Ai {
    pub think: f32,
    pub bt: f32,
    pub nw: f32,
    pub wave: i32,
    pub turf_t: f32,
    pub tf: usize,
    /// 0 idle, 1 gathering at the staging point, 2 attacking
    pub phase: u8,
    pub stage: (f32, f32),
    pub target: (f32, f32),
    pub gather_t: f32,
    pub wave_size: usize,
    pub bomb_cd: f32,
    /// seconds left of hit effects: income crippled, labs dark, whole gang frozen
    pub dis_inc: f32,
    pub dis_labs: f32,
    pub dis_frozen: f32,
    /// second prong of a planned raid: its staging point and crew
    pub stage2: (f32, f32),
    pub group2: Vec<u32>,
}

/// A drug deal: an offer on the board, or one in progress.
#[derive(Clone, Debug)]
pub struct Deal {
    pub buyer: String,
    /// who in `folk.people` is buying, if it is one of them
    pub npc: Option<u16>,
    pub lab: usize,
    pub qty: f32,
    pub pay: f32,
    pub dur: f32,
    pub t: f32,
    /// seconds before an offer leaves the board
    pub life: f32,
    /// 0 local street deal, 1 overseas by air, 2 overseas by sea
    pub route: u8,
    pub dest: &'static str,
    /// chance customs seizes the load
    pub risk: f32,
    /// what is special about it, see `folk::DEAL_KINDS` (0 nothing)
    pub kind: u8,
}

/// A contract on a rival gang's leadership.
#[derive(Clone, Debug)]
pub struct Hit {
    pub f: usize,
    pub target: usize,
    pub man: usize,
    pub t: f32,
    pub dur: f32,
    pub odds: f32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum PK {
    Bullet,
    Rifle,
    Bottle,
    Lob,
    Rocket,
    Shell,
}
pub struct Proj {
    pub k: PK,
    pub x: f32,
    pub y: f32,
    pub x0: f32,
    pub y0: f32,
    pub tid: u32,
    pub tx: f32,
    pub ty: f32,
    pub d: f32,
    pub f: usize,
    pub src: u32,
    pub sp: f32,
    pub dead: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub enum FxK {
    Boom,
    Hit,
    Die,
    Ring,
    Flask,
    Pool,
    Fire,
    Tracer,
    Heal,
    Bomb,
}
pub struct Fx {
    pub k: FxK,
    pub x: f32,
    pub y: f32,
    pub x0: f32,
    pub y0: f32,
    pub t: f32,
    pub m: f32,
    pub r: f32,
    pub c: Color,
    pub done: bool,
    pub f: usize,
    pub dps: f32,
}
impl Fx {
    pub fn new(k: FxK, x: f32, y: f32, m: f32, r: f32, c: Color) -> Fx {
        Fx { k, x, y, x0: x, y0: y, t: 0.0, m, r, c, done: false, f: 0, dps: 0.0 }
    }
}
pub struct Part {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub t: f32,
    pub m: f32,
    pub c: Color,
    pub r: f32,
}
pub struct Float {
    pub x: f32,
    pub y: f32,
    pub s: String,
    pub t: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sfx {
    Shot,
    Punch,
    Boom,
    Click,
    Err,
    Build,
    Done,
    Cash,
    Throw,
    Alarm,
    Riser,
    Impact,
}

#[derive(Default, Clone)]
pub struct Stats {
    pub built: i32,
    pub trained: i32,
    pub kills: i32,
    pub raided: i32,
    pub lost: i32,
}

pub struct Game {
    pub t: f32,
    pub diff: Diff,
    pub nid: u32,
    pub cash: [f32; NF],
    pub ents: Vec<Ent>,
    pub idx: HashMap<u32, usize>,
    pub turf: Vec<Turf>,
    pub alive: [bool; NF],
    pub explored: Vec<u8>,
    pub vis: Vec<u8>,
    pub hero_t: f32,
    pub over: u8,
    pub st: Stats,
    pub ai: [Ai; NF],
    pub projs: Vec<Proj>,
    pub fx: Vec<Fx>,
    pub parts: Vec<Part>,
    pub floats: Vec<Float>,
    pub pings: Vec<(f32, f32, f32)>,
    pub toasts: Vec<(String, bool, f32)>,
    pub sounds: Vec<(Sfx, f32, f32)>,
    /// short spoken lines to play (clip ids, see voices.rs)
    pub barks: Vec<String>,
    /// the captain already warned you about your heat
    pub heat_said: bool,
    pub alert_t: f32,
    pub fog_t: f32,
    pub view: Rect,
    pub dmg_mult: [f32; NF],
    pub inc_mult: [f32; NF],
    help: Vec<(usize, f32, f32, u32)>,
    /// player's drug stock per lab product
    pub stock: Vec<f32>,
    /// deal money that still has to be washed through fronts
    pub dirty: f32,
    pub offers: Vec<Deal>,
    pub active: Vec<Deal>,
    pub xp: f32,
    pub rep: u32,
    /// storefront lots in the city: (front kind, x, y)
    pub lots: Vec<(u8, f32, f32)>,
    /// clean dollars per second the fronts produced last tick
    pub wash_rate: f32,
    pub washed: f32,
    pub deals_done: i32,
    xp_pending: f32,
    /// alliances between gangs (symmetric)
    pub ally: [[bool; NF]; NF],
    /// how each rival gang feels about you, -100..100
    pub att: [f32; NF],
    diplo_t: f32,
    /// price multiplier for each drug on the street
    pub market: Vec<f32>,
    market_t: f32,
    pub hits: Vec<Hit>,
    pub ov_offers: Vec<Deal>,
    pub techs: Vec<bool>,
    pub blends: Vec<bool>,
    /// (0 tech / 1 blend, index, seconds done, seconds needed)
    pub research: Option<(u8, usize, f32, f32)>,
    /// no rival may start a raid on you before this time
    pub calm_until: f32,
    pub joint: Option<Joint>,
    pub reqs: Vec<Req>,
    req_t: f32,
    pub borrow_cd: [f32; NF],
    pub joint_cd: f32,
    pub spikes: Vec<(usize, f32, f32)>,
    pub mixed: f32,
    // ----- v5 -----
    /// how much police attention you draw, 0..100
    pub heat: f32,
    /// seconds the police stay paid off
    pub bribe_t: f32,
    /// the captain and his cars, when he comes for money, and the seconds until he does
    pub convoy: Option<Convoy>,
    pub shake_t: f32,
    /// countdown to the next police raid check
    pub pol_t: f32,
    /// seconds until a destroyed precinct is rebuilt
    pub pol_down: f32,
    pub pol_raids: u32,
    /// dark web listings (route 3 = sell, 4 = import) and orders in transit
    pub dw_offers: Vec<Deal>,
    pub dw_active: Vec<Deal>,
    pub dw_done: u32,
    pub tribute_t: f32,
    /// what the music should feel like: 0 calm, 1 tense, 2 fight, 3 police
    pub mood: u8,
    // ----- v6 -----
    /// buildings bucketed by 256 px cell, for crew steering: (x, y, half size, owner, is wall, id)
    bgrid: Vec<Vec<(f32, f32, f32, usize, bool, u32)>>,
    pub ops: Vec<Op>,
    pub op_cd: [f32; NF],
    pub ops_done: u32,
    pub crew_dmg: f32,
    pub nukes: u32,
    pub nuke_flash: f32,
    /// nuke button pressed once: (gang, game time) - press again to launch
    pub nuke_arm: Option<(usize, f32)>,
    /// where the last nuke went off and how long ago
    pub nuke_at: Option<(f32, f32, f32)>,
    pub boss_back: [f32; NF],
    pub raid_warn: Option<(usize, f32, f32, i32, f32)>,
    // ---- v7 ----
    pub land: Vec<i8>,
    pub land_bought: u32,
    pub earned: f32,
    pub decision: Option<Decision>,
    pub event_t: f32,
    pub mods: Vec<Modf>,
    pub contracts: Vec<Contract>,
    pub contract_offers: Vec<Contract>,
    pub contract_t: f32,
    pub pacts: Vec<(usize, usize, f32)>,
    pub pact_t: f32,
    pub newsfeed: Vec<(String, f32)>,
    pub sabos: Vec<Sabo>,
    pub crew_up: [[u8; 3]; 13],
    pub lux: [bool; 10],
    pub area_rich: [f32; NF],
    pub shake: f32,
    pub land_t: f32,
    pub events_seen: u32,
    pub outpost_paid: f32,
    // ---- v8 ----
    pub v8: V8,
    pub v9: V9,
    pub folk: crate::folk::Folk,
    pub wx: crate::weather::Weather,
    /// finds routes for everyone on foot
    pub nav: crate::nav::Nav,
}

pub const BG: f32 = 256.0;
pub const BGN: usize = (WW / BG) as usize + 1;

/// A covert op: crew sneak to a rival compound on their own and come back.
#[derive(Clone, Debug)]
pub struct Op {
    /// 0 steal mix plans, 1 steal cash, 2 steal weapons
    pub kind: u8,
    pub foe: usize,
    pub units: Vec<u32>,
    /// 0 going in, 1 inside, 2 coming home
    pub stage: u8,
    pub t: f32,
    pub tx: f32,
    pub ty: f32,
    pub caught: bool,
    pub loot: String,
}

/// A planned attack together with an ally.
#[derive(Clone, Debug)]
pub struct Joint {
    pub ally: usize,
    pub foe: usize,
    pub stage: (f32, f32),
    pub target: (f32, f32),
    /// countdown while gathering, then time spent attacking
    pub t: f32,
    pub go: bool,
    pub units: Vec<u32>,
}

/// Something an ally asks of you.
#[derive(Clone, Debug)]
pub struct Req {
    pub ally: usize,
    /// 0 send cash, 1 send product, 2 destroy a target
    pub kind: u8,
    pub amt: f32,
    pub prod: usize,
    pub target: u32,
    pub t: f32,
}

struct Out {
    hits: Vec<(u32, f32, usize, u32)>,
    heals: Vec<(u32, f32)>,
    projs: Vec<Proj>,
    fx: Vec<Fx>,
    spawns: Vec<(UT, usize, f32, f32, Option<Vec2>)>,
    sounds: Vec<(Sfx, f32, f32)>,
    toasts: Vec<(String, bool)>,
    parts: Vec<Part>,
    xp: f32,
}

impl Game {
    pub fn new(diff: Diff) -> Game {
        let mut g = Game {
            t: 0.0,
            diff,
            nid: 1,
            cash: [450.0; NF],
            ents: vec![],
            idx: HashMap::new(),
            turf: TURFS.iter().map(|&(n, x, y)| Turf { n, x, y, o: -1, p: 0.0, c: -1 }).collect(),
            alive: [true; NF],
            explored: vec![0; GN * GN],
            vis: vec![0; GN * GN],
            hero_t: 0.0,
            over: 0,
            st: Stats::default(),
            ai: Default::default(),
            projs: vec![],
            fx: vec![],
            parts: vec![],
            floats: vec![],
            pings: vec![],
            toasts: vec![],
            sounds: vec![],
            barks: vec![],
            heat_said: false,
            alert_t: -99.0,
            fog_t: 0.0,
            view: Rect::new(0.0, 0.0, 1.0, 1.0),
            dmg_mult: [1.0; NF],
            inc_mult: [1.0; NF],
            help: vec![],
            stock: vec![0.0; NPROD],
            dirty: 0.0,
            offers: vec![],
            active: vec![],
            xp: 0.0,
            rep: 1,
            lots: make_lots(),
            wash_rate: 0.0,
            washed: 0.0,
            deals_done: 0,
            xp_pending: 0.0,
            ally: [[false; NF]; NF],
            att: [-10.0; NF],
            diplo_t: 150.0,
            market: (0..NPROD).map(|_| gen_range(0.85, 1.15)).collect(),
            market_t: 10.0,
            hits: vec![],
            ov_offers: vec![],
            techs: vec![false; TECHS.len()],
            blends: vec![false; BLENDS.len()],
            research: None,
            calm_until: 0.0,
            joint: None,
            reqs: vec![],
            req_t: 120.0,
            borrow_cd: [0.0; NF],
            joint_cd: 0.0,
            spikes: vec![],
            mixed: 0.0,
            heat: 5.0,
            bribe_t: 0.0,
            convoy: None,
            shake_t: 30.0,
            pol_t: 150.0,
            pol_down: 0.0,
            pol_raids: 0,
            dw_offers: vec![],
            dw_active: vec![],
            dw_done: 0,
            tribute_t: 90.0,
            mood: 0,
            nav: crate::nav::Nav::new(), bgrid: vec![vec![]; BGN * BGN], ops: vec![], op_cd: [0.0; NF], ops_done: 0, crew_dmg: 1.0, nukes: 0, nuke_flash: 0.0, nuke_arm: None, nuke_at: None, boss_back: [0.0; NF], raid_warn: None,
            land: vec![-1; LN * LN], land_bought: 0, earned: 0.0, decision: None, event_t: 0.0, mods: vec![], contracts: vec![], contract_offers: vec![], contract_t: 0.0, pacts: vec![], pact_t: 0.0, newsfeed: vec![], sabos: vec![], crew_up: [[0; 3]; 13], lux: [false; 10], area_rich: [1.0; NF], shake: 0.0, land_t: 0.0, events_seen: 0, outpost_paid: 0.0,
            v8: { for k in 0..NCUST { set_custom(k, None); } V8 { mix_pick: (0, 1, 0, 0, gen_range(0, 9999)), ..V8::default() } },
            v9: V9::default(),
            folk: Default::default(),
            wx: Default::default(),
        };
        for (f, &(x, y)) in HOMES.iter().enumerate() {
            g.add_b(BT::Hq, f, x, y, true);
            let sx = if x < WW / 2.0 { 1.0 } else { -1.0 };
            let sy = if y < WH / 2.0 { 1.0 } else { -1.0 };
            g.add_b(CRYSTAL, f, x + sx * 150.0, y - sy * 30.0, true);
            for i in 0..3 {
                g.add_u(UT::Thug, f, x + sx * (40.0 + i as f32 * 28.0), y + sy * 110.0);
            }
            if f > 0 {
                g.add_b(BT::Tower, f, x + sx * 130.0, y + sy * 140.0, true);
                g.add_b(BT::Lab(0), f, x - sx * 150.0, y - sy * 40.0, true);
                g.add_b(BT::Safe, f, x - sx * 40.0, y - sy * 150.0, true);
                g.add_b(BT::Sentry, f, x - sx * 140.0, y + sy * 140.0, true);
                if gtype(f).fort > 1.1 {
                    g.add_b(BT::Bunker, f, x + sx * 10.0, y + sy * 200.0, true);
                }
                g.cash[f] = 900.0;
                g.ai[f] = Ai { think: gen_range(0.0, 1.0), bt: 4.0, nw: diff.d().first + f as f32 * 25.0, turf_t: 50.0 + f as f32 * 10.0, ..Default::default() };
            }
        }
        g.add_u(UT::Chem, 0, HOMES[0].0 + 70.0, HOMES[0].1 - 110.0);
        g.spawn_precinct();
        g.reindex();
        g.init_v7();
        g.init_folk();
        for _ in 0..3 {
            let o = g.gen_offer();
            g.offers.push(o);
        }
        g.compute_fog();
        g.toast("Build labs for cash and grab the Roadhouse turf. A better Compound unlocks bigger labs.", false);
        g
    }

    pub fn reindex(&mut self) {
        self.idx.clear();
        for (i, e) in self.ents.iter().enumerate() {
            self.idx.insert(e.id, i);
        }
    }
    pub fn get(&self, id: u32) -> Option<&Ent> {
        self.idx.get(&id).and_then(|&i| self.ents.get(i)).filter(|e| e.id == id)
    }
    pub fn get_mut(&mut self, id: u32) -> Option<&mut Ent> {
        match self.idx.get(&id) {
            Some(&i) if i < self.ents.len() && self.ents[i].id == id => Some(&mut self.ents[i]),
            _ => None,
        }
    }

    fn blank(&mut self, kind: Kind, f: usize, x: f32, y: f32) -> Ent {
        let id = self.nid;
        self.nid += 1;
        Ent {
            id, kind, f, x, y, hp: 1.0, mhp: 1.0, lvl: 1, done: true, prog: 1.0, q: vec![], qt: 0.0, cd: 0.0,
            ang: gen_range(0.0, 6.0), hit_t: -99.0, rally: None, order: Order::None, tg: 0,
            scan: gen_range(0.0, 0.3), ax: x, ay: y, role: Role::Guard, acd: 0.0, killer: None, killer_id: 0,
            walk: 0.0, flash: 0.0, swing: 0.0, kills: 0, retreat: false, hold: false, sec: 0, shut: 0.0, recipe: 255, boosts: 0, op: false, side: 0.0, walked: 0.0,
        }
    }
    pub fn add_b(&mut self, t: BT, f: usize, x: f32, y: f32, done: bool) -> u32 {
        let mut b = self.blank(Kind::B(t), f, x, y);
        b.mhp = t.d().hp * if f == 0 && self.has(tech::WALLS) { 1.25 } else { 1.0 };
        b.done = done;
        b.prog = if done { 1.0 } else { 0.0 };
        b.hp = if done { b.mhp } else { b.mhp * 0.1 };
        let id = b.id;
        self.idx.insert(id, self.ents.len());
        self.ents.push(b);
        id
    }
    pub fn add_u(&mut self, t: UT, f: usize, x: f32, y: f32) -> u32 {
        let mut u = self.blank(Kind::U(t), f, x, y);
        let gym: u8 = self.ents.iter().filter(|e| e.f == f && e.done && e.is(BT::Gym)).map(|e| e.lvl).sum();
        let gym = 1.0 + (0.08 * gym as f32).min(0.4);
        u.mhp = (t.d().hp * gym * if f == 0 { self.rm().hp * if self.has(tech::KEVLAR) { 1.12 } else { 1.0 } } else { self.diff.d().bot }).round();
        u.mhp = (u.mhp * self.crew_mult(f, t, 0) * self.arms_hp(f)).round();
        u.hp = u.mhp;
        u.ang = -1.57;
        let id = u.id;
        self.idx.insert(id, self.ents.len());
        self.ents.push(u);
        id
    }

    /// What the player gets for selling this: all of the price while it is still being built, half per level after.
    /// None for what is not theirs to sell (crew, other gangs' buildings, the Compound, luxuries).
    pub fn sell_value(e: &Ent) -> Option<f32> {
        let bt = e.bt().filter(|b| e.f == 0 && e.hp > 0.0 && !matches!(b, BT::Hq | BT::Lux(_)))?;
        let cost = bt.d().cost as f32;
        Some(if e.done { (cost * 0.5 * e.lvl as f32).round() } else { cost })
    }
    /// Sell many buildings at once: how many went, and for how much. They come down with one crash between them, and
    /// leave no ruins.
    pub fn sell_many(&mut self, ids: &std::collections::HashSet<u32>) -> (usize, f32) {
        let gone: Vec<(u32, f32, f32, f32, f32)> = self.ents.iter().filter(|e| ids.contains(&e.id)).filter_map(|e| Some((e.id, e.x, e.y, e.bt()?.d().s, Self::sell_value(e)?))).collect();
        if gone.is_empty() {
            return (0, 0.0);
        }
        let out: std::collections::HashSet<u32> = gone.iter().map(|q| q.0).collect();
        self.ents.retain(|e| !out.contains(&e.id));
        self.reindex();
        for q in gone.iter().take(60) {
            self.fx.push(Fx::new(FxK::Boom, q.1, q.2, 0.9, q.3, WHITE));
        }
        let sum = gone.iter().map(|q| q.4).sum();
        self.cash[0] += sum;
        self.sounds.push((Sfx::Boom, gone[0].1, gone[0].2));
        self.sfx(Sfx::Cash);
        (gone.len(), sum)
    }
    pub fn toast(&mut self, s: &str, bad: bool) {
        self.toasts.push((s.to_string(), bad, 0.0));
        if self.toasts.len() > 5 {
            self.toasts.remove(0);
        }
    }
    /// Your leader says one of their lines.
    pub fn lead_say(&mut self, k: &str) {
        self.barks.push(format!("{}_{}", crate::voices::LEADER_IDS[leader()], k));
    }
    pub fn cop_say(&mut self, k: &str) {
        self.barks.push(format!("captain_{}", k));
    }
    pub fn sfx(&mut self, s: Sfx) {
        self.sounds.push((s, -1.0, -1.0));
    }

    // ---------- economy ----------
    pub fn hero(&self) -> Option<&Ent> {
        self.ents.iter().find(|e| e.kind == Kind::U(UT::Chem) && e.hp > 0.0)
    }
    fn update_mods(&mut self) {
        for f in 0..NG {
            let mut arm = 0.0;
            let mut pawn = 0.0;
            for e in self.ents.iter().filter(|e| e.f == f && e.done) {
                match e.bt() {
                    Some(BT::Armory) => arm += 0.1 * e.lvl as f32,
                    Some(BT::Pawn) => pawn += 0.08 * e.lvl as f32,
                    _ => {}
                }
            }
            let kinds = (ARMS0..LABS.len()).filter(|&i| self.ents.iter().any(|e| e.f == f && e.done && e.is(BT::Lab(i as u8)))).count() as f32;
            let arm = arm + kinds * 0.05;
            self.dmg_mult[f] = (1.0 + arm.min(0.7)) * self.arms_dmg(f) * if f == 0 { self.rm().dmg * self.crew_dmg * if self.has(tech::GUNS) { 1.12 } else { 1.0 } } else { self.diff.d().bot };
            let allies = (1..NG).filter(|&o| o != f && self.alive[o] && self.ally[f][o]).count() as f32;
            self.inc_mult[f] = (1.0 + pawn.min(0.6) + allies * ALLY_TRADE) * if f == 0 { self.rm().all_inc } else { 1.0 };
        }
    }
    /// Income of one building per second, including hero aura and stash bonus (not the pawn-shop multiplier).
    pub fn inc_of(&self, b: &Ent, hero: Option<(f32, f32)>) -> f32 {
        let Some(t) = b.bt() else { return 0.0 };
        let d = t.d();
        if !b.done || d.inc == 0.0 {
            return 0.0;
        }
        let mut v = d.inc * lv(b.lvl, 0.6);
        if let BT::Lab(i) = t {
            // v8: what it earns follows the street price
            v *= self.market[i as usize].sqrt();
        }
        if t.is_lab() {
            if b.f == 0 {
                if let Some((bx, by)) = crate::game::bidx(b.x, b.y) {
                    v *= richness(bx, by);
                }
                if let Some((hx, hy)) = hero {
                    if (hx - b.x).hypot(hy - b.y) < AURA {
                        v *= 1.5;
                    }
                }
            }
            let stash = self
                .ents
                .iter()
                .filter(|s| s.f == b.f && s.done && s.is(BT::Stash) && (s.x - b.x).hypot(s.y - b.y) < STASH_R)
                .map(|s| s.lvl)
                .max()
                .unwrap_or(0);
            v *= 1.0 + 0.2 * stash as f32;
            if b.boosts & 1 != 0 {
                v *= 1.4;
            }
            if b.f == 0 {
                v *= self.rm().lab_inc;
                let tk = [tech::T1, tech::T2, tech::T3][(d.req as usize).clamp(1, 3) - 1];
                if self.has(tk) {
                    v *= 1.2;
                }
            }
        }
        v
    }
    pub fn income(&self, f: usize) -> f32 {
        let h = if f == 0 { self.hero().map(|h| (h.x, h.y)) } else { None };
        let mut s: f32 = self.ents.iter().filter(|e| e.is_b() && e.f == f).map(|e| self.inc_of(e, h)).sum();
        s += self.turf.iter().filter(|t| t.o == f as i32).count() as f32 * 4.0;
        if f > 0 {
            // rival fronts just pay out
            s += self.ents.iter().filter(|e| e.f == f && e.done).filter_map(|e| match e.bt() { Some(BT::Front(k)) => Some(FRONT_WASH[k as usize] * 0.6 * lv(e.lvl, 0.5)), _ => None }).sum::<f32>();
        }
        s *= self.inc_mult[f];
        if f > 0 {
            let a = &self.ai[f];
            let labs: f32 = if a.dis_labs > 0.0 { self.ents.iter().filter(|e| e.f == f && e.bt().map(|b| b.is_lab()).unwrap_or(false)).map(|e| self.inc_of(e, None)).sum() } else { 0.0 };
            (s - labs * self.inc_mult[f]) * self.diff.d().inc * self.area_rich[f] * if a.dis_inc > 0.0 { 0.4 } else { 1.0 }
        } else {
            s * self.v7_inc_mult()
        }
    }
    pub fn cap_of(&self, f: usize) -> i32 {
        let c: i32 = self.ents.iter().filter(|e| e.f == f && e.done).filter_map(|e| e.bt().map(|b| b.d().cap * e.lvl as i32)).sum();
        c.min(90)
    }
    pub fn pop_of(&self, f: usize) -> i32 {
        let mut p = 0;
        for e in self.ents.iter().filter(|e| e.f == f) {
            match e.kind {
                Kind::U(u) => p += u.d().pop,
                Kind::B(_) => p += e.q.iter().map(|q| q.d().pop).sum::<i32>(),
            }
        }
        p
    }
    pub fn terr(&self, f: usize) -> Vec<(f32, f32, f32)> {
        let mut a = vec![];
        for e in self.ents.iter().filter(|e| e.f == f) {
            if let Some(b) = e.bt() {
                if b.d().ter > 0.0 {
                    let extra = if b == BT::Hq { 120.0 } else { 60.0 } * (e.lvl as f32 - 1.0);
                    a.push((e.x, e.y, b.d().ter + extra));
                }
            }
        }
        for t in &self.turf {
            if t.o == f as i32 {
                a.push((t.x, t.y, 230.0));
            }
        }
        a
    }
    pub fn can_place(&self, t: BT, f: usize, x: f32, y: f32) -> bool {
        self.can_place_ex(t, f, x, y, true)
    }
    pub fn can_place_ex(&self, t: BT, f: usize, x: f32, y: f32, land: bool) -> bool {
        let h = t.d().s / 2.0;
        if x - h < 20.0 || y - h < 20.0 || x + h > WW - 20.0 || y + h > WH - 20.0 {
            return false;
        }
        if f == 0 && land {
            // v7: you build on land you bought
            if !self.land_ok(t, x, y) {
                return false;
            }
        } else if !self.terr(f).iter().any(|&(cx, cy, r)| (x - cx).hypot(y - cy) < r) {
            return false;
        }
        // not in the water, not on a mountainside
        if !crate::areas::buildable(x, y, h) {
            return false;
        }
        for e in &self.ents {
            if let Some(b) = e.bt() {
                let s = b.d().s / 2.0 + h + 8.0;
                if (e.x - x).abs() < s && (e.y - y).abs() < s {
                    return false;
                }
            }
        }
        !self.turf.iter().any(|tf| (tf.x - x).hypot(tf.y - y) < 70.0 + h) && !self.lots.iter().any(|l| (l.1 - x).abs() < 60.0 + h && (l.2 - y).abs() < 60.0 + h)
    }
    pub fn hq_lvl(&self, f: usize) -> u8 {
        self.ents.iter().find(|e| e.f == f && e.is(BT::Hq)).map(|e| e.lvl).unwrap_or(0)
    }
    pub fn req_ok(&self, t: BT, f: usize) -> bool {
        self.hq_lvl(f) >= t.d().req
    }
    pub fn up_cost(&self, b: &Ent) -> i32 {
        match b.bt() {
            Some(t) => {
                let base = if t == BT::Hq {
                    hq_up(b.lvl) as f32
                } else {
                    let c = t.d().cost.max(100) as f32;
                    if b.lvl < 5 { c * 1.5 * b.lvl as f32 } else { c * 7.5 * 1.22f32.powi(b.lvl as i32 - 5) }
                };
                // rivals pay a capped price so they keep climbing with their area's wealth
                let base = if b.f == 0 { base } else if t == BT::Hq { base.min(3000.0 + 2500.0 * b.lvl as f32) } else { base.min(t.d().cost.max(100) as f32 * 3.0 * b.lvl as f32) };
                let m = if b.f == 0 { self.mod_mult(ModK::Build) } else { 1.0 };
                (base * m).round() as i32
            }
            None => 0,
        }
    }
    pub fn level_up(&mut self, id: u32) {
        let walls = self.techs[tech::WALLS];
        let Some(b) = self.get_mut(id) else { return };
        let r = b.hp / b.mhp;
        b.lvl += 1;
        b.mhp = (b.bt().unwrap().d().hp * lv(b.lvl, 0.5) * if walls && b.f == 0 { 1.25 } else { 1.0 } * boost_hp(b.boosts)).round();
        b.hp = b.mhp * r.max(0.5);
        let (x, y, f) = (b.x, b.y, b.f);
        self.fx.push(Fx::new(FxK::Ring, x, y, 0.8, 0.0, FAC[f].c));
    }

    pub fn on_screen(&self, x: f32, y: f32) -> bool {
        let v = self.view;
        x > v.x - 80.0 && y > v.y - 80.0 && x < v.x + v.w + 80.0 && y < v.y + v.h + 80.0
    }

    // ---------- fog ----------
    pub fn cell(x: f32, y: f32) -> usize {
        let cx = ((x / CELL).floor() as i32).clamp(0, GN as i32 - 1) as usize;
        let cy = ((y / CELL).floor() as i32).clamp(0, GN as i32 - 1) as usize;
        cy * GN + cx
    }
    pub fn is_vis(&self, x: f32, y: f32) -> bool {
        self.vis[Self::cell(x, y)] > 0
    }
    pub fn is_exp(&self, x: f32, y: f32) -> bool {
        self.explored[Self::cell(x, y)] > 0
    }
    pub fn can_see(&self, e: &Ent) -> bool {
        e.f == 0 || self.ally[0][e.f] || if e.is_b() { self.is_exp(e.x, e.y) } else { self.is_vis(e.x, e.y) }
    }
    /// There is no fog of war: the whole world is in sight from the start. The two grids stay, as saved games hold them.
    pub fn compute_fog(&mut self) {
        self.vis.iter_mut().for_each(|v| *v = 1);
        self.explored.iter_mut().for_each(|v| *v = 1);
    }
    // ---------- player actions ----------
    pub fn throw_flask(&mut self, x: f32, y: f32) {
        let Some(h) = self.hero() else { return };
        if h.acd > 0.0 {
            return;
        }
        let (hx, hy, id) = (h.x, h.y, h.id);
        let d = (x - hx).hypot(y - hy);
        let (mut tx, mut ty) = (x, y);
        if d > FLASK_RANGE {
            tx = hx + (x - hx) / d * FLASK_RANGE;
            ty = hy + (y - hy) / d * FLASK_RANGE;
        }
        if let Some(h) = self.get_mut(id) {
            h.acd = 14.0;
        }
        let mut fx = Fx::new(FxK::Flask, tx, ty, 0.6, 0.0, WHITE);
        fx.x0 = hx;
        fx.y0 = hy;
        self.fx.push(fx);
        self.sfx(Sfx::Throw);
        self.lead_say("special");
    }

    // ---------- main step ----------
    pub fn step(&mut self, dt: f32) {
        let cash0 = self.cash[0];
        let earned0 = self.earned;
        self.t += dt;
        self.wx.step(dt);
        self.step_folk(dt);
        self.update_mods();
        self.build_bgrid();
        let blds: Vec<_> = self.ents.iter().filter(|e| e.hp > 0.0 && !e.is(BT::Spikes)).filter_map(|e| e.bt().map(|b| (e.x, e.y, e.rad(), e.f, b == BT::Wall, e.id))).collect();
        let lots: Vec<Rect> = self.lots.iter().map(|l| Rect::new(l.1 - 54.0, l.2 - 54.0, 108.0, 116.0)).collect();
        self.nav.update(&blds, &lots, self.t);
        for a in self.ai.iter_mut() {
            a.bomb_cd = (a.bomb_cd - dt).max(0.0);
            a.dis_inc = (a.dis_inc - dt).max(0.0);
            a.dis_labs = (a.dis_labs - dt).max(0.0);
            a.dis_frozen = (a.dis_frozen - dt).max(0.0);
        }
        for f in 0..NG {
            if self.alive[f] {
                self.cash[f] += self.income(f) * dt;
            }
        }
        let mut out = Out { hits: vec![], heals: vec![], projs: vec![], fx: vec![], spawns: vec![], sounds: vec![], toasts: vec![], parts: vec![], xp: 0.0 };
        let n = self.ents.len();
        for i in 0..n {
            if self.ents[i].hp <= 0.0 {
                continue;
            }
            let mut e = self.ents[i].clone();
            match e.kind {
                Kind::U(_) => self.upd_unit(&mut e, dt, &mut out),
                Kind::B(_) => self.upd_building(&mut e, dt, &mut out),
            }
            self.ents[i] = e;
        }
        // regen: hero heals out of combat; everyone else trickles back slowly
        let t = self.t;
        for u in self.ents.iter_mut().filter(|e| !e.is_b() && e.hp > 0.0) {
            let (wait, rate) = if u.kind == Kind::U(UT::Chem) { (6.0, 12.0) } else { (8.0, 2.0) };
            if t - u.hit_t > wait && u.hp < u.mhp {
                u.hp = (u.hp + rate * dt).min(u.mhp);
            }
        }
        // clinics heal crew around them
        let clinics: Vec<(usize, f32, f32, u8)> = self.ents.iter().filter(|e| e.is(BT::Clinic) && e.done).map(|e| (e.f, e.x, e.y, e.lvl)).collect();
        for (f, cx, cy, l) in clinics {
            for u in self.ents.iter_mut().filter(|u| u.f == f && !u.is_b() && u.hp < u.mhp) {
                if (u.x - cx).hypot(u.y - cy) < CLINIC_R {
                    u.hp = (u.hp + 9.0 * l as f32 * dt).min(u.mhp);
                }
            }
        }
        // apply outputs
        for (k, f, x, y, rally) in out.spawns.drain(..) {
            let id = self.add_u(k, f, x, y);
            if let (Some(r), Some(u)) = (rally, self.get_mut(id)) {
                u.order = Order::AMove(r.x + gen_range(-25.0, 25.0), r.y + gen_range(-25.0, 25.0));
            }
            if f == 0 {
                self.st.trained += 1;
            }
        }
        self.projs.append(&mut out.projs);
        self.fx.append(&mut out.fx);
        self.parts.append(&mut out.parts);
        self.sounds.append(&mut out.sounds);
        for (s, b) in out.toasts.drain(..) {
            self.toast(&s, b);
        }
        if out.xp > 0.0 {
            self.add_xp(out.xp);
        }
        self.step_business(dt);
        self.step_diplo(dt);
        self.step_v4(dt);
        self.step_v5(dt);
        self.step_v6(dt);
        self.step_v7(dt);
        self.step_v8(dt);
        self.step_v9(dt);
        for (id, amt) in out.heals.drain(..) {
            if let Some(u) = self.get_mut(id) {
                u.hp = (u.hp + amt).min(u.mhp);
            }
        }
        for (id, d, src, sid) in out.hits.drain(..) {
            self.damage(id, d, src, sid);
        }
        self.separate();
        self.step_projs(dt);
        self.step_fx(dt);
        self.call_for_help();
        self.step_turf(dt);
        for f in 1..NG {
            if self.alive[f] {
                self.ai[f].think -= dt;
                if self.ai[f].think <= 0.0 {
                    self.ai[f].think += 1.0;
                    self.ai_think(f);
                }
            }
        }
        // hero respawn
        if self.hero().is_none() {
            if self.hero_t <= 0.0 {
                self.hero_t = 30.0;
            }
            self.hero_t -= dt;
            if self.hero_t <= 0.0 {
                if let Some((x, y)) = self.ents.iter().find(|e| e.f == 0 && e.is(BT::Hq)).map(|h| (h.x, h.y)) {
                    self.add_u(UT::Chem, 0, x, y + 80.0);
                    self.toast(&format!("{} is back on the street.", ldr().short), false);
                } else {
                    self.hero_t = 1.0;
                }
            }
        }
        self.deaths();
        for p in &mut self.parts {
            p.t += dt;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
        }
        self.parts.retain(|p| p.t < p.m);
        if self.parts.len() > 700 {
            let k = self.parts.len() - 700;
            self.parts.drain(0..k);
        }
        for p in &mut self.floats {
            p.t += dt;
        }
        self.floats.retain(|p| p.t < 1.6);
        for p in &mut self.pings {
            p.2 += dt;
        }
        self.pings.retain(|p| p.2 < 3.0);
        self.fog_t -= dt;
        if self.fog_t <= 0.0 {
            self.fog_t = 0.25;
            self.compute_fog();
        }
        self.earned = earned0 + (self.cash[0] - cash0).max(0.0);
    }

    /// Target choice. Lower score is better: close targets, units before buildings,
    /// wounded targets (so the squad focuses fire), ranged attackers go for enemy shooters and medics,
    /// snipers go for defensive buildings they out-range, nobody bothers with walls unless nothing else.
    fn pick_target(&self, u: &Ent, range: f32) -> Option<&Ent> {
        let ut = u.ut();
        let me_ranged = u.ranged();
        let mut best = None;
        let mut bs = f32::MAX;
        for e in &self.ents {
            if !self.hostile(e.f, u.f) || e.hp <= 0.0 || !self.alive[e.f] || e.op {
                continue;
            }
            let d = edge_d(u, e);
            if d > range {
                continue;
            }
            let mut s = d;
            match e.kind {
                Kind::U(et) => {
                    s -= 70.0;
                    s -= (1.0 - e.hp / e.mhp) * 80.0;
                    if me_ranged && (e.ranged() || et == UT::Medic) {
                        s -= 35.0;
                    }
                    if et == UT::Chem {
                        s -= 20.0;
                    }
                }
                Kind::B(bt) => {
                    if bt == BT::Wall {
                        s += 120.0;
                    }
                    if ut == Some(UT::Sniper) && bt.d().atk.is_some() {
                        s -= 150.0;
                    }
                    if bt.is_lab() {
                        s -= 25.0;
                    }
                }
            }
            if s < bs {
                bs = s;
                best = Some(e);
            }
        }
        best
    }

    fn nearest_melee_threat(&self, u: &Ent, within: f32) -> Option<(f32, f32)> {
        self.ents
            .iter()
            .filter(|e| self.hostile(e.f, u.f) && e.hp > 0.0 && !e.is_b() && !e.ranged())
            .filter(|e| (e.x - u.x).hypot(e.y - u.y) < within)
            .map(|e| (e.x, e.y))
            .next()
    }

    pub fn retreat_to(&self, f: usize, x: f32, y: f32) -> Option<(f32, f32)> {
        self.retreat_point(f, x, y)
    }
    fn retreat_point(&self, f: usize, x: f32, y: f32) -> Option<(f32, f32)> {
        let mut best = None;
        let mut bd = 1600.0;
        for e in self.ents.iter().filter(|e| e.f == f && e.done && (e.is(BT::Clinic) || e.is(BT::Hq))) {
            let d = (e.x - x).hypot(e.y - y) - if e.is(BT::Clinic) { 300.0 } else { 0.0 };
            if d < bd {
                bd = d;
                best = Some((e.x + gen_range(-40.0, 40.0), e.y + e.rad() + 30.0));
            }
        }
        best
    }

    fn attack(&self, a: &Ent, t: &Ent, dmg: f32, out: &mut Out) {
        if let Kind::B(BT::Combo(i)) = a.kind {
            // fused defenses fire like their parts, with a twist
            let as_ = |b: BT| {
                let mut e = a.clone();
                e.kind = Kind::B(b);
                e
            };
            let col = COMBOS[i as usize].col;
            match COMBOS[i as usize].kind {
                0 => {
                    self.attack(&as_(BT::Sentry), t, dmg * 0.6, out);
                    self.attack(&as_(BT::Sentry), t, dmg * 0.6, out);
                }
                1 => self.attack(&as_(BT::Shock), t, dmg, out),
                2 => {
                    self.attack(&as_(BT::Rocket), t, dmg, out);
                    let mut fx = Fx::new(FxK::Fire, t.x, t.y, 4.0, FIRE_R * 1.3, c(0xff7a2a));
                    fx.f = a.f;
                    fx.dps = dmg * 0.35;
                    fx.x0 = 0.0;
                    out.fx.push(fx);
                }
                3 => {
                    self.attack(&as_(BT::Nest), t, dmg, out);
                    let mut fx = Fx::new(FxK::Tracer, t.x, t.y, 0.35, 0.0, col);
                    fx.x0 = a.x;
                    fx.y0 = a.y;
                    out.fx.push(fx);
                }
                4 => self.attack(&as_(BT::Launcher), t, dmg, out),
                _ => {
                    self.attack(&as_(BT::Flamer), t, dmg * 0.6, out);
                    self.attack(&as_(BT::Shock), t, dmg * 0.6, out);
                }
            }
            return;
        }
        let kind = match a.kind {
            Kind::U(UT::Sniper) => Some(PK::Rifle),
            Kind::B(BT::Nest) => Some(PK::Rifle),
            Kind::B(BT::Launcher) | Kind::B(BT::Mortar) => Some(PK::Lob),
            Kind::B(BT::Rocket) => Some(PK::Rocket),
            Kind::B(BT::Cannon) => Some(PK::Shell),
            Kind::B(BT::Flamer) => {
                // a jet of fire that keeps burning where it lands
                let mut fx = Fx::new(FxK::Fire, t.x, t.y, 2.2, FIRE_R * 0.9, c(0xff7a2a));
                fx.f = a.f;
                fx.dps = dmg * 1.4;
                fx.x0 = 0.0;
                out.fx.push(fx);
                out.hits.push((t.id, dmg, a.f, 0));
                out.sounds.push((Sfx::Throw, a.x, a.y));
                return;
            }
            Kind::B(BT::Shock) => {
                // lightning that jumps to up to 3 more enemies
                let mut chain = vec![(t.id, t.x, t.y)];
                let mut near: Vec<&Ent> = self.ents.iter().filter(|e| e.id != t.id && !e.is_b() && e.hp > 0.0 && self.hostile(e.f, a.f) && (e.x - t.x).hypot(e.y - t.y) < 170.0).collect();
                near.sort_by(|p, q| (p.x - t.x).hypot(p.y - t.y).partial_cmp(&(q.x - t.x).hypot(q.y - t.y)).unwrap());
                for e in near.into_iter().take(3) {
                    chain.push((e.id, e.x, e.y));
                }
                let (mut px, mut py) = (a.x, a.y);
                for (i, (id, x, y)) in chain.into_iter().enumerate() {
                    out.hits.push((id, dmg * 0.75f32.powi(i as i32), a.f, 0));
                    let mut fx = Fx::new(FxK::Tracer, x, y, 0.3, 0.0, c(0x9fd8ff));
                    fx.x0 = px;
                    fx.y0 = py;
                    out.fx.push(fx);
                    out.fx.push(Fx::new(FxK::Hit, x, y, 0.25, 0.0, c(0xbfe6ff)));
                    px = x;
                    py = y;
                }
                out.sounds.push((Sfx::Shot, a.x, a.y));
                return;
            }
            Kind::U(UT::Firebug) => Some(PK::Bottle),
            Kind::U(u) if u.d().range > 40.0 => Some(PK::Bullet),
            Kind::B(_) => Some(PK::Bullet),
            _ => None,
        };
        let src = if a.is_b() { 0 } else { a.id };
        match kind {
            Some(k) => {
                let sp = match k { PK::Rifle => 1400.0, PK::Bottle => 380.0, PK::Lob => 330.0, PK::Bullet => 620.0, PK::Rocket => 520.0, PK::Shell => 700.0 };
                let (tx, ty) = if matches!(k, PK::Bottle | PK::Lob | PK::Shell) { (t.x + gen_range(-12.0, 12.0), t.y + gen_range(-12.0, 12.0)) } else { (t.x, t.y) };
                if k == PK::Rocket {
                    // a pair of rockets from the pod
                    for side in [-1.0f32, 1.0] {
                        let (ox, oy) = (-(t.y - a.y), t.x - a.x);
                        let n = ox.hypot(oy).max(1.0);
                        let (sx, sy) = (a.x + ox / n * 10.0 * side, a.y + oy / n * 10.0 * side);
                        out.projs.push(Proj { k, x: sx, y: sy, x0: sx, y0: sy, tid: t.id, tx: tx + gen_range(-20.0, 20.0), ty: ty + gen_range(-20.0, 20.0), d: dmg * 0.5, f: a.f, src, sp, dead: false });
                    }
                } else {
                    out.projs.push(Proj { k, x: a.x, y: a.y, x0: a.x, y0: a.y, tid: t.id, tx, ty, d: dmg, f: a.f, src, sp, dead: false });
                }
                out.sounds.push((if k == PK::Bottle { Sfx::Throw } else { Sfx::Shot }, a.x, a.y));
            }
            None => {
                out.hits.push((t.id, dmg, a.f, src));
                out.fx.push(Fx::new(FxK::Hit, (a.x + t.x) / 2.0, (a.y + t.y) / 2.0, 0.2, 0.0, WHITE));
                if gen_range(0.0, 1.0) < 0.4 {
                    out.sounds.push((Sfx::Punch, a.x, a.y));
                }
            }
        }
    }

    fn upd_unit(&self, u: &mut Ent, dt: f32, out: &mut Out) {
        let ut = u.ut().unwrap();
        let T = ut.d();
        u.cd -= dt;
        u.scan -= dt;
        u.flash = (u.flash - dt).max(0.0);
        u.swing = (u.swing - dt).max(0.0);
        if u.acd > 0.0 {
            u.acd -= dt;
        }
        let spiked = self.spikes.iter().any(|&(sf, sx, sy)| self.hostile(sf, u.f) && (sx - u.x).hypot(sy - u.y) < SPIKE_R + 14.0);
        let spd = T.spd * self.crew_mult(u.f, u.ut().unwrap_or(UT::Thug), 2) * if u.retreat { 1.15 } else { 1.0 } * if spiked { 0.5 } else { 1.0 } * if u.op { 1.35 } else { 1.0 } * self.wx.speed();
        let mv = |u: &mut Ent, x: f32, y: f32, stop: f32| -> bool {
            let dx = x - u.x;
            let dy = y - u.y;
            let d = dx.hypot(dy);
            if d < stop {
                return true;
            }
            let s = (spd * dt).min(d);
            let (sx, sy) = match self.nav.way(u.id, u.f, (u.x, u.y), (x, y), self.t) {
                Some(crate::nav::Way::Go(a, b)) => (a, b),
                // chasing someone never gives up; walking somewhere does, once it can't get closer
                Some(crate::nav::Way::Here) if stop != 5.0 => return true,
                Some(crate::nav::Way::Here) => (dx / d, dy / d),
                None if crate::nav::PHASE => (dx / d, dy / d),
                None => self.steer(u, dx, dy, d),
            };
            u.x += sx * s;
            u.y += sy * s;
            u.walk += s;
            u.ang = sy.atan2(sx);
            false
        };

        // --- retreat when badly hurt (never overrides a direct player order, never the hero) ---
        let direct = matches!(u.order, Order::Move(..) | Order::Atk(_)) && u.f == 0;
        let low = if u.f == 0 { 0.25 } else { 0.22 };
        if !u.retreat && !direct && ut != UT::Chem && u.hp < u.mhp * low && (u.f > 0 || u.order == Order::None) {
            if let Some((rx, ry)) = self.retreat_point(u.f, u.x, u.y) {
                u.retreat = true;
                u.tg = 0;
                u.order = Order::Move(rx, ry);
            }
        }
        if u.retreat && u.hp > u.mhp * 0.8 {
            u.retreat = false;
            u.order = Order::None;
            u.ax = u.x;
            u.ay = u.y;
        }

        // --- medics: follow and heal the most hurt friend nearby ---
        if ut == UT::Medic {
            if let Order::Move(x, y) = u.order {
                if mv(u, x, y, 8.0) {
                    u.order = Order::None;
                    u.ax = u.x;
                    u.ay = u.y;
                }
                return;
            }
            let patient = self
                .ents
                .iter()
                .filter(|e| e.f == u.f && !e.is_b() && e.id != u.id && e.hp > 0.0 && e.hp < e.mhp * 0.95)
                .filter(|e| (e.x - u.x).hypot(e.y - u.y) < 360.0)
                .min_by(|a, b| (a.hp / a.mhp).partial_cmp(&(b.hp / b.mhp)).unwrap());
            if let Some(p) = patient {
                if (p.x - u.x).hypot(p.y - u.y) > T.range {
                    mv(u, p.x, p.y, T.range * 0.8);
                } else {
                    u.ang = (p.y - u.y).atan2(p.x - u.x);
                    if u.cd <= 0.0 {
                        out.heals.push((p.id, 16.0 * self.dmg_mult[u.f]));
                        out.fx.push(Fx::new(FxK::Heal, p.x, p.y, 0.6, 0.0, c(0x7dffb2)));
                        u.cd = T.rate;
                    }
                }
                return;
            }
            if let Order::AMove(x, y) = u.order {
                if mv(u, x, y, 10.0) {
                    u.order = Order::None;
                    u.ax = u.x;
                    u.ay = u.y;
                }
            } else if let Some(fr) = self.ents.iter().filter(|e| e.f == u.f && !e.is_b() && e.id != u.id && e.ut() != Some(UT::Medic)).min_by(|a, b| {
                (a.x - u.x).hypot(a.y - u.y).partial_cmp(&(b.x - u.x).hypot(b.y - u.y)).unwrap()
            }) {
                let d = (fr.x - u.x).hypot(fr.y - u.y);
                if d > 90.0 && d < 500.0 {
                    mv(u, fr.x, fr.y, 60.0);
                }
            }
            return;
        }

        let mut tg: Option<&Ent> = if u.tg != 0 { self.get(u.tg) } else { None };
        if let Some(t) = tg {
            if t.hp <= 0.0 || !self.alive[t.f] {
                tg = None;
                u.tg = 0;
            }
        }
        match u.order {
            Order::Move(x, y) => {
                u.tg = 0;
                if mv(u, x, y, 8.0) {
                    u.order = Order::None;
                    u.ax = u.x;
                    u.ay = u.y;
                }
                return;
            }
            Order::Atk(id) => match self.get(id) {
                Some(t) if t.hp > 0.0 => {
                    tg = Some(t);
                    u.tg = id;
                }
                _ => u.order = Order::None,
            },
            _ => {}
        }
        if u.scan <= 0.0 {
            u.scan = 0.3 + gen_range(0.0, 0.15);
            if !matches!(u.order, Order::Atk(_)) {
                let r = match (u.order, u.role) {
                    (Order::AMove(..), _) => 260.0,
                    (_, Role::Raid) => 320.0,
                    _ => 240.0,
                } + if T.range > 200.0 { T.range - 150.0 } else { 0.0 };
                // re-evaluate: switch if a clearly better target shows up (keeps fire focused)
                if let Some(n) = self.pick_target(u, r) {
                    let switch = match tg {
                        None => true,
                        Some(cur) => (cur.is_b() && !n.is_b()) || (n.id != cur.id && !cur.is_b() && !n.is_b() && n.hp < cur.hp * 0.5 && edge_d(u, n) <= T.range),
                    };
                    if switch {
                        tg = Some(n);
                        u.tg = n.id;
                    }
                }
            }
        }
        if let Some(t) = tg {
            // don't chase forever when defending
            if u.hold && !matches!(u.order, Order::Atk(_)) && edge_d(u, t) > T.range {
                // holding: don't chase
                u.tg = 0;
                return;
            }
            if u.order == Order::None && u.role != Role::Raid && (u.x - u.ax).hypot(u.y - u.ay) > 520.0 {
                u.tg = 0;
                u.order = Order::Move(u.ax, u.ay);
                return;
            }
            let d = edge_d(u, t);
            if d <= T.range {
                u.ang = (t.y - u.y).atan2(t.x - u.x);
                if u.cd <= 0.0 {
                    let dmg = T.dmg * self.dmg_mult[u.f] * (1.0 + 0.2 * u.rank() as f32) * self.crew_mult(u.f, u.ut().unwrap_or(UT::Thug), 1);
                    self.attack(u, t, dmg, out);
                    u.cd = T.rate * gen_range(0.92, 1.08);
                    if u.ranged() { u.flash = 0.09 } else { u.swing = 0.25 }
                } else if u.ranged() && !u.hold {
                    // kite: step away from melee attackers between shots
                    if let Some((mx, my)) = self.nearest_melee_threat(u, 70.0) {
                        let a = (u.y - my).atan2(u.x - mx);
                        let s = spd * 0.85 * dt;
                        u.x += a.cos() * s;
                        u.y += a.sin() * s;
                        u.walk += s;
                    }
                }
            } else {
                mv(u, t.x, t.y, 5.0);
            }
            return;
        }
        if let Order::AMove(x, y) = u.order {
            if mv(u, x, y, 10.0) {
                u.order = Order::None;
                u.ax = u.x;
                u.ay = u.y;
            }
        }
    }

    fn upd_building(&self, b: &mut Ent, dt: f32, out: &mut Out) {
        let bt = b.bt().unwrap();
        let d = bt.d();
        b.flash = (b.flash - dt).max(0.0);
        if !b.done {
            let total = 4.0 + d.cost as f32 / 40.0;
            b.prog += dt / total;
            b.hp = (b.hp + b.mhp * 0.9 * dt / total).min(b.mhp);
            if b.prog >= 1.0 {
                b.done = true;
                b.prog = 1.0;
                if b.f == 0 {
                    out.toasts.push((format!("{} finished.", d.name), false));
                    out.sounds.push((Sfx::Done, -1.0, -1.0));
                    out.xp += 10.0 + d.cost as f32 / 4.0;
                }
            }
            return;
        }
        if !b.q.is_empty() {
            b.qt += dt;
            if b.qt >= b.q[0].d().t * if b.f == 0 { self.rm().train * if self.has(tech::RECRUIT) { 0.75 } else { 1.0 } } else { 1.0 } {
                let k = b.q.remove(0);
                b.qt = 0.0;
                out.spawns.push((k, b.f, b.x + gen_range(-20.0, 20.0), b.y + d.s / 2.0 + 16.0, if b.f == 0 { b.rally } else { None }));
            }
        }
        if let Some((dmg, range, rate)) = d.atk {
            b.cd -= dt;
            if bt == BT::Tower || b.cd < -1.5 {
                // idle: sweep the yard
                b.ang += dt * if bt == BT::Tower { 0.5 } else { 0.35 * (self.t * 0.3 + b.id as f32).sin().signum() };
            }
            if b.cd <= 0.0 {
                let range = range * lv(b.lvl.min(8), 0.15);
                let mut best: Option<&Ent> = None;
                let mut bd = f32::MAX;
                for e in &self.ents {
                    if !self.hostile(e.f, b.f) || e.hp <= 0.0 || !self.alive[e.f] || e.op {
                        continue;
                    }
                    let dd = (e.x - b.x).hypot(e.y - b.y) - e.rad();
                    let score = dd + if e.is_b() { 300.0 } else { 0.0 } - (1.0 - e.hp / e.mhp) * 60.0;
                    if dd < range && score < bd {
                        bd = score;
                        best = Some(e);
                    }
                }
                if let Some(t) = best {
                    b.ang = (t.y - b.y).atan2(t.x - b.x);
                    self.attack(b, t, dmg * lv(b.lvl, 0.4) * 1.2 * if b.f == 0 && self.lux[5] { 1.5 } else { 1.0 }, out);
                    b.cd = rate;
                    b.flash = 0.1;
                    if matches!(bt, BT::Sentry | BT::Tower | BT::Bunker | BT::Nest | BT::Precinct) && self.on_screen(b.x, b.y) {
                        // brass flying out of the gun
                        let a = b.ang + 1.57;
                        out.parts.push(Part { x: b.x, y: b.y, vx: a.cos() * 60.0 + gen_range(-10.0, 10.0), vy: a.sin() * 60.0 - 20.0, t: 0.0, m: 0.5, c: c(0xd8b040), r: 1.6 });
                    }
                    if matches!(bt, BT::Rocket | BT::Cannon | BT::Mortar) && self.on_screen(b.x, b.y) {
                        for _ in 0..5 {
                            out.parts.push(Part { x: b.x + gen_range(-10.0, 10.0), y: b.y + gen_range(-10.0, 10.0), vx: gen_range(-25.0, 25.0), vy: gen_range(-30.0, -5.0), t: 0.0, m: gen_range(0.8, 1.6), c: c(0xbbbbbb), r: gen_range(6.0, 12.0) });
                        }
                    }
                }
            }
        }
        if b.hp < b.mhp && self.t - b.hit_t > 10.0 {
            b.hp = (b.hp + b.mhp * 0.012 * dt).min(b.mhp);
        }
        if let Some(c) = d.smoke {
            if gen_range(0.0, 1.0) < dt * 3.0 && self.on_screen(b.x, b.y) {
                out.parts.push(Part {
                    x: b.x + gen_range(-12.0, 12.0),
                    y: b.y - d.s * 0.2,
                    vx: gen_range(-6.0, 6.0) + 8.0,
                    vy: -gen_range(14.0, 24.0),
                    t: 0.0,
                    m: gen_range(2.0, 3.5),
                    c,
                    r: gen_range(5.0, 9.0),
                });
            }
        }
    }

    pub fn damage(&mut self, id: u32, d: f32, src: usize, src_id: u32) {
        let t = self.t;
        let Some(e) = self.get_mut(id) else { return };
        if e.hp <= 0.0 {
            return;
        }
        e.hp -= d;
        e.hit_t = t;
        if e.hp <= 0.0 {
            e.killer = Some(src);
            e.killer_id = src_id;
        }
        let (f, x, y, name, wall) = (e.f, e.x, e.y, e.name(), e.is(BT::Wall));
        if src == 0 && f > 0 && f < NG {
            self.att[f] = (self.att[f] - d * 0.015).max(-100.0);
        }
        if src == 0 && f == POL {
            self.heat = (self.heat + d * 0.004).min(100.0);
        }
        if src_id != 0 && src != f {
            self.help.push((f, x, y, src_id));
        }
        if f == 0 && src != 0 && t - self.alert_t > 9.0 && !wall {
            self.alert_t = t;
            self.pings.push((x, y, 0.0));
            self.toast(&format!("{} under attack by {}!", name, fname(src)), true);
            self.sfx(Sfx::Alarm);
        }
    }

    /// Idle fighters near anything that just got hit join the fight against the attacker.
    fn call_for_help(&mut self) {
        if self.help.is_empty() {
            return;
        }
        let reqs: Vec<(usize, f32, f32, u32)> = self.help.drain(..).collect();
        let mut seen = std::collections::HashSet::new();
        for (f, x, y, attacker) in reqs {
            if !seen.insert((f, attacker)) || self.get(attacker).map(|a| a.hp <= 0.0).unwrap_or(true) {
                continue;
            }
            for u in self.ents.iter_mut() {
                if (u.f != f && !self.ally[u.f][f]) || u.is_b() || u.tg != 0 || u.retreat || u.order != Order::None || u.kind == Kind::U(UT::Medic) {
                    continue;
                }
                if (u.x - x).hypot(u.y - y) < 340.0 {
                    u.tg = attacker;
                }
            }
        }
    }


    fn step_v6(&mut self, dt: f32) {
        self.step_ops(dt);
        self.nuke_flash = (self.nuke_flash - dt).max(0.0);
        if let Some(n) = &mut self.nuke_at {
            n.2 += dt;
            if n.2 > 30.0 {
                self.nuke_at = None;
            }
        }
        for f in 1..NG {
            if self.boss_back[f] > 0.0 {
                self.boss_back[f] -= dt;
                if self.boss_back[f] <= 0.0 && self.alive[f] {
                    self.cash[f] += 4000.0;
                    self.ai[f].nw = self.ai[f].nw.min(self.t + 60.0);
                    self.toast(&format!("A new boss has taken over {}. They're regrouping.", fname(f)), true);
                }
            }
        }
        if let Some(w) = &mut self.raid_warn {
            w.4 -= dt;
            if w.4 <= 0.0 {
                self.raid_warn = None;
            }
        }
    }

    // ---------- v6: the nuke ----------
    pub fn can_nuke(&self, foe: usize) -> Result<(), String> {
        if foe == 0 || foe >= NG || !self.alive[foe] {
            return Err("No target".into());
        }
        if self.ally[0][foe] {
            return Err("Allied".into());
        }
        if self.cash[0] < NUKE_COST {
            return Err("Need $10M".into());
        }
        Ok(())
    }
    pub fn nuke(&mut self, foe: usize) -> bool {
        if self.can_nuke(foe).is_err() {
            return false;
        }
        let Some((hx, hy, hid)) = self.ents.iter().find(|e| e.f == foe && e.is(BT::Hq)).map(|e| (e.x, e.y, e.id)) else { return false };
        self.cash[0] -= NUKE_COST;
        let mut ids: Vec<u32> = self.ents.iter().filter(|e| e.f == foe && e.id != hid && (e.x - hx).hypot(e.y - hy) < 1500.0).map(|e| e.id).collect();
        // shuffle, then wipe three quarters of it
        for i in (1..ids.len()).rev() {
            let j = gen_range(0, i + 1);
            ids.swap(i, j);
        }
        let n = (ids.len() as f32 * 0.75).ceil() as usize;
        for id in ids.iter().take(n) {
            if let Some(e) = self.get_mut(*id) {
                e.hp = 0.0;
                e.killer = Some(0);
            }
        }
        if let Some(h) = self.get_mut(hid) {
            h.hp = (h.hp * 0.25).max(1.0);
        }
        self.cash[foe] *= 0.25;
        self.nuke_at = Some((hx, hy, 0.0));
        self.nuke_flash = 1.6;
        self.nukes += 1;
        for k in 0..8 {
            self.fx.push(Fx::new(FxK::Ring, hx, hy, 1.2 + k as f32 * 0.35, 0.0, c(0xfff0c0)));
        }
        self.fx.push(Fx::new(FxK::Boom, hx, hy, 2.5, 900.0, c(0xffd070)));
        for _ in 0..140 {
            let a: f32 = gen_range(0.0, 6.28);
            let r = gen_range(0.0, 1400.0);
            self.fx.push(Fx::new(FxK::Boom, hx + a.cos() * r, hy + a.sin() * r, gen_range(0.6, 1.6), gen_range(40.0, 120.0), c(0xff8a3a)));
        }
        self.heat = 100.0;
        for f in 1..NG {
            if f != foe && self.alive[f] {
                self.att[f] = (self.att[f] - 25.0).max(-100.0);
            }
        }
        self.att[foe] = -100.0;
        self.pings.push((hx, hy, 0.0));
        self.toast(&format!("NUKE! {} wiped out {} things in {}'s base. Every cop in the city is looking at you now.", "The strike", n, fname(foe)), true);
        self.sounds.push((Sfx::Boom, -1.0, -1.0));
        self.sounds.push((Sfx::Alarm, -1.0, -1.0));
        true
    }

    // ---------- v6: covert ops ----------
    pub const OP_NAMES: [&'static str; 3] = ["Steal mix plans", "Steal cash", "Steal weapons"];
    pub fn op_cost(kind: u8) -> f32 {
        [4000.0, 2500.0, 6000.0][kind as usize]
    }
    /// Odds the crew get spotted inside this gang's compound.
    pub fn op_risk(&self, foe: usize) -> f32 {
        let defs = self.ents.iter().filter(|e| e.f == foe && e.done && e.bt().map(|b| b.d().atk.is_some()).unwrap_or(false)).count() as f32;
        if self.lux[7] {
            return 0.0;
        }
        let spies = self.op_crew().iter().filter(|id| self.get(**id).and_then(|e| e.ut()) == Some(UT::Spy)).count() as i32;
        let lvl = self.crew_up[UT::Spy as usize][0] as f32;
        (0.15 + 0.04 * self.hq_lvl(foe).min(10) as f32 + 0.01 * defs.min(20.0) - if self.has(tech::RECRUIT) { 0.05 } else { 0.0 }).clamp(0.1, 0.65) * 0.6f32.powi(spies) * (1.0 - 0.03 * lvl)
    }
    fn op_crew(&self) -> Vec<u32> {
        let busy: Vec<u32> = self.ops.iter().flat_map(|o| o.units.iter().copied()).collect();
        let hq = self.ents.iter().find(|e| e.f == 0 && e.is(BT::Hq)).map(|e| (e.x, e.y)).unwrap_or((0.0, 0.0));
        let mut v: Vec<&Ent> = self
            .ents
            .iter()
            .filter(|e| e.f == 0 && !e.is_b() && e.hp > e.mhp * 0.6 && !e.op && !busy.contains(&e.id) && !matches!(e.ut(), Some(UT::Chem) | Some(UT::Medic) | Some(UT::Courier) | Some(UT::Engineer)) && matches!(e.order, Order::None))
            .collect();
        // spies go first, then whoever is closest to home
        let key = |e: &Ent| (e.x - hq.0).hypot(e.y - hq.1) - if e.ut() == Some(UT::Spy) { 1e6 } else { 0.0 };
        v.sort_by(|a, b| key(a).partial_cmp(&key(b)).unwrap());
        v.into_iter().take(3).map(|e| e.id).collect()
    }
    pub fn can_op(&self, kind: u8, foe: usize) -> Result<(), String> {
        if !self.alive[foe] {
            return Err("Gang is gone".into());
        }
        if self.op_cd[foe] > 0.0 {
            return Err(format!("Lying low {}s", self.op_cd[foe] as i32));
        }
        if self.ops.iter().any(|o| o.foe == foe) {
            return Err("Op under way".into());
        }
        if self.cash[0] < Game::op_cost(kind) {
            return Err(format!("Need {}", Game::op_cost(kind) as i32));
        }
        if self.op_crew().len() < 2 {
            return Err("Need 2 idle crew".into());
        }
        Ok(())
    }
    pub fn start_op(&mut self, kind: u8, foe: usize) -> bool {
        if self.can_op(kind, foe).is_err() {
            return false;
        }
        let Some((hx, hy)) = self.ents.iter().find(|e| e.f == foe && e.is(BT::Hq)).map(|e| (e.x, e.y)) else { return false };
        let units = self.op_crew();
        self.cash[0] -= Game::op_cost(kind);
        let a: f32 = gen_range(0.0, 6.28);
        let (tx, ty) = (hx + a.cos() * 110.0, hy + a.sin() * 110.0);
        for id in &units {
            if let Some(u) = self.get_mut(*id) {
                u.op = true;
                u.hold = false;
                u.retreat = false;
                u.tg = 0;
            }
        }
        self.ops.push(Op { kind, foe, units, stage: 0, t: 0.0, tx, ty, caught: false, loot: String::new() });
        self.op_cd[foe] = 150.0;
        self.toast(&format!("Crew slipped out to {} from {}. They're on their own now.", Game::OP_NAMES[kind as usize].to_lowercase(), fname(foe)), false);
        true
    }
    fn step_ops(&mut self, dt: f32) {
        for c in self.op_cd.iter_mut() {
            *c = (*c - dt).max(0.0);
        }
        let home = self.ents.iter().find(|e| e.f == 0 && e.is(BT::Hq)).map(|e| (e.x, e.y));
        let mut ops = std::mem::take(&mut self.ops);
        let mut keep = vec![];
        for mut op in ops.drain(..) {
            op.units.retain(|id| self.get(*id).map(|u| u.hp > 0.0).unwrap_or(false));
            if op.units.is_empty() || !self.alive[op.foe] || home.is_none() {
                self.toast(&format!("The {} op against {} fell apart.", Game::OP_NAMES[op.kind as usize].to_lowercase(), fname(op.foe)), true);
                continue;
            }
            let (hx, hy) = home.unwrap();
            let (gx, gy) = if op.stage < 2 { (op.tx, op.ty) } else { (hx, hy + 120.0) };
            let mut arrived = 0;
            for (k, id) in op.units.iter().enumerate() {
                let u = self.get_mut(*id).unwrap();
                let (ox, oy) = ((k as f32 - 1.0) * 26.0, (k % 2) as f32 * 20.0);
                u.op = true;
                u.tg = 0;
                u.hold = false;
                u.retreat = false;
                if (u.x - gx - ox).hypot(u.y - gy - oy) < if op.stage < 2 { 150.0 } else { 380.0 } {
                    arrived += 1;
                    if op.stage == 1 {
                        u.order = Order::None;
                    }
                } else {
                    u.order = Order::Move(gx + ox, gy + oy);
                }
            }
            match op.stage {
                0 if arrived == op.units.len() => {
                    op.stage = 1;
                    op.t = 7.0;
                    if gen_range(0.0, 1.0) < self.op_risk(op.foe) {
                        op.caught = true;
                    }
                }
                1 => {
                    op.t -= dt;
                    if op.caught && op.t < 4.0 {
                        // spotted: they drop the job and fight their way out
                        for id in &op.units {
                            if let Some(u) = self.get_mut(*id) {
                                u.op = false;
                                u.order = Order::Move(hx, hy + 120.0);
                            }
                        }
                        self.att[op.foe] -= 25.0;
                        self.toast(&format!("Your crew got spotted inside {}! They're running home under fire.", fname(op.foe)), true);
                        self.pings.push((op.tx, op.ty, 0.0));
                        self.sfx(Sfx::Alarm);
                        continue;
                    }
                    if op.t <= 0.0 {
                        op.loot = self.op_loot(op.kind, op.foe);
                        op.stage = 2;
                    }
                }
                2 if arrived * 2 >= op.units.len().max(1) => {
                    for id in &op.units {
                        if let Some(u) = self.get_mut(*id) {
                            u.op = false;
                            u.order = Order::None;
                            u.ax = u.x;
                            u.ay = u.y;
                        }
                    }
                    self.ops_done += 1;
                    self.add_xp(60.0);
                    self.toast(&format!("Op done: {}", op.loot), false);
                    self.sfx(Sfx::Done);
                    continue;
                }
                _ => {}
            }
            keep.push(op);
        }
        self.ops = keep;
    }
    fn op_loot(&mut self, kind: u8, foe: usize) -> String {
        match kind {
            0 => {
                let left: Vec<usize> = (0..BLENDS.len()).filter(|&i| !self.blends[i]).collect();
                if left.is_empty() {
                    let v = 25000.0;
                    self.cash[0] += v;
                    format!("no new plans, sold the copies for {}.", v as i32)
                } else {
                    let i = left[gen_range(0, left.len())];
                    self.blends[i] = true;
                    format!("stole the plans for {} - mix it at a Mixing lab.", BLENDS[i].name)
                }
            }
            1 => {
                let v = (self.cash[foe] * 0.3).max(3000.0);
                self.cash[foe] = (self.cash[foe] - v).max(0.0);
                self.cash[0] += v;
                format!("lifted ${} from {}'s safe.", v as i32, fname(foe))
            }
            _ => {
                self.crew_dmg = (self.crew_dmg + 0.06).min(1.6);
                format!("stole crates of better guns. Crew damage now x{:.2}.", self.crew_dmg)
            }
        }
    }

    // ---------- v6: steering around buildings ----------
    fn build_bgrid(&mut self) {
        for c in self.bgrid.iter_mut() {
            c.clear();
        }
        for e in &self.ents {
            if let Some(b) = e.bt() {
                if e.hp <= 0.0 || matches!(b, BT::Spikes) {
                    continue;
                }
                let gx = ((e.x / BG) as usize).min(BGN - 1);
                let gy = ((e.y / BG) as usize).min(BGN - 1);
                self.bgrid[gy * BGN + gx].push((e.x, e.y, e.rad(), e.f, b == BT::Wall, e.id));
            }
        }
    }
    /// First building (grown by the walker's radius) hit along a ray, as a distance.
    fn ray_block(&self, u: &Ent, nx: f32, ny: f32, look: f32, gx: f32, gy: f32) -> Option<f32> {
        let r = u.rad() + 4.0;
        let mut best: Option<f32> = None;
        let cx = (u.x / BG) as i32;
        let cy = (u.y / BG) as i32;
        for cyy in (cy - 1).max(0)..=(cy + 1).min(BGN as i32 - 1) {
            for cxx in (cx - 1).max(0)..=(cx + 1).min(BGN as i32 - 1) {
                for &(bx, by, h, f, wall, id) in &self.bgrid[cyy as usize * BGN + cxx as usize] {
                    // v8: crew walk straight through their own side's buildings and walls
                    if id == u.tg || f == u.f || (wall && self.hostile(f, u.f)) {
                        continue;
                    }
                    let hh = h + r;
                    if (gx - bx).abs() < hh && (gy - by).abs() < hh {
                        continue; // the goal is this building
                    }
                    if (u.x - bx).abs() < hh - 3.0 && (u.y - by).abs() < hh - 3.0 {
                        continue; // already overlapping: the push-out handles it
                    }
                    let (mut t0, mut t1) = (0.0f32, look);
                    let mut hit = true;
                    for (o, n, lo, hi) in [(u.x, nx, bx - hh, bx + hh), (u.y, ny, by - hh, by + hh)] {
                        if n.abs() < 1e-6 {
                            if o < lo || o > hi {
                                hit = false;
                            }
                        } else {
                            let (mut a, mut b) = ((lo - o) / n, (hi - o) / n);
                            if a > b {
                                std::mem::swap(&mut a, &mut b);
                            }
                            t0 = t0.max(a);
                            t1 = t1.min(b);
                        }
                    }
                    if hit && t0 <= t1 && best.map(|b| t0 < b).unwrap_or(true) {
                        best = Some(t0);
                    }
                }
            }
        }
        best
    }
    /// Direction to walk in: straight at the goal, or the first clear heading
    /// that bends round whatever is in the way (sticking to the side it picked).
    fn steer(&self, u: &mut Ent, dx: f32, dy: f32, d: f32) -> (f32, f32) {
        let (nx, ny) = (dx / d, dy / d);
        let (gx, gy) = (u.x + dx, u.y + dy);
        let look = d.min(90.0);
        if self.ray_block(u, nx, ny, look, gx, gy).is_none() {
            u.side = 0.0;
            return (nx, ny);
        }
        let first = if u.side != 0.0 { u.side } else if u.id % 2 == 0 { 1.0 } else { -1.0 };
        let probe = look.min(55.0);
        for k in 1..=6 {
            let ang = k as f32 * 0.4363; // 25 degree steps
            for sd in [first, -first] {
                let a = ang * sd;
                let (c, sn) = (a.cos(), a.sin());
                let (vx, vy) = (nx * c - ny * sn, nx * sn + ny * c);
                if self.ray_block(u, vx, vy, probe, gx, gy).is_none() {
                    u.side = sd;
                    return (vx, vy);
                }
            }
        }
        (-nx, -ny) // boxed in: back out
    }

    fn separate(&mut self) {
        let us: Vec<usize> = (0..self.ents.len()).filter(|&i| !self.ents[i].is_b() && self.ents[i].hp > 0.0).collect();
        let bs: Vec<(f32, f32, f32, usize)> = self.ents.iter().filter(|e| e.is_b() && e.hp > 0.0).map(|e| (e.x, e.y, e.rad(), e.f)).collect();
        for a in 0..us.len() {
            let ia = us[a];
            let ra = self.ents[ia].rad();
            for &ib in us.iter().skip(a + 1) {
                if self.ents[ia].op || self.ents[ib].op {
                    continue; // sneaking crew slip through crowds
                }
                let (dx, dy) = (self.ents[ib].x - self.ents[ia].x, self.ents[ib].y - self.ents[ia].y);
                if dx.abs() > 36.0 || dy.abs() > 36.0 {
                    continue;
                }
                let d = dx.hypot(dy).max(0.01);
                // a little elbow room, so the 3D figures don't overlap
                let m = ra + self.ents[ib].rad() + 3.0;
                if d < m {
                    let p = (m - d) / 2.0 / d;
                    self.ents[ia].x -= dx * p;
                    self.ents[ia].y -= dy * p;
                    self.ents[ib].x += dx * p;
                    self.ents[ib].y += dy * p;
                }
            }
            let u = &mut self.ents[ia];
            let moving = u.walk != u.walked;
            u.walked = u.walk;
            for &(bx, by, bh, bf) in &bs {
                // crew pass through buildings (all of them with PHASE on), but don't stop inside one
                let own = bf == u.f || crate::nav::PHASE;
                if own && (u.op || bh < 20.0 || u.order != Order::None) {
                    continue;
                }
                if crate::nav::PHASE && (moving || u.tg != 0) {
                    continue;
                }
                let h2 = bh + ra;
                let (dx, dy) = (u.x - bx, u.y - by);
                if dx.abs() < h2 && dy.abs() < h2 {
                    let px = h2 - dx.abs();
                    let py = h2 - dy.abs();
                    let (px, py) = if own { (if px < py { px.min(1.5) } else { px }, if px < py { py } else { py.min(1.5) }) } else { (px, py) };
                    let sx = if dx >= 0.0 { 1.0 } else { -1.0 };
                    let sy = if dy >= 0.0 { 1.0 } else { -1.0 };
                    if px < py { u.x += sx * px } else { u.y += sy * py }
                }
            }
            u.x = u.x.clamp(10.0, WW - 10.0);
            u.y = u.y.clamp(10.0, WH - 10.0);
        }
    }

    fn step_projs(&mut self, dt: f32) {
        let mut hits = vec![];
        let mut fires = vec![];
        let mut tracers = vec![];
        let mut lobs = vec![];
        let mut blasts = vec![];
        for i in 0..self.projs.len() {
            let tid = self.projs[i].tid;
            let tpos = self.get(tid).filter(|t| t.hp > 0.0).map(|t| (t.x, t.y));
            let p = &mut self.projs[i];
            if let (Some((x, y)), true) = (tpos, !matches!(p.k, PK::Bottle | PK::Lob | PK::Shell)) {
                p.tx = x;
                p.ty = y;
            }
            let (dx, dy) = (p.tx - p.x, p.ty - p.y);
            let d = dx.hypot(dy);
            let s = p.sp * dt;
            if d <= s + 6.0 {
                p.dead = true;
                match p.k {
                    PK::Bottle => fires.push((p.tx, p.ty, p.f, p.d, p.src)),
                    PK::Lob => lobs.push((p.tx, p.ty, p.f, p.d)),
                    PK::Rocket => blasts.push((p.tx, p.ty, p.f, p.d, 65.0)),
                    PK::Shell => blasts.push((p.tx, p.ty, p.f, p.d, 120.0)),
                    _ => {
                        if tpos.is_some() {
                            hits.push((tid, p.d, p.f, p.src));
                        }
                        if p.k == PK::Rifle {
                            tracers.push((p.x0, p.y0, p.tx, p.ty, p.f));
                        }
                    }
                }
            } else {
                p.x += dx / d * s;
                p.y += dy / d * s;
            }
        }
        self.projs.retain(|p| !p.dead);
        for (x0, y0, x, y, f) in tracers {
            let mut fx = Fx::new(FxK::Tracer, x, y, 0.25, 0.0, FAC[f].c);
            fx.x0 = x0;
            fx.y0 = y0;
            self.fx.push(fx);
        }
        for (x, y, f, d, src) in fires {
            let mut fx = Fx::new(FxK::Fire, x, y, 3.0, FIRE_R, c(0xff8a2a));
            fx.f = f;
            fx.dps = d;
            fx.x0 = src as f32;
            self.fx.push(fx);
            self.sounds.push((Sfx::Boom, x, y));
        }
        for (id, d, f, s) in hits {
            self.damage(id, d, f, s);
        }
        for (x, y, f, d) in lobs {
            self.splash(x, y, LOB_R, d, f, 12.0, 2.0);
        }
        for (x, y, f, d, r) in blasts {
            self.blast(x, y, r, d, f);
        }
    }

    /// The color of a laced package: one of the drugs this faction cooks.
    pub fn lace_color(&self, f: usize) -> (Color, &'static str) {
        let drugs: Vec<BT> = self.ents.iter().filter(|e| e.f == f && e.done).filter_map(|e| e.bt()).filter(|b| b.is_lab()).collect();
        let b = if drugs.is_empty() { BT::Lab(0) } else { drugs[gen_range(0, drugs.len())] };
        (b.d().smoke.unwrap_or(WHITE), b.d().product)
    }

    /// Instant splash damage plus a lingering laced cloud.
    pub fn splash(&mut self, x: f32, y: f32, r: f32, dmg: f32, f: usize, cloud_dps: f32, cloud_t: f32) {
        let ids: Vec<(u32, f32, bool)> = self
            .ents
            .iter()
            .filter(|e| self.hostile(e.f, f) && e.hp > 0.0 && self.alive[e.f])
            .map(|e| (e.id, (e.x - x).hypot(e.y - y) - e.rad(), e.is_b()))
            .filter(|t| t.1 < r)
            .map(|(id, d, b)| (id, d, b))
            .collect();
        for (id, d, b) in ids {
            let fall = 1.0 - (d.max(0.0) / r) * 0.5;
            self.damage(id, dmg * fall * if b { 0.6 } else { 1.0 }, f, 0);
        }
        let (col, _) = self.lace_color(f);
        let mut cl = Fx::new(FxK::Pool, x, y, cloud_t, r * 0.85, col);
        cl.f = f;
        cl.dps = cloud_dps;
        self.fx.push(cl);
        self.fx.push(Fx::new(FxK::Boom, x, y, 0.5, r * 0.8, col));
        self.sounds.push((Sfx::Boom, x, y));
    }

    /// Where a faction can launch a laced bomb from: its Compound and launchers.
    pub fn bomb_origin(&self, f: usize, x: f32, y: f32) -> Option<(f32, f32)> {
        self.ents
            .iter()
            .filter(|e| e.f == f && e.done && (e.is(BT::Hq) || e.is(BT::Launcher)))
            .filter(|e| (e.x - x).hypot(e.y - y) <= if e.is(BT::Hq) { BOMB_HQ_RANGE } else { BOMB_LAUNCHER_RANGE })
            .map(|e| (e.x, e.y))
            .next()
    }

    /// Lob a big laced bomb from the base. Returns false if out of range or cooling down.
    pub fn laced_bomb(&mut self, f: usize, x: f32, y: f32) -> bool {
        if self.ai[f].bomb_cd > 0.0 {
            return false;
        }
        let Some((ox, oy)) = self.bomb_origin(f, x, y) else { return false };
        self.ai[f].bomb_cd = BOMB_CD * if f == 0 { self.rm().bomb_cd } else { 1.0 };
        let (col, name) = self.lace_color(f);
        let mut b = Fx::new(FxK::Bomb, x, y, 1.1, BOMB_R, col);
        b.x0 = ox;
        b.y0 = oy;
        b.f = f;
        self.fx.push(b);
        self.sounds.push((Sfx::Throw, ox, oy));
        if f == 0 {
            self.toast(&format!("Laced {} bomb away!", name), false);
        }
        true
    }

    fn step_fx(&mut self, dt: f32) {
        let mut pools = vec![];
        let mut new = vec![];
        let mut bombs = vec![];
        for x in &mut self.fx {
            x.t += dt;
            if x.k == FxK::Flask && x.t >= x.m && !x.done {
                x.done = true;
                let mut p = Fx::new(FxK::Pool, x.x, x.y, 4.5, FLASK_R, ACID);
                p.f = 0;
                p.dps = 34.0;
                new.push(p);
            }
            if x.k == FxK::Bomb && x.t >= x.m && !x.done {
                x.done = true;
                bombs.push((x.x, x.y, x.f));
            }
            if matches!(x.k, FxK::Pool | FxK::Fire) {
                pools.push((x.x, x.y, x.r, x.f, x.dps, x.k, x.x0 as u32));
            }
        }
        if !new.is_empty() {
            self.sfx(Sfx::Boom);
        }
        self.fx.append(&mut new);
        self.fx.retain(|x| x.t < x.m);
        for (x, y, f) in bombs {
            self.splash(x, y, BOMB_R, 150.0, f, 28.0, 3.5);
        }
        for (px, py, r, f, dps, k, src) in pools {
            let ids: Vec<(u32, bool)> = self
                .ents
                .iter()
                .filter(|e| self.hostile(e.f, f) && e.hp > 0.0 && (e.x - px).hypot(e.y - py) < r + e.rad() * 0.5)
                .map(|e| (e.id, e.is_b()))
                .collect();
            let src = if k == FxK::Pool { 0 } else { src };
            for (id, b) in ids {
                self.damage(id, if b { dps * 0.55 } else { dps } * dt, f, src);
            }
            if gen_range(0.0, 1.0) < if k == FxK::Fire { 0.6 } else { 0.3 } {
                let col = if k == FxK::Fire { if gen_range(0.0, 1.0) < 0.5 { c(0xffb02e) } else { c(0x444444) } } else { c(0xb8ff4a) };
                self.parts.push(Part { x: px + gen_range(-r * 0.6, r * 0.6), y: py + gen_range(-r * 0.6, r * 0.6), vx: 0.0, vy: -25.0, t: 0.0, m: 1.0, c: col, r: 4.0 });
            }
        }
    }

    fn step_turf(&mut self, dt: f32) {
        let home = HOMES[0];
        for ti in 0..self.turf.len() {
            let (tx, ty) = (self.turf[ti].x, self.turf[ti].y);
            let mut pres = [0i32; NF];
            for e in self.ents.iter().filter(|e| !e.is_b() && e.hp > 0.0) {
                if (e.x - tx).hypot(e.y - ty) < 110.0 {
                    pres[e.f] += if e.kind == Kind::U(UT::Biker) { 2 } else { 1 };
                }
            }
            let fs: Vec<usize> = (0..NG).filter(|&f| pres[f] > 0).collect();
            if fs.len() != 1 {
                continue;
            }
            let f = fs[0];
            let r = dt * 10.0 * pres[f].min(4) as f32;
            let mut msg: Option<(String, bool, bool)> = None;
            {
                let tf = &mut self.turf[ti];
                if tf.o == f as i32 {
                    tf.p = (tf.p + r).min(100.0);
                } else if tf.o != -1 {
                    tf.p -= r;
                    if tf.p <= 0.0 {
                        if tf.o == 0 {
                            msg = Some((format!("You lost {}.", tf.n), true, false));
                        }
                        tf.o = -1;
                        tf.p = 0.0;
                        tf.c = f as i32;
                    }
                } else {
                    if tf.c != f as i32 {
                        tf.c = f as i32;
                        tf.p = 0.0;
                    }
                    tf.p += r;
                    if tf.p >= 100.0 {
                        tf.o = f as i32;
                        tf.p = 100.0;
                        if f == 0 {
                            msg = Some((format!("You took {}. +$4/s and more turf.", tf.n), false, true));
                            self.xp_pending += 60.0;
                        } else if (tf.x - home.0).hypot(tf.y - home.1) < 1500.0 {
                            msg = Some((format!("{} took {}.", fname(f), tf.n), true, false));
                        }
                    }
                }
            }
            if self.xp_pending > 0.0 {
                let x = self.xp_pending;
                self.xp_pending = 0.0;
                self.add_xp(x);
            }
            if let Some((s, bad, good)) = msg {
                self.toast(&s, bad);
                if good {
                    self.sfx(Sfx::Done);
                }
            }
        }
    }

    fn deaths(&mut self) {
        if !self.ents.iter().any(|e| e.hp <= 0.0) {
            return;
        }
        let dead: Vec<Ent> = self.ents.iter().filter(|e| e.hp <= 0.0).cloned().collect();
        self.ents.retain(|e| e.hp > 0.0);
        self.reindex();
        for e in dead {
            let k = e.killer;
            // veterancy for whoever landed the killing blow
            if e.killer_id != 0 && !e.is_b() {
                let mut ranked: Option<(String, f32, f32, usize)> = None;
                if let Some(kr) = self.get_mut(e.killer_id) {
                    let before = kr.rank();
                    kr.kills += 1;
                    if kr.rank() > before {
                        kr.mhp = (kr.mhp * 1.15).round();
                        kr.hp = (kr.hp + kr.mhp * 0.3).min(kr.mhp);
                        ranked = Some((kr.name().to_string(), kr.x, kr.y, kr.f));
                    }
                }
                if let Some((n, x, y, f)) = ranked {
                    self.fx.push(Fx::new(FxK::Ring, x, y, 0.7, 0.0, c(0xffd84a)));
                    if f == 0 {
                        self.toast(&format!("Your {} ranked up: more damage and health.", n), false);
                    }
                }
            }
            match e.kind {
                Kind::B(bt) => {
                    self.fx.push(Fx::new(FxK::Boom, e.x, e.y, 0.9, bt.d().s, WHITE));
                    if let Ok(mut sc) = SCARS.lock() {
                        sc.retain(|q| q.3 <= self.t && self.t - q.3 < 240.0);
                        if sc.len() > 80 {
                            sc.remove(0);
                        }
                        sc.push((e.x, e.y, bt.d().s, self.t));
                    }
                    for _ in 0..16 {
                        self.parts.push(Part {
                            x: e.x + gen_range(-20.0, 20.0), y: e.y + gen_range(-20.0, 20.0),
                            vx: gen_range(-30.0, 30.0), vy: gen_range(-40.0, -10.0), t: 0.0, m: gen_range(1.5, 3.0),
                            c: c(0x555555), r: gen_range(8.0, 16.0),
                        });
                    }
                    self.sounds.push((Sfx::Boom, e.x, e.y));
                    if let (BT::Front(_), Some(kf)) = (bt, k) {
                        if kf != e.f {
                            let loot = (bt.d().cost as f32 * 0.3).round();
                            self.cash[kf] += loot;
                            if kf == 0 {
                                self.add_xp(loot / 5.0);
                                self.floats.push(Float { x: e.x, y: e.y, s: format!("+${}", loot), t: 0.0 });
                                self.toast(&format!("Trashed {}'s {} and emptied the register: +${}", fname(e.f), bt.d().name, loot), false);
                                self.sfx(Sfx::Cash);
                            } else if e.f == 0 {
                                self.toast(&format!("{} burned down your {}. The lot is back on the market.", fname(kf), bt.d().name), true);
                                if kf == POL {
                                    self.cop_say("front");
                                }
                            }
                        }
                    }
                    if bt.is_lab() {
                        if let Some(kf) = k {
                            if kf != e.f {
                                let loot = (bt.d().cost as f32 * 0.6 * e.lvl as f32).round();
                                self.cash[kf] += loot;
                                if kf == 0 {
                                    self.st.raided += loot as i32;
                                    self.add_xp(loot / 5.0);
                                    self.floats.push(Float { x: e.x, y: e.y, s: format!("+${}", loot), t: 0.0 });
                                    self.toast(&format!("Raided {}'s {} and took their {}: +${}", fname(e.f), bt.d().name, bt.d().product, loot), false);
                                    self.sfx(Sfx::Cash);
                                }
                            }
                        }
                    }
                    if e.f == 0 && k.is_some() {
                        self.st.lost += 1;
                    }
                    if bt == BT::Hq {
                        self.eliminate(e.f, k);
                    }
                }
                Kind::U(ut) => {
                    self.fx.push(Fx::new(FxK::Die, e.x, e.y, 0.5, 0.0, FAC[e.f].c));
                    if let Ok(mut v) = FALLEN.lock() {
                        v.retain(|d| d.t <= self.t && self.t - d.t < 4.0);
                        if v.len() > 60 {
                            v.remove(0);
                        }
                        v.push(Fallen { ut, f: e.f, id: e.id, x: e.x, y: e.y, ang: e.ang, t: self.t });
                    }
                    if e.f != 0 && k == Some(0) {
                        self.st.kills += 1;
                        if e.f == POL && e.role == Role::Raid && self.police_raiding() == 0 {
                            self.cop_say("beaten");
                        }
                        self.add_xp(4.0 + ut.d().cost as f32 / 8.0);
                        for a in 1..NG {
                            if a != e.f && self.hostile(a, e.f) {
                                self.att[a] = (self.att[a] + 0.8).min(100.0);
                            }
                        }
                    }
                    if ut == UT::Chem {
                        self.hero_t = 30.0;
                        self.toast(&format!("{} is down. Back in 30 seconds.", ldr().short), true);
                    }
                }
            }
        }
        if self.ents.iter().any(|e| e.hp <= 0.0) {
            self.deaths();
        }
    }

    fn eliminate(&mut self, f: usize, k: Option<usize>) {
        self.alive[f] = false;
        // whoever took the Compound takes over everything left standing
        let heir = k.filter(|&w| w != f && self.alive[w]);
        let mut taken = 0;
        for e in self.ents.iter_mut().filter(|e| e.f == f) {
            match (heir, e.is_b() && !e.is(BT::Hq) && e.hp > 0.0) {
                (Some(w), true) => {
                    e.f = w;
                    e.q.clear();
                    e.rally = None;
                    e.tg = 0;
                    e.hp = e.hp.max(e.mhp * 0.4);
                    taken += 1;
                }
                _ => {
                    e.hp = 0.0;
                    e.killer = None;
                    e.killer_id = 0;
                }
            }
        }
        for t in self.turf.iter_mut().filter(|t| t.o == f as i32) {
            match heir {
                Some(w) => {
                    t.o = w as i32;
                    t.p = 100.0;
                }
                None => {
                    t.o = -1;
                    t.p = 0.0;
                }
            }
        }
        if let Some(w) = heir {
            // the old Compound's ground becomes an outpost of the winner
            let (hx, hy) = HOMES[f];
            self.add_b(BT::Outpost, w, hx, hy, true);
            if w == 0 {
                self.toast(&format!("You took over {}'s territory: {} buildings and all their turf are yours now.", fname(f), taken), false);
            }
        }
        if f == 0 {
            self.over = 2;
            return;
        }
        if k == Some(0) {
            if !self.v8.cines.iter().any(|c| c.kind == 1 && c.f == f) {
                self.cine_takedown(f, "Your crew burned their Compound. Their boss is dead, and every building and block they had is yours.");
            }
            self.cash[0] += 800.0;
            self.floats.push(Float { x: HOMES[f].0, y: HOMES[f].1, s: "+$800".into(), t: 0.0 });
            self.toast(&format!("{} has been wiped out by you. +$800.", fname(f)), false);
            self.add_xp(400.0);
        } else {
            self.toast(&format!("{} has been wiped out.", fname(f)), false);
        }
        self.check_alliance_win();
    }

    // ---------- rival gang AI ----------
    fn ai_think(&mut self, f: usize) {
        let dd = self.diff.d();
        let t = self.t;
        let Some(hq) = self.ents.iter().find(|e| e.f == f && e.is(BT::Hq)).cloned() else { return };
        let frozen = self.ai[f].dis_frozen > 0.0;
        if frozen {
            self.ai[f].bt = 3.0;
        }
        let cnt = |g: &Game, k: BT| g.ents.iter().filter(|e| e.f == f && e.is(k)).count() as i32;
        let lvl = hq.lvl;

        // --- build ---
        self.ai[f].bt -= 1.0;
        if self.ai[f].bt <= 0.0 {
            self.ai[f].bt = 7.0 / dd.bld;
            let need_safe = (cnt(self, BT::Safe) + ((self.pop_of(f) + 3 - self.cap_of(f)) as f32 / 6.0).ceil().max(0.0) as i32).min(12);
            let m = |n: f32, cap: i32| (n as i32).clamp(0, cap);
            let labs = self.ents.iter().filter(|e| e.f == f && e.bt().map(|b| b.is_lab()).unwrap_or(false)).count() as i32;
            let gt = gtype(f);
            let fo = gt.fort;
            let want_labs = m((2.0 + t / 55.0) * gt.labs, 22);
            let mut want: Vec<(BT, i32)> = vec![
                (BT::Crew, if t > 25.0 { 1 } else { 0 }),
                (BT::Tower, m((1.0 + t / 110.0) * fo, 6)),
                (BT::Sentry, m((t - 80.0) / 110.0 * fo, 6)),
                (BT::Safe, need_safe),
                (BT::Clinic, if t > 240.0 { 1 } else { 0 }),
                (BT::Bunker, m((t - 150.0) / 140.0 * fo, 4)),
                (BT::Stash, if t > 200.0 { 1 + (t > 600.0) as i32 } else { 0 }),
                (BT::Armory, if lvl >= 2 { 1 } else { 0 }),
                (BT::Flamer, if lvl >= 2 { m((t - 280.0) / 180.0 * fo, 3) } else { 0 }),
                (BT::Nest, if lvl >= 2 { m((t - 300.0) / 200.0 * fo, 3) } else { 0 }),
                (BT::Launcher, if lvl >= 2 { m((t - 330.0) / 220.0, 2) } else { 0 }),
                (BT::Shock, if lvl >= 3 { m((t - 450.0) / 220.0 * fo, 3) } else { 0 }),
                (BT::Mortar, if lvl >= 3 { m((t - 500.0) / 260.0 * fo, 2) } else { 0 }),
                (BT::Rocket, if lvl >= 4 { m((t - 650.0) / 280.0 * fo, 2) } else { 0 }),
                (BT::Pawn, if t > 330.0 { 1 } else { 0 }),
                (BT::Crew, if t > 360.0 { 2 + (t > 800.0) as i32 } else { 1 }),
                (BT::Wall, if t > 160.0 { m(t / 55.0 * fo, 16) } else { 0 }),
            ];
            if labs < want_labs {
                // newest tier it has unlocked, random drug within it; cheap tier-1 labs early on
                let tier = if labs < 3 { 1 } else { gen_range(1, lvl.min(4) as i32 + 1) as u8 };
                let pool: Vec<u8> = (0..LABS.len() as u8).filter(|&i| LABS[i as usize].req == tier).collect();
                let pick = BT::Lab(pool[gen_range(0, pool.len())]);
                let at = if labs < 2 || gen_range(0.0, 1.0) < 0.5 { 0 } else { 3 };
                want.insert(at, (pick, cnt(self, pick) + 1));
            }
            for (k, n) in want {
                if cnt(self, k) < n && self.req_ok(k, f) {
                    if self.cash[f] < k.d().cost as f32 {
                        break; // save up for it
                    }
                    let ter = BT::Hq.d().ter + 120.0 * (lvl as f32 - 1.0);
                    let maxr = if k.d().atk.is_some() || k == BT::Wall { ter - 20.0 } else { ter - 60.0 };
                    let defense = k.d().atk.is_some() || k == BT::Wall;
                    // face defenses toward the player's side most of the time
                    let toward = self.ents.iter().find(|e| e.f == 0 && e.is(BT::Hq)).map(|e| (e.y - hq.y).atan2(e.x - hq.x));
                    for _ in 0..40 {
                        let a = match toward {
                            Some(ta) if defense && gen_range(0.0, 1.0) < 0.6 => ta + gen_range(-1.3, 1.3),
                            _ => gen_range(0.0, 6.28f32),
                        };
                        let r = if defense { gen_range((maxr * 0.55).max(110.0), maxr) } else { gen_range(110.0, maxr) };
                        let x = (hq.x + a.cos() * r).round();
                        let y = (hq.y + a.sin() * r).round();
                        if self.can_place(k, f, x, y) {
                            self.cash[f] -= k.d().cost as f32;
                            self.add_b(k, f, x, y, false);
                            break;
                        }
                    }
                    break;
                }
            }
        }
        // --- upgrades ---
        let hq_need = [0.0, 240.0, 520.0, 860.0, 9e9][lvl.min(4) as usize] / dd.bld;
        let hq_go = if lvl < 4 { t > hq_need } else { lvl < self.ai_hq_target(f) && lvl < MAX_LVL };
        if hq_go && self.cash[f] > self.up_cost(&hq) as f32 + 150.0 {
            self.cash[f] -= self.up_cost(&hq) as f32;
            self.level_up(hq.id);
        }
        let trainers_all: Vec<Ent> = self.ents.iter().filter(|e| e.f == f && e.done && e.bt().map(|b| !b.d().train.is_empty()).unwrap_or(false)).cloned().collect();
        if t > 420.0 {
            if let Some(c0) = trainers_all.iter().find(|b| b.is(BT::Crew) && b.lvl < 2) {
                if self.cash[f] > self.up_cost(c0) as f32 + 200.0 {
                    self.cash[f] -= self.up_cost(c0) as f32;
                    self.level_up(c0.id);
                }
            }
        }
        if self.cash[f] > 1000.0 {
            if let Some(l) = self.ents.iter().find(|e| e.f == f && e.done && e.lvl < lvl.min(MAX_LVL) && e.bt().map(|b| b.is_lab() || b.d().atk.is_some()).unwrap_or(false) && self.cash[f] >= self.up_cost(e) as f32).cloned() {
                self.cash[f] -= self.up_cost(&l) as f32;
                self.level_up(l.id);
            }
        }
        // --- train a balanced army ---
        let us: Vec<UT> = self.ents.iter().filter(|e| e.f == f && !e.is_b()).filter_map(|e| e.ut()).collect();
        let total = us.len().max(1) as f32;
        let trainers: Vec<&Ent> = trainers_all.iter().filter(|b| b.q.len() < 2).collect();
        // read the main enemy's army and train counters
        let foe = if self.hostile(0, f) && self.alive[0] { 0 } else { (1..NG).find(|&x| self.hostile(x, f) && self.alive[x]).unwrap_or(0) };
        let (mut f_ranged, mut f_melee, mut f_def) = (0.0f32, 0.0f32, 0.0f32);
        for e in self.ents.iter().filter(|e| e.f == foe) {
            match e.kind {
                Kind::U(_) if e.ranged() => f_ranged += 1.0,
                Kind::U(_) => f_melee += 1.0,
                Kind::B(b) if b.d().atk.is_some() => f_def += 1.0,
                _ => {}
            }
        }
        let fr = f_ranged / (f_ranged + f_melee).max(1.0);
        if !frozen && !trainers.is_empty() && self.pop_of(f) < self.cap_of(f) {
            let b = trainers[gen_range(0, trainers.len())];
            let opts: Vec<UT> = b.bt().unwrap().d().train.iter().copied().filter(|k| !(*k == UT::Enforcer && b.lvl < 2)).collect();
            // lots of enemy shooters: close the gap with bikers and armor; lots of brawlers: shoot them;
            // lots of towers: bring snipers
            let mix = |k: UT| match k {
                UT::Thug => 0.22 + (1.0 - fr) * 0.05,
                UT::Biker => 0.08 + fr * 0.12,
                UT::Shooter => 0.2 + (1.0 - fr) * 0.15,
                UT::Enforcer => 0.08 + fr * 0.1,
                UT::Sniper => 0.05 + (f_def / 12.0).min(0.12),
                UT::Firebug => 0.06 + (1.0 - fr) * 0.05,
                UT::Medic => 0.09,
                UT::Chem | UT::Cop | UT::Swat | UT::Spy | UT::Courier | UT::Engineer => 0.0,
            };
            let gm = gtype(f).mix;
            let mix = |k: UT| {
                let i = match k { UT::Thug => 0, UT::Biker => 1, UT::Shooter => 2, UT::Enforcer => 3, UT::Sniper => 4, UT::Firebug => 5, _ => 6 };
                mix(k) * gm[i]
            };
            let need = |k: UT| mix(k) - us.iter().filter(|x| **x == k).count() as f32 / total + gen_range(0.0, 0.08);
            let mut k = UT::Thug;
            let mut best = f32::MIN;
            for o in opts {
                let v = need(o);
                if v > best {
                    best = v;
                    k = o;
                }
            }
            let bid = b.id;
            if self.cash[f] >= k.d().cost as f32 + 60.0 && self.pop_of(f) + k.d().pop <= self.cap_of(f) {
                self.cash[f] -= k.d().cost as f32;
                if let Some(b) = self.get_mut(bid) {
                    b.q.push(k);
                }
            }
        }
        // --- defend home: everyone not raiding converges on intruders ---
        let mine: Vec<(f32, f32)> = self.ents.iter().filter(|e| e.f == f && e.is_b()).map(|e| (e.x, e.y)).collect();
        let thr = self
            .ents
            .iter()
            .filter(|e| self.hostile(e.f, f) && !e.is_b() && e.hp > 0.0 && !e.op)
            .filter(|e| (e.x - hq.x).hypot(e.y - hq.y) < 700.0 || mine.iter().any(|m| (m.0 - e.x).hypot(m.1 - e.y) < 330.0))
            .min_by(|a, b| (a.x - hq.x).hypot(a.y - hq.y).partial_cmp(&(b.x - hq.x).hypot(b.y - hq.y)).unwrap())
            .map(|e| (e.x, e.y, e.id));
        if let Some((x, y, _)) = thr {
            // bomb the biggest cluster of intruders
            let n = self.ents.iter().filter(|e| self.hostile(e.f, f) && !e.is_b() && (e.x - x).hypot(e.y - y) < BOMB_R).count();
            if n >= 3 && self.ai[f].bomb_cd <= 0.0 && gen_range(0.0, 1.0) < 0.5 {
                self.laced_bomb(f, x, y);
            }
        }
        if let Some((x, y, id)) = thr {
            // defenders gang up on one intruder at a time
            let focus = self.focus_target(f, x, y, 260.0).unwrap_or(id);
            for u in self.ents.iter_mut().filter(|u| u.f == f && !u.is_b() && u.role != Role::Raid && !u.retreat) {
                let near = (u.x - x).hypot(u.y - y);
                if u.tg == 0 || near < 260.0 {
                    if near < 320.0 { u.tg = focus } else if u.tg == 0 { u.order = Order::AMove(x + gen_range(-30.0, 30.0), y + gen_range(-30.0, 30.0)) }
                }
            }
        }
        // buy a storefront now and then
        if !frozen && t > 300.0 && gen_range(0.0, 1.0) < 0.05 {
            let owned = self.ents.iter().filter(|e| e.f == f && matches!(e.bt(), Some(BT::Front(_)))).count();
            if owned < 3 {
                let best = (0..self.lots.len())
                    .filter(|&i| self.lot_owner(i).is_none() && self.cash[f] > BT::Front(self.lots[i].0).d().cost as f32 + 600.0)
                    .min_by(|&a, &b| {
                        let da = (self.lots[a].1 - hq.x).hypot(self.lots[a].2 - hq.y);
                        let db = (self.lots[b].1 - hq.x).hypot(self.lots[b].2 - hq.y);
                        da.partial_cmp(&db).unwrap()
                    });
                if let Some(i) = best {
                    if (self.lots[i].1 - hq.x).hypot(self.lots[i].2 - hq.y) < 4000.0 {
                        self.buy_lot(f, i);
                    }
                }
            }
        }
        // --- turf grabbing, bikers first ---
        self.ai[f].turf_t -= 1.0;
        if self.ai[f].turf_t <= 0.0 {
            self.ai[f].turf_t = 40.0 / dd.bld;
            let mut cands: Vec<(f32, f32, f32)> = self.turf.iter().filter(|x| x.o != f as i32).map(|x| (x.x, x.y, (x.x - hq.x).hypot(x.y - hq.y))).collect();
            cands.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap());
            let mut idle: Vec<(u32, bool)> = self
                .ents
                .iter()
                .filter(|u| u.f == f && !u.is_b() && u.role == Role::Guard && u.order == Order::None && u.ut() != Some(UT::Medic))
                .map(|u| (u.id, u.ut() == Some(UT::Biker)))
                .collect();
            idle.sort_by_key(|u| !u.1);
            if let Some(&(tx, ty, d)) = cands.first() {
                if idle.len() >= 4 && d < 4000.0 {
                    for (i, (id, _)) in idle.iter().take(3).enumerate() {
                        let u = self.get_mut(*id).unwrap();
                        u.role = Role::Turf;
                        u.order = Order::AMove(tx + i as f32 * 20.0 - 20.0, ty + gen_range(-20.0, 20.0));
                    }
                }
            }
        }
        let turf_pos: Vec<(f32, f32, i32)> = self.turf.iter().map(|t| (t.x, t.y, t.o)).collect();
        for u in self.ents.iter_mut().filter(|u| u.f == f && u.role == Role::Turf && u.order == Order::None && u.tg == 0) {
            let tt = turf_pos.iter().find(|t| (t.0 - u.x).hypot(t.1 - u.y) < 130.0);
            if tt.map(|t| t.2 == f as i32).unwrap_or(true) {
                u.role = Role::Guard;
                u.ax = u.x;
                u.ay = u.y;
            }
        }
        if !frozen || self.ai[f].phase > 0 {
            self.ai_waves(f, &hq);
        }
    }

    /// Raids: pick a valuable target, gather the squad at a staging point out of tower range,
    /// attack together, go after labs first, and pull back if the raid is getting wiped.
    fn ai_waves(&mut self, f: usize, hq: &Ent) {
        let dd = self.diff.d();
        let t = self.t;
        let raiders: Vec<u32> = self.ents.iter().filter(|u| u.f == f && u.role == Role::Raid).map(|u| u.id).collect();
        let (phase, nw, wave) = (self.ai[f].phase, self.ai[f].nw, self.ai[f].wave);
        if phase == 3 {
            return; // busy with a joint attack
        }
        if phase == 0 && t >= nw {
            let army: Vec<u32> = self
                .ents
                .iter()
                .filter(|u| u.f == f && !u.is_b() && u.role == Role::Guard && !u.retreat && u.hp > u.mhp * 0.6)
                .map(|u| u.id)
                .collect();
            let need = (5 + wave * 3).min(40) as usize;
            if army.len() >= need + 3 || (t > nw + 60.0 && army.len() >= 8) {
                // rest periods: nobody starts on you during a calm, and only one gang raids you at a time
                let me_ok = t >= self.calm_until && self.raid_on_me().is_none();
                let foes: Vec<usize> = (0..NG).filter(|&x| self.hostile(x, f) && self.alive[x] && (x != 0 || me_ok)).collect();
                if foes.is_empty() {
                    return;
                }
                let tf = if foes.contains(&0) && gen_range(0.0, 1.0) < 0.65 { 0 } else { foes[gen_range(0, foes.len())] };
                // value per distance, discounted by how well defended it is; skip what the army can't crack
                let army_pow: f32 = army.iter().filter_map(|id| self.get(*id)).map(|u| Game::power(u, self.dmg_mult[f])).sum();
                if self.ai[f].dis_frozen > 0.0 {
                    return;
                }
                let cands: Vec<(f32, f32, f32)> = self
                    .ents
                    .iter()
                    .filter(|e| e.f == tf && e.is_b())
                    .map(|e| {
                        let b = e.bt().unwrap();
                        let val = if b.is_lab() { b.d().cost as f32 + 200.0 } else if b == BT::Hq { 400.0 } else if let BT::Front(_) = b { b.d().cost as f32 * 0.4 } else { b.d().cost as f32 * 0.3 };
                        let d = (e.x - hq.x).hypot(e.y - hq.y);
                        (e.x, e.y, val / (d + 600.0))
                    })
                    .collect();
                let target = cands
                    .iter()
                    .map(|&(x, y, v)| {
                        let def = self.power_near(Some(tf), f, x, y, 420.0);
                        (x, y, if def > army_pow * 0.8 { v * 0.05 } else { v / (1.0 + def / 60.0) })
                    })
                    .max_by(|a, b| a.2.partial_cmp(&b.2).unwrap());
                if let Some((tx, ty, _)) = target {
                    let (dx, dy) = (hq.x - tx, hq.y - ty);
                    let d = dx.hypot(dy).max(1.0);
                    let back = 650.0f32.min(d * 0.6);
                    // flank: gather on whichever side of the target has the fewest guns
                    let base = dy.atan2(dx);
                    let mut stage = (tx + dx / d * back, ty + dy / d * back);
                    let mut best = f32::MAX;
                    let mut best_off = 0.0f32;
                    let mut opts = vec![];
                    for off in [-1.4f32, -0.9, -0.45, 0.0, 0.45, 0.9, 1.4] {
                        let a = base + off;
                        let p = ((tx + a.cos() * back).clamp(100.0, WW - 100.0), (ty + a.sin() * back).clamp(100.0, WH - 100.0));
                        let sc = self.power_near(Some(tf), f, p.0, p.1, 450.0) + off.abs() * 15.0;
                        opts.push((off, p, sc));
                        if sc < best {
                            best = sc;
                            stage = p;
                            best_off = off;
                        }
                    }
                    // a second prong comes in from another side to split the defense
                    let send: Vec<u32> = army[..army.len() - 3].to_vec();
                    let two = wave >= 1 && send.len() >= 10;
                    let stage2 = opts
                        .iter()
                        .filter(|o| (o.0 - best_off).abs() >= 0.85)
                        .min_by(|a, b| a.2.partial_cmp(&b.2).unwrap())
                        .map(|o| o.1)
                        .unwrap_or(stage);
                    let split = if two { send.len() * 3 / 5 } else { send.len() };
                    for (i, id) in send.iter().enumerate() {
                        let u = self.get_mut(*id).unwrap();
                        u.role = Role::Raid;
                        u.tg = 0;
                        let a = i as f32 * 2.4;
                        let r = 20.0 + (i as f32).sqrt() * 22.0;
                        let st = if i < split { stage } else { stage2 };
                        u.order = Order::Move(st.0 + a.cos() * r, st.1 + a.sin() * r);
                    }
                    self.ai[f].stage2 = stage2;
                    self.ai[f].group2 = send[split..].to_vec();
                    let a = &mut self.ai[f];
                    a.tf = tf;
                    a.phase = 1;
                    a.stage = stage;
                    a.target = (tx, ty);
                    a.gather_t = 0.0;
                    a.wave_size = send.len();
                    a.wave += 1;
                    a.nw = t + (dd.gap - a.wave as f32 * 6.0).max(60.0);
                    if tf == 0 {
                        if let Some(al) = (1..NG).find(|&a| self.alive[a] && self.ally[0][a]) {
                            self.toast(&format!("{}: \"Heads up, {} is gathering {} crew to hit you. We'll send help.\"", fname(al), fname(f), send.len()), false);
                            // allies send a squad to meet the raid
                            let helpers: Vec<u32> = self.ents.iter().filter(|e| e.f == al && !e.is_b() && e.role == Role::Guard && !e.retreat).map(|e| e.id).take(5).collect();
                            for id in helpers {
                                if let Some(u) = self.get_mut(id) {
                                    u.order = Order::AMove(stage.0 + gen_range(-80.0, 80.0), stage.1 + gen_range(-80.0, 80.0));
                                }
                            }
                        }
                        let dir = |x: f32, y: f32| {
                            let (px, py) = self.ents.iter().find(|e| e.f == 0 && e.is(BT::Hq)).map(|e| (e.x, e.y)).unwrap_or((x, y));
                            let a = (y - py).atan2(x - px).to_degrees();
                            ["east", "south-east", "south", "south-west", "west", "north-west", "north", "north-east"][(((a + 360.0 + 22.5) % 360.0) / 45.0) as usize % 8]
                        };
                        let dname = dir(stage.0, stage.1);
                        let msg = if two {
                            format!("{} is planning a two-pronged raid: {} crew from the {} and {} from the {}!", fname(f), split, dir(stage.0, stage.1), send.len() - split, dir(stage2.0, stage2.1))
                        } else {
                            format!("{} is massing {} crew to hit you from the {}!", fname(f), send.len(), dir(stage.0, stage.1))
                        };
                        self.toast(&msg, true);
                        self.raid_warn = Some((f, stage.0, stage.1, send.len() as i32, 40.0));
                        self.cine_raid(f, stage.0, stage.1, send.len(), dname);
                        if two {
                            self.pings.push((stage2.0, stage2.1, 0.0));
                        }
                        self.sfx(Sfx::Alarm);
                        self.alert_t = t;
                        self.pings.push((stage.0, stage.1, 0.0));
                    }
                }
            }
        }
        let a = self.ai[f].clone();
        match a.phase {
            1 => {
                self.ai[f].gather_t += 1.0;
                let near = raiders.iter().filter(|id| self.get(**id).map(|u| (u.x - a.stage.0).hypot(u.y - a.stage.1) < 220.0).unwrap_or(false)).count();
                if raiders.is_empty() {
                    self.ai[f].phase = 0;
                    if a.tf == 0 {
                        self.calm_until = self.calm_until.max(t + dd.rest);
                    }
                } else if near as f32 >= (raiders.len() - a.group2.len().min(raiders.len())) as f32 * 0.7 || self.ai[f].gather_t > 35.0 {
                    // siege crew (snipers, enforcers) go for the guns first; the rest hit the target
                    let tf = a.tf;
                    let defs: Vec<(u32, f32, f32)> = self.ents.iter().filter(|e| e.f == tf && e.done && e.bt().map(|b| b.d().atk.is_some()).unwrap_or(false) && (e.x - a.target.0).hypot(e.y - a.target.1) < 700.0).map(|e| (e.id, e.x, e.y)).collect();
                    for (i, id) in raiders.iter().enumerate() {
                        if let Some(u) = self.get_mut(*id) {
                            let ang = i as f32 * 2.4;
                            u.order = Order::AMove(a.target.0 + ang.cos() * 50.0, a.target.1 + ang.sin() * 50.0);
                            if matches!(u.ut(), Some(UT::Sniper) | Some(UT::Enforcer)) {
                                if let Some(d) = defs.iter().min_by(|p, q| (p.1 - u.x).hypot(p.2 - u.y).partial_cmp(&(q.1 - u.x).hypot(q.2 - u.y)).unwrap()) {
                                    u.tg = d.0;
                                    u.order = Order::Atk(d.0);
                                }
                            }
                        }
                    }
                    self.ai[f].phase = 2;
                    if tf == 0 {
                        self.toast(&format!("{}'s raid is moving in now!", fname(f)), true);
                    }
                }
            }
            2 => {
                // pull back if the raid has been mostly wiped out, or it's clearly outgunned
                let (mut cx, mut cy, mut pw) = (0.0, 0.0, 0.0);
                for id in &raiders {
                    if let Some(u) = self.get(*id) {
                        cx += u.x;
                        cy += u.y;
                        pw += Game::power(u, self.dmg_mult[f]);
                    }
                }
                let n = raiders.len().max(1) as f32;
                let (cx, cy) = (cx / n, cy / n);
                let enemy = self.power_near(Some(a.tf), f, cx, cy, 420.0);
                self.ai[f].gather_t += 1.0;
                let outgunned = (raiders.len() * 10 < a.wave_size * 6 && pw < enemy * 0.45) || self.ai[f].gather_t > 200.0;
                if let Some(focus) = self.focus_target(f, cx, cy, 300.0) {
                    let fp = self.get(focus).map(|e| (e.x, e.y)).unwrap();
                    for id in &raiders {
                        if let Some(u) = self.get_mut(*id) {
                            if !u.retreat && (u.x - fp.0).hypot(u.y - fp.1) < 340.0 && u.ut() != Some(UT::Medic) {
                                u.tg = focus;
                            }
                        }
                    }
                }
                if raiders.len() * 10 < a.wave_size * 3 || outgunned {
                    for id in &raiders {
                        if let Some(u) = self.get_mut(*id) {
                            u.role = Role::Guard;
                            u.tg = 0;
                            u.order = Order::Move(hq.x + gen_range(-120.0, 120.0), hq.y + gen_range(-120.0, 120.0));
                        }
                    }
                    self.ai[f].phase = 0;
                    if a.tf == 0 {
                        self.calm_until = self.calm_until.max(t + dd.rest);
                    }
                } else {
                    let tf = a.tf;
                    if !self.alive[tf] || !self.hostile(tf, f) {
                        for id in &raiders {
                            if let Some(u) = self.get_mut(*id) {
                                u.role = Role::Guard;
                                u.tg = 0;
                                u.order = Order::Move(hq.x + gen_range(-120.0, 120.0), hq.y + gen_range(-120.0, 120.0));
                            }
                        }
                        self.ai[f].phase = 0;
                    if a.tf == 0 {
                        self.calm_until = self.calm_until.max(t + dd.rest);
                    }
                        return;
                    }
                    let targets: Vec<(f32, f32, bool)> = self.ents.iter().filter(|e| e.f == tf && e.is_b()).map(|e| (e.x, e.y, e.bt().unwrap().is_lab())).collect();
                    for u in self.ents.iter_mut().filter(|u| u.f == f && u.role == Role::Raid && u.order == Order::None && u.tg == 0 && !u.retreat) {
                        let score = |p: &(f32, f32, bool)| (p.0 - u.x).hypot(p.1 - u.y) - if p.2 { 250.0 } else { 0.0 };
                        let best = targets.iter().min_by(|a, b| score(a).partial_cmp(&score(b)).unwrap());
                        if let Some(&(x, y, _)) = best {
                            u.order = Order::AMove(x + gen_range(-40.0, 40.0), y + gen_range(-40.0, 40.0));
                        } else {
                            u.role = Role::Guard;
                            u.order = Order::Move(hq.x + gen_range(-100.0, 100.0), hq.y + gen_range(-100.0, 100.0));
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

/// Storefront lots: block centers away from gang homes and turf, spread out,
/// with the pricier businesses toward the middle of the city.
pub fn make_lots() -> Vec<(u8, f32, f32)> {
    let n = (WW / ROAD) as i32;
    let mut cands: Vec<(f32, f32, f32)> = vec![];
    for bx in 0..n {
        for by in 0..n {
            let (x, y) = (bx as f32 * ROAD + ROAD / 2.0, by as f32 * ROAD + ROAD / 2.0);
            if x < 400.0 || y < 400.0 || x > WW - 400.0 || y > WH - 400.0 {
                continue;
            }
            if HOMES.iter().any(|h| (h.0 - x).hypot(h.1 - y) < 900.0) || TURFS.iter().any(|t| (t.1 - x).hypot(t.2 - y) < 330.0) {
                continue;
            }
            // shops stand in town, or in the little places out in the country
            use crate::areas;
            let town = areas::is_city(bx, by) && !areas::river_block(bx, by) && areas::superblock(bx, by).is_none();
            if !(town || areas::hamlet(bx, by).is_some()) || (PRECINCT.0 - x).hypot(PRECINCT.1 - y) < 500.0 || !areas::buildable(x, y, 60.0) {
                continue;
            }
            let hs = ((bx * 7919 + by * 104729) % 1000) as f32 / 1000.0;
            cands.push((x, y, hs));
        }
    }
    cands.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap());
    let mut pick: Vec<(f32, f32)> = vec![];
    for (x, y, _) in cands {
        if pick.iter().all(|p| (p.0 - x).hypot(p.1 - y) > 850.0) {
            pick.push((x, y));
        }
        if pick.len() >= 32 {
            break;
        }
    }
    // cheapest kinds go farthest from the center
    let mid = (WW / 2.0, WH / 2.0);
    pick.sort_by(|a, b| (b.0 - mid.0).hypot(b.1 - mid.1).partial_cmp(&(a.0 - mid.0).hypot(a.1 - mid.1)).unwrap());
    let nn = pick.len().max(1);
    pick.iter().enumerate().map(|(i, &(x, y))| (((i * FRONTS.len()) / nn).min(FRONTS.len() - 1) as u8, x, y)).collect()
}

/// Rep level needed to buy each kind of front.
pub const FRONT_REP: [u32; 10] = [1, 1, 2, 3, 4, 5, 6, 8, 10, 12];

impl Game {
    pub fn rm(&self) -> RepMods {
        let mut m = rep_mods(self.rep);
        // v8: the leader you picked
        let l = ldr();
        m.lab_inc *= l.lab_inc;
        m.hp *= l.hp;
        m.dmg *= l.dmg;
        m.deal_pay *= l.deal_pay;
        m.train *= l.train;
        m.wash *= l.wash;
        m.land *= l.land;
        m.bomb_cd *= l.bomb_cd;
        // v9: act rewards
        m.all_inc *= 1.0 + self.v9.perk_inc;
        m.dmg *= 1.0 + self.v9.perk_dmg;
        m.hp *= 1.0 + self.v9.perk_hp;
        m
    }
    pub fn add_xp(&mut self, x: f32) {
        self.xp += x * if self.lux[9] { 3.0 } else { 1.0 };
        while self.rep < REP_MAX && self.xp >= rep_need(self.rep + 1) {
            self.rep += 1;
            let l = self.rep as usize;
            self.toast(&format!("Rep level {}: {}. Unlocked: {}", l, REP_TITLES[l - 1], REP_PERKS[l]), false);
            self.sfx(Sfx::Done);
            if let Some((x, y)) = self.ents.iter().find(|e| e.f == 0 && e.is(BT::Hq)).map(|h| (h.x, h.y)) {
                self.fx.push(Fx::new(FxK::Ring, x, y, 1.2, 0.0, c(0xffd84a)));
                self.floats.push(Float { x, y: y - 90.0, s: format!("REP {}", l), t: 0.0 });
            }
        }
    }
    pub fn hq_up_ok(&self) -> bool {
        let l = self.hq_lvl(0) as usize;
        l < MAX_LVL as usize && self.rep >= hq_rep(l as u8)
    }
    pub fn stock_cap(&self) -> f32 {
        let st: u8 = self.ents.iter().filter(|e| e.f == 0 && e.done && e.is(BT::Stash)).map(|e| e.lvl).sum();
        let safes: u8 = self.ents.iter().filter(|e| e.f == 0 && e.done && e.is(BT::Safe)).map(|e| e.lvl).sum();
        400.0 + 200.0 * st as f32 + 40.0 * safes as f32
    }
    /// Units per second a lab adds to the stock.
    pub fn stock_rate(&self, b: &Ent, hero: Option<(f32, f32)>) -> f32 {
        match b.bt() {
            Some(BT::Lab(i)) if b.done => {
                let dep = self.ents.iter().filter(|s| s.f == b.f && s.done && s.is(BT::Depot) && (s.x - b.x).hypot(s.y - b.y) < DEPOT_R).map(|s| s.lvl).max().unwrap_or(0);
                self.inc_of(b, hero) / unit_price(i as usize) * 0.6 * (1.0 + 0.3 * dep as f32) * if b.boosts & 2 != 0 { 1.6 } else { 1.0 }
            }
            _ => 0.0,
        }
    }
    /// A street deal for this product. `qk` and `pk` scale how much they want and what they pay per unit.
    /// Who asks for what is decided in folk.rs (`gen_offer`).
    pub fn street_deal(&self, lab: usize, qk: f32, pk: f32) -> Deal {
        let m = self.rm();
        let size = gen_range(0.0, 1.0f32);
        let qty = ((50.0 + size * 150.0) * (1.0 + self.rep as f32 * 0.07) * m.deal_size * self.mod_mult(ModK::DealQty) * if lab >= LABS.len() { 0.35 } else { 1.0 } * qk / 5.0).round().max(1.0) * 5.0;
        // never more than your stash can hold
        let qty = qty.min((self.stock_cap() * 0.9 / 5.0).floor() * 5.0);
        let mult = (1.7 + size * 0.8 + gen_range(0.0, 0.3)) * m.deal_pay * pk;
        let pay = (qty * prod_price(lab) * mult * self.market[lab] * self.tech_pay() * self.deal_mult() / 10.0).round() * 10.0;
        Deal { npc: None, buyer: BUYERS[gen_range(0, BUYERS.len())].to_string(), lab, qty, pay, dur: (25.0 + qty * 0.22).min(110.0), t: 0.0, life: gen_range(80.0, 140.0), route: 0, dest: "", risk: 0.0, kind: 0 }
    }
    /// Best level of the player's airstrip (route 1) or port (route 2); 0 if none.
    pub fn hub_lvl(&self, route: u8) -> u8 {
        let k = if route == 1 { BT::Airstrip } else { BT::Port };
        self.ents.iter().filter(|e| e.f == 0 && e.done && e.is(k)).map(|e| e.lvl).max().unwrap_or(0)
    }
    pub fn gen_overseas(&self, route: u8) -> Deal {
        let m = self.rm();
        let hl = self.hub_lvl(route).max(1);
        let owned: Vec<usize> = self.ents.iter().filter(|e| e.f == 0).filter_map(|e| match e.bt() { Some(BT::Lab(i)) => Some(i as usize), _ => None }).collect();
        let blends: Vec<usize> = self.mixed_known();
        let lab = if !blends.is_empty() && gen_range(0.0, 1.0) < 0.35 { blends[gen_range(0, blends.len())] } else if owned.is_empty() { gen_range(0, 9) } else { owned[gen_range(0, owned.len())] };
        let size = gen_range(0.0, 1.0f32);
        let (q0, q1, m0, m1, d0, d1, r) = if route == 1 { (60.0, 180.0, 3.0, 4.0, 45.0, 70.0, 0.10) } else { (250.0, 700.0, 3.6, 5.0, 90.0, 150.0, 0.14) };
        let qty = ((q0 + size * (q1 - q0)) * m.deal_size * if self.has(tech::CARTEL) { 1.4 } else { 1.0 } * if lab >= LABS.len() { 0.4 } else { 1.0 } / 10.0).round() * 10.0;
        let pay = (qty * prod_price(lab) * (m0 + size * (m1 - m0)) * m.deal_pay * self.market[lab].sqrt() * self.tech_pay() * if self.has(tech::CARTEL) { 1.15 } else { 1.0 } * self.deal_mult() / 50.0).round() * 50.0;
        let risk = r * [1.0, 1.0, 0.6, 0.3][hl.min(3) as usize] * if self.has(tech::HIDDEN) { 0.6 } else { 1.0 };
        let dest = COUNTRIES[gen_range(0, COUNTRIES.len())];
        Deal { npc: None, buyer: if route == 1 { "Air freight" } else { "Sea freight" }.to_string(), lab, qty, pay, dur: d0 + size * (d1 - d0), t: 0.0, life: gen_range(120.0, 200.0), route, dest, risk, kind: 0 }
    }
    pub fn deal_slots(&self) -> usize {
        self.rm().slots + self.has(tech::PHONES) as usize + self.ents.iter().any(|e| e.f == 0 && e.done && e.is(BT::Phone)) as usize + self.n_allies() / 2
    }
    pub fn n_allies(&self) -> usize {
        (1..NG).filter(|&f| self.alive[f] && self.ally[0][f]).count()
    }
    pub fn ship_slots(&self, route: u8) -> usize {
        self.hub_lvl(route) as usize
    }
    pub fn accept_overseas(&mut self, i: usize) -> bool {
        if i >= self.ov_offers.len() {
            return false;
        }
        let mut d = self.ov_offers[i].clone();
        if self.lux[1] && d.route == 2 {
            d.risk = 0.0;
            d.pay = (d.pay * 1.25).round();
        }
        if self.lux[2] {
            d.dur *= 0.5;
        }
        let busy = self.active.iter().filter(|a| a.route == d.route).count();
        if busy >= self.ship_slots(d.route) || self.stock[d.lab] < d.qty {
            return false;
        }
        self.stock[d.lab] -= d.qty;
        self.ov_offers.remove(i);
        self.toast(&format!("{} {} shipping to {} by {}. ${} on arrival.", d.qty as i32, prod_name(d.lab), d.dest, if d.route == 1 { "air" } else { "sea" }, d.pay as i32), false);
        self.add_heat(7.0);
        self.sfx(Sfx::Done);
        self.active.push(Deal { t: 0.0, ..d });
        true
    }
    pub fn order_hit(&mut self, f: usize, target: usize, man: usize) -> bool {
        let hm = &HITMEN[man];
        let ht = &HIT_TARGETS[target];
        let cost = hm.cost * ht.cost_mult;
        if !self.alive[f] || f == 0 || self.cash[0] < cost || self.hits.iter().any(|h| h.f == f) {
            return false;
        }
        self.cash[0] -= cost;
        self.hits.push(Hit { f, target, man, t: 0.0, dur: hm.time, odds: (hm.odds - ht.odds_pen).max(0.1) });
        self.toast(&format!("Contract out on {}'s {}. {} is on it.", fname(f), ht.name, hm.name), false);
        self.sfx(Sfx::Cash);
        true
    }
    pub fn hit_cost(target: usize, man: usize) -> f32 {
        HITMEN[man].cost * HIT_TARGETS[target].cost_mult
    }
    fn resolve_hit(&mut self, h: Hit) {
        let f = h.f;
        if !self.alive[f] {
            return;
        }
        let name = HIT_TARGETS[h.target].name;
        if gen_range(0.0, 1.0) < h.odds {
            let a = &mut self.ai[f];
            match h.target {
                0 => {
                    a.dis_inc = 150.0;
                    self.cash[f] *= 0.75;
                }
                1 => {
                    a.dis_labs = 150.0;
                    let theirs: Vec<usize> = self.ents.iter().filter(|e| e.f == f).filter_map(|e| match e.bt() { Some(BT::Lab(i)) => Some(i as usize), _ => None }).collect();
                    for i in theirs {
                        self.market[i] = (self.market[i] * 1.35).min(2.2);
                    }
                }
                _ => {
                    a.dis_frozen = 120.0;
                    a.phase = 2;
                    a.tf = f; // recalls any raid on the next think
                    self.cash[f] *= 0.5;
                    self.boss_back[f] = 120.0;
                    let crew: Vec<u32> = self.ents.iter().filter(|e| e.f == f && !e.is_b()).map(|e| e.id).collect();
                    for (i, id) in crew.iter().enumerate() {
                        if i % 6 == 0 {
                            if let Some(u) = self.get_mut(*id) {
                                u.hp = 0.0;
                            }
                        }
                    }
                }
            }
            self.add_xp(120.0 + h.target as f32 * 120.0);
            self.toast(&format!("Hit confirmed: {}'s {} is gone. {}", fname(f), name, HIT_TARGETS[h.target].desc), false);
            self.sfx(Sfx::Boom);
            if gen_range(0.0, 1.0) < 0.3 {
                self.att[f] = (self.att[f] - 35.0).max(-100.0);
                self.toast(&format!("Word got out. {} knows it was you.", fname(f)), true);
            }
        } else {
            self.att[f] = (self.att[f] - 45.0).max(-100.0);
            if self.ally[0][f] {
                self.set_ally(0, f, false);
            }
            self.ai[f].nw = self.ai[f].nw.min(self.t + 10.0);
            self.toast(&format!("The hit on {}'s {} failed and they know who sent it. Expect payback!", fname(f), name), true);
            self.sfx(Sfx::Alarm);
        }
    }
    /// Hand over the product now; the money lands (dirty) when the timer runs out.
    pub fn accept_deal(&mut self, i: usize) -> bool {
        if i >= self.offers.len() || self.active.len() >= self.deal_slots() {
            return false;
        }
        let mut d = self.offers[i].clone();
        if self.stock[d.lab] < d.qty {
            return false;
        }
        if self.lux[1] && d.route == 2 {
            d.risk = 0.0;
            d.pay = (d.pay * 1.25).round();
        }
        if self.lux[2] {
            d.dur *= 0.5;
        }
        self.stock[d.lab] -= d.qty;
        self.offers.remove(i);
        self.toast(&format!("Deal on: {} {} to {}. ${} in {}s.", d.qty as i32, prod_name(d.lab), d.buyer, d.pay as i32, d.dur as i32), false);
        self.add_heat(5.0);
        self.sfx(Sfx::Done);
        self.active.push(Deal { t: 0.0, ..d });
        let o = self.gen_offer();
        self.offers.push(o);
        true
    }
    pub fn lot_owner(&self, i: usize) -> Option<&Ent> {
        let (_, x, y) = self.lots[i];
        self.ents.iter().find(|e| matches!(e.bt(), Some(BT::Front(_))) && (e.x - x).abs() < 1.0 && (e.y - y).abs() < 1.0 && e.hp > 0.0)
    }
    pub fn lot_at(&self, x: f32, y: f32) -> Option<usize> {
        self.lots.iter().position(|l| (l.1 - x).abs() < 60.0 && (l.2 - y).abs() < 60.0)
    }
    pub fn can_buy_lot(&self, f: usize, i: usize) -> Result<(), String> {
        let (k, _, _) = self.lots[i];
        let d = BT::Front(k).d();
        if self.lot_owner(i).is_some() {
            return Err("Already owned".into());
        }
        if f == 0 && self.rep < FRONT_REP[k as usize] {
            return Err(format!("Needs rep {}", FRONT_REP[k as usize]));
        }
        if self.cash[f] < d.cost as f32 {
            return Err(format!("Needs ${}", d.cost));
        }
        Ok(())
    }
    pub fn buy_lot(&mut self, f: usize, i: usize) -> bool {
        if self.can_buy_lot(f, i).is_err() {
            return false;
        }
        let (k, x, y) = self.lots[i];
        let bt = BT::Front(k);
        self.cash[f] -= bt.d().cost as f32;
        self.add_b(bt, f, x, y, false);
        if f == 0 {
            self.toast(&format!("Bought the {}. Renovating, then it starts washing your deal money.", bt.d().name), false);
            self.sfx(Sfx::Cash);
            self.add_xp(3.0 * (bt.d().cost as f32).sqrt());
        } else if self.is_exp(x, y) {
            self.toast(&format!("{} bought the {}.", fname(f), bt.d().name), true);
        }
        true
    }
    /// Front washing capacity in dirty $/s (before the cut).
    pub fn front_wash(&self) -> f32 {
        let w: f32 = self.ents.iter().filter(|e| e.f == 0 && e.done && e.shut <= 0.0).filter_map(|e| match e.bt() { Some(BT::Front(k)) => Some(FRONT_WASH[k as usize] * lv(e.lvl, 0.5)), _ => None }).sum();
        w * self.rm().wash * if self.has(tech::SHELL) { 1.3 } else { 1.0 }
    }
    /// Stock production, deal timers and money laundering for the player.
    fn step_business(&mut self, dt: f32) {
        if !self.alive[0] {
            return;
        }
        let h = self.hero().map(|h| (h.x, h.y));
        let cap = self.stock_cap();
        let adds: Vec<(usize, f32)> = self.ents.iter().filter(|e| e.f == 0).filter_map(|e| match e.bt() { Some(BT::Lab(i)) => Some((i as usize, self.stock_rate(e, h))), _ => None }).collect();
        for (i, r) in adds {
            self.stock[i] = (self.stock[i] + r * dt).min(cap);
        }
        // offers age off the board
        for o in self.offers.iter_mut() {
            o.life -= dt;
        }
        let late: Vec<Deal> = self.offers.iter().filter(|o| o.life <= 0.0).cloned().collect();
        self.offers.retain(|o| o.life > 0.0);
        // a boss who lost their gang is not buying any more
        let alive = self.alive;
        self.offers.retain(|o| Game::boss_of(o).is_none_or(|f| alive[f]));
        for d in &late {
            self.folk_missed(d);
        }
        let want = if self.rep >= 10 { 4 } else { 3 };
        while self.offers.len() < want {
            let o = self.gen_offer();
            self.offers.push(o);
        }
        // street prices drift; shortages ease back over time
        self.market_t -= dt;
        if self.market_t <= 0.0 {
            self.market_t = 8.0;
            self.step_market();
        }
        // overseas offers when you have an airstrip or port
        for o in self.ov_offers.iter_mut() {
            o.life -= dt;
        }
        let hubs = [0, self.hub_lvl(1), self.hub_lvl(2)];
        self.ov_offers.retain(|o| o.life > 0.0 && hubs[o.route as usize] > 0);
        for route in [1u8, 2] {
            if self.hub_lvl(route) > 0 && self.ov_offers.iter().filter(|o| o.route == route).count() < 2 {
                let o = self.gen_overseas(route);
                self.ov_offers.push(o);
            }
        }
        // contracts
        for h in self.hits.iter_mut() {
            h.t += dt;
        }
        let ready: Vec<Hit> = self.hits.iter().filter(|h| h.t >= h.dur).cloned().collect();
        self.hits.retain(|h| h.t < h.dur);
        for h in ready {
            self.resolve_hit(h);
        }
        // deals in progress
        let mut done = vec![];
        for (i, d) in self.active.iter_mut().enumerate() {
            d.t += dt;
            if d.t >= d.dur {
                done.push(i);
            }
        }
        for i in done.into_iter().rev() {
            let mut d = self.active.remove(i);
            if !self.folk_paid(&mut d) {
                continue;
            }
            if d.route > 0 && gen_range(0.0, 1.0) < d.risk {
                self.toast(&format!("Customs in {} seized your {} {}. The load is gone.", d.dest, d.qty as i32, prod_name(d.lab)), true);
                self.sfx(Sfx::Alarm);
                continue;
            }
            self.dirty += d.pay;
            self.deals_done += 1;
            self.toast(&format!("{} paid ${} for the {}. Wash it through your fronts.", d.buyer, d.pay as i32, prod_name(d.lab)), false);
            self.sfx(Sfx::Cash);
            if let Some((x, y)) = self.ents.iter().find(|e| e.f == 0 && e.is(BT::Hq)).map(|h| (h.x, h.y)) {
                self.floats.push(Float { x, y: y - 60.0, s: format!("+${} dirty", d.pay as i32), t: 0.0 });
            }
            self.add_xp(3.0 * d.pay.max(0.0).sqrt());
        }
        // laundering: fronts first, then the Compound at a steep cut
        let mut clean = 0.0;
        let fw = (self.front_wash() * dt).min(self.dirty);
        self.dirty -= fw;
        clean += fw * (1.0 - FRONT_CUT);
        let hw = (HQ_WASH * dt).min(self.dirty);
        self.dirty -= hw;
        clean += hw * (1.0 - HQ_CUT);
        self.cash[0] += clean;
        self.washed += clean;
        self.wash_rate = if dt > 0.0 { clean / dt } else { 0.0 };
    }

    // ---------- smarter rival AI helpers ----------
    /// Rough fighting strength: damage per second scaled by toughness.
    pub fn power(e: &Ent, dm: f32) -> f32 {
        match e.kind {
            Kind::U(u) => {
                let d = u.d();
                if d.dmg <= 0.0 { 3.0 } else { d.dmg / d.rate * dm * (1.0 + 0.2 * e.rank() as f32) * (e.hp / 100.0).sqrt() }
            }
            Kind::B(b) => match b.d().atk {
                Some((dmg, _, rate)) if e.done => dmg / rate * lv(e.lvl, 0.4) * dm * (e.hp / 300.0).sqrt(),
                _ => 0.0,
            },
        }
    }
    /// Combined strength of faction `f` (or everyone but `not_f`) within r of (x, y).
    pub fn power_near(&self, f: Option<usize>, not_f: usize, x: f32, y: f32, r: f32) -> f32 {
        self.ents
            .iter()
            .filter(|e| e.hp > 0.0 && self.alive[e.f] && e.f != not_f && f.map(|f| e.f == f).unwrap_or(true))
            .filter(|e| (e.x - x).hypot(e.y - y) < r + if e.is_b() { e.bt().unwrap().d().atk.map(|a| a.1).unwrap_or(0.0) * 0.6 } else { 0.0 })
            .map(|e| Game::power(e, self.dmg_mult[e.f]))
            .sum()
    }
    /// Pick one enemy for a group to gang up on: weak, dangerous, and close to the group.
    pub fn focus_target(&self, f: usize, cx: f32, cy: f32, r: f32) -> Option<u32> {
        self.ents
            .iter()
            .filter(|e| self.hostile(e.f, f) && e.hp > 0.0 && self.alive[e.f] && !e.is_b() && !e.op && (e.x - cx).hypot(e.y - cy) < r)
            .map(|e| {
                let mut s = e.hp + (e.x - cx).hypot(e.y - cy) * 0.4;
                if e.ranged() || e.ut() == Some(UT::Medic) {
                    s -= 60.0;
                }
                (e.id, s)
            })
            .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
            .map(|x| x.0)
    }
}

// ---------- diplomacy and front security ----------
pub const GIFT: f32 = 500.0;
pub const ALLY_ATT: f32 = 35.0;
/// income bonus for each ally (trade pact)
pub const ALLY_TRADE: f32 = 0.06;
pub const DW_HANDLES: [&str; 12] = ["ghost_courier", "blue_lotus", "mr_quiet", "tundra_wolf", "copperfox", "neon_monk", "kestrel", "old_harbor", "zero_kelvin", "velvet_ant", "paper_crane", "lowtide"];

impl Game {
    pub fn hostile(&self, a: usize, b: usize) -> bool {
        a != b && !self.ally[a][b]
    }
    pub fn set_ally(&mut self, a: usize, b: usize, v: bool) {
        self.ally[a][b] = v;
        self.ally[b][a] = v;
        if v {
            // allies stop fighting each other right away
            for e in self.ents.iter_mut() {
                if (e.f == a || e.f == b) && e.tg != 0 {
                    e.tg = 0;
                }
                if e.f == a || e.f == b {
                    if let Order::Atk(_) = e.order {
                        e.order = Order::None;
                    }
                }
            }
            for f in [a, b] {
                if f > 0 && self.ai[f].phase > 0 && (self.ai[f].tf == a || self.ai[f].tf == b) {
                    self.ai[f].phase = 2; // the raid loop notices and sends them home
                }
            }
        }
    }
    pub fn check_alliance_win(&mut self) {
        if self.over != 0 || !self.alive[0] {
            return;
        }
        // v8: allies don't count any more - the goal is the whole map

    }
    pub fn gift(&mut self, f: usize) -> bool {
        if self.cash[0] < GIFT || !self.alive[f] {
            return false;
        }
        self.cash[0] -= GIFT;
        // gifts work less the more they already like you
        let gain = 22.0 * (1.0 - (self.att[f].max(0.0) / 120.0));
        self.att[f] = (self.att[f] + gain).min(100.0);
        self.toast(&format!("Sent ${} to {}. They like you a bit more.", GIFT as i32, fname(f)), false);
        self.sfx(Sfx::Cash);
        true
    }
    pub fn ally_cost(&self, f: usize) -> f32 {
        (800.0 + self.t * 1.5).round().min(4000.0) * if self.att[f] > 70.0 { 0.5 } else { 1.0 }
    }
    pub fn propose(&mut self, f: usize) -> bool {
        if !self.alive[f] || self.ally[0][f] {
            return false;
        }
        let cost = self.ally_cost(f);
        if self.att[f] < ALLY_ATT {
            self.toast(&format!("{} won't deal with you yet. Send gifts and stop hitting their stuff.", fname(f)), true);
            self.att[f] -= 3.0;
            return false;
        }
        if self.cash[0] < cost {
            self.toast(&format!("{} wants ${} up front for an alliance.", fname(f), cost as i32), true);
            return false;
        }
        self.cash[0] -= cost;
        self.set_ally(0, f, true);
        // your new friend breaks off with your enemies' friends
        for o in 1..NG {
            if o != f && self.ally[f][o] && !self.ally[0][o] {
                self.set_ally(f, o, false);
            }
        }
        self.att[f] = self.att[f].max(50.0);
        self.toast(&format!("Alliance with {}! They stop attacking you, share what they see, and back you up.", fname(f)), false);
        self.sfx(Sfx::Done);
        self.add_xp(150.0);
        self.check_alliance_win();
        true
    }
    pub fn declare_war(&mut self, f: usize) {
        if !self.alive[f] {
            return;
        }
        let was = self.ally[0][f];
        self.set_ally(0, f, false);
        self.att[f] = (self.att[f] - 60.0).max(-100.0);
        self.toast(
            &if was { format!("You broke the alliance with {}. They'll remember that.", fname(f)) } else { format!("You declared war on {}. Their crews are now open targets.", fname(f)) },
            true,
        );
        self.sfx(Sfx::Alarm);
        // their raids may now turn on you sooner
        self.ai[f].nw = self.ai[f].nw.min(self.t + 40.0);
    }
    pub fn upgrade_security(&mut self, id: u32) -> bool {
        let Some(e) = self.get(id) else { return false };
        let Some(BT::Front(_)) = e.bt() else { return false };
        if e.sec >= 3 {
            return false;
        }
        let cost = Game::sec_cost(e);
        if self.cash[0] < cost {
            return false;
        }
        self.cash[0] -= cost;
        let e = self.get_mut(id).unwrap();
        e.sec += 1;
        let n = e.sec;
        self.toast(&format!("Security level {}: cleaner books, lookouts, a lawyer on call.", n), false);
        self.sfx(Sfx::Done);
        true
    }
    pub fn sec_cost(e: &Ent) -> f32 {
        e.bt().map(|b| (b.d().cost as f32 * 0.35 * (e.sec as f32 + 1.0)).round()).unwrap_or(0.0)
    }
    /// Chance per minute that a front gets raided at a given security level.
    pub fn raid_chance(sec: u8) -> f32 {
        [0.07, 0.04, 0.018, 0.006][sec.min(3) as usize]
    }

    /// Police raids on fronts, attitude drift, and rival gangs making and breaking pacts.
    fn step_diplo(&mut self, dt: f32) {
        // police raids: only while there's dirty money moving through
        let lawyer = if self.has(tech::LAWYER) { 0.55 } else { 1.0 };
        let mut raided: Vec<(u32, u8)> = vec![];
        for e in self.ents.iter_mut().filter(|e| e.f == 0 && e.done && matches!(e.bt(), Some(BT::Front(_)))) {
            if e.shut > 0.0 {
                e.shut = (e.shut - dt).max(0.0);
                continue;
            }
            if self.dirty > 1.0 && gen_range(0.0, 1.0) < Game::raid_chance(e.sec) * lawyer / 60.0 * dt {
                e.shut = 120.0 - e.sec as f32 * 20.0;
                raided.push((e.id, e.sec));
            }
        }
        for (id, sec) in raided {
            let seize = (self.dirty * (0.25 - 0.06 * sec as f32)).round();
            self.dirty -= seize;
            let (x, y, name) = self.get(id).map(|e| (e.x, e.y, e.name())).unwrap();
            self.pings.push((x, y, 0.0));
            self.toast(&format!("Police raided your {}! Shut down for {}s and ${} dirty money seized. More security lowers the odds.", name, (120 - sec as i32 * 20), seize as i32), true);
            self.sfx(Sfx::Alarm);
        }
        // attitudes drift back toward wary-neutral
        for f in 1..NG {
            let base = if self.ally[0][f] { 40.0 } else { -10.0 };
            self.att[f] += (base - self.att[f]) * 0.004 * dt;
            if self.ally[0][f] && self.att[f] < -20.0 && self.alive[f] {
                self.set_ally(0, f, false);
                self.toast(&format!("{} broke the alliance after you kept hitting them!", fname(f)), true);
                self.sfx(Sfx::Alarm);
            }
        }
        // rival-on-rival politics
        self.diplo_t -= dt;
        if self.diplo_t <= 0.0 {
            self.diplo_t = gen_range(110.0, 200.0);
            let (a, b) = (gen_range(1, NG), gen_range(1, NG));
            if a != b && self.alive[a] && self.alive[b] {
                if self.ally[a][b] {
                    self.set_ally(a, b, false);
                    self.toast(&format!("{} and {} fell out. They're at war again.", fname(a), fname(b)), false);
                } else if !(self.ally[0][a] ^ self.ally[0][b]) && gen_range(0.0, 1.0) < 0.6 {
                    self.set_ally(a, b, true);
                    self.toast(&format!("{} and {} made a pact.", fname(a), fname(b)), true);
                }
            }
        }
    }
}

// ---------- research, mixing, building tools, alliances, rest periods ----------
impl Game {
    pub fn has(&self, t: usize) -> bool {
        self.techs[t]
    }
    pub fn tech_pay(&self) -> f32 {
        if self.has(tech::PURITY) { 1.12 } else { 1.0 }
    }
    /// Research speed from R&D labs (0 = can't research).
    pub fn rnd_speed(&self) -> f32 {
        let l: u8 = self.ents.iter().filter(|e| e.f == 0 && e.done && e.is(BT::Rnd)).map(|e| e.lvl).sum();
        if l == 0 { 0.0 } else { (1.0 + 0.5 * (l as f32 - 1.0)) * (1.0 + 0.1 * self.n_allies() as f32) }
    }
    pub fn tech_ok(&self, i: usize) -> Result<(), String> {
        if self.techs[i] {
            return Err("Done".into());
        }
        if let Some(n) = TECHS[i].needs {
            if !self.techs[n] {
                return Err(format!("Needs {}", TECHS[n].name));
            }
        }
        if self.rnd_speed() == 0.0 {
            return Err("Build an R&D lab".into());
        }
        if self.research.is_some() {
            return Err("Busy".into());
        }
        if self.cash[0] < TECHS[i].cost {
            return Err(format!("${}", TECHS[i].cost as i32));
        }
        Ok(())
    }
    pub fn blend_ok(&self, i: usize) -> Result<(), String> {
        if self.blends[i] {
            return Err("Done".into());
        }
        if self.rnd_speed() == 0.0 {
            return Err("Build an R&D lab".into());
        }
        if self.hq_lvl(0) < blend_tier(i) {
            return Err(format!("Needs Compound {}", blend_tier(i)));
        }
        if self.research.is_some() {
            return Err("Busy".into());
        }
        if self.cash[0] < blend_cost(i) {
            return Err(format!("${}", blend_cost(i) as i32));
        }
        Ok(())
    }
    pub fn start_research(&mut self, kind: u8, i: usize) -> bool {
        let ok = if kind == 0 { self.tech_ok(i) } else { self.blend_ok(i) };
        if ok.is_err() {
            return false;
        }
        let (cost, time, name) = if kind == 0 { (TECHS[i].cost, TECHS[i].time, TECHS[i].name) } else { (blend_cost(i), 45.0 + blend_tier(i) as f32 * 15.0, BLENDS[i].name) };
        self.cash[0] -= cost;
        self.research = Some((kind, i, 0.0, time));
        self.toast(&format!("Research started: {}.", name), false);
        self.sfx(Sfx::Click);
        true
    }

    /// Lay a line of walls or spike strips from (ax, ay) to (bx, by). Returns how many were placed.
    pub fn place_line(&mut self, k: BT, ax: f32, ay: f32, bx: f32, by: f32) -> i32 {
        let step = k.d().s + 9.0;
        let d = (bx - ax).hypot(by - ay);
        let n = (d / step).floor() as i32 + 1;
        let mut placed = 0;
        for i in 0..n.min(30) {
            let kk = if n > 1 { i as f32 / (n - 1) as f32 } else { 0.0 };
            let (x, y) = (((ax + (bx - ax) * kk) / 10.0).round() * 10.0, ((ay + (by - ay) * kk) / 10.0).round() * 10.0);
            if self.cash[0] < self.build_cost(k, 0) {
                break;
            }
            if self.can_place(k, 0, x, y) {
                self.cash[0] -= self.build_cost(k, 0);
                self.add_b(k, 0, x, y, false);
                self.st.built += 1;
                placed += 1;
            }
        }
        placed
    }
    pub fn repair_cost(e: &Ent) -> f32 {
        e.bt().map(|b| ((1.0 - e.hp / e.mhp) * b.d().cost.max(150) as f32 * 0.5 * e.lvl as f32).ceil()).unwrap_or(0.0)
    }
    // ---------- v6: lab boosts and fused defenses ----------
    pub fn boost_cost(b: &Ent, k: usize) -> f32 {
        let base = b.bt().map(|t| t.d().cost).unwrap_or(0) as f32;
        (base.max(150.0) * BOOSTS[k].mult * (1.0 + 0.35 * (b.lvl as f32 - 1.0)) * if leader() == 0 { 0.8 } else { 1.0 }).round()
    }
    /// v8: put one boost on every lab that doesn't have it yet. Returns (labs, total cost).
    pub fn boost_all_cost(&self, k: usize) -> (usize, f32) {
        let v: Vec<f32> = self.ents.iter().filter(|e| e.f == 0 && e.done && e.boosts & (1 << k) == 0 && e.bt().map(|t| t.is_lab()).unwrap_or(false)).map(|e| Game::boost_cost(e, k)).collect();
        (v.len(), v.iter().sum())
    }
    pub fn boost_all(&mut self, k: usize) -> usize {
        let (n, cost) = self.boost_all_cost(k);
        if n == 0 || self.cash[0] < cost {
            return 0;
        }
        let ids: Vec<u32> = self.ents.iter().filter(|e| e.f == 0 && e.done && e.boosts & (1 << k) == 0 && e.bt().map(|t| t.is_lab()).unwrap_or(false)).map(|e| e.id).collect();
        let mut done = 0;
        for id in ids {
            if self.buy_boost(id, k) {
                done += 1;
            }
        }
        self.toasts.retain(|t| !t.0.ends_with("installed."));
        self.toast(&format!("{} installed in {} labs.", BOOSTS[k].name, done), false);
        self.sfx(Sfx::Done);
        done
    }
    pub fn buy_boost(&mut self, id: u32, k: usize) -> bool {
        let Some(b) = self.get(id) else { return false };
        if b.f != 0 || !b.done || !b.bt().map(|t| t.is_lab()).unwrap_or(false) || b.boosts & (1 << k) != 0 {
            return false;
        }
        let cst = Game::boost_cost(b, k);
        if self.cash[0] < cst {
            return false;
        }
        self.cash[0] -= cst;
        let b = self.get_mut(id).unwrap();
        let old = boost_hp(b.boosts);
        b.boosts |= 1 << k;
        let r = boost_hp(b.boosts) / old;
        b.mhp = (b.mhp * r).round();
        b.hp *= r;
        let (x, y) = (b.x, b.y);
        self.fx.push(Fx::new(FxK::Ring, x, y, 0.8, 0.0, c(0x8dff5a)));
        self.toast(&format!("{} installed.", BOOSTS[k].name), false);
        true
    }
    /// A finished defense of yours within reach that fuses with this one.
    pub fn combo_partner(&self, id: u32) -> Option<(u32, u8)> {
        let a = self.get(id)?;
        let at = a.bt()?;
        if a.f != 0 || !a.done {
            return None;
        }
        let mut best: Option<(f32, u32, u8)> = None;
        for e in &self.ents {
            if e.id == id || e.f != 0 || !e.done {
                continue;
            }
            let Some(bt) = e.bt() else { continue };
            if let Some(k) = combo_of(at, bt) {
                let d = (e.x - a.x).hypot(e.y - a.y);
                if d < 220.0 && best.map(|b| d < b.0).unwrap_or(true) {
                    best = Some((d, e.id, k));
                }
            }
        }
        best.map(|b| (b.1, b.2))
    }
    pub fn combine_cost(k: u8) -> f32 {
        COMBOS[k as usize].d.cost as f32
    }
    pub fn combine(&mut self, id: u32) -> bool {
        let Some((other, k)) = self.combo_partner(id) else { return false };
        let cst = Game::combine_cost(k);
        if self.cash[0] < cst {
            return false;
        }
        let a = self.get(id).unwrap();
        let o = self.get(other).unwrap();
        let (x, y) = ((a.x + o.x) / 2.0, (a.y + o.y) / 2.0);
        let lvl = a.lvl.max(o.lvl);
        self.cash[0] -= cst;
        self.ents.retain(|e| e.id != id && e.id != other);
        self.reindex();
        // keep it where it fits: the midpoint, else the first spot
        let nb = self.add_b(BT::Combo(k), 0, x, y, true);
        for _ in 1..lvl {
            self.level_up(nb);
        }
        self.fx.push(Fx::new(FxK::Ring, x, y, 1.2, 0.0, COMBOS[k as usize].col));
        self.fx.push(Fx::new(FxK::Boom, x, y, 0.6, 80.0, COMBOS[k as usize].col));
        self.toast(&format!("Fused into a {}!", COMBOS[k as usize].d.name), false);
        self.sfx(Sfx::Done);
        true
    }
    pub fn repair(&mut self, id: u32) -> bool {
        let t = self.t;
        let Some(e) = self.get(id) else { return false };
        if !e.is_b() || e.f != 0 || e.hp >= e.mhp || !e.done {
            return false;
        }
        if t - e.hit_t < 4.0 {
            self.toast("Can't repair while it's under fire.", true);
            return false;
        }
        let cost = Game::repair_cost(e);
        if self.cash[0] < cost {
            return false;
        }
        self.cash[0] -= cost;
        let e = self.get_mut(id).unwrap();
        e.hp = e.mhp;
        let (x, y) = (e.x, e.y);
        self.fx.push(Fx::new(FxK::Heal, x, y, 0.8, 0.0, ACID));
        true
    }
    /// Upgrade every one of your buildings of this type that can be upgraded and that you can afford.
    pub fn upgrade_all(&mut self, k: BT) -> i32 {
        if matches!(k, BT::Lux(_)) {
            return 0;
        }
        let hq = self.hq_lvl(0);
        let ids: Vec<u32> = self.ents.iter().filter(|e| e.f == 0 && e.done && e.is(k) && e.lvl < MAX_LVL && e.lvl < hq).map(|e| e.id).collect();
        let mut n = 0;
        for id in ids {
            let cost = self.up_cost(self.get(id).unwrap()) as f32;
            if self.cash[0] >= cost {
                self.cash[0] -= cost;
                self.level_up(id);
                self.add_xp(5.0 + 1.2 * cost.sqrt());
                n += 1;
            }
        }
        n
    }

    // ----- alliances -----
    /// Plan an attack with an ally on a common enemy's Compound.
    pub fn plan_joint(&mut self, ally: usize, foe: usize) -> bool {
        if self.joint.is_some() || self.joint_cd > 0.0 || !self.ally[0][ally] || !self.alive[foe] || !self.hostile(0, foe) || !self.hostile(ally, foe) {
            return false;
        }
        let Some(hq) = self.ents.iter().find(|e| e.f == foe && e.is(BT::Hq)).map(|h| (h.x, h.y)) else { return false };
        let me = self.ents.iter().find(|e| e.f == 0 && e.is(BT::Hq)).map(|h| (h.x, h.y)).unwrap_or(HOMES[0]);
        let (dx, dy) = (me.0 - hq.0, me.1 - hq.1);
        let d = dx.hypot(dy).max(1.0);
        let stage = (hq.0 + dx / d * 750.0, hq.1 + dy / d * 750.0);
        // the ally commits most of its army
        let mut units: Vec<u32> = self.ents.iter().filter(|e| e.f == ally && !e.is_b() && !e.retreat).map(|e| e.id).collect();
        let keep = 4.min(units.len());
        units.truncate(units.len() - keep);
        for (i, id) in units.iter().enumerate() {
            let u = self.get_mut(*id).unwrap();
            u.role = Role::Raid;
            u.tg = 0;
            let a = i as f32 * 2.4;
            u.order = Order::Move(stage.0 + a.cos() * (30.0 + i as f32 * 3.0), stage.1 + a.sin() * (30.0 + i as f32 * 3.0));
        }
        self.ai[ally].phase = 3;
        self.toast(&format!("{}: \"We're in. {} of ours will meet you at the marker. We hit {} in 60 seconds.\"", fname(ally), units.len(), fname(foe)), false);
        self.sfx(Sfx::Done);
        self.pings.push((stage.0, stage.1, 0.0));
        self.joint = Some(Joint { ally, foe, stage, target: hq, t: 60.0, go: false, units });
        true
    }
    /// Send your crew (the given ids, or every idle fighter) to the joint staging point.
    pub fn send_to_joint(&mut self, ids: &[u32]) -> usize {
        let Some(j) = self.joint.clone() else { return 0 };
        let list: Vec<u32> = if ids.is_empty() {
            self.ents.iter().filter(|e| e.f == 0 && !e.is_b() && e.order == Order::None && e.tg == 0).map(|e| e.id).collect()
        } else {
            ids.to_vec()
        };
        let mut n = 0;
        for (i, id) in list.iter().enumerate() {
            if let Some(u) = self.get_mut(*id) {
                if u.is_b() || u.f != 0 {
                    continue;
                }
                let a = i as f32 * 2.4 + 1.2;
                u.order = Order::AMove(j.stage.0 + a.cos() * 60.0, j.stage.1 + a.sin() * 60.0);
                u.tg = 0;
                n += 1;
            }
        }
        n
    }
    fn end_joint(&mut self, ok: bool) {
        let Some(j) = self.joint.take() else { return };
        let hq = self.ents.iter().find(|e| e.f == j.ally && e.is(BT::Hq)).map(|h| (h.x, h.y)).unwrap_or(HOMES[j.ally]);
        for id in &j.units {
            if let Some(u) = self.get_mut(*id) {
                if u.f == j.ally {
                    u.role = Role::Guard;
                    u.tg = 0;
                    u.order = Order::Move(hq.0 + gen_range(-120.0, 120.0), hq.1 + gen_range(-120.0, 120.0));
                }
            }
        }
        if self.ai[j.ally].phase == 3 {
            self.ai[j.ally].phase = 0;
            self.ai[j.ally].nw = self.t + 60.0;
        }
        self.joint_cd = 90.0;
        if ok {
            self.att[j.ally] = (self.att[j.ally] + 25.0).min(100.0);
            self.add_xp(300.0);
            self.toast(&format!("{}: \"Good work, partner. {} is finished.\"", fname(j.ally), fname(j.foe)), false);
        } else {
            self.toast(&format!("{} pulled back from the joint attack.", fname(j.ally)), true);
        }
    }
    fn step_joint(&mut self, dt: f32) {
        self.joint_cd = (self.joint_cd - dt).max(0.0);
        let Some(mut j) = self.joint.clone() else { return };
        if !self.alive[j.ally] || !self.ally[0][j.ally] {
            self.end_joint(false);
            return;
        }
        if !self.alive[j.foe] {
            // the Compound fell: whoever landed the last hit took the territory
            self.end_joint(true);
            return;
        }
        j.units.retain(|id| self.get(*id).map(|u| u.f == j.ally).unwrap_or(false));
        if !j.go {
            j.t -= dt;
            if j.t <= 0.0 {
                j.go = true;
                j.t = 0.0;
                let mut n = 0;
                for (i, id) in j.units.iter().enumerate() {
                    if let Some(u) = self.get_mut(*id) {
                        let a = i as f32 * 2.4;
                        u.order = Order::AMove(j.target.0 + a.cos() * 60.0, j.target.1 + a.sin() * 60.0);
                    }
                }
                let mine: Vec<u32> = self.ents.iter().filter(|e| e.f == 0 && !e.is_b() && (e.x - j.stage.0).hypot(e.y - j.stage.1) < 450.0).map(|e| e.id).collect();
                for (i, id) in mine.iter().enumerate() {
                    if let Some(u) = self.get_mut(*id) {
                        let a = i as f32 * 2.4 + 1.0;
                        u.order = Order::AMove(j.target.0 + a.cos() * 70.0, j.target.1 + a.sin() * 70.0);
                        u.tg = 0;
                        n += 1;
                    }
                }
                self.toast(&format!("GO! {} of yours and {} of {} are moving on {}'s Compound.", n, j.units.len(), fname(j.ally), fname(j.foe)), false);
                self.sfx(Sfx::Alarm);
            }
        } else {
            j.t += dt;
            // keep idle allies pushing the Compound
            for id in &j.units {
                if let Some(u) = self.get_mut(*id) {
                    if u.order == Order::None && u.tg == 0 && !u.retreat {
                        u.order = Order::AMove(j.target.0 + gen_range(-60.0, 60.0), j.target.1 + gen_range(-60.0, 60.0));
                    }
                }
            }
            if j.t > 200.0 || j.units.is_empty() {
                self.joint = Some(j);
                self.end_joint(false);
                return;
            }
        }
        self.joint = Some(j);
    }
    pub fn borrow_cost(&self) -> f32 {
        450.0
    }
    /// Your ally lends you a few of its fighters.
    pub fn borrow(&mut self, ally: usize) -> bool {
        if !self.ally[0][ally] || self.borrow_cd[ally] > 0.0 || self.cash[0] < self.borrow_cost() {
            return false;
        }
        let mut ids: Vec<u32> = self.ents.iter().filter(|e| e.f == ally && !e.is_b() && e.role == Role::Guard && e.ut() != Some(UT::Medic)).map(|e| e.id).collect();
        let spare = ids.len().saturating_sub(2).min(4);
        ids.truncate(spare);
        if ids.len() < 2 {
            self.toast(&format!("{} has no one to spare right now.", fname(ally)), true);
            return false;
        }
        self.cash[0] -= self.borrow_cost();
        let home = self.ents.iter().find(|e| e.f == 0 && e.is(BT::Hq)).map(|h| (h.x, h.y)).unwrap_or(HOMES[0]);
        for id in &ids {
            let u = self.get_mut(*id).unwrap();
            u.f = 0;
            u.role = Role::Guard;
            u.tg = 0;
            u.order = Order::Move(home.0 + gen_range(-100.0, 100.0), home.1 + 110.0 + gen_range(0.0, 60.0));
        }
        self.borrow_cd[ally] = 120.0;
        self.att[ally] = (self.att[ally] - 4.0).max(-100.0);
        self.toast(&format!("{} sent you {} fighters. They're on their way to your Compound.", fname(ally), ids.len()), false);
        self.sfx(Sfx::Done);
        true
    }
    /// What it costs to fold an ally's whole gang into yours (None = they won't agree).
    pub fn merge_cost(&self, f: usize) -> Option<f32> {
        if !self.alive[f] || !self.ally[0][f] || self.att[f] < 75.0 {
            return None;
        }
        let theirs = self.ents.iter().filter(|e| e.f == f && !e.is_b()).count();
        let mine = self.ents.iter().filter(|e| e.f == 0 && !e.is_b()).count();
        if theirs > mine + 5 {
            return None;
        }
        let val: f32 = self.ents.iter().filter(|e| e.f == f && e.is_b()).map(|e| e.bt().unwrap().d().cost as f32 * e.lvl as f32).sum();
        Some((val * 0.45 / 100.0).round() * 100.0 + 2000.0)
    }
    /// Take over an allied gang: their crews, buildings and turf become yours.
    pub fn merge(&mut self, f: usize) -> bool {
        let Some(cost) = self.merge_cost(f) else { return false };
        if self.cash[0] < cost {
            return false;
        }
        self.cash[0] -= cost;
        // their Compound becomes a forward base. It must go before the rest changes hands: a Compound of yours that
        // falls, even this one, ends the game
        let hqs: Vec<(f32, f32)> = self.ents.iter().filter(|e| e.f == f && e.is(BT::Hq)).map(|e| (e.x, e.y)).collect();
        self.ents.retain(|e| !(e.f == f && e.is(BT::Hq)));
        self.reindex();
        for (x, y) in hqs {
            self.add_b(BT::Outpost, 0, x, y, true);
        }
        let mut n = 0;
        for e in self.ents.iter_mut().filter(|e| e.f == f) {
            e.f = 0;
            e.role = Role::Guard;
            e.tg = 0;
            e.q.clear();
            n += 1;
        }
        for t in self.turf.iter_mut().filter(|t| t.o == f as i32) {
            t.o = 0;
        }
        self.alive[f] = false;
        for o in 0..NG {
            self.ally[f][o] = false;
            self.ally[o][f] = false;
        }
        self.add_xp(600.0);
        self.toast(&format!("{} is now part of your outfit: {} crews and buildings joined you.", fname(f), n), false);
        self.sfx(Sfx::Done);
        self.deaths();
        self.cine_takedown(f, "The merger is signed. Their old boss won't be needing a seat at the table. Their crew, buildings and turf are yours.");
        true
    }
    pub fn answer_req(&mut self, i: usize, yes: bool) {
        if i >= self.reqs.len() {
            return;
        }
        let r = self.reqs[i].clone();
        if !yes {
            self.att[r.ally] = (self.att[r.ally] - 8.0).max(-100.0);
            self.reqs.remove(i);
            self.toast(&format!("You turned down {}.", fname(r.ally)), false);
            return;
        }
        match r.kind {
            0 if self.cash[0] >= r.amt => {
                self.cash[0] -= r.amt;
                self.att[r.ally] = (self.att[r.ally] + 16.0).min(100.0);
                self.add_xp(40.0);
                self.toast(&format!("{}: \"Appreciated. We won't forget it.\"", fname(r.ally)), false);
                self.reqs.remove(i);
            }
            1 if self.stock[r.prod] >= r.amt => {
                self.stock[r.prod] -= r.amt;
                let pay = (r.amt * prod_price(r.prod) * 1.6 / 10.0).round() * 10.0;
                self.cash[0] += pay;
                self.att[r.ally] = (self.att[r.ally] + 12.0).min(100.0);
                self.add_xp(2.5 * pay.max(0.0).sqrt());
                self.toast(&format!("{} paid ${} clean for the {}.", fname(r.ally), pay as i32, prod_name(r.prod)), false);
                self.sfx(Sfx::Cash);
                self.reqs.remove(i);
            }
            _ => self.sfx(Sfx::Err),
        }
    }
    fn step_reqs(&mut self, dt: f32) {
        for r in self.reqs.iter_mut() {
            r.t -= dt;
        }
        // finished hit requests
        let mut done = vec![];
        for (i, r) in self.reqs.iter().enumerate() {
            if r.kind == 2 && self.get(r.target).is_none() {
                done.push(i);
            }
        }
        for i in done.into_iter().rev() {
            let r = self.reqs.remove(i);
            self.cash[0] += r.amt;
            self.att[r.ally] = (self.att[r.ally] + 20.0).min(100.0);
            self.add_xp(150.0);
            self.toast(&format!("{}: \"Target's gone. Here's ${} like we said.\"", fname(r.ally), r.amt as i32), false);
            self.sfx(Sfx::Cash);
        }
        let expired: Vec<Req> = self.reqs.iter().filter(|r| r.t <= 0.0).cloned().collect();
        self.reqs.retain(|r| r.t > 0.0);
        for r in expired {
            self.att[r.ally] = (self.att[r.ally] - 6.0).max(-100.0);
            self.toast(&format!("{} is annoyed you ignored them.", fname(r.ally)), true);
        }
        self.req_t -= dt;
        if self.req_t > 0.0 {
            return;
        }
        self.req_t = gen_range(80.0, 140.0);
        let allies: Vec<usize> = (1..NG).filter(|&f| self.alive[f] && self.ally[0][f] && !self.reqs.iter().any(|r| r.ally == f)).collect();
        if allies.is_empty() {
            return;
        }
        let a = allies[gen_range(0, allies.len())];
        let kind = gen_range(0, 3u8);
        let mut r = Req { ally: a, kind, amt: 0.0, prod: 0, target: 0, t: 120.0 };
        match kind {
            0 => {
                r.amt = (600.0 + self.t * 0.8).min(3000.0).round();
                self.toast(&format!("{} asks for a ${} loan. (Empire > Gangs)", fname(a), r.amt as i32), false);
            }
            1 => {
                let owned: Vec<usize> = self.ents.iter().filter(|e| e.f == 0).filter_map(|e| match e.bt() { Some(BT::Lab(i)) => Some(i as usize), _ => None }).collect();
                if owned.is_empty() {
                    return;
                }
                r.prod = owned[gen_range(0, owned.len())];
                r.amt = (gen_range(40.0, 120.0f32) / 5.0).round() * 5.0;
                self.toast(&format!("{} wants {} {} and pays well. (Empire > Gangs)", fname(a), r.amt as i32, prod_name(r.prod)), false);
            }
            _ => {
                let foes: Vec<usize> = (1..NG).filter(|&f| f != a && self.alive[f] && self.hostile(a, f) && self.hostile(0, f)).collect();
                if foes.is_empty() {
                    return;
                }
                let foe = foes[gen_range(0, foes.len())];
                let tg: Vec<(u32, f32, f32)> = self.ents.iter().filter(|e| e.f == foe && e.is_b() && !e.is(BT::Hq) && !e.is(BT::Wall)).map(|e| (e.id, e.x, e.y)).collect();
                if tg.is_empty() {
                    return;
                }
                let (id, x, y) = tg[gen_range(0, tg.len())];
                r.target = id;
                r.amt = 1500.0;
                r.t = 180.0;
                self.pings.push((x, y, 0.0));
                self.explored[Self::cell(x, y)] = 1;
                let n = self.get(id).map(|e| e.name()).unwrap_or("building");
                self.toast(&format!("{} will pay $1500 if {}'s {} gets burned in 3 minutes. (marked on the map)", fname(a), fname(foe), n), false);
            }
        }
        self.sfx(Sfx::Click);
        self.reqs.push(r);
    }

    /// Research, mixing labs, spike strips and the rest of the v4 systems.
    fn step_v4(&mut self, dt: f32) {
        for c in self.borrow_cd.iter_mut() {
            *c = (*c - dt).max(0.0);
        }
        // research
        if let Some((k, i, t, d)) = self.research {
            let sp = self.rnd_speed();
            let t = t + dt * sp.max(0.0);
            if sp > 0.0 && t >= d {
                self.research = None;
                if k == 0 {
                    self.techs[i] = true;
                    self.toast(&format!("Research done: {}. {}", TECHS[i].name, TECHS[i].desc), false);
                } else {
                    self.blends[i] = true;
                    self.toast(&format!("New blend: {} ({} + {}). Make it at a Mixing lab; it sells for ${:.0}/unit.", BLENDS[i].name, prod_name(BLENDS[i].a), prod_name(BLENDS[i].b), prod_price(i + LABS.len())), false);
                }
                self.sfx(Sfx::Done);
                self.add_xp(80.0);
            } else {
                self.research = Some((k, i, t, d));
            }
        }
        // mixing labs turn two products into a blend
        let rate = if self.has(tech::MIXING) { 1.0 } else { 0.5 };
        let mixers: Vec<(u8, u8)> = self.ents.iter().filter(|e| e.f == 0 && e.done && e.is(BT::Mixer)).map(|e| (e.recipe, e.lvl)).collect();
        let cap = self.stock_cap();
        for (rc, l) in mixers {
            let Some((a, b, out, sp)) = self.recipe_io(rc as usize) else { continue };
            let amt = (rate * sp * l as f32 * dt).min(self.stock[a]).min(self.stock[b]).min((cap - self.stock[out]).max(0.0));
            if amt > 0.0 {
                self.stock[a] -= amt;
                self.stock[b] -= amt;
                self.stock[out] += amt;
                self.mixed += amt;
                // v8: designer-cut variants are flashy and draw attention
                if out >= NBASE && custom(out - NBASE).map(|c| c.cut == 3).unwrap_or(false) {
                    self.add_heat(amt * 0.04);
                }
            }
        }
        // spike strips hurt hostile crews on them
        self.spikes = self.ents.iter().filter(|e| e.done && e.is(BT::Spikes)).map(|e| (e.f, e.x, e.y)).collect();
        if !self.spikes.is_empty() {
            let hits: Vec<(u32, usize)> = self
                .ents
                .iter()
                .filter(|u| !u.is_b() && u.hp > 0.0)
                .filter_map(|u| self.spikes.iter().find(|&&(sf, sx, sy)| self.hostile(sf, u.f) && (sx - u.x).hypot(sy - u.y) < SPIKE_R + 14.0).map(|s| (u.id, s.0)))
                .collect();
            for (id, f) in hits {
                self.damage(id, 7.0 * dt, f, 0);
            }
        }
        self.step_joint(dt);
        self.step_reqs(dt);
    }
    pub fn set_recipe(&mut self, id: u32, dir: i32) {
        let known: Vec<u8> = (0..(BLENDS.len() + NCUST) as u8).filter(|&i| self.recipe_io(i as usize).is_some()).collect();
        if known.is_empty() {
            self.toast("Research a blend (Empire > R&D) or invent a variant (Empire > Mix Lab) first.", true);
            return;
        }
        let Some(e) = self.get_mut(id) else { return };
        let pos = known.iter().position(|&r| r == e.recipe);
        let n = known.len() as i32;
        let next = match pos {
            None => 0,
            Some(p) => ((p as i32 + dir) % n + n) % n,
        };
        e.recipe = known[next as usize];
    }
    /// Seconds of guaranteed calm left before a rival may start a raid on you.
    pub fn calm_left(&self) -> f32 {
        (self.calm_until - self.t).max(0.0)
    }
    /// Is someone currently massing or raiding you?
    pub fn raid_on_me(&self) -> Option<usize> {
        (1..NG).find(|&f| self.alive[f] && (self.ai[f].phase == 1 || self.ai[f].phase == 2) && self.ai[f].tf == 0)
    }
}

// ---------- v5: police, dark web, alliance perks, music mood ----------
impl Game {
    pub fn add_heat(&mut self, v: f32) {
        let k = if self.has(tech::LAWYER) { 0.6 } else { 1.0 } * if v > 0.0 { ldr().heat } else { 1.0 } * if v > 0.0 { self.mod_mult(ModK::Heat) * if self.lux[4] { 0.25 } else { 1.0 } * self.wx.heat_mult() } else { 1.0 };
        self.heat = (self.heat + v * k).clamp(0.0, 100.0);
    }
    pub fn precinct(&self) -> Option<&Ent> {
        self.ents.iter().find(|e| e.f == POL && e.is(BT::Precinct))
    }
    pub fn spawn_precinct(&mut self) {
        let (x, y) = PRECINCT;
        self.add_b(BT::Precinct, POL, x, y, true);
        self.add_b(BT::Sentry, POL, x - 110.0, y + 100.0, true);
        self.add_b(BT::Sentry, POL, x + 110.0, y - 100.0, true);
        for i in 0..4 {
            let id = self.add_u(UT::Cop, POL, x - 60.0 + i as f32 * 40.0, y + 90.0);
            if let Some(u) = self.get_mut(id) {
                u.role = Role::Guard;
            }
        }
    }
    pub fn bribe_cost(&self) -> f32 {
        ((500.0 + self.heat * 45.0) * (1.0 - 0.12 * self.n_allies() as f32).max(0.5) / 50.0).round() * 50.0
    }
    /// Pay off the police: heat drops and they leave you alone for a while.
    pub fn bribe(&mut self) -> bool {
        let cost = self.bribe_cost();
        if self.cash[0] < cost || self.precinct().is_none() {
            return false;
        }
        self.cash[0] -= cost;
        self.heat = (self.heat - 45.0).max(0.0);
        self.bribe_t = 240.0;
        let home = PRECINCT;
        for u in self.ents.iter_mut().filter(|u| u.f == POL && !u.is_b() && u.role == Role::Raid) {
            u.role = Role::Guard;
            u.tg = 0;
            u.order = Order::Move(home.0 + gen_range(-120.0, 120.0), home.1 + gen_range(60.0, 160.0));
            u.ax = home.0;
            u.ay = home.1;
        }
        self.toast("Envelope delivered. The police look the other way for 4 minutes.", false);
        self.cop_say("bribe");
        self.sfx(Sfx::Cash);
        true
    }
    pub fn police_raiding(&self) -> usize {
        self.ents.iter().filter(|u| u.f == POL && !u.is_b() && u.role == Role::Raid).count()
    }
    pub(crate) fn police_raid(&mut self, victim: usize) {
        let Some(p) = self.precinct().map(|p| (p.x, p.y)) else { return };
        let targets: Vec<(f32, f32, f32)> = self.ents.iter().filter(|e| e.f == victim && e.is_b() && e.done && !e.is(BT::Wall) && !e.is(BT::Spikes)).map(|e| (e.x, e.y, (e.x - p.0).hypot(e.y - p.1) - if e.bt().map(|b| b.is_lab() || matches!(b, BT::Front(_))).unwrap_or(false) { 600.0 } else { 0.0 })).collect();
        let Some(&(tx, ty, _)) = targets.iter().min_by(|a, b| a.2.partial_cmp(&b.2).unwrap()) else { return };
        let heat = if victim == 0 { self.heat } else { 35.0 };
        let n = ((2.0 + heat / 12.0) * if victim == 0 && self.lux[4] { 0.5 } else { 1.0 }).max(1.0) as usize;
        let swat = if heat > 60.0 { n / 4 + 1 } else { 0 };
        for i in 0..n + swat {
            let k = if i < swat { UT::Swat } else { UT::Cop };
            let a = i as f32 * 0.7;
            let id = self.add_u(k, POL, p.0 + a.cos() * 80.0, p.1 + 90.0 + a.sin() * 40.0);
            if let Some(u) = self.get_mut(id) {
                u.role = Role::Raid;
                u.order = Order::AMove(tx + gen_range(-60.0, 60.0), ty + gen_range(-60.0, 60.0));
            }
        }
        self.pings.push((tx, ty, 0.0));
        if victim == 0 {
            self.pol_raids += 1;
            self.heat = (self.heat - 18.0).max(0.0);
            self.toast(&format!("POLICE RAID! {} officers are on the way. Fight them or bribe them (Empire > Police).", n + swat), true);
            let k = self.pol_raids % 4 + 1;
            self.cop_say(&format!("raid{}", k));
            self.sfx(Sfx::Alarm);
        } else if self.is_exp(tx, ty) {
            self.toast(&format!("The police are raiding {}.", fname(victim)), false);
            self.cop_say("rival");
        }
    }
    fn step_police(&mut self, dt: f32) {
        // heat builds with labs and dirty money, and slowly cools
        let labs = self.ents.iter().filter(|e| e.f == 0 && e.done && e.boosts & 4 == 0 && e.bt().map(|b| b.is_lab()).unwrap_or(false)).count() as f32;
        let gain = 0.004 * labs + if self.dirty > 20000.0 { 0.03 } else { 0.0 };
        self.add_heat(gain * dt);
        self.heat = (self.heat - 0.06 * dt).max(0.0);
        self.bribe_t = (self.bribe_t - dt).max(0.0);
        // one warning each time your heat climbs
        if self.heat < 25.0 {
            self.heat_said = false;
        } else if self.heat >= 55.0 && !self.heat_said && self.precinct().is_some() {
            self.heat_said = true;
            self.cop_say("heat");
        }
        if self.precinct().is_none() {
            if self.pol_down <= 0.0 {
                self.pol_down = 300.0;
                self.heat = 0.0;
                self.add_xp(500.0);
                for u in self.ents.iter_mut().filter(|u| u.f == POL && !u.is_b()) {
                    u.hp = 0.0;
                    u.killer = None;
                }
                self.toast("The police precinct is burning. No cops for 5 minutes, and your heat is wiped.", false);
                self.cop_say("burn");
                self.sfx(Sfx::Done);
            }
            self.pol_down -= dt;
            if self.pol_down <= 0.0 {
                self.pol_down = 0.0;
                self.spawn_precinct();
                self.reindex();
                self.toast("The city rebuilt the police precinct.", true);
                self.cop_say("back");
            }
            return;
        }
        // keep a few cops on the steps
        let guards = self.ents.iter().filter(|u| u.f == POL && !u.is_b() && u.role == Role::Guard).count();
        if guards < 4 && gen_range(0.0, 1.0) < dt / 20.0 {
            let (x, y) = PRECINCT;
            self.add_u(UT::Cop, POL, x + gen_range(-60.0, 60.0), y + 90.0);
        }
        // officers back at the station go off shift
        let mut keep = 0;
        let (px, py) = PRECINCT;
        let home = self.ents.iter().filter(|u| u.f == POL && !u.is_b() && u.role == Role::Guard && (u.x - px).hypot(u.y - py) < 320.0).count();
        if home > 8 { self.ents.retain(|u| {
            if u.f == POL && !u.is_b() && u.role == Role::Guard && (u.x - px).hypot(u.y - py) < 320.0 {
                keep += 1;
                return keep <= 8;
            }
            true
        });
        self.reindex(); }
        // finished raids walk home
        for u in self.ents.iter_mut().filter(|u| u.f == POL && !u.is_b() && u.role == Role::Raid && u.order == Order::None && u.tg == 0) {
            u.role = Role::Guard;
            u.order = Order::Move(PRECINCT.0 + gen_range(-150.0, 150.0), PRECINCT.1 + gen_range(60.0, 180.0));
            u.ax = PRECINCT.0;
            u.ay = PRECINCT.1;
        }
        self.pol_t -= dt;
        if self.pol_t > 0.0 {
            return;
        }
        self.pol_t = (140.0 - self.heat * 0.8).max(60.0);
        if self.police_raiding() > 0 {
            return;
        }
        if self.heat >= 30.0 && self.bribe_t <= 0.0 && self.alive[0] && self.convoy.is_none() {
            self.police_raid(0);
        } else if gen_range(0.0, 1.0) < 0.35 {
            let gangs: Vec<usize> = (1..NG).filter(|&f| self.alive[f]).collect();
            if !gangs.is_empty() {
                let v = gangs[gen_range(0, gangs.len())];
                self.police_raid(v);
            }
        }
    }

    // ----- dark web -----
    pub fn dw_slots(&self) -> usize {
        self.ents.iter().filter(|e| e.f == 0 && e.done && e.is(BT::Server)).map(|e| e.lvl as usize).sum()
    }
    fn server_lvl(&self) -> u8 {
        self.ents.iter().filter(|e| e.f == 0 && e.done && e.is(BT::Server)).map(|e| e.lvl).max().unwrap_or(0)
    }
    fn gen_dw(&self) -> Deal {
        let lvl = self.server_lvl().max(1) as f32;
        let hidden = if self.has(tech::HIDDEN) { 0.6 } else { 1.0 };
        let dest = COUNTRIES[gen_range(0, COUNTRIES.len())];
        let (npc, buyer) = (None, DW_HANDLES[gen_range(0, DW_HANDLES.len())].to_string());
        let hq = self.hq_lvl(0);
        if gen_range(0.0, 1.0) < 0.65 {
            let owned: Vec<usize> = self.ents.iter().filter(|e| e.f == 0).filter_map(|e| match e.bt() { Some(BT::Lab(i)) => Some(i as usize), _ => None }).collect();
            let arms: Vec<usize> = owned.iter().copied().filter(|&i| is_arms(i)).collect();
            let blends: Vec<usize> = self.mixed_known();
            let r = gen_range(0.0, 1.0);
            let lab = if !arms.is_empty() && r < 0.4 { arms[gen_range(0, arms.len())] } else if !blends.is_empty() && r < 0.6 { blends[gen_range(0, blends.len())] } else if owned.is_empty() { gen_range(0, 9) } else { owned[gen_range(0, owned.len())] };
            let size = gen_range(0.0, 1.0f32);
            let qty = ((20.0 + size * 100.0) * if lab >= LABS.len() { 0.4 } else { 1.0 } / 5.0).round().max(1.0) * 5.0;
            let pay = (qty * prod_price(lab) * gen_range(2.6, 3.6) * self.tech_pay() / 50.0).round() * 50.0;
            let risk = 0.12 * (1.0 - 0.15 * (lvl - 1.0)) * hidden;
            Deal { npc, buyer, lab, qty, pay, dur: gen_range(40.0, 90.0), t: 0.0, life: gen_range(150.0, 240.0), route: 3, dest, risk, kind: 0 }
        } else {
            // import something you can't make (or can't make enough of)
            let pool: Vec<usize> = (0..LABS.len()).filter(|&i| LABS[i].req <= (hq + 1).min(5)).collect();
            let lab = pool[gen_range(0, pool.len())];
            let qty = (gen_range(50.0, 200.0f32) / 10.0).round() * 10.0;
            let pay = (qty * prod_price(lab) * gen_range(0.45, 0.65) / 50.0).round() * 50.0;
            let risk = 0.08 * (1.0 - 0.15 * (lvl - 1.0)) * hidden;
            Deal { npc, buyer, lab, qty, pay, dur: gen_range(30.0, 60.0), t: 0.0, life: gen_range(150.0, 240.0), route: 4, dest, risk, kind: 0 }
        }
    }
    pub fn accept_dw(&mut self, i: usize) -> bool {
        if i >= self.dw_offers.len() || self.dw_active.len() >= self.dw_slots() {
            return false;
        }
        let d = self.dw_offers[i].clone();
        if d.route == 3 {
            if self.stock[d.lab] < d.qty {
                return false;
            }
            self.stock[d.lab] -= d.qty;
            self.add_heat(3.0);
            self.toast(&format!("Packed {} {} for {} in {}. ${} in crypto when it lands.", d.qty as i32, prod_name(d.lab), d.buyer, d.dest, d.pay as i32), false);
        } else {
            if self.cash[0] < d.pay {
                return false;
            }
            self.cash[0] -= d.pay;
            self.add_heat(2.0);
            self.toast(&format!("Ordered {} {} from {} in {}. Arrives in {}s.", d.qty as i32, prod_name(d.lab), d.buyer, d.dest, d.dur as i32), false);
        }
        self.dw_offers.remove(i);
        self.sfx(Sfx::Done);
        self.dw_active.push(Deal { t: 0.0, ..d });
        true
    }
    fn step_dw(&mut self, dt: f32) {
        let slots = self.dw_slots();
        for o in self.dw_offers.iter_mut() {
            o.life -= dt;
        }
        self.dw_offers.retain(|o| o.life > 0.0 && slots > 0);
        while slots > 0 && self.dw_offers.len() < 5 {
            let o = self.gen_dw();
            self.dw_offers.push(o);
        }
        let mut done = vec![];
        for (i, d) in self.dw_active.iter_mut().enumerate() {
            d.t += dt;
            if d.t >= d.dur {
                done.push(i);
            }
        }
        let cap = self.stock_cap();
        for i in done.into_iter().rev() {
            let d = self.dw_active.remove(i);
            if gen_range(0.0, 1.0) < d.risk {
                self.toast(&format!("Intercepted: the parcel {} {} was seized in {}.", if d.route == 3 { "for" } else { "from" }, d.buyer, d.dest), true);
                self.sfx(Sfx::Alarm);
                self.add_heat(6.0);
                continue;
            }
            self.dw_done += 1;
            if d.route == 3 {
                let clean = d.pay * 0.85;
                self.cash[0] += clean;
                self.add_xp(2.5 * d.pay.max(0.0).sqrt());
                self.toast(&format!("{} paid. ${} clean after the crypto tumbler's cut.", d.buyer, clean as i32), false);
                self.sfx(Sfx::Cash);
            } else {
                self.stock[d.lab] = (self.stock[d.lab] + d.qty).min(cap.max(self.stock[d.lab] + d.qty));
                self.toast(&format!("Import arrived: {} {} added to your stock.", d.qty as i32, prod_name(d.lab)), false);
                self.sfx(Sfx::Done);
            }
        }
    }

    /// Allies with a good attitude send you a cut every 90 seconds.
    fn step_tribute(&mut self, dt: f32) {
        self.tribute_t -= dt;
        if self.tribute_t > 0.0 {
            return;
        }
        self.tribute_t = 90.0;
        let mut total = 0.0;
        for f in 1..NG {
            if self.alive[f] && self.ally[0][f] && self.att[f] >= 50.0 {
                total += (120.0 + self.income(f) * 6.0).round();
            }
        }
        if total > 0.0 {
            self.cash[0] += total;
            self.toast(&format!("Your allies sent their cut: +${}.", total as i32), false);
            self.sfx(Sfx::Cash);
        }
    }
    pub fn tribute_est(&self) -> f32 {
        (1..NG).filter(|&f| self.alive[f] && self.ally[0][f] && self.att[f] >= 50.0).map(|f| (120.0 + self.income(f) * 6.0).round()).sum()
    }

    fn step_v5(&mut self, dt: f32) {
        self.step_police(dt);
        self.step_convoy(dt);
        self.step_dw(dt);
        self.step_tribute(dt);
        // allied crews help push back police raids on you
        // music mood
        let hq = self.ents.iter().find(|e| e.f == 0 && e.is(BT::Hq)).map(|h| (h.x, h.y)).unwrap_or(HOMES[0]);
        let cops_near = self.ents.iter().any(|u| u.f == POL && !u.is_b() && u.role == Role::Raid && (u.x - hq.0).hypot(u.y - hq.1) < 2500.0);
        let fighting = self.t - self.alert_t < 8.0;
        self.mood = if cops_near && fighting { 3 } else if fighting || self.raid_on_me().is_some() { 2 } else if self.heat > 50.0 || cops_near || self.joint.is_some() { 1 } else { 0 };
    }

    /// Explosion with no lingering cloud (rockets, cannon shells).
    pub fn blast(&mut self, x: f32, y: f32, r: f32, dmg: f32, f: usize) {
        let ids: Vec<(u32, f32, bool)> = self.ents.iter().filter(|e| self.hostile(e.f, f) && e.hp > 0.0).map(|e| (e.id, (e.x - x).hypot(e.y - y) - e.rad(), e.is_b())).filter(|t| t.1 < r).collect();
        for (id, d, b) in ids {
            let fall = 1.0 - (d.max(0.0) / r) * 0.5;
            self.damage(id, dmg * fall * if b { 0.7 } else { 1.0 }, f, 0);
        }
        self.fx.push(Fx::new(FxK::Boom, x, y, 0.55, r, c(0xffb050)));
        for _ in 0..8 {
            self.parts.push(Part { x: x + gen_range(-r * 0.4, r * 0.4), y: y + gen_range(-r * 0.4, r * 0.4), vx: gen_range(-40.0, 40.0), vy: gen_range(-50.0, -10.0), t: 0.0, m: gen_range(0.8, 1.8), c: c(0x666666), r: gen_range(8.0, 16.0) });
        }
        self.sounds.push((Sfx::Boom, x, y));
    }
}

// ---------- saving (see save.rs) ----------
save_enum!(Kind { B(a) = 0, U(a) = 1 });
save_enum!(Order { None = 0, Move(a, b) = 1, AMove(a, b) = 2, Atk(a) = 3 });
save_enum!(Role { Guard = 0, Raid = 1, Turf = 2 });
save_struct!(Ent { id, kind, f, x, y, hp, mhp, lvl, done, prog, q, qt, cd, ang, hit_t, rally, order, tg, scan, ax, ay, role, acd, killer, killer_id, walk, flash, swing, kills, retreat, hold, sec, shut, recipe, boosts, op, side, walked });
save_struct!(Turf { n, x, y, o, p, c });
save_struct!(Ai { think, bt, nw, wave, turf_t, tf, phase, stage, target, gather_t, wave_size, bomb_cd, dis_inc, dis_labs, dis_frozen, stage2, group2 });
save_struct!(Deal { buyer, npc, lab, qty, pay, dur, t, life, route, dest, risk, kind });
save_struct!(Hit { f, target, man, t, dur, odds });
save_enum!(PK { Bullet = 0, Rifle = 1, Bottle = 2, Lob = 3, Rocket = 4, Shell = 5 });
save_struct!(Proj { k, x, y, x0, y0, tid, tx, ty, d, f, src, sp, dead });
save_enum!(FxK { Boom = 0, Hit = 1, Die = 2, Ring = 3, Flask = 4, Pool = 5, Fire = 6, Tracer = 7, Heal = 8, Bomb = 9 });
save_struct!(Fx { k, x, y, x0, y0, t, m, r, c, done, f, dps });
save_struct!(Part { x, y, vx, vy, t, m, c, r });
save_struct!(Float { x, y, s, t });
save_enum!(Sfx { Shot = 0, Punch = 1, Boom = 2, Click = 3, Err = 4, Build = 5, Done = 6, Cash = 7, Throw = 8, Alarm = 9, Riser = 10, Impact = 11 });
save_struct!(Stats { built, trained, kills, raided, lost });
save_struct!(Game { t, diff, nid, cash, ents, idx, turf, alive, explored, vis, hero_t, over, st, ai, projs, fx, parts, floats, pings, toasts, sounds, barks, heat_said, alert_t, fog_t, view, dmg_mult, inc_mult, help, stock, dirty, offers, active, xp, rep, lots, wash_rate, washed, deals_done, xp_pending, ally, att, diplo_t, market, market_t, hits, ov_offers, techs, blends, research, calm_until, joint, reqs, req_t, borrow_cd, joint_cd, spikes, mixed, heat, bribe_t, convoy, shake_t, pol_t, pol_down, pol_raids, dw_offers, dw_active, dw_done, tribute_t, mood, bgrid, ops, op_cd, ops_done, crew_dmg, nukes, nuke_flash, nuke_arm, nuke_at, boss_back, raid_warn, land, land_bought, earned, decision, event_t, mods, contracts, contract_offers, contract_t, pacts, pact_t, newsfeed, sabos, crew_up, lux, area_rich, shake, land_t, events_seen, outpost_paid, v8, v9, folk, wx, nav });
save_struct!(Op { kind, foe, units, stage, t, tx, ty, caught, loot });
save_struct!(Joint { ally, foe, stage, target, t, go, units });
save_struct!(Req { ally, kind, amt, prod, target, t });
