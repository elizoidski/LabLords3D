//! v8: placement snapping, and the rest of the v8 systems.
use super::*;

impl Game {
    /// Where a building goes when you point at (wx, wy). With the build lock on it snaps to a 20 px
    /// grid and lines up with your nearby buildings, edge to edge, so rows and blocks come out straight.
    pub fn snap_place(&self, k: BT, wx: f32, wy: f32, lock: bool) -> (f32, f32) {
        if !lock {
            return ((wx / 10.0).round() * 10.0, (wy / 10.0).round() * 10.0);
        }
        let h = k.d().s / 2.0;
        let (mut x, mut y) = ((wx / 20.0).round() * 20.0, (wy / 20.0).round() * 20.0);
        let (mut bx, mut by) = (22.0f32, 22.0f32);
        let (mut sx, mut sy) = (x, y);
        for e in self.ents.iter().filter(|e| e.f == 0 && e.is_b() && (e.x - wx).abs() < 300.0 && (e.y - wy).abs() < 300.0) {
            let gap = e.rad() + h + 10.0;
            for cx in [e.x, e.x - gap, e.x + gap] {
                let d = (cx - wx).abs();
                if d < bx {
                    bx = d;
                    sx = cx;
                }
            }
            for cy in [e.y, e.y - gap, e.y + gap] {
                let d = (cy - wy).abs();
                if d < by {
                    by = d;
                    sy = cy;
                }
            }
        }
        if bx < 22.0 {
            x = sx;
        }
        if by < 22.0 {
            y = sy;
        }
        (x.round(), y.round())
    }
}

/// Everything v8 adds to the game state.
#[derive(Default, Clone)]
pub struct V8 {
    /// street price momentum per product
    pub mvel: Vec<f32>,
    /// street price history per product (one sample every 8 s, last 40)
    pub mhist: Vec<Vec<f32>>,
    pub shock_t: f32,
    /// arms grades you've issued (bits of GRADES)
    pub grades: u8,
    /// how many arms shipments each gang has bought from you (makes them hit harder)
    pub armed: [u8; NF],
    /// unlock cinematics waiting to play: (title, subtitle, color)
    pub reveals: Vec<(String, String, u32)>,
    /// cinematics waiting for the screen
    pub cines: Vec<Cine>,
    /// one-time unlock moments already shown (bits)
    pub shown: u32,
    /// highest Compound level already celebrated
    pub hq_seen: u8,
    /// cooldown on each gang before you can work them again
    pub rcd: [f32; NF],
    /// what happened in your dealings with each gang, newest last
    pub rlog: Vec<(usize, String, bool)>,
    /// mix lab picks: (a, b, cut, finish, name seed)
    pub mix_pick: (usize, usize, u8, u8, u32),
    pub mixed_n: u32,
    /// game time of the last raid cinematic (so they don't play back to back)
    pub raid_cine_t: f32,
}

/// A cinematic moment the game wants shown.
#[derive(Clone, Debug)]
pub struct Cine {
    /// 0 raid incoming, 1 rival boss takedown, 2 unlock
    pub kind: u8,
    pub f: usize,
    pub x: f32,
    pub y: f32,
    pub title: String,
    pub sub: String,
    pub col: u32,
}

pub const SHOWN_NUKE: u32 = 1;
pub const SHOWN_MIXER: u32 = 2;
pub const SHOWN_HALFWAY: u32 = 4;

/// Ways to work a rival gang: (name, what it does)
pub const RIVAL_ACTS: [(&str, &str); 6] = [
    ("Sit-down", "Meet their boss face to face. Builds trust, sometimes they hand you a gift."),
    ("Shake down", "Demand protection money. Odds depend on who's stronger. Fail and they come for you."),
    ("Frame", "Plant evidence and tip the cops. A police raid hits their base."),
    ("Poach crew", "Pay some of their crew to switch sides and walk over to you."),
    ("Backstab", "Allies only. Strike from inside: their base is wrecked, crew defect, the alliance is over."),
    ("Ultimatum", "Surrender or die. If you're 2.5x stronger they fold and you take everything."),
];

impl Game {
    pub(super) fn step_v8(&mut self, dt: f32) {
        for f in 0..NF {
            self.v8.rcd[f] = (self.v8.rcd[f] - dt).max(0.0);
        }
        // unlock moments
        for (t, s, c) in std::mem::take(&mut self.v8.reveals) {
            self.reveal(&t, &s, c);
        }
        if self.v8.shown & SHOWN_NUKE == 0 && self.cash[0] >= NUKE_COST {
            self.v8.shown |= SHOWN_NUKE;
            self.reveal("THE NUKE", "You hit $10,000,000. A nuke is for sale in Empire > Ops. One launch flattens most of a rival's base.", 0xff4030);
        }
        if self.v8.shown & SHOWN_MIXER == 0 && self.ents.iter().any(|e| e.f == 0 && e.done && e.is(BT::Mixer)) {
            self.v8.shown |= SHOWN_MIXER;
            self.reveal("MIX LAB ONLINE", "Invent your own street variants in Empire > Mix Lab: pick two products, a cut and a finish. Nobody has ever sold what you make.", 0xb05aff);
        }
        let hq = self.hq_lvl(0);
        if hq > self.v8.hq_seen {
            if self.v8.hq_seen > 0 && hq <= 5 {
                let labs: Vec<&str> = (0..ARMS0).filter(|&i| LABS[i].req == hq).map(|i| LABS[i].name).collect();
                if !labs.is_empty() {
                    self.reveal(&format!("TIER {} UNLOCKED", hq), &format!("Compound level {}. New labs: {}.", hq, labs.join(", ")), 0x8dff5a);
                }
            } else if self.v8.hq_seen > 0 && hq % 5 == 0 {
                self.reveal(&format!("COMPOUND LEVEL {}", hq), "Your Compound towers over the block. Everything around it hits harder and earns more.", 0x8dff5a);
            }
            self.v8.hq_seen = hq;
        }
        let left = (1..NG).filter(|&f| self.alive[f]).count();
        if left <= (NG - 1) / 2 && self.v8.shown & SHOWN_HALFWAY == 0 {
            self.v8.shown |= SHOWN_HALFWAY;
            self.reveal("HALF THE CITY", &format!("Only {} gangs still stand between you and the whole map. Allies count: they have to go too.", left), 0xffd84a);
        }
        // the goal: every gang gone, allies included
        if self.over == 0 && self.alive[0] && left == 0 && self.v8.cines.is_empty() {
            self.over = 1;
        }
    }

    // ---------- cinematics ----------
    pub fn reveal(&mut self, title: &str, sub: &str, col: u32) {
        self.v8.cines.push(Cine { kind: 2, f: 0, x: 0.0, y: 0.0, title: title.into(), sub: sub.into(), col });
    }
    pub fn cine_raid(&mut self, f: usize, x: f32, y: f32, n: usize, dir: &str) {
        // one every couple of minutes at most; the alarm and the music still fire for every raid
        if self.v8.raid_cine_t > 0.0 && self.t - self.v8.raid_cine_t < 120.0 {
            return;
        }
        self.v8.raid_cine_t = self.t;
        self.lead_say("raid");
        // a raid jumps the queue
        self.v8.cines.retain(|c| c.kind != 0);
        self.v8.cines.insert(0, Cine { kind: 0, f, x, y, title: fname(f).to_uppercase(), sub: format!("{} crew coming from the {}", n, dir), col: 0 });
    }
    pub fn cine_takedown(&mut self, f: usize, how: &str) {
        self.v9.taken += 1;
        self.lead_say("win");
        let (x, y) = HOMES[f];
        self.v8.cines.push(Cine { kind: 1, f, x, y, title: format!("{} IS FINISHED", fname(f).to_uppercase()), sub: how.into(), col: 0 });
    }

    // ---------- the goal ----------
    /// (gangs left, of them allied)
    pub fn goal_left(&self) -> (usize, usize) {
        let left: Vec<usize> = (1..NG).filter(|&f| self.alive[f]).collect();
        (left.len(), left.iter().filter(|&&f| self.ally[0][f]).count())
    }

    // ---------- custom variants ----------
    /// Products you can feed a Mixing lab: what your labs make, plus blends you know.
    pub fn mix_inputs(&self) -> Vec<usize> {
        let mut v: Vec<usize> = (0..ARMS0).filter(|&i| self.ents.iter().any(|e| e.f == 0 && e.is(BT::Lab(i as u8))) || self.stock[i] >= 1.0).collect();
        v.extend((0..BLENDS.len()).filter(|&i| self.blends[i]).map(|i| LABS.len() + i));
        v
    }
    pub fn mix_name(&self, seed: u32, fin: u8) -> String {
        let a = MIX_WORDS[(seed as usize * 7 + 3) % MIX_WORDS.len()];
        let mut b = MIX_WORDS[(seed as usize * 13 + 11) % MIX_WORDS.len()];
        if a == b {
            b = MIX_WORDS[(seed as usize + 1) % MIX_WORDS.len()];
        }
        let w = FINISHES[fin as usize % FINISHES.len()].4;
        match seed % 3 {
            0 => format!("{} {}", a, b),
            1 => format!("{} {}", a, w),
            _ => format!("{} {} {}", a, b, w),
        }
    }
    pub fn mix_preview(&self, a: usize, b: usize, cut: u8, fin: u8) -> (f32, f32, f32) {
        let (cp, cs) = (CUTS[cut as usize].1, CUTS[cut as usize].2);
        let (fp, fs, fc) = (FINISHES[fin as usize].1, FINISHES[fin as usize].2, FINISHES[fin as usize].3);
        // mixing two different things is worth more than doubling up
        let mult = if a == b { 1.3 } else { 1.9 } * cp * fp;
        let price = (prod_price(a) + prod_price(b)) * mult;
        let cost = ((prod_price(a) + prod_price(b)) * 260.0 * fc * (1.0 + 0.4 * self.v8.mixed_n as f32) / 500.0).round() * 500.0 + 5000.0;
        (mult, price, cost.max(5000.0) * cs.max(0.0) / cs.max(0.01) * (cp * fp).sqrt())
    }
    pub fn can_invent(&self) -> Result<usize, String> {
        if !self.ents.iter().any(|e| e.f == 0 && e.done && e.is(BT::Mixer)) {
            return Err("Build a Mixing lab first".into());
        }
        let Some(slot) = (0..NCUST).find(|&k| custom(k).is_none()) else { return Err("All 8 variant slots used".into()) };
        let (a, b, cut, fin, _) = self.v8.mix_pick;
        let ins = self.mix_inputs();
        if !ins.contains(&a) || !ins.contains(&b) {
            return Err("Pick two products you make".into());
        }
        let (_, _, cost) = self.mix_preview(a, b, cut, fin);
        if self.cash[0] < cost {
            return Err(format!("Need ${}", cost as i64));
        }
        Ok(slot)
    }
    /// Invent a new variant from the current picks. Game-abstract: it's just two products and two style choices.
    pub fn invent(&mut self) -> bool {
        let Ok(slot) = self.can_invent() else { return false };
        let (a, b, cut, fin, seed) = self.v8.mix_pick;
        let (mult, price, cost) = self.mix_preview(a, b, cut, fin);
        let name: &'static str = Box::leak(self.mix_name(seed, fin).into_boxed_str());
        let (ca, cb) = (prod_color(a), prod_color(b));
        let color = Color::new((ca.r + cb.r) * 0.5 + 0.1, (ca.g + cb.g) * 0.5, (ca.b + cb.b) * 0.5 + 0.1, 1.0);
        let speed = CUTS[cut as usize].2 * FINISHES[fin as usize].2;
        set_custom(slot, Some(Custom { name, a, b, cut, fin, mult, speed, color }));
        self.cash[0] -= cost;
        self.v8.mixed_n += 1;
        self.v8.mix_pick.4 = self.v8.mix_pick.4.wrapping_mul(31).wrapping_add(17);
        let i = NBASE + slot;
        self.market[i] = 1.25;
        self.add_xp(250.0);
        self.reveal(&format!("NEW VARIANT: {}", name.to_uppercase()), &format!("{} + {}, {} cut, {}. Sells for about ${:.0} a unit. Set a Mixing lab to it ([ / ]).", prod_name(a), prod_name(b), CUTS[cut as usize].0.to_lowercase(), FINISHES[fin as usize].0.to_lowercase(), price), (color.r.min(1.0) * 255.0) as u32 * 65536 + (color.g.min(1.0) * 255.0) as u32 * 256 + (color.b.min(1.0) * 255.0) as u32);
        self.news(&format!("A new product called {} just hit the street. Nobody knows who makes it.", name));
        true
    }
    /// What a Mixing lab recipe turns into: (input a, input b, output product, speed).
    pub fn recipe_io(&self, r: usize) -> Option<(usize, usize, usize, f32)> {
        if r < BLENDS.len() {
            self.blends[r].then(|| (BLENDS[r].a, BLENDS[r].b, LABS.len() + r, 1.0))
        } else if r < BLENDS.len() + NCUST {
            custom(r - BLENDS.len()).map(|c| (c.a, c.b, NBASE + r - BLENDS.len(), c.speed))
        } else {
            None
        }
    }
    /// Every mixed product you can sell (blends and your own variants).
    pub fn mixed_known(&self) -> Vec<usize> {
        let mut v: Vec<usize> = (0..BLENDS.len()).filter(|&i| self.blends[i]).map(|i| i + LABS.len()).collect();
        v.extend((0..NCUST).filter(|&k| custom(k).is_some()).map(|k| NBASE + k));
        v
    }

    // ---------- working rival gangs ----------
    /// Total fighting strength of a faction.
    pub fn fpow(&self, f: usize) -> f32 {
        self.ents.iter().filter(|e| e.f == f && e.hp > 0.0).map(|e| Game::power(e, self.dmg_mult[f])).sum::<f32>().max(1.0)
    }
    pub fn rival_cost(&self, f: usize, k: usize) -> f32 {
        let l = self.hq_lvl(f).max(1) as f32;
        match k {
            0 => 1500.0 * l,
            1 => 0.0,
            2 => 4000.0 * l,
            3 => 2500.0 * l,
            4 => 8000.0 * l,
            _ => 20000.0 * l,
        }
    }
    pub fn rival_ok(&self, f: usize, k: usize) -> Result<(), String> {
        if f == 0 || f >= NG || !self.alive[f] {
            return Err("Gone".into());
        }
        if self.v8.rcd[f] > 0.0 {
            return Err(format!("Wait {}s", self.v8.rcd[f].ceil()));
        }
        let ally = self.ally[0][f];
        match k {
            1 | 2 | 3 if ally => return Err("Allied".into()),
            2 if self.precinct().is_none() => return Err("No police".into()),
            4 if !ally => return Err("Allies only".into()),
            5 if ally => return Err("Backstab first".into()),
            5 => {
                let r = self.fpow(0) / self.fpow(f);
                if r < 2.5 {
                    return Err(format!("You're {:.1}x, need 2.5x", r));
                }
            }
            _ => {}
        }
        if self.cash[0] < self.rival_cost(f, k) {
            return Err(format!("Need ${}", self.rival_cost(f, k) as i64));
        }
        Ok(())
    }
    fn rlog(&mut self, f: usize, s: String, good: bool) {
        self.toast(&s, !good);
        // v9: the boss says their piece to your face
        if let (Some(a), Some(b)) = (s.find('"'), s.rfind('"')) {
            if b > a + 1 {
                let line = s[a + 1..b].to_string();
                self.say(Who::Boss(f), &line);
            }
        }
        self.v8.rlog.push((f, s, good));
        if self.v8.rlog.len() > 8 {
            self.v8.rlog.remove(0);
        }
    }
    pub fn rival_act(&mut self, f: usize, k: usize) -> bool {
        if self.rival_ok(f, k).is_err() {
            return false;
        }
        let cost = self.rival_cost(f, k);
        self.cash[0] -= cost;
        self.v8.rcd[f] = 45.0;
        let n = fname(f);
        let roll = gen_range(0.0, 1.0);
        match k {
            0 => {
                let up = gen_range(12.0, 25.0);
                self.att[f] = (self.att[f] + up).min(100.0);
                if roll < 0.3 {
                    let gift = (1200.0 * self.hq_lvl(f).max(1) as f32 / 100.0).round() * 100.0;
                    self.earn(gift);
                    self.rlog(f, format!("{}'s boss poured the drinks: \"Here's ${} for your trouble. We're good.\"", n, gift as i64), true);
                } else if roll < 0.45 {
                    let foe = (1..NG).filter(|&o| o != f && self.alive[o] && !self.ally[0][o]).max_by(|&a, &b| self.att[f].partial_cmp(&self.att[b]).unwrap_or(std::cmp::Ordering::Equal).reverse().then(a.cmp(&b)));
                    if let Some(o) = foe {
                        self.pings.push((HOMES[o].0, HOMES[o].1, 0.0));
                        self.rlog(f, format!("{} slid a map across the table: \"{} keeps its cash right here.\" (pinged on the map)", n, fname(o)), true);
                    } else {
                        self.rlog(f, format!("The sit-down with {} went well. Trust is up.", n), true);
                    }
                } else {
                    self.rlog(f, format!("The sit-down with {} went well. \"Keep your people off our blocks and we'll talk business.\"", n), true);
                }
                self.add_xp(40.0);
            }
            1 => {
                let odds = (self.fpow(0) / (self.fpow(0) + self.fpow(f)) * 1.2).clamp(0.1, 0.9);
                if roll < odds {
                    let take = (self.cash[f] * 0.25).max(500.0).min(200000.0).round();
                    self.cash[f] = (self.cash[f] - take).max(0.0);
                    self.earn(take);
                    self.att[f] = (self.att[f] - 15.0).max(-100.0);
                    self.rlog(f, format!("{} paid up: ${}. \"This isn't over.\"", n, take as i64), true);
                    self.add_xp(80.0);
                } else {
                    self.att[f] = (self.att[f] - 35.0).max(-100.0);
                    self.ai[f].nw = self.ai[f].nw.min(self.t + 20.0);
                    self.rlog(f, format!("{} laughed you out of the room: \"You want protection? You're going to need it.\" Expect a raid.", n), false);
                }
            }
            2 => {
                self.police_raid(f);
                self.add_heat(5.0);
                if roll < 0.25 {
                    self.att[f] = (self.att[f] - 40.0).max(-100.0);
                    self.rlog(f, format!("Police are raiding {}, but they know it was you. \"Rat.\"", n), false);
                } else {
                    self.rlog(f, format!("Police are kicking in {}'s doors. Nobody knows who made the call.", n), true);
                }
            }
            3 => {
                if roll < 0.7 {
                    let want = 3 + self.hq_lvl(f) as usize / 2;
                    let ids: Vec<u32> = self.ents.iter().filter(|e| e.f == f && !e.is_b() && e.hp > 0.0).map(|e| e.id).take(want).collect();
                    let (hx, hy) = HOMES[0];
                    for id in &ids {
                        if let Some(u) = self.get_mut(*id) {
                            u.f = 0;
                            u.role = Role::Guard;
                            u.tg = 0;
                            u.order = Order::Move(hx + gen_range(-150.0, 150.0), hy + gen_range(120.0, 260.0));
                        }
                    }
                    self.att[f] = (self.att[f] - 10.0).max(-100.0);
                    self.rlog(f, format!("{} of {}'s crew took your money and are walking over to your Compound.", ids.len(), n), true);
                } else {
                    self.att[f] = (self.att[f] - 25.0).max(-100.0);
                    self.rlog(f, format!("{}'s crew took your money to their boss. Now they're angry.", n), false);
                }
            }
            4 => {
                self.set_ally(0, f, false);
                self.att[f] = -100.0;
                let (hx, hy) = HOMES[f];
                for e in self.ents.iter_mut().filter(|e| e.f == f && e.is_b() && (e.x - hx).hypot(e.y - hy) < 1800.0) {
                    e.hp = (e.hp - e.mhp * 0.4).max(e.mhp * 0.05);
                }
                let ids: Vec<u32> = self.ents.iter().filter(|e| e.f == f && !e.is_b() && e.hp > 0.0).map(|e| e.id).collect();
                let mut flipped = 0;
                for (j, id) in ids.iter().enumerate() {
                    if j % 5 < 2 {
                        if let Some(u) = self.get_mut(*id) {
                            u.f = 0;
                            u.role = Role::Guard;
                            u.tg = 0;
                            u.order = Order::None;
                            flipped += 1;
                        }
                    }
                }
                self.ai[f].phase = 0;
                self.boss_back[f] = 60.0;
                self.shake = 1.0;
                self.fx.push(Fx::new(FxK::Ring, hx, hy, 2.0, 0.0, c(0xff3030)));
                self.rlog(f, format!("You backstabbed {}. {} of their crew are yours and their base is burning.", n, flipped), true);
                self.news(&format!("{} was betrayed by its own ally. The whole city is talking.", n));
                for o in 1..NG {
                    if o != f && self.alive[o] && self.ally[0][o] {
                        self.att[o] = (self.att[o] - 25.0).max(-100.0);
                    }
                }
                self.cine_backstab(f, flipped);
                self.add_xp(300.0);
            }
            _ => {
                self.rlog(f, format!("{} folded: \"Fine. It's yours. All of it.\"", n), true);
                self.cine_takedown(f, "They took your ultimatum. Their boss is dead, and their compound, crew and turf are yours.");
                self.eliminate(f, Some(0));
                // the surrendered crew join you
                self.add_xp(500.0);
            }
        }
        self.sfx(Sfx::Done);
        true
    }
    fn cine_backstab(&mut self, f: usize, n: usize) {
        let (x, y) = HOMES[f];
        self.v8.cines.push(Cine { kind: 2, f, x, y, title: "BACKSTAB".into(), sub: format!("You turned on {}. {} of their crew switched sides and their base is in flames.", fname(f), n), col: 0xff3030 });
    }

    // ---------- arms ----------
    pub fn arms_dmg(&self, f: usize) -> f32 {
        if f == 0 {
            (0..GRADES.len()).filter(|&k| self.v8.grades & (1 << k) != 0).map(|k| GRADES[k].dmg).product()
        } else {
            1.0 + 0.06 * self.v8.armed[f].min(8) as f32
        }
    }
    pub fn arms_hp(&self, f: usize) -> f32 {
        if f == 0 { (0..GRADES.len()).filter(|&k| self.v8.grades & (1 << k) != 0).map(|k| GRADES[k].hp).product() } else { 1.0 }
    }
    pub fn can_issue(&self, k: usize) -> Result<(), String> {
        let gr = &GRADES[k];
        if self.v8.grades & (1 << k) != 0 {
            return Err("Issued".into());
        }
        if k > 0 && self.v8.grades & (1 << (k - 1)) == 0 {
            return Err(format!("Issue {} first", GRADES[k - 1].name));
        }
        if self.stock[ARMS0 + gr.crate_i] < gr.crates {
            return Err(format!("Need {} {}", gr.crates as i32, prod_name(ARMS0 + gr.crate_i)));
        }
        if self.cash[0] < gr.cash {
            return Err(format!("Need ${}", gr.cash as i64));
        }
        Ok(())
    }
    /// Hand a grade of gear to the whole crew: crates plus cash, for a permanent boost.
    pub fn issue_grade(&mut self, k: usize) -> bool {
        if self.can_issue(k).is_err() {
            return false;
        }
        let gr = &GRADES[k];
        self.stock[ARMS0 + gr.crate_i] -= gr.crates;
        self.cash[0] -= gr.cash;
        let hp = gr.hp;
        self.v8.grades |= 1 << k;
        if hp > 1.0 {
            for u in self.ents.iter_mut().filter(|e| e.f == 0 && !e.is_b()) {
                u.mhp *= hp;
                u.hp *= hp;
            }
        }
        self.update_mods();
        self.v8.reveals.push((format!("{} UNLOCKED", GRADES[k].name.to_uppercase()), GRADES[k].desc.to_string(), 0xff8a3a));
        self.add_xp(300.0 + 300.0 * k as f32);
        self.shake = 0.7;
        true
    }
    /// What a gang pays for a shipment of 40 crates of kind `n`.
    pub fn arms_sale_price(&self, f: usize, n: usize) -> f32 {
        (40.0 * prod_price(ARMS0 + n) * 7.0 * self.market[ARMS0 + n] * (1.0 + 0.15 * self.area_rich[f]) / 100.0).round() * 100.0
    }
    /// Sell a shipment to a gang: big money and goodwill, but they hit harder afterwards.
    pub fn sell_arms(&mut self, f: usize, n: usize) -> bool {
        if !self.alive[f] || self.stock[ARMS0 + n] < 40.0 || self.att[f] < -50.0 {
            return false;
        }
        let p = self.arms_sale_price(f, n);
        self.stock[ARMS0 + n] -= 40.0;
        self.earn(p);
        self.v8.armed[f] = self.v8.armed[f].saturating_add(1);
        self.att[f] = (self.att[f] + 12.0).min(100.0);
        self.add_heat(4.0);
        self.toast(&format!("Sold 40 {} to {} for ${}. They hit harder now.", prod_name(ARMS0 + n), fname(f), p as i64), false);
        self.news(&format!("{} is suddenly very well armed.", fname(f)));
        self.sfx(Sfx::Cash);
        true
    }

    /// Street prices wander with momentum, and now and then a shock moves one hard.
    pub(super) fn step_market(&mut self) {
        let n = self.market.len();
        if self.v8.mvel.len() != n {
            self.v8.mvel = vec![0.0; n];
            self.v8.mhist = vec![vec![]; n];
            self.v8.shock_t = 60.0;
        }
        for i in 0..n {
            let m = self.market[i];
            let v = (self.v8.mvel[i] * 0.85 + gen_range(-0.035, 0.035) - (m - 1.0) * 0.025).clamp(-0.15, 0.15);
            self.v8.mvel[i] = v;
            self.market[i] = (m + v).clamp(0.45, 2.4);
            let h = &mut self.v8.mhist[i];
            h.push(self.market[i]);
            if h.len() > 40 {
                h.remove(0);
            }
        }
        self.v8.shock_t -= 8.0;
        if self.v8.shock_t <= 0.0 {
            self.v8.shock_t = gen_range(50.0, 100.0);
            // shocks hit things people actually stock
            let pool: Vec<usize> = (0..n).filter(|&i| self.stock[i] >= 1.0 || (i < LABS.len() && self.ents.iter().any(|e| e.f == 0 && e.is(BT::Lab(i as u8))))).collect();
            let pool = if pool.is_empty() { (0..9).collect() } else { pool };
            let i = pool[gen_range(0, pool.len())];
            let up = gen_range(0.0, 1.0) < 0.5;
            let why_up = ["a big bust upstate dried up supply", "a festival is in town", "a rival's shipment got seized", "the clubs can't get enough"];
            let why_dn = ["a flood of cheap product hit the street", "a crackdown scared buyers off", "a rival is dumping stock", "word is a bad batch is going around"];
            if up {
                self.market[i] = (self.market[i] * 1.45).min(2.4);
                self.v8.mvel[i] = 0.06;
                self.news(&format!("{} prices spike: {}.", prod_name(i), why_up[gen_range(0, why_up.len())]));
            } else {
                self.market[i] = (self.market[i] * 0.65).max(0.45);
                self.v8.mvel[i] = -0.05;
                self.news(&format!("{} prices crash: {}.", prod_name(i), why_dn[gen_range(0, why_dn.len())]));
            }
        }
    }
}

// ---------- saving (see save.rs) ----------
save_struct!(V8 { mvel, mhist, shock_t, grades, armed, reveals, cines, shown, hq_seen, rcd, rlog, mix_pick, mixed_n, raid_cine_t });
save_struct!(Cine { kind, f, x, y, title, sub, col });
