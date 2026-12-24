//! The police shakedown: when your heat is up, the captain rolls onto your street with a convoy and wants
//! money. Pay and your heat is gone for a while; refuse and his officers attack on the spot.
use super::*;
use crate::life::LANE;

/// Bumper to bumper distance in the convoy.
const GAP: f32 = 50.0;
/// Heat that brings the captain out (the same as for raids).
const HOT: f32 = 30.0;

pub struct Officer {
    pub ut: UT,
    /// where they climb out, and where they stand
    pub from: (f32, f32),
    pub to: (f32, f32),
}
pub struct Convoy {
    /// 0 driving in, 1 getting out, 2 waiting for your answer, 3 leaving, 4 fighting (the cars stay parked)
    pub phase: u8,
    pub t: f32,
    /// the way the first car faces where it stops
    pub dir: (f32, f32),
    /// where the first car stops
    pub stop: (f32, f32),
    pub cars: usize,
    /// the last cars are SWAT vans
    pub vans: usize,
    pub crew: Vec<Officer>,
    /// 0 everyone in the cars, 1 everyone in place
    pub out: f32,
    /// your Compound, which the officers face
    pub hq: (f32, f32),
    /// the way they drive, a spot every `LEG` units
    way: Vec<(f32, f32)>,
    /// how far the first car has driven, of `run` to the stop and `exit` past it
    s: f32,
    v: f32,
    run: f32,
    exit: f32,
}
/// Distance between the spots of a convoy's way.
const LEG: f32 = 20.0;

/// The spot `s` units along a way, and the heading there.
fn along(way: &[(f32, f32)], s: f32) -> (f32, f32, f32) {
    let k = (s / LEG).clamp(0.0, way.len() as f32 - 1.001);
    let i = k as usize;
    let (a, b, f) = (way[i], way[i + 1], k - i as f32);
    // look a car's length ahead and behind, so the nose turns smoothly
    let (p, q) = (way[i.saturating_sub(1)], way[(i + 2).min(way.len() - 1)]);
    (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f, (q.1 - p.1).atan2(q.0 - p.0))
}
impl Convoy {
    /// Heading of car `i`.
    pub fn car_ang(&self, i: usize) -> f32 {
        along(&self.way, self.s - i as f32 * GAP).2
    }
    /// Car `i`: x, y, how solid it looks (it fades in and out at the ends of its way), is it a van.
    pub fn car(&self, i: usize) -> (f32, f32, f32, bool) {
        let p = self.s - i as f32 * GAP;
        let show = (p / 80.0).min((self.run + self.exit - p) / 80.0).clamp(0.0, 1.0);
        let (x, y, _) = along(&self.way, p);
        (x, y, show, i + self.vans >= self.cars)
    }
    /// The ground car `i` takes up.
    pub fn rect(&self, i: usize, pad: f32) -> Rect {
        let (x, y, a) = along(&self.way, self.s - i as f32 * GAP);
        let (c, s) = (a.cos().abs(), a.sin().abs());
        let (hx, hy) = (c * 19.0 + s * 9.0 + pad, s * 19.0 + c * 9.0 + pad);
        Rect::new(x - hx, y - hy, hx * 2.0, hy * 2.0)
    }
}

/// The right-hand lane of the road along a grid line, or None where there is no road for cars. `sg` is the way you drive.
fn on_road(axis: u8, line: i32, at: f32, sg: f32) -> Option<(f32, f32)> {
    use crate::areas::{bend, road, Road};
    if !(20.0..WW - 20.0).contains(&at) {
        return None;
    }
    let k = (at / ROAD).floor() as i32;
    let r = if axis == 0 { road(0, k, line) } else { road(1, line, k) };
    if !matches!(r, Road::Street | Road::Country | Road::Dirt) {
        return None;
    }
    let mid = line as f32 * ROAD + bend(axis, line, at).0;
    Some(if axis == 0 { (at, mid + sg * LANE) } else { (mid - sg * LANE, at) })
}
/// Follow that lane from `at` as far as it goes: until the road ends, something stands on it, or `max`.
fn follow(obs: &[Rect], axis: u8, line: i32, at: f32, sg: f32, dir: f32, max: f32) -> Vec<(f32, f32)> {
    let mut out = vec![];
    let mut d = 0.0;
    while d <= max {
        let Some(p) = on_road(axis, line, at + dir * d, sg) else { break };
        if obs.iter().any(|r| r.contains(vec2(p.0, p.1))) {
            break;
        }
        out.push(p);
        d += LEG;
    }
    out
}
/// Can police cars cross this spot of open land? Dry, fairly level, nothing built on it, no city block.
fn open_land(obs: &[Rect], x: f32, y: f32) -> bool {
    use crate::areas;
    (30.0..WW - 30.0).contains(&x)
        && (30.0..WH - 30.0).contains(&y)
        && !obs.iter().any(|r| r.contains(vec2(x, y)))
        && (areas::road_dist(x, y) < 24.0 || (!areas::is_city((x / ROAD) as i32, (y / ROAD) as i32) && areas::water(x, y) < -8.0 && areas::hill(x, y) < 8.0))
}
/// Round the corners off a way and give it a spot every `LEG` units.
fn smooth_way(mut p: Vec<(f32, f32)>) -> Vec<(f32, f32)> {
    for _ in 0..3 {
        let mut q = vec![p[0]];
        for w in p.windows(2) {
            let mix = |k: f32| (w[0].0 + (w[1].0 - w[0].0) * k, w[0].1 + (w[1].1 - w[0].1) * k);
            q.extend([mix(0.25), mix(0.75)]);
        }
        q.push(p[p.len() - 1]);
        p = q;
    }
    let mut out = vec![p[0]];
    let mut left = LEG;
    for w in p.windows(2) {
        let l = (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1);
        let mut d = left;
        while d <= l {
            out.push((w[0].0 + (w[1].0 - w[0].0) * d / l, w[0].1 + (w[1].1 - w[0].1) * d / l));
            d += LEG;
        }
        left = d - l;
    }
    out
}

/// A way in: the spots, how many units to the stop, how many past it, and how good it is.
struct WayIn {
    way: Vec<(f32, f32)>,
    run: f32,
    exit: f32,
    score: f32,
}
impl Game {
    /// Send the captain. False if there's no police station or no way to reach your Compound.
    pub fn start_convoy(&mut self) -> bool {
        if self.convoy.is_some() || self.precinct().is_none() || !self.alive[0] {
            return false;
        }
        let Some(hq) = self.ents.iter().find(|e| e.f == 0 && e.is(BT::Hq)).map(|e| (e.x, e.y)) else { return false };
        let cars = 4 + ((self.heat - 25.0).max(0.0) / 22.0).min(3.0) as usize;
        let vans = if self.heat > 60.0 { cars - 5 } else { 0 };
        let mut obs: Vec<Rect> = self.ents.iter().filter(|e| e.is_b() && !e.is(BT::Spikes)).map(|e| Rect::new(e.x - e.rad(), e.y - e.rad(), e.rad() * 2.0, e.rad() * 2.0)).collect();
        obs.extend(self.lots.iter().map(|l| Rect::new(l.1 - 50.0, l.2 - 50.0, 100.0, 108.0)));
        obs.extend(self.turf.iter().map(|t| Rect::new(t.x - 34.0, t.y - 34.0, 68.0, 68.0)));
        // room for the width of a car around everything
        let obs: Vec<Rect> = obs.iter().map(|r| Rect::new(r.x - 14.0, r.y - 14.0, r.w + 28.0, r.h + 28.0)).collect();
        let need = cars as f32 * GAP + 120.0;
        let Some(w) = self.road_in(&obs, hq, need).or_else(|| Self::field_in(&obs, hq, need)) else { return false };
        let (sx, sy, sa) = along(&w.way, w.run);
        let (stop, dir) = ((sx, sy), (sa.cos(), sa.sin()));
        let mut cv = Convoy { phase: 0, t: 0.0, dir, stop, cars, vans, crew: vec![], out: 0.0, hq, way: w.way, s: 0.0, v: 170.0, run: w.run, exit: w.exit };
        // two officers a car, one out of each side, and the captain out front
        for i in 0..cars {
            let (x, y, a) = along(&cv.way, cv.run - i as f32 * GAP);
            let (ca, sa) = (a.cos(), a.sin());
            let ut = if i + vans >= cars { UT::Swat } else { UT::Cop };
            for w in [-1.0, 1.0] {
                let at = |f: f32, s: f32| (x + ca * f - sa * s * w, y + sa * f + ca * s * w);
                cv.crew.push(Officer { ut, from: at(0.0, 9.0), to: at(8.0, 25.0) });
            }
        }
        cv.crew.push(Officer { ut: UT::Cop, from: (stop.0 + dir.0 * 18.0, stop.1 + dir.1 * 18.0), to: (stop.0 + dir.0 * 42.0, stop.1 + dir.1 * 42.0) });        self.pings.push((stop.0, stop.1, 0.0));
        self.toast(&format!("{} police cars are rolling up on your street. The captain wants a word.", cars), true);
        self.sfx(Sfx::Alarm);
        self.convoy = Some(cv);
        // no separate raid while he's here
        self.pol_t = self.pol_t.max(60.0);
        true
    }
    /// The closest open stretch of real road, right up to the front door if it's free.
    fn road_in(&self, obs: &[Rect], hq: (f32, f32), need: f32) -> Option<WayIn> {
        let mut best: Option<WayIn> = None;
        for axis in [0u8, 1] {
            let (across, down) = if axis == 0 { (hq.1, hq.0) } else { (hq.0, hq.1) };
            let mut obs = obs.to_vec();
            if axis == 1 {
                // they won't stop or race across the railway
                obs.push(Rect::new(0.0, RAIL_Y - 40.0, WW, 80.0));
            }
            for k in -2i32..=2 {
                let line = (across / ROAD).round() as i32 + k;
                for sg in [-1.0f32, 1.0] {
                    for off in [-480.0f32, -320.0, -160.0, -60.0, 90.0, 160.0, 200.0, 320.0, 480.0] {
                        // `off` is how far short of the door they stop
                        let at = down - sg * off;
                        let Some(stop) = on_road(axis, line, at, sg) else { continue };
                        let far = (stop.0 - hq.0).hypot(stop.1 - hq.1);
                        if far > 640.0 {
                            continue;
                        }
                        let mut way = follow(&obs, axis, line, at, sg, -sg, 1400.0);
                        let run = (way.len() as f32 - 1.0) * LEG;
                        if run < need {
                            continue;
                        }
                        way.reverse();
                        let past = follow(&obs, axis, line, at + sg * LEG, sg, sg, 1200.0);
                        let exit = past.len() as f32 * LEG;
                        way.extend(past);
                        let score = run - 1.5 * far + if self.is_exp(stop.0, stop.1) { 300.0 } else { 0.0 };
                        if best.as_ref().is_none_or(|b| score > b.score) {
                            best = Some(WayIn { way, run, exit, score });
                        }
                    }
                }
            }
        }
        best
    }
    /// No road at the door: turn off the nearest one, drive up over open land, stop beside the Compound,
    /// and swing round it back to the road afterwards.
    fn field_in(obs: &[Rect], hq: (f32, f32), need: f32) -> Option<WayIn> {
        let mut best: Option<WayIn> = None;
        for axis in [0u8, 1] {
            let (across, down) = if axis == 0 { (hq.1, hq.0) } else { (hq.0, hq.1) };
            for k in -4i32..=4 {
                let line = (across / ROAD).round() as i32 + k;
                for sg in [-1.0f32, 1.0] {
                    for off in [-600.0f32, -300.0, 0.0, 300.0, 600.0] {
                        let at = down - sg * off;
                        let Some(gate) = on_road(axis, line, at, sg) else { continue };
                        let far = (gate.0 - hq.0).hypot(gate.1 - hq.1);
                        if far > 1700.0 || far < 300.0 {
                            continue;
                        }
                        let mut head = follow(obs, axis, line, at, sg, -sg, 500.0);
                        head.reverse();
                        if head.len() < 6 {
                            continue;
                        }
                        // straight for the Compound, passing it on one side
                        let u = ((hq.0 - gate.0) / far, (hq.1 - gate.1) / far);
                        for side in [170.0f32, -170.0, 250.0, -250.0, 340.0, -340.0, 450.0, -450.0] {
                            let spot = |f: f32, s: f32| (hq.0 + u.0 * f - u.1 * s, hq.1 + u.1 * f + u.0 * s);
                            let mut pts = head.clone();
                            pts.push(spot(-240.0, side));
                            pts.push(spot(40.0, side));
                            let way = smooth_way(pts.clone());
                            if !way.iter().all(|p| open_land(obs, p.0, p.1)) {
                                continue;
                            }
                            let run = ((way.len() as f32 - 1.0) * LEG).floor();
                            if run < need {
                                continue;
                            }
                            // on round in a wide loop and back to the road, if the land is open there too
                            let w = side.signum();
                            pts.extend([spot(170.0, side), spot(230.0, side + w * 160.0), spot(60.0, side + w * 260.0), spot(-300.0, side + w * 260.0), spot(-far + 60.0, side + w * 200.0)]);
                            let round = smooth_way(pts);
                            let free = round.iter().position(|p| !open_land(obs, p.0, p.1)).unwrap_or(round.len()).max(1);
                            let (way, exit) = if (free as f32 - 1.0) * LEG > run + 500.0 {
                                let l = (free as f32 - 1.0) * LEG - run;
                                (round[..free].to_vec(), l)
                            } else {
                                (way, 0.0)
                            };
                            let score = -run - side.abs() * 2.0 + exit.min(500.0);
                            if best.as_ref().is_none_or(|b| score > b.score) {
                                best = Some(WayIn { way, run, exit, score });
                            }
                        }
                    }
                }
            }
        }
        best
    }
    /// What he asks for: (a short break, a long one).
    pub fn shake_costs(&self) -> (f32, f32) {
        let base = (self.bribe_cost() * 1.5).max(self.income(0) * 30.0);
        ((base / 50.0).round() * 50.0, (base * 1.7 / 50.0).round() * 50.0)
    }
    fn shake_talk(&self) -> Decision {
        let (a, b) = self.shake_costs();
        let cash = self.cash[0].max(0.0).floor();
        let one = |effs: Vec<Eff>, text: &str| vec![Outcome { p: 1.0, effs, text: text.to_string() }];
        let paid = "\"Smart. We were never here.\"";
        let mut opts = vec![];
        if cash < a && cash >= 200.0 {
            opts.push(DOpt { label: format!("Give him all you have, ${}: no heat for 90 seconds", cash as i64), outs: one(vec![Eff::PayOff(cash, 90.0)], paid) });
        } else {
            opts.push(DOpt { label: format!("Pay ${}: no heat for 3 minutes", a as i64), outs: one(vec![Eff::PayOff(a, 180.0)], paid) });
            opts.push(DOpt { label: format!("Pay ${}: no heat for 6 minutes", b as i64), outs: one(vec![Eff::PayOff(b, 360.0)], paid) });
        }
        opts.push(DOpt { label: "\"Get off my street.\" (they attack)".into(), outs: one(vec![Eff::Fight], "\"Wrong answer. Take them.\"") });
        let body = SHAKE_LINES[self.pol_raids as usize % SHAKE_LINES.len()].to_string();
        Decision { title: "THE POLICE CAPTAIN".into(), body, opts, result: None, tag: 10 + POL as u8 }
    }
    /// The captain takes your money: no heat, no new heat and no raids for `secs`.
    pub(super) fn pay_off(&mut self, cost: f32, secs: f32) {
        self.cash[0] -= cost.min(self.cash[0].max(0.0));
        self.heat = 0.0;
        self.bribe_t = self.bribe_t.max(secs);
        self.mods.push(Modf { k: ModK::Heat, mult: 0.0, t: secs, why: "the police are looking for you again".into() });
        if let Some(cv) = self.convoy.as_mut() {
            (cv.phase, cv.t) = (3, 0.0);
        }
    }
    /// You refused: everyone he brought becomes a real attacker where they stand.
    pub(super) fn shake_fight(&mut self) {
        let Some(cv) = self.convoy.as_mut() else { return };
        (cv.phase, cv.t) = (4, 0.0);
        let (hq, crew) = (cv.hq, std::mem::take(&mut cv.crew));
        for o in &crew {
            let id = self.add_u(o.ut, POL, o.to.0, o.to.1);
            if let Some(u) = self.get_mut(id) {
                u.role = Role::Raid;
                u.order = Order::AMove(hq.0 + gen_range(-90.0, 90.0), hq.1 + gen_range(-90.0, 90.0));
            }
        }
        self.pol_raids += 1;
        self.pol_t = self.pol_t.max(140.0);
        self.toast(&format!("The captain wasn't asking. {} officers attack!", crew.len()), true);
        self.sfx(Sfx::Alarm);
    }
    pub(super) fn step_convoy(&mut self, dt: f32) {
        let Some(mut cv) = self.convoy.take() else {
            if self.v9.demo || self.t < 180.0 || self.heat < HOT || self.bribe_t > 0.0 || self.decision.is_some() || !self.alive[0] || self.police_raiding() > 0 {
                return;
            }
            self.shake_t -= dt;
            if self.shake_t <= 0.0 {
                self.shake_t = if self.start_convoy() { gen_range(240.0, 420.0) } else { 20.0 };
            }
            return;
        };
        cv.t += dt;
        // paid off some other way, or the station fell: they turn around
        if cv.phase < 3 && self.decision.is_none() && (self.bribe_t > 0.0 || self.precinct().is_none()) {
            (cv.phase, cv.t) = (3, 0.0);
        }
        match cv.phase {
            0 => {
                let left = cv.run - cv.s;
                cv.v = (cv.v + 90.0 * dt).min(170.0).min((2.0 * 110.0 * left.max(0.0)).sqrt() + 6.0);
                cv.s = (cv.s + cv.v * dt).min(cv.run);
                if cv.s >= cv.run {
                    (cv.phase, cv.t, cv.v) = (1, 0.0, 0.0);
                }
            }
            1 => {
                cv.out = (cv.out + dt / 1.4).min(1.0);
                if cv.out >= 1.0 && cv.t > 1.8 && self.decision.is_none() {
                    cv.phase = 2;
                    self.decision = Some(self.shake_talk());
                    self.sfx(Sfx::Alarm);
                }
            }
            // the card was closed without an answer
            2 => {
                if self.decision.is_none() {
                    (cv.phase, cv.t) = (3, 0.0);
                }
            }
            3 => {
                if cv.out > 0.0 && !cv.crew.is_empty() {
                    cv.out = (cv.out - dt / 1.4).max(0.0);
                } else {
                    // drive on if the street ahead is open, or else back out the way they came
                    cv.v = (cv.v + 90.0 * dt).min(170.0);
                    cv.s += cv.v * dt * if cv.exit > 450.0 { 1.0 } else { -1.0 };
                    if (0..cv.cars).all(|i| cv.car(i).2 <= 0.0) {
                        return;
                    }
                }
            }
            _ => {
                if cv.t > 60.0 || (cv.t > 6.0 && self.police_raiding() == 0) {
                    (cv.phase, cv.t) = (3, 0.0);
                }
            }
        }
        self.convoy = Some(cv);
    }
}

/// What the captain says when he gets out. Each one is recorded word for word.
pub const SHAKE_LINES: [&str; 3] = [
    "Evening. You have a problem with the police. I can make it go away. Pay me, and my men go blind for a while.",
    "Nice street. Shame about all the sirens. Pay up, and nobody saw a thing.",
    "My men are tired. My men are bored. Give me a reason to send them home.",
];

/// Can the captain get to a Compound at this spot? Checks the whole way: on a road, or over firm open land.
fn way_check(g: &mut Game, x: f32, y: f32) -> Result<bool, String> {
    let Some(e) = g.ents.iter_mut().find(|e| e.f == 0 && e.is(BT::Hq)) else { return Err("no Compound".into()) };
    let keep = (e.x, e.y);
    (e.x, e.y) = (x, y);
    g.convoy = None;
    g.heat = 95.0;
    let ok = g.start_convoy();
    let mut res = Ok(false);
    if !ok {
        res = Err(format!("no way to a Compound at {x:.0},{y:.0}"));
    } else if let Some(cv) = &g.convoy {
        let off = cv.way.iter().any(|p| crate::areas::road_dist(p.0, p.1) > 24.0);
        res = Ok(off);
        if let Some(p) = cv.way.iter().find(|p| crate::areas::road_dist(p.0, p.1) > 24.0 && (crate::areas::water(p.0, p.1) > -8.0 || crate::areas::is_city((p.0 / ROAD) as i32, (p.1 / ROAD) as i32))) {
            res = Err(format!("the way to {x:.0},{y:.0} leaves the road in the city or over water at {:.0},{:.0}", p.0, p.1));
        }
        let far = cv.way.windows(2).map(|w| (w[0].0 - w[1].0).hypot(w[0].1 - w[1].1)).fold(0.0, f32::max);
        if far > LEG * 1.5 {
            res = Err(format!("the way to {x:.0},{y:.0} jumps {far:.0} units"));
        }
    }
    g.convoy = None;
    if let Some(e) = g.ents.iter_mut().find(|e| e.f == 0 && e.is(BT::Hq)) {
        (e.x, e.y) = keep;
    }
    res
}

/// LL_SHAKE self-test: every way the shakedown can go. Returns what went wrong.
pub fn shake_check() -> Vec<String> {
    let mut bad = vec![];
    // a Compound can stand on any land you own: try the start plot and spots all over the map
    let mut g = Game::new(Diff::Normal);
    let (mut roads, mut fields, mut none) = (0, 0, vec![]);
    for i in 0..256 {
        let (bx, by) = (i % 16 * 2, i / 16 * 2);
        let (x, y) = if i == 0 { HOMES[0] } else { (bx as f32 * ROAD + 200.0, by as f32 * ROAD + 200.0) };
        if !crate::areas::buildable(x, y, 90.0) || g.ents.iter().any(|e| e.f != 0 && e.is_b() && (e.x - x).hypot(e.y - y) < 500.0) {
            continue;
        }
        match way_check(&mut g, x, y) {
            Ok(false) => roads += 1,
            Ok(true) => fields += 1,
            Err(e) if e.starts_with("no way") && i > 0 => none.push(format!("{bx},{by}")),
            Err(e) => bad.push(e),
        }
    }
    println!("convoy ways: {roads} by road, {fields} over open land, none to {} spots ({})", none.len(), none.join(" "));
    for (heat, pick) in [(35.0f32, 0usize), (50.0, 1), (95.0, 2), (95.0, 0)] {
        let mut g = Game::new(Diff::Normal);
        g.t = 100.0;
        g.heat = heat;
        g.cash[0] = 50_000.0;
        if !g.start_convoy() {
            bad.push(format!("heat {heat}: no street found"));
            continue;
        }
        let (cars, crew) = g.convoy.as_ref().map(|c| (c.cars, c.crew.len())).unwrap();
        let mut secs = 0.0;
        while g.decision.as_ref().map_or(true, |d| d.tag != 10 + POL as u8) && secs < 60.0 {
            g.event_t = 99.0;
            g.step(1.0 / 30.0);
            secs += 1.0 / 30.0;
        }
        let Some(d) = g.decision.clone() else {
            bad.push(format!("heat {heat}: the captain never spoke"));
            continue;
        };
        let (a, b) = g.shake_costs();
        // too poor for the long break: the card must stay open and take nothing
        if pick == 1 {
            g.cash[0] = (a + b) / 2.0;
            let had = g.cash[0];
            g.decide(1);
            if g.cash[0] != had || g.decision.as_ref().map_or(true, |d| d.result.is_some()) {
                bad.push("could pay without the money".into());
            }
            g.cash[0] = 50_000.0;
        }
        let (had, cops) = (g.cash[0], g.police_raiding());
        g.decide(pick);
        g.decision = None;
        let paid = had - g.cash[0];
        let now = g.police_raiding() - cops;
        println!("shakedown at heat {heat}: {cars} cars, {crew} officers, spoke after {secs:.0}s, \"{}\", paid ${paid}, attackers {now}, no raids for {:.0}s", d.opts[pick].label, g.bribe_t);
        let mut top = 0.0f32;
        for _ in 0..30 * 90 {
            g.event_t = 99.0;
            g.decision = None;
            g.add_heat(0.05);
            g.step(1.0 / 30.0);
            top = top.max(g.heat);
        }
        if pick < 2 {
            if (paid - if pick == 0 { a } else { b }).abs() > 1.0 { bad.push(format!("heat {heat}: paid ${paid}")); }
            if top > 0.0 { bad.push(format!("heat {heat}: heat came back to {top} after paying")); }
            if now != 0 { bad.push(format!("heat {heat}: attacked after being paid")); }
        } else if now != crew || paid != 0.0 {
            bad.push(format!("heat {heat}: refusing brought {now} of {crew} officers and cost ${paid}"));
        }
        if g.convoy.is_some() {
            bad.push(format!("heat {heat}: the cars never left"));
        }
    }
    bad
}

// ---------- saving (see save.rs) ----------
save_struct!(Officer { ut, from, to });
save_struct!(Convoy { phase, t, dir, stop, cars, vans, crew, out, hq, way, s, v, run, exit });
