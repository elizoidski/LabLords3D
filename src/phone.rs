//! The panels for fingers: everything the keyboard and the side panel do on a computer, laid out for a phone or a tablet
//! held sideways. What a finger means is in touch.rs; the shapes come from theme.rs. Windows that are big enough in
//! their computer layout are not drawn anew here, only fitted and scrolled (`roomy`, `sheet`).
use super::*;
use crate::hud::day_time;
use crate::theme::*;
use crate::theme::{BLUE, DIM, GOLD, MUTED};
use crate::touch::safe;
use crate::ui9::clip;
use macroquad::rand::gen_range;

/// Tutorial steps that name keys on a computer (its place in `ui9::TUT`, and what Skeeter says instead).
pub const TUT: [(usize, &str); 7] = [
    (1, "First, look around. Drag the city with one finger, pinch with two to zoom. Take your time. A city tells you things, if you let it."),
    (2, "That's your crew. Tap one to grab 'em, or hit Crew down there for the whole bunch. Then tap a spot on the street to send 'em. Treat 'em right and they'll walk through fire for you."),
    (3, "Money comes from labs. Hit BUILD in the corner, pick one, slide it onto your green land and press BUILD HERE. Start with weed. Small and steady. The ones who start big end up sleeping next to me."),
    (4, "You can only build on land you own, the green squares. Need more? Hit Land, then tap a gold block touching yours. Or just build past the edge and I'll buy it for you. With YOUR money."),
    (5, "Tap your Crew house and train some muscle. Cops, rivals, my cousin Dale, sooner or later everybody comes knocking."),
    (6, "The tower button up top is your Empire. Deals, fronts to wash your money, other gangs, the stock market later... Deals pay big. And when a buyer haggles, let 'em talk first. Silence costs nothing."),
    (7, "Boss finds your boss, Home takes you home, Bomb throws a laced one from your Compound. The rest is under More. Hold a finger on any button and it tells you what it does. I wish people did that."),
];
/// Hints in the corner, by the names in `ui9::TIPS`, where a finger does it another way.
pub const TIPS: [(&str, &str); 13] = [
    ("sel_b", "Building picked: upgrade, repair or sell it on the right. All upgrades every one of that type."),
    ("sel_u", "Crew picked: tap a spot to move, tap an enemy to attack. Walk makes them go without stopping to fight."),
    ("place", "Drag the building into place, or tap a spot for it. Keep places several, Grid lines them up."),
    ("raid", "Raid coming! Crew grabs everybody, then tap the raiders. Bomb throws a laced one from your Compound."),
    ("land", "Buying land: tap a block touching yours. Gold blocks are rich: labs there earn more."),
    ("panel", "Slide the row of tabs sideways: there are 21 of them."),
    ("delete", "Deleting: tap buildings or draw a box around them, then press the red button twice."),
    ("mixer", "Mixing lab: pick what it mixes on the right. Invent your own in Empire > Mix Lab."),
    ("idle", "Idle grabs everyone with nothing to do. Under Groups you can save a squad and call it back."),
    ("cam", "Pinch to zoom. The small map jumps anywhere. More has buttons to tilt the camera."),
    ("walls", "Walls and spike strips: drag along the ground to lay a whole line."),
    ("fuse", "Two matching defenses side by side? Tap one and press Fuse."),
    ("dance", "More > Dance. You didn't hear it from me."),
];

/// Height of the buttons along the bottom.
const ROW: f32 = 48.0;
/// Width of one of them.
const KEY: f32 = 50.0;
/// Width of the panel on the right while it is open.
const DRAWER: f32 = 288.0;

/// What the panel on the right shows.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Side {
    Build,
    Picked,
    Block(usize, usize),
}
/// What a button along the bottom does.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Do {
    Home,
    Boss,
    Crew,
    Idle,
    Box,
    Bomb,
    Land,
    More,
    /// passed on to the panel of what is picked, like its keys
    Act(&'static str),
    Walk,
    Center,
    Groups,
    Info,
    Drop,
    Dance,
    Delete,
    Tilt(i8),
    Zoom(bool),
    Photo,
    Grid,
    Joint,
    Voices,
    Music,
    Save,
    Full,
    Help,
    Display,
    Empire,
}
type Key = (Do, Ic, &'static str, bool, Color, &'static str);

/// A bit of the bottom edge belongs to the phone.
fn low() -> f32 {
    safe()[3].min(12.0) + 5.0
}

impl App {
    // ---------- where things are ----------
    fn side(&self) -> Option<Side> {
        if self.panel.is_some() || self.cine.is_some() || self.hud.map || (self.paused && !self.tch.peek) || self.state != State::Play {
            return None;
        }
        match self.mode {
            Mode::Place(_) | Mode::Flask | Mode::Bomb => None,
            Mode::Land => self.tch.block.map(|b| Side::Block(b.0, b.1)),
            Mode::Delete => (!self.marks.is_empty()).then_some(Side::Picked),
            Mode::None if self.tch.build => Some(Side::Build),
            Mode::None if self.lot_sel.is_some() => Some(Side::Picked),
            Mode::None if !self.sel.is_empty() && (!self.crew_sel() || self.tch.info) => Some(Side::Picked),
            _ => None,
        }
    }
    /// How much of the right side a panel takes.
    pub fn side_w(&self) -> f32 {
        if !touch::on() {
            SIDE_W
        } else if self.side().is_some() {
            DRAWER + safe()[2]
        } else {
            0.0
        }
    }
    /// Where the messages in the middle of the top begin.
    pub fn phone_left(&self) -> f32 {
        safe()[0].max(8.0) + if self.panel.is_none() { 218.0 } else { 0.0 }
    }
    fn mini_on(&self) -> bool {
        self.panel.is_none() && screen_width() - self.side_w() - safe()[0] > 420.0
    }
    fn row_y(&self) -> f32 {
        screen_height() - low() - ROW
    }
    /// The box for people who talk: over the buttons along the bottom.
    pub fn phone_talk(&self) -> Rect {
        let s = safe();
        let x0 = s[0].max(8.0) + if self.mini_on() { mini_w() + 12.0 } else { 0.0 };
        let side = self.side_w();
        let x1 = screen_width() - if side > 0.0 { side } else { s[2] } - 8.0;
        let w = (x1 - x0).min(720.0);
        Rect::new(x0, self.row_y() - 126.0, w, 118.0)
    }
    /// Height of the headlines, while there are fresh ones.
    pub fn phone_news(&self) -> f32 {
        if self.g.as_ref().is_some_and(|g| g.newsfeed.last().is_some_and(|n| n.1 < 14.0)) { 24.0 } else { 0.0 }
    }

    // ---------- small parts ----------
    /// A button with a picture and its name under it.
    fn key(&mut self, r: Rect, ic: Ic, name: &str, on: bool, col: Color, tip: &str) -> bool {
        let (hov, hit) = self.ui.click(r);
        let k = if hov { 1.0 } else { 0.0 };
        shadow(r, 9.0, 6.0, 0.25);
        let (a, b) = if on { (mix(PANEL_HI, col, 0.42), mix(PANEL_LO, col, 0.28)) } else { (lighten(PANEL_HI, 0.05 + 0.12 * k), lighten(PANEL_LO, 0.02 + 0.1 * k)) };
        fill(r, 9.0, rgba(a, 0.94), rgba(b, 0.94));
        edge(r, 9.0, 1.0, if on { rgba(col, 0.9) } else { hair(0.16 + 0.3 * k) });
        let c = if on { lighten(col, 0.25) } else { mix(MUTED, INK, 0.75) };
        icon(ic, r.x + r.w / 2.0, r.y + r.h * 0.38, r.h * 0.42, c);
        let fs = self.ui.fit(name, r.w - 4.0, 12, 9);
        self.ui.text_c(name, r.x + r.w / 2.0, r.y + r.h - 6.0, fs, c);
        self.ui.tip(r, tip);
        hit
    }
    /// A row of them from `x0`: as many as fit before `x1`, but always the last one.
    fn keys(&mut self, x0: f32, x1: f32, y: f32, keys: &[Key]) -> Option<Do> {
        let step = KEY + 5.0;
        let n = (((x1 - x0) / step) as usize).max(2);
        let mut hit = None;
        let shown: Vec<&Key> = if keys.len() <= n { keys.iter().collect() } else { keys[..n - 1].iter().chain(keys.last()).collect() };
        for (i, (what, ic, name, on, col, tip)) in shown.into_iter().enumerate() {
            let r = Rect::new(x0 + i as f32 * step, y, KEY, ROW);
            self.tch.covers(grow(r, 3.0));
            if self.key(r, *ic, name, *on, *col, tip) {
                hit = Some(*what);
            }
            let cd = self.g.as_ref().map_or(0.0, |g| match what { Do::Bomb => g.ai[0].bomb_cd, Do::Act("flask") => g.hero().map_or(0.0, |h| h.acd), _ => 0.0 });
            if cd > 0.0 {
                fill(r, 9.0, Color::new(0.03, 0.05, 0.07, 0.72), Color::new(0.03, 0.05, 0.07, 0.72));
                self.ui.text_c(&format!("{}", cd.ceil()), r.x + r.w / 2.0, r.y + r.h / 2.0 + 6.0, 17, INK);
            }
        }
        hit
    }
    /// Do what a button says.
    fn run(&mut self, what: Do) {
        self.play(Sfx::Click);
        let stay = matches!(what, Do::Tilt(_) | Do::Zoom(_));
        if !stay {
            (self.tch.more, self.tch.groups) = (what == Do::More && !self.tch.more, what == Do::Groups && !self.tch.groups);
        }
        match what {
            Do::Home => self.go_home(),
            Do::Boss => self.select_hero(),
            Do::Crew => self.select_crew(),
            Do::Idle => self.select_idle(),
            Do::Box => self.tch.boxing = !self.tch.boxing,
            Do::Bomb => self.start_bomb(),
            Do::Land => self.mode = if self.mode == Mode::Land { Mode::None } else { Mode::Land },
            Do::Act(a) => self.key_act = Some((a, 0)),
            Do::Walk => {
                self.tch.walk = !self.tch.walk;
                let on = self.tch.walk;
                self.g.as_mut().unwrap().toast(if on { "Walk: they go there without stopping to fight." } else { "They fight what they meet on the way again." }, false);
            }
            Do::Center => self.focus_sel(),
            Do::Info => self.tch.info = !self.tch.info,
            Do::Drop => {
                self.sel.clear();
                self.tch.boxing = false;
            }
            Do::Dance => {
                let g = self.g.as_ref().unwrap();
                let ids: Vec<u32> = g.ents.iter().filter(|e| e.f == 0 && !e.is_b()).map(|e| e.id).collect();
                let some: Vec<u32> = ids.iter().copied().filter(|i| self.sel.contains(i)).collect();
                self.scene.party = (if some.is_empty() { ids } else { some }, self.t);
            }
            Do::Delete => {
                self.toggle_delete();
                self.tch.boxing = self.mode == Mode::Delete;
                self.tch.unmark = false;
            }
            Do::Tilt(0) => render::set_tilt(render::PITCH),
            Do::Tilt(k) => render::set_tilt(render::tilt() + k as f32 * 0.12),
            Do::Zoom(closer) => self.zoom_by(if closer { 1.25 } else { 0.8 }),
            Do::Photo => {
                self.photo = true;
                self.tch.shown = self.t;
            }
            Do::Grid => {
                self.build_lock = !self.build_lock;
                let on = self.build_lock;
                self.g.as_mut().unwrap().toast(if on { "Grid on: buildings line up." } else { "Grid off: place them anywhere." }, false);
            }
            Do::Joint => {
                let ids: Vec<u32> = self.sel.clone();
                let g = self.g.as_mut().unwrap();
                if g.joint.is_some() {
                    let ids: Vec<u32> = ids.into_iter().filter(|id| g.get(*id).is_some_and(|e| !e.is_b() && e.f == 0)).collect();
                    let n = g.send_to_joint(&ids);
                    g.toast(&format!("Sent {n} crew to the joint attack marker."), false);
                } else {
                    g.toast("No joint attack planned. Plan one with an ally in Empire > Gangs.", true);
                }
            }
            Do::Voices => self.toggle_voices(),
            Do::Music => self.music_on = !self.music_on,
            Do::Save => self.save_game(),
            Do::Full => self.toggle_fs(),
            Do::Help => self.help = true,
            Do::Display => self.open_display(),
            Do::Empire => self.toggle_empire(0),
            Do::More | Do::Groups => {}
        }
    }
    fn toggle_empire(&mut self, tab: usize) {
        self.panel = if self.panel.is_some() { None } else { Some(tab) };
        self.emp_scroll = 0;
        self.hud.map = false;
        (self.tch.more, self.tch.groups, self.tch.build) = (false, false, false);
    }

    // ---------- the whole of it ----------
    pub fn draw_phone(&mut self, dt: f32) {
        let (sw, sh) = (screen_width(), screen_height());
        let full = Rect::new(0.0, 0.0, sw, sh);
        // a panel over everything takes the finger first
        let window = self.help || self.hud.map || (self.paused && !self.tch.peek);
        let over = window || self.tch.more || self.tch.groups;
        let (mouse, pressed, finger) = (self.ui.mouse, self.ui.pressed, self.ui.finger);
        if over {
            self.tch.covers(full);
            (self.ui.mouse, self.ui.pressed, self.ui.finger) = (touch::AWAY, false, None);
        }
        if self.mode != Mode::None {
            self.tch.build = false;
        }
        self.tch.lines = 0;
        self.draw_status();
        if self.phone_news() > 0.0 {
            self.draw_news();
        }
        self.phone_top();
        if self.panel.is_none() {
            self.phone_corner();
            self.phone_mini();
            if !window {
                self.phone_bottom();
            }
        }
        self.draw_banner();
        self.phone_side();
        self.draw_empire();
        self.draw_toasts(dt);
        if over {
            (self.ui.mouse, self.ui.pressed, self.ui.finger) = (mouse, pressed, finger);
        }
        if self.tch.more {
            self.phone_more();
        } else if self.tch.groups {
            self.phone_groups();
        }
        if self.paused && !self.tch.peek {
            self.phone_pause();
        }
        if self.hud.map {
            self.phone_map();
        }
        if self.help {
            self.phone_help();
        }
        if !self.paused {
            self.tch.peek = false;
        }
        // orders for the crew are worked out by the panel that is not on the screen
        if self.key_act.is_some() {
            let (m, p) = (self.ui.mouse, self.ui.pressed);
            (self.ui.mouse, self.ui.pressed) = (touch::AWAY, false);
            self.draw_selection(-6000.0, 0.0, 280.0, 700.0);
            (self.ui.mouse, self.ui.pressed) = (m, p);
        }
        self.ui.draw_tip();
    }

    // ---------- along the top ----------
    fn phone_top(&mut self) {
        let sw = screen_width();
        let (s, th) = (safe(), top_h());
        self.tch.covers(Rect::new(0.0, 0.0, sw, th));
        vfade(0.0, th, sw, 7.0, Color::new(0.0, 0.0, 0.0, 0.35), Color::new(0.0, 0.0, 0.0, 0.0));
        vfade(0.0, 0.0, sw, th, rgba(PANEL_HI, 0.97), rgba(PANEL_LO, 0.97));
        draw_rectangle(0.0, th - 1.0, sw, 1.0, hair(0.13));
        let mut x = sw - s[2].max(6.0);
        let mut go = None;
        for (i, (ic, on, col, tip)) in [
            (if self.paused { Ic::Play } else { Ic::Pause }, self.paused, GOLD, "Pause, settings and saving"),
            (Ic::Map, self.hud.map, ACID, "Map"),
            (Ic::Tower, self.panel.is_some(), ACID, "Empire\nDeals, clients, rivals, research and more"),
        ].into_iter().enumerate() {
            let w = if i == 2 { 58.0 } else { 44.0 };
            x -= w;
            let r = Rect::new(x, s[1] + 3.0, w, 36.0);
            if self.ui.icon_button(r, ic, on, col, tip) {
                go = Some(i);
            }
            x -= 5.0;
        }
        self.readouts(s[0].max(8.0) + 6.0, x - 2.0);
        match go {
            Some(0) if self.paused && self.tch.peek => self.paused = false,
            Some(0) => {
                self.paused = !self.paused;
                self.tch.peek = false;
            }
            Some(1) => {
                self.open_map();
                self.panel = None;
                self.tch.block = None;
            }
            Some(_) => self.toggle_empire(0),
            None => return,
        }
        (self.tch.more, self.tch.groups) = (false, false);
        self.play(Sfx::Click);
    }
    /// The act with its next goal, the street job and hints, top left.
    fn phone_corner(&mut self) {
        let (x, y, w) = (safe()[0].max(8.0), top_h() + self.phone_news() + 6.0, 208.0);
        let g = self.g.as_ref().unwrap();
        let a = g.v9.act.min(ACTS.len() - 1);
        let act = &ACTS[a];
        let n = g.act_goals();
        let got = g.v9.goals.iter().take(n).filter(|&&b| b).count();
        let next = (0..n).find(|&k| !g.v9.goals[k]).map_or("", |k| act.goals[k]);
        let job = g.v9.job.clone().map(|j| (g.job_text(&j), g.job_progress(&j), j.t, j.reward));
        let r = Rect::new(x, y, w, 40.0 + if job.is_some() { 24.0 } else { 0.0 });
        self.tch.covers(r);
        glass(r, 9.0, 1.0);
        self.ui.title(&format!("ACT {}", a + 1), x + 10.0, y + 17.0, 12, ACID);
        for k in 0..n {
            let col = if k < got { ACID } else { c(0x2c3844) };
            fill(Rect::new(x + w - 8.0 - (n - k) as f32 * 14.0, y + 10.0, 11.0, 5.0), 2.5, col, col);
        }
        let tx = x + 18.0 + self.ui.measure_title(&format!("ACT {}", a + 1), 12);
        self.ui.text(&clip(&self.ui, act.name, x + w - 14.0 - n as f32 * 14.0 - tx, 12), tx, y + 17.0, 12, MUTED);
        self.ui.text(&clip(&self.ui, next, w - 20.0, 13), x + 10.0, y + 33.0, 13, INK);
        if let Some((txt, p, t, rw)) = job {
            let rs = format!("${} {}", fmt_money(rw), clock_s(t));
            let rw = self.ui.text_r(&rs, x + w - 10.0, y + 51.0, 12, GOLD);
            self.ui.text(&clip(&self.ui, &txt, w - 28.0 - rw, 12), x + 10.0, y + 51.0, 12, c(0x7fdcff));
            meter(Rect::new(x + 10.0, y + 56.0, w - 20.0, 4.0), p, c(0x5be0ff));
        }
        if self.ui.click(r).1 {
            self.toggle_empire(18);
            self.play(Sfx::Click);
        }
        self.ui.tip(r, "Goals and street jobs\nTap to see the whole act.");
        // a hint, out of the way of someone talking
        if self.talk_open().is_none()
            && let Some((s, age)) = self.tips.first().cloned()
        {
            let k = (age / 0.3).min(1.0) * ((9.0 - age) / 0.5).clamp(0.0, 1.0);
            let th = self.ui.lines(&s, w - 40.0, 13) as f32 * 16.25 + 13.0;
            let q = Rect::new(x - (1.0 - k) * 40.0, y + r.h + 6.0, w, th);
            glass(q, 9.0, k);
            icon(Ic::Help, q.x + 15.0, q.y + 16.0, 15.0, rgba(c(0x5be0ff), k));
            self.ui.wrap(&s, q.x + 30.0, q.y + 18.0, w - 40.0, 13, rgba(INK, k));
        }
    }

    // ---------- along the bottom ----------
    fn phone_mini(&mut self) {
        if !self.mini_on() {
            return;
        }
        let r = Rect::new(safe()[0].max(8.0) + 2.0, screen_height() - low() - mini_w() + 1.0, mini_w() - 3.0, mini_w() - 3.0);
        let f = grow(r, 3.0);
        self.tch.covers(f);
        shadow(f, 6.0, 8.0, 0.4);
        fill(f, 6.0, PANEL_LO, PANEL_LO);
        self.draw_chart(r, 0.0, 0.0, WW, false);
        edge(f, 6.0, 1.0, hair(0.25));
        // it follows the finger
        let at = self.ui.finger.filter(|f| r.contains(f.0)).map(|f| f.1).or_else(|| self.ui.click(r).1.then_some(self.ui.mouse));
        if let Some(p) = at {
            self.cx = (p.x - r.x) / r.w * WW;
            self.cy = (p.y - r.y) / r.h * WH;
            self.clamp_cam();
        }
    }
    fn phone_bottom(&mut self) {
        let (sw, y) = (screen_width(), self.row_y());
        let s = safe();
        let side = self.side_w();
        let x0 = s[0].max(8.0) + if self.mini_on() { mini_w() + 12.0 } else { 0.0 };
        let x1 = sw - if side > 0.0 { side } else { s[2].max(4.0) } - 4.0;
        if let Some(r) = self.talk_open() {
            self.tch.covers(r);
            self.tch.covers(Self::talk_face(r));
        }
        match self.mode {
            Mode::Place(k) => return self.phone_place(k, x0, x1, y),
            Mode::Flask | Mode::Bomb => {
                let s = if self.mode == Mode::Bomb { "Tap where the bomb goes, near your Compound or a launcher. Drag to aim." } else { "Tap where to throw it, or drag to aim." };
                self.phone_bar(s, INK, x0, x1, y);
                if self.phone_cancel(x0, y) {
                    self.mode = Mode::None;
                }
                return;
            }
            Mode::Land => {
                if side == 0.0 {
                    self.phone_bar("Tap a block to see what it costs. Gold ones are for sale to you.", GOLD, x0, x1, y);
                }
                let r = Rect::new(x0, y, 92.0, ROW);
                self.tch.covers(r);
                if self.ui.button(r, "Done", true, ACID) {
                    self.mode = Mode::None;
                    self.play(Sfx::Click);
                }
                return;
            }
            Mode::Delete => {
                let keys: [Key; 3] = [
                    (Do::Box, Ic::Full, "Box", self.tch.boxing, BAD, "Box\nOn: a drag marks everything in the box. Off: a drag moves the map."),
                    (Do::Info, Ic::Cross, "Unmark", self.tch.unmark, GOLD, "Unmark\nBoxes take marks off instead."),
                    (Do::Drop, Ic::Check, "Done", false, ACID, "Stop deleting"),
                ];
                match self.keys(x0, x1, y, &keys) {
                    Some(Do::Box) => self.run(Do::Box),
                    Some(Do::Info) => self.tch.unmark = !self.tch.unmark,
                    Some(_) => {
                        self.mode = Mode::None;
                        self.tch.boxing = false;
                        self.play(Sfx::Click);
                    }
                    None => {}
                }
                if self.marks.is_empty() {
                    self.phone_bar("Tap buildings, or draw a box around them.", BAD, x0 + 170.0, x1, y);
                }
                return;
            }
            Mode::None => {}
        }
        let more: Key = (Do::More, Ic::Gear, "More", self.tch.more, ACID, "Everything else\nCamera, photo mode, dancing, deleting, saving and more.");
        let grab: Key = (Do::Box, Ic::Full, "Box", self.tch.boxing, ACID, "Box\nOn: drag a box around crew, and taps add to who is picked. Off: a drag moves the map.");
        let keys: Vec<Key> = if self.crew_sel() {
            let g = self.g.as_ref().unwrap();
            let held = self.sel.iter().filter_map(|id| g.get(*id)).all(|e| e.hold);
            let boss = self.sel.iter().filter_map(|id| g.get(*id)).any(|e| e.ut() == Some(UT::Chem));
            let mut v: Vec<Key> = vec![
                (Do::Drop, Ic::Cross, "Let go", false, BAD, "Let go\nNobody is picked any more."),
                (Do::Act("stop"), Ic::Pause, "Stop", false, ACID, "Stop where they are"),
                (Do::Act("hold"), Ic::Shield, "Hold", held, ACID, "Hold position\nThey only fight what comes in range."),
                (Do::Act("retreat"), Ic::Down, "Retreat", false, ACID, "Retreat to a clinic to heal"),
                (Do::Walk, Ic::Play, "Walk", self.tch.walk, c(0x7fd8ff), "Walk\nOn: they go where you tap without stopping to fight."),
                (Do::Center, Ic::Aim, "Center", false, ACID, "Look at who is picked"),
            ];
            if boss {
                v.insert(1, (Do::Act("flask"), Ic::Bolt, "Special", false, GOLD, "Your boss's special move"));
            }
            if g.joint.is_some() {
                v.insert(1, (Do::Joint, Ic::Swords, "Joint", false, ACID, "Send them to the joint attack"));
            }
            v.extend([(Do::Info, Ic::Help, "Info", self.tch.info, ACID, "Who they are and how they are doing"), grab, (Do::Groups, Ic::Gangs, "Groups", self.tch.groups, ACID, "Groups\nSave who is picked, or pick a group you saved."), more]);
            v
        } else {
            vec![
                (Do::Home, Ic::Home, "Home", false, ACID, "Go to your Compound"),
                (Do::Boss, Ic::Crown, "Boss", false, ACID, "Find your boss"),
                (Do::Crew, Ic::Crew, "Crew", false, ACID, "Pick all your crew"),
                (Do::Land, Ic::Land, "Land", false, ACID, "Buy land\nSee every block for sale and its price."),
                (Do::Bomb, Ic::Bomb, "Bomb", false, BAD, "Laced bomb\nThrow it near your Compound or a launcher."),
                grab,
                (Do::Idle, Ic::Moon, "Idle", false, ACID, "Pick everyone with nothing to do"),
                more,
            ]
        };
        // the one that matters most, under the right thumb
        let bw = if self.crew_sel() || side > 0.0 { 0.0 } else { 96.0 };
        if let Some(what) = self.keys(x0, x1 - bw - 2.0, y, &keys) {
            self.run(what);
        }
        if bw > 0.0 {
            let r = Rect::new(x1 - bw, y, bw, ROW);
            self.tch.covers(grow(r, 4.0));
            if self.ui.primary(r, "BUILD", ACID) {
                self.tch.build = true;
                self.sel.clear();
                self.lot_sel = None;
                self.play(Sfx::Click);
            }
        } else if self.crew_sel() && side == 0.0 {
            let n = self.sel.len();
            let s = if n == 1 { self.g.as_ref().and_then(|g| g.get(self.sel[0])).map_or(String::new(), |e| e.name().to_string()) } else { format!("{n} crew") };
            if self.talk_open().is_none() {
                self.phone_chip(&format!("{s}: tap where to go, or an enemy"), MUTED, x0, y - 26.0);
            }
        }
    }
    /// A small line of text over the map.
    fn phone_chip(&mut self, s: &str, col: Color, x: f32, y: f32) {
        let w = self.ui.measure(s, 13) + 20.0;
        glass(Rect::new(x, y, w, 22.0), 11.0, 0.9);
        self.ui.text(s, x + 10.0, y + 15.5, 13, col);
    }
    /// What to do now, over the buttons.
    fn phone_bar(&mut self, s: &str, col: Color, x0: f32, x1: f32, y: f32) {
        let x = x0 + 100.0;
        let w = (x1 - x).max(80.0);
        let n = self.ui.lines(s, w - 24.0, 15) as f32;
        let w = if n > 1.0 { w } else { self.ui.measure(s, 15) + 24.0 };
        let r = Rect::new(x, y + (ROW - n * 19.0 - 12.0) / 2.0, w, n * 19.0 + 12.0);
        glass(r, 9.0, 1.0);
        self.ui.wrap(s, x + 12.0, r.y + 20.0, w - 22.0, 15, col);
    }
    fn phone_cancel(&mut self, x: f32, y: f32) -> bool {
        let r = Rect::new(x, y, 92.0, ROW);
        self.tch.covers(grow(r, 3.0));
        let hit = self.ui.button(r, "Cancel", true, BAD);
        if hit {
            self.play(Sfx::Click);
        }
        hit
    }
    /// The buttons that go with a building in hand.
    fn phone_place(&mut self, k: BT, x0: f32, x1: f32, y: f32) {
        if self.phone_cancel(x0, y) {
            self.mode = Mode::None;
            return;
        }
        let keys: [Key; 2] = [
            (Do::Walk, Ic::Crate, "Keep", self.tch.keep, ACID, "Keep\nOn: go on placing the same building."),
            (Do::Grid, Ic::Mast, "Grid", self.build_lock, ACID, "Grid\nOn: buildings line up with each other."),
        ];
        match self.keys(x0 + 98.0, x0 + 98.0 + 112.0, y, &keys) {
            Some(Do::Grid) => self.run(Do::Grid),
            Some(_) => {
                self.tch.keep = !self.tch.keep;
                self.play(Sfx::Click);
            }
            None => {}
        }
        // what it costs, or why it can't stand there
        let line = matches!(k, BT::Wall | BT::Spikes);
        let (s, col) = self.tch.note.clone().unwrap_or((String::new(), INK));
        let good = col != c(0xff4040);
        let bw = 128.0;
        let bx = x1 - bw;
        let tx = x0 + 214.0;
        let name = k.d().name;
        let tw = bx - tx - 8.0;
        if tw > 60.0 {
            glass(Rect::new(tx, y, tw, ROW), 9.0, 1.0);
            self.ui.title(name, tx + 10.0, y + 18.0, self.ui.fit_title(name, tw - 20.0, 14), INK);
            let s = if line && good { format!("{s}") } else { s };
            let s = touch::words(&s).to_string();
            if self.ui.lines(&s, tw - 18.0, 13) > 1 {
                self.ui.wrap(&s, tx + 10.0, y + 31.0, tw - 18.0, 11, col);
            } else {
                self.ui.text(&s, tx + 10.0, y + 36.0, 13, col);
            }
        }
        let r = Rect::new(bx, y, bw, ROW);
        self.tch.covers(grow(r, 4.0));
        if self.ui.primary(r, "BUILD HERE", if good { ACID } else { c(0x7a8794) }) {
            self.place_now();
        }
    }

    // ---------- the panel on the right ----------
    fn phone_side(&mut self) {
        let Some(what) = self.side() else { return };
        let (sw, sh, th) = (screen_width(), screen_height(), top_h());
        let w = self.side_w();
        let r = Rect::new(sw - w, th, w, sh - th);
        self.tch.covers(r);
        hfade(r.x - 10.0, th, 10.0, r.h, Color::new(0.0, 0.0, 0.0, 0.0), Color::new(0.0, 0.0, 0.0, 0.35));
        fill(r, 0.0, rgba(PANEL_HI, 0.97), rgba(PANEL_LO, 0.97));
        draw_rectangle(r.x, th, 1.0, r.h, hair(0.13));
        let name = match what {
            Side::Build => "BUILD",
            Side::Block(..) => "LAND",
            Side::Picked if self.mode == Mode::Delete => "MARKED",
            Side::Picked if self.lot_sel.is_some() => "FOR SALE",
            Side::Picked => "PICKED",
        };
        self.ui.title(name, r.x + 12.0, th + 24.0, 14, ACID);
        let x = Rect::new(r.x + DRAWER - 46.0, th + 3.0, 42.0, 32.0);
        if what == Side::Picked && self.mode == Mode::None && self.lot_sel.is_none() && self.ui.icon_button(Rect::new(x.x - 48.0, x.y, 42.0, 32.0), Ic::Aim, false, ACID, "Look at it") {
            self.focus_sel();
        }
        if self.ui.icon_button(x, Ic::Cross, false, BAD, "Close") {
            match what {
                Side::Build => self.tch.build = false,
                Side::Block(..) => self.tch.block = None,
                Side::Picked if self.mode == Mode::Delete => {
                    self.mode = Mode::None;
                    self.tch.boxing = false;
                }
                Side::Picked if self.crew_sel() => self.tch.info = false,
                Side::Picked => {
                    self.sel.clear();
                    self.lot_sel = None;
                }
            }
            self.play(Sfx::Click);
            return;
        }
        let body = Rect::new(r.x + 5.0, th + 38.0, DRAWER - 8.0, r.h - 38.0);
        match what {
            Side::Build => self.phone_build(body),
            Side::Block(bx, by) => {
                self.sheet("block", body, 1.0, None, |a| a.phone_block(bx, by, body.w));
            }
            Side::Picked => {
                let id = format!("picked{:?}{:?}{}", self.sel.first(), self.lot_sel, self.sel.len());
                self.sheet(&id, body, 1.0, None, |a| a.draw_selection(0.0, 0.0, body.w - 5.0, 1200.0));
            }
        }
    }
    fn phone_build(&mut self, b: Rect) {
        // the tabs, in two rows like on a computer
        for (i, name) in TABS.iter().enumerate() {
            let (row, col, n) = if i < 5 { (0, i, 5) } else { (1, i - 5, 4) };
            let tw = (b.w - 2.0) / n as f32;
            let r = Rect::new(b.x + col as f32 * tw, b.y + row as f32 * 37.0, tw - 4.0, 33.0);
            if self.ui.choice(r, name, self.tab == i, ACID) {
                self.tab = i;
                self.play(Sfx::Click);
            }
        }
        let items = tab_items(self.tab);
        let at = Rect::new(b.x, b.y + 77.0, b.w, b.h - 77.0);
        let w = b.w - 6.0;
        let (bh, cw) = (50.0, (w - 5.0) / 2.0);
        let tall = items.len().div_ceil(2) as f32 * (bh + 5.0) + 8.0;
        let (place, over) = self.sheet(&format!("build{}", self.tab), at, 1.0, Some(tall), |a| a.build_cells(&items, |i| Rect::new((i % 2) as f32 * (cw + 5.0), (i / 2) as f32 * (bh + 5.0), cw, bh)));
        if let Some((k, ..)) = over.filter(|_| place.is_none()) {
            // held long enough: what it is for
            self.ui.tip(Rect::new(self.ui.mouse.x - 60.0, self.ui.mouse.y - 40.0, 120.0, 80.0), &format!("{}\n{}", k.d().name, build_desc(k)));
        }
        if let Some(k) = place {
            self.start_place(k);
            if self.mode == Mode::Place(k) {
                self.tch.build = false;
                self.tch.aim = None;
            }
        }
    }
    /// A block of land and what it costs.
    fn phone_block(&mut self, bx: usize, by: usize, w: f32) {
        let g = self.g.as_ref().unwrap();
        let res = g.can_buy_land(bx, by);
        let mine = g.land_owner(bx, by) == 0;
        let a = areas::area(bx as i32, by as i32);
        let facts = self.block_facts(bx, by);
        let note = g.block_note(bx as _, by as _);
        let cash = g.cash[0];
        let (x, iw) = (8.0, w - 22.0);
        let nm = a.name.to_uppercase();
        self.ui.title(&nm, x, 20.0, self.ui.fit_title(&nm, iw, 16), INK);
        let mut y = 32.0;
        match &res {
            Ok(p) => {
                if self.ui.primary(Rect::new(x, y, iw, 42.0), &format!("BUY FOR {}", fmt_cash(*p)), GOLD) {
                    let g = self.g.as_mut().unwrap();
                    if *p < cash * 0.4 || confirm_twice(&mut self.confirm, &format!("land{bx}_{by}"), g, &format!("buy this block for {}", fmt_cash(*p))) {
                        g.buy_land(bx, by);
                    }
                }
                y += 62.0;
            }
            Err(e) => {
                let s = if !mine && e.starts_with("Costs") { format!("{e}, you have {}", fmt_cash(cash)) } else { e.clone() };
                y = self.ui.wrap(&s, x, y + 14.0, iw, 15, if mine { ACID } else { BAD }) + 6.0;
            }
        }
        y = self.ui.wrap(a.desc, x, y, iw, 14, MUTED) + 6.0;
        for (n, v, col) in facts {
            self.ui.text(n, x, y, 14, DIM);
            let nw = self.ui.measure(n, 14) + 10.0;
            self.ui.text_r(&clip(&self.ui, &v, iw - nw, 14), x + iw, y, 14, col);
            y += 21.0;
        }
        if let Some(n) = note {
            self.ui.wrap(&n, x, y + 4.0, iw, 14, GOLD);
        }
    }

    // ---------- small windows over the map ----------
    /// A box of `n` buttons, `cols` in a row, over the bottom row. Gives where each goes. A tap beside it closes it.
    fn phone_pop(&mut self, w: f32, h: f32, name: &str) -> Option<Rect> {
        let (sw, y) = (screen_width(), self.row_y());
        dim(0.35);
        let r = Rect::new(((sw - w) / 2.0).round(), (y + ROW - h).max(top_h() + 6.0).round(), w, h);
        if self.ui.pressed && !r.contains(self.ui.mouse) {
            (self.tch.more, self.tch.groups) = (false, false);
            self.ui.pressed = false;
            return None;
        }
        panel(r);
        self.ui.title(name, r.x + 14.0, r.y + 24.0, 14, ACID);
        if self.ui.icon_button(Rect::new(r.x + r.w - 46.0, r.y + 5.0, 40.0, 30.0), Ic::Cross, false, BAD, "Close") {
            (self.tch.more, self.tch.groups) = (false, false);
            return None;
        }
        Some(r)
    }
    fn phone_more(&mut self) {
        let keys: Vec<Key> = vec![
            (Do::Empire, Ic::Tower, "Empire", false, ACID, "Deals, clients, rivals, research and more"),
            (Do::Idle, Ic::Moon, "Idle crew", false, ACID, "Pick everyone with nothing to do"),
            (Do::Groups, Ic::Gangs, "Groups", false, ACID, "Save who is picked, or pick a group you saved"),
            (Do::Act("flask"), Ic::Bolt, "Special", false, GOLD, "Your boss's special move"),
            (Do::Bomb, Ic::Bomb, "Bomb", false, BAD, "Throw a laced bomb near your Compound or a launcher"),
            (Do::Joint, Ic::Swords, "Joint attack", false, ACID, "Send who is picked to the joint attack"),
            (Do::Delete, Ic::Trash, "Delete many", false, BAD, "Mark buildings and sell them together"),
            (Do::Land, Ic::Land, "Buy land", false, ACID, "See every block for sale and its price"),
            (Do::Tilt(1), Ic::Up, "Tilt up", false, ACID, "Look down from higher up"),
            (Do::Tilt(-1), Ic::Down, "Tilt down", false, ACID, "Look from lower down"),
            (Do::Tilt(0), Ic::Aim, "Tilt reset", false, ACID, "The way the camera started"),
            (Do::Zoom(true), Ic::Full, "Closer", false, ACID, "Zoom in"),
            (Do::Zoom(false), Ic::Globe, "Further", false, ACID, "Zoom out"),
            (Do::Photo, Ic::Eye, "Photo mode", false, ACID, "Hide every panel. Tap to get them back."),
            (Do::Dance, Ic::Note, "Dance", false, c(0xff7ad1), "Who is picked dances, or everybody"),
            (Do::Grid, Ic::Mast, "Build grid", self.build_lock, ACID, "Buildings line up with each other"),
            (Do::Voices, Ic::Voice, "Voices", self.voice.on, ACID, "Character voices"),
            (Do::Music, Ic::Note, "Music", self.music_on, ACID, "Music"),
            (Do::Save, Ic::Crate, "Save", false, ACID, "Save the game"),
            (Do::Full, Ic::Full, "Full screen", self.hud.fs, ACID, "Use the whole screen"),
            (Do::Help, Ic::Help, "Help", false, BLUE, "Every move of the fingers"),
        ];
        let (cols, bw, bh) = (7, 82.0, 54.0);
        let Some(r) = self.phone_pop(cols as f32 * (bw + 6.0) + 18.0, 3.0 * (bh + 6.0) + 50.0, "MORE") else { return };
        for (i, (what, ic, name, on, col, tip)) in keys.into_iter().enumerate() {
            let q = Rect::new(r.x + 12.0 + (i % cols) as f32 * (bw + 6.0), r.y + 40.0 + (i / cols) as f32 * (bh + 6.0), bw, bh);
            if self.key(q, ic, name, on, col, tip) {
                if what == Do::Act("flask") {
                    // (works without picking the boss first)
                    self.start_flask();
                    self.tch.more = false;
                } else {
                    self.run(what);
                }
            }
        }
    }
    fn phone_groups(&mut self) {
        let Some(r) = self.phone_pop(560.0, 156.0, "GROUPS") else { return };
        let g = self.g.as_ref().unwrap();
        for v in self.groups.iter_mut() {
            v.retain(|id| g.get(*id).is_some_and(|e| e.f == 0));
        }
        let crew: Vec<u32> = self.sel.iter().copied().filter(|id| g.get(*id).is_some_and(|e| e.f == 0 && !e.is_b())).collect();
        let bw = (r.w - 24.0 - 5.0 * 6.0) / 6.0;
        for i in 0..6 {
            let x = r.x + 12.0 + i as f32 * (bw + 6.0);
            let n = self.groups[i].len();
            let l = if n > 0 { format!("{}: {n} crew", i + 1) } else { format!("{}: empty", i + 1) };
            if self.ui.button(Rect::new(x, r.y + 42.0, bw, 50.0), &l, n > 0, ACID) {
                self.sel = self.groups[i].clone();
                self.focus_sel();
                self.tch.groups = false;
                self.play(Sfx::Click);
            }
            if self.ui.button(Rect::new(x, r.y + 100.0, bw, 42.0), if n > 0 { "Replace" } else { "Save here" }, !crew.is_empty(), GOLD) {
                self.groups[i] = crew.clone();
                let g = self.g.as_mut().unwrap();
                g.toast(&format!("Group {} saved ({} crew).", i + 1, crew.len()), false);
                self.play(Sfx::Click);
            }
        }
    }

    // ---------- pause and settings ----------
    fn phone_pause(&mut self) {
        let (sw, sh) = (screen_width(), screen_height());
        let s = safe();
        dim(0.5);
        let w = 700.0f32.min(sw - s[0].max(s[2]) * 2.0 - 12.0);
        let h = 336.0f32.min(sh - 10.0);
        let r = Rect::new(((sw - w) / 2.0).round(), ((sh - h) / 2.0).round(), w, h);
        if self.ui.window(r, Ic::Pause, "PAUSED") {
            self.paused = false;
        }
        let lw = 206.0;
        let (x, mut y) = (r.x + 14.0, r.y + 60.0);
        if self.ui.primary(Rect::new(x, y, lw, 46.0), "RESUME", ACID) {
            self.paused = false;
        }
        y += 53.0;
        if self.ui.button(Rect::new(x, y, lw, 40.0), "Look around, still paused", true, ACID) {
            self.tch.peek = true;
            self.play(Sfx::Click);
        }
        y += 45.0;
        let kept = self.hud.saved.is_some() && self.hud.saved == self.g.as_ref().map(|g| g.t);
        if self.ui.button(Rect::new(x, y, lw, 40.0), if kept { "Game saved" } else { "Save game" }, !kept, ACID) {
            self.save_game();
        }
        y += 45.0;
        if self.ui.button(Rect::new(x, y, lw, 40.0), "Help", true, rgba(ACID, 0.3)) {
            self.help = true;
        }
        y += 45.0;
        let sure = self.confirm.as_ref().is_some_and(|(k, t)| k == "quit" && get_time() - t < 2.5);
        if self.ui.button(Rect::new(x, y, lw, 40.0), if sure { "Quit without saving?" } else { "Quit to menu" }, true, BAD) {
            if sure || kept {
                self.to_menu();
            } else {
                self.confirm = Some(("quit".into(), get_time()));
            }
        }
        let at = Rect::new(x + lw + 12.0, r.y + 58.0, r.x + r.w - 8.0 - (x + lw + 12.0), r.h - 64.0);
        self.sheet("pause", at, 1.0, None, |a| a.phone_settings(at.w - 8.0));
    }
    /// Sound, graphics and screen, in the pause window.
    fn phone_settings(&mut self, w: f32) {
        let (h, step, half) = (38.0, 43.0, (w - 6.0) / 2.0);
        let mut y = 2.0;
        if self.ui.switch(Rect::new(0.0, y, half, h), Ic::Note, "Music", self.music_on) {
            self.music_on = !self.music_on;
        }
        if self.ui.switch(Rect::new(half + 6.0, y, half, h), Ic::Chat, "Voices", self.voice.on) {
            self.toggle_voices();
        }
        y += step;
        for (i, (ic, n)) in [(Ic::Note, "Music volume"), (Ic::Voice, "Effects volume")].into_iter().enumerate() {
            if let Some(v) = self.ui.slider(Rect::new(0.0, y, w, h), ic, n, self.hud.vol[i]) {
                self.hud.vol[i] = v;
            }
            y += step;
        }
        y = self.ui.head("GRAPHICS", "lighter is faster and saves battery", 0.0, y, w);
        let bw = (w - 15.0) / 4.0;
        for (i, (k, n)) in crate::low::LEVELS.into_iter().enumerate() {
            if self.ui.choice(Rect::new(i as f32 * (bw + 5.0), y, bw, h), n, crate::low::gfx() == k, ACID) {
                self.set_graphics(k);
                self.play(Sfx::Click);
            }
        }
        y += step + 2.0;
        self.full_switch(Rect::new(0.0, y, half, h));
        if self.ui.button(Rect::new(half + 6.0, y, half, h), "Display and touch", true, ACID) {
            self.open_display();
        }
        // (the list knows its length by its lowest text)
        self.ui.text(" ", 0.0, y + h, 13, DIM);
    }

    /// (where a browser has no full screen, the page says how to get it)
    fn full_switch(&mut self, r: Rect) {
        #[cfg(target_arch = "wasm32")]
        let on = self.hud.fs || web::installed();
        #[cfg(not(target_arch = "wasm32"))]
        let on = self.hud.fs;
        if self.ui.switch(r, Ic::Full, "Full screen", on) {
            self.toggle_fs();
        }
    }
    /// The display settings that matter on a phone, instead of `draw_display`.
    pub fn phone_display(&mut self) {
        use crate::display::{get, Display, MENUS, NORMAL, SMOOTH};
        let was = get();
        let mut d = was;
        let (sw, sh) = (screen_width(), screen_height());
        let (w, h) = (640.0f32.min(sw - 16.0), 384.0f32.min(sh - 8.0));
        let r = Rect::new(((sw - w) / 2.0).round(), ((sh - h) / 2.0).round(), w, h);
        dim(0.5);
        let mut open = !self.ui.window(r, Ic::Full, "DISPLAY AND TOUCH");
        let (x, iw) = (r.x + 18.0, r.w - 36.0);
        let (rh, half) = (36.0, (iw - 8.0) / 2.0);
        let mut y = self.ui.head("TOUCH CONTROLS", "automatic goes by the device", x, r.y + 62.0, iw);
        let bw = (iw - 12.0) / 3.0;
        for (i, name) in ["Automatic", "Always on", "Mouse and keyboard"].into_iter().enumerate() {
            if self.ui.choice(Rect::new(x + i as f32 * (bw + 6.0), y, bw, rh), name, touch::wish() == i as u8, ACID) {
                touch::choose(i as u8);
            }
        }
        y = self.ui.head("SIZE OF THE BUTTONS", "bigger is easier to hit, smaller shows more city", x, y + rh + 8.0, iw);
        let bw = (iw - 30.0) / 6.0;
        for (i, n) in MENUS.into_iter().enumerate() {
            if self.ui.choice(Rect::new(x + i as f32 * (bw + 6.0), y, bw, rh), &format!("{n}%"), d.menu == n, ACID) {
                d.menu = n;
            }
        }
        y = self.ui.head("3D PICTURE", "lower is faster and saves battery", x, y + rh + 8.0, iw);
        let detail = if d.detail == 100 { "3D detail: automatic".to_string() } else { format!("3D detail: {}%", d.detail) };
        if let Some(v) = self.ui.slider(Rect::new(x, y, half, rh), Ic::Eye, &detail, (d.detail as f32 - 50.0) / 100.0) {
            d.detail = 50 + (v * 20.0).round() as u32 * 5;
        }
        let bw = (half - 12.0) / 3.0;
        for (i, (n, _)) in SMOOTH.into_iter().enumerate().take(3) {
            let name = match i { 0 => "Edges: auto", 1 => "Rough", _ => "Smooth" };
            if self.ui.choice(Rect::new(x + half + 8.0 + i as f32 * (bw + 6.0), y, bw, rh), name, d.smooth == n, ACID) {
                d.smooth = n;
            }
        }
        let by = r.y + r.h - 50.0;
        if self.ui.button(Rect::new(x, by, half, 40.0), "Back to normal", Display { fs: d.fs, ..NORMAL } != d || touch::wish() != 0, rgba(ACID, 0.3)) {
            d = Display { fs: d.fs, ..NORMAL };
            touch::choose(0);
        }
        if self.ui.primary(Rect::new(x + half + 8.0, by, half, 40.0), "DONE", ACID) || is_key_pressed(KeyCode::Escape) {
            open = false;
        }
        self.ui.draw_tip();
        if d != was {
            self.set_display(d);
        }
        if !open {
            self.hud.display = None;
        }
    }

    // ---------- the big map ----------
    fn phone_map(&mut self) {
        let (sw, sh) = (screen_width(), screen_height());
        let s = safe();
        let k = self.ui.glide("map", 1.0, 16.0);
        fill(Rect::new(0.0, 0.0, sw, sh), 0.0, rgba(PANEL_HI, k), rgba(PANEL_LO, k));
        let m = Rect::new(s[0].max(8.0), 8.0 + s[1], sh - 16.0 - s[1] - low() + 5.0, sh - 16.0 - s[1] - low() + 5.0);
        let span0 = WW / self.hud.map_z;
        let org = |x: f32, span: f32| (x - span / 2.0).clamp(0.0, WW - span);
        let corner = |a: &App, span: f32| (org(a.hud.map_at.0, span), org(a.hud.map_at.1, span));
        // two fingers zoom, one moves it
        let (mut mid, mut wider, mut step) = (m.center(), 1.0, Vec2::ZERO);
        if let Some(p) = self.tch.pinch.filter(|_| m.contains(self.tch.start)) {
            (mid, wider, step) = (p.mid, p.wider, p.step);
        } else if self.tch.down && self.tch.drag && !self.tch.spent && m.contains(self.tch.start) {
            step = self.tch.step;
        }
        let wh = mouse_wheel().1;
        if wh != 0.0 && m.contains(mouse_position().into()) {
            (mid, wider) = (mouse_position().into(), if wh > 0.0 { 1.3 } else { 1.0 / 1.3 });
        }
        let (x0, y0) = corner(self, span0);
        let f = (mid - vec2(m.x, m.y)) / m.w;
        let (wx, wy) = (x0 + f.x * span0, y0 + f.y * span0);
        self.hud.map_z = (self.hud.map_z * wider).clamp(1.0, 6.0);
        let span = WW / self.hud.map_z;
        let q = m.w / span;
        self.hud.map_at = (wx - f.x * span + span / 2.0 - step.x / q, wy - f.y * span + span / 2.0 - step.y / q);
        let (x0, y0) = corner(self, span);
        self.hud.map_at = (x0 + span / 2.0, y0 + span / 2.0);
        // a tap picks a block
        if self.ui.click(m).1 {
            let p = self.ui.mouse;
            self.tch.block = bidx(x0 + (p.x - m.x) / q, y0 + (p.y - m.y) / q);
        }
        let spot = self.tch.block;
        self.map_canvas(m, x0, y0, span, spot);
        // ---- beside it ----
        let x = m.x + m.w + 12.0;
        let cw = sw - s[2].max(8.0) - x;
        icon(Ic::Map, x + 12.0, m.y + 18.0, 18.0, ACID);
        self.ui.title("MAP", x + 28.0, m.y + 25.0, 18, INK);
        let hint = clip(&self.ui, "Tap a block. Pinch to zoom.", cw - 160.0, 13);
        self.ui.text(&hint, x + 80.0, m.y + 24.0, 13, MUTED);
        let shut = self.ui.icon_button(Rect::new(x + cw - 44.0, m.y, 44.0, 36.0), Ic::Cross, false, BAD, "Close");
        let mut close = shut;
        let gy = m.y + m.h - 44.0;
        if let Some((bx, by)) = spot {
            let sale = self.g.as_ref().is_some_and(|g| g.can_buy_land(bx, by).is_ok());
            let bw = if sale { (cw - 6.0) / 2.0 } else { cw };
            if self.ui.primary(Rect::new(x, gy, bw, 44.0), "GO THERE", ACID) {
                (self.cx, self.cy) = ((bx as f32 + 0.5) * ROAD, (by as f32 + 0.5) * ROAD);
                self.clamp_cam();
                close = true;
            }
            if sale && self.ui.button(Rect::new(x + bw + 6.0, gy, bw, 44.0), "Look at buying it", true, GOLD) {
                (self.cx, self.cy) = ((bx as f32 + 0.5) * ROAD, (by as f32 + 0.5) * ROAD);
                self.clamp_cam();
                self.mode = Mode::Land;
                self.hud.map = false;
                self.play(Sfx::Click);
                return;
            }
        } else {
            self.ui.text_c("Tap a block on the map to go there.", x + cw / 2.0, gy + 28.0, 14, MUTED);
        }
        let at = Rect::new(x, m.y + 42.0, cw, m.h - 42.0 - 50.0);
        self.sheet("mapside", at, 1.0, Some(480.0), |a| a.map_column(0.0, 0.0, cw - 8.0, 470.0, spot));
        if close {
            self.hud.map = false;
            self.tch.block = None;
            self.play(Sfx::Click);
        }
    }

    // ---------- the Empire ----------
    /// Tabs along the top, and under them the same pages as on a computer.
    pub fn phone_empire(&mut self, tab: usize, order: &[usize], ics: &[Ic], counts: &[usize]) -> Option<usize> {
        let (sw, s) = (screen_width(), safe());
        let r = self.empire_rect();
        self.tch.covers(r);
        fill(r, 0.0, rgba(PANEL_HI, 0.985), rgba(PANEL_LO, 0.985));
        let (x0, x1) = (s[0].max(8.0), sw - s[2].max(8.0));
        // the tabs slide sideways
        let widths: Vec<f32> = order.iter().map(|&i| self.ui.measure(empire::EMP_TABS[i], 15) + 40.0 + if counts[i] > 0 { 20.0 } else { 0.0 }).collect();
        let wide: f32 = widths.iter().sum::<f32>() + widths.len() as f32 * 5.0 + 20.0;
        let bar = Rect::new(x0, r.y + 5.0, x1 - x0 - 48.0, 36.0);
        // bring a tab that was opened from elsewhere into view
        let i = order.iter().position(|&t| t == tab).unwrap_or(0);
        let left: f32 = widths[..i].iter().map(|w| w + 5.0).sum();
        if self.tch.tab_seen != Some(tab) {
            self.tch.tab_seen = Some(tab);
            let at = self.tch.scrolled("tabs");
            if left < at + 40.0 || left + widths[i] > at + bar.w - 60.0 {
                self.tch.scroll_to("tabs", (left - bar.w / 2.0 + widths[i] / 2.0).max(0.0));
            }
        }
        let go = self.strip("tabs", bar, wide, |a| {
            let (mut x, mut go) = (0.0, None);
            for (k, &i) in order.iter().enumerate() {
                let q = Rect::new(x, 0.0, widths[k], 36.0);
                let on = i == tab;
                let (hov, hit) = a.ui.click(q);
                if on { card_hot(q, ACID) } else { card_a(q, None, if hov { 1.0 } else { 0.0 }) }
                icon(ics[i], q.x + 17.0, 18.0, 15.0, if on { ACID } else { MUTED });
                let tw = a.ui.text(empire::EMP_TABS[i], q.x + 30.0, 23.0, 15, if on { lighten(ACID, 0.35) } else { mix(MUTED, INK, 0.6) });
                if counts[i] > 0 {
                    let cx = q.x + 30.0 + tw + 13.0;
                    draw_circle(cx, 18.0, 8.0, GOLD);
                    a.ui.text_c(&counts[i].to_string(), cx, 22.5, 12, c(0x241a04));
                }
                if hit {
                    go = Some(i);
                }
                x += widths[k] + 5.0;
            }
            go
        });
        if self.ui.icon_button(Rect::new(x1 - 44.0, r.y + 5.0, 44.0, 36.0), Ic::Cross, false, BAD, "Close") {
            self.panel = None;
            self.play(Sfx::Click);
            return None;
        }
        draw_rectangle(x0, r.y + 45.0, x1 - x0, 1.0, hair(0.1));
        // the page: as wide as it is on a small computer screen
        let at = Rect::new(x0, r.y + 47.0, x1 - x0, r.h - 47.0 - safe()[3].min(8.0));
        let k = ((at.w - 8.0) / 736.0).min(1.0);
        let b = Rect::new(2.0, 4.0, at.w / k - 12.0, if matches!(tab, 3 | 4 | 14) { 3000.0 } else { 620.0 });
        self.sheet(&format!("emp{tab}"), at, k, None, |a| a.emp_tab(tab, b));
        go
    }

    // ---------- windows from a computer, fitted ----------
    pub fn phone_decision(&mut self) {
        let Some(tag) = self.g.as_ref().and_then(|g| g.decision.as_ref()).map(|d| (d.tag, d.result.is_some())) else { return };
        if tag.0 >= 10 {
            return self.draw_decision();
        }
        let (sw, sh, s) = (screen_width(), screen_height(), safe());
        let at = Rect::new(0.0, 0.0, sw, sh);
        self.tch.covers(at);
        let k = ((sw - 2.0 * s[0].max(s[2])) / 700.0).min(0.94);
        self.sheet(if tag.1 { "said" } else { "asked" }, at, k, None, |a| a.draw_decision());
    }
    /// Photo mode: a tap brings the panels back.
    pub fn phone_photo(&mut self) {
        let left = 3.5 - (self.t - self.tch.shown);
        if left > 0.0 {
            let (sw, sh) = (screen_width(), screen_height());
            self.ui.text_c("Tap to bring the buttons back", sw / 2.0, sh - 24.0, 15, rgba(WHITE, left.min(1.0) * 0.85));
        }
        if self.tch.tap && left < 3.2 {
            self.photo = false;
            self.ui.hit_t = get_time();
        }
    }
    pub fn phone_help(&mut self) {
        const ROWS: [(&str, &str); 27] = [
            ("Drag", "Move the map"),
            ("Pinch", "Zoom in and out"),
            ("Tap", "Pick crew, a building or a person"),
            ("Tap, crew picked", "Send them there, or attack that enemy"),
            ("Double-tap crew", "Pick all of that type on the screen"),
            ("Hold, then drag", "Draw a box around crew"),
            ("Hold, crew picked", "Order them there, even onto your own"),
            ("Hold, trainer picked", "New crew gathers at that spot"),
            ("Hold a button", "See what it does"),
            ("Small map", "Slide over it to fly around"),
            ("Build", "Pick, drag into place, Build here"),
            ("Walls and spikes", "Drag to lay a whole line"),
            ("Keep / Grid", "Place several / line them up"),
            ("Land", "Tap a block, then buy it"),
            ("Bomb, Special", "Tap or drag to aim, let go to throw"),
            ("Box", "Drags pick crew, taps add to them"),
            ("Stop, Hold, Retreat", "Orders for who is picked"),
            ("Walk", "Go there without stopping to fight"),
            ("Groups", "Save squads and call them back"),
            ("Upgrade, Repair, Sell", "Tap a building, then on the right"),
            ("More > Delete many", "Mark buildings and sell them together"),
            ("More > Tilt", "Tilt the camera"),
            ("More > Photo mode", "Only the city. Tap to come back"),
            ("Tower, Map, Pause", "Empire, the big map, settings and saving"),
            ("More > Dance", "What it says. Android: shake the phone"),
            ("Raid and police notes", "Tap one to fly there"),
            ("Leaving the page", "The game saves itself first"),
        ];
        let (sw, sh, s) = (screen_width(), screen_height(), safe());
        let (x, w) = (s[0].max(10.0), sw - s[0].max(10.0) - s[2].max(10.0));
        self.tch.covers(Rect::new(0.0, 0.0, sw, sh));
        dim(0.6);
        let r = Rect::new(x, 6.0 + s[1], w, sh - 12.0 - s[1]);
        let shut = self.ui.window(r, Ic::Help, "HOW TO PLAY");
        let at = Rect::new(r.x + 10.0, r.y + 56.0, r.w - 20.0, r.h - 62.0);
        let (cols, rh) = (if at.w > 640.0 { 2 } else { 1 }, 29.0);
        let n = ROWS.len().div_ceil(cols);
        self.sheet("help", at, 1.0, Some(n as f32 * rh + 6.0), |a| {
            let cw = (at.w - 8.0) / cols as f32;
            for (i, (k, d)) in ROWS.iter().enumerate() {
                let (x, cy) = ((i / n) as f32 * cw, (i % n) as f32 * rh + rh / 2.0);
                if i % n % 2 == 0 {
                    fill(Rect::new(x, cy - rh / 2.0, cw - 8.0, rh), 5.0, rgba(WHITE, 0.03), rgba(WHITE, 0.03));
                }
                let kw = a.ui.cap(k, x + 6.0, cy);
                let tx = x + 142.0f32.max(kw + 16.0);
                a.ui.text(d, tx, cy + 5.0, a.ui.fit(d, x + cw - 14.0 - tx, 14, 10), INK);
            }
        });
        if shut || (self.ui.pressed && !at.contains(self.ui.mouse)) {
            self.help = false;
            self.ui.pressed = false;
            self.play(Sfx::Click);
        }
    }

    // ---------- the menu ----------
    pub fn phone_menu(&mut self) {
        let (sw, sh, s) = (screen_width(), screen_height(), safe());
        self.tch.covers(Rect::new(0.0, 0.0, sw, sh));
        let k = self.menu_shade();
        if self.help {
            self.phone_help();
            self.ui.draw_tip();
            return;
        }
        let pad = 10.0;
        let (x, w) = (s[0].max(pad), sw - s[0].max(pad) - s[2].max(pad));
        let y = s[1] + 8.0;
        let foot = s[3].min(12.0) + 8.0;
        // ---- your leader ----
        let l = ldr();
        let lw = (w * 0.29).clamp(180.0, 290.0);
        let left = Rect::new(x, y, lw, sh - y - foot);
        panel(left);
        let ph = (left.h * 0.52).min((lw - 24.0) * 1.25);
        let pw = ph / 1.25;
        portraits::portrait(Face::Leader(leader()), x + (lw - pw) / 2.0, y + 10.0, pw, self.t, false, 1.0);
        let name = l.u.name.to_uppercase();
        self.ui.title(&name, x + 12.0, y + ph + 32.0, self.ui.fit_title(&name, lw - 24.0, 16), l.col);
        let at = Rect::new(x + 12.0, y + ph + 38.0, lw - 18.0, left.h - ph - 44.0);
        self.sheet("who", at, 1.0, None, |a| {
            a.ui.text(l.kind, 0.0, 13.0, 13, MUTED);
            let ny = a.ui.wrap(&format!("{} Special: {}.", l.blurb, l.ability), 0.0, 32.0, at.w - 10.0, 13, INK);
            a.ui.wrap(l.perks, 0.0, ny + 3.0, at.w - 10.0, 13, ACID);
        });
        // ---- the choices ----
        let rx = x + lw + 12.0;
        let rw = x + w - rx;
        let tw = neon::logo(rx + 2.0, y + 30.0, neon::logo_fit(rw * 0.6, 27.0));
        self.ui.text(&clip(&self.ui, "Cook. Expand. Take their turf.", rw - tw - 16.0, 14), rx + tw + 14.0, y + 16.0, 14, INK);
        self.ui.text(hud::VERSION, rx + tw + 14.0, y + 32.0, 12, MUTED);
        let bh = 48.0;
        let by = sh - foot - bh;
        let r = Rect::new(rx, y + 40.0, rw, by - 8.0 - y - 40.0);
        panel(r);
        let at = Rect::new(r.x + 10.0, r.y + 6.0, r.w - 14.0, r.h - 10.0);
        self.sheet("menu", at, 1.0, None, |a| a.phone_choices(at.w - 10.0));
        // ---- go ----
        let slots = self.hud.slots.get_or_insert_with(save::peek_all).clone();
        let good: Vec<(save::Slot, save::Meta)> = slots.iter().filter_map(|(k, m)| Some((*k, m.clone().ok()?))).collect();
        let mut go_on = None;
        let mut start = false;
        if let Some((k, m)) = good.first() {
            let n = if good.len() > 1 { 3.6 } else { 2.6 };
            let bw = (rw - if good.len() > 1 { 16.0 } else { 8.0 }) / n;
            let b = Rect::new(rx, by, bw * 1.6, bh);
            let (_, hit) = self.ui.click(b);
            // (the button says what it goes on with)
            self.ui.primary(b, "", ACID);
            self.ui.title_c("CONTINUE", b.x + b.w / 2.0, by + 23.0, 18, ON_ACCENT);
            let s = format!("{}, {}, day {}, {}", LEADERS[m.leader.min(LEADERS.len() - 1)].kind.trim_start_matches("The "), BIOMES[m.biome.min(BIOMES.len() - 1)].name, day_time(m.t).1, ui7::fmt_k(m.cash));
            let fs = self.ui.fit(&s, b.w - 14.0, 12, 9);
            self.ui.text_c(&clip(&self.ui, &s, b.w - 8.0, fs), b.x + b.w / 2.0, by + 39.0, fs, ON_ACCENT);
            if hit {
                go_on = Some(*k);
            }
            let mut bx = b.x + b.w + 8.0;
            if let Some((k, _)) = good.get(1) {
                if self.ui.button(Rect::new(bx, by, bw, bh), if *k == save::Slot::Auto { "Autosave" } else { "My last save" }, true, ACID) {
                    go_on = Some(*k);
                }
                bx += bw + 8.0;
            }
            start = self.ui.button(Rect::new(bx, by, rx + rw - bx, bh), "New game", true, ACID);
        } else {
            if self.ui.button(Rect::new(rx + rw - 90.0, by, 90.0, bh), "Help", true, rgba(ACID, 0.3)) {
                self.help = true;
            }
            start |= self.ui.primary(Rect::new(rx, by, rw - 98.0, bh), "START THE GAME", ACID);
        }
        self.ui.draw_tip();
        if let Some(k) = go_on {
            self.play(Sfx::Done);
            self.load_slot(k);
        } else if start {
            self.play(Sfx::Done);
            self.start_game([Diff::Easy, Diff::Normal, Diff::Hard][self.hud.diff.min(2)]);
        }
    }
    /// Leader, city, difficulty and switches: the part of the menu that scrolls.
    fn phone_choices(&mut self, w: f32) {
        let mut y = self.ui.head("YOUR LEADER", "", 0.0, 0.0, w);
        let n = LEADERS.len();
        let tw = (w - 6.0 * (n - 1) as f32) / n as f32;
        let hs = (tw - 12.0).clamp(40.0, 62.0);
        for i in 0..n {
            let b = Rect::new(i as f32 * (tw + 6.0), y, tw, hs + 28.0);
            let on = leader() == i;
            let (hov, hit) = self.ui.click(b);
            if on { card_hot(b, LEADERS[i].col) } else { card_a(b, None, if hov { 1.0 } else { 0.0 }) }
            portraits::head(Face::Leader(i), b.x + (tw - hs) / 2.0, b.y + 6.0, hs, self.t);
            if !on {
                draw_rectangle(b.x + (tw - hs) / 2.0, b.y + 6.0, hs, hs, Color::new(0.03, 0.05, 0.07, 0.35));
            }
            let nm = LEADERS[i].kind.trim_start_matches("The ");
            self.ui.text_c(nm, b.x + tw / 2.0, b.y + hs + 21.0, self.ui.fit(nm, tw - 4.0, 14, 10), if on { lighten(LEADERS[i].col, 0.3) } else { MUTED });
            if hit && !on {
                set_leader(i);
                self.play(Sfx::Click);
                self.voice.introduce();
            }
        }
        y = self.ui.head("YOUR WORLD", "", 0.0, y + hs + 36.0, w);
        let cw = (w - 18.0) / 4.0;
        for (i, b) in BIOMES.iter().enumerate() {
            let q = Rect::new(i as f32 * (cw + 6.0), y, cw, 40.0);
            let on = biome() == i;
            let (hov, hit) = self.ui.click(q);
            if on { card_hot(q, ACID) } else { card_a(q, None, if hov { 1.0 } else { 0.0 }) }
            let v = Rect::new(q.x + 5.0, y + 5.0, 32.0, 30.0);
            hud::tiny_city(v, i);
            let left = cw - 46.0;
            let fs = self.ui.fit(b.name, left, 15, 10);
            self.ui.text(b.name, v.x + v.w + 6.0, y + 25.0, fs, if on { lighten(ACID, 0.3) } else { INK });
            if hit && !on {
                set_biome(i);
                self.play(Sfx::Click);
            }
        }
        let b = &BIOMES[biome()];
        let types: Vec<&str> = b.types.iter().map(|&t| GTYPES[t].name).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
        y = self.ui.wrap(&format!("{} Gangs here: {}.", b.desc, types.join(", ")), 0.0, y + 57.0, w, 13, MUTED) - 6.0;
        y = self.ui.head("HOW TOUGH", ["Softer rivals, long quiet spells", "The way it is meant to be", "They come early and hit hard"][self.hud.diff.min(2)], 0.0, y, w);
        let bw = (w - 12.0) / 3.0;
        for (i, d) in [Diff::Easy, Diff::Normal, Diff::Hard].iter().enumerate() {
            if self.ui.choice(Rect::new(i as f32 * (bw + 6.0), y, bw, 40.0), d.d().name, self.hud.diff == i, [ACID, GOLD, BAD][i]) {
                self.hud.diff = i;
                self.play(Sfx::Click);
            }
        }
        y += 52.0;
        if self.ui.switch(Rect::new(0.0, y, bw, 40.0), Ic::Help, "Tutorial", self.tut_on) {
            self.tut_on = !self.tut_on;
            self.play(Sfx::Click);
        }
        if self.ui.switch(Rect::new(bw + 6.0, y, bw, 40.0), Ic::Chat, "Voices", self.voice.on) {
            self.voice.toggle();
            self.play(Sfx::Click);
        }
        if self.ui.switch(Rect::new((bw + 6.0) * 2.0, y, bw, 40.0), Ic::Note, "Music", self.music_on) {
            self.music_on = !self.music_on;
            self.play(Sfx::Click);
        }
        y += 46.0;
        if self.ui.button(Rect::new(0.0, y, bw, 40.0), &format!("Graphics: {}", crate::low::name()), true, ACID) {
            self.set_graphics(crate::low::next());
            self.play(Sfx::Click);
        }
        if self.ui.button(Rect::new(bw + 6.0, y, bw, 40.0), "Display and touch", true, ACID) {
            self.open_display();
            self.play(Sfx::Click);
        }
        if self.ui.button(Rect::new((bw + 6.0) * 2.0, y, bw, 40.0), "How to play", true, rgba(ACID, 0.3)) {
            self.help = true;
            self.play(Sfx::Click);
        }
        self.ui.wrap("Leaders, gangs and cities are made up. Music is synthesized by the game.", 0.0, y + 58.0, w, 12, DIM);
    }
}

/// LL_THUMB=1000: random taps, drags and holds all over the game, to find what falls over.
pub async fn thumb(app: &mut App, n: usize) {
    // (LL_SEED for other taps)
    macroquad::rand::srand(std::env::var("LL_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(1));
    app.g.as_mut().unwrap().cash[0] = 200_000.0;
    let mut at: Option<(Vec2, Vec2, i32)> = None;
    let mut seen = [0; 6];
    for i in 0..n {
        let (sw, sh) = (screen_width(), screen_height());
        at = match at {
            Some((p, v, left)) if left > 0 => Some((p + v, v, left - 1)),
            Some(_) => None,
            None => {
                let v = if gen_range(0.0, 1.0) < 0.12 { vec2(gen_range(-14.0, 14.0), gen_range(-14.0, 14.0)) } else { Vec2::ZERO };
                // mostly on something that can be pressed
                let hot = touch::HOT.take().unwrap_or_default();
                let p = if gen_range(0.0, 1.0) < 0.7 && !hot.is_empty() { hot[gen_range(0, hot.len())] } else { vec2(gen_range(0.0, sw), gen_range(0.0, sh)) };
                Some((p, v, if gen_range(0.0, 1.0) < 0.05 { 30 } else { gen_range(0, 3) }))
            }
        };
        app.tch.fake = Some(at.map(|a| a.0));
        touch::HOT.set(Some(vec![]));
        app.frame();
        if app.state != State::Play {
            app.start_game(Diff::Easy);
            app.g.as_mut().unwrap().cash[0] = 200_000.0;
            app.tut = None;
        }
        for (k, on) in [app.panel.is_some(), app.hud.map, app.mode != Mode::None, app.side().is_some(), app.tch.more, app.paused].into_iter().enumerate() {
            seen[k] += on as usize;
        }
        if i % 250 == 249 && let Ok(shot) = std::env::var("LL_SHOT") {
            get_screen_data().export_png(&format!("{shot}_{i:05}.png"));
        }
        if i % 40 == 0 {
            next_frame().await;
        }
    }
    let g = app.g.as_ref().unwrap();
    println!("thumb: {n} frames, empire {}, map {}, modes {}, side {}, more {}, paused {}; built {}, orders {}, trained {}", seen[0], seen[1], seen[2], seen[3], seen[4], seen[5], g.st.built, app.cmds, g.st.trained);
}

/// Pictures of what only a phone has, for LL_UI.
pub fn shots(app: &mut App, snap: &dyn Fn(&mut App, &str)) {
    app.tch.build = true;
    for t in [0, 5, 8] {
        app.tab = t;
        snap(app, &format!("ph_build{t}"));
    }
    app.tch.build = false;
    app.tch.more = true;
    snap(app, "ph_more");
    app.tch.more = false;
    app.sel = app.g.as_ref().unwrap().ents.iter().filter(|e| e.f == 0 && !e.is_b()).map(|e| e.id).collect();
    app.tch.groups = true;
    snap(app, "ph_groups");
    app.tch.groups = false;
    app.tch.info = true;
    snap(app, "ph_info");
    app.tch.info = false;
    app.toggle_delete();
    snap(app, "ph_delete");
    app.marks = app.g.as_ref().unwrap().ents.iter().filter(|e| Game::sell_value(e).is_some()).map(|e| e.id).take(4).collect();
    snap(app, "ph_marked");
    app.mode = Mode::None;
    for (nm, k) in [("lab", BT::Lab(0)), ("wall", BT::Wall)] {
        app.mode = Mode::Place(k);
        app.handle_touch(0.01);
        snap(app, &format!("ph_place_{nm}"));
    }
    app.mode = Mode::Bomb;
    snap(app, "ph_bomb");
    app.mode = Mode::Land;
    let g = app.g.as_ref().unwrap();
    app.tch.block = (0..LN * LN).map(|i| (i % LN, i / LN)).find(|b| g.can_buy_land(b.0, b.1).is_ok());
    snap(app, "ph_block");
    app.mode = Mode::None;
    app.tch.block = None;
    app.help = true;
    snap(app, "ph_help");
    app.help = false;
    app.g.as_mut().unwrap().raid_warn = None;
}
