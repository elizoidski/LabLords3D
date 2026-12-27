//! Playing with fingers: what is a tap, a drag, a pinch or a long press, how big things are on a phone, lists that
//! scroll under a finger, and what each of these does to the map. The panels drawn for it are in phone.rs.
//!
//! It is on when the first pointer of the device is a finger (or with LL_TOUCH=1, where the mouse plays the finger).
//! Keyboard and mouse go on working while it is on.
use super::*;
use macroquad::window::{set_layer, set_unit_scale, unit_scale, Layer};
use std::borrow::Cow;
use std::cell::Cell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering::Relaxed};

static ON: AtomicBool = AtomicBool::new(false);
/// What the player asked for: 0 decide by the device, 1 always, 2 never.
static WISH: AtomicU8 = AtomicU8::new(0);
thread_local! {
    /// the parts of the screen that a notch or a gesture bar covers, in units: left, top, right, bottom
    static SAFE: Cell<[f32; 4]> = const { Cell::new([0.0; 4]) };
    /// for LL_THUMB: the middle of everything that could be pressed in this frame
    pub static HOT: std::cell::RefCell<Option<Vec<Vec2>>> = const { std::cell::RefCell::new(None) };
    /// what a sheet may draw on, in real pixels
    pub static OUTER: Cell<Option<(i32, i32, i32, i32)>> = const { Cell::new(None) };
}

/// Is the game played with fingers?
pub fn on() -> bool {
    ON.load(Relaxed)
}
pub fn wish() -> u8 {
    WISH.load(Relaxed)
}
/// Left, top, right, bottom.
pub fn safe() -> [f32; 4] {
    SAFE.get()
}
/// Is the device one that is touched?
fn device() -> bool {
    #[cfg(target_arch = "wasm32")]
    return web::coarse();
    #[cfg(not(target_arch = "wasm32"))]
    std::env::var("LL_TOUCH").is_ok_and(|v| v != "0")
}
fn decide() {
    ON.store(match wish() { 1 => true, 2 => false, _ => device() }, Relaxed);
}
pub fn start() {
    #[cfg(target_arch = "wasm32")]
    WISH.store(web::touch_wish().min(2), Relaxed);
    decide();
}
pub fn choose(w: u8) {
    WISH.store(w, Relaxed);
    #[cfg(target_arch = "wasm32")]
    web::keep_touch_wish(w);
    decide();
}

/// Tell LL_THUMB that this can be pressed.
pub fn hot(r: Rect) {
    HOT.with_borrow_mut(|h| {
        if let Some(h) = h {
            let c = r.center();
            h.push(macroquad::window::layer().map_or(c, |l| vec2(l.x, l.y) + c * l.k));
        }
    });
}

/// Height of the bar along the top.
pub fn top_h() -> f32 {
    if on() { 42.0 + safe()[1] } else { 56.0 }
}
/// Side of the small map.
pub fn mini_w() -> f32 {
    if on() { 104.0 } else { 216.0 }
}

/// How big everything is, from the size of the screen in the browser's own units (about 160 to the inch).
pub fn measure_screen() {
    let menu = display::get().menu as f32 / 100.0;
    if !on() {
        set_unit_scale(None);
        SAFE.set([0.0; 4]);
        return;
    }
    let (pw, ph) = macroquad::window::screen_size();
    #[cfg(target_arch = "wasm32")]
    let (ratio, inset) = (web::ratio(), web::insets());
    #[cfg(not(target_arch = "wasm32"))]
    let (ratio, inset) = {
        let f = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<f32>().ok());
        let n = f("LL_NOTCH").unwrap_or(0.0);
        (f("LL_DPR").unwrap_or(1.0), [n, 0.0, n, n * 0.44])
    };
    let (w, h) = (pw / ratio, ph / ratio);
    let room = ((w - inset[0] - inset[2]) / 740.0).min(h / 350.0);
    // small phones get everything a little smaller, tablets bigger
    let k = if room < 1.0 { room.max(0.55) } else { (w / 1000.0).min(h / 560.0).clamp(1.0, 1.6) };
    let k = (k * menu).clamp(0.55, room.max(0.55));
    let unit = ((ratio * k * 20.0 + 0.001).floor() / 20.0).max(0.4);
    set_unit_scale(Some(unit));
    let to = ratio / unit;
    SAFE.set(inset.map(|i| (i * to).round()));
}

// ---------- words ----------
/// Texts name keys and clicks. For fingers those go away or become taps. (Longest first where one holds another.)
const SAY: [(&str, &str); 26] = [
    (" Then set a Mixing lab to it with [ and ].", " Then pick it on a Mixing lab, under Next recipe."),
    ("Click again to confirm", "Tap again to confirm"),
    ("Right click ground to move, right click an enemy to attack.", "Tap the ground to move, tap an enemy to attack."),
    ("Right click the map to set a rally point.", "Hold a finger on the map to set a rally point."),
    ("Click a building or crew member.", "Tap a building or crew member."),
    ("Drag a box over the buildings to delete, or click them one by one. Double-click marks every one of that type on screen.", "Drag a box over the buildings to delete, or tap them one by one. Double-tap marks every one of that type on screen."),
    ("Shift+drag unmarks.", "Unmark takes them off again."),
    ("Press again to delete", "Tap again to delete"),
    (" Press L to see what you can buy.", " Tap Land to see what you can buy."),
    (" (press L to see what you can buy)", ". Tap Land to see what you can buy"),
    ("Buying land: click a gold block to buy it. L or Esc when you are done.", "Buying land: tap a gold block to look at it."),
    (": press Delete twice", ""),
    ("Click to buy this land", "Build to buy this land"),
    ("  (click to talk)", "  (tap to talk)"),
    ("Click people with a ?", "Tap people with a ?"),
    ("Click them to talk", "Tap them to talk"),
    ("Press CONFIRM LAUNCH", "Tap CONFIRM LAUNCH"),
    ("Click for your fronts", "Tap for your fronts"),
    ("Click to bribe them", "Tap to bribe them"),
    ("Click to buy", "Tap to buy"),
    (" J sends crew to the marker", " Send crew to the marker"),
    (" Press F3 until it says Ultra Low graphics.", " Pick Ultra Low graphics in the pause menu."),
    (" Press F3 to change to Low graphics.", " Pick Low graphics in the pause menu."),
    (" Shift+", " Tap Groups, then "),
    ("click or Esc to skip", "tap to skip"),
    ("extends your laced bomb (E)", "extends your laced bomb"),
];
const KEYS: [&str; 36] = [
    "Esc", "G or Esc", "G", "U", "R", "K", "V", "T", "J", "Q", "E", "N", "M", "P", "H", "L", "O", "C", "B", "Del", "Space", "Enter", "Bksp", "Backspace", "Shift+U", "F1", "F3", "F4", "F5", "F11", "[", "]", "F3 to change", "Shift", "Alt", "F2",
];
/// The same words for someone without a keyboard.
pub fn words(s: &str) -> Cow<'_, str> {
    if !on() || !(s.contains(" (") || s.contains("lick") || s.contains("ress ") || s.contains("Shift+") || s.contains(" J ")) {
        return Cow::Borrowed(s);
    }
    let mut o = s.to_string();
    for (a, b) in SAY {
        if o.contains(a) {
            o = o.replace(a, b);
        }
    }
    let mut from = 0;
    while let Some(i) = o[from..].find(" (").map(|i| i + from) {
        let Some(n) = o[i + 2..].find(')') else { break };
        if KEYS.contains(&&o[i + 2..i + 2 + n]) {
            o.replace_range(i..i + 3 + n, "");
        } else {
            from = i + 2;
        }
    }
    Cow::Owned(o)
}

// ---------- fingers ----------
/// Moving this far makes it a drag.
const SLOP: f32 = 9.0;
/// Holding still this long makes it a long press.
const HOLD: f64 = 0.42;
/// Where the mouse is when nothing is touched: over nothing.
pub const AWAY: Vec2 = vec2(-9999.0, -9999.0);

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Owner {
    #[default]
    None,
    /// it went down on a panel
    Ui,
    /// it moves a list
    List,
    /// it went down on the map
    World,
}
#[derive(Clone, Copy)]
struct Finger {
    id: u64,
    at: Vec2,
}
#[derive(Clone, Copy, Default)]
struct Scroll {
    pos: f32,
    vel: f32,
    /// how far it can go, found when it was last drawn
    most: f32,
    seen: f64,
}
/// Two fingers: the spot between them, how much further apart they are than a frame ago, and how the spot moved.
#[derive(Clone, Copy)]
pub struct Pinch {
    pub mid: Vec2,
    pub wider: f32,
    pub step: Vec2,
}

#[derive(Default)]
pub struct Touch {
    fingers: Vec<Finger>,
    /// a finger is down; where it is, where it went down and how far it came since the last frame
    pub down: bool,
    pub at: Vec2,
    pub start: Vec2,
    pub step: Vec2,
    t0: f64,
    /// it moved, and at first mostly up or down
    pub drag: bool,
    pub upright: bool,
    /// this frame: let go without moving, held long enough, or a drag that ended
    pub tap: bool,
    pub hold: bool,
    pub drop: bool,
    held: bool,
    /// nothing more comes of this touch
    pub spent: bool,
    /// it is reading a tooltip
    reading: bool,
    /// the box came from a long press: one box, then back to moving the map
    pub once: bool,
    pub owner: Owner,
    pub pinch: Option<Pinch>,
    lists: HashMap<String, Scroll>,
    /// what the panels cover, as drawn last and as being drawn now
    cover: Vec<Rect>,
    covering: Vec<Rect>,
    /// the map glides on after a quick drag
    fling: Vec2,
    /// ... or towards a place (units still to go)
    pub nudge: f32,

    // ---- switches that stand in for keys that are held down ----
    /// drags draw a box and taps add to what is picked
    pub boxing: bool,
    /// crew walk without stopping to fight (Alt)
    pub walk: bool,
    /// go on placing the same building (Shift)
    pub keep: bool,
    /// boxes and taps take marks off (Shift, when deleting)
    pub unmark: bool,

    // ---- what is open ----
    pub build: bool,
    pub more: bool,
    pub groups: bool,
    /// what is known about the crew that is picked
    pub info: bool,
    /// where on the land the next building goes, and whether this drag moves it
    pub aim: Option<(f32, f32)>,
    pub grab: bool,
    grab_off: Vec2,
    /// what the map has to say about it
    pub note: Option<(String, Color)>,
    /// status lines along the top, so that messages go under them
    pub lines: usize,
    /// the Empire tab that was last brought into view
    pub tab_seen: Option<usize>,
    /// look at the city while it stands still
    pub peek: bool,
    /// when photo mode began
    pub shown: f32,
    /// a finger that is not there, for tests
    pub fake: Option<Option<Vec2>>,
    /// when the page went out of sight, in seconds; 0 while it is seen
    away: f64,
    /// the block picked while buying land
    pub block: Option<(usize, usize)>,
}

impl Touch {
    /// Work out what the fingers did since the last frame.
    pub fn tick(&mut self) {
        let k = unit_scale();
        let now = get_time();
        let mut live: Vec<Finger> = vec![];
        // fingers that came and went between two frames still count
        let mut quick = None;
        for t in touches() {
            let f = Finger { id: t.id, at: t.position / k };
            match t.phase {
                TouchPhase::Ended => {
                    if !self.fingers.iter().any(|o| o.id == f.id) {
                        quick = Some(f.at);
                    }
                }
                TouchPhase::Cancelled => self.spent = true,
                _ => live.push(f),
            }
        }
        // the mouse is a finger too
        let m: Vec2 = mouse_position().into();
        if is_mouse_button_down(MouseButton::Left) {
            live.push(Finger { id: u64::MAX, at: m });
        }
        if let Some(f) = self.fake {
            quick = None;
            live = f.map(|at| Finger { id: 1, at }).into_iter().collect();
        }
        live.sort_by_key(|f| self.fingers.iter().position(|o| o.id == f.id).unwrap_or(99));
        (self.tap, self.hold, self.drop, self.pinch, self.step) = (false, false, false, None, Vec2::ZERO);
        let was = std::mem::take(&mut self.fingers);
        if was.is_empty() && !live.is_empty() {
            // a new touch
            let at = live[0].at;
            (self.down, self.at, self.start, self.t0) = (true, at, at, now);
            (self.drag, self.held, self.spent, self.grab, self.reading) = (false, false, false, false, false);
            self.owner = if self.over(at) { Owner::Ui } else { Owner::World };
            self.fling = Vec2::ZERO;
            self.nudge = 0.0;
        } else if !live.is_empty() {
            let same = was[0].id == live[0].id;
            if live.len() > 1 {
                // two fingers: whatever the first was doing is over
                self.drop = self.drag && !self.spent && self.owner == Owner::World && was.len() == 1;
                self.spent = true;
                let old = |i: usize| was.iter().find(|o| o.id == live[i].id).map(|o| o.at);
                if let (Some(a), Some(b)) = (old(0), old(1)) {
                    let (d0, d1) = (a.distance(b).max(20.0), live[0].at.distance(live[1].at).max(20.0));
                    let (m0, m1) = ((a + b) / 2.0, (live[0].at + live[1].at) / 2.0);
                    self.pinch = Some(Pinch { mid: m1, wider: d1 / d0, step: m1 - m0 });
                }
            } else if same {
                self.step = live[0].at - was[0].at;
            }
            self.at = live[0].at;
            if !self.drag && !self.spent {
                let d = self.at - self.start;
                if d.length() > SLOP {
                    self.drag = true;
                    self.upright = d.y.abs() > d.x.abs();
                    // (without a jump at the start)
                    self.step = Vec2::ZERO;
                } else if !self.held && now - self.t0 > HOLD {
                    (self.held, self.hold) = (true, true);
                }
            }
        } else if self.down {
            self.down = false;
            if !self.spent {
                if self.drag { self.drop = true } else { self.tap = true }
            }
        } else if let Some(at) = quick {
            (self.at, self.start, self.t0, self.drag, self.spent) = (at, at, now, false, false);
            self.owner = if self.over(at) { Owner::Ui } else { Owner::World };
            self.tap = true;
        }
        self.fingers = live;
    }
    /// Is this on a panel, as far as the last frame knows?
    pub fn over(&self, p: Vec2) -> bool {
        self.cover.iter().any(|r| r.contains(p))
    }
    /// Panels say where they are while they are drawn.
    pub fn covers(&mut self, r: Rect) {
        self.covering.push(r);
    }
    pub fn frame_done(&mut self) {
        self.cover = std::mem::take(&mut self.covering);
        if !self.down {
            self.owner = Owner::None;
        }
    }
    /// The finger, for something that follows it: where it went down and where it is, if it is on a panel.
    fn on_ui(&self) -> Option<(Vec2, Vec2, bool)> {
        (self.down && !self.spent && self.owner == Owner::Ui).then_some((self.start, self.at, self.drag && !self.upright))
    }
    /// Start a list at its top again.
    pub fn rewind(&mut self, id: &str) {
        self.lists.remove(id);
    }
    pub fn scrolled(&self, id: &str) -> f32 {
        self.lists.get(id).map_or(0.0, |s| s.pos)
    }
    pub fn scroll_to(&mut self, id: &str, pos: f32) {
        self.lists.entry(id.into()).or_default().pos = pos;
    }
}

impl App {
    /// What the interface knows as the mouse: under a finger, and pressed when that lets go.
    pub fn touch_tick(&mut self) {
        measure_screen();
        simulate_mouse_with_touch(!on());
        if !on() {
            self.ui.finger = None;
            return;
        }
        self.tch.tick();
        let t = &self.tch;
        self.ui.mouse = if (t.down && !t.drag && (!t.spent || t.reading)) || t.tap { t.start } else { AWAY };
        self.ui.pressed = t.tap && t.owner != Owner::World;
        self.ui.finger = t.on_ui();
        // a tooltip was read: letting go does not press the button under it
        if self.ui.kit.tip_up.replace(false) && t.down && !t.drag {
            (self.tch.spent, self.tch.reading) = (true, true);
        }
    }

    /// Draw `f` as if it had a screen of its own, `at` on the real one, `k` times the normal size. It moves up and down
    /// under a finger when it is taller than that. `tall` is its height (None: as far down as its texts go).
    pub fn sheet<R>(&mut self, id: &str, at: Rect, k: f32, tall: Option<f32>, f: impl FnOnce(&mut App) -> R) -> R {
        self.sheet_ex(id, at, k, tall, true, f)
    }
    /// The same, sideways: `wide` units wide.
    pub fn strip<R>(&mut self, id: &str, at: Rect, wide: f32, f: impl FnOnce(&mut App) -> R) -> R {
        self.sheet_ex(id, at, 1.0, Some(wide), false, f)
    }
    fn sheet_ex<R>(&mut self, id: &str, at: Rect, k: f32, long: Option<f32>, upright: bool, f: impl FnOnce(&mut App) -> R) -> R {
        // sizes of letters come in steps
        let u = unit_scale();
        let k = ((k * u * 20.0).round() / 20.0).max(0.3) / u;
        let now = get_time();
        let t = &mut self.tch;
        let mut s = t.lists.get(id).copied().unwrap_or_default();
        if now - s.seen > 0.5 && s.seen > 0.0 && !self.ui.kit.still {
            // it was closed in the meantime
            s = Scroll { most: s.most, ..Default::default() };
        }
        let len = if upright { at.h } else { at.w };
        if let Some(l) = long {
            s.most = (l * k - len).max(0.0);
        }
        let dt = get_frame_time().clamp(0.001, 0.05);
        let mine = at.contains(t.start);
        if t.down && t.drag && !t.spent && mine && s.most > 0.0 && ((t.owner == Owner::Ui && t.upright == upright) || t.owner == Owner::List) {
            t.owner = Owner::List;
            let d = if upright { t.step.y } else { t.step.x };
            s.pos -= d;
            s.vel = s.vel * 0.6 - d / dt * 0.4;
        } else {
            // it rolls on a little
            s.pos += s.vel * dt;
            s.vel *= (-4.5 * dt).exp();
            if s.vel.abs() < 6.0 || (t.down && mine) {
                s.vel = 0.0;
            }
        }
        let wh = mouse_wheel();
        if wh.1 != 0.0 && at.contains(mouse_position().into()) {
            s.pos -= wh.1.signum() * 60.0;
        }
        s.pos = s.pos.clamp(0.0, s.most);
        s.seen = now;
        let off = (s.pos * u).round() / u;
        // hand over the screen
        let (mouse, pressed, finger, hidden) = (self.ui.mouse, self.ui.pressed, self.ui.finger, self.ui.clip.take());
        let o = if upright { vec2(at.x, at.y - off) } else { vec2(at.x - off, at.y) };
        let inside = at.contains(mouse);
        self.ui.mouse = if inside { (mouse - o) / k } else { AWAY };
        self.ui.pressed = pressed && inside;
        self.ui.finger = finger.filter(|t| at.contains(t.0)).map(|t| ((t.0 - o) / k, (t.1 - o) / k, t.2));
        let (w, h) = if upright { (at.w / k, long.unwrap_or(at.h / k).max(at.h / k)) } else { (long.unwrap_or(at.w / k).max(at.w / k), at.h / k) };
        let outer = ((at.x * u) as i32, (at.y * u) as i32, (at.w * u).ceil() as i32, (at.h * u).ceil() as i32);
        let before = OUTER.replace(Some(outer));
        let (above, maxy) = (macroquad::window::layer(), self.ui.maxy.replace(0.0));
        theme::clip_off();
        set_layer(Some(Layer { x: o.x, y: o.y, k, w, h }));
        let tip = self.ui.kit.take_tip();
        let r = f(self);
        // a tooltip asked for in here belongs where it is seen
        let new = self.ui.kit.take_tip().map(|(s, r)| (s, Rect::new(r.x * k + o.x, r.y * k + o.y, r.w * k, r.h * k)));
        self.ui.kit.put_tip(new.or(tip));
        set_layer(above);
        let low = self.ui.maxy.replace(maxy);
        OUTER.set(before);
        theme::clip_off();
        self.ui.mouse = mouse;
        self.ui.pressed = if inside { self.ui.pressed } else { pressed };
        (self.ui.finger, self.ui.clip) = (finger, hidden);
        if long.is_none() {
            s.most = ((low + 16.0) * k - len).max(0.0);
        }
        // more that way: fade the edge, and show where this is
        if s.most > 1.0 {
            let (a, b) = (rgba(theme::PANEL_LO, 0.0), rgba(theme::PANEL_LO, 0.9));
            let left = s.most - s.pos;
            if upright {
                if left > 2.0 { theme::vfade(at.x, at.y + at.h - 18.0, at.w, 18.0, a, b) }
                let bh = (at.h * at.h / (at.h + s.most)).max(24.0);
                theme::fill(Rect::new(at.x + at.w - 4.0, at.y + (at.h - bh) * s.pos / s.most, 3.0, bh), 1.5, rgba(ACID, 0.55), rgba(ACID, 0.55));
            } else {
                if left > 2.0 { theme::hfade(at.x + at.w - 26.0, at.y, 26.0, at.h, a, b) }
                if s.pos > 2.0 { theme::hfade(at.x, at.y, 26.0, at.h, b, a) }
            }
        }
        self.tch.lists.insert(id.to_string(), s);
        r
    }
    /// A window made for a computer screen: `w` x `h` units, as big as fits here (but not too small to read) and
    /// scrolled when it is still too tall.
    pub fn roomy<R>(&mut self, id: &str, w: f32, h: f32, f: impl FnOnce(&mut App) -> R) -> R {
        if !on() {
            return f(self);
        }
        let (sw, sh) = (screen_width(), screen_height());
        let s = safe();
        let at = Rect::new(0.0, 0.0, sw, sh);
        self.tch.covers(at);
        let wide = (sw - 2.0 * s[0].max(s[2])) / w;
        let k = wide.min(1.0).min((sh / h).max(0.84));
        self.sheet(id, at, k, Some(h), f)
    }

    /// Where on the screen the pointer is, for what is drawn on the map: the finger, or the place picked for a building.
    pub fn point(&self) -> (f32, f32) {
        if !on() {
            return mouse_position();
        }
        let (sw, sh) = (screen_width() - self.side_w(), screen_height());
        match (self.mode, self.tch.aim) {
            (Mode::None | Mode::Delete, _) => self.tch.at.into(),
            (_, Some((x, y))) => self.view().w2s(x, y),
            _ => (sw / 2.0, sh / 2.0),
        }
    }
    /// How far a finger may miss.
    fn pick_near(&self, x: f32, y: f32) -> Option<u32> {
        let (g, v) = (self.g.as_ref()?, self.view());
        if let Some(id) = Self::pick(g, &v, x, y) {
            return Some(id);
        }
        // crew are small: the closest one within reach counts
        g.ents.iter().filter(|e| !e.is_b() && g.can_see(e)).map(|e| { let p = v.w2sh(e.x, e.y, 16.0); ((p.0 - x).hypot(p.1 - y), e.id) }).filter(|d| d.0 < 26.0).min_by(|a, b| a.0.total_cmp(&b.0)).map(|d| d.1)
    }
    /// Is own crew picked (orders go to them)?
    pub fn crew_sel(&self) -> bool {
        let Some(g) = self.g.as_ref() else { return false };
        self.sel.iter().any(|id| g.get(*id).is_some_and(|e| e.f == 0 && !e.is_b()))
    }

    /// Fingers on the map.
    pub fn handle_touch(&mut self, dt: f32) {
        // a building waits where it was put; a new one starts in the middle
        match self.mode {
            Mode::None | Mode::Delete | Mode::Land => self.tch.aim = None,
            _ if self.tch.aim.is_none() => {
                let v = self.view();
                self.tch.aim = Some(v.s2w((screen_width() - self.side_w()) / 2.0, screen_height() / 2.0));
            }
            _ => {}
        }
        if self.mode != Mode::Land {
            self.tch.block = None;
        }
        // wheel of a mouse, or two fingers
        let wh = mouse_wheel().1;
        let m: Vec2 = mouse_position().into();
        if wh != 0.0 && !self.tch.over(m) {
            self.zoom_at(m, if wh > 0.0 { 1.12 } else { 1.0 / 1.12 });
        }
        if let Some(p) = self.tch.pinch.filter(|_| self.tch.owner == Owner::World) {
            self.zoom_at(p.mid, p.wider);
            self.pan(p.step);
        }
        if self.tch.fling.length() > 8.0 {
            let f = self.tch.fling;
            self.pan(f * dt);
            self.tch.fling *= (-5.0 * dt).exp();
        }
        if self.tch.nudge.abs() > 0.5 {
            let k = self.tch.nudge * (1.0 - (-9.0 * dt).exp());
            self.tch.nudge -= k;
            self.cx += k / self.z;
        }
        if self.tch.owner != Owner::World {
            return;
        }
        let (at, start) = (self.tch.at, self.tch.start);
        // a line of walls, a box, a throw or a building being moved; otherwise the map moves
        let line = matches!(self.mode, Mode::Place(BT::Wall) | Mode::Place(BT::Spikes));
        let boxing = matches!(self.mode, Mode::None | Mode::Delete) && self.tch.boxing;
        let throwing = matches!(self.mode, Mode::Flask | Mode::Bomb);
        if self.tch.down && self.tch.drag && !self.tch.spent {
            if boxing || line {
                if self.drag.is_none() {
                    self.drag = Some(Drag { sx: start.x, sy: start.y, btn: MouseButton::Left, cx: self.cx, cy: self.cy, moved: true, boxing });
                }
                if line {
                    self.tch.aim = Some(self.view().s2w(at.x, at.y));
                }
            } else if throwing {
                self.tch.aim = Some(self.view().s2w(at.x, at.y));
            } else {
                if self.tch.step == Vec2::ZERO && !self.tch.grab && matches!(self.mode, Mode::Place(_)) {
                    // near enough to the building: that is what moves
                    let p: Vec2 = self.point().into();
                    if p.distance(start) < 64.0 {
                        self.tch.grab = true;
                        self.tch.grab_off = p - at;
                    }
                }
                if self.tch.grab {
                    let p = at + self.tch.grab_off;
                    self.tch.aim = Some(self.view().s2w(p.x, p.y));
                    self.push_edge(at, dt);
                } else {
                    let s = self.tch.step;
                    self.pan(s);
                    self.tch.fling = self.tch.fling * 0.6 + s / dt.max(0.004) * 0.4;
                }
            }
        }
        if self.tch.down && !self.tch.drag && throwing {
            self.tch.aim = Some(self.view().s2w(at.x, at.y));
        }
        if self.tch.drop {
            if let Some(d) = self.drag.take() {
                // (a box adds to the crew that is picked, or takes marks off)
                let shift = if self.mode == Mode::Delete { self.tch.unmark } else if boxing { !self.sel.is_empty() } else { self.tch.keep };
                self.drag_done(d, at, shift);
                if self.tch.once {
                    (self.tch.boxing, self.tch.once) = (false, false);
                }
            } else if throwing {
                self.click_world(at.x, at.y, MouseButton::Left, false);
            }
        } else if self.tch.spent {
            self.drag = None;
        }
        if self.tch.hold {
            self.long_press(start);
        }
        if self.tch.tap {
            self.tap_world(start);
        }
        // the map stops where it was let go of when the finger rested first
        if self.tch.down && self.tch.step.length() < 0.3 {
            self.tch.fling *= 0.7;
        }
    }
    /// Move the map with the finger.
    fn pan(&mut self, by: Vec2) {
        self.cx -= by.x / self.z;
        self.cy -= by.y / (self.z * render::tilt().sin());
    }
    fn zoom_at(&mut self, p: Vec2, k: f32) {
        let (wx, wy) = self.view().s2w(p.x, p.y);
        self.z *= k;
        self.clamp_cam();
        let (nx, ny) = self.view().s2w(p.x, p.y);
        self.cx += wx - nx;
        self.cy += wy - ny;
    }
    /// A building held near the edge moves the map along.
    fn push_edge(&mut self, p: Vec2, dt: f32) {
        let (sw, sh) = (screen_width(), screen_height());
        let f = |v: f32, lo: f32, hi: f32| if v < lo { (v - lo) / 40.0 } else if v > hi { (v - hi) / 40.0 } else { 0.0 }.clamp(-1.0, 1.0);
        let d = vec2(f(p.x, 60.0, sw - 60.0), f(p.y, top_h() + 30.0, sh - 40.0));
        self.pan(-d * 420.0 * dt);
    }

    fn tap_world(&mut self, p: Vec2) {
        match self.mode {
            Mode::Place(_) => {
                // on the building again: put it there
                let q: Vec2 = self.point().into();
                if q.distance(p) < 26.0 {
                    self.place_now();
                } else {
                    self.tch.aim = Some(self.view().s2w(p.x, p.y));
                    self.play(Sfx::Click);
                }
            }
            Mode::Land => {
                let (x, y) = self.view().s2w(p.x, p.y);
                let b = game::bidx(x, y);
                self.tch.block = if b == self.tch.block { None } else { b };
                self.play(Sfx::Click);
            }
            Mode::Flask | Mode::Bomb => self.click_world(p.x, p.y, MouseButton::Left, false),
            Mode::Delete => self.click_world(p.x, p.y, MouseButton::Left, false),
            Mode::None => {
                let hit = self.pick_near(p.x, p.y);
                let own = |id: u32| self.g.as_ref().and_then(|g| g.get(id)).map(|e| (e.f == 0, e.is_b(), e.x, e.y));
                let mark = hit.and_then(own);
                // orders for the crew that is picked
                if self.crew_sel() && !self.tch.boxing {
                    if !matches!(mark, Some((true, ..))) {
                        let v = self.view();
                        if hit.is_none() && self.folk_click(&v, p.x, p.y) {
                            return;
                        }
                        let (x, y) = mark.map_or_else(|| v.s2w(p.x, p.y), |m| (m.2, m.3));
                        self.command(x, y);
                        return;
                    }
                }
                // a near miss counts as a hit
                let q = match mark {
                    Some((_, false, x, y)) => self.view().w2sh(x, y, 14.0),
                    _ => (p.x, p.y),
                };
                let add = self.tch.boxing && matches!(mark, Some((true, false, ..)));
                self.click_world(q.0, q.1, MouseButton::Left, add);
                // keep what was picked clear of the panel that opens for it
                if let Some((_, true, x, y)) = mark {
                    let over = self.view().w2s(x, y).0 - (screen_width() - self.side_w() - 70.0);
                    if self.side_w() > 0.0 && over > 0.0 {
                        self.tch.nudge = over;
                    }
                }
            }
        }
    }
    /// A finger held on one spot: the right mouse button, or with nothing picked the start of a box.
    fn long_press(&mut self, p: Vec2) {
        if self.mode != Mode::None {
            return;
        }
        buzz(12);
        let g = self.g.as_ref().unwrap();
        let rally = self.sel.first().and_then(|id| g.get(*id)).is_some_and(|b| b.is_b() && b.f == 0 && b.done && b.bt().is_some_and(|b| !b.d().train.is_empty()));
        if self.crew_sel() || rally {
            self.click_world(p.x, p.y, MouseButton::Right, false);
            if rally {
                self.g.as_mut().unwrap().toast("New crew will gather here.", false);
            }
            self.tch.spent = true;
        } else {
            (self.tch.boxing, self.tch.once, self.tch.drag) = (true, true, true);
        }
    }
    /// Build what is being placed at the spot picked for it.
    pub fn place_now(&mut self) {
        let Some((x, y)) = self.tch.aim else { return };
        let (sx, sy) = self.view().w2s(x, y);
        self.ui.hit_t = 0.0;
        self.click_world(sx, sy, MouseButton::Left, self.tch.keep);
    }
}

/// A short buzz, where the phone has one.
pub fn buzz(_ms: u32) {
    #[cfg(target_arch = "wasm32")]
    if on() {
        web::buzz(_ms);
    }
}

#[cfg(target_arch = "wasm32")]
impl App {
    /// The game stands still while nobody looks at the page. Somebody kept an eye on things.
    pub fn welcome_back(&mut self, leaving: bool) {
        let now = macroquad::miniquad::date::now();
        if leaving {
            self.tch.away = now;
            return;
        }
        let gone = if self.tch.away > 0.0 { now - self.tch.away } else { 0.0 };
        self.tch.away = 0.0;
        if gone < 90.0 || self.state != State::Play {
            return;
        }
        let long = if gone < 5400.0 { format!("{:.0} minutes", (gone / 60.0).max(2.0)) } else if gone < 172_800.0 { format!("{:.0} hours", gone / 3600.0) } else { format!("{:.0} days", gone / 86400.0) };
        let line = [
            "Nobody burned anything down.",
            "I told the police you were in the bath.",
            "The cat ran the place. Profits are up.",
            "I ate your sandwich. It was that or let it go to waste.",
            "I held my breath the whole time.",
        ][gone as usize % 5];
        if let Some(g) = self.g.as_mut() {
            g.toast(&format!("Skeeter: you were gone {long}. {line}"), false);
        }
    }
}
