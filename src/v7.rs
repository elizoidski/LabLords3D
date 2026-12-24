//! v7: land, money milestones, events and negotiations, gang trade contracts, selling outposts and
//! sabotage, crew upgrades and specialists, luxury purchases, rival growth by area wealth.
use super::*;

/// A timed modifier from an event or a contract.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ModK {
    /// all your income
    Income,
    /// what street and overseas deals pay
    DealPay,
    /// how much product buyers want per deal
    DealQty,
    /// price of new buildings and upgrades
    Build,
    /// how fast heat builds
    Heat,
}
#[derive(Clone, Debug)]
pub struct Modf {
    pub k: ModK,
    pub mult: f32,
    pub t: f32,
    pub why: String,
}

/// One possible result of a choice. Hidden from the player until they pick.
#[derive(Clone, Debug)]
pub enum Eff {
    Cash(f32),
    Dirty(f32),
    Mod(ModK, f32, f32),
    Heat(f32),
    Att(usize, f32),
    Xp(f32),
    /// lose this share of your crew
    Crew(f32),
    /// this gang raids you soon
    Raid(usize),
    /// lose this share of your drug stock
    Stock(f32),
    /// haggling: take the deal on the board at this pay multiplier, or (0) the buyer walks
    Deal(usize, f32),
    /// every rival's opinion of you changes
    AllAtt(f32),
    /// the police captain takes this much and leaves you alone for this many seconds
    PayOff(f32, f32),
    /// the police captain's officers attack
    Fight,
    /// talking to someone: carry out this choice (see folk.rs)
    Folk(u16, u8),
    /// this person trusts you more or less
    Trust(u16, f32),
}
#[derive(Clone, Debug)]
pub struct Outcome {
    pub p: f32,
    pub effs: Vec<Eff>,
    pub text: String,
}
#[derive(Clone, Debug)]
pub struct DOpt {
    pub label: String,
    pub outs: Vec<Outcome>,
}
/// A choice that pauses the game.
#[derive(Clone, Debug)]
pub struct Decision {
    pub title: String,
    pub body: String,
    pub opts: Vec<DOpt>,
    /// filled in after the choice: what happened
    pub result: Option<(String, bool)>,
    pub tag: u8,
}

/// A trade contract with another gang.
#[derive(Clone, Debug)]
pub struct Contract {
    pub f: usize,
    /// 0 supply run, 1 joint venture, 2 turf lease, 3 product buyout
    pub kind: u8,
    pub prod: usize,
    pub qty: f32,
    pub amt: f32,
    /// minutes left (supply, lease) or seconds to payout (venture)
    pub left: f32,
    pub tick: f32,
    pub life: f32,
}
pub const CONTRACT_NAMES: [&str; 4] = ["Supply run", "Joint venture", "Turf lease", "Product buyout"];

/// A sabotage plan run out of one of your selling outposts.
#[derive(Clone, Debug)]
pub struct Sabo {
    pub outpost: u32,
    pub foe: usize,
    /// 0 burn their labs, 1 poison their supply, 2 crack their safe, 3 turn their crew
    pub kind: u8,
    /// 0 recruit inside man, 1 smuggle in gear, 2 station the team, 3 ready to execute
    pub stage: u8,
    pub t: f32,
    pub units: Vec<u32>,
}
pub const SABO_NAMES: [&str; 4] = ["Burn their labs", "Poison their supply", "Crack their safe", "Turn their crew"];
pub const SABO_STAGES: [&str; 4] = ["Recruit an inside man", "Smuggle in gear", "Station the team at the outpost", "Ready: give the word"];
pub const SABO_TIME: [f32; 3] = [90.0, 120.0, 120.0];

pub fn bidx(x: f32, y: f32) -> Option<(usize, usize)> {
    if x < 0.0 || y < 0.0 || x >= WW || y >= WH {
        return None;
    }
    Some(((x / ROAD) as usize, (y / ROAD) as usize))
}

impl Game {
    // ---------- setup ----------
    pub(super) fn init_v7(&mut self) {
        self.land = vec![-1; LN * LN];
        let (hx, hy) = HOMES[0];
        for (dx, dy) in (0..16).map(|i| ((i % 4) as f32 * ROAD - 600.0, (i / 4) as f32 * ROAD - 600.0)) {
            if let Some((bx, by)) = bidx(hx + dx, hy + dy) {
                self.land[by * LN + bx] = 0;
            }
        }
        for f in 1..NG {
            let (hx, hy) = HOMES[f];
            let mut s = 0.0;
            let mut n: f32 = 0.0;
            for dy in -2i32..=2 {
                for dx in -2i32..=2 {
                    if let Some((bx, by)) = bidx(hx + dx as f32 * ROAD, hy + dy as f32 * ROAD) {
                        s += richness(bx, by);
                        n += 1.0;
                    }
                }
            }
            self.area_rich[f] = s / n.max(1.0);
        }
        self.area_rich[0] = 1.0;
        self.event_t = 170.0;
        self.contract_t = 20.0;
        self.pact_t = 120.0;
    }

    // ---------- money ----------
    pub fn earn(&mut self, v: f32) {
        self.cash[0] += v;
        if v > 0.0 {
            // inside a step this is redone from the cash delta
            self.earned += v;
        }
    }
    pub fn mod_mult(&self, k: ModK) -> f32 {
        self.mods.iter().filter(|m| m.k == k).map(|m| m.mult).product()
    }
    fn add_mod(&mut self, k: ModK, mult: f32, t: f32, why: &str) {
        self.mods.push(Modf { k, mult, t, why: why.to_string() });
    }
    /// What a new building costs you: labs get pricier the more you run, and events can move prices.
    pub fn build_cost(&self, k: BT, f: usize) -> f32 {
        let base = k.d().cost as f32;
        if f != 0 {
            return base;
        }
        let n = if k.is_lab() { self.ents.iter().filter(|e| e.f == 0 && e.bt().map(|b| b.is_lab()).unwrap_or(false)).count() } else { self.ents.iter().filter(|e| e.f == 0 && e.kind == Kind::B(k)).count() };
        let step = if k.is_lab() { 0.06 } else if matches!(k, BT::Wall | BT::Spikes) { 0.0 } else { 0.1 };
        (base * (1.0 + step * n as f32) * self.mod_mult(ModK::Build)).round()
    }
    /// Income multiplier for the player from luxury, events and contracts.
    pub fn v7_inc_mult(&self) -> f32 {
        let l = &self.lux;
        let mut m = self.mod_mult(ModK::Income);
        if l[0] {
            m *= 1.05;
        }
        if l[8] {
            m *= 2.0;
        }
        if l[9] {
            m *= 1.5;
        }
        m
    }
    pub fn couriers(&self) -> usize {
        self.ents.iter().filter(|e| e.f == 0 && e.ut() == Some(UT::Courier)).count().min(10)
    }
    /// Extra pay on deals from couriers and events.
    pub fn deal_mult(&self) -> f32 {
        (1.0 + 0.04 * self.couriers() as f32) * self.mod_mult(ModK::DealPay) * self.wx.deal_mult()
    }

    // ---------- land ----------
    pub fn land_owner(&self, bx: usize, by: usize) -> i8 {
        self.land[by * LN + bx]
    }
    /// Country land is cheap, the suburbs cost a bit, downtown costs a fortune. Each block you buy makes the next dearer.
    pub fn land_price(&self, bx: usize, by: usize) -> f32 {
        use crate::areas::{self, AK};
        let (x, y) = (bx as i32, by as i32);
        let base = match areas::area(x, y).kind {
            AK::Core => 7500.0,
            AK::Neon | AK::Villas => 5200.0,
            AK::Lantern | AK::Docks | AK::Old => 4200.0,
            AK::Campus | AK::Iron => 3600.0,
            AK::Suburb | AK::Brick => 2700.0,
            _ if areas::hamlet(x, y).is_some() => 1900.0,
            _ => 1300.0,
        };
        let n = self.land_bought as f32;
        // the same spread as lab income there, but gentler
        let rich = 0.55 + 0.45 * richness(bx, by);
        (base * (1.0 + 0.4 * n + 0.004 * n * n) * rich * self.rm().land / 50.0).round() * 50.0
    }
    /// Which rival claims this block (their buildings or the ground around their Compound).
    pub(crate) fn land_claim(&self, bx: usize, by: usize) -> Option<usize> {
        let (x0, y0) = (bx as f32 * ROAD, by as f32 * ROAD);
        let (cx, cy) = (x0 + ROAD / 2.0, y0 + ROAD / 2.0);
        for e in &self.ents {
            if e.f != 0 && e.f < NG && e.is_b() && e.x >= x0 && e.x < x0 + ROAD && e.y >= y0 && e.y < y0 + ROAD && !matches!(e.bt(), Some(BT::Front(_))) {
                return Some(e.f);
            }
        }
        for f in 1..NG {
            if self.alive[f] {
                if let Some(h) = self.ents.iter().find(|e| e.f == f && e.is(BT::Hq)) {
                    let r = BT::Hq.d().ter + 120.0 * (h.lvl.min(5) as f32 - 1.0);
                    if (h.x - cx).hypot(h.y - cy) < r {
                        return Some(f);
                    }
                }
            }
        }
        if (PRECINCT.0 - cx).hypot(PRECINCT.1 - cy) < 400.0 {
            return Some(POL);
        }
        None
    }
    pub fn can_buy_land(&self, bx: usize, by: usize) -> Result<f32, String> {
        if bx >= LN || by >= LN {
            return Err("Off the map".into());
        }
        if self.land_owner(bx, by) == 0 {
            return Err("Already yours".into());
        }
        let adj = [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)].iter().any(|&(dx, dy)| {
            let (x, y) = (bx as i32 + dx, by as i32 + dy);
            x >= 0 && y >= 0 && (x as usize) < LN && (y as usize) < LN && self.land_owner(x as usize, y as usize) == 0
        });
        if !adj {
            return Err("Must touch land you own".into());
        }
        if crate::areas::usable(bx as i32, by as i32) < 0.3 {
            return Err("Too wet or too steep to build on".into());
        }
        if let Some(f) = self.land_claim(bx, by) {
            return Err(format!("Claimed by {}", fname(f)));
        }
        let p = self.land_price(bx, by);
        if self.cash[0] < p {
            return Err(format!("Costs ${}", p as i64));
        }
        Ok(p)
    }
    pub fn buy_land(&mut self, bx: usize, by: usize) -> bool {
        match self.can_buy_land(bx, by) {
            Ok(p) => {
                self.cash[0] -= p;
                self.land[by * LN + bx] = 0;
                self.land_bought += 1;
                let (cx, cy) = (bx as f32 * ROAD + ROAD / 2.0, by as f32 * ROAD + ROAD / 2.0);
                self.fx.push(Fx::new(FxK::Ring, cx, cy, 1.0, 0.0, c(0x8dff5a)));
                let word = land_word(richness(bx, by));
                let place = match crate::areas::hamlet(bx as i32, by as i32) {
                    Some(h) => format!("{} in {}", crate::areas::HAMLETS[h].1, crate::areas::area(bx as i32, by as i32).name),
                    None => format!("some {} land in {}", word, crate::areas::area(bx as i32, by as i32).name),
                };
                self.toast(&format!("Bought {} for ${}.", place, p as i64), false);
                if let Some(s) = self.block_note(bx as i32, by as i32) {
                    self.toast(&s, false);
                }
                self.sfx(Sfx::Cash);
                self.add_xp(25.0);
                true
            }
            Err(e) => {
                self.toast(&e, true);
                self.sfx(Sfx::Err);
                false
            }
        }
    }
    /// Your buildings must sit on blocks you own.
    pub fn land_ok(&self, k: BT, x: f32, y: f32) -> bool {
        let h = k.d().s / 2.0 - 4.0;
        [(-h, -h), (h, -h), (-h, h), (h, h), (0.0, 0.0)].iter().all(|&(dx, dy)| bidx(x + dx, y + dy).map(|(bx, by)| self.land_owner(bx, by) == 0).unwrap_or(false))
    }
    fn sync_land(&mut self) {
        // blocks under your buildings (taken compounds) and your turf count as yours
        let mut own = vec![];
        for e in self.ents.iter().filter(|e| e.f == 0 && e.is_b() && !matches!(e.bt(), Some(BT::Front(_)) | Some(BT::Market) | Some(BT::Lux(_)))) {
            if let Some(b) = bidx(e.x, e.y) {
                own.push(b);
            }
        }
        for t in self.turf.iter().filter(|t| t.o == 0) {
            if let Some(b) = bidx(t.x, t.y) {
                own.push(b);
            }
        }
        for (bx, by) in own {
            self.land[by * LN + bx] = 0;
        }
    }
    pub fn land_count(&self) -> usize {
        self.land.iter().filter(|&&o| o == 0).count()
    }

    // ---------- the v7 tick ----------
    pub(super) fn step_v7(&mut self, dt: f32) {
        for m in self.mods.iter_mut() {
            m.t -= dt;
        }
        let ended: Vec<String> = self.mods.iter().filter(|m| m.t <= 0.0).map(|m| m.why.clone()).collect();
        self.mods.retain(|m| m.t > 0.0);
        for w in ended {
            self.news(&format!("Over: {}", w));
        }
        self.shake = (self.shake - dt * 2.0).max(0.0);
        for n in self.newsfeed.iter_mut() {
            n.1 += dt;
        }
        self.newsfeed.retain(|n| n.1 < 40.0);
        self.land_t -= dt;
        if self.land_t <= 0.0 {
            self.land_t = 3.0;
            self.sync_land();
        }
        // luxury income and interest
        if self.lux[3] {
            let w = (4000.0 * dt).min(self.dirty);
            self.dirty -= w;
            self.earn(w + 1500.0 * dt);
        }
        if self.lux[6] {
            let i = (self.cash[0] * 0.004 / 60.0 * dt).min(50000.0 * dt).max(0.0);
            self.earn(i);
        }
        self.step_outposts(dt);
        self.step_sabos(dt);
        self.step_contracts(dt);
        self.step_pacts(dt);
        self.step_engineers(dt);
        // events: a decision every few minutes
        if self.t > 150.0 && self.decision.is_none() {
            self.event_t -= dt;
            if self.event_t <= 0.0 {
                self.event_t = gen_range(150.0, 260.0);
                self.decision = Some(self.gen_event());
                self.events_seen += 1;
                self.sfx(Sfx::Alarm);
            }
        }
    }
    pub fn news(&mut self, s: &str) {
        self.newsfeed.push((s.to_string(), 0.0));
        if self.newsfeed.len() > 6 {
            self.newsfeed.remove(0);
        }
    }

    // ---------- events and negotiations ----------
    /// About a minute of your income: events scale with how rich you are.
    pub fn scale(&self) -> f32 {
        (self.income(0) * 60.0).max(1500.0)
    }
    fn rival(&self) -> usize {
        let v: Vec<usize> = (1..NG).filter(|&f| self.alive[f]).collect();
        if v.is_empty() { 1 } else { v[gen_range(0, v.len())] }
    }
    pub fn gen_event(&self) -> Decision {
        let s = self.scale();
        let r = self.rival();
        let o = |p: f32, effs: Vec<Eff>, text: &str| Outcome { p, effs, text: text.to_string() };
        let opt = |label: &str, outs: Vec<Outcome>| DOpt { label: label.to_string(), outs };
        let k = gen_range(0, 14);
        let (title, body, opts) = match k {
            0 => ("A REPORTER IS DIGGING", "A local reporter is asking questions about your labs. Your lawyer says she's close to a front-page story.".to_string(), vec![
                opt("Pay her off", vec![o(0.6, vec![Eff::Cash(-s * 0.8)], "She took the money and dropped the story."), o(0.4, vec![Eff::Cash(-s * 0.8), Eff::Heat(25.0)], "She took the money AND ran the story. Heat is up.")]),
                opt("Feed her a story about a rival", vec![o(0.5, vec![Eff::Att(r, -30.0), Eff::Heat(-15.0)], &format!("The paper went after {} instead.", fname(r))), o(0.5, vec![Eff::Heat(20.0), Eff::Mod(ModK::Income, 0.8, 120.0)], "She saw through it. Customers are spooked: income -20% for 2 min.")]),
                opt("Ignore her", vec![o(0.5, vec![], "The story never ran."), o(0.5, vec![Eff::Heat(30.0)], "Front page. The police are paying attention.")]),
            ]),
            1 => ("BULK SUPPLIES, CHEAP", "A trucker offers a whole trailer of raw supplies at half price. Could be a steal. Could be a setup.".to_string(), vec![
                opt("Buy the trailer", vec![o(0.65, vec![Eff::Cash(-s * 1.5), Eff::Mod(ModK::Income, 1.5, 240.0)], "Clean load. Your labs run hot: income +50% for 4 min."), o(0.35, vec![Eff::Cash(-s * 1.5), Eff::Heat(20.0)], "It was a sting. You lost the money and the police know.")]),
                opt("Buy half", vec![o(0.8, vec![Eff::Cash(-s * 0.7), Eff::Mod(ModK::Income, 1.2, 240.0)], "Decent stuff: income +20% for 4 min."), o(0.2, vec![Eff::Cash(-s * 0.7)], "Junk. Money gone.")]),
                opt("Pass", vec![o(1.0, vec![], "You let it roll by.")]),
            ]),
            2 => ("TRUCE OFFER", format!("{} offers a truce if you pay tribute. They say they're tired of fighting.", fname(r)), vec![
                opt("Pay the tribute", vec![o(0.7, vec![Eff::Cash(-s), Eff::Att(r, 45.0)], "They kept their word and like you a lot more."), o(0.3, vec![Eff::Cash(-s), Eff::Raid(r)], "They took the money and raided you anyway.")]),
                opt("Counter: you pay half", vec![o(0.5, vec![Eff::Cash(-s * 0.5), Eff::Att(r, 25.0)], "They grumbled but agreed."), o(0.5, vec![Eff::Att(r, -20.0)], "Insulted, they walked out.")]),
                opt("Tell them to get lost", vec![o(0.5, vec![Eff::Att(r, -25.0)], "They're angry."), o(0.5, vec![Eff::Raid(r), Eff::Att(r, -30.0)], "They're coming for you. Raid incoming!")]),
            ]),
            3 => ("DOCK STRIKE", "The dock workers walk out. Nothing moves through the port this week unless someone greases the union.".to_string(), vec![
                opt("Pay the union boss", vec![o(0.75, vec![Eff::Cash(-s * 0.6), Eff::Mod(ModK::DealPay, 1.25, 180.0)], "Your loads move while everyone else waits: deals pay +25% for 3 min."), o(0.25, vec![Eff::Cash(-s * 0.6)], "He pocketed it and the strike went on.")]),
                opt("Wait it out", vec![o(1.0, vec![Eff::Mod(ModK::DealPay, 0.8, 180.0)], "Deals pay 20% less for 3 min while the docks are shut.")]),
            ]),
            4 => ("CELEBRITY PARTY", "A famous DJ's manager wants product for a huge private party. Big money, big attention.".to_string(), vec![
                opt("Supply the party", vec![o(0.6, vec![Eff::Cash(s * 2.0), Eff::Heat(10.0), Eff::Stock(0.15)], "Legendary night. They paid big."), o(0.4, vec![Eff::Stock(0.15), Eff::Heat(35.0)], "Someone overdid it and the cops showed up. No pay, lots of heat.")]),
                opt("Send a small package", vec![o(0.85, vec![Eff::Cash(s * 0.6), Eff::Stock(0.05)], "Quiet money."), o(0.15, vec![Eff::Heat(10.0)], "They stiffed you.")]),
                opt("Too risky", vec![o(1.0, vec![], "You stay out of the papers.")]),
            ]),
            5 => ("A COP WANTS TO FLIP", "A narcotics detective offers to work for you. He wants a monthly envelope.".to_string(), vec![
                opt("Put him on the payroll", vec![o(0.7, vec![Eff::Cash(-s * 0.8), Eff::Mod(ModK::Heat, 0.3, 360.0), Eff::Heat(-30.0)], "Your guy inside: heat builds 70% slower for 6 min."), o(0.3, vec![Eff::Cash(-s * 0.8), Eff::Heat(40.0)], "He was wired. Internal Affairs is on you.")]),
                opt("Turn him down", vec![o(1.0, vec![], "He walked away.")]),
            ]),
            6 => ("STORM OVER THE CITY", "A big storm is rolling in. Your crews can push through it or shut the labs down.".to_string(), vec![
                opt("Keep cooking", vec![o(0.55, vec![Eff::Mod(ModK::Income, 1.3, 150.0)], "Everyone else shut down, you didn't: income +30% for 2.5 min."), o(0.45, vec![Eff::Mod(ModK::Income, 0.6, 150.0), Eff::Crew(0.1)], "Flooding and a fire. Income -40% for 2.5 min and you lost some crew.")]),
                opt("Shut down safely", vec![o(1.0, vec![Eff::Mod(ModK::Income, 0.85, 120.0)], "A slow couple of minutes: income -15%.")]),
            ]),
            7 => ("A SHADY INVESTOR", "A man in a very nice suit wants to put money into your business. He won't say where it comes from.".to_string(), vec![
                opt("Take his money", vec![o(0.6, vec![Eff::Cash(s * 3.0)], "No strings. Yet."), o(0.4, vec![Eff::Cash(s * 3.0), Eff::Mod(ModK::Income, 0.7, 300.0)], "He wants a 30% cut of everything for 5 minutes.")]),
                opt("Make him buy in as a partner", vec![o(0.5, vec![Eff::Cash(s * 1.5), Eff::Mod(ModK::Income, 1.15, 300.0)], "Good partner: connections boost income +15% for 5 min."), o(0.5, vec![Eff::Cash(s * 1.5), Eff::Heat(20.0)], "His money was being watched.")]),
                opt("Show him the door", vec![o(1.0, vec![], "He smiled and left.")]),
            ]),
            8 => ("YOUR HEAD COOK WANTS A RAISE", "Your best cook says another gang offered him double.".to_string(), vec![
                opt("Pay him double", vec![o(0.9, vec![Eff::Cash(-s * 0.7), Eff::Mod(ModK::Income, 1.1, 400.0)], "Happy cook, better product: income +10% for 6+ min."), o(0.1, vec![Eff::Cash(-s * 0.7), Eff::Att(r, 10.0)], "He took your money and left anyway.")]),
                opt("Call his bluff", vec![o(0.5, vec![], "He stayed."), o(0.5, vec![Eff::Mod(ModK::Income, 0.75, 240.0), Eff::Att(r, -10.0)], &format!("He went to {}. Income -25% for 4 min.", fname(r)))]),
            ]),
            9 => ("UNDERCOVER IN YOUR CREW?", "Word is one of your new recruits is a cop.".to_string(), vec![
                opt("Purge the new guys", vec![o(0.7, vec![Eff::Crew(0.15), Eff::Heat(-25.0)], "You found him. You also lost some good people."), o(0.3, vec![Eff::Crew(0.15)], "Nobody was a cop. You just lost crew.")]),
                opt("Feed him fake info", vec![o(0.5, vec![Eff::Heat(-35.0), Eff::Xp(200.0)], "The police raided an empty warehouse. Big laugh."), o(0.5, vec![Eff::Heat(30.0)], "He figured it out and reported everything.")]),
                opt("Do nothing", vec![o(0.4, vec![], "Just a rumor."), o(0.6, vec![Eff::Heat(25.0)], "It was true.")]),
            ]),
            10 => ("CRYPTO CRASH", "Half your buyers paid in crypto and the market just dropped through the floor.".to_string(), vec![
                opt("Cash out now", vec![o(1.0, vec![Eff::Cash(-s * 0.5)], "You took the loss.")]),
                opt("Hold", vec![o(0.5, vec![Eff::Cash(s * 1.5)], "It bounced back higher. Nice."), o(0.5, vec![Eff::Cash(-s * 1.2)], "It kept falling.")]),
            ]),
            11 => ("ELECTION SEASON", "The mayor's race is close. Both candidates' people have reached out.".to_string(), vec![
                opt("Fund the tough-on-crime guy", vec![o(0.5, vec![Eff::Cash(-s), Eff::AllAtt(-10.0), Eff::Mod(ModK::Heat, 0.5, 400.0)], "He won and goes after your rivals first."), o(0.5, vec![Eff::Cash(-s), Eff::Heat(30.0)], "He won and remembered nothing.")]),
                opt("Fund the friendly one", vec![o(0.5, vec![Eff::Cash(-s), Eff::Mod(ModK::Build, 0.7, 400.0)], "She won: permits are cheap, building costs -30% for a while."), o(0.5, vec![Eff::Cash(-s)], "She lost. Money gone.")]),
                opt("Stay out of it", vec![o(1.0, vec![], "Politics isn't your business. Yet.")]),
            ]),
            12 => ("FESTIVAL WEEKEND", "A huge music festival is in town. Every dealer in the city wants in.".to_string(), vec![
                opt("Flood the festival", vec![o(0.6, vec![Eff::Mod(ModK::DealPay, 1.5, 180.0), Eff::Mod(ModK::DealQty, 1.3, 180.0)], "Deals pay +50% and buyers want more for 3 min."), o(0.4, vec![Eff::Heat(30.0), Eff::Crew(0.05)], "Undercover cops everywhere.")]),
                opt("Sell to the other dealers", vec![o(0.8, vec![Eff::Cash(s * 1.0), Eff::Stock(0.1)], "Wholesale money, no risk."), o(0.2, vec![Eff::Stock(0.1)], "They never paid.")]),
            ]),
            _ => ("GANG WAR BREWING", format!("{} and another gang are about to go to war. Both want your help.", fname(r)), vec![
                opt(&format!("Back {}", fname(r)), vec![o(0.6, vec![Eff::Att(r, 40.0), Eff::Cash(s * 0.8)], "Your side won and paid you."), o(0.4, vec![Eff::Att(r, 20.0), Eff::AllAtt(-15.0)], "Messy fight. Everyone else is mad at you.")]),
                opt("Sell guns to both sides", vec![o(0.6, vec![Eff::Cash(s * 2.0)], "Business is business."), o(0.4, vec![Eff::Cash(s * 0.5), Eff::AllAtt(-25.0)], "Both sides found out.")]),
                opt("Stay out", vec![o(1.0, vec![], "You watched from a distance.")]),
            ]),
        };
        Decision { title: title.to_string(), body, opts, result: None, tag: 0 }
    }
    /// Haggling over a street deal on the board.
    pub fn haggle(&mut self, i: usize) -> bool {
        if i >= self.offers.len() || self.decision.is_some() || self.active.len() >= self.deal_slots() {
            return false;
        }
        if self.stock[self.offers[i].lab] < self.offers[i].qty {
            self.toast("Not enough stock for that deal.", true);
            return false;
        }
        if self.offers[i].npc.is_some() {
            return self.folk_haggle(i);
        }
        let d = self.offers[i].clone();
        // v9: you negotiate face to face with the boss of one of the gangs
        let pool: Vec<usize> = (1..NG).filter(|&f| self.alive[f] && self.att[f] > -40.0).collect();
        let pool = if pool.is_empty() { (1..NG).filter(|&f| self.alive[f]).collect() } else { pool };
        let f = if let Some(f) = Game::boss_of(&d) { f } else if pool.is_empty() { 1 } else { pool[(i + d.qty as usize + self.deals_done as usize) % pool.len()] };
        let o = |p: f32, effs: Vec<Eff>, text: &str| Outcome { p, effs, text: text.to_string() };
        let pay = d.pay as i64;
        let opts = vec![
            DOpt { label: format!("\"Deal. ${} it is.\"", pay), outs: vec![o(1.0, vec![Eff::Deal(i, 1.0), Eff::Att(f, 3.0)], "\"Pleasure doing business. Don't be a stranger.\"")] },
            DOpt {
                label: "\"Make it 25% more and we shake.\"".into(),
                outs: vec![
                    o(0.65, vec![Eff::Deal(i, 1.25)], "\"...Fine. You got guts, I'll give you that. 25% more.\""),
                    o(0.35, vec![Eff::Deal(i, 0.0), Eff::Att(f, -4.0)], "\"Nah. I'll find somebody hungrier.\" They walked."),
                ],
            },
            DOpt {
                label: "\"60% more, or I walk.\"".into(),
                outs: vec![
                    o(0.3, vec![Eff::Deal(i, 1.6), Eff::Att(f, -3.0)], "\"You're crazy. ...Okay. 60%. But I'm telling everybody you robbed me.\""),
                    o(0.3, vec![Eff::Deal(i, 1.2)], "\"I'll go 20% more. Final. Take it or eat it.\" You took it."),
                    o(0.4, vec![Eff::Deal(i, 0.0), Eff::Xp(-20.0), Eff::Att(f, -10.0)], "\"Get out of my sight.\" Insulted, they walked and told their friends."),
                ],
            },
        ];
        let opens = [
            format!("So you're the one with the {}. I need {} units. ${} on the table. That's my number, don't get cute.", prod_name(d.lab), d.qty as i32, pay),
            format!("{} units of {}. ${}. I'd say that's generous, but I don't say things that aren't true.", d.qty as i32, prod_name(d.lab), pay),
            format!("Word is your {} is the real thing. {} units, ${}. Talk to me.", prod_name(d.lab), d.qty as i32, pay),
            format!("My people want {}. {} of 'em. I brought ${}. You bring the product and nobody gets hurt. Joking. Mostly.", prod_name(d.lab), d.qty as i32, pay),
        ];
        let body = opens[(i + self.deals_done as usize) % opens.len()].clone();
        self.decision = Some(Decision { title: format!("{} OF {}", BOSS_NAMES[f % BOSS_NAMES.len()].to_uppercase(), fname(f).to_uppercase()), body, opts, result: None, tag: 10 + f as u8 });
        true
    }
    /// Pick option `k` of the open decision: roll the hidden outcome and apply it.
    pub fn decide(&mut self, k: usize) {
        let Some(d) = self.decision.clone() else { return };
        if d.result.is_some() || k >= d.opts.len() {
            self.decision = None;
            return;
        }
        let outs = &d.opts[k].outs;
        if outs.iter().flat_map(|o| &o.effs).any(|e| matches!(e, Eff::PayOff(v, _) if *v > self.cash[0])) {
            self.toast("You don't have that much.", true);
            self.sfx(Sfx::Err);
            return;
        }
        let total: f32 = outs.iter().map(|o| o.p).sum();
        let mut roll = gen_range(0.0, total.max(0.0001));
        let mut pick = &outs[outs.len() - 1];
        for o in outs {
            if roll < o.p {
                pick = o;
                break;
            }
            roll -= o.p;
        }
        // two choices on a talk card need no answer page
        if let [Eff::Folk(id, act @ (crate::folk::BYE | crate::folk::HAGGLE))] = pick.effs[..] {
            self.decision = None;
            if act == crate::folk::HAGGLE {
                if let Some(i) = self.offer_of(id as usize) {
                    self.haggle(i);
                }
            }
            return;
        }
        let mut good = true;
        let mut lines = vec![pick.text.clone()];
        for e in pick.effs.clone() {
            match e {
                Eff::Cash(v) => {
                    if v >= 0.0 {
                        self.earn(v);
                        lines.push(format!("+${}", v as i64));
                    } else {
                        let lose = (-v).min(self.cash[0].max(0.0));
                        self.cash[0] -= lose;
                        lines.push(format!("-${}", lose as i64));
                    }
                }
                Eff::Dirty(v) => self.dirty += v,
                Eff::Mod(mk, m, t) => {
                    self.add_mod(mk, m, t, &d.title.to_lowercase());
                    if (mk == ModK::Heat || mk == ModK::Build) == (m > 1.0) {
                        good = false;
                    }
                }
                Eff::Heat(h) => {
                    if h > 0.0 {
                        self.add_heat(h);
                        good = false;
                        lines.push(format!("Heat +{}", h as i32));
                    } else {
                        self.heat = (self.heat + h).max(0.0);
                        lines.push(format!("Heat {}", h as i32));
                    }
                }
                Eff::Att(f, a) => {
                    self.att[f] = (self.att[f] + a).clamp(-100.0, 100.0);
                    if a < 0.0 {
                        good = false;
                    }
                }
                Eff::AllAtt(a) => {
                    for f in 1..NG {
                        self.att[f] = (self.att[f] + a).clamp(-100.0, 100.0);
                    }
                    if a < 0.0 {
                        good = false;
                    }
                }
                Eff::Xp(x) => {
                    if x > 0.0 {
                        self.add_xp(x);
                    }
                }
                Eff::Crew(p) => {
                    let ids: Vec<u32> = self.ents.iter().filter(|e| e.f == 0 && !e.is_b() && e.ut() != Some(UT::Chem)).map(|e| e.id).collect();
                    let n = (ids.len() as f32 * p).ceil() as usize;
                    for id in ids.iter().take(n) {
                        if let Some(u) = self.get_mut(*id) {
                            u.hp = 0.0;
                        }
                    }
                    if n > 0 {
                        lines.push(format!("Lost {} crew", n));
                        good = false;
                    }
                }
                Eff::Raid(f) => {
                    if self.alive[f] {
                        self.ally[0][f] = false;
                        self.ally[f][0] = false;
                        self.calm_until = self.t;
                        self.ai[f].nw = self.t;
                        good = false;
                    }
                }
                Eff::Stock(p) => {
                    for s in self.stock.iter_mut() {
                        *s *= 1.0 - p;
                    }
                }
                Eff::PayOff(v, secs) => {
                    self.pay_off(v, secs);
                    lines.push(format!("-${}. No heat and no raids for {}.", v as i64, if secs >= 120.0 { format!("{} minutes", (secs / 60.0) as i32) } else { format!("{} seconds", secs as i32) }));
                }
                Eff::Fight => {
                    self.shake_fight();
                    good = false;
                }
                Eff::Folk(id, act) => {
                    let (s, ok) = self.folk_act(id, act);
                    lines[0] = s;
                    good = ok;
                }
                Eff::Trust(id, v) => self.folk_trust(id as usize, v),
                Eff::Deal(i, m) => {
                    if m <= 0.0 {
                        if i < self.offers.len() {
                            self.offers.remove(i);
                        }
                        good = false;
                    } else if i < self.offers.len() {
                        self.offers[i].pay = (self.offers[i].pay * m).round();
                        self.accept_deal(i);
                    }
                }
            }
        }
        if pick.effs.iter().any(|e| matches!(e, Eff::Cash(v) if *v < 0.0)) && lines.len() <= 2 && pick.effs.len() == 1 {
            good = false;
        }
        self.decision = Some(Decision { result: Some((lines.join("  "), good)), ..d });
        self.sfx(if good { Sfx::Cash } else { Sfx::Err });
    }

    // ---------- trade contracts with gangs ----------
    pub fn gen_contract(&self) -> Option<Contract> {
        let fs: Vec<usize> = (1..NG).filter(|&f| self.alive[f] && (self.ally[0][f] || self.att[f] > -40.0)).collect();
        if fs.is_empty() {
            return None;
        }
        let f = fs[gen_range(0, fs.len())];
        let s = self.scale();
        let kind = gen_range(0, 4) as u8;
        let mut owned: Vec<usize> = (0..LABS.len()).filter(|&i| self.stock[i] > 1.0).collect();
        if owned.is_empty() {
            owned.push(0);
        }
        let prod = owned[gen_range(0, owned.len())];
        let ally = if self.ally[0][f] { 1.25 } else { 1.0 };
        let c = match kind {
            0 => {
                let qty = (self.stock_rate_total() * 60.0 * gen_range(0.25, 0.5)).max(10.0).round();
                Contract { f, kind, prod, qty, amt: (qty * prod_price(prod) * 4.0 * self.market[prod] * ally).round(), left: 5.0, tick: 60.0, life: 90.0 }
            }
            1 => Contract { f, kind, prod, qty: 0.0, amt: (s * gen_range(2.0, 4.0)).round(), left: 240.0, tick: 0.0, life: 90.0 },
            2 => Contract { f, kind, prod, qty: 0.0, amt: (s * 0.35 * ally).round(), left: 6.0, tick: 60.0, life: 90.0 },
            _ => Contract { f, kind, prod, qty: 0.0, amt: (s * gen_range(1.4, 2.2) * ally).round(), left: 300.0, tick: 0.0, life: 90.0 },
        };
        Some(c)
    }
    pub fn stock_rate_total(&self) -> f32 {
        let h = self.hero().map(|h| (h.x, h.y));
        self.ents.iter().filter(|e| e.f == 0).map(|e| self.stock_rate(e, h)).sum()
    }
    pub fn contract_desc(c: &Contract) -> String {
        match c.kind {
            0 => format!("Deliver {} {} a minute for {} min. They pay ${} a minute. Miss one and the deal's off.", c.qty as i32, prod_name(c.prod), c.left as i32, c.amt as i64),
            1 => format!("Put ${} into a joint venture. In 4 min it pays back 1.6x-2.5x, if they don't run off with it.", c.amt as i64),
            2 => format!("Lease them one of your turfs: ${} a minute for {} min (you need turf).", c.amt as i64, c.left as i32),
            _ => format!("They buy into your product line: ${} now, but your income is -40% for 5 min.", c.amt as i64),
        }
    }
    pub fn sign_contract(&mut self, i: usize) -> bool {
        if i >= self.contract_offers.len() || self.contracts.len() >= 3 {
            return false;
        }
        let c = self.contract_offers[i].clone();
        match c.kind {
            1 => {
                if self.cash[0] < c.amt {
                    self.toast("Not enough cash to invest.", true);
                    return false;
                }
                self.cash[0] -= c.amt;
            }
            2 => {
                if !self.turf.iter().any(|t| t.o == 0) {
                    self.toast("You need turf to lease out.", true);
                    return false;
                }
            }
            3 => {
                if self.mods.iter().any(|m| m.why.ends_with("buyout")) {
                    self.toast("You're already paying off one buyout.", true);
                    return false;
                }
                self.earn(c.amt);
                self.add_mod(ModK::Income, 0.6, 300.0, &format!("{} buyout", fname(c.f)));
            }
            _ => {}
        }
        self.contract_offers.remove(i);
        self.att[c.f] = (self.att[c.f] + 8.0).min(100.0);
        self.toast(&format!("Signed: {} with {}.", CONTRACT_NAMES[c.kind as usize], fname(c.f)), false);
        self.sfx(Sfx::Done);
        self.add_xp(40.0);
        if c.kind != 3 {
            self.contracts.push(c);
        }
        true
    }
    fn step_contracts(&mut self, dt: f32) {
        self.contract_t -= dt;
        for o in self.contract_offers.iter_mut() {
            o.life -= dt;
        }
        self.contract_offers.retain(|o| o.life > 0.0 && self.alive[o.f]);
        if self.contract_t <= 0.0 {
            self.contract_t = 35.0;
            if self.contract_offers.len() < 3 {
                if let Some(c) = self.gen_contract() {
                    self.contract_offers.push(c);
                }
            }
        }
        let mut keep = vec![];
        let cs = std::mem::take(&mut self.contracts);
        for mut c in cs {
            if !self.alive[c.f] {
                continue;
            }
            match c.kind {
                0 | 2 => {
                    c.tick -= dt;
                    if c.tick <= 0.0 {
                        c.tick = 60.0;
                        if c.kind == 0 {
                            if self.stock[c.prod] >= c.qty {
                                self.stock[c.prod] -= c.qty;
                                self.earn(c.amt);
                                self.news(&format!("{} paid ${} for this minute's {}.", fname(c.f), c.amt as i64, prod_name(c.prod)));
                            } else {
                                self.att[c.f] = (self.att[c.f] - 25.0).max(-100.0);
                                let fine = (c.amt * 0.5).min(self.cash[0].max(0.0));
                                self.cash[0] -= fine;
                                self.toast(&format!("You missed a delivery to {}. They fined you ${} and tore up the contract.", fname(c.f), fine as i64), true);
                                continue;
                            }
                        } else if self.turf.iter().any(|t| t.o == 0) {
                            self.earn(c.amt);
                        } else {
                            self.toast(&format!("Lease with {} ended: you have no turf left.", fname(c.f)), true);
                            continue;
                        }
                        c.left -= 1.0;
                        if c.left <= 0.0 {
                            self.toast(&format!("{} with {} completed.", CONTRACT_NAMES[c.kind as usize], fname(c.f)), false);
                            self.att[c.f] = (self.att[c.f] + 10.0).min(100.0);
                            continue;
                        }
                    }
                }
                _ => {
                    c.left -= dt;
                    if c.left <= 0.0 {
                        let trust = if self.ally[0][c.f] { 0.92 } else { 0.55 + self.att[c.f].max(0.0) / 300.0 };
                        if gen_range(0.0, 1.0) < trust {
                            let back = c.amt * gen_range(1.6, 2.5);
                            self.earn(back);
                            self.toast(&format!("Joint venture with {} paid back ${}!", fname(c.f), back as i64), false);
                            self.sfx(Sfx::Cash);
                        } else {
                            self.att[c.f] = (self.att[c.f] - 30.0).max(-100.0);
                            self.toast(&format!("{} ran off with your ${} investment!", fname(c.f), c.amt as i64), true);
                            self.sfx(Sfx::Alarm);
                        }
                        continue;
                    }
                }
            }
            keep.push(c);
        }
        self.contracts = keep;
    }
    /// Rival gangs make deals with each other, and that moves your prices.
    fn step_pacts(&mut self, dt: f32) {
        for p in self.pacts.iter_mut() {
            p.2 -= dt;
        }
        let ended: Vec<(usize, usize)> = self.pacts.iter().filter(|p| p.2 <= 0.0).map(|p| (p.0, p.1)).collect();
        self.pacts.retain(|p| p.2 > 0.0);
        for (a, b) in ended {
            self.news(&format!("The {} / {} trade pact ran out.", fname(a), fname(b)));
        }
        self.pact_t -= dt;
        if self.pact_t > 0.0 {
            return;
        }
        self.pact_t = gen_range(90.0, 150.0);
        let alive: Vec<usize> = (1..NG).filter(|&f| self.alive[f]).collect();
        if alive.len() < 2 {
            return;
        }
        let a = alive[gen_range(0, alive.len())];
        let b = alive[gen_range(0, alive.len())];
        if a == b || self.pacts.iter().any(|p| p.0 == a || p.1 == a || p.0 == b || p.1 == b) {
            return;
        }
        // what they both cook floods the market (or they corner it and prices spike)
        let prods: Vec<usize> = self.ents.iter().filter(|e| e.f == a || e.f == b).filter_map(|e| match e.bt() { Some(BT::Lab(i)) => Some(i as usize), _ => None }).collect();
        let flood = gen_range(0.0, 1.0) < 0.6;
        let mut hit = vec![];
        for &i in prods.iter().take(4) {
            self.market[i] = if flood { (self.market[i] * 0.7).max(0.6) } else { (self.market[i] * 1.35).min(2.2) };
            hit.push(i);
        }
        hit.dedup();
        self.pacts.push((a, b, 300.0));
        let names: Vec<&str> = hit.iter().take(2).map(|&i| prod_name(i)).collect();
        if flood {
            self.news(&format!("{} and {} signed a trade pact. {} prices crash.", fname(a), fname(b), names.join(" and ")));
            self.toast(&format!("{} and {} teamed up and flooded the market: {} now sell 30% cheaper.", fname(a), fname(b), names.join(", ")), true);
        } else {
            self.news(&format!("{} and {} cornered the market: {} prices spike.", fname(a), fname(b), names.join(" and ")));
            self.toast(&format!("{} and {} are hoarding: {} now sell 35% higher. Sell yours!", fname(a), fname(b), names.join(", ")), false);
        }
    }
    pub fn in_pact(&self, f: usize) -> bool {
        self.pacts.iter().any(|p| p.0 == f || p.1 == f)
    }

    // ---------- selling outposts and sabotage ----------
    pub fn outpost_cost(&self) -> f32 {
        let n = self.ents.iter().filter(|e| e.f == 0 && e.is(BT::Market)).count();
        (8000.0 * 1.8f32.powi(n as i32)).round()
    }
    pub fn outpost_in(&self, host: usize) -> Option<&Ent> {
        let (hx, hy) = self.ents.iter().find(|e| e.f == host && e.is(BT::Hq)).map(|e| (e.x, e.y))?;
        self.ents.iter().find(|e| e.f == 0 && e.is(BT::Market) && (e.x - hx).hypot(e.y - hy) < 1200.0)
    }
    pub fn can_outpost(&self, host: usize) -> Result<f32, String> {
        if !self.alive[host] || !self.ally[0][host] {
            return Err("Allies only".into());
        }
        if self.outpost_in(host).is_some() {
            return Err("Already open".into());
        }
        let c = self.outpost_cost();
        if self.cash[0] < c {
            return Err(format!("Costs ${}", c as i64));
        }
        Ok(c)
    }
    pub fn open_outpost(&mut self, host: usize) -> bool {
        let Ok(c) = self.can_outpost(host) else { return false };
        let Some((hx, hy)) = self.ents.iter().find(|e| e.f == host && e.is(BT::Hq)).map(|e| (e.x, e.y)) else { return false };
        for k in 0..80 {
            let a = gen_range(0.0, 6.28f32);
            let r = gen_range(160.0, 420.0 + k as f32 * 4.0);
            let (x, y) = ((hx + a.cos() * r).round(), (hy + a.sin() * r).round());
            if self.can_place(BT::Market, host, x, y) {
                self.cash[0] -= c;
                self.add_b(BT::Market, 0, x, y, true);
                self.att[host] = (self.att[host] + 5.0).min(100.0);
                self.toast(&format!("Selling outpost open in {}'s turf. It sells your stock for clean cash.", fname(host)), false);
                self.pings.push((x, y, 0.0));
                self.sfx(Sfx::Build);
                return true;
            }
        }
        self.toast("No room in their base for an outpost right now.", true);
        false
    }
    fn step_outposts(&mut self, dt: f32) {
        let outs: Vec<(f32, u8)> = self.ents.iter().filter(|e| e.f == 0 && e.done && e.is(BT::Market)).map(|e| (e.x, e.lvl)).collect();
        if outs.is_empty() {
            return;
        }
        let rate_mult = 1.0 + 0.1 * self.couriers() as f32;
        let mut paid = 0.0;
        for (_, lvl) in outs {
            // sell whatever is worth the most right now
            let best = (0..self.stock.len()).filter(|&i| self.stock[i] >= 1.0).max_by(|&a, &b| (prod_price(a) * self.market[a]).partial_cmp(&(prod_price(b) * self.market[b])).unwrap());
            let Some(i) = best else { continue };
            let n = (0.8 * lv(lvl, 0.6) * rate_mult * dt).min(self.stock[i]);
            self.stock[i] -= n;
            paid += n * prod_price(i) * self.market[i] * 2.2 * self.deal_mult();
        }
        self.outpost_paid += paid;
        self.earn(paid);
    }
    pub fn sabo_cost(&self, kind: u8) -> f32 {
        (self.scale() * [1.5, 1.2, 1.0, 2.0][kind as usize]).round()
    }
    pub fn can_sabo(&self, foe: usize) -> Result<(), String> {
        if !self.ents.iter().any(|e| e.f == 0 && e.done && e.is(BT::Market)) {
            return Err("Need a selling outpost".into());
        }
        if !self.alive[foe] || foe == 0 {
            return Err("No target".into());
        }
        if self.sabos.iter().any(|s| s.foe == foe) {
            return Err("Plan under way".into());
        }
        if self.sabos.len() >= 2 {
            return Err("Two plans at once max".into());
        }
        Ok(())
    }
    pub fn start_sabo(&mut self, foe: usize, kind: u8) -> bool {
        if self.can_sabo(foe).is_err() {
            return false;
        }
        let c = self.sabo_cost(kind);
        if self.cash[0] < c {
            self.toast(&format!("Recruiting an inside man costs ${}.", c as i64), true);
            return false;
        }
        // run it from the outpost closest to the target
        let Some((fx, fy)) = self.ents.iter().find(|e| e.f == foe && e.is(BT::Hq)).map(|e| (e.x, e.y)) else { return false };
        let Some(op) = self.ents.iter().filter(|e| e.f == 0 && e.done && e.is(BT::Market)).min_by(|a, b| (a.x - fx).hypot(a.y - fy).partial_cmp(&(b.x - fx).hypot(b.y - fy)).unwrap()).map(|e| e.id) else { return false };
        self.cash[0] -= c;
        self.sabos.push(Sabo { outpost: op, foe, kind, stage: 0, t: 0.0, units: vec![] });
        self.toast(&format!("Sabotage plan on {}: first, recruit an inside man (1.5 min).", fname(foe)), false);
        true
    }
    fn step_sabos(&mut self, dt: f32) {
        let list = std::mem::take(&mut self.sabos);
        let mut keep = vec![];
        for mut s in list {
            let Some((ox, oy)) = self.get(s.outpost).filter(|e| e.f == 0).map(|e| (e.x, e.y)) else {
                self.toast(&format!("Your outpost is gone. The plan on {} is off.", fname(s.foe)), true);
                for id in &s.units {
                    if let Some(u) = self.get_mut(*id) {
                        u.op = false;
                    }
                }
                continue;
            };
            if !self.alive[s.foe] {
                for id in &s.units {
                    if let Some(u) = self.get_mut(*id) {
                        u.op = false;
                    }
                }
                continue;
            }
            match s.stage {
                0 => {
                    s.t += dt;
                    if s.t >= SABO_TIME[0] {
                        s.stage = 1;
                        s.t = 0.0;
                        self.toast(&format!("Inside man in place at {}. Now smuggle in gear (2 min, 20 weapon crates or ${}).", fname(s.foe), (self.scale() * 0.5) as i64), false);
                    }
                }
                1 => {
                    if s.t == 0.0 {
                        // pay with crates if you have them, else cash
                        let crates: f32 = (ARMS0..LABS.len()).map(|i| self.stock[i]).sum();
                        if crates >= 20.0 {
                            let mut need: f32 = 20.0;
                            for i in ARMS0..LABS.len() {
                                let take = need.min(self.stock[i]);
                                self.stock[i] -= take;
                                need -= take;
                            }
                        } else {
                            let c = self.scale() * 0.5;
                            if self.cash[0] < c {
                                keep.push(s);
                                continue; // wait for money
                            }
                            self.cash[0] -= c;
                        }
                    }
                    s.t += dt;
                    if s.t >= SABO_TIME[1] {
                        s.stage = 2;
                        s.t = 0.0;
                        self.toast("Gear smuggled in. Now station 3 crew at the outpost for 2 min. They go on their own.", false);
                    }
                }
                2 => {
                    s.units.retain(|id| self.get(*id).map(|u| u.hp > 0.0).unwrap_or(false));
                    if s.units.len() < 3 {
                        let busy: Vec<u32> = self.ops.iter().flat_map(|o| o.units.iter().copied()).chain(self.sabos.iter().flat_map(|x| x.units.iter().copied())).chain(s.units.iter().copied()).collect();
                        let mut cand: Vec<&Ent> = self.ents.iter().filter(|e| e.f == 0 && !e.is_b() && !e.op && e.hp > e.mhp * 0.5 && !busy.contains(&e.id) && !matches!(e.ut(), Some(UT::Chem) | Some(UT::Medic) | Some(UT::Courier)) && matches!(e.order, Order::None)).collect();
                        cand.sort_by(|a, b| (a.x - ox).hypot(a.y - oy).partial_cmp(&(b.x - ox).hypot(b.y - oy)).unwrap());
                        let add: Vec<u32> = cand.iter().take(3 - s.units.len()).map(|e| e.id).collect();
                        s.units.extend(add);
                        if s.units.len() < 3 {
                            s.t = (s.t - dt * 0.5).max(0.0);
                        }
                    }
                    let mut there = 0;
                    for (k, id) in s.units.iter().enumerate() {
                        if let Some(u) = self.get_mut(*id) {
                            u.op = true;
                            u.hold = false;
                            u.tg = 0;
                            let (gx, gy) = (ox + (k as f32 - 1.0) * 30.0, oy + 50.0);
                            if (u.x - gx).hypot(u.y - gy) < 160.0 {
                                there += 1;
                                u.order = Order::None;
                            } else {
                                u.order = Order::Move(gx, gy);
                            }
                        }
                    }
                    if there >= 3 {
                        s.t += dt;
                    }
                    if s.t >= SABO_TIME[2] {
                        s.stage = 3;
                        s.t = 0.0;
                        for id in &s.units {
                            if let Some(u) = self.get_mut(*id) {
                                u.op = false;
                            }
                        }
                        self.toast(&format!("Sabotage on {} is READY. Give the word in Empire > Outposts.", fname(s.foe)), false);
                        self.sfx(Sfx::Done);
                    }
                }
                _ => {}
            }
            keep.push(s);
        }
        self.sabos = keep;
    }
    pub fn sabo_odds(&self, s: &Sabo) -> f32 {
        let spies = self.ents.iter().filter(|e| e.f == 0 && e.ut() == Some(UT::Spy)).count().min(5) as f32;
        (0.62 + spies * 0.05 + if self.lux[7] { 0.15 } else { 0.0 } - 0.01 * self.hq_lvl(s.foe) as f32).clamp(0.2, 0.95)
    }
    /// Give the word on a ready plan.
    pub fn execute_sabo(&mut self, i: usize) -> bool {
        if i >= self.sabos.len() || self.sabos[i].stage != 3 {
            return false;
        }
        let s = self.sabos.remove(i);
        let f = s.foe;
        let host = (1..NG).find(|&h| self.outpost_in(h).map(|e| e.id) == Some(s.outpost));
        if gen_range(0.0, 1.0) < self.sabo_odds(&s) {
            let msg = match s.kind {
                0 => {
                    let labs: Vec<u32> = self.ents.iter().filter(|e| e.f == f && e.bt().map(|b| b.is_lab()).unwrap_or(false)).map(|e| e.id).collect();
                    let n = (labs.len() as f32 * 0.4).ceil() as usize;
                    for id in labs.iter().take(n) {
                        if let Some(e) = self.get_mut(*id) {
                            e.hp = 0.0;
                            e.killer = Some(0);
                        }
                    }
                    format!("{} of {}'s labs went up in flames.", n, fname(f))
                }
                1 => {
                    self.ai[f].dis_labs = 300.0;
                    self.ai[f].dis_inc = 300.0;
                    let theirs: Vec<usize> = self.ents.iter().filter(|e| e.f == f).filter_map(|e| match e.bt() { Some(BT::Lab(i)) => Some(i as usize), _ => None }).collect();
                    for i in theirs {
                        self.market[i] = (self.market[i] * 1.4).min(2.2);
                    }
                    format!("{}'s supply is poisoned for 5 min. Their products are scarce, so yours sell higher.", fname(f))
                }
                2 => {
                    let v = (self.cash[f] * 0.6).max(self.scale() * 2.0);
                    self.cash[f] = (self.cash[f] - v).max(0.0);
                    self.earn(v);
                    format!("You cracked {}'s safe: +${}.", fname(f), v as i64)
                }
                _ => {
                    let crew: Vec<u32> = self.ents.iter().filter(|e| e.f == f && !e.is_b()).map(|e| e.id).collect();
                    let n = (crew.len() as f32 * 0.25).ceil() as usize;
                    for id in crew.iter().take(n) {
                        if let Some(u) = self.get_mut(*id) {
                            u.f = 0;
                            u.role = Role::Guard;
                            u.order = Order::None;
                            u.tg = 0;
                        }
                    }
                    format!("{} of {}'s crew switched sides and now work for you.", n, fname(f))
                }
            };
            self.att[f] = (self.att[f] - 30.0).max(-100.0);
            self.add_xp(500.0);
            self.shake = 1.0;
            self.toast(&format!("SABOTAGE! {}", msg), false);
            self.news(&format!("Sabotage hits {}.", fname(f)));
            self.sfx(Sfx::Boom);
        } else {
            self.att[f] = -100.0;
            self.ally[0][f] = false;
            self.ally[f][0] = false;
            if let Some(h) = host {
                // the host finds out you used their turf
                self.att[h] = (self.att[h] - 40.0).max(-100.0);
                if let Some(e) = self.get_mut(s.outpost) {
                    e.hp = 0.0;
                }
            }
            self.calm_until = self.t;
            self.ai[f].nw = self.t + 20.0;
            self.toast(&format!("The sabotage on {} FAILED. They know it was you and your outpost was burned.", fname(f)), true);
            self.sfx(Sfx::Alarm);
        }
        true
    }

    // ---------- crew ----------
    pub fn crew_mult(&self, f: usize, ut: UT, k: usize) -> f32 {
        if f != 0 {
            return 1.0;
        }
        let l = self.crew_up[ut as usize][k] as f32;
        let army = if self.lux[5] && k < 2 { 1.5 } else { 1.0 };
        army * match k {
            0 => 1.0 + 0.12 * l,
            1 => 1.0 + 0.12 * l,
            _ => 1.0 + 0.05 * l,
        }
    }
    pub fn has_academy(&self) -> bool {
        self.ents.iter().any(|e| e.f == 0 && e.done && e.is(BT::Academy))
    }
    pub fn buy_crew_up(&mut self, ut: UT, k: usize) -> bool {
        let l = self.crew_up[ut as usize][k];
        if l >= CREW_UP_MAX || !self.has_academy() {
            return false;
        }
        let c = crew_up_cost(ut, k, l);
        if self.cash[0] < c {
            return false;
        }
        self.cash[0] -= c;
        let old = self.crew_mult(0, ut, 0);
        self.crew_up[ut as usize][k] += 1;
        if k == 0 {
            let r = self.crew_mult(0, ut, 0) / old;
            for e in self.ents.iter_mut().filter(|e| e.f == 0 && e.ut() == Some(ut)) {
                e.mhp *= r;
                e.hp *= r;
            }
        }
        self.toast(&format!("{}: {} level {}.", ut.d().name, CREW_UP_NAMES[k].split(' ').next().unwrap_or(""), l + 1), false);
        self.sfx(Sfx::Done);
        self.add_xp(30.0);
        true
    }
    /// Engineers wander to damaged or unfinished buildings nearby and fix them.
    fn step_engineers(&mut self, dt: f32) {
        let engs: Vec<(u32, f32, f32)> = self.ents.iter().filter(|e| e.f == 0 && e.ut() == Some(UT::Engineer) && e.hp > 0.0 && matches!(e.order, Order::None) && !e.op).map(|e| (e.id, e.x, e.y)).collect();
        for (id, x, y) in engs {
            let m = self.crew_mult(0, UT::Engineer, 1);
            let job = self.ents.iter().filter(|b| b.f == 0 && b.is_b() && (!b.done || b.hp < b.mhp * 0.98) && (b.x - x).hypot(b.y - y) < 600.0).min_by(|a, b| (a.x - x).hypot(a.y - y).partial_cmp(&(b.x - x).hypot(b.y - y)).unwrap()).map(|b| (b.id, b.x, b.y, b.rad()));
            if let Some((bid, bx, by, br)) = job {
                if (bx - x).hypot(by - y) > br + 50.0 {
                    if let Some(u) = self.get_mut(id) {
                        let (dx, dy) = (bx - x, by - y);
                        let d = dx.hypot(dy).max(1.0);
                        let s = 90.0 * dt;
                        u.x += dx / d * s;
                        u.y += dy / d * s;
                        u.walk += s;
                        u.ang = dy.atan2(dx);
                    }
                } else if let Some(b) = self.get_mut(bid) {
                    if !b.done {
                        b.prog = (b.prog + dt * 0.02 * m).min(0.999);
                    }
                    b.hp = (b.hp + (25.0 + b.mhp * 0.01) * m * dt).min(b.mhp);
                }
            }
        }
    }

    // ---------- luxury ----------
    pub fn buy_lux(&mut self, i: usize) -> bool {
        if i >= LUXURY.len() || self.lux[i] || self.cash[0] < LUXURY[i].cost {
            return false;
        }
        self.cash[0] -= LUXURY[i].cost;
        self.lux[i] = true;
        if let Some((hx, hy)) = self.ents.iter().find(|e| e.f == 0 && e.is(BT::Hq)).map(|e| (e.x, e.y)) {
            // show it off next to the Compound
            'place: for ring in 0..12 {
                for k in 0..16 {
                    let a = k as f32 * 0.3927 + ring as f32 * 0.2;
                    let r = 200.0 + ring as f32 * 70.0;
                    let (x, y) = ((hx + a.cos() * r).round(), (hy + a.sin() * r).round());
                    let free = !self.ents.iter().any(|e| e.is_b() && (e.x - x).abs() < e.rad() + 46.0 && (e.y - y).abs() < e.rad() + 46.0);
                    if free && x > 60.0 && y > 60.0 && x < WW - 60.0 && y < WH - 60.0 {
                        let id = self.add_b(BT::Lux(i as u8), 0, x, y, true);
                        if let Some(e) = self.get_mut(id) {
                            e.mhp = 50000.0;
                            e.hp = 50000.0;
                        }
                        self.fx.push(Fx::new(FxK::Ring, x, y, 1.5, 0.0, c(0xffcf4a)));
                        break 'place;
                    }
                }
            }
        }
        if i == 7 {
            self.explored.iter_mut().for_each(|e| *e = 1);
        }
        self.shake = 0.6;
        self.add_xp(1000.0 + i as f32 * 500.0);
        self.toast(&format!("You bought the {}! {}", LUXURY[i].d.name, LUXURY[i].effect), false);
        self.news(&format!("The whole city is talking about your new {}.", LUXURY[i].d.name));
        self.sfx(Sfx::Done);
        true
    }

    // ---------- rivals grow with their part of the city ----------
    /// Highest Compound level this gang aims for right now.
    pub fn ai_hq_target(&self, f: usize) -> u8 {
        let rich = self.area_rich[f];
        (1.0 + self.t / (240.0 / rich)).min(20.0) as u8
    }
    pub fn area_word(&self, f: usize) -> &'static str {
        land_word(self.area_rich[f])
    }
}

// ---------- saving (see save.rs) ----------
save_enum!(ModK { Income = 0, DealPay = 1, DealQty = 2, Build = 3, Heat = 4 });
save_struct!(Modf { k, mult, t, why });
save_enum!(Eff { Cash(a) = 0, Dirty(a) = 1, Mod(a, b, c) = 2, Heat(a) = 3, Att(a, b) = 4, Xp(a) = 5, Crew(a) = 6, Raid(a) = 7, Stock(a) = 8, Deal(a, b) = 9, AllAtt(a) = 10, PayOff(a, b) = 11, Fight = 12, Folk(a, b) = 13, Trust(a, b) = 14 });
save_struct!(Outcome { p, effs, text });
save_struct!(DOpt { label, outs });
save_struct!(Decision { title, body, opts, result, tag });
save_struct!(Contract { f, kind, prod, qty, amt, left, tick, life });
save_struct!(Sabo { outpost, foe, kind, stage, t, units });
