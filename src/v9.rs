//! v9: acts and street jobs (progression), the stock market and its CEO, the tutorial guide,
//! talking heads, and buy-and-build land.
use super::*;

/// Who is talking in a dialogue box.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Who {
    /// Skeeter, the tutorial guy
    Guide,
    /// the boss of a rival gang
    Boss(usize),
    /// Rex Voltaire, the tech CEO who runs the stock tips
    Ceo,
}
pub fn who_name(w: Who) -> String {
    match w {
        Who::Guide => "SKEETER".into(),
        Who::Boss(f) => format!("{}, {}", BOSS_NAMES[f % BOSS_NAMES.len()].to_uppercase(), fname(f).to_uppercase()),
        Who::Ceo => "REX VOLTAIRE, CEO OF QUANTUM PINEAPPLE".into(),
    }
}
/// Bosses of the rival gangs (all made up).
pub const BOSS_NAMES: [&str; 8] = ["", "Rocco Vale", "Mama Lupe", "Duke Okoro", "Silas Crowe", "Nina \"Knives\" Park", "Big Tuna Haskell", "Captain"];

#[derive(Clone, Debug)]
pub struct Talk {
    pub who: Who,
    pub text: String,
    /// seconds left on screen (non-blocking lines)
    pub ttl: f32,
}

// ---------- acts: the long climb, a fresh set of goals at each step ----------
pub struct Act {
    pub name: &'static str,
    pub goals: [&'static str; 4],
    pub reward: f32,
    pub perk: &'static str,
}
pub const ACTS: [Act; 6] = [
    Act { name: "Corner Boy", goals: ["Build 3 labs", "Train 5 crew", "Buy a block of land (L)", "Finish a deal (Empire > Deals)"], reward: 3000.0, perk: "+5% income" },
    Act { name: "Hustler", goals: ["Own 8 labs", "Open a front to wash money", "Hold 3 turf circles", "Reach Compound level 3"], reward: 15000.0, perk: "+5% crew damage" },
    Act { name: "Shot Caller", goals: ["Earn $250K in total", "Drop 40 enemy crew", "Make an ally", "Build a weapon factory"], reward: 60000.0, perk: "+10% income" },
    Act { name: "Kingpin", goals: ["Take over a gang", "Own 20 blocks of land", "Reach Compound level 8", "Invent a variant (Mix Lab)"], reward: 400000.0, perk: "+10% crew health" },
    Act { name: "Overlord", goals: ["Earn $10M in total", "Take over 3 gangs", "Buy a luxury", "Reach rep 30"], reward: 2_000_000.0, perk: "+15% income" },
    Act { name: "Legend", goals: ["Own the whole city", "", "", ""], reward: 0.0, perk: "" },
];

/// A timed street job: (kind, target, start value, reward, seconds left)
#[derive(Clone, Debug)]
pub struct Job {
    pub kind: u8,
    pub target: f32,
    pub start: f32,
    pub reward: f32,
    pub t: f32,
    pub len: f32,
}

// ---------- stocks ----------
pub struct Co {
    pub name: &'static str,
    pub tick: &'static str,
    pub desc: &'static str,
    pub base: f32,
    pub vol: f32,
    pub div: f32,
}
pub const COS: [Co; 8] = [
    Co { name: "Quantum Pineapple", tick: "QPNL", desc: "AI chips. Wild swings.", base: 420.0, vol: 0.035, div: 0.0 },
    Co { name: "MegaMart", tick: "MGMT", desc: "Supermarkets. Slow, pays dividends.", base: 60.0, vol: 0.008, div: 0.004 },
    Co { name: "Bayline Shipping", tick: "BAYL", desc: "Shipping. Ticks up with every deal you close.", base: 85.0, vol: 0.015, div: 0.002 },
    Co { name: "Ironclad Security", tick: "IRON", desc: "Alarms and guards. Up when the city's hot.", base: 140.0, vol: 0.014, div: 0.001 },
    Co { name: "Neon Palace Casinos", tick: "NEON", desc: "Casinos. Loves big spenders.", base: 110.0, vol: 0.02, div: 0.002 },
    Co { name: "Gloria Pharma", tick: "GLRX", desc: "Pills, the legal kind. News-driven.", base: 230.0, vol: 0.022, div: 0.001 },
    Co { name: "Petrol King", tick: "PKNG", desc: "Oil. Steady, pays dividends.", base: 75.0, vol: 0.01, div: 0.004 },
    Co { name: "Velocity Motors", tick: "VMTR", desc: "Electric cars. Hype stock.", base: 190.0, vol: 0.03, div: 0.0 },
];
pub const NCO: usize = 8;
/// Trading fee on every buy and sell.
pub const FEE: f32 = 0.005;

// ---------- spoken lines: each one has a recording that is matched by its words (assets/voices/lines.txt) ----------
/// Skeeter when you finish an act.
pub const ACT_LINES: [&str; 4] = [
    "Corner Boy no more! You're a Hustler now. I've watched a hundred kids stand on that corner. You're the first one who looked up.",
    "Shot Caller! People are saying your name on the block, boss. Quietly. That's how you know it's real.",
    "Kingpin! I knew three kingpins. They all stopped listening. Don't you stop listening.",
    "Overlord. You own more of this town than the pigeons do. One more step, boss. Mind your footing.",
];
/// Skeeter's one-off comments, in the order step_quips checks them.
pub const QUIP_LINES: [&str; 6] = [
    "A crack house, boss? I knew good people who walked into places like that. It'll pay. Just don't ask me to like it.",
    "Cops! Everybody stay calm. I've been chased by their fathers. They get tired.",
    "We lost a building. It happens. Bricks come back, boss. Count your people first.",
    "A hundred grand. Never seen that much in one place. Remember what it felt like to have nothing, boss. It keeps you sharp.",
    "Heat's at seventy. When the birds stop singing, you get off the street. Bribe somebody, maybe? Empire > Police.",
    "Rep ten! People cross the street when your crew walks by. They do that for me too, but for you it's respect.",
];
/// Rex's first call.
pub const REX_INTRO: [&str; 4] = [
    "Hey! Hey hey. Rex Voltaire, Quantum Pineapple. I'm wearing a leather jacket right now. You can't see it. It's very shiny.",
    "Word is you've got cash. Like, a LOT of cash, from, uh, let's say 'agriculture'. I don't judge. I make chips.",
    "Here's the deal: open Empire > Stocks. Buy shares, the price goes up, you sell, you're richer. Price goes down, you cry. That's it, that's the market.",
    "Some pay you dividends just for holding. Some swing like crazy. Every trade costs half a percent. And sometimes I'll call with a little tip. Wink. Legally, I did not wink.",
];
/// Rex's tip about company i.
pub fn tip_line(i: usize, up: bool) -> String {
    let (n, t) = (COS[i].name, COS[i].tick);
    if up {
        format!("Rex again. Psst. {} ({}). Something big is coming in about a minute. Up. Way up. You didn't hear it from me. You heard it from my jacket.", n, t)
    } else {
        format!("Rex here, quick one. If you hold {} ({}), maybe... don't. In about a minute. I'm just a guy in a jacket saying words.", n, t)
    }
}

#[derive(Default, Clone)]
pub struct V9 {
    pub act: usize,
    pub goals: [bool; 4],
    pub perk_inc: f32,
    pub perk_dmg: f32,
    pub perk_hp: f32,
    pub taken: u32,
    pub job: Option<Job>,
    pub job_t: f32,
    pub jobs_done: u32,
    pub talks: Vec<Talk>,
    /// stocks
    pub mkt_on: bool,
    pub px: Vec<f32>,
    pub fair: Vec<f32>,
    pub phist: Vec<Vec<f32>>,
    pub held: Vec<f32>,
    pub paid: Vec<f32>,
    pub tick_t: f32,
    pub div_t: f32,
    pub tip_t: f32,
    /// insider tip waiting to happen: (company, up, seconds, true tip)
    pub tip: Option<(usize, bool, f32, bool)>,
    pub ships_seen: i32,
    /// Skeeter's one-off comments already made (bits)
    pub quips: u32,
    /// title-screen demo: no fog, nobody's player
    pub demo: bool,
}

impl Game {
    pub(super) fn init_v9(&mut self) {
        self.v9.px = COS.iter().map(|c| c.base * gen_range(0.85, 1.15)).collect();
        self.v9.fair = self.v9.px.clone();
        self.v9.phist = vec![vec![]; NCO];
        self.v9.held = vec![0.0; NCO];
        self.v9.paid = vec![0.0; NCO];
        self.v9.job_t = 150.0;
    }
    pub fn say(&mut self, who: Who, text: &str) {
        self.v9.talks.push(Talk { who, text: text.to_string(), ttl: 7.0 + text.len() as f32 * 0.03 });
        if self.v9.talks.len() > 4 {
            self.v9.talks.remove(0);
        }
    }

    pub(super) fn step_v9(&mut self, dt: f32) {
        if self.v9.px.len() != NCO {
            self.init_v9();
        }
        if self.v9.demo {
            return;
        }
        self.step_acts();
        self.step_quips();
        self.step_jobs(dt);
        self.step_stocks(dt);
    }

    // ---------- acts ----------
    pub fn goal_met(&self, act: usize, k: usize) -> bool {
        let labs = self.ents.iter().filter(|e| e.f == 0 && e.done && e.bt().map(|b| b.is_lab()).unwrap_or(false)).count();
        let crew = self.ents.iter().filter(|e| e.f == 0 && !e.is_b() && e.ut() != Some(UT::Chem)).count();
        let turf = self.turf.iter().filter(|t| t.o == 0).count();
        let hq = self.hq_lvl(0);
        match (act, k) {
            (0, 0) => labs >= 3,
            (0, 1) => crew >= 5 || self.st.trained >= 5,
            (0, 2) => self.land_bought >= 1,
            (0, 3) => self.deals_done >= 1,
            (1, 0) => labs >= 8,
            (1, 1) => self.ents.iter().any(|e| e.f == 0 && matches!(e.bt(), Some(BT::Front(_)))),
            (1, 2) => turf >= 3,
            (1, 3) => hq >= 3,
            (2, 0) => self.earned >= 250_000.0,
            (2, 1) => self.st.kills >= 40,
            (2, 2) => self.n_allies() >= 1,
            (2, 3) => self.ents.iter().any(|e| e.f == 0 && matches!(e.bt(), Some(BT::Lab(i)) if i as usize >= ARMS0)),
            (3, 0) => self.v9.taken >= 1,
            (3, 1) => self.land_count() >= 20,
            (3, 2) => hq >= 8,
            (3, 3) => (0..NCUST).any(|k| custom(k).is_some()),
            (4, 0) => self.earned >= 10_000_000.0,
            (4, 1) => self.v9.taken >= 3,
            (4, 2) => self.lux.iter().any(|&l| l),
            (4, 3) => self.rep >= 30,
            (5, 0) => (1..NG).all(|f| !self.alive[f]),
            _ => true,
        }
    }
    pub fn act_goals(&self) -> usize {
        ACTS[self.v9.act.min(ACTS.len() - 1)].goals.iter().filter(|g| !g.is_empty()).count()
    }
    fn step_acts(&mut self) {
        let a = self.v9.act;
        if a >= ACTS.len() - 1 {
            return;
        }
        for k in 0..4 {
            if !self.v9.goals[k] && self.goal_met(a, k) {
                self.v9.goals[k] = true;
                self.toast(&format!("Goal done: {}", ACTS[a].goals[k]), false);
                self.sfx(Sfx::Done);
                self.add_xp(60.0 + 60.0 * a as f32);
            }
        }
        if self.v9.goals.iter().all(|&g| g) {
            let act = &ACTS[a];
            self.earn(act.reward);
            match a {
                0 => self.v9.perk_inc += 0.05,
                1 => self.v9.perk_dmg += 0.05,
                2 => self.v9.perk_inc += 0.10,
                3 => self.v9.perk_hp += 0.10,
                _ => self.v9.perk_inc += 0.15,
            }
            self.v9.act += 1;
            self.v9.goals = [false; 4];
            let next = &ACTS[self.v9.act];
            self.reveal(
                &format!("ACT {} DONE: {}", a + 1, act.name.to_uppercase()),
                &format!("+${} and {} for good. Next: Act {}, {}.", fmt_money(act.reward), act.perk, self.v9.act + 1, next.name),
                0xffd84a,
            );
            if a < ACT_LINES.len() {
                self.say(Who::Guide, ACT_LINES[a]);
            }
        }
    }

    fn step_quips(&mut self) {
        let crack = self.ents.iter().any(|e| e.f == 0 && matches!(e.bt(), Some(BT::Lab(i)) if LABS[i as usize].product == "Crack"));
        let checks = [crack, self.pol_raids >= 1, self.st.lost >= 1, self.earned >= 100_000.0, self.heat >= 70.0, self.rep >= 10];
        for (i, hit) in checks.iter().enumerate() {
            if *hit && self.v9.quips & (1 << i) == 0 {
                self.v9.quips |= 1 << i;
                self.say(Who::Guide, QUIP_LINES[i]);
            }
        }
    }

    // ---------- street jobs: short timed challenges ----------
    fn job_value(&self, kind: u8) -> f32 {
        match kind {
            0 => self.earned,
            1 => self.st.kills as f32,
            2 => self.ents.iter().filter(|e| e.f == 0 && e.bt().map(|b| b.is_lab()).unwrap_or(false)).count() as f32,
            3 => self.turf.iter().filter(|t| t.o == 0).count() as f32,
            4 => self.deals_done as f32,
            _ => self.heat,
        }
    }
    pub fn job_text(&self, j: &Job) -> String {
        match j.kind {
            0 => format!("Earn ${}", fmt_money(j.target)),
            1 => format!("Drop {} enemy crew", j.target as i32),
            2 => format!("Build {} more labs", j.target as i32),
            3 => format!("Take {} more turf", j.target as i32),
            4 => format!("Finish {} deals", j.target as i32),
            _ => "Keep heat under 30%".to_string(),
        }
    }
    pub fn job_progress(&self, j: &Job) -> f32 {
        if j.kind == 5 {
            return 1.0 - j.t / j.len;
        }
        ((self.job_value(j.kind) - j.start) / j.target).clamp(0.0, 1.0)
    }
    fn step_jobs(&mut self, dt: f32) {
        if let Some(mut j) = self.v9.job.take() {
            j.t -= dt;
            let failed_heat = j.kind == 5 && self.heat >= 30.0;
            let done = if j.kind == 5 { j.t <= 0.0 && !failed_heat } else { self.job_value(j.kind) - j.start >= j.target };
            if done {
                self.earn(j.reward);
                self.add_xp(80.0);
                self.v9.jobs_done += 1;
                self.toast(&format!("Street job done: {}. +${}", self.job_text(&j), fmt_money(j.reward)), false);
                self.sfx(Sfx::Cash);
                self.v9.job_t = gen_range(60.0, 110.0);
            } else if j.t <= 0.0 || failed_heat {
                self.toast(&format!("Street job failed: {}.", self.job_text(&j)), true);
                self.v9.job_t = gen_range(60.0, 110.0);
            } else {
                self.v9.job = Some(j);
            }
            return;
        }
        self.v9.job_t -= dt;
        if self.v9.job_t > 0.0 {
            return;
        }
        let inc = self.income(0).max(5.0);
        let mut kinds = vec![0u8, 1, 2, 4];
        if self.turf.iter().any(|t| t.o != 0) {
            kinds.push(3);
        }
        if self.heat < 25.0 {
            kinds.push(5);
        }
        let kind = kinds[gen_range(0, kinds.len())];
        let len = gen_range(150.0, 210.0);
        let (target, reward) = match kind {
            0 => {
                let t = (inc * len * 0.9 / 100.0).round().max(1.0) * 100.0;
                (t, (t * 0.35 / 50.0).round() * 50.0)
            }
            1 => (gen_range(6, 14) as f32, (inc * 40.0 + 800.0).round()),
            2 => (gen_range(2, 4) as f32, (inc * 35.0 + 600.0).round()),
            3 => (gen_range(1, 3) as f32, (inc * 45.0 + 900.0).round()),
            4 => (2.0, (inc * 40.0 + 700.0).round()),
            _ => (1.0, (inc * 30.0 + 500.0).round()),
        };
        let start = self.job_value(kind);
        let j = Job { kind, target, start, reward, t: len, len };
        self.toast(&format!("New street job: {} in {}. Pays ${}.", self.job_text(&j), clock_s(len), fmt_money(reward)), false);
        self.v9.job = Some(j);
    }

    // ---------- stocks ----------
    pub fn stock_value(&self) -> f32 {
        (0..NCO).map(|i| self.v9.held.get(i).copied().unwrap_or(0.0) * self.v9.px.get(i).copied().unwrap_or(0.0)).sum()
    }
    fn step_stocks(&mut self, dt: f32) {
        if !self.v9.mkt_on {
            if self.earned >= 1_500_000.0 && self.alive[0] {
                self.v9.mkt_on = true;
                self.v9.tip_t = gen_range(200.0, 300.0);
                for l in REX_INTRO {
                    self.say(Who::Ceo, l);
                }
                self.reveal("STOCK MARKET", "Rex Voltaire got you a brokerage account. Empire > Stocks: buy low, sell high, collect dividends, and watch for his tips.", 0x5be0ff);
            }
        }
        // prices tick every 2 s, whether you're in or not
        self.v9.tick_t -= dt;
        if self.v9.tick_t <= 0.0 {
            self.v9.tick_t = 2.0;
            let ships = self.ships_done();
            let ship_bump = (ships - self.v9.ships_seen).max(0) as f32;
            self.v9.ships_seen = ships;
            for i in 0..NCO {
                let c = &COS[i];
                // fair value drifts slowly; some follow what you do
                let mut f = self.v9.fair[i] * (1.0 + gen_range(-0.004, 0.0045));
                match i {
                    2 => f *= 1.0 + 0.03 * ship_bump,
                    3 => f = f * 0.98 + c.base * (0.8 + self.heat / 160.0) * 0.02,
                    4 if self.lux[3] => f *= 1.0006,
                    _ => {}
                }
                f = f.clamp(c.base * 0.3, c.base * 4.0);
                self.v9.fair[i] = f;
                let p = self.v9.px[i];
                let shock = gen_range(-1.0, 1.0) + gen_range(-1.0, 1.0);
                let np = (p * (1.0 + c.vol * shock * 0.7) + (f - p) * 0.04).max(1.0);
                self.v9.px[i] = np;
                let h = &mut self.v9.phist[i];
                h.push(np);
                if h.len() > 60 {
                    h.remove(0);
                }
            }
            // rare big news on one company
            if gen_range(0.0, 1.0) < 0.012 {
                let i = gen_range(0, NCO);
                let up = gen_range(0.0, 1.0) < 0.5;
                let k = if up { gen_range(1.12, 1.3) } else { gen_range(0.72, 0.9) };
                self.v9.px[i] *= k;
                self.v9.fair[i] *= (k + 1.0) / 2.0;
                let why_up = ["beat earnings", "announced a buyback", "landed a huge contract", "unveiled a new product"];
                let why_dn = ["missed earnings", "got sued", "recalled a product", "lost its CEO to a yacht accident"];
                self.news(&format!("{} {} ({} {:+.0}%).", COS[i].name, if up { why_up[gen_range(0, 4)] } else { why_dn[gen_range(0, 4)] }, COS[i].tick, (k - 1.0) * 100.0));
            }
        }
        if !self.v9.mkt_on {
            return;
        }
        // dividends every 2 minutes
        self.v9.div_t += dt;
        if self.v9.div_t >= 120.0 {
            self.v9.div_t = 0.0;
            let d: f32 = (0..NCO).map(|i| self.v9.held[i] * self.v9.px[i] * COS[i].div).sum();
            if d >= 1.0 {
                self.earn(d);
                self.toast(&format!("Dividends paid: ${}.", fmt_money(d)), false);
            }
        }
        // Rex's tips
        if let Some((i, up, t, real)) = self.v9.tip {
            let t = t - dt;
            if t <= 0.0 {
                self.v9.tip = None;
                let go_up = if real { up } else { !up };
                let k = if go_up { gen_range(1.25, 1.45) } else { gen_range(0.6, 0.78) };
                self.v9.px[i] *= k;
                self.v9.fair[i] *= k;
                self.news(&format!("{} {} {:+.0}% on surprise news.", COS[i].name, if go_up { "jumps" } else { "crashes" }, (k - 1.0) * 100.0));
            } else {
                self.v9.tip = Some((i, up, t, real));
            }
        } else {
            self.v9.tip_t -= dt;
            if self.v9.tip_t <= 0.0 {
                self.v9.tip_t = gen_range(240.0, 380.0);
                let i = gen_range(0, NCO);
                let up = gen_range(0.0, 1.0) < 0.6;
                let real = gen_range(0.0, 1.0) < 0.72;
                self.v9.tip = Some((i, up, gen_range(45.0, 75.0), real));
                self.say(Who::Ceo, &tip_line(i, up));
                self.sfx(Sfx::Alarm);
            }
        }
    }
    fn ships_done(&self) -> i32 {
        self.deals_done
    }
    /// Buy `n` shares of company i (cash in, shares out). Returns shares bought.
    pub fn buy_stock(&mut self, i: usize, dollars: f32) -> f32 {
        if !self.v9.mkt_on || i >= NCO {
            return 0.0;
        }
        let spend = dollars.min(self.cash[0]);
        let n = (spend / (self.v9.px[i] * (1.0 + FEE))).floor();
        if n < 1.0 {
            return 0.0;
        }
        let cost = n * self.v9.px[i] * (1.0 + FEE);
        self.cash[0] -= cost;
        self.v9.paid[i] += cost;
        self.v9.held[i] += n;
        self.sfx(Sfx::Cash);
        n
    }
    /// Sell a fraction (0..1] of your shares in company i.
    pub fn sell_stock(&mut self, i: usize, frac: f32) -> f32 {
        if i >= NCO || self.v9.held[i] < 1.0 {
            return 0.0;
        }
        let n = (self.v9.held[i] * frac.clamp(0.0, 1.0)).ceil().min(self.v9.held[i]);
        let got = n * self.v9.px[i] * (1.0 - FEE);
        self.v9.paid[i] *= 1.0 - n / self.v9.held[i];
        self.v9.held[i] -= n;
        self.cash[0] += got;
        self.sfx(Sfx::Cash);
        got
    }

    // ---------- land you can buy right where you build ----------
    /// The blocks a building at (x, y) still needs, and their total price, if you can buy them all now.
    pub fn land_needed(&self, k: BT, x: f32, y: f32) -> Option<(Vec<(usize, usize)>, f32)> {
        let h = k.d().s / 2.0 - 4.0;
        let mut need: Vec<(usize, usize)> = vec![];
        for (dx, dy) in [(-h, -h), (h, -h), (-h, h), (h, h), (0.0, 0.0)] {
            let b = bidx(x + dx, y + dy)?;
            if self.land_owner(b.0, b.1) != 0 && !need.contains(&b) {
                need.push(b);
            }
        }
        if need.is_empty() || need.len() > 2 {
            return None;
        }
        let mut total = 0.0;
        for (n, &(bx, by)) in need.iter().enumerate() {
            let adj = [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)].iter().any(|&(dx, dy)| {
                let (ax, ay) = (bx as i32 + dx, by as i32 + dy);
                ax >= 0 && ay >= 0 && (ax as usize) < LN && (ay as usize) < LN && (self.land_owner(ax as usize, ay as usize) == 0 || need[..n].contains(&(ax as usize, ay as usize)))
            });
            if !adj || self.land_claim(bx, by).is_some() {
                return None;
            }
            total += self.land_price(bx, by) * (1.0 + 0.6 * n as f32);
        }
        Some((need, total))
    }
    /// Buy the land under a new building, then place it. Returns true if it went up.
    pub fn buy_and_build(&mut self, k: BT, x: f32, y: f32) -> bool {
        let Some((need, total)) = self.land_needed(k, x, y) else { return false };
        if self.cash[0] < total + self.build_cost(k, 0) || !self.can_place_ex(k, 0, x, y, false) {
            return false;
        }
        // nearest-to-owned first so each one touches land you own
        let mut left = need;
        while !left.is_empty() {
            let Some(p) = left.iter().position(|&(bx, by)| self.can_buy_land(bx, by).is_ok()) else { return false };
            let (bx, by) = left.remove(p);
            if !self.buy_land(bx, by) {
                return false;
            }
        }
        if !self.can_place(k, 0, x, y) || self.cash[0] < self.build_cost(k, 0) {
            return false;
        }
        self.cash[0] -= self.build_cost(k, 0);
        self.add_b(k, 0, x, y, false);
        self.st.built += 1;
        self.sfx(Sfx::Build);
        true
    }
}

pub fn fmt_money(v: f32) -> String {
    let v = v.max(0.0);
    if v >= 1_000_000.0 {
        format!("{:.2}M", v / 1_000_000.0)
    } else if v >= 10_000.0 {
        format!("{:.0}K", v / 1000.0)
    } else {
        format!("{:.0}", v)
    }
}
pub fn clock_s(t: f32) -> String {
    format!("{}:{:02}", (t / 60.0) as i32, (t % 60.0) as i32)
}

// ---------- fuzz test: random actions while the city runs (LL_FUZZ=<minutes>) ----------
impl Game {
    pub fn fuzz_action(&mut self) {
        let f = gen_range(1, NG);
        let my: Vec<u32> = self.ents.iter().filter(|e| e.f == 0 && e.is_b()).map(|e| e.id).collect();
        let id = if my.is_empty() { 0 } else { my[gen_range(0, my.len())] };
        let (hx, hy) = HOMES[0];
        let (rx, ry) = (hx + gen_range(-900.0, 900.0), hy + gen_range(-900.0, 900.0));
        match gen_range(0, 48) {
            0 => {
                let k = BT::Lab(gen_range(0, LABS.len()) as u8);
                if self.req_ok(k, 0) && !self.buy_and_build(k, rx, ry) && self.can_place(k, 0, rx, ry) && self.cash[0] >= self.build_cost(k, 0) {
                    self.cash[0] -= self.build_cost(k, 0);
                    self.add_b(k, 0, rx, ry, false);
                }
            }
            1 => self.level_up(id),
            2 => {
                self.upgrade_all(BT::Lab(gen_range(0, 10) as u8));
            }
            3 => {
                self.buy_boost(id, gen_range(0, BOOSTS.len()));
            }
            4 => {
                self.boost_all(gen_range(0, BOOSTS.len()));
            }
            5 => {
                self.repair(id);
            }
            6 => {
                self.accept_deal(gen_range(0, 4));
            }
            7 => {
                if self.decision.is_none() {
                    self.haggle(gen_range(0, 4));
                }
            }
            8 => {
                if self.decision.is_some() {
                    self.decide(gen_range(0, 4));
                }
            }
            9 => {
                self.gift(f);
            }
            10 => {
                self.propose(f);
            }
            11 => self.declare_war(f),
            12 => {
                self.start_research(gen_range(0, 2) as u8, gen_range(0, 12));
            }
            13 => self.set_recipe(id, 1),
            14 => {
                self.combine(id);
            }
            15 => {
                self.plan_joint(f, gen_range(1, NG));
            }
            16 => {
                self.borrow(f);
            }
            17 => {
                self.merge(f);
            }
            18 => {
                if !self.reqs.is_empty() {
                    self.answer_req(0, gen_range(0, 2) == 0);
                }
            }
            19 => {
                self.bribe();
                if gen_range(0, 3) == 0 {
                    self.start_convoy();
                }
            }
            20 => {
                self.accept_dw(gen_range(0, 4));
            }
            21 => {
                self.accept_overseas(gen_range(0, 4));
            }
            22 => {
                self.order_hit(f, gen_range(0, 3), gen_range(0, 3));
            }
            23 => {
                self.buy_lot(0, gen_range(0, self.lots.len().max(1)));
            }
            24 => {
                self.start_op(gen_range(0, 3) as u8, f);
            }
            25 => {
                self.sign_contract(gen_range(0, 3));
            }
            26 => {
                self.open_outpost(f);
            }
            27 => {
                self.start_sabo(f, gen_range(0, 4) as u8);
            }
            28 => {
                self.buy_crew_up(UT::Shooter, gen_range(0, 3));
            }
            29 => {
                self.buy_lux(gen_range(0, LUXURY.len()));
            }
            30 => self.throw_flask(rx, ry),
            31 => {
                self.laced_bomb(0, rx, ry);
            }
            32 => {
                if gen_range(0, 6) == 0 {
                    self.nuke(f);
                }
            }
            33 => {
                if let Some((bx, by)) = bidx(rx, ry) {
                    self.buy_land(bx, by);
                }
            }
            34 => {
                self.issue_grade(gen_range(0, GRADES.len()));
            }
            35 => {
                self.sell_arms(f, gen_range(0, 4));
            }
            36 => {
                let ins = self.mix_inputs();
                if !ins.is_empty() {
                    self.v8.mix_pick = (ins[gen_range(0, ins.len())], ins[gen_range(0, ins.len())], gen_range(0, 4) as u8, gen_range(0, 4) as u8, gen_range(0, 999));
                }
                self.invent();
            }
            37 => {
                self.rival_act(f, gen_range(0, RIVAL_ACTS.len()));
            }
            38 => {
                self.buy_stock(gen_range(0, NCO), gen_range(1000.0, 200000.0));
            }
            39 => {
                self.sell_stock(gen_range(0, NCO), gen_range(0.1, 1.0));
            }
            40 => {
                let k = [BT::Tower, BT::Crew, BT::Mixer, BT::Wall, BT::Sentry, BT::Rnd][gen_range(0, 6)];
                if self.req_ok(k, 0) && self.can_place(k, 0, rx, ry) && self.cash[0] >= self.build_cost(k, 0) {
                    self.cash[0] -= self.build_cost(k, 0);
                    self.add_b(k, 0, rx, ry, false);
                }
            }
            41 => {
                self.place_line(BT::Wall, rx, ry, rx + 200.0, ry);
            }
            42 => {
                // money rain so the expensive stuff gets exercised too
                self.cash[0] += gen_range(1000.0, 400000.0);
                self.stock.iter_mut().for_each(|s| *s += 50.0);
            }
            43 | 44 => {
                // meet somebody within reach
                let v: Vec<usize> = (0..self.folk.people.len()).filter(|&i| self.can_meet(i)).collect();
                if !v.is_empty() {
                    self.talk_to(v[gen_range(0, v.len())]);
                }
            }
            45 => {
                if self.decision.is_some() {
                    self.decide(gen_range(0, 6));
                }
            }
            _ => {
                let ids: Vec<u32> = self.ents.iter().filter(|e| e.f == 0 && !e.is_b()).map(|e| e.id).take(12).collect();
                for u in ids {
                    if let Some(e) = self.get_mut(u) {
                        e.order = Order::AMove(rx, ry);
                    }
                }
            }
        }
        // drain what the UI would show
        self.v8.cines.clear();
        self.v9.talks.clear();
        self.sounds.clear();
    }
}

// ---------- saving (see save.rs) ----------
save_enum!(Who { Guide = 0, Boss(a) = 1, Ceo = 2 });
save_struct!(Talk { who, text, ttl });
save_struct!(Job { kind, target, start, reward, t, len });
save_struct!(V9 { act, goals, perk_inc, perk_dmg, perk_hp, taken, job, job_t, jobs_done, talks, mkt_on, px, fair, phist, held, paid, tick_t, div_t, tip_t, tip, ships_seen, quips, demo });
