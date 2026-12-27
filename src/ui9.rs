//! v9 interface: talking heads (tutorial guide, gang bosses, the CEO), tutorial, control tips,
//! title screen with a live city behind it, acts and street jobs, stocks.
use super::*;
use crate::ui7::{epic_frame, fmt_k};

/// One step of the tutorial: what Skeeter says, and what you have to do (0 = just press Next).
pub struct TutStep {
    pub text: &'static str,
    pub done: &'static str,
    pub cond: u8,
}
pub const TUT: [TutStep; 10] = [
    TutStep { text: "Evening, boss. Name's Skeeter. Forty years I've walked these streets, and I know every crack in 'em. Let an old man show you around. All it'll cost you is a sandwich.", done: "", cond: 0 },
    TutStep { text: "First, look around. WASD or the arrow keys move the camera, mouse wheel zooms. Take your time. A city tells you things, if you let it.", done: "Beautiful, ain't she? I've slept in most of it.", cond: 1 },
    TutStep { text: "That's your crew. Left-click one to grab 'em, or drag a box for a bunch. Then RIGHT-click somewhere to send 'em. Treat 'em right and they'll walk through fire for you.", done: "See that? They listen. Took me forty years to learn that trick, and I still ain't got it.", cond: 2 },
    TutStep { text: "Money comes from labs. Pick one in the build tabs on the right (or press 1) and click inside your green land. Start with weed. Small and steady. The ones who start big end up sleeping next to me.", done: "Your first lab. I've seen empires start with less.", cond: 3 },
    TutStep { text: "You can only build on land you own, the green squares. Need more? Press L, or the Land button up top, and click a block touching yours. Or just try to build past the edge and I'll buy it for you. With YOUR money.", done: "Real estate! My last landlord was a dumpster. Fair man. Very quiet.", cond: 4 },
    TutStep { text: "Click your Crew house and train some muscle with the number keys. Cops, rivals, my cousin Dale, sooner or later everybody comes knocking.", done: "Fresh recruits. Learn their names, boss. It matters more than you'd think.", cond: 5 },
    TutStep { text: "Press G for the Empire. Deals, fronts to wash your money, other gangs, the stock market later... Deals pay big. And when a buyer haggles, let 'em talk first. Silence costs nothing.", done: "Look at all them tabs. Like a menu. Been a while since I've seen a menu.", cond: 6 },
    TutStep { text: "Q is your boss's special move, E throws a laced bomb from your Compound. Space finds your boss, H takes you home, F1 lists every key. I wrote 'em on my arm once, but it rained.", done: "", cond: 0 },
    TutStep { text: "Up top-left you've got your Act and a street job. Finish goals, get paid, get stronger. One step at a time. That's how you cross a city, and that's how you take one.", done: "", cond: 0 },
    TutStep { text: "In the end, you own the WHOLE city, or it owns you. Every gang. Even your friends, eventually. Cold, I know. I'll be around, boss. Behind the laundromat, where it's warm.", done: "", cond: 0 },
];

pub const TIPS: [(&str, &str); 17] = [
    ("sel_b", "Building picked: U upgrades, R repairs, Delete sells. Shift+U upgrades every one of that type."),
    ("sel_u", "Crew picked: right-click to move or attack. T holds position, V retreats to heal, Alt+right-click just walks."),
    ("place", "Placing: Shift+click to place several. B toggles the build grid. Right-click or Esc cancels."),
    ("raid", "Raid coming! C grabs all your crew, right-click the raiders. E throws a laced bomb from your Compound."),
    ("land", "Land mode: click a block touching yours to buy it. Gold blocks are rich: labs there earn more."),
    ("panel", "Empire panel: number keys switch tabs. Esc or G closes it."),
    ("delete", "Deleting: a box or a click marks buildings, Shift+drag unmarks. Then press Delete twice, or use the red button."),
    ("mixer", "Mixing lab: [ and ] change what it mixes. Invent your own in Empire > Mix Lab."),
    ("idle", if WEB { "Press . to grab your idle crew, or Alt+1..0 to save a group and Shift+1..0 to recall it." } else { "Press . to grab your idle crew, or Ctrl+1..0 to save a group and Shift+1..0 to recall it." }),
    ("cam", "H jumps home, F centers on what you picked, Space finds your boss. Wheel or Z/X to zoom."),
    ("deal", "Got stock piling up? Empire > Deals turns it into cash. Haggle with the boss for more."),
    ("dirty", "Dirty money needs washing: buy a front (Empire > Fronts) so you can spend it."),
    ("heat", "Heat over 30% brings police raids. Bribe them in Empire > Police or wait it out."),
    ("job", "Street jobs (top left) pay a bonus if you finish them before the clock runs out."),
    ("walls", "Walls and spike strips: drag while placing to lay a whole line."),
    ("fuse", "Two matching defenses side by side? Select one and press K to fuse them."),
    ("stocks", "Empire > Stocks: buy low, sell high, and listen when Rex calls with a tip."),
];

impl App {
    /// The dialogue box rect along the bottom of the map.
    pub fn talk_rect(&self, h: f32) -> Rect {
        let (sw, sh) = (screen_width(), screen_height());
        if touch::on() {
            return self.phone_talk();
        }
        let x0 = mini_w() + 26.0;
        let x1 = sw - self.side_w() - 12.0;
        Rect::new(x0, sh - h - 10.0, (x1 - x0).max(300.0), h)
    }
    /// Where the speaker's portrait goes for a dialogue box: bottom left, taller than the box.
    pub fn talk_face(r: Rect) -> Rect {
        if touch::on() {
            // (smaller where the box is narrow)
            let w = if r.w < 480.0 { 56.0 } else { 76.0 };
            return Rect::new(r.x + 8.0, r.y + r.h - 8.0 - w * 1.25, w, w * 1.25);
        }
        let w = (r.w * 0.3).clamp(110.0, 236.0).min((screen_height() - 120.0) * 0.4);
        Rect::new(r.x + 10.0, r.y + r.h - 10.0 - w * 1.25, w, w * 1.25)
    }
    /// Is a window up that dialogue should wait behind? (the Empire, the full map, the pause menu)
    pub fn covered(&self) -> bool {
        self.help || self.panel.is_some() || self.hud.map || self.paused
    }
    /// Is the dialogue box under the mouse? (so clicks on it don't hit the map)
    pub fn talk_open(&self) -> Option<Rect> {
        let g = self.g.as_ref()?;
        if self.state != State::Play || self.covered() {
            return None;
        }
        if self.tut.is_some() || !g.v9.talks.is_empty() {
            Some(self.talk_rect(150.0))
        } else {
            None
        }
    }

    /// Draw a talking head with typed-out text. Returns the y under the text.
    fn talk_box(&mut self, r: Rect, who: Who, text: &str, age: f32, accent: Color) -> f32 {
        theme::panel(r);
        theme::edge(r, theme::RAD, 1.0, rgba(accent, 0.5));
        let shown = ((age * 70.0) as usize).min(text.len());
        self.voice.dialogue(who, text, age);
        let talking = shown < text.len() || self.voice.talking();
        // a big portrait standing up out of the box
        let p = Self::talk_face(r);
        portraits::portrait(who.into(), p.x, p.y, p.w, self.t, talking, 1.0);
        let tx = p.right() + 16.0;
        let tw = r.right() - tx - 12.0;
        let name = who_name(who);
        let phone = touch::on();
        let mut ns = if phone { 15 } else { 17u16 };
        while ns > if phone { 9 } else { 12 } && self.ui.measure_title(&name, ns) > tw - if phone { 170.0 } else { 0.0 } {
            ns -= 1;
        }
        self.ui.title(&name, tx, r.y + 26.0, ns, accent);
        // cut at a char boundary
        let mut cut = shown;
        while cut > 0 && !text.is_char_boundary(cut) {
            cut -= 1;
        }
        if phone {
            let size = [16u16, 14, 13].into_iter().find(|s| self.ui.lines(text, tw, *s) as f32 * *s as f32 * 1.25 < r.h - 48.0).unwrap_or(12);
            return self.ui.wrap(&text[..cut], tx, r.y + 51.0, tw, size, INK);
        }
        // smaller type when it would run into the buttons
        let size = if self.ui.lines(text, tw, 17) > 3 { 15 } else { 17 };
        self.ui.wrap(&text[..cut], tx, r.y + 49.0, tw, size, INK)
    }

    // ---------- tutorial ----------
    pub fn tut_start(&mut self) {
        self.tut = Some(0);
        self.tut_age = 0.0;
        self.tut_done_t = -1.0;
        self.tut_mark();
    }
    pub fn tut_mark(&mut self) {
        let Some(g) = self.g.as_ref() else { return };
        let labs = g.ents.iter().filter(|e| e.f == 0 && e.bt().map(|b| b.is_lab()).unwrap_or(false)).count();
        self.tut_base = (self.cx, self.cy, self.z, labs as i32, g.land_bought as i32, g.st.trained, self.cmds);
    }
    fn tut_cond(&self, k: u8) -> bool {
        let Some(g) = self.g.as_ref() else { return false };
        let (cx, cy, z, labs, land, trained, cmds) = self.tut_base;
        match k {
            1 => (self.cx - cx).hypot(self.cy - cy) > 350.0 || (self.z - z).abs() > 0.25,
            2 => self.cmds > cmds,
            3 => g.ents.iter().filter(|e| e.f == 0 && e.bt().map(|b| b.is_lab()).unwrap_or(false)).count() as i32 > labs,
            4 => g.land_bought as i32 > land,
            5 => g.st.trained > trained,
            6 => self.panel.is_some(),
            _ => false,
        }
    }
    /// Advance and draw the tutorial. Called after the HUD.
    pub fn draw_tutorial(&mut self, dt: f32) {
        let Some(i) = self.tut else { return };
        if i >= TUT.len() {
            self.tut = None;
            return;
        }
        // a window covers the bottom: wait, but count opening the Empire
        if self.covered() {
            if self.panel.is_some() && TUT[i].cond == 6 && self.tut_done_t < 0.0 {
                self.tut_done_t = 0.0;
                self.play(Sfx::Done);
            }
            return;
        }
        self.tut_age += dt;
        let step = &TUT[i];
        if step.cond > 0 && self.tut_done_t < 0.0 && self.tut_cond(step.cond) {
            self.tut_done_t = 0.0;
            self.play(Sfx::Done);
        }
        let done = self.tut_done_t >= 0.0;
        if done {
            self.tut_done_t += dt;
        }
        let r = self.talk_rect(150.0);
        let text = if done && !step.done.is_empty() { step.done } else { phone::TUT.iter().find(|t| touch::on() && t.0 == i).map_or(step.text, |t| t.1) };
        let age = if done { self.tut_done_t } else { self.tut_age };
        let accent = c(0xe0a030);
        self.talk_box(r, Who::Guide, text, age, accent);
        let phone = touch::on();
        // progress dots
        for k in 0..TUT.len() {
            draw_circle(r.x + r.w - 16.0 - (TUT.len() - 1 - k) as f32 * 12.0, if phone { r.y + r.h - 9.0 } else { r.y + 18.0 }, if phone { 2.5 } else { 3.5 }, if k < i { accent } else if k == i { WHITE } else { rgba(MUTED, 0.5) });
        }
        let mut next = false;
        // (on a phone the buttons are beside the name)
        let by = if phone { r.y + 5.0 } else { r.y + r.h - 40.0 };
        if step.cond > 0 && !done && !phone {
            self.ui.text_r("Do it to go on, or", r.x + r.w - 208.0, by + 20.0, 14, MUTED);
        }
        let narrow = phone && r.w < 480.0;
        let nl = if i + 1 == TUT.len() { "Got it" } else if done { "Next (Enter)" } else if step.cond > 0 { "Skip" } else { "Next (Enter)" };
        if self.ui.button(Rect::new(r.x + r.w - if narrow { 152.0 } else { 200.0 }, by, if narrow { 68.0 } else { 116.0 }, 30.0), nl, true, accent) || (is_key_pressed(KeyCode::Enter) && (done || step.cond == 0)) {
            next = true;
        }
        if self.ui.button(Rect::new(r.x + r.w - 78.0, by, 66.0, 30.0), "Close", true, rgba(MUTED, 0.3)) {
            self.tut = None;
            self.toast_tip(if touch::on() { "Tutorial closed. More > Help lists every move." } else { "Tutorial closed. F1 lists every key." });
            return;
        }
        if done && self.tut_done_t > 3.5 && !self.voice.talking() {
            next = true;
        }
        if next {
            self.tut = if i + 1 < TUT.len() { Some(i + 1) } else { None };
            self.tut_age = 0.0;
            self.tut_done_t = -1.0;
            self.tut_mark();
        }
    }

    /// Lines from the game: the CEO, bosses after a rival move, Skeeter's commentary.
    pub fn draw_talks(&mut self, dt: f32) {
        if self.tut.is_some() || self.cine.is_some() || self.covered() {
            return;
        }
        let Some(tk) = self.g.as_ref().and_then(|g| g.v9.talks.first().cloned()) else { return };
        if self.talk_new {
            self.talk_age = 0.0;
            self.talk_new = false;
            if tk.who == Who::Ceo {
                self.play(Sfx::Alarm);
            }
        }
        self.talk_age += dt;
        let r = self.talk_rect(150.0);
        let accent = match tk.who {
            Who::Guide => c(0xe0a030),
            Who::Ceo => c(0x5be0ff),
            Who::Boss(f) => FAC[f.min(NF - 1)].c,
        };
        if tk.who == Who::Ceo {
            // a phone call
            let ring = (self.t * 8.0).sin() > 0.0 && self.talk_age < 1.0;
            let l = if ring { "INCOMING CALL..." } else { "ON THE PHONE" };
            let lw = self.ui.measure(l, 14) + 16.0;
            let lx = Self::talk_face(r).right() + 12.0;
            theme::glass(Rect::new(lx, r.y - 30.0, lw + 20.0, 24.0), 12.0, 1.0);
            icon(Ic::Voice, lx + 14.0, r.y - 18.0, 13.0, accent);
            self.ui.text(l, lx + 26.0, r.y - 13.0, 13, accent);
        }
        self.talk_box(r, tk.who, &tk.text, self.talk_age, accent);
        let left = self.g.as_ref().map(|g| g.v9.talks.len()).unwrap_or(1);
        let lab = if left > 1 { "Next (Enter)" } else { "OK (Enter)" };
        let by = if touch::on() { r.y + 5.0 } else { r.y + r.h - 40.0 };
        let typed = self.talk_age * 70.0 >= tk.text.len() as f32;
        let mut go = self.ui.button(Rect::new(r.x + r.w - 140.0, by, 130.0, 30.0), lab, true, accent) || is_key_pressed(KeyCode::Enter);
        // lines nobody has to answer go away by themselves
        if typed && self.talk_age > tk.ttl + tk.text.len() as f32 / 70.0 && !self.voice.talking() {
            go = true;
        }
        if go {
            if !typed && is_key_pressed(KeyCode::Enter) {
                self.talk_age = 99.0;
                return;
            }
            if let Some(g) = self.g.as_mut() {
                if !g.v9.talks.is_empty() {
                    g.v9.talks.remove(0);
                }
            }
            self.talk_new = true;
        }
    }

    // ---------- negotiations, face to face ----------
    pub fn draw_haggle_talk(&mut self, d: &Decision, f: usize) {
        let (sw, sh) = (screen_width(), screen_height());
        theme::dim(0.45);
        let accent = FAC[f.min(NF - 1)].c;
        let w = (sw - self.side_w() - 40.0).min(900.0);
        let h = 250.0;
        if touch::on() {
            self.tch.covers(Rect::new(0.0, 0.0, sw, sh));
        }
        let r = Rect::new((sw - self.side_w() - w) / 2.0, sh - h - 30.0, w, h);
        if self.haggle_seen != Some((d.title.clone(), d.result.is_some())) {
            self.haggle_seen = Some((d.title.clone(), d.result.is_some()));
            self.haggle_age = 0.0;
        }
        self.haggle_age += get_frame_time().min(0.05);
        let text = match &d.result {
            Some((res, _)) => res.split('\n').next().unwrap_or("").to_string(),
            None => d.body.clone(),
        };
        let face = Self::talk_face(r);
        let lx = face.right() + 12.0;
        let l = if f == POL { "SHAKEDOWN" } else { "NEGOTIATION" };
        theme::glass(Rect::new(lx, r.y - 30.0, self.ui.measure(l, 13) + 24.0, 24.0), 12.0, 1.0);
        self.ui.text(l, lx + 12.0, r.y - 13.0, 13, accent);
        let y = self.talk_box(r, Who::Boss(f), &text, self.haggle_age, accent);
        let tx = face.right() + 16.0;
        let tw = r.right() - tx - 12.0;
        let mut pick = None;
        if let Some((res, good)) = &d.result {
            let col = if *good { ACID } else { BAD };
            let mut yy = y + 4.0;
            for line in res.split('\n').skip(1) {
                self.ui.text(line, tx, yy + 14.0, 16, col);
                yy += 20.0;
            }
            if self.ui.button(Rect::new(r.x + r.w - 190.0, r.y + r.h - 44.0, 176.0, 32.0), "Continue (Space)", true, col) || is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter) {
                pick = Some(0);
            }
        } else {
            let keys = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3];
            let mut yy = (y + 4.0).max(r.y + r.h - 3.0 * 36.0 - 8.0);
            let cash = self.g.as_ref().map_or(0.0, |g| g.cash[0]);
            for (i, o) in d.opts.iter().enumerate() {
                let br = Rect::new(tx, yy, tw, 32.0);
                let poor = o.outs.iter().flat_map(|o| &o.effs).any(|e| matches!(e, Eff::PayOff(v, _) if *v > cash));
                let l = if poor { format!("{} (not enough cash)", o.label) } else { o.label.clone() };
                let hit = self.ui.option(br, i + 1, &l, !poor, accent);
                if hit || keys.get(i).map(|k| is_key_pressed(*k)).unwrap_or(false) {
                    pick = Some(i);
                }
                yy += 36.0;
            }
        }
        if let Some(k) = pick {
            let g = self.g.as_mut().unwrap();
            g.decide(k);
            g.sfx(Sfx::Click);
        }
    }

    // ---------- tips in the top left ----------
    pub fn tip(&mut self, key: &'static str) {
        if self.tips_seen.contains(&key) {
            return;
        }
        self.tips_seen.push(key);
        let phone = phone::TIPS.iter().find(|(k, _)| touch::on() && *k == key);
        if let Some((_, s)) = phone.or_else(|| TIPS.iter().find(|(k, _)| *k == key)) {
            self.tips.push((s.to_string(), 0.0));
        }
    }
    pub fn toast_tip(&mut self, s: &str) {
        self.tips.push((s.to_string(), 0.0));
    }
    pub fn tips_tick(&mut self, dt: f32) {
        let Some(g) = self.g.as_ref() else { return };
        if self.state != State::Play {
            return;
        }
        // context
        let sel_b = self.sel.first().and_then(|id| g.get(*id)).map(|e| (e.f == 0 && e.is_b(), e.f == 0 && !e.is_b(), e.is(BT::Mixer)));
        let raid = g.raid_warn.is_some();
        let dirty = g.dirty > 2000.0 && !g.ents.iter().any(|e| e.f == 0 && matches!(e.bt(), Some(BT::Front(_))));
        let heat = g.heat > 25.0;
        let stock = g.stock.iter().take(ARMS0).any(|&s| s > 150.0) && g.deals_done == 0;
        let job = g.v9.job.is_some();
        let stocks = g.v9.mkt_on;
        let tt = g.t;
        if let Some((b, u, mx)) = sel_b {
            if b {
                self.tip("sel_b");
            }
            if u {
                self.tip("sel_u");
            }
            if mx {
                self.tip("mixer");
            }
        }
        if matches!(self.mode, Mode::Place(_)) {
            self.tip("place");
            if matches!(self.mode, Mode::Place(BT::Wall) | Mode::Place(BT::Spikes)) {
                self.tip("walls");
            }
        }
        if self.mode == Mode::Land {
            self.tip("land");
        }
        if self.mode == Mode::Delete {
            self.tip("delete");
        }
        if self.panel.is_some() {
            self.tip("panel");
        }
        if raid {
            self.tip("raid");
        }
        if dirty {
            self.tip("dirty");
        }
        if heat {
            self.tip("heat");
        }
        if stock {
            self.tip("deal");
        }
        if job {
            self.tip("job");
        }
        if stocks {
            self.tip("stocks");
        }
        if tt > 240.0 {
            self.tip("idle");
        }
        if tt > 420.0 {
            self.tip("cam");
        }
        if tt > 600.0 {
            self.tip("fuse");
        }
        for t in &mut self.tips {
            t.1 += dt;
        }
        // one at a time, 9 s each
        if let Some(t) = self.tips.first() {
            if t.1 > 9.0 {
                self.tips.remove(0);
                if let Some(n) = self.tips.first_mut() {
                    n.1 = 0.0;
                }
            }
        }
    }

    // ---------- top-left: goal, act, street job, tips ----------
    pub fn draw_topleft(&mut self) {
        let Some(g) = self.g.as_ref() else { return };
        let x = 12.0;
        let mut y = top_h() + 34.0;
        let w = 340.0f32.min(screen_width() - self.side_w() - 30.0);
        // act
        let a = g.v9.act.min(ACTS.len() - 1);
        let act = &ACTS[a];
        let n = g.act_goals();
        let got = g.v9.goals.iter().take(n).filter(|&&b| b).count();
        let next = (0..n).find(|&k| !g.v9.goals[k]).map(|k| act.goals[k]).unwrap_or("");
        let job = g.v9.job.clone().map(|j| (g.job_text(&j), g.job_progress(&j), j.t, j.reward));
        let r = Rect::new(x, y, w, 82.0 + if job.is_some() { 34.0 } else { 0.0 });
        theme::glass(r, theme::RAD, 1.0);
        self.ui.title(&format!("ACT {}", a + 1), x + 14.0, y + 23.0, 14, ACID);
        let tw = self.ui.measure_title(&format!("ACT {}", a + 1), 14);
        self.ui.text(&clip(&self.ui, act.name, w - tw - 110.0, 15), x + 24.0 + tw, y + 23.0, 15, INK);
        if a < ACTS.len() - 1 {
            // one mark for each goal
            for k in 0..n {
                let q = Rect::new(x + w - 14.0 - (n - k) as f32 * 18.0 + 4.0, y + 15.0, 14.0, 6.0);
                let col = if k < got { ACID } else { c(0x2c3844) };
                theme::fill(q, 3.0, col, col);
            }
        }
        let nx = format!("Next: {}", next);
        self.ui.text(&clip(&self.ui, &nx, w - 28.0, 14), x + 14.0, y + 44.0, 14, c(0xc9d5df));
        // the goal: every other gang, struck out when it is gone
        let (left, _) = g.goal_left();
        self.ui.text(if left == 0 { "The city is yours" } else { "Own the city" }, x + 14.0, y + 67.0, 13, GOLD);
        for f in 1..NG {
            let cx = x + w - 20.0 - (NG - 1 - f) as f32 * 19.0;
            let col = FAC[f].c;
            if g.alive[f] {
                draw_circle(cx, y + 62.0, 6.0, col);
                if g.ally[0][f] {
                    draw_circle_lines(cx, y + 62.0, 8.0, 1.5, WHITE);
                }
            } else {
                icon(Ic::Cross, cx, y + 62.0, 11.0, rgba(col, 0.5));
            }
            let mood = if !g.alive[f] { "gone".to_string() } else if g.ally[0][f] { "your ally".to_string() } else { format!("mood {:+.0}", g.att[f]) };
            self.ui.tip(Rect::new(cx - 9.0, y + 53.0, 18.0, 18.0), &format!("{}\n{}", fname(f), mood));
        }
        if let Some((txt, p, t, rw)) = job {
            let jy = y + 82.0;
            draw_rectangle(x + 14.0, jy - 3.0, w - 28.0, 1.0, Color::new(0.82, 0.92, 1.0, 0.1));
            let rs = format!("${}  {}", fmt_money(rw), clock_s(t));
            let rw2 = self.ui.text_r(&rs, x + w - 14.0, jy + 14.0, 13, GOLD);
            self.ui.text(&clip(&self.ui, &format!("Street job: {}", txt), w - 38.0 - rw2, 13), x + 14.0, jy + 14.0, 13, c(0x7fdcff));
            theme::meter(Rect::new(x + 14.0, jy + 20.0, w - 28.0, 5.0), p, c(0x5be0ff));
        }
        y += r.h + 8.0;
        // control tip
        if let Some((s, age)) = self.tips.first().cloned() {
            let k = (age / 0.3).min(1.0) * ((9.0 - age) / 0.5).clamp(0.0, 1.0);
            let ox = -(1.0 - k) * 40.0;
            let th = self.ui.lines(&s, w - 52.0, 14) as f32 * 17.5 + 17.0;
            theme::glass(Rect::new(x + ox, y, w, th), theme::RAD, k);
            icon(Ic::Help, x + ox + 21.0, y + th / 2.0, 17.0, rgba(c(0x5be0ff), k));
            self.ui.wrap(&s, x + ox + 40.0, y + 22.0, w - 52.0, 14, rgba(INK, k));
        }
    }
    // ---------- title screen with the city alive behind it ----------
    /// Make the city behind the menu, all at once.
    pub fn ensure_demo(&mut self) {
        while self.demo_load() < 1.0 {}
    }
    /// Make it a little at a time, so the menu never freezes. Gives how far along it is, 0..1.
    pub fn demo_load(&mut self) -> f32 {
        if self.g.is_some() {
            return 1.0;
        }
        let secs = std::env::var("LL_DEMO_SECS").ok().and_then(|s| s.parse::<i32>().ok()).unwrap_or(420);
        let total = secs * 5;
        let (mut g, mut i) = self.hud.demo.take().unwrap_or_else(|| {
            let mut g = Game::new(Diff::Normal);
            g.v9.demo = true;
            // give the rivals a head start (and some money) so the city is busy
            for f in 1..NG {
                g.cash[f] += 6000.0;
            }
            (Box::new(g), 0)
        });
        let t0 = get_time();
        while i < total && get_time() - t0 < 0.011 {
            g.step(0.2);
            if i % 250 == 0 {
                for f in 1..NG {
                    g.cash[f] += 1500.0;
                }
            }
            i += 1;
        }
        if i < total {
            self.hud.demo = Some((g, i));
            return i as f32 / total as f32;
        }
        g.sounds.clear();
        g.v8.cines.clear();
        g.toasts.clear();
        self.g = Some(*g);
        self.demo_t = 0.0;
        self.hud.fade = 1.0;
        1.0
    }
    pub fn demo_tick(&mut self, dt: f32) {
        self.ensure_demo();
        self.demo_t += dt;
        let g = self.g.as_mut().unwrap();
        g.step(dt);
        g.sounds.clear();
        g.v8.cines.clear();
        g.v9.talks.clear();
        g.decision = None;
        g.toasts.clear();
        // one long slow flight past every rival base, in the order they lie around the city
        let mut stops: Vec<(f32, f32)> = HOMES[1..NG].to_vec();
        let ang = |p: &(f32, f32)| (p.1 - WH / 2.0).atan2(p.0 - WW / 2.0);
        stops.sort_by(|a, b| ang(a).total_cmp(&ang(b)));
        let n = stops.len();
        let u = self.demo_t / 26.0;
        let (k, f) = (u as usize, u.fract());
        let p = [0, 1, 2, 3].map(|i| stops[(k + i) % n]);
        let curve = |a: f32, b: f32, c: f32, d: f32| 0.5 * (2.0 * b + (c - a) * f + (2.0 * a - 5.0 * b + 4.0 * c - d) * f * f + (3.0 * b - a - 3.0 * c + d) * f * f * f);
        self.cx = curve(p[0].0, p[1].0, p[2].0, p[3].0).clamp(600.0, WW - 600.0);
        self.cy = curve(p[0].1, p[1].1, p[2].1, p[3].1).clamp(600.0, WH - 600.0);
        self.z = 0.72 + 0.08 * (self.demo_t * 0.1).sin();
        if self.demo_t > 300.0 {
            // start a fresh city now and then
            self.g = None;
        }
    }
    pub fn draw_title(&mut self) {
        let (sw, sh) = (screen_width(), screen_height());
        theme::dim(0.3);
        let (n, d) = (Color::new(0.01, 0.02, 0.03, 0.0), Color::new(0.01, 0.02, 0.03, 0.85));
        theme::vfade(0.0, 0.0, sw, sh * 0.45, d, n);
        theme::vfade(0.0, sh * 0.55, sw, sh * 0.45, n, d);
        let t = self.t;
        let s = "LAB LORDS";
        let ty = sh * 0.33;
        for k in 0..3 {
            let o = 2.0 + k as f32 * 3.0;
            self.ui.title_c(s, sw / 2.0 + o, ty + o, 104, Color::new(0.0, 0.0, 0.0, 0.28));
        }
        self.ui.title_c(s, sw / 2.0, ty, 104, ACID);
        let hw = 300.0;
        for (x, a, b) in [(sw / 2.0 - hw, 0.0, 0.7), (sw / 2.0, 0.7, 0.0)] {
            theme::hfade(x, ty + 22.0, hw, 1.0, rgba(ACID, a), rgba(ACID, b));
        }
        self.ui.text_c("Cook. Expand. Take the whole city.", sw / 2.0, ty + 54.0, 22, INK);
        // the six leaders, lined up
        let n = LEADERS.len();
        let gap = (sw * 0.7 / n as f32).min(150.0);
        let base = sh * 0.86;
        let sc = (sh / 900.0).clamp(0.7, 1.1);
        for i in 0..n {
            let x = sw / 2.0 + (i as f32 - (n as f32 - 1.0) / 2.0) * gap;
            // each turns a little, and takes a turn raising their weapon
            let up = ((t * 0.5 - i as f32 * 0.6).sin() * 3.0 - 2.0).clamp(0.0, 1.0);
            faces::leader_at(i, x, base, 250.0 * sc, 1.0, std::f32::consts::FRAC_PI_2 + (t * 0.6 + i as f32).sin() * 0.45, 0.0, up, t + i as f32);
            let nm = LEADERS[i].kind.trim_start_matches("The ");
            let nw = self.ui.measure(nm, 15);
            theme::plate(x - nw / 2.0 - 11.0, base + 9.0, nw + 22.0, 22.0, 0.85);
            self.ui.text_c(nm, x, base + 25.0, 15, lighten(LEADERS[i].col, 0.2));
        }
        self.ui.title_c(if touch::on() { "TAP TO START" } else { "PRESS ANY KEY" }, sw / 2.0, sh * 0.54, 20, rgba(WHITE, 0.55 + 0.45 * (t * 2.0).sin()));
        self.ui.text_r(hud::VERSION, sw - 16.0, sh - 14.0, 14, MUTED);
    }

    // ---------- Empire > Goals ----------
    pub fn emp_goals(&mut self, b: Rect) {
        let ui = &mut self.ui;
        let g = self.g.as_mut().unwrap();
        let (x, mut y, w) = (b.x, b.y + 4.0, b.w);
        y = ui.wrap("Every Act is a fresh set of goals. Finish all four for a cash bonus and a permanent perk, then the next Act opens. Street jobs pop up between: quick timed challenges that pay on the spot.", x, y + 12.0, w, 14, MUTED) + 6.0;
        for (a, act) in ACTS.iter().enumerate() {
            if y > b.y + b.h - 40.0 {
                break;
            }
            let cur = a == g.v9.act;
            let done = a < g.v9.act;
            let col = if done { ACID } else if cur { c(0xffd84a) } else { MUTED };
            let rows = if cur { 2.0 } else { 1.0 };
            let h = 30.0 + rows * 20.0;
            if cur { theme::card_hot(Rect::new(x, y, w, h), GOLD) } else { theme::card(Rect::new(x, y, w, h), Some(col)) }
            ui.title(&format!("ACT {}  {}", a + 1, act.name.to_uppercase()), x + 16.0, y + 22.0, 16, col);
            let rw = if act.reward > 0.0 { format!("+${}  {}", fmt_money(act.reward), act.perk) } else { "You win the game".to_string() };
            ui.text(&rw, x + w - ui.measure(&rw, 14) - 10.0, y + 21.0, 14, if done { ACID } else { INK });
            if done {
                ui.text("Done", x + 16.0, y + 42.0, 14, ACID);
            } else {
                let n = act.goals.iter().filter(|s| !s.is_empty()).count();
                let cw = (w - 24.0) / 2.0;
                for k in 0..n {
                    let ok = cur && g.v9.goals[k];
                    let gx = x + 12.0 + (k % 2) as f32 * cw;
                    let gy = y + 42.0 + (k / 2) as f32 * 20.0;
                    if !cur && k >= 2 {
                        break;
                    }
                    if ok {
                        icon(Ic::Check, gx + 10.0, gy - 5.0, 12.0, ACID);
                    } else {
                        draw_circle_lines(gx + 10.0, gy - 5.0, 4.5, 1.2, if cur { MUTED } else { DIM });
                    }
                    let s = clip(ui, act.goals[k], cw - 34.0, 14);
                    ui.text(&s, gx + 22.0, gy, 14, if ok { ACID } else if cur { INK } else { MUTED });
                }
            }
            y += h + 6.0;
        }
        if let Some(j) = g.v9.job.clone() {
            y += 4.0;
            if y < b.y + b.h - 30.0 {
                ui.text(&format!("STREET JOB: {}  {} left  pays ${}", g.job_text(&j), clock_s(j.t), fmt_money(j.reward)), x, y + 14.0, 15, c(0x5be0ff));
            }
        }
        let _ = (epic_frame, fmt_k);
    }

    // ---------- Empire > Stocks ----------
    pub fn emp_stocks(&mut self, b: Rect) {
        let ui = &mut self.ui;
        let g = self.g.as_mut().unwrap();
        let (x, mut y, w) = (b.x, b.y + 4.0, b.w);
        if !g.v9.mkt_on {
            ui.title("STOCK MARKET LOCKED", x, y + 40.0, 30, c(0x5be0ff));
            ui.wrap(&format!("Earn $1.5M in total and a certain tech CEO will call you about investing. You've earned ${} so far.", fmt_money(g.earned)), x, y + 70.0, w, 16, INK);
            return;
        }
        let val = g.stock_value();
        let paid: f32 = g.v9.paid.iter().sum();
        let pl = val - paid;
        y = ui.wrap("Legit money: buy shares with clean cash, sell any time. Every trade costs 0.5%. Dividend payers pay you every 2 minutes. Rex calls with tips; most of them are good.", x, y + 12.0, w, 14, MUTED) + 2.0;
        ui.text(&format!("Portfolio ${}   {} ${}", fmt_money(val), if pl >= 0.0 { "up" } else { "down" }, fmt_money(pl.abs())), x, y + 16.0, 16, if pl >= 0.0 { ACID } else { BAD });
        y += 26.0;
        let rh = ((b.y + b.h - y) / NCO as f32).min(46.0);
        let mut act: Option<(usize, i32)> = None;
        let bw = 62.0;
        for i in 0..NCO {
            let c0 = &COS[i];
            let px = g.v9.px[i];
            let h = &g.v9.phist[i];
            let first = h.first().copied().unwrap_or(px);
            let ch = (px / first.max(0.01) - 1.0) * 100.0;
            let col = if ch > 1.0 { ACID } else if ch < -1.0 { BAD } else { INK };
            theme::card(Rect::new(x, y, w, rh - 4.0), None);
            ui.title(c0.tick, x + 8.0, y + 18.0, 14, c(0x5be0ff));
            ui.text(c0.name, x + 62.0, y + 17.0, 14, INK);
            ui.text(&clip(ui, c0.desc, 212.0, 12), x + 62.0, y + 33.0, 12, MUTED);
            ui.text(&format!("${:.2}", px), x + 284.0, y + 17.0, 15, col);
            ui.text(&format!("{:+.1}%", ch), x + 284.0, y + 33.0, 12, col);
            // sparkline
            let (sx, sy, sww, shh) = (x + 346.0, y + 5.0, (w - 4.0 * (bw + 4.0) - 416.0).clamp(60.0, 130.0), rh - 14.0);
            theme::well(Rect::new(sx, sy, sww, shh));
            if h.len() > 1 {
                let lo = h.iter().cloned().fold(f32::MAX, f32::min);
                let hi = h.iter().cloned().fold(f32::MIN, f32::max).max(lo + 0.01);
                for k in 1..h.len() {
                    let p0 = (sx + sww * (k - 1) as f32 / (h.len() - 1) as f32, sy + shh - shh * (h[k - 1] - lo) / (hi - lo));
                    let p1 = (sx + sww * k as f32 / (h.len() - 1) as f32, sy + shh - shh * (h[k] - lo) / (hi - lo));
                    draw_line(p0.0, p0.1, p1.0, p1.1, 1.5, col);
                }
            }
            let held = g.v9.held[i];
            if held >= 1.0 {
                ui.text(&format!("{} sh", held as i64), sx + sww + 8.0, y + 17.0, 13, INK);
                ui.text(&format!("${}", fmt_money(held * px)), sx + sww + 8.0, y + 33.0, 12, MUTED);
            }
            let bx = x + w - 4.0 * (bw + 4.0);
            let cash = g.cash[0];
            for (k, (l, ok)) in [("+$10K", cash >= 10_000.0), ("+$100K", cash >= 100_000.0), ("+$1M", cash >= 1_000_000.0), ("Sell", held >= 1.0)].iter().enumerate() {
                if ui.button(Rect::new(bx + k as f32 * (bw + 4.0), y + 6.0, bw, rh - 16.0), l, *ok, if k == 3 { GOLD } else { c(0x5be0ff) }) {
                    act = Some((i, k as i32));
                }
            }
            y += rh;
        }
        if let Some((i, k)) = act {
            match k {
                0 => {
                    g.buy_stock(i, 10_000.0);
                }
                1 => {
                    g.buy_stock(i, 100_000.0);
                }
                2 => {
                    g.buy_stock(i, 1_000_000.0);
                }
                _ => {
                    let got = g.sell_stock(i, 1.0);
                    g.toast(&format!("Sold your {} for ${}.", COS[i].tick, fmt_money(got)), false);
                }
            }
        }
    }
}

/// Shorten a line with "..." so it fits.
pub fn clip(ui: &Ui, s: &str, w: f32, size: u16) -> String {
    let s = &*touch::words(s);
    if ui.measure(s, size) <= w {
        return s.to_string();
    }
    let mut out: String = s.to_string();
    while !out.is_empty() && ui.measure(&format!("{}...", out), size) > w {
        out.pop();
    }
    format!("{}...", out.trim_end())
}
