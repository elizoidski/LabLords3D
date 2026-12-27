#![windows_subsystem = "windows"]
//! Lab Lords: a real-time, top-down base-building strategy game.
//! Run one crime empire built on made-up drug labs, grab turf, and take out six AI rivals.

#[macro_use]
mod save;
mod animals;
mod areas;
mod audio;
mod blocky;
mod builds;
mod city;
#[cfg(feature = "clip")]
mod clip;
mod defs;
mod display;
mod quirks;
mod empire;
mod faces;
mod folk;
mod folkui;
mod game;
mod grind;
mod kit;
mod landmarks;
mod hud;
mod more;
mod land;
mod low;
mod life;
mod nav;
mod neon;
mod portraits;
mod phone;
mod post;
#[cfg(windows)]
mod presence;
mod render;
mod theme;
mod touch;
mod town;
mod trailer;
mod ui7;
mod ui8;
mod ui9;
/// In the browser the recordings stay beside the page and are fetched when spoken. What stands in for one here is its
/// size (4 bytes) and its path, so the list in voice_clips.rs is the same for both. (Everything below this in the file
/// gets this macro too, so real files are built in with `core::include_bytes!`.)
#[cfg(target_arch = "wasm32")]
macro_rules! include_bytes {
    ($p:literal) => {{
        const P: &[u8] = $p.as_bytes();
        const N: [u8; 4] = (core::include_bytes!($p).len() as u32).to_le_bytes();
        const B: [u8; 4 + P.len()] = {
            let mut b = [0; 4 + P.len()];
            let mut i = 0;
            while i < b.len() {
                b[i] = if i < 4 { N[i] } else { P[i - 4] };
                i += 1;
            }
            b
        };
        &B
    }};
}
mod voice_clips;
mod voices;
mod weather;
#[cfg(target_arch = "wasm32")]
mod web;
mod world3d;

use defs::*;
use game::*;
use macroquad::audio::{load_sound_from_bytes, play_sound, set_sound_volume, PlaySoundParams, Sound};
use macroquad::prelude::*;
use portraits::Face;
use render::*;
use theme::{icon, Ic, DIM, GOLD, MUTED};

/// Is our window the active one, with the pointer in it or just past its edge?
#[cfg(windows)]
fn cursor_near_window() -> bool {
    #[repr(C)]
    struct Pt(i32, i32);
    #[repr(C)]
    struct Rc(i32, i32, i32, i32);
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetActiveWindow() -> isize;
        fn GetForegroundWindow() -> isize;
        fn GetCursorPos(p: *mut Pt) -> i32;
        fn ScreenToClient(h: isize, p: *mut Pt) -> i32;
        fn GetClientRect(h: isize, r: *mut Rc) -> i32;
    }
    const PAST: i32 = 24;
    unsafe {
        let h = GetActiveWindow();
        if h == 0 || h != GetForegroundWindow() {
            return false;
        }
        let (mut p, mut r) = (Pt(0, 0), Rc(0, 0, 0, 0));
        GetCursorPos(&mut p) != 0 && ScreenToClient(h, &mut p) != 0 && GetClientRect(h, &mut r) != 0 && p.0 >= -PAST && p.1 >= -PAST && p.0 <= r.2 + PAST && p.1 <= r.3 + PAST
    }
}
#[cfg(target_arch = "wasm32")]
fn cursor_near_window() -> bool {
    web::pointer_in()
}
#[cfg(not(any(windows, target_arch = "wasm32")))]
fn cursor_near_window() -> bool {
    true
}

/// The browser version? It has no window to close, and the browser keeps Ctrl+number for its tabs.
const WEB: bool = cfg!(target_arch = "wasm32");

/// Width of the panel on the right (`side_w` knows if it is there).
const SIDE_W: f32 = 300.0;
use touch::{mini_w, top_h};

struct Ui {
    title: Font,
    body: Font,
    mouse: Vec2,
    pressed: bool,
    /// when a button last took a click
    hit_t: f64,
    /// v9: lowest text baseline drawn since the last reset (for panel scrolling)
    maxy: std::cell::Cell<f32>,
    /// v9: only this area takes the mouse while set (scrolled panels)
    clip: Option<Rect>,
    /// a finger that is down on a panel: where it went down, where it is, and if it moves sideways (touch.rs)
    finger: Option<(Vec2, Vec2, bool)>,
    /// eased values and the tooltip (theme.rs)
    kit: theme::Kit,
}
impl Ui {
    fn text(&self, s: &str, x: f32, y: f32, size: u16, col: Color) -> f32 {
        let s = &*touch::words(s);
        if y > self.maxy.get() {
            self.maxy.set(y);
        }
        draw_text_ex(s, x.round(), y.round(), TextParams { font: Some(&self.body), font_size: size, color: theme::tone(col), ..Default::default() }).width
    }
    fn title(&self, s: &str, x: f32, y: f32, size: u16, col: Color) -> f32 {
        draw_text_ex(s, x.round(), y.round(), TextParams { font: Some(&self.title), font_size: size, color: col, ..Default::default() }).width
    }
    fn measure(&self, s: &str, size: u16) -> f32 {
        let s = &*touch::words(s);
        measure_text(s, Some(&self.body), size, 1.0).width
    }
    fn measure_title(&self, s: &str, size: u16) -> f32 {
        measure_text(s, Some(&self.title), size, 1.0).width
    }
    /// Word-wrapped text; returns the y after the last line.
    fn wrap(&self, s: &str, x: f32, mut y: f32, w: f32, size: u16, col: Color) -> f32 {
        let s = &*touch::words(s);
        let lh = size as f32 * 1.25;
        let mut line = String::new();
        for word in s.split(' ') {
            let trial = if line.is_empty() { word.to_string() } else { format!("{} {}", line, word) };
            if self.measure(&trial, size) > w && !line.is_empty() {
                self.text(&line, x, y, size, col);
                y += lh;
                line = word.to_string();
            } else {
                line = trial;
            }
        }
        if !line.is_empty() {
            self.text(&line, x, y, size, col);
            y += lh;
        }
        y
    }
    fn hover(&self, r: Rect) -> bool {
        if let Some(c) = self.clip {
            if !c.contains(self.mouse) {
                return false;
            }
        }
        r.contains(self.mouse)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    None,
    Place(BT),
    Flask,
    Bomb,
    Land,
    /// marking buildings to sell them all at once
    Delete,
}
#[derive(Clone, Copy, PartialEq)]
enum State {
    Menu,
    Play,
    End,
}
struct Drag {
    sx: f32,
    sy: f32,
    btn: MouseButton,
    cx: f32,
    cy: f32,
    moved: bool,
    boxing: bool,
}

struct App {
    ui: Ui,
    g: Option<Game>,
    state: State,
    cx: f32,
    cy: f32,
    z: f32,
    sel: Vec<u32>,
    tab: usize,
    mode: Mode,
    drag: Option<Drag>,
    paused: bool,
    music_on: bool,
    voice: voices::Voices,
    heat: f32,
    /// city sounds: rain, fairground, helicopter (loops), thunder, horn
    amb: Vec<Sound>,
    amb_mix: [f32; audio::CITY_N],
    /// seconds until the thunder; 0 while the flash lasts, -1 ready for the next one
    bolt: f32,
    horn_cd: f32,
    /// seconds until the next siren far off in the city
    siren_cd: f32,
    decor: Vec<Decor>,
    fog_img: Image,
    fog_tex: Texture2D,
    mus_base: Option<Sound>,
    mus_heat: Option<Sound>,
    /// calm, tense and police stems
    mus_extra: Vec<Sound>,
    /// current volume of base, heat, calm, tense, police, raid
    mix: [f32; 6],
    /// v8: the cinematic on screen
    cine: Option<ui8::CinePlay>,
    /// v9: tutorial step, how long it's been up, when its task got done, where things stood when it began
    tut: Option<usize>,
    tut_on: bool,
    tut_age: f32,
    tut_done_t: f32,
    tut_base: (f32, f32, f32, i32, i32, i32, u32),
    /// right-click orders given (the tutorial watches for one)
    cmds: u32,
    talk_age: f32,
    talk_new: bool,
    haggle_seen: Option<(String, bool)>,
    haggle_age: f32,
    /// control tips in the top left: (text, age), and which ones already showed
    tips: Vec<(String, f32)>,
    tips_seen: Vec<&'static str>,
    /// the title screen is up (before the menu)
    title: bool,
    sfx: Vec<Sound>,
    end_t: f32,
    t: f32,
    /// open Empire panel tab
    panel: Option<usize>,
    /// a storefront lot picked on the map
    lot_sel: Option<usize>,
    hit_man: usize,
    emp_scroll: usize,
    /// buildings marked in delete mode
    marks: std::collections::HashSet<u32>,
    /// time not yet played on Ultra Low
    owed: f32,
    /// control groups (Ctrl+number saves, Shift+number recalls)
    groups: Vec<Vec<u32>>,
    /// F1 keyboard help overlay
    help: bool,
    /// v8: snap buildings to a grid and to each other (B toggles)
    build_lock: bool,
    /// v8: a risky button pressed once, waiting for a second press: (what, when)
    confirm: Option<(String, f64)>,
    /// v8: time of the last click a panel or button used, so it can't fall through to the map
    ui_click_t: f64,
    /// an action triggered by a hotkey, handled by the selection panel
    key_act: Option<(&'static str, usize)>,
    /// time and target of the last left click (for double-click select)
    last_click: (f64, u32),
    vignette: Texture2D,
    post: post::Post,
    /// the 3D renderer's memory, and how many faces it drew last frame
    scene: world3d::Scene,
    scene_parts: usize,
    /// F2: hide every panel and label and just look at the city
    photo: bool,
    /// the map, area titles, fades and settings (hud.rs)
    hud: hud::Hud,
    /// fingers, and what is open on a phone (touch.rs)
    tch: touch::Touch,
}

fn cap_first(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

fn sfx_index(s: Sfx) -> usize {
    match s {
        Sfx::Shot => 0,
        Sfx::Punch => 1,
        Sfx::Boom => 2,
        Sfx::Click => 3,
        Sfx::Err => 4,
        Sfx::Build => 5,
        Sfx::Done => 6,
        Sfx::Cash => 7,
        Sfx::Throw => 8,
        Sfx::Alarm => 9,
        Sfx::Riser => 10,
        Sfx::Impact => 11,
    }
}

/// Zoom-scaled text snaps to a few sizes, all baked into the glyph atlas at startup.
const ZOOM_SIZES: [u16; 14] = [9, 10, 12, 14, 16, 18, 20, 24, 28, 32, 36, 42, 48, 56];
fn qsize(s: f32) -> u16 {
    *ZOOM_SIZES.iter().min_by(|a, b| (**a as f32 - s).abs().partial_cmp(&(**b as f32 - s).abs()).unwrap()).unwrap()
}
/// Misclick guard: true only on the second press of the same risky action within 2.5 s.
pub fn confirm_twice(slot: &mut Option<(String, f64)>, key: &str, g: &mut Game, what: &str) -> bool {
    let now = get_time();
    if let Some((k, t)) = slot {
        if k == key && now - *t < 2.5 {
            *slot = None;
            return true;
        }
    }
    *slot = Some((key.to_string(), now));
    g.toast(&format!("Click again to confirm: {}", what), false);
    g.sfx(Sfx::Click);
    false
}
fn fmt_cash(v: f32) -> String {
    let n = v.max(0.0).floor() as i64;
    let s = n.to_string();
    let mut o = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            o.push(',');
        }
        o.push(ch);
    }
    format!("${}", o)
}
fn build_desc(k: BT) -> String {
    let d = k.d();
    if k.is_lab() {
        format!("Cooks {}. +${:.1}/s at level 1. Tier {} (needs Compound {}). Raiders who burn it steal ${}.", d.product, d.inc, d.req, d.req, (d.cost as f32 * 0.6) as i32)
    } else {
        d.desc.to_string()
    }
}
fn clock(t: f32) -> String {
    format!("{}:{:02}", (t / 60.0) as i32, (t % 60.0) as i32)
}

impl App {
    fn view(&self) -> View {
        let sh = self.g.as_ref().map(|g| g.shake).unwrap_or(0.0).min(1.0);
        let (ox, oy) = if sh > 0.0 { ((self.t * 53.0).sin() * sh * 14.0 / self.z, (self.t * 41.0).cos() * sh * 10.0 / self.z) } else { (0.0, 0.0) };
        View { cx: self.cx + ox, cy: self.cy + oy, z: self.z, sw: screen_width(), sh: screen_height() }
    }
    fn play(&self, s: Sfx) {
        if let Some(snd) = self.sfx.get(sfx_index(s)) {
            play_sound(snd, PlaySoundParams { looped: false, volume: 0.45 * self.hud.vol[1] });
        }
    }
    fn start_game(&mut self, d: Diff) {
        self.g = Some(Game::new(d));
        // for play-tests
        if let Some(v) = std::env::var("LL_CASH").ok().and_then(|v| v.parse().ok()) {
            let g = self.g.as_mut().unwrap();
            g.cash[0] = v;
            if std::env::var("LL_FOE").is_ok() {
                g.add_b(BT::Stash, 1, HOMES[0].0 + 330.0, HOMES[0].1 + 160.0, true);
            }
        }
        self.tips.clear();
        self.tips_seen.clear();
        self.tut = None;
        self.cine = None;
        self.talk_new = true;
        self.panel = None;
        self.cx = HOMES[0].0 + 150.0;
        self.cy = HOMES[0].1 - 150.0;
        self.z = 1.0;
        self.photo = false;
        self.scene.clear();
        self.hud.fresh();
        self.autosave_done(true);
        self.hud.saved = None;
        self.hud.auto_t = 0.0;
        // (the neon city stays up for a moment while the streets behind it are laid)
        self.hud.curtain = hud::CURTAIN;
        self.ui.snap("end", 0.0);
        self.help = false;
        self.sel.clear();
        self.mode = Mode::None;
        self.paused = false;
        self.state = State::Play;
        self.end_t = 0.0;
        self.voice.stop();
        if self.tut_on {
            self.tut_start();
        } else {
            self.g.as_mut().unwrap().lead_say("start");
        }
    }
    fn clamp_cam(&mut self) {
        self.z = self.z.clamp(0.35, 3.0);
        self.cx = self.cx.clamp(0.0, WW);
        self.cy = self.cy.clamp(0.0, WH);
    }
    fn over_ui(&self, p: Vec2) -> bool {
        if touch::on() {
            return self.tch.over(p);
        }
        let sw = screen_width();
        self.g.as_ref().map(|g| g.decision.is_some()).unwrap_or(false) || self.talk_open().map(|r| r.contains(p) || Self::talk_face(r).contains(p)).unwrap_or(false) || (self.panel.is_some() && self.empire_rect().contains(p)) || p.y < top_h() || p.x > sw - SIDE_W || self.mini_frame().contains(p) || self.hud.map || (self.paused && self.pause_rect().contains(p))
    }

    fn ent_at(g: &Game, wx: f32, wy: f32) -> Option<u32> {
        let mut best = None;
        let mut bd = f32::MAX;
        for e in &g.ents {
            if !g.can_see(e) {
                continue;
            }
            let d = match e.kind {
                Kind::B(b) => {
                    let h = b.d().s / 2.0;
                    if (wx - e.x).abs() <= h && (wy - e.y).abs() <= h { 50.0 } else { continue }
                }
                Kind::U(u) => {
                    let d = (wx - e.x).hypot(wy - e.y);
                    if d > u.d().r + 10.0 { continue }
                    d
                }
            };
            if d < bd {
                bd = d;
                best = Some(e.id);
            }
        }
        best
    }

    fn command(&mut self, wx: f32, wy: f32) {
        self.cmds += 1;
        let g = self.g.as_mut().unwrap();
        let us: Vec<u32> = self.sel.iter().copied().filter(|id| g.get(*id).map(|e| !e.is_b() && e.f == 0).unwrap_or(false)).collect();
        let target = Self::ent_at(g, wx, wy);
        if us.is_empty() {
            if let Some(b) = self.sel.first().and_then(|id| g.get_mut(*id)) {
                if b.is_b() && b.f == 0 && !b.bt().unwrap().d().train.is_empty() {
                    b.rally = Some(vec2(wx, wy));
                    g.sfx(Sfx::Click);
                }
            }
            return;
        }
        if let Some(tid) = target {
            let (tf, tx, ty) = { let t = g.get(tid).unwrap(); (t.f, t.x, t.y) };
            if tf != 0 {
                for id in &us {
                    if let Some(u) = g.get_mut(*id) {
                        u.order = Order::Atk(tid);
                        u.tg = tid;
                    }
                }
                g.fx.push(Fx::new(FxK::Die, tx, ty, 0.4, 0.0, BAD));
                g.sfx(Sfx::Click);
                return;
            }
        }
        // formation: a wide block facing the way you're moving, tough melee up front,
        // shooters behind, medics at the back
        let force = is_key_down(KeyCode::LeftAlt) || is_key_down(KeyCode::RightAlt) || (touch::on() && self.tch.walk);
        let attack = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
        let mut list: Vec<(u32, i32, f32, f32)> = us.iter().filter_map(|id| g.get(*id)).map(|u| {
            let ut = u.ut().unwrap();
            let rank = match ut { UT::Enforcer | UT::Swat => 0, UT::Thug | UT::Biker | UT::Chem => 1, UT::Medic => 3, _ => 2 };
            (u.id, rank, u.x, u.y)
        }).collect();
        let n = list.len();
        let (cx, cy) = (list.iter().map(|u| u.2).sum::<f32>() / n as f32, list.iter().map(|u| u.3).sum::<f32>() / n as f32);
        let fa = (wy - cy).atan2(wx - cx);
        let (fx, fy) = (fa.cos(), fa.sin());
        let (sx, sy) = (-fy, fx);
        list.sort_by_key(|u| u.1);
        let cols = ((n as f32 * 2.0).sqrt().ceil() as usize).max(1).min(n);
        for (i, (id, _, _, _)) in list.iter().enumerate() {
            let row = (i / cols) as f32;
            let in_row = (n - (i / cols) * cols).min(cols);
            let col = (i % cols) as f32 - (in_row as f32 - 1.0) / 2.0;
            let (ox, oy) = (sx * col * 30.0 - fx * row * 30.0, sy * col * 30.0 - fy * row * 30.0);
            if let Some(u) = g.get_mut(*id) {
                u.order = if force && !attack { Order::Move(wx + ox, wy + oy) } else { Order::AMove(wx + ox, wy + oy) };
                u.tg = 0;
                u.retreat = false;
            }
        }
        g.fx.push(Fx::new(FxK::Die, wx, wy, 0.4, 0.0, if force { c(0x7fd8ff) } else { ACID }));
        g.sfx(Sfx::Click);
    }

    fn start_place(&mut self, k: BT) {
        let g = self.g.as_mut().unwrap();
        if !g.req_ok(k, 0) {
            g.toast("Acid lab needs Compound level 2.", true);
            g.sfx(Sfx::Err);
            return;
        }
        if g.cash[0] < g.build_cost(k, 0) {
            g.toast("Not enough cash.", true);
            g.sfx(Sfx::Err);
            return;
        }
        g.sfx(Sfx::Click);
        self.mode = Mode::Place(k);
    }
    fn start_bomb(&mut self) {
        let g = self.g.as_mut().unwrap();
        if g.ai[0].bomb_cd > 0.0 {
            g.sfx(Sfx::Err);
            let s = format!("Laced bomb ready in {}s.", g.ai[0].bomb_cd.ceil());
            g.toast(&s, false);
        } else {
            self.mode = Mode::Bomb;
        }
    }
    fn start_flask(&mut self) {
        let g = self.g.as_mut().unwrap();
        match g.hero() {
            None => g.toast(&format!("{} is down.", ldr().short), true),
            Some(h) if h.acd > 0.0 => g.sfx(Sfx::Err),
            _ => self.mode = Mode::Flask,
        }
    }
    fn click_world(&mut self, sx: f32, sy: f32, btn: MouseButton, shift: bool) {
        // a click a button just used never also lands on the map
        if btn == MouseButton::Left && get_time() - self.ui.hit_t < 0.25 {
            return;
        }
        let v = self.view();
        let side = self.side_w();
        if btn == MouseButton::Left && !shift && self.mode == Mode::None && Self::pick(self.g.as_ref().unwrap(), &v, sx, sy).is_none() && self.folk_click(&v, sx, sy) {
            return;
        }
        let (wx, wy) = v.s2w(sx, sy);
        if btn == MouseButton::Right {
            if self.mode != Mode::None {
                self.mode = Mode::None;
                return;
            }
            // aim at what was clicked, not at the ground behind it
            let (wx, wy) = self.g.as_ref().and_then(|g| Self::pick(g, &v, sx, sy).and_then(|id| g.get(id))).map(|e| (e.x, e.y)).unwrap_or((wx, wy));
            self.command(wx, wy);
            return;
        }
        let g = self.g.as_mut().unwrap();
        match self.mode {
            Mode::Place(k) => {
                let (x, y) = g.snap_place(k, wx, wy, self.build_lock);
                if g.cash[0] >= g.build_cost(k, 0) && g.can_place(k, 0, x, y) {
                    g.cash[0] -= g.build_cost(k, 0);
                    g.add_b(k, 0, x, y, false);
                    g.st.built += 1;
                    g.sfx(Sfx::Build);
                    if !shift {
                        self.mode = Mode::None;
                    }
                } else if let Some((_, lp)) = g.land_needed(k, x, y).filter(|_| g.can_place_ex(k, 0, x, y, false) && g.req_ok(k, 0)) {
                    // v9: build past your edge and the block gets bought for you
                    let total = lp + g.build_cost(k, 0);
                    if g.cash[0] < total {
                        g.sfx(Sfx::Err);
                        g.toast(&format!("Buying this block and building costs {}. You have {}.", fmt_cash(total), fmt_cash(g.cash[0])), true);
                    } else if lp < g.cash[0] * 0.4 || confirm_twice(&mut self.confirm, &format!("bb{}_{}", x as i32 / 400, y as i32 / 400), g, &format!("buy this land for {} and build", fmt_cash(lp))) {
                        if g.buy_and_build(k, x, y) {
                            g.toast(&format!("Bought the block for {} and started building.", fmt_cash(lp)), false);
                            if !shift {
                                self.mode = Mode::None;
                            }
                        } else {
                            g.sfx(Sfx::Err);
                        }
                    }
                } else {
                    g.sfx(Sfx::Err);
                    let msg = if !g.req_ok(k, 0) {
                        format!("Needs Compound level {}.", k.d().req)
                    } else if g.cash[0] < g.build_cost(k, 0) {
                        "Not enough cash.".to_string()
                    } else if !g.land_ok(k, x, y) {
                        "Not your land, and it doesn't touch yours. Press L to see what you can buy.".to_string()
                    } else {
                        "Too close to another building.".to_string()
                    };
                    g.toast(&msg, true);
                }
                return;
            }
            Mode::Land => {
                if let Some((bx, by)) = game::bidx(wx, wy) {
                    let p = g.can_buy_land(bx, by).unwrap_or(0.0);
                    if p < g.cash[0] * 0.4 || confirm_twice(&mut self.confirm, &format!("land{}_{}", bx, by), g, &format!("buy this block for {}", fmt_cash(p))) {
                        g.buy_land(bx, by);
                    }
                }
                return;
            }
            Mode::Flask => {
                g.throw_flask(wx, wy);
                self.mode = Mode::None;
                return;
            }
            Mode::Bomb => {
                if !g.laced_bomb(0, wx, wy) {
                    g.sfx(Sfx::Err);
                    let msg = if g.ai[0].bomb_cd > 0.0 { "Laced bomb is reloading." } else { "Out of range: aim near your Compound or a Laced launcher." };
                    g.toast(msg, true);
                }
                self.mode = Mode::None;
                return;
            }
            Mode::Delete => {
                let own = |id: &u32| g.get(*id).is_some_and(|e| Game::sell_value(e).is_some());
                // crew standing in front of a building do not get in the way
                let hit = Self::pick(g, &v, sx, sy).filter(own).or_else(|| {
                    g.ents.iter().find(|e| Game::sell_value(e).is_some() && e.bt().is_some_and(|b| (wx - e.x).abs() <= b.d().s / 2.0 && (wy - e.y).abs() <= b.d().s / 2.0)).map(|e| e.id)
                });
                let Some(id) = hit else {
                    let what = Self::pick(g, &v, sx, sy).and_then(|id| g.get(id)).filter(|e| e.f == 0 && e.is_b()).map(|e| e.name().to_string());
                    if let Some(n) = what {
                        g.toast(&format!("The {n} can't be sold."), true);
                        g.sfx(Sfx::Err);
                    }
                    return;
                };
                let now = get_time();
                if self.last_click.1 == id && now - self.last_click.0 < 0.35 {
                    // double-click: every building of that type on screen
                    let k = g.get(id).unwrap().kind;
                    let area = Rect::new(0.0, top_h(), screen_width() - side, screen_height() - top_h());
                    self.marks.extend(g.ents.iter().filter(|e| e.kind == k && Game::sell_value(e).is_some() && area.contains(v.w2s(e.x, e.y).into())).map(|e| e.id));
                    self.last_click = (0.0, 0);
                } else {
                    if !self.marks.remove(&id) {
                        self.marks.insert(id);
                    }
                    self.last_click = (now, id);
                }
                g.sfx(Sfx::Click);
                return;
            }
            Mode::None => {}
        }
        self.lot_sel = None;

        let hit = Self::pick(g, &v, sx, sy);
        if let Some(i) = Self::pick_lot(g, &v, sx, sy).filter(|_| hit.is_none()) {
            if g.lot_owner(i).is_none() && g.is_exp(g.lots[i].1, g.lots[i].2) {
                self.lot_sel = Some(i);
                self.sel.clear();
                g.sfx(Sfx::Click);
                return;
            }
        }
        let now = get_time();
        if let Some(id) = hit {
            if self.last_click.1 == id && now - self.last_click.0 < 0.35 {
                // double-click: every crew member of that type on screen
                if let Some(k) = g.get(id).filter(|e| e.f == 0 && !e.is_b()).map(|e| e.kind) {
                    let area = Rect::new(0.0, top_h(), screen_width() - side, screen_height() - top_h());
                    self.sel = g.ents.iter().filter(|e| e.f == 0 && e.kind == k && area.contains(v.w2sh(e.x, e.y, 14.0).into())).map(|e| e.id).collect();
                    self.last_click = (0.0, 0);
                    g.sfx(Sfx::Click);
                    return;
                }
            }
            self.last_click = (now, id);
        }
        match hit {
            Some(id) if g.get(id).unwrap().f == 0 => {
                let is_u = !g.get(id).unwrap().is_b();
                if shift && is_u {
                    if self.sel.contains(&id) {
                        self.sel.retain(|x| *x != id);
                    } else {
                        self.sel.retain(|x| g.get(*x).map(|e| !e.is_b()).unwrap_or(false));
                        self.sel.push(id);
                    }
                } else {
                    self.sel = vec![id];
                    if g.hero().is_some_and(|h| h.id == id) {
                        self.voice.picked();
                    }
                }
                g.sfx(Sfx::Click);
            }
            Some(id) => self.sel = vec![id],
            None => self.sel.clear(),
        }
    }

    fn handle_input(&mut self, dt: f32) {
        let (mx, my) = mouse_position();
        let m = vec2(mx, my);
        let shift = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
        // keyboard
        let sp = 650.0 / self.z * dt;
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) { self.cy -= sp; }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) { self.cy += sp; }
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) { self.cx -= sp; }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) { self.cx += sp; }
        // edge scroll
        let (sw, sh) = (screen_width(), screen_height());
        let (mut ex, mut ey) = (0.0, 0.0);
        if mx <= 3.0 { ex -= sp; }
        if mx >= sw - 3.0 { ex += sp; }
        if my <= 3.0 { ey -= sp; }
        if my >= sh - 3.0 { ey += sp; }
        // only while the pointer really is at the edge: once it leaves the window the last
        // position we were told about stays stuck there, and the map would scroll forever
        if (ex != 0.0 || ey != 0.0) && !touch::on() && cursor_near_window() {
            self.cx += ex;
            self.cy += ey;
        }
        if is_key_down(KeyCode::PageUp) { render::set_tilt(render::tilt() + dt * 0.6); }
        if is_key_down(KeyCode::PageDown) { render::set_tilt(render::tilt() - dt * 0.6); }
        if is_key_pressed(KeyCode::End) { render::set_tilt(render::PITCH); }
        // on a slow PC, say once that there is a lighter setting
        if !low::ultra() && !self.post.auto_off && !touch::on() && std::env::var("LL_TEST").is_err() {
            self.post.slow = if get_frame_time() > 1.0 / 30.0 { self.post.slow + get_frame_time().min(0.25) } else { (self.post.slow - get_frame_time()).max(0.0) };
            if self.post.slow > 6.0 {
                self.post.auto_off = true;
                let g = self.g.as_mut().unwrap();
                g.toast(if low::low() { "Running slow? Press F3 until it says Ultra Low graphics." } else { "Running slow? Press F3 to change to Low graphics." }, false);
            }
        }
        if is_key_pressed(KeyCode::F5) {
            self.save_game();
        }
        if is_key_pressed(KeyCode::F3) {
            self.set_graphics(low::next());
            let g = self.g.as_mut().unwrap();
            g.toast(match low::gfx() { low::Gfx::Ultra => "Ultra Low graphics (F3 to change), for the slowest computers", low::Gfx::Low => "Low graphics (F3 to change), made for slow computers", low::Gfx::Medium => "Medium graphics (F3 to change)", low::Gfx::High => "High graphics (F3 to change), for fast computers" }, false);
        }
        if is_key_pressed(KeyCode::Y) {
            // everybody picked, or the whole crew
            let g = self.g.as_ref().unwrap();
            let ids: Vec<u32> = g.ents.iter().filter(|e| e.f == 0 && !e.is_b()).map(|e| e.id).collect();
            let some: Vec<u32> = ids.iter().copied().filter(|i| self.sel.contains(i)).collect();
            self.scene.party = (if some.is_empty() { ids } else { some }, self.t);
        }
        if is_key_pressed(KeyCode::F2) {
            self.photo = !self.photo;
            if !self.photo { self.ui.hit_t = get_time(); }
        }
        if is_key_pressed(KeyCode::Escape) {
            // with nothing left to close, Esc pauses
            if self.mode == Mode::None && self.sel.is_empty() && self.lot_sel.is_none() && self.panel.is_none() && !self.hud.map && !self.help && !self.photo {
                self.paused = !self.paused;
            }
            self.hud.map = false;
            self.photo = false;
            self.mode = Mode::None;
            self.sel.clear();
            self.lot_sel = None;
            self.panel = None;
        }
        if is_key_pressed(KeyCode::O) { self.open_map(); }
        if is_key_pressed(KeyCode::G) {
            self.panel = if self.panel.is_some() { None } else { Some(0) };
            self.emp_scroll = 0;
        }
        if is_key_pressed(KeyCode::F1) || is_key_pressed(KeyCode::Slash) {
            self.help = !self.help;
        }
        if self.help && is_key_pressed(KeyCode::Escape) {
            self.help = false;
        }
        let ctrl = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
        if is_key_pressed(KeyCode::Z) { self.zoom_by(1.0 / 1.25); }
        if is_key_pressed(KeyCode::X) { self.zoom_by(1.25); }
        if is_key_pressed(KeyCode::F) { self.focus_sel(); }
        if is_key_pressed(KeyCode::Period) { self.select_idle(); }
        if is_key_pressed(KeyCode::Backspace) { self.key_act = Some(("stop", 0)); }
        if is_key_pressed(KeyCode::T) { self.key_act = Some(("hold", 0)); }
        if is_key_pressed(KeyCode::V) { self.key_act = Some(("retreat", 0)); }
        if is_key_pressed(KeyCode::U) { self.key_act = Some((if shift { "upall" } else { "up" }, 0)); }
        if is_key_pressed(KeyCode::R) { self.key_act = Some(("repair", 0)); }
        if is_key_pressed(KeyCode::K) { self.key_act = Some(("combine", 0)); }
        if is_key_pressed(KeyCode::Delete) { self.key_act = Some(("sell", 0)); }
        if is_key_pressed(KeyCode::LeftBracket) { self.key_act = Some(("rprev", 0)); }
        if is_key_pressed(KeyCode::RightBracket) { self.key_act = Some(("rnext", 0)); }
        if is_key_pressed(KeyCode::J) {
            let g = self.g.as_mut().unwrap();
            if g.joint.is_some() {
                let ids: Vec<u32> = self.sel.iter().copied().filter(|id| g.get(*id).map(|e| !e.is_b()).unwrap_or(false)).collect();
                let n = g.send_to_joint(&ids);
                g.toast(&format!("Sent {} crew to the joint attack marker.", n), false);
            } else {
                g.toast("No joint attack planned. Plan one with an ally in Empire > Gangs.", true);
            }
        }
        if is_key_pressed(KeyCode::P) { self.paused = !self.paused; }
        if is_key_pressed(KeyCode::B) {
            self.build_lock = !self.build_lock;
            let on = self.build_lock;
            self.g.as_mut().unwrap().toast(if on { "Build lock on: buildings snap to the grid and line up." } else { "Build lock off: free placement." }, false);
        }
        if is_key_pressed(KeyCode::L) { self.mode = if self.mode == Mode::Land { Mode::None } else { Mode::Land }; }
        if is_key_pressed(KeyCode::M) { self.music_on = !self.music_on; }
        if is_key_pressed(KeyCode::N) { self.toggle_voices(); }
        if is_key_pressed(KeyCode::Q) { self.start_flask(); }
        if is_key_pressed(KeyCode::E) { self.start_bomb(); }
        if is_key_pressed(KeyCode::Tab) {
            self.tab = if shift { (self.tab + TABS.len() - 1) % TABS.len() } else { (self.tab + 1) % TABS.len() };
        }
        if is_key_pressed(KeyCode::C) { self.select_crew(); }
        if is_key_pressed(KeyCode::Space) { self.select_hero(); }
        if is_key_pressed(KeyCode::H) { self.go_home(); }
        let keys = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4, KeyCode::Key5, KeyCode::Key6, KeyCode::Key7, KeyCode::Key8, KeyCode::Key9, KeyCode::Key0];
        let items = tab_items(self.tab);
        let trainer = {
            let g = self.g.as_ref().unwrap();
            self.sel.len() == 1 && g.get(self.sel[0]).map(|e| e.f == 0 && e.done && e.bt().map(|b| !b.d().train.is_empty()).unwrap_or(false)).unwrap_or(false)
        };
        for (i, k) in keys.iter().enumerate() {
            if !is_key_pressed(*k) {
                continue;
            }
            if ctrl || (WEB && (is_key_down(KeyCode::LeftAlt) || is_key_down(KeyCode::RightAlt))) {
                let g = self.g.as_ref().unwrap();
                self.groups[i] = self.sel.iter().copied().filter(|id| g.get(*id).map(|e| !e.is_b()).unwrap_or(false)).collect();
                let n = self.groups[i].len();
                self.g.as_mut().unwrap().toast(&format!("Group {} saved ({} crew). Shift+{} to select it.", (i + 1) % 10, n, (i + 1) % 10), false);
            } else if shift {
                let g = self.g.as_ref().unwrap();
                self.groups[i].retain(|id| g.get(*id).map(|e| e.f == 0).unwrap_or(false));
                if !self.groups[i].is_empty() {
                    if self.sel == self.groups[i] {
                        self.focus_sel();
                    }
                    self.sel = self.groups[i].clone();
                }
            } else if let Some(p) = self.panel {
                if i < empire::EMP_TABS.len() && p != i {
                    self.panel = Some(i);
                    self.emp_scroll = 0;
                }
            } else if trainer {
                self.key_act = Some(("train", i));
            } else if i < items.len() {
                self.start_place(items[i]);
            }
        }
        if touch::on() {
            self.handle_touch(dt);
            self.clamp_cam();
            return;
        }
        // wheel zoom around cursor (or scroll the Empire panel)
        let wh = mouse_wheel().1;
        if wh != 0.0 && self.panel.is_some() && self.empire_rect().contains(m) {
            if wh < 0.0 { self.emp_scroll += 1 } else { self.emp_scroll = self.emp_scroll.saturating_sub(1) }
        }
        if wh != 0.0 && !self.over_ui(m) {
            let v = self.view();
            let (wx, wy) = v.s2w(mx, my);
            self.z *= if wh > 0.0 { 1.12 } else { 1.0 / 1.12 };
            self.clamp_cam();
            let (nx, ny) = self.view().s2w(mx, my);
            self.cx += wx - nx;
            self.cy += wy - ny;
        }
        if self.help && is_mouse_button_pressed(MouseButton::Left) {
            self.help = false;
            return;
        }
        // minimap
        let mini = self.mini_rect();
        if is_mouse_button_down(MouseButton::Left) && !self.hud.map && mini.contains(m) && self.drag.is_none() && !(self.panel.is_some() && self.empire_rect().contains(m)) {
            self.cx = (mx - mini.x) / mini_w() * WW;
            self.cy = (my - mini.y) / mini_w() * WH;
        }
        // world pointer
        for btn in [MouseButton::Left, MouseButton::Right, MouseButton::Middle] {
            if is_mouse_button_pressed(btn) && !self.over_ui(m) {
                self.drag = Some(Drag { sx: mx, sy: my, btn, cx: self.cx, cy: self.cy, moved: false, boxing: false });
            }
        }
        let mut finish = None;
        if let Some(d) = &mut self.drag {
            let (dx, dy) = (mx - d.sx, my - d.sy);
            if dx.hypot(dy) > 7.0 {
                d.moved = true;
            }
            if d.moved {
                if d.btn == MouseButton::Left && matches!(self.mode, Mode::None | Mode::Delete) {
                    d.boxing = true;
                } else if d.btn != MouseButton::Left {
                    self.cx = d.cx - dx / self.z;
                    self.cy = d.cy - dy / (self.z * render::tilt().sin());
                }
            }
            if is_mouse_button_released(d.btn) {
                finish = Some(d.moved);
            }
        }
        if let Some(moved) = finish
            && let Some(d) = self.drag.take()
        {
            if moved { self.drag_done(d, m, shift) } else { self.click_world(d.sx, d.sy, d.btn, shift) }
        }
        self.clamp_cam();
    }

    /// A box or a line of walls was drawn from where `d` began to (mx, my).
    fn drag_done(&mut self, d: Drag, to: Vec2, shift: bool) {
        let (Drag { sx, sy, btn, boxing, .. }, mx, my) = (d, to.x, to.y);
        if boxing {
            let v = self.view();
            let area = Rect::new(sx.min(mx), sy.min(my), (sx - mx).abs(), (sy - my).abs());
            let g = self.g.as_mut().unwrap();
            if self.mode == Mode::Delete {
                let got = g.ents.iter().filter(|e| Game::sell_value(e).is_some() && area.contains(v.w2s(e.x, e.y).into())).map(|e| e.id);
                let n = self.marks.len();
                if shift {
                    got.for_each(|id| {
                        self.marks.remove(&id);
                    });
                } else {
                    self.marks.extend(got);
                }
                if self.marks.len() != n {
                    g.sfx(Sfx::Click);
                }
                return;
            }
            let got: Vec<u32> = g.ents.iter().filter(|e| e.f == 0 && !e.is_b() && (area.contains(v.w2sh(e.x, e.y, 14.0).into()) || area.contains(v.w2s(e.x, e.y).into()))).map(|e| e.id).collect();
            if !got.is_empty() {
                g.sfx(Sfx::Click);
            }
            if shift {
                for id in got {
                    if !self.sel.contains(&id) {
                        self.sel.push(id);
                    }
                }
            } else {
                self.sel = got;
            }
        } else if btn == MouseButton::Left && matches!(self.mode, Mode::Place(BT::Wall) | Mode::Place(BT::Spikes)) {
            let Mode::Place(k) = self.mode else { unreachable!() };
            let v = self.view();
            let (ax, ay) = v.s2w(sx, sy);
            let (bx, by) = v.s2w(mx, my);
            let g = self.g.as_mut().unwrap();
            let n = g.place_line(k, ax, ay, bx, by);
            if n > 0 {
                g.sfx(Sfx::Build);
                g.toast(&format!("Placed {} x {}.", n, k.d().name), false);
            } else {
                g.sfx(Sfx::Err);
                g.toast("Couldn't place any there. Stay inside your turf and keep clear of buildings.", true);
            }
            if !shift {
                self.mode = Mode::None;
            }
        }
    }

    /// Change the graphics level and remember it for next time.
    pub fn set_graphics(&mut self, k: low::Gfx) {
        low::choose(k);
        self.post.on = !low::low();
        self.post.slow = 0.0;
    }
    fn zoom_by(&mut self, k: f32) {
        self.z *= k;
        self.clamp_cam();
    }
    fn focus_sel(&mut self) {
        let g = self.g.as_ref().unwrap();
        let pts: Vec<(f32, f32)> = self.sel.iter().filter_map(|id| g.get(*id)).map(|e| (e.x, e.y)).collect();
        if !pts.is_empty() {
            self.cx = pts.iter().map(|p| p.0).sum::<f32>() / pts.len() as f32;
            self.cy = pts.iter().map(|p| p.1).sum::<f32>() / pts.len() as f32;
        }
    }
    fn select_idle(&mut self) {
        let g = self.g.as_mut().unwrap();
        let idle: Vec<u32> = g.ents.iter().filter(|e| e.f == 0 && !e.is_b() && e.order == Order::None && e.tg == 0 && e.ut() != Some(UT::Chem)).map(|e| e.id).collect();
        if idle.is_empty() {
            g.toast("No idle crew.", false);
        } else {
            self.sel = idle;
            self.focus_sel();
        }
    }
    fn select_crew(&mut self) {
        let g = self.g.as_ref().unwrap();
        self.sel = g.ents.iter().filter(|e| e.f == 0 && !e.is_b()).map(|e| e.id).collect();
    }
    fn toggle_voices(&mut self) {
        self.voice.toggle();
        let on = self.voice.on;
        if let Some(g) = self.g.as_mut() {
            g.toast(if on { "Voices on (N)" } else { "Voices off (N)" }, false);
        }
    }
    fn select_hero(&mut self) {
        let g = self.g.as_mut().unwrap();
        if let Some(h) = g.hero() {
            let (id, x, y) = (h.id, h.x, h.y);
            self.sel = vec![id];
            self.cx = x;
            self.cy = y;
            self.voice.picked();
        } else {
            let t = g.hero_t.ceil();
            g.toast(&format!("{} respawns in {}s.", ldr().short, t), false);
        }
    }
    fn go_home(&mut self) {
        if let Some(h) = self.g.as_ref().unwrap().ents.iter().find(|e| e.f == 0 && e.is(BT::Hq)) {
            self.cx = h.x;
            self.cy = h.y;
        }
    }

    /// Start or stop marking buildings to delete. A building that is already picked comes along.
    pub fn toggle_delete(&mut self) {
        if self.mode == Mode::Delete {
            self.mode = Mode::None;
            return;
        }
        let g = self.g.as_ref().unwrap();
        self.marks = self.sel.iter().copied().filter(|id| g.get(*id).is_some_and(|e| Game::sell_value(e).is_some())).collect();
        self.mode = Mode::Delete;
        self.panel = None;
        self.lot_sel = None;
        self.sel.clear();
    }
    /// The marked buildings, and the buttons to delete them all.
    fn draw_delete(&mut self, x: f32, mut y: f32, w: f32, rh: f32, step: f32, del: bool) {
        let ui = &mut self.ui;
        let g = self.g.as_mut().unwrap();
        self.marks.retain(|id| g.get(*id).is_some_and(|e| Game::sell_value(e).is_some()));
        let n = self.marks.len();
        ui.title("DELETE BUILDINGS", x, y, 15, BAD);
        if n == 0 {
            y = ui.wrap("Drag a box over the buildings to delete, or click them one by one. Double-click marks every one of that type on screen.", x, y + 24.0, w, 15, MUTED) + 6.0;
            if ui.button(Rect::new(x, y, w, rh), "Done (Esc)", true, ACID) {
                g.sfx(Sfx::Click);
                self.mode = Mode::None;
            }
            return;
        }
        let (mut counts, mut kinds, mut sum): (Vec<(&str, i32)>, Vec<Kind>, f32) = (vec![], vec![], 0.0);
        for e in g.ents.iter().filter(|e| self.marks.contains(&e.id)) {
            sum += Game::sell_value(e).unwrap_or(0.0);
            if !kinds.contains(&e.kind) {
                kinds.push(e.kind);
            }
            let nm = e.name();
            if let Some(c) = counts.iter_mut().find(|c| c.0 == nm) { c.1 += 1 } else { counts.push((nm, 1)) }
        }
        counts.sort_by_key(|c| -c.1);
        let mut s = counts.iter().take(5).map(|(n, c)| format!("{} x {}", c, n)).collect::<Vec<_>>().join(", ");
        if counts.len() > 5 {
            s += &format!(" and {} more types", counts.len() - 5);
        }
        y = ui.wrap(&s, x, y + 24.0, w, 15, INK) + 4.0;
        let key = format!("sellmany{n}");
        let sure = self.confirm.as_ref().is_some_and(|(k, t)| *k == key && get_time() - t < 2.5);
        let l = if sure { format!("Press again to delete {n}") } else { format!("Delete {n} for +{}", fmt_cash(sum)) };
        if (ui.button(Rect::new(x, y, w, rh + 6.0), &l, true, BAD) || del) && confirm_twice(&mut self.confirm, &key, g, &format!("delete {} for +{}", if n == 1 { "1 building".to_string() } else { format!("{n} buildings") }, fmt_cash(sum))) {
            let (n, sum) = g.sell_many(&self.marks);
            self.marks.clear();
            g.toast(&format!("Deleted {} building{} for +{}.", n, if n == 1 { "" } else { "s" }, fmt_cash(sum)), false);
            return;
        }
        y += step + 6.0;
        let same = g.ents.iter().filter(|e| Game::sell_value(e).is_some() && kinds.contains(&e.kind)).count();
        if ui.button(Rect::new(x, y, w, rh), &if same > n { format!("Mark all {same} of {}", if kinds.len() == 1 { "this type" } else { "these types" }) } else { "All of these types are marked".to_string() }, same > n, ACID) {
            self.marks.extend(g.ents.iter().filter(|e| Game::sell_value(e).is_some() && kinds.contains(&e.kind)).map(|e| e.id));
            g.sfx(Sfx::Click);
        }
        y += step;
        let hw = (w - 8.0) / 2.0;
        if ui.button(Rect::new(x, y, hw, rh), "Unmark all", true, ACID) {
            self.marks.clear();
            g.sfx(Sfx::Click);
        }
        if ui.button(Rect::new(x + hw + 8.0, y, hw, rh), "Done (Esc)", true, ACID) {
            self.mode = Mode::None;
            g.sfx(Sfx::Click);
        }
        ui.text("Shift+drag unmarks.", x, y + step + 10.0, 13, MUTED);
    }

    /// What is picked on the map, and everything you can do with it, in a box `ph` tall.
    fn draw_selection(&mut self, x: f32, y: f32, w: f32, ph: f32) {
        theme::card(Rect::new(x, y, w, ph), None);
        // tighter rows when there is little room
        let small = ph < 380.0;
        let (rh, step, body) = if small { (27.0, 31.0, 14) } else { (32.0, 37.0, 15) };
        let (x, mut y, w) = (x + 12.0, y + 26.0, w - 24.0);
        let key_act = self.key_act.take();
        if self.mode == Mode::Delete {
            // (Backspace too: Chromebooks have no Delete key)
            return self.draw_delete(x, y, w, rh, step, matches!(key_act, Some(("sell" | "stop", _))));
        }
        if matches!(key_act, Some(("sell", _))) && !self.sel.iter().any(|id| self.g.as_ref().and_then(|g| g.get(*id)).is_some_and(|e| Game::sell_value(e).is_some())) {
            self.toggle_delete();
            return;
        }
        let ui = &mut self.ui;
        let g = self.g.as_mut().unwrap();
        self.sel.retain(|id| g.get(*id).is_some());
        let ents: Vec<Ent> = self.sel.iter().filter_map(|id| g.get(*id).cloned()).collect();
        let hero_pos = g.hero().map(|h| (h.x, h.y));
        let mut act: Option<(&str, Option<UT>)> = None;
        let row = |ui: &mut Ui, y: &mut f32, label: &str, ok: bool, tag: &'static str, k: Option<UT>, act: &mut Option<(&str, Option<UT>)>| {
            if ui.button(Rect::new(x, *y, w, rh), label, ok, ACID) {
                *act = Some((tag, k));
            }
            *y += step;
        };
        // two buttons side by side
        let pair = |ui: &mut Ui, y: &mut f32, a: (&str, bool, &'static str), b: Option<(&str, bool, &'static str)>, act: &mut Option<(&str, Option<UT>)>| {
            let hw = (w - 8.0) / 2.0;
            if ui.button(Rect::new(x, *y, if b.is_some() { hw } else { w }, rh), a.0, a.1, ACID) {
                *act = Some((a.2, None));
            }
            if let Some(b) = b {
                if ui.button(Rect::new(x + hw + 8.0, *y, hw, rh), b.0, b.1, if b.2 == "sell" { BAD } else { ACID }) {
                    *act = Some((b.2, None));
                }
            }
            *y += step;
        };
        if ents.is_empty() {
            if let Some(i) = self.lot_sel {
                let (k, _, _) = g.lots[i];
                let d = BT::Front(k).d();
                ui.title(d.name, x, y, ui.fit_title(d.name, w - 74.0, 16), GOLD); ui.pill("FOR SALE", x + w - 68.0, y - 5.0, 12, GOLD);
                y = ui.wrap(d.desc, x, y + 24.0, w, 15, MUTED);
                y = ui.wrap(&format!("Price {}. Washes ${:.0}/s of dirty deal money at level 1. Needs rep {}.", fmt_cash(d.cost as f32), FRONT_WASH[k as usize], game::FRONT_REP[k as usize]), x, y + 4.0, w, 15, INK) + 6.0;
                let ok = g.can_buy_lot(0, i);
                let l = match &ok { Ok(()) => format!("Buy {}", fmt_cash(d.cost as f32)), Err(e) => e.clone() };
                if ui.button(Rect::new(x, y, w, 36.0), &l, ok.is_ok(), ACID) {
                    g.buy_lot(0, i);
                    self.lot_sel = None;
                }
                return;
            }
            ui.title("NOTHING SELECTED", x, y, 15, MUTED);
            ui.wrap("Click a building or crew member. Labs make money, the Compound and Crew houses train fighters, and the $ circles are turf you capture by standing in them.", x, y + 24.0, w, 15, MUTED);
            return;
        }
        if ents.len() > 1 {
            ui.title(&format!("{} crew", ents.len()), x, y, 15, INK);
            let mut counts: Vec<(&str, i32)> = vec![];
            for e in &ents {
                let n = e.name();
                if let Some(c) = counts.iter_mut().find(|c| c.0 == n) { c.1 += 1 } else { counts.push((n, 1)) }
            }
            let s = counts.iter().map(|(n, c)| format!("{} x {}", c, n)).collect::<Vec<_>>().join(", ");
            y = ui.wrap(&s, x, y + 24.0, w, 15, MUTED);
            y = ui.wrap("Right click ground to move, right click an enemy to attack.", x, y, w, 15, MUTED) + 4.0;
            let held = ents.iter().all(|e| e.hold);
            pair(ui, &mut y, ("Stop (Bksp)", true, "stop"), Some((if held { "Unhold (T)" } else { "Hold (T)" }, true, "hold")), &mut act);
            row(ui, &mut y, "Retreat to clinic (V)", true, "retreat", None, &mut act);
            if g.joint.is_some() {
                row(ui, &mut y, "Send to joint attack (J)", true, "joint", None, &mut act);
            }
            if let Some(h) = ents.iter().find(|e| e.ut() == Some(UT::Chem)) {
                let ab = cap_first(ldr().ability);
                let l = if h.acd > 0.0 { format!("{} (Q) {}s", ab, h.acd.ceil()) } else { format!("{} (Q)", ab) };
                row(ui, &mut y, &l, h.acd <= 0.0, "flask", None, &mut act);
            }
        } else {
            let e = &ents[0];
            let own = e.f == 0;
            match e.kind {
                Kind::U(ut) => {
                    if own && ut == UT::Chem {
                        let pw = if small { 74.0 } else { 128.0 };
                        portraits::portrait(Face::Leader(leader()), x + (w - pw) / 2.0, y - 12.0, pw, self.t, false, 1.0);
                        y += pw * 1.25 + 12.0;
                    }
                    let nm = if own && ut == UT::Chem { ldr().u.name.to_uppercase() } else { ut.d().name.to_uppercase() };
                    ui.title(&nm, x, y, ui.fit_title(&nm, w, 16), if ut == UT::Chem { ldr().col } else if own { INK } else { FAC[e.f].c });
                    let desc = if !own {
                        fname(e.f).to_string()
                    } else if ut == UT::Chem {
                        format!("{} Labs inside the dotted ring cook 50% faster. Heals out of combat.", ldr().blurb)
                    } else {
                        format!("Damage {}, range {}", ut.d().dmg, ut.d().range)
                    };
                    y = ui.wrap(&desc, x, y + 22.0, w, body, MUTED);
                }
                Kind::B(bt) => {
                    let lv = format!("LEVEL {}", e.lvl);
                    let lw = ui.measure(&lv, 12) + 16.0;
                    let nm = bt.d().name.to_uppercase();
                    ui.title(&nm, x, y, ui.fit_title(&nm, w - lw - 8.0, 16), if own { INK } else { FAC[e.f].c });
                    ui.pill(&lv, x + w - lw, y - 5.0, 12, if own { ACID } else { FAC[e.f].c });
                    y = ui.wrap(if own { bt.d().desc } else { fname(e.f) }, x, y + 22.0, w, body, MUTED);
                }
            }
            let p = (e.hp / e.mhp).clamp(0.0, 1.0);
            theme::meter(Rect::new(x, y - 7.0, w, 8.0), p, if p > 0.5 { ACID } else if p > 0.25 { GOLD } else { BAD });
            let mut info = format!("{} / {} HP", e.hp.ceil(), e.mhp);
            if let Kind::B(bt) = e.kind {
                let inc = g.inc_of(e, hero_pos);
                if inc > 0.0 {
                    info += &format!("  +${:.1}/s", inc);
                }
                if bt.d().cap > 0 {
                    info += &format!("  +{} crew", bt.d().cap * e.lvl as i32);
                }
                if !e.done {
                    info += &format!("  building {}%", (e.prog * 100.0) as i32);
                }
            }
            ui.text(&info, x, y + 17.0, 14, INK);
            y += if small { 25.0 } else { 30.0 };
            if own {
                match e.kind {
                    Kind::U(UT::Chem) => {
                        row(ui, &mut y, "Stop (Backspace)", true, "stop", None, &mut act);
                        let ab = cap_first(ldr().ability);
                        let l = if e.acd > 0.0 { format!("{} (Q) {}s", ab, e.acd.ceil()) } else { format!("{} (Q)", ab) };
                        row(ui, &mut y, &l, e.acd <= 0.0, "flask", None, &mut act);
                    }
                    Kind::U(_) => {
                        pair(ui, &mut y, ("Stop (Bksp)", true, "stop"), Some((if e.hold { "Unhold (T)" } else { "Hold (T)" }, true, "hold")), &mut act);
                        row(ui, &mut y, "Retreat to clinic (V)", true, "retreat", None, &mut act);
                    }
                    Kind::B(bt) if !e.done => {
                        let l = format!("Cancel build +{} (Del)", fmt_cash((bt.d().cost as f32 * tier_price(bt)).round()));
                        row(ui, &mut y, &l, true, "sell", None, &mut act);
                    }
                    Kind::B(bt) if e.done => {
                        let lux = matches!(bt, BT::Lux(_));
                        if e.lvl < MAX_LVL && !lux {
                            let cst = g.up_cost(e);
                            let hq = g.hq_lvl(0);
                            let gated = bt != BT::Hq && e.lvl >= hq;
                            let rep_gate = bt == BT::Hq && !g.hq_up_ok();
                            let l = if gated {
                                format!("Upgrade (needs Compound {})", e.lvl + 1)
                            } else if rep_gate {
                                format!("Upgrade (needs rep {})", hq_rep(e.lvl))
                            } else {
                                format!("Upgrade {}", fmt_cash(cst as f32))
                            };
                            let l = format!("{} (U)", l);
                            let same = g.ents.iter().filter(|o| o.f == 0 && o.done && o.kind == e.kind && o.lvl < MAX_LVL).count();
                            let up = (l.as_str(), !gated && !rep_gate && g.cash[0] >= cst as f32, "up");
                            if same > 1 && bt != BT::Hq {
                                let la = format!("All {} (Shift+U)", same);
                                pair(ui, &mut y, up, Some((la.as_str(), !gated && g.cash[0] >= cst as f32, "upall")), &mut act);
                            } else {
                                pair(ui, &mut y, up, None, &mut act);
                            }
                        }
                        {
                            let rc = Game::repair_cost(e);
                            let rl = if e.hp < e.mhp { format!("Repair {} (R)", fmt_cash(rc)) } else { "Repair (R)".to_string() };
                            let rok = e.hp < e.mhp && g.cash[0] >= rc;
                            if bt != BT::Hq && !lux {
                                let sl = format!("Sell +{} (Del)", fmt_cash(Game::sell_value(e).unwrap_or(0.0)));
                                pair(ui, &mut y, (rl.as_str(), rok, "repair"), Some((sl.as_str(), true, "sell")), &mut act);
                            } else {
                                pair(ui, &mut y, (rl.as_str(), rok, "repair"), None, &mut act);
                            }
                        }
                        if let Some((_, k)) = g.combo_partner(e.id) {
                            let cb = &COMBOS[k as usize];
                            let l = format!("Fuse into {} {} (K)", cb.d.name, fmt_cash(Game::combine_cost(k)));
                            row(ui, &mut y, &l, g.cash[0] >= Game::combine_cost(k), "combine", None, &mut act);
                        } else if bt.d().atk.is_some() && !matches!(bt, BT::Combo(_) | BT::Hq) {
                            let mates: Vec<&str> = COMBOS.iter().filter_map(|c| if c.a == bt { Some(c.b.d().name) } else if c.b == bt { Some(c.a.d().name) } else { None }).collect();
                            if !mates.is_empty() {
                                y = ui.wrap(&format!("Build a {} next to it to fuse them.", mates.join(" or ")), x, y + 10.0, w, 14, MUTED) + 2.0;
                            }
                        }
                        if bt.is_lab() {
                            y = ui.head("BOOSTS", "this lab / every lab", x, y - 2.0, w) - 2.0;
                            let (bh, bs) = if small { (23.0, 25.0) } else { (26.0, 29.0) };
                            const BT_TAGS: [&str; 3] = ["boost0", "boost1", "boost2"];
                            const ALL_TAGS: [&str; 3] = ["boostall0", "boostall1", "boostall2"];
                            const SHORT: [&str; 3] = ["Pro gear +40% cash", "Night shift +60% stock", "Lockdown +60% HP, no heat"];
                            for k in 0..BOOSTS.len() {
                                let has = e.boosts & (1 << k) != 0;
                                let cst = Game::boost_cost(e, k);
                                let l = if has { format!("On: {}", SHORT[k]) } else { format!("{} {}", SHORT[k], fmt_cash(cst)) };
                                if ui.button(Rect::new(x, y, w - 72.0, bh), &l, !has && g.cash[0] >= cst, ACID) {
                                    act = Some((BT_TAGS[k], None));
                                }
                                let (n, all) = g.boost_all_cost(k);
                                let la = if n == 0 { "all on".to_string() } else { format!("All {}", n) };
                                if ui.button(Rect::new(x + w - 66.0, y, 66.0, bh), &la, n > 0 && g.cash[0] >= all, GOLD) {
                                    act = Some((ALL_TAGS[k], None));
                                }
                                y += bs;
                            }
                        }
                        if bt == BT::Mixer {
                            let r = e.recipe as usize;
                            let (txt, col) = if let Some((a, b, out, _)) = g.recipe_io(r) {
                                let ok = g.stock[a] >= 1.0 && g.stock[b] >= 1.0;
                                (format!("Mixing {} = {} + {}  ({:.0} in stock){}", prod_name(out), prod_name(a), prod_name(b), g.stock[out], if ok { "" } else { "  - out of inputs" }), if ok { prod_color(out) } else { BAD })
                            } else {
                                ("No recipe. Research a blend (Empire > R&D) or invent your own (Empire > Mix Lab), then pick it here.".to_string(), MUTED)
                            };
                            y = ui.wrap(&txt, x, y + 12.0, w, 14, col) + 4.0;
                            pair(ui, &mut y, ("Last recipe ([)", true, "rprev"), Some(("Next recipe (])", true, "rnext")), &mut act);
                        }
                        if bt == BT::Rnd {
                            let txt = match g.research {
                                Some((k, i, t, d)) => format!("Researching {} {}%  (speed x{:.1})", if k == 0 { TECHS[i].name } else { BLENDS[i].name }, (t / d * 100.0) as i32, g.rnd_speed()),
                                None => "Idle. Pick research in Empire > R&D.".to_string(),
                            };
                            y = ui.wrap(&txt, x, y + 12.0, w, 14, INK) + 4.0;
                            row(ui, &mut y, "Open R&D (G)", true, "rnd", None, &mut act);
                        }
                        if let BT::Front(k) = bt {
                            let st = if e.shut > 0.0 { format!("RAIDED: closed {}s", e.shut as i32) } else { format!("Washes ${:.0}/s. Raid odds {:.1}%/min.", FRONT_WASH[k as usize] * lv(e.lvl, 0.5) * g.rm().wash, Game::raid_chance(e.sec) * 100.0) };
                            ui.text(&st, x, y + 14.0, 14, if e.shut > 0.0 { BAD } else { INK });
                            y += 24.0;
                            if e.sec < 3 {
                                let l = format!("Security {} -> {}  {}", e.sec, e.sec + 1, fmt_cash(Game::sec_cost(e)));
                                row(ui, &mut y, &l, g.cash[0] >= Game::sec_cost(e), "sec", None, &mut act);
                            }
                        }
                        let trains = bt.d().train;
                        // v9: on short screens the train buttons go two per row
                        let grid = !trains.is_empty() && y + trains.len() as f32 * step > screen_height() - 44.0;
                        let hw = (w - 8.0) / 2.0;
                        for (ti, k) in trains.iter().enumerate() {
                            if act.is_none() && key_act == Some(("train", ti)) {
                                act = Some(("train", Some(*k)));
                            }
                            let lock = *k == UT::Enforcer && e.lvl < 2;
                            let ok = !lock && g.cash[0] >= k.d().cost as f32 && g.pop_of(0) + k.d().pop <= g.cap_of(0);
                            let n = e.q.iter().filter(|q| *q == k).count();
                            let l = format!("{}   {} {}{}{}", ti + 1, k.d().name, fmt_cash(k.d().cost as f32), if lock { " (lvl 2)" } else { "" }, if n > 0 { format!("  x{}", n) } else { String::new() });
                            if grid {
                                let l = format!("{}  {} {}{}", ti + 1, k.d().name, fmt_cash(k.d().cost as f32), if n > 0 { format!(" x{}", n) } else { String::new() });
                                let bx = x + (ti % 2) as f32 * (hw + 8.0);
                                if ui.button(Rect::new(bx, y, hw, rh), &l, ok, ACID) {
                                    act = Some(("train", Some(*k)));
                                }
                                if ti % 2 == 1 || ti + 1 == trains.len() {
                                    y += step;
                                }
                            } else {
                                row(ui, &mut y, &l, ok, "train", Some(*k), &mut act);
                            }
                        }
                        if !e.q.is_empty() {
                            let p = e.qt / e.q[0].d().t;
                            theme::meter(Rect::new(x, y + 2.0, w, 6.0), p, GOLD);
                            ui.text("Right click the map to set a rally point.", x, y + 24.0, 13, MUTED);
                        }
                    }
                    _ => {}
                }
            }
        }
        if act.is_none() {
            if let Some((tag, _)) = key_act {
                if tag != "train" {
                    act = Some((tag, None));
                }
            }
        }
        let Some((tag, k)) = act else { return };
        let first = ents[0].id;
        g.sfx(Sfx::Click);
        match tag {
            "hold" => {
                let ids: Vec<u32> = self.sel.clone();
                let all = ids.iter().filter_map(|id| g.get(*id)).filter(|e| !e.is_b() && e.f == 0).all(|e| e.hold);
                for id in ids {
                    if let Some(u) = g.get_mut(id) {
                        if !u.is_b() && u.f == 0 {
                            u.hold = !all;
                            if u.hold {
                                u.order = Order::None;
                                u.tg = 0;
                                u.ax = u.x;
                                u.ay = u.y;
                            }
                        }
                    }
                }
                g.toast(if all { "Crew free to chase again." } else { "Holding position: they only fight what comes in range." }, false);
            }
            "retreat" => {
                let ids: Vec<u32> = self.sel.clone();
                let mut n = 0;
                for id in ids {
                    let pos = g.get(id).filter(|e| !e.is_b() && e.f == 0).map(|e| (e.x, e.y));
                    if let Some((x, y)) = pos {
                        if let Some((rx, ry)) = g.retreat_to(0, x, y) {
                            let u = g.get_mut(id).unwrap();
                            u.order = Order::Move(rx + macroquad::rand::gen_range(-40.0, 40.0), ry + macroquad::rand::gen_range(-20.0, 30.0));
                            u.tg = 0;
                            u.retreat = true;
                            n += 1;
                        }
                    }
                }
                if n > 0 {
                    g.toast(&format!("{} crew falling back to heal.", n), false);
                }
            }
            "joint" => {
                let ids: Vec<u32> = self.sel.iter().copied().filter(|id| g.get(*id).map(|e| !e.is_b()).unwrap_or(false)).collect();
                let n = g.send_to_joint(&ids);
                g.toast(&format!("Sent {} crew to the joint attack marker.", n), false);
            }
            "rnd" => {
                self.panel = Some(7);
                self.emp_scroll = 0;
            }
            "rprev" | "rnext" => {
                if ents.len() == 1 && ents[0].is(BT::Mixer) && ents[0].f == 0 {
                    g.set_recipe(first, if tag == "rnext" { 1 } else { -1 });
                }
            }
            "repair" => {
                let mut n = 0;
                for id in self.sel.clone() {
                    if g.repair(id) {
                        n += 1;
                    }
                }
                if n == 0 {
                    g.sfx(Sfx::Err);
                }
            }
            "combine" => {
                if !g.combine(first) {
                    g.sfx(Sfx::Err);
                } else {
                    self.sel.clear();
                }
            }
            t if t.starts_with("boostall") => {
                let k: usize = t[8..].parse().unwrap_or(0);
                let (n, cost) = g.boost_all_cost(k);
                if n > 0 && confirm_twice(&mut self.confirm, t, g, &format!("{} in {} labs for {}", BOOSTS[k].name, n, fmt_cash(cost))) && g.boost_all(k) == 0 {
                    g.sfx(Sfx::Err);
                }
            }
            t if t.starts_with("boost") => {
                let k: usize = t[5..].parse().unwrap_or(0);
                if !g.buy_boost(first, k) {
                    g.sfx(Sfx::Err);
                }
            }
            "upall" => {
                if let Some(bt) = ents[0].bt() {
                    if ents[0].f == 0 {
                        let n = g.upgrade_all(bt);
                        if n > 0 {
                            g.toast(&format!("Upgraded {} x {}.", n, bt.d().name), false);
                            g.sfx(Sfx::Done);
                        } else {
                            g.sfx(Sfx::Err);
                        }
                    }
                }
            }
            "stop" => {
                for id in &self.sel {
                    if let Some(u) = g.get_mut(*id) {
                        if !u.is_b() {
                            u.order = Order::None;
                            u.tg = 0;
                            u.ax = u.x;
                            u.ay = u.y;
                        }
                    }
                }
            }
            "flask" => self.mode = Mode::Flask,
            "sec" => {
                g.upgrade_security(first);
            }
            "up" if ents[0].f == 0 && ents[0].is_b() && !matches!(ents[0].bt(), Some(BT::Lux(_))) && ents[0].done && ents[0].lvl < MAX_LVL && (ents[0].is(BT::Hq) || ents[0].lvl < g.hq_lvl(0)) => {
                let e = g.get(first).unwrap().clone();
                let cst = g.up_cost(&e) as f32;
                let big = cst > 20000.0 && cst > g.cash[0] * 0.5;
                if g.cash[0] >= cst && (!e.is(BT::Hq) || g.hq_up_ok()) && (!big || confirm_twice(&mut self.confirm, &format!("up{}", first), g, &format!("upgrade for {}", fmt_cash(cst)))) {
                    g.cash[0] -= cst;
                    g.level_up(first);
                    g.add_xp(5.0 + 1.2 * cst.sqrt());
                    g.sfx(Sfx::Done);
                }
            }
            "train" => {
                let k = k.unwrap();
                let ok = g.cash[0] >= k.d().cost as f32 && g.pop_of(0) + k.d().pop <= g.cap_of(0);
                let qlen = g.get(first).map(|b| b.q.len()).unwrap_or(9);
                if ok && qlen < 6 {
                    g.cash[0] -= k.d().cost as f32;
                    g.get_mut(first).unwrap().q.push(k);
                } else {
                    g.sfx(Sfx::Err);
                    if g.pop_of(0) + k.d().pop > g.cap_of(0) {
                        g.toast("Crew is full. Build a Safehouse or upgrade the Compound.", true);
                    }
                }
            }
            "sell" if ents[0].f == 0 && ents[0].is_b() && !ents[0].is(BT::Hq) && !matches!(ents[0].bt(), Some(BT::Lux(_))) && (!ents[0].done || confirm_twice(&mut self.confirm, &format!("sell{}", first), g, &format!("sell the {}", ents[0].name()))) => {
                let e = g.get_mut(first).unwrap();
                let refund = Game::sell_value(e).unwrap_or(0.0);
                e.hp = 0.0;
                e.killer = None;
                g.cash[0] += refund;
                self.sel.clear();
            }
            _ => {}
        }
    }

    fn update_audio(&mut self, dt: f32) {
        let hot = match &self.g {
            Some(g) if self.state == State::Play && g.over == 0 => g.t - g.alert_t < 20.0,
            _ => false,
        };
        self.heat += ((if hot { 1.0 } else { 0.0 }) - self.heat) * (dt * 1.5).min(1.0);
        // voices: play what the game asked for, and turn the music down under them
        if let Some(g) = &mut self.g {
            for id in std::mem::take(&mut g.barks) {
                if self.state == State::Play {
                    self.voice.bark(&id);
                }
            }
        }
        self.voice.tick(dt, self.covered() || self.cine.is_some());
        let on = if self.music_on && !self.paused { self.voice.duck * self.hud.vol[0] } else { 0.0 };
        // the soundtrack follows the game: calm nights, tension, fights, police raids
        let (mood, night) = match &self.g {
            Some(g) if self.state == State::Play && g.over == 0 => (g.mood, darkness(g.t + 40.0) > 0.3),
            _ => (0, false),
        };
        let mut target: [f32; 6] = match mood {
            3 => [0.45, 0.55, 0.0, 0.15, 0.6, 0.0],
            2 => [0.55, 0.6, 0.0, 0.25, 0.0, 0.0],
            1 => [0.5, 0.1, 0.0, 0.5, 0.0, 0.0],
            _ => [0.5, 0.0, if night { 0.5 } else { 0.25 }, 0.0, 0.0, 0.0],
        };
        // slow drift so the same song never sits still: stems breathe in and out over a couple of minutes
        let drift = [(self.t * 0.031).sin(), (self.t * 0.023 + 1.0).sin(), (self.t * 0.017 + 2.0).sin()];
        target[0] *= 0.9 + 0.1 * drift[0];
        target[2] *= 0.8 + 0.2 * drift[1];
        target[3] *= 0.8 + 0.2 * drift[2];
        // v8: the raid theme takes over while someone is coming for you
        let raid_cine = self.cine.as_ref().filter(|c| c.c.kind == 0).map(|c| c.t);
        let raiding = match &self.g {
            Some(g) if self.state == State::Play && g.over == 0 => g.raid_on_me().is_some() || g.raid_warn.is_some(),
            _ => false,
        };
        let raid_vol = match raid_cine {
            Some(t) if t < 1.3 => 0.1 + 0.3 * t / 1.3,
            Some(_) => 0.95,
            None if raiding => 0.75,
            None => 0.0,
        };
        if raid_vol > 0.0 {
            target = [if raid_cine.map(|t| t < 1.3).unwrap_or(false) { 0.3 } else { 0.18 }, 0.0, 0.0, 0.0, target[4], raid_vol];
        }
        for i in 0..6 {
            self.mix[i] += (target[i] - self.mix[i]) * (dt * 0.8).min(1.0);
        }
        if let Some(s) = &self.mus_base {
            set_sound_volume(s, self.mix[0] * on);
        }
        if let Some(s) = &self.mus_heat {
            set_sound_volume(s, if self.mix[5] > 0.3 { self.mix[1] } else { self.mix[1].max(0.6 * self.heat) } * on);
        }
        for (i, s) in self.mus_extra.iter().enumerate() {
            set_sound_volume(s, self.mix[2 + i] * on);
        }
        // the city itself: rain, thunder, the fair, the helicopter, impatient drivers
        {
            let live = self.state == State::Play && !self.paused;
            let g = self.g.as_ref().filter(|g| live && g.over == 0);
            let near = (self.z / 1.1).clamp(0.25, 1.0);
            let storm = g.map(|g| g.wx.storm).unwrap_or(0.0);
            let fair = if g.is_some() { more::fair_near(self.cx, self.cy) * near } else { 0.0 };
            let chop = g.filter(|g| g.heat > 60.0).and_then(|g| g.ents.iter().find(|e| e.f == 0 && e.is(BT::Hq))).map(|h| (1.0 - (h.x - self.cx).hypot(h.y - self.cy) / 1500.0).max(0.0)).unwrap_or(0.0);
            // the sound of the place itself: birds, crickets, surf, city murmur, wind, rain, the train
            let train = (self.t * 160.0) % (WW + 1600.0) - 800.0;
            let mut want = g.map(|g| audio::beds(self.cx, self.cy, self.z, (darkness(g.t + 40.0) / 0.6).min(1.0), &g.wx, train)).unwrap_or_default();
            (want[1], want[2]) = (fair * 0.28 * on, chop * 0.22 * near);
            // now and then a siren, streets away
            self.siren_cd -= dt;
            if self.siren_cd <= 0.0 && live {
                self.siren_cd = 50.0 + 70.0 * hsh(self.t as i32, 3, 91);
                if let (Some(s), true) = (self.amb.get(12), want[9] > 0.05) {
                    play_sound(s, PlaySoundParams { looped: false, volume: 0.07 });
                }
            }
            for i in (0..audio::CITY_N).filter(|&i| audio::loops(i)) {
                self.amb_mix[i] += (want[i] - self.amb_mix[i]) * (dt * 2.0).min(1.0);
                if let Some(s) = self.amb.get(i) {
                    set_sound_volume(s, self.amb_mix[i]);
                }
            }
            // thunder follows the flash
            let bolt = if g.is_some() { more::lightning(self.t, storm) } else { 0.0 };
            if bolt > 0.0 && self.bolt <= -1.0 {
                self.bolt = 0.7;
            }
            if self.bolt > 0.0 {
                self.bolt -= dt;
                if self.bolt <= 0.0 {
                    self.bolt = 0.0;
                    if let (Some(s), true) = (self.amb.get(3), live) {
                        play_sound(s, PlaySoundParams { looped: false, volume: 0.4 * storm });
                    }
                }
            } else if bolt <= 0.0 {
                self.bolt = -1.0;
            }
            self.horn_cd -= dt;
            if let (Some((x, y)), true) = (self.scene.horn.take(), self.horn_cd <= 0.0) {
                if g.is_some_and(|g| g.on_screen(x, y)) && self.z > 0.7 {
                    self.horn_cd = 7.0;
                    if let Some(s) = self.amb.get(4) {
                        play_sound(s, PlaySoundParams { looped: false, volume: 0.13 });
                    }
                }
            }
        }
        if let Some(g) = &mut self.g {
            let mut played = [false; 12];
            let mut n = 0;
            let list: Vec<(Sfx, f32, f32)> = g.sounds.drain(..).collect();
            for (s, x, y) in list {
                if x >= 0.0 && !g.on_screen(x, y) {
                    continue;
                }
                let i = sfx_index(s);
                if played[i] || n >= 4 {
                    continue;
                }
                played[i] = true;
                n += 1;
                // felt as well as heard, on a phone that can
                match s {
                    Sfx::Boom => touch::buzz(35),
                    Sfx::Alarm => touch::buzz(180),
                    Sfx::Done => touch::buzz(18),
                    _ => {}
                }
                if let Some(snd) = self.sfx.get(i) {
                    play_sound(snd, PlaySoundParams { looped: false, volume: if s == Sfx::Shot { 0.25 } else { 0.45 } * self.hud.vol[1] });
                }
            }
        }
    }

    fn frame(&mut self) {
        let dt = get_frame_time().min(0.05);
        self.t += dt;
        #[cfg(target_arch = "wasm32")]
        {
            web::playing(self.state == State::Play && self.g.as_ref().is_some_and(|g| g.over == 0 && self.hud.saved != Some(g.t)));
            // (a phone may close the page as soon as nobody looks at it)
            if web::leaving() && self.state == State::Play && self.g.as_ref().is_some_and(|g| g.decision.is_none()) {
                self.autosave_after(5.0);
            }
            self.welcome_back(web::leaving());
        }
        theme::neon(self.state == State::Menu);
        self.ui.mouse = mouse_position().into();
        self.ui.pressed = is_mouse_button_pressed(MouseButton::Left);
        self.touch_tick();
        if is_key_pressed(KeyCode::F11) || (is_key_pressed(KeyCode::Enter) && is_key_down(KeyCode::LeftAlt)) {
            self.toggle_fs();
        }
        self.display_tick();
        self.ease();
        // the display settings: everything else waits, and gets no clicks or keys
        if self.hud.display.is_some() {
            clear_background(BLACK);
            if self.state == State::Menu {
                self.draw_city(dt);
            } else {
                self.draw_world();
            }
            self.roomy("display", 664.0, if touch::on() { 400.0 } else { 0.0 }, |a| if touch::on() { a.phone_display() } else { a.draw_display() });
            self.tch.frame_done();
            self.update_audio(dt);
            return;
        }
        if is_key_pressed(KeyCode::F4) && !is_key_down(KeyCode::LeftAlt) && !(self.state == State::Menu && self.title) && self.cine.is_none() {
            self.open_display();
        }
        match self.state {
            State::Menu => {
                // the neon city lives behind the title and the menu (neon/)
                clear_background(BLACK);
                self.draw_city(dt);
                if self.title {
                    self.tch.covers(Rect::new(0.0, 0.0, screen_width(), screen_height()));
                    self.draw_title();
                    if get_last_key_pressed().is_some() || self.ui.pressed {
                        self.title = false;
                        self.ui.pressed = false;
                        self.ui.snap("menu", 0.0);
                        for k in [0.2, 0.5, 0.8] {
                            neon::firework(vec2(screen_width() * k, screen_height() * 0.16));
                        }
                        self.play(Sfx::Click);
                    }
                } else {
                    self.draw_menu();
                    if self.ui.pressed && self.state == State::Menu && !theme::on_glass(self.ui.mouse) {
                        // (a click beside the panels)
                        neon::firework(self.ui.mouse);
                    }
                }
            }
            // a game that has just been started: the world is made ready behind the loading screen, and waits
            _ if self.hud.curtain > 0.0 => {
                self.ui.pressed = false;
                // (the first picture comes at once; the streets take a moment)
                if self.hud.curtain < hud::CURTAIN {
                    self.draw_world();
                }
                self.draw_waking(dt, 1.0 - self.hud.curtain / hud::CURTAIN);
                self.hud.curtain -= dt;
                if self.hud.curtain <= 0.0 {
                    neon::sleep();
                }
            }
            State::Play | State::End => {
                if self.state == State::Play {
                    // UI buttons get first claim on the click
                    let over = self.over_ui(self.ui.mouse);
                    let pressed = self.ui.pressed;
                    if over {
                        // leave pressed for the HUD
                    } else {
                        self.ui.pressed = false;
                    }
                    let deciding = self.g.as_ref().unwrap().decision.is_some();
                    let cine = self.cine_tick(dt);
                    if !deciding && !cine {
                        self.handle_input(dt);
                    }
                    self.ui.pressed = pressed && over && !cine;
                    // a raid cinematic plays in slow motion; the others freeze the city
                    let slow = match self.cine.as_ref().map(|c| c.c.kind) {
                        None => 1.0,
                        Some(0) => 0.25,
                        Some(_) => 0.0,
                    };
                    let g = self.g.as_mut().unwrap();
                    // look at the captain while he talks
                    if let Some(cv) = g.convoy.as_ref().filter(|c| deciding && c.phase == 2) {
                        let k = 1.0 - (-4.0 * dt).exp();
                        self.cx += (cv.stop.0 - cv.dir.0 * 60.0 - self.cx) * k;
                        self.cy += (cv.stop.1 - cv.dir.1 * 60.0 + 150.0 / self.z - self.cy) * k;
                    }
                    if !self.paused && g.over == 0 && !deciding && slow > 0.0 {
                        // (the lightest level works out the rules 20 times a second, whatever the screen does)
                        self.owed += dt * slow;
                        if !low::ultra() || self.owed >= 0.05 {
                            g.step(self.owed.min(0.1));
                            self.owed = 0.0;
                        }
                    }
                    if g.over != 0 {
                        self.end_t += dt;
                        if self.end_t > 1.0 {
                            self.state = State::End;
                        }
                    }
                    if !self.paused && !deciding && !cine {
                        self.autosave();
                    }
                }
                self.draw_world();
                if self.photo && self.state == State::Play && self.cine.is_none() && !self.g.as_ref().is_some_and(|g| g.decision.is_some()) {
                    if touch::on() {
                        self.phone_photo();
                    }
                    self.tch.frame_done();
                    return;
                }
                self.draw_land();
                let deciding = self.g.as_ref().map(|g| g.decision.is_some()).unwrap_or(false);
                let pressed = self.ui.pressed;
                if deciding {
                    self.ui.pressed = false;
                }
                let cine = self.cine.is_some();
                if cine {
                    self.ui.pressed = false;
                }
                self.draw_hud();
                if deciding {
                    self.ui.pressed = pressed;
                    if touch::on() { self.phone_decision() } else { self.draw_decision() }
                }
                if self.state == State::Play && !deciding {
                    self.tips_tick(dt);
                    if self.tut.is_some() {
                        self.draw_tutorial(dt);
                    } else {
                        self.draw_talks(dt);
                    }
                }
                if cine {
                    self.draw_cine();
                }
                if self.state == State::Play {
                    self.draw_subtitle();
                }
                if self.state == State::End {
                    self.roomy("end", 850.0, 440.0, |a| a.draw_end());
                }
            }
        }
        if self.hud.quit {
            // back to the menu
            self.hud.quit = false;
            self.state = State::Menu;
            self.ui.snap("menu", 0.0);
            self.g = None;
            self.paused = false;
            self.cine = None;
            self.tut = None;
            self.voice.stop();
            self.hud.fresh();
        }
        self.tch.frame_done();
        if self.hud.curtain > 0.0 && self.state != State::Menu {
            self.hud.fade = 0.0;
        }
        if self.hud.fade > 0.0 {
            theme::dim_black(theme::smooth(self.hud.fade));
            self.hud.fade -= dt * 2.4;
        }
        self.update_audio(dt);
    }
}

fn conf() -> Conf {
    touch::start();
    low::start();
    display::start();
    let size = display::first_size();
    Conf {
        window_title: "Lab Lords".to_string(),
        window_width: std::env::var("LL_W").ok().and_then(|v| v.parse().ok()).unwrap_or(size.0),
        window_height: std::env::var("LL_H").ok().and_then(|v| v.parse().ok()).unwrap_or(size.1),
        window_resizable: true,
        high_dpi: false,
        // (Low graphics go without smooth edges)
        sample_count: if low::low() { 1 } else { 4 },
        // (WebGL 1 has no smooth edges for the off-screen picture in post.rs)
        platform: miniquad::conf::Platform { webgl_version: miniquad::conf::WebGLVersion::WebGL2, swap_interval: Some(display::get().vsync as i32), ..Default::default() },
        ..Default::default()
    }
}

/// Save what is on the screen as a PNG in `pictures`, beside the game. Gives the name of the file.
#[cfg(not(target_arch = "wasm32"))]
fn snap() -> Option<String> {
    let dir = std::env::current_exe().ok()?.parent()?.join("pictures");
    std::fs::create_dir_all(&dir).ok()?;
    let when = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
    let name = format!("LabLords3D-{when}.png");
    let path = dir.join(&name);
    // (fails here, and not in the thread, when nothing can be written)
    std::fs::File::create(&path).ok()?;
    let mut img = get_screen_data();
    img.bytes.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255);
    // packing a big picture takes a moment
    std::thread::spawn(move || img.export_png(&path.to_string_lossy()));
    Some(name)
}

#[macroquad::main(conf)]
async fn main() {
    let title = load_ttf_font_from_bytes(core::include_bytes!("../assets/Bungee.ttf")).expect("font");
    let body = load_ttf_font_from_bytes(core::include_bytes!("../assets/Barlow.ttf")).expect("font");
    // bake every glyph size up front so the glyph atlas never has to grow mid-game
    // (growing it mid-frame can leave text drawn as black boxes)
    let chars: Vec<char> = (32u8..127).map(|b| b as char).collect();
    // (the atlas growth bug that crashed v6 is fixed in vendor/macroquad)
    for sz in 9..=34 {
        body.populate_font_cache(&chars, sz);
    }
    for sz in ZOOM_SIZES {
        body.populate_font_cache(&chars, sz);
    }
    for sz in ui8::TITLE_SIZES {
        title.populate_font_cache(&chars, sz);
    }
    let test = std::env::var("LL_TEST").ok();
    if let Ok(m) = std::env::var("LL_FUZZ") {
        if let Ok(b) = std::env::var("LL_BIOME") {
            set_biome(b.parse().unwrap_or(0));
        }
        if let Ok(l) = std::env::var("LL_LEADER") {
            set_leader(l.parse().unwrap_or(0));
        }
        let mins: f32 = m.parse().unwrap_or(20.0);
        let mut g = Game::new(Diff::Normal);
        g.cash[0] = 5000.0;
        let mut t = 0.0;
        let mut next = 0.0;
        let mut acts = 0;
        while t < mins * 60.0 && g.over == 0 {
            g.step(1.0 / 30.0);
            t += 1.0 / 30.0;
            if t >= next {
                next = t + 0.25;
                g.fuzz_action();
                acts += 1;
            }
            g.toasts.clear();
            if (t as i32) % 120 == 0 && (t - 1.0 / 30.0) as i32 % 120 != 0 {
                eprintln!("fuzz t={:.0}s acts={} cash={:.0} ents={} alive={:?} act={} taken={} stocks={:.0} over={}", t, acts, g.cash[0], g.ents.len(), g.alive, g.v9.act, g.v9.taken, g.stock_value(), g.over);
            }
        }
        eprintln!("fuzz done: t={:.0}s acts={} over={}", t, acts, g.over);
        return;
    }
    if std::env::var("LL_VOICES").is_ok() {
        let bad = voices::check();
        println!("voice check: {}", if bad.is_empty() { "ok".to_string() } else { format!("FAILED\n{}", bad.join("\n")) });
        return;
    }
    if let Ok(dir) = std::env::var("LL_SOUNDS") {
        for k in 0..audio::CITY_N as u8 {
            std::fs::write(format!("{dir}/city{k}.wav"), audio::city(k)).unwrap();
        }
        return;
    }
    if std::env::var("LL_TAKEOVER").is_ok() {
        println!("takeover check: {}", save::takeover_check().map(|_| "ok".to_string()).unwrap_or_else(|e| format!("FAILED {e}")));
        return;
    }
    if std::env::var("LL_DELETE").is_ok() {
        println!("delete check: {}", grind::delete_check().map(|_| "ok".to_string()).unwrap_or_else(|e| format!("FAILED {e}")));
        return;
    }
    if std::env::var("LL_FOLK").is_ok() {
        match folk::check() {
            Ok(()) => println!("folk ok"),
            Err(e) => {
                println!("folk FAILED: {e}");
                std::process::exit(1);
            }
        }
        return;
    }
    if let Ok(m) = std::env::var("LL_CARS") {
        grind::cars(m.parse().unwrap_or(10.0));
        return;
    }
    if let Ok(m) = std::env::var("LL_MOVE") {
        if let Ok(b) = std::env::var("LL_BIOME") {
            set_biome(b.parse().unwrap_or(0));
        }
        grind::movement(m.parse().unwrap_or(6.0));
        return;
    }
    if let Ok(m) = std::env::var("LL_GRIND") {
        if let Ok(b) = std::env::var("LL_BIOME") {
            set_biome(b.parse().unwrap_or(0));
        }
        grind::run(m.parse().unwrap_or(40.0));
        return;
    }

    let mut sfx = vec![];
    let mut amb: Vec<Sound> = vec![];
    let mut mus_base = None;
    let mut mus_heat = None;
    let mut mus_extra: Vec<Sound> = vec![];
    if test.is_none() || std::env::var("LL_AUDIO").is_ok() {
        // every sound is worked out here, behind the loading screen: the effects, the city, then the music
        const N: usize = 12 + audio::CITY_N + 6;
        let make = |k: usize| match k {
            0..12 => audio::sfx(k as u8),
            k if k < N - 6 => audio::city((k - 12) as u8),
            k => [audio::music_base, audio::music_heat, audio::music_calm, audio::music_tense, audio::music_police, audio::music_raid][k + 6 - N](),
        };
        // (on the side, so that the city on the loading screen keeps moving; a browser has to take turns)
        #[cfg(not(target_arch = "wasm32"))]
        let made = {
            let (to, from) = std::sync::mpsc::channel();
            std::thread::spawn(move || (0..N).all(|k| to.send(make(k)).is_ok()));
            from
        };
        let mut k = 0;
        while k < N {
            hud::draw_loading(&title, &body, k as f32 / N as f32, get_frame_time().min(0.05));
            next_frame().await;
            #[cfg(target_arch = "wasm32")]
            let ready = std::iter::once(make(k));
            #[cfg(not(target_arch = "wasm32"))]
            let ready = made.try_iter();
            for bytes in ready {
                // (a browser takes a few frames to take a sound in, and those need a picture too)
                let mut taken = std::pin::pin!(load_sound_from_bytes(&bytes));
                let sound = loop {
                    match taken.as_mut().poll(&mut std::task::Context::from_waker(std::task::Waker::noop())) {
                        std::task::Poll::Ready(s) => break s,
                        std::task::Poll::Pending => {
                            hud::draw_loading(&title, &body, k as f32 / N as f32, get_frame_time().min(0.05));
                            next_frame().await;
                        }
                    }
                };
                if let Ok(s) = sound {
                    match k {
                        0..12 => sfx.push(s),
                        k if k < N - 6 => amb.push(s),
                        k if k == N - 6 => mus_base = Some(s),
                        k if k == N - 5 => mus_heat = Some(s),
                        _ => mus_extra.push(s),
                    }
                }
                k += 1;
            }
        }
    }
    for (_, s) in amb.iter().enumerate().filter(|(i, _)| audio::loops(*i)) {
        play_sound(s, PlaySoundParams { looped: true, volume: 0.0 });
    }
    for s in &mus_extra {
        play_sound(s, PlaySoundParams { looped: true, volume: 0.0 });
    }
    if let Some(s) = &mus_base {
        play_sound(s, PlaySoundParams { looped: true, volume: 0.55 });
    }
    if let Some(s) = &mus_heat {
        play_sound(s, PlaySoundParams { looped: true, volume: 0.0 });
    }

    let fog_img = Image::gen_image_color(GN as u16, GN as u16, BLACK);
    let fog_tex = Texture2D::from_image(&fog_img);
    fog_tex.set_filter(FilterMode::Linear);

    let studs = blocky::make_studs();
    blocky::init_studio(&studs);
    portraits::load();
    let mut app = App {
        ui: Ui::new(title, body, test.is_some()),
        g: None,
        state: State::Menu,
        cx: 0.0,
        cy: 0.0,
        z: 1.0,
        sel: vec![],
        tab: 0,
        mode: Mode::None,
        drag: None,
        paused: false,
        music_on: true,
        voice: voices::Voices::new(test.is_none() || std::env::var("LL_AUDIO").is_ok()),
        heat: 0.0,
        amb,
        amb_mix: [0.0; audio::CITY_N],
        siren_cd: 20.0,
        bolt: -1.0,
        horn_cd: 0.0,
        decor: make_decor(),
        fog_img,
        fog_tex,
        mus_base,
        mus_heat,
        mus_extra,
        mix: [0.55, 0.0, 0.0, 0.0, 0.0, 0.0],
        cine: None,
        tut: None,
        tut_on: true,
        tut_age: 0.0,
        tut_done_t: -1.0,
        tut_base: (0.0, 0.0, 1.0, 0, 0, 0, 0),
        cmds: 0,
        talk_age: 0.0,
        talk_new: true,
        haggle_seen: None,
        haggle_age: 0.0,
        tips: vec![],
        tips_seen: vec![],
        title: true,
        sfx,
        end_t: 0.0,
        t: 0.0,
        panel: None,
        lot_sel: None,
        hit_man: 1,
        emp_scroll: 0,
        marks: Default::default(),
        owed: 0.0,
        groups: vec![vec![]; 10],
        help: false,
        build_lock: true,
        confirm: None,
        ui_click_t: 0.0,
        key_act: None,
        last_click: (0.0, 0),
        vignette: make_vignette(),
        post: post::Post::new(),
        scene: world3d::Scene::new(studs),
        scene_parts: 0,
        photo: false,
        hud: hud::Hud::new(),
        tch: Default::default(),
    };
    // (the title takes over from the loading screen without a blink)
    app.hud.fade = 0.0;

    // Headless self-test: LL_TEST=<seconds> simulates a game, then saves screenshots.
    if let Ok(out) = std::env::var("LL_TRAILER") {
        trailer::run(&mut app, &out).await;
        return;
    }
    if std::env::var("LL_SAVETEST").is_ok() {
        println!("save check: {}", app.save_check().map(|_| "ok".to_string()).unwrap_or_else(|e| format!("FAILED {e}")));
        return;
    }
    if std::env::var("LL_CITY").is_ok() {
        return hud::city_shots(&mut app, &std::env::var("LL_SHOT").unwrap_or_else(|_| "/tmp/ll".into())).await;
    }
    if let Some(secs) = test {
        let secs: f32 = secs.parse().unwrap_or(300.0);
        let shot = std::env::var("LL_SHOT").unwrap_or_else(|_| "/tmp/ll".into());
        if let Ok(l) = std::env::var("LL_LEADER") {
            set_leader(l.parse().unwrap_or(0));
        }
        // title, menu and loading screen in front of the neon city
        for nm in ["title", "menu", "waking"] {
            for k in 0..3 {
                clear_background(BLACK);
                match nm {
                    "waking" => app.draw_waking(1.0, 0.6),
                    _ => app.draw_city(1.0),
                }
                match nm {
                    "title" => app.draw_title(),
                    "menu" => app.draw_menu(),
                    _ => {}
                }
                if k == 2 {
                    get_screen_data().export_png(&format!("{}_{}.png", shot, nm));
                }
                next_frame().await;
            }
        }
        neon::sleep();
        theme::neon(false);
        app.g = None;
        if let Ok(b) = std::env::var("LL_BIOME") {
            set_biome(b.parse().unwrap_or(0));
        }
        app.start_game(Diff::Normal);
        {
            let g = app.g.as_mut().unwrap();
            // give the player a little base so the screenshot shows things
            for (k, dx, dy) in [(BT::Crew, 180.0, 120.0), (BT::Tower, -150.0, -170.0), (BT::Lab(0), 260.0, -60.0), (BT::Lab(9), -200.0, 140.0), (BT::Launcher, 120.0, -260.0), (BT::Bunker, 300.0, 120.0), (BT::Lab(20), -300.0, -40.0), (BT::Clinic, 20.0, 250.0)] {
                g.add_b(k, 0, HOMES[0].0 + dx, HOMES[0].1 + dy, true);
            }
            for i in 0..6 {
                let k = [UT::Shooter, UT::Biker, UT::Sniper, UT::Firebug, UT::Medic, UT::Enforcer][i];
                g.add_u(k, 0, HOMES[0].0 + 300.0 + i as f32 * 24.0, HOMES[0].1 - 200.0);
            }
            g.cash[0] = 2000.0;
            if std::env::var("LL_BIZ").is_ok() {
                // exercise the business systems too
                if let Some((hx, hy)) = game::bidx(HOMES[0].0, HOMES[0].1) {
                    for by in hy.saturating_sub(2)..(hy + 2).min(LN) {
                        for bx in hx.saturating_sub(2)..(hx + 2).min(LN) {
                            g.land[by * LN + bx] = 0;
                        }
                    }
                }
                g.add_xp(2600.0);
                g.add_b(BT::Airstrip, 0, HOMES[0].0 + 420.0, HOMES[0].1 + 260.0, true);
                for i in 0..LABS.len() {
                    g.stock[i] = 300.0;
                }
                g.cash[0] = 60000.0;
                let near = (0..g.lots.len()).min_by(|&a, &b| {
                    let da = (g.lots[a].1 - HOMES[0].0).hypot(g.lots[a].2 - HOMES[0].1);
                    let db = (g.lots[b].1 - HOMES[0].0).hypot(g.lots[b].2 - HOMES[0].1);
                    da.partial_cmp(&db).unwrap()
                }).unwrap();
                let (lx, ly) = (g.lots[near].1, g.lots[near].2);
                g.explored.iter_mut().for_each(|e| *e = 1);
                eprintln!("buy lot: {}", g.buy_lot(0, near));
                eprintln!("deal: {}", g.accept_deal(0));
                g.att[2] = 60.0;
                eprintln!("ally: {}", g.propose(2));
                eprintln!("hit: {}", g.order_hit(1, 0, 2));
                // v4: research, mixing, building tools, alliances
                g.add_b(BT::Rnd, 0, HOMES[0].0 - 420.0, HOMES[0].1 + 260.0, true);
                g.add_b(BT::Mixer, 0, HOMES[0].0 - 420.0, HOMES[0].1 - 300.0, true);
                g.add_b(BT::Depot, 0, HOMES[0].0 + 420.0, HOMES[0].1 - 330.0, true);
                g.add_b(BT::Mortar, 0, HOMES[0].0 - 120.0, HOMES[0].1 + 380.0, true);
                eprintln!("research tech: {}", g.start_research(0, 0));
                g.blends[0] = true;
                let mx = g.ents.iter().find(|e| e.is(BT::Mixer)).unwrap().id;
                g.set_recipe(mx, 1);
                eprintln!("spikes placed: {}", g.place_line(BT::Spikes, HOMES[0].0 - 300.0, HOMES[0].1 + 480.0, HOMES[0].0 + 300.0, HOMES[0].1 + 480.0));
                // max the Compound and push a few buildings to level 5 for the screenshots
                let hq = g.ents.iter().find(|e| e.f == 0 && e.is(BT::Hq)).unwrap().id;
                for _ in 0..4 { g.level_up(hq); }
                for k in [BT::Lab(0), BT::Crew, BT::Bunker, BT::Lab(9)] {
                    let ids: Vec<u32> = g.ents.iter().filter(|e| e.f == 0 && e.is(k)).map(|e| e.id).collect();
                    let n = match k { BT::Lab(0) => 4, BT::Crew => 2, BT::Bunker => 3, _ => 1 };
                    for id in ids { for _ in 0..n { g.level_up(id); } }
                }
                eprintln!("upgrade all labs: {}", g.upgrade_all(BT::Lab(20)));
                g.att[3] = 90.0;
                eprintln!("ally 3: {}", g.propose(3));
                // v7
                g.cash[0] += 3_000_000.0;
                eprintln!("v7 land buy: {:?}", (0..LN * LN).find_map(|i| { let (bx, by) = (i % LN, i / LN); g.can_buy_land(bx, by).ok().map(|p| (bx, by, p)) }));
                g.add_b(BT::Academy, 0, HOMES[0].0 + 560.0, HOMES[0].1 - 60.0, true);
                g.add_u(UT::Spy, 0, HOMES[0].0 + 200.0, HOMES[0].1 - 260.0);
                g.add_u(UT::Courier, 0, HOMES[0].0 + 230.0, HOMES[0].1 - 260.0);
                g.add_u(UT::Engineer, 0, HOMES[0].0 + 260.0, HOMES[0].1 - 260.0);
                eprintln!("crew up: {} {}", g.buy_crew_up(UT::Shooter, 0), g.buy_crew_up(UT::Shooter, 1));
                for a in [2usize, 3] {
                    if g.ally[0][a] {
                        eprintln!("outpost in {}: {}", a, g.open_outpost(a));
                    }
                }
                let foe = (1..NG).find(|&f| !g.ally[0][f]).unwrap_or(1);
                eprintln!("sabo: {} {:?}", g.start_sabo(foe, 0), g.can_sabo(foe));
                eprintln!("lux: {} {}", g.buy_lux(0), g.buy_lux(1));
                let hq = g.ents.iter().find(|e| e.f == 0 && e.is(BT::Hq)).unwrap().id;
                for _ in 0..15 { g.level_up(hq); }
                if let Some(id) = g.ents.iter().find(|e| e.f == 0 && e.is(BT::Lab(20))).map(|e| e.id) {
                    for _ in 0..19 { g.level_up(id); }
                }
                if let Some(id) = g.ents.iter().find(|e| e.f == 0 && e.is(BT::Tower)).map(|e| e.id) {
                    for _ in 0..14 { g.level_up(id); }
                }
                for _ in 0..3 {
                    if let Some(c) = g.gen_contract() { g.contract_offers.push(c); }
                }
                eprintln!("sign venture: {}", (0..g.contract_offers.len()).any(|i| g.sign_contract(i)));
                eprintln!("joint: {}", g.plan_joint(2, 1));
                eprintln!("borrow: {}", g.borrow(3));
                eprintln!("merge cost: {:?}", g.merge_cost(3));
                // v8: rivals and the mix lab
                eprintln!("sit-down: {} {:?}", g.rival_act(4, 0), g.rival_ok(5, 1));
                eprintln!("shake down: {}", g.rival_act(5, 1));
                g.v8.mix_pick = (0, 9, 1, 2, 4242);
                eprintln!("invent: {:?} {}", g.can_invent(), g.invent());
                g.v8.mix_pick = (20, 0, 3, 3, 77);
                eprintln!("invent 2: {}", g.invent());
                eprintln!("v8 cines queued: {}", g.v8.cines.len());
                // v5: new defenses, weapons, dark web, police
                let (hx, hy) = HOMES[0];
                for (k, dx, dy) in [(BT::Sentry, 160.0, -420.0), (BT::Flamer, 300.0, -420.0), (BT::Shock, 450.0, -420.0), (BT::Rocket, 160.0, -560.0), (BT::Cannon, 360.0, -580.0), (BT::Server, -560.0, -60.0), (BT::Lab(ARMS0 as u8), -560.0, 120.0), (BT::Lab(28), -300.0, -560.0), (BT::Lab(33), -560.0, -300.0)] {
                    g.add_b(k, 0, hx + dx, hy + dy, true);
                }
                for i in ARMS0..LABS.len() {
                    g.stock[i] = 200.0;
                }
                g.heat = 70.0;
                g.pol_t = 5.0;
                let _ = (lx, ly);
                // v6: fuse a sentry into the shock coil, lab boosts, covert ops, a nuke
                g.add_b(BT::Sentry, 0, hx + 560.0, hy - 300.0, true);
                g.reindex();
                let coil = g.ents.iter().find(|e| e.f == 0 && e.is(BT::Shock)).unwrap().id;
                eprintln!("combo partner: {:?}", g.combo_partner(coil));
                eprintln!("combine: {}", g.combine(coil));
                let snt = g.ents.iter().find(|e| e.f == 0 && e.is(BT::Sentry)).unwrap().id;
                eprintln!("combine sentry: {:?} {}", g.combo_partner(snt), g.combine(snt));
                let lab = g.ents.iter().find(|e| e.f == 0 && e.is(BT::Lab(0))).unwrap().id;
                let before = g.inc_of(g.get(lab).unwrap(), None);
                for k in 0..BOOSTS.len() {
                    g.buy_boost(lab, k);
                }
                eprintln!("boosts: inc {:.1} -> {:.1}, mask {:b}", before, g.inc_of(g.get(lab).unwrap(), None), g.get(lab).unwrap().boosts);
                g.cash[0] += 40000.0;
                eprintln!("op cash: {} / op plans: {}", g.start_op(1, 1), g.start_op(0, 5));
                g.cash[0] += NUKE_COST;
                let before: usize = g.ents.iter().filter(|e| e.f == 4).count();
                eprintln!("nuke: {}", g.nuke(4));
                g.reindex();
                eprintln!("nuke: gang 4 had {} things", before);
            }
            let n = (secs * 30.0) as i32;
            for i in 0..n {
                g.step(1.0 / 30.0);
                if g.over != 0 {
                    eprintln!("game over state {} at {:.0}s", g.over, g.t);
                    break;
                }
                if let Some(w) = g.raid_warn {
                    if w.4 > 39.9 {
                        eprintln!("RAID WARN t={:.0} gang {} crew {} two-pronged={}", g.t, w.0, w.3, !g.ai[w.0].group2.is_empty());
                    }
                }
                if i % 900 == 0 {
                    let units: Vec<usize> = (0..NG).map(|f| g.ents.iter().filter(|e| e.f == f && !e.is_b()).count()).collect();
                    let blds: Vec<usize> = (0..NG).map(|f| g.ents.iter().filter(|e| e.f == f && e.is_b()).count()).collect();
                    eprintln!("t={:.0}s cash={:?} units={:?} buildings={:?} waves={:?} dirty={:.0} washed={:.0} deals={} rep={} ov={} fronts={} alive={:?}", g.t, g.cash.map(|c| c as i32), units, blds, g.ai.iter().map(|a| a.wave).collect::<Vec<_>>(), g.dirty, g.washed, g.deals_done, g.rep, g.ov_offers.len(), g.ents.iter().filter(|e| e.f == 0 && matches!(e.bt(), Some(BT::Front(_)))).count(), g.alive);
                    if std::env::var("LL_BIZ").is_ok() {
                        if !g.offers.is_empty() { g.accept_deal(0); }
                        if !g.ov_offers.is_empty() { g.accept_overseas(0); }
                        for k in 0..g.dw_offers.len() { if g.accept_dw(k) { break; } }
                        eprintln!("  heat={:.0} police_raiding={} raids={} dw_done={} dw_active={} mood={}", g.heat, g.police_raiding(), g.pol_raids, g.dw_done, g.dw_active.len(), g.mood);
                        for o in &g.ops { for id in &o.units { if let Some(u) = g.get(*id) { eprintln!("    op unit {} at ({:.0},{:.0}) order {:?} hp {:.0} near {:?}", id, u.x, u.y, u.order, u.hp, g.ents.iter().filter(|e| e.id != u.id && (e.x - u.x).hypot(e.y - u.y) < 160.0).map(|e| (e.name(), e.x as i32, e.y as i32, e.rad() as i32, e.f)).collect::<Vec<_>>()); } } }
                        eprintln!("  ops={:?} ops_done={} crew_dmg={:.2} gang4={} boss_back={:?}", g.ops.iter().map(|o| (o.foe, o.stage, o.caught)).collect::<Vec<_>>(), g.ops_done, g.crew_dmg, g.ents.iter().filter(|e| e.f == 4).count(), g.boss_back.map(|b| b as i32));
                        if g.ops.is_empty() && g.t > 100.0 {
                            for f in 1..NG {
                                if g.start_op((f % 3) as u8, f) {
                                    break;
                                }
                            }
                        }
                    }
                }
            }
            g.toasts.clear();
        }
        app.sel = app.g.as_ref().unwrap().ents.iter().filter(|e| e.f == 0 && e.is(BT::Crew)).map(|e| e.id).take(1).collect();
        app.go_home();
        for _ in 0..3 {
            clear_background(BLACK);
            app.draw_world();
            app.draw_hud();
            next_frame().await;
        }
        clear_background(BLACK);
        app.draw_world();
        app.draw_hud();
        get_screen_data().export_png(&format!("{}_game.png", shot));
        if std::env::var("LL_FOG").is_ok() {
            // unexplored land: gray but readable, with no sign of the gang living there
            let keep = app.g.as_ref().unwrap().t;
            for (tm, t) in [("day", 360.0), ("night", 500.0)] {
                app.g.as_mut().unwrap().t = t;
                for (nm, x, y, z) in [("edge", HOMES[0].0 + 700.0, HOMES[0].1 - 500.0, 0.6), ("rival", HOMES[3].0, HOMES[3].1, 0.8), ("close", HOMES[0].0 + 1100.0, HOMES[0].1 - 900.0, 1.6)] {
                    (app.cx, app.cy, app.z) = (x, y, z);
                    app.scene.clear();
                    let g = app.g.as_ref().unwrap();
                    let wr = app.view().world_rect();
                    let near: Vec<&Ent> = g.ents.iter().filter(|e| e.f != 0 && wr.contains(vec2(e.x, e.y))).collect();
                    let shown = near.iter().filter(|e| g.can_see(e)).count();
                    eprintln!("fog {tm} {nm}: {} rival things in view, {shown} shown, {:.0}% of the map explored", near.len(), g.explored.iter().filter(|e| **e > 0).count() as f32 * 100.0 / (GN * GN) as f32);
                    for _ in 0..2 {
                        clear_background(BLACK);
                        app.draw_world();
                        app.draw_hud();
                        next_frame().await;
                    }
                    let mut ms = 0.0;
                    for _ in 0..20 {
                        let t0 = get_time();
                        clear_background(BLACK);
                        app.draw_world();
                        ms += (get_time() - t0) * 50.0;
                        next_frame().await;
                    }
                    clear_background(BLACK);
                    app.draw_world();
                    app.draw_hud();
                    get_screen_data().export_png(&format!("{}_fog_{}_{}.png", shot, nm, tm));
                    eprintln!("  {ms:.1} ms a frame, {} faces", app.scene_parts);
                }
            }
            app.g.as_mut().unwrap().t = keep;
            app.scene.clear();
            app.go_home();
        }
        if std::env::var("LL_FACES").is_ok() {
            // every portrait (every other one mid-word), then the side panel and the end screen
            clear_background(c(0x202028));
            let (cw, ch) = (screen_width() / 5.0, screen_height() / 3.0);
            for k in 0..15usize {
                let who = match k { 0..=5 => Face::Leader(k), 6..=12 => Face::Boss(k - 5), 13 => Face::Skeeter, _ => Face::Rex };
                let (x, y, w) = ((k % 5) as f32 * cw + 10.0, (k / 5) as f32 * ch + 8.0, (cw - 70.0).min((ch - 16.0) / 1.25));
                portraits::portrait(who, x, y, w, 0.1, k % 2 == 0, 1.0);
                portraits::head(who, x + w + 8.0, y, 44.0, 0.1);
            }
            get_screen_data().export_png(&format!("{}_faces.png", shot));
            next_frame().await;
            let keep = app.sel.clone();
            app.sel = app.g.as_ref().unwrap().ents.iter().filter(|e| e.f == 0 && e.ut() == Some(UT::Chem)).map(|e| e.id).collect();
            clear_background(BLACK);
            app.draw_world();
            app.draw_hud();
            get_screen_data().export_png(&format!("{}_face_side.png", shot));
            next_frame().await;
            app.sel = keep;
            clear_background(BLACK);
            app.draw_world();
            app.draw_end();
            get_screen_data().export_png(&format!("{}_face_end.png", shot));
            next_frame().await;
        }
        // v9: the tutorial guide, a phone call, a boss, and the top-left panel with a job and a tip
        app.tips.clear();
        app.tip("sel_b");
        app.tips[0].1 = 2.0;
        for (i, done) in [(0usize, false), (3, false), (3, true), (6, false)] {
            app.tut = Some(i);
            app.tut_age = 30.0;
            app.tut_done_t = if done { 0.5 } else { -1.0 };
            app.tut_mark();
            clear_background(BLACK);
            app.draw_world();
            app.draw_hud();
            app.draw_tutorial(0.0);
            get_screen_data().export_png(&format!("{}_tut{}{}.png", shot, i, if done { "done" } else { "" }));
        }
        app.tut = None;
        {
            let g = app.g.as_mut().unwrap();
            g.v9.talks.clear();
            g.say(Who::Ceo, "Hey! Hey hey. Rex Voltaire, Quantum Pineapple. I'm wearing a leather jacket right now. You can't see it. It's very shiny.");
            g.v9.job = Some(Job { kind: 0, target: 20000.0, start: g.earned, reward: 7000.0, t: 140.0, len: 180.0 });
        }
        for nm in ["talk_ceo", "talk_boss"] {
            if nm == "talk_boss" {
                let g = app.g.as_mut().unwrap();
                g.v9.talks.clear();
                g.say(Who::Boss(3), "Keep your people off our blocks and we'll talk business.");
            }
            app.talk_new = true;
            app.draw_talks(0.0);
            app.talk_age = 20.0;
            clear_background(BLACK);
            app.draw_world();
            app.draw_hud();
            app.draw_talks(0.0);
            get_screen_data().export_png(&format!("{}_{}.png", shot, nm));
        }
        app.g.as_mut().unwrap().v9.talks.clear();
        {
            // buy-and-build past your edge
            let g = app.g.as_mut().unwrap();
            // a buyable block with a free spot that your territory reaches
            let offs = [(0.0, 0.0), (-90.0, -90.0), (90.0, -90.0), (-90.0, 90.0), (90.0, 90.0), (0.0, -110.0), (0.0, 110.0)];
            let spot = (0..LN * LN).find_map(|i| {
                let (bx, by) = (i % LN, i / LN);
                g.can_buy_land(bx, by).ok()?;
                let (x, y) = ((bx as f32 + 0.5) * ROAD, (by as f32 + 0.5) * ROAD);
                offs.iter().any(|o| g.can_place_ex(BT::Lab(0), 0, x + o.0, y + o.1, false)).then_some((x, y))
            });
            g.cash[0] += 50000.0;
            if let Some((x, y)) = spot {
                let before = g.land_bought;
                // the block centre can hold street props, so try a few spots in the block
                let need = g.land_needed(BT::Lab(0), x, y).map(|v| v.1);
                let place = [(0.0, 0.0), (-90.0, -90.0), (90.0, -90.0), (-90.0, 90.0), (90.0, 90.0), (0.0, -110.0), (0.0, 110.0)];
                let free = place.iter().find(|o| g.can_place_ex(BT::Lab(0), 0, x + o.0, y + o.1, false)).copied();
                let ok = free.map(|o| g.buy_and_build(BT::Lab(0), x + o.0, y + o.1)).unwrap_or(false);
                eprintln!("buy and build: needed {:?} spot {:?} ok {} land {} -> {}", need, free, ok, before, g.land_bought);
            }
        }
        // mid-map look
        app.cx = WW / 2.0;
        app.cy = WH / 2.0;
        app.z = 0.6;
        app.g.as_mut().unwrap().explored.iter_mut().for_each(|e| *e = 1);
        app.g.as_mut().unwrap().vis.iter_mut().for_each(|e| *e = 1);
        clear_background(BLACK);
        app.draw_world();
        app.draw_hud();
        get_screen_data().export_png(&format!("{}_wide.png", shot));
        // close-up
        app.go_home();
        app.z = 2.6;
        clear_background(BLACK);
        app.draw_world();
        app.draw_hud();
        get_screen_data().export_png(&format!("{}_close.png", shot));
        // rubble where a building fell (looks only)
        {
            let g = app.g.as_ref().unwrap();
            let (x, y) = (app.cx - 250.0, app.cy + 260.0);
            if let Ok(mut sc) = SCARS.lock() {
                sc.push((x, y, 90.0, g.t - 5.0));
                sc.push((x - 300.0, y - 240.0, 70.0, g.t - 60.0));
            }
        }
        app.z = 1.6;
        clear_background(BLACK);
        app.draw_world();
        app.draw_hud();
        get_screen_data().export_png(&format!("{}_rubble.png", shot));
        if let Ok(mut sc) = SCARS.lock() {
            sc.clear();
        }
        // night + rain
        {
            let g = app.g.as_mut().unwrap();
            g.t = 180.0 - 40.0 + 360.0 * (g.t / 360.0).ceil();
        }
        app.z = 1.0;
        app.cx += 200.0;
        app.t = 140.0;
        clear_background(BLACK);
        app.draw_world();
        app.draw_hud();
        get_screen_data().export_png(&format!("{}_night.png", shot));
        app.z = 2.2;
        app.go_home();
        clear_background(BLACK);
        app.draw_world();
        app.draw_hud();
        get_screen_data().export_png(&format!("{}_levels.png", shot));
        // the police precinct
        {
            let g = app.g.as_mut().unwrap();
            g.explored.iter_mut().for_each(|e| *e = 1);
            g.vis.iter_mut().for_each(|e| *e = 1);
        }
        app.cx = PRECINCT.0;
        app.cy = PRECINCT.1;
        app.z = 1.4;
        clear_background(BLACK);
        app.draw_world();
        app.draw_hud();
        get_screen_data().export_png(&format!("{}_precinct.png", shot));
        // the new defense line
        app.go_home();
        app.cx += 300.0;
        app.cy -= 480.0;
        app.z = 1.6;
        app.tab = 8;
        clear_background(BLACK);
        app.draw_world();
        app.draw_hud();
        get_screen_data().export_png(&format!("{}_defense.png", shot));
        app.tab = 0;
        app.help = true;
        clear_background(BLACK);
        app.draw_world();
        app.draw_hud();
        get_screen_data().export_png(&format!("{}_help.png", shot));
        app.help = false;
        // a spoken line with no dialogue box, and the menu with the voices button
        app.voice.on = true;
        app.voice.bark("captain_raid1");
        clear_background(BLACK);
        app.draw_world();
        app.draw_hud();
        app.draw_subtitle();
        get_screen_data().export_png(&format!("{}_subtitle.png", shot));
        clear_background(BLACK);
        app.draw_world();
        app.draw_menu();
        get_screen_data().export_png(&format!("{}_menu_voices.png", shot));
        app.voice.toggle();
        // v6: a nuke going off
        {
            let g = app.g.as_mut().unwrap();
            g.cash[0] += NUKE_COST;
            let foe = (1..NG).find(|&f| g.alive[f] && !g.ally[0][f]).unwrap_or(1);
            g.nuke(foe);
            for _ in 0..60 {
                g.step(1.0 / 30.0);
            }
            g.toasts.clear();
            let (nx, ny, _) = g.nuke_at.unwrap();
            app.cx = nx;
            app.cy = ny - 200.0;
        }
        app.z = 0.45;
        clear_background(BLACK);
        app.draw_world();
        app.draw_hud();
        get_screen_data().export_png(&format!("{}_nuke.png", shot));
        // selection panel on a boosted lab and the fused defense
        for (nm, pick) in [("lab", 0), ("combo", 1)] {
            let g = app.g.as_ref().unwrap();
            let id = g.ents.iter().find(|e| e.f == 0 && if pick == 0 { e.boosts != 0 } else { matches!(e.bt(), Some(BT::Combo(_))) }).map(|e| (e.id, e.x, e.y));
            if let Some((id, x, y)) = id {
                app.sel = vec![id];
                app.cx = x;
                app.cy = y;
                app.z = 2.0;
                clear_background(BLACK);
                app.draw_world();
                app.draw_hud();
                get_screen_data().export_png(&format!("{}_sel_{}.png", shot, nm));
            }
        }
        app.sel.clear();
        // the police shakedown: rules first, then pictures of the convoy, the card and both answers
        if std::env::var("LL_SHAKE").is_ok() {
            let bad = game::shake_check();
            println!("shakedown check: {}", if bad.is_empty() { "ok".to_string() } else { format!("FAILED: {}", bad.join("; ")) });
            let g = app.g.as_mut().unwrap();
            g.decision = None;
            g.convoy = None;
            g.bribe_t = 0.0;
            g.mods.clear();
            g.heat = 90.0;
            if g.precinct().is_none() { g.spawn_precinct(); g.reindex(); }
            println!("convoy on this map: {}", g.start_convoy());
            for (nm, phase) in [("shake_drive", 0u8), ("shake_card", 2), ("shake_fight", 4)] {
                let g = app.g.as_mut().unwrap();
                if phase == 4 { g.decide(2); g.decision = None; }
                for i in 0..900 {
                    let Some(cv) = &g.convoy else { break };
                    if if phase == 0 { i > 210 } else if phase == 4 { i > 40 } else { cv.phase >= 2 } { break }
                    g.event_t = 99.0;
                    g.step(1.0 / 30.0);
                }
                if let Some(cv) = &g.convoy {
                    let (x, y, ..) = cv.car(cv.cars / 2);
                    (app.cx, app.cy, app.z) = (x, y + if phase == 2 { 50.0 } else { 0.0 }, 1.5);
                }
                app.haggle_age = 30.0;
                for _ in 0..2 {
                    clear_background(BLACK);
                    app.draw_world();
                    app.ui.pressed = false;
                    app.draw_hud();
                    if phase == 2 { app.draw_decision(); app.haggle_age = 30.0; }
                }
                get_screen_data().export_png(&format!("{}_{}.png", shot, nm));
            }
            let g = app.g.as_mut().unwrap();
            g.convoy = None;
            g.ents.retain(|e| !(e.f == POL && e.role == Role::Raid));
            g.reindex();
        }
        // v7: an event card, its result, a negotiation, and land mode
        {
            let g = app.g.as_mut().unwrap();
            g.decision = Some(g.gen_event());
        }
        app.go_home();
        app.z = 1.0;
        for (nm, step) in [("event", 0), ("event_result", 1)] {
            if step == 1 {
                app.g.as_mut().unwrap().decide(0);
            }
            clear_background(BLACK);
            app.draw_world();
            app.ui.pressed = false;
            app.draw_hud();
            app.draw_decision();
            get_screen_data().export_png(&format!("{}_{}.png", shot, nm));
        }
        {
            let g = app.g.as_mut().unwrap();
            g.decision = None;
            for i in 0..g.stock.len() { g.stock[i] = 900.0; }
            g.active.clear();
            eprintln!("haggle: {}", g.haggle(0));
        }
        clear_background(BLACK);
        app.draw_world();
        app.draw_hud();
        app.draw_decision();
        app.haggle_age = 30.0;
        clear_background(BLACK);
        app.draw_world();
        app.draw_hud();
        app.draw_decision();
        get_screen_data().export_png(&format!("{}_haggle.png", shot));
        app.g.as_mut().unwrap().decide(1);
        app.haggle_age = 30.0;
        app.draw_decision();
        app.haggle_age = 30.0;
        clear_background(BLACK);
        app.draw_world();
        app.draw_hud();
        app.draw_decision();
        get_screen_data().export_png(&format!("{}_haggle_result.png", shot));
        app.g.as_mut().unwrap().decision = None;
        app.mode = Mode::Land;
        app.z = 0.5;
        app.ui.mouse = vec2(screen_width() * 0.42, screen_height() * 0.38);
        clear_background(BLACK);
        app.draw_world();
        app.draw_land();
        app.draw_hud();
        get_screen_data().export_png(&format!("{}_land.png", shot));
        app.mode = Mode::None;
        // v8: cinematics frozen at their best moments
        app.panel = None;
        {
            let g = app.g.as_mut().unwrap();
            g.v8.cines.clear();
            let f = (1..NG).find(|&f| g.alive[f] && !g.ally[0][f]).unwrap_or(1);
            let (sx, sy) = (HOMES[0].0 + 900.0, HOMES[0].1 - 500.0);
            let n = g.ents.len();
            for i in 0..8 {
                g.add_u([UT::Thug, UT::Shooter, UT::Enforcer, UT::Biker][i % 4], f, sx + (i % 4) as f32 * 30.0, sy + (i / 4) as f32 * 30.0);
            }
            let _ = n;
            g.v8.raid_cine_t = 0.0;
            g.cine_raid(f, sx, sy, 8, "north-east");
            g.raid_warn = Some((f, sx, sy, 8, 40.0));
            g.compute_fog();
            g.cine_takedown(f, "Your crew burned their Compound. Their boss is dead, and every building and block they had is yours.");
            g.reveal("THE NUKE", "You hit $10,000,000. A nuke is for sale in Empire > Ops. One launch flattens most of a rival's base.", 0xff4030);
        }
        app.go_home();
        let cines: Vec<game::Cine> = app.g.as_ref().unwrap().v8.cines.clone();
        for (c, times) in cines.iter().zip([vec![0.6, 1.5, 2.6], vec![1.6, 2.9, 3.05, 4.4], vec![1.4]]) {
            for t in times {
                let from = (app.cx, app.cy, app.z);
                app.cine = Some(ui8::CinePlay { c: c.clone(), t: 0.0, from, hit: true });
                // run the camera move up to t
                let mut tt: f32 = 0.0;
                while tt < t {
                    let d = (t - tt).min(0.05);
                    if let Some(cp) = app.cine.as_mut() {
                        cp.t = tt;
                    }
                    app.cine_tick(d);
                    tt += d;
                }
                if let Some(cp) = app.cine.as_mut() {
                    cp.t = t;
                } else {
                    app.cine = Some(ui8::CinePlay { c: c.clone(), t, from, hit: true });
                }
                clear_background(BLACK);
                app.draw_world();
                app.ui.pressed = false;
                app.draw_hud();
                app.draw_cine();
                get_screen_data().export_png(&format!("{}_cine{}_{:.0}.png", shot, c.kind, t * 10.0));
                app.cx = from.0;
                app.cy = from.1;
                app.z = from.2;
            }
        }
        app.cine = None;
        app.g.as_mut().unwrap().v8.cines.clear();
        app.go_home();
        app.z = 1.0;
        {
            // v9: open the stock market and trade a bit
            let g = app.g.as_mut().unwrap();
            g.earned = g.earned.max(1_600_000.0);
            g.cash[0] += 2_000_000.0;
            for _ in 0..200 {
                g.step(1.0 / 10.0);
            }
            let on = g.v9.mkt_on;
            let (b0, b1, s1) = (g.buy_stock(0, 100000.0), g.buy_stock(1, 50000.0), g.sell_stock(1, 0.5));
            eprintln!("stocks on: {} bought {} {} sold {}", on, b0, b1, s1);
            for _ in 0..60 {
                g.step(1.0 / 10.0);
            }
            g.v8.cines.clear();
            g.v9.talks.clear();
        }
        for (i, name) in ["deals", "ship", "dw", "fronts", "gangs", "police", "hits", "rnd", "rep", "ops", "trade", "outposts", "crew", "lux", "market", "arms", "rivals", "mix", "goals", "stocks", "clients"].iter().enumerate() {
            app.panel = Some(i);
            clear_background(BLACK);
            app.draw_world();
            app.draw_hud();
            get_screen_data().export_png(&format!("{}_emp_{}.png", shot, name));
        }
        // face to face with a stranger, then with a client, and what they answer
        app.panel = None;
        for (nm, client, act) in [("talk_new", false, None), ("talk_client", true, None), ("talk_answer", true, Some(0))] {
            let g = app.g.as_mut().unwrap();
            g.decision = None;
            if !client {
                // nobody new lives near the first plot, so have one introduced
                if let Some(n) = g.folk.people.iter_mut().find(|n| n.cop) {
                    n.intro = true;
                }
            }
            let who = (0..g.folk.people.len()).find(|&i| g.can_meet(i) && g.folk.people[i].client() == client && (!client || g.offer_of(i).is_some()));
            if let Some(i) = who.or((0..g.folk.people.len()).find(|&i| g.can_meet(i))) {
                assert!(g.talk_to(i));
            }
            if let Some(k) = act {
                g.decide(k);
            }
            app.draw_decision();
            app.haggle_age = 30.0;
            clear_background(BLACK);
            app.draw_world();
            app.draw_hud();
            app.draw_decision();
            get_screen_data().export_png(&format!("{}_{}.png", shot, nm));
        }
        // people on the street, with their markers
        {
            let g = app.g.as_mut().unwrap();
            g.decision = None;
            g.explored.iter_mut().for_each(|e| *e = 1);
            g.vis.iter_mut().for_each(|e| *e = 1);
            // on to the next late morning, when people are out
            while !(10.0..11.0).contains(&folk::hour(g.t)) {
                g.t += 1.0;
            }
            for _ in 0..600 {
                g.step_folk(0.1);
            }
            let mut seen = 0;
            for city in [false, true] {
                let g = app.g.as_mut().unwrap();
                let Some(p) = g.folk.people.iter().find(|n| n.show > 0.9 && n.here() && areas::is_city((n.x / ROAD) as i32, (n.y / ROAD) as i32) == city && (city || n.client())).map(|n| (n.x, n.y)) else { continue };
                (app.cx, app.cy, app.z) = (p.0, p.1, 2.2);
                println!("person at {:.0},{:.0} in block {:.0},{:.0}", p.0, p.1, p.0 % ROAD, p.1 % ROAD);
                clear_background(BLACK);
                app.draw_world();
                app.draw_hud();
                get_screen_data().export_png(&format!("{}_folk{}.png", shot, city as u8));
                seen += 1;
            }
            println!("people shots: {seen}");
        }
        app.g.as_mut().unwrap().decision = None;
        if std::env::var("LL_MODELS").is_ok() {
            // a contact sheet of every building, level and crew type
            let mut all = vec![BT::Hq, BT::Precinct, BT::Safe, BT::Crew, BT::Armory, BT::Clinic, BT::Server, BT::Rnd, BT::Academy, BT::Gym, BT::ChopShop, BT::Mixer, BT::Pawn, BT::Phone, BT::Stash, BT::Depot, BT::Market, BT::Outpost, BT::Tower, BT::Nest, BT::Camera, BT::Cannon, BT::Rocket, BT::Launcher, BT::Bunker, BT::Sentry, BT::Flamer, BT::Shock, BT::Mortar, BT::Airstrip, BT::Port, BT::Wall, BT::Spikes];
            all.extend((0..LUXURY.len() as u8).map(BT::Lux));
            all.extend((0..FRONTS.len() as u8).map(BT::Front));
            all.extend((0..LABS.len() as u8).map(BT::Lab)); all.extend((0..COMBOS.len() as u8).map(BT::Combo));
            let look = |bt: BT, lvl: u8, done: bool, prog: f32| builds::Look { bt, f: 0, lvl, done, prog, ang: 0.9, flash: 0.0, boosts: 7, time: 3.0 };
            #[cfg(feature = "clip")]
            {
                let mut sum = std::collections::HashMap::new();
                for bt in &all {
                    for (lvl, done, prog) in [(1, false, 0.1), (1, false, 0.4), (1, false, 0.8), (1, true, 1.0), (2, true, 1.0), (3, true, 1.0), (5, true, 1.0), (8, true, 1.0), (10, true, 1.0), (15, true, 1.0), (20, true, 1.0)] {
                        clip::start();
                        let mut m = blocky::M::studio(vec3(0.0, 900.0, 700.0));
                        builds::building(&mut m, &blocky::at(0.0, 0.0, 0.0), &look(*bt, lvl, done, prog));
                        let was = sum.len();
                        clip::finish(&mut sum, 0.03);
                        if sum.len() > was {
                            println!("{bt:?} L{lvl} done {done}: {} new", sum.len() - was);
                        }
                    }
                }
                for ut in [UT::Thug, UT::Biker, UT::Shooter, UT::Enforcer, UT::Sniper, UT::Firebug, UT::Medic, UT::Courier, UT::Spy, UT::Engineer, UT::Cop, UT::Swat] {
                    clip::start();
                    let mut m = blocky::M::studio(vec3(0.0, 900.0, 700.0));
                    blocky::unit(&mut m, &blocky::at(0.0, 0.0, 0.0), ut, 2, &UnitLook { ang: 0.0, walk: 4.0, run: 1.0, flash: 0.0, swing: 0.0, rank: 0, hurt: 0.0, look: 0.0, alert: 1.0, act: (0, 0.0) }, 3.0, 1);
                    clip::finish(&mut sum, 0.03);
                }
                let mut l: Vec<_> = sum.into_iter().collect();
                l.sort_by(|a, b| b.1.1.total_cmp(&a.1.1));
                for ((a, b), (n, area, p)) in l {
                    println!("MODEL {area:>8.0} {n:>5}x  {a} | {b}  h{:.1}", p.y);
                }
            }
            let mut page = 0;
            for set in all.chunks(40) {
                clear_background(c(0x2a3038));
                for (i, bt) in set.iter().enumerate() {
                    let (x, y) = ((i % 8) as f32 * 180.0, (i / 8) as f32 * 172.0);
                    let span = bt.d().s * 1.7 + 16.0;
                    blocky::show(x + 4.0, y, 168.0, 1.0, span, span * 0.2, 0.75, |m| builds::building(m, &blocky::yaw(&blocky::at(0.0, 0.0, 0.0), -0.35), &look(*bt, 1, true, 1.0)));
                    app.ui.text(&format!("{:?}", bt), x + 8.0, y + 14.0, 14, WHITE);
                }
                get_screen_data().export_png(&format!("{}_models{}.png", shot, page));
                page += 1;
                next_frame().await;
            }
            clear_background(c(0x2a3038));
            for (i, (bt, lvl, done, prog)) in [(BT::Lab(0), 2, true, 1.0), (BT::Lab(0), 3, true, 1.0), (BT::Lab(0), 5, true, 1.0), (BT::Lab(0), 10, true, 1.0), (BT::Lab(0), 20, true, 1.0), (BT::Hq, 2, true, 1.0), (BT::Hq, 5, true, 1.0), (BT::Hq, 20, true, 1.0), (BT::Crew, 1, false, 0.1), (BT::Crew, 1, false, 0.4), (BT::Crew, 1, false, 0.8), (BT::Tower, 4, true, 1.0), (BT::Tower, 10, true, 1.0), (BT::Crew, 10, true, 1.0), (BT::Front(0), 5, true, 1.0), (BT::Bunker, 5, true, 1.0)].iter().enumerate() {
                let (x, y) = ((i % 8) as f32 * 180.0, (i / 8) as f32 * 172.0);
                let span = bt.d().s * 1.7 + 16.0;
                blocky::show(x + 4.0, y, 168.0, 1.0, span, span * 0.25, 0.75, |m| builds::building(m, &blocky::yaw(&blocky::at(0.0, 0.0, 0.0), -0.35), &look(*bt, *lvl, *done, *prog)));
                app.ui.text(&format!("{:?} L{}", bt, lvl), x + 8.0, y + 14.0, 14, WHITE);
            }
            for (i, ut) in [UT::Thug, UT::Biker, UT::Shooter, UT::Enforcer, UT::Sniper, UT::Firebug, UT::Medic, UT::Courier, UT::Spy, UT::Engineer, UT::Cop, UT::Swat].iter().enumerate() {
                let (x, y) = ((i % 8) as f32 * 180.0, 344.0 + (i / 8) as f32 * 172.0);
                blocky::show(x + 4.0, y, 168.0, 1.0, 64.0, 20.0, 0.35, |m| blocky::unit(m, &blocky::yaw(&blocky::at(0.0, 0.0, 0.0), 1.0), *ut, 2, &UnitLook { ang: 0.0, walk: 4.0, run: 1.0, flash: 0.0, swing: 0.0, rank: 0, hurt: 0.0, look: 0.0, alert: 1.0, act: (0, 0.0) }, 3.0, i as u32));
                app.ui.text(&format!("{:?}", ut), x + 8.0, y + 14.0, 14, WHITE);
            }
            for i in 0..6 {
                faces::leader_at(i, 90.0 + i as f32 * 180.0, 850.0, 260.0, 1.0, 1.1, 0.0, 1.0, 1.0);
            }
            get_screen_data().export_png(&format!("{}_models_x.png", shot));
            next_frame().await;
        }
        if std::env::var("LL_MOVES").is_ok() {
            // every movement, one row each, eight steps from left to right
            use blocky::*;
            let still = UnitLook { ang: 0.0, walk: 0.0, run: 0.0, flash: 0.0, swing: 0.0, rank: 0, hurt: 0.0, look: 0.0, alert: 0.0, act: (0, 0.0) };
            let at_ease = |k: f32| (UnitLook { ..still }, k);
            let doing = |a: u8| move |k: f32| (UnitLook { act: (a, 0.2 + k * 0.6), ..still }, k * 1.8);
            let walk = |alert: f32| move |k: f32| (UnitLook { walk: k * std::f32::consts::TAU / 0.22, run: 1.0, alert, ..still }, k);
            let hit = |k: f32| (UnitLook { swing: 0.25 * (1.0 - k), alert: 1.0, ..still }, k);
            let shot_ = |k: f32| (UnitLook { flash: (0.1 - k * 0.3).max(0.0), alert: 1.0, ..still }, k);
            type Row<'a> = (&'a str, UT, &'a dyn Fn(f32) -> (UnitLook, f32));
            let rows: [&[Row]; 3] = [
                &[("walk", UT::Thug, &walk(0.0)), ("walk with a gun", UT::Shooter, &walk(0.0)), ("fight walk", UT::Shooter, &walk(1.0)), ("heavy walk", UT::Enforcer, &walk(0.0)), ("hammer", UT::Enforcer, &hit), ("bat", UT::Thug, &hit)],
                &[("shoot", UT::Shooter, &shot_), ("stretch", UT::Thug, &doing(STRETCH)), ("phone", UT::Courier, &doing(PHONE)), ("dance", UT::Medic, &doing(DANCE)), ("wave", UT::Engineer, &doing(WAVE)), ("cheer", UT::Sniper, &doing(CHEER))],
                &[("leader walk", UT::Chem, &walk(0.0)), ("leader hit", UT::Chem, &hit), ("leader dance", UT::Chem, &doing(DANCE)), ("ride", UT::Biker, &walk(0.0)), ("at ease", UT::Swat, &at_ease), ("out", UT::Cop, &doing(LIMP))],
            ];
            for (page, set) in rows.iter().enumerate() {
                clear_background(c(0x2a3038));
                for (j, (name, ut, f)) in set.iter().enumerate() {
                    for i in 0..8 {
                        let (lk, time) = f(i as f32 / 8.0);
                        show(i as f32 * 178.0 + 6.0, j as f32 * 143.0, 143.0, 1.0, 58.0, 18.0, 0.35, |m| unit(m, &yaw(&at(0.0, 0.0, 0.0), 0.75), *ut, 0, &lk, time, 5));
                    }
                    app.ui.text(name, 8.0, j as f32 * 143.0 + 14.0, 14, WHITE);
                }
                get_screen_data().export_png(&format!("{shot}_moves{page}.png"));
                next_frame().await;
            }
            // the cat about its day, and the visitor
            clear_background(c(0x2a3038));
            for i in 0..8 {
                let x = i as f32 * 178.0 + 6.0;
                let t = i as f32 * 0.6;
                for (j, (rest, run, dance)) in [(0.0, 1.0, false), (2.0, 0.0, false), (20.0, 0.0, false), (0.0, 0.0, true)].into_iter().enumerate() {
                    show(x, j as f32 * 143.0, 143.0, 1.0, 34.0, 8.0, 0.35, |m| quirks::Cat::posed(rest, run, i as f32 * 2.5).draw(m, t, dance));
                }
                show(x, 572.0, 178.0, 1.0, 190.0, 70.0, 0.35, |m| quirks::saucer(m, 0.0, 0.0, t));
            }
            get_screen_data().export_png(&format!("{shot}_moves3.png"));
            next_frame().await;
            return;
        }
        if std::env::var("LL_FILM").is_ok() {
            // a crew walks across town: a frame every quarter second, seen from above
            app.photo = true;
            let g = app.g.as_mut().unwrap();
            g.explored.iter_mut().for_each(|e| *e = 1);
            let (sx, sy) = (HOMES[0].0 + 900.0, HOMES[0].1 - 700.0);
            let mut ids = vec![];
            for i in 0..12 {
                let k = [UT::Thug, UT::Biker, UT::Shooter, UT::Enforcer][i % 4];
                ids.push(g.add_u(k, 0, sx + (i % 4) as f32 * 28.0, sy + (i / 4) as f32 * 28.0));
            }
            for (i, id) in ids.iter().enumerate() {
                if let Some(u) = g.get_mut(*id) { u.order = Order::Move(sx + 1100.0 + (i % 4) as f32 * 30.0, sy - 620.0 + (i / 4) as f32 * 30.0); }
            }
            app.z = 1.5;
            let t0 = get_time();
            let (mut k, mut last) = (0, get_time());
            while k < 40 {
                let now = get_time();
                let dt = ((now - last) as f32).min(0.05);
                last = now;
                app.t += dt;
                let g = app.g.as_mut().unwrap();
                g.step(dt);
                let us: Vec<(f32, f32)> = ids.iter().filter_map(|i| g.get(*i)).map(|u| (u.x, u.y)).collect();
                if us.is_empty() { break; }
                (app.cx, app.cy) = (us.iter().map(|u| u.0).sum::<f32>() / us.len() as f32, us.iter().map(|u| u.1).sum::<f32>() / us.len() as f32);
                app.sel = ids.clone();
                clear_background(BLACK);
                app.draw_world();
                if now - t0 > k as f64 * 0.4 {
                    get_screen_data().export_png(&format!("{shot}_film{k:02}.png"));
                    k += 1;
                }
                next_frame().await;
            }
            return;
        }
        if std::env::var("LL_UI").is_ok() {
            // a picture of every screen the other tests do not open, and how long the interface takes to draw
            hud::shots(&mut app, &shot).await;
            return;
        }
        if std::env::var("LL_QUIRKS").is_ok() {
            quirks::pictures(&mut app, &shot).await;
            return;
        }
        if std::env::var("LL_RES").is_ok() {
            display::check(&mut app, &shot).await;
            return;
        }
        if let Ok(list) = std::env::var("LL_TOUR") {
            // look at chosen places: LL_TOUR="map" or "bx,by,zoom[,tilt[,name]];..." in blocks (halves allowed).
            // LL_TOD sets the time of day in seconds (0 noon, 180 midnight), LL_WX the weather (Rain, Storm, Fog, Snow...).
            // LL_HUD keeps the interface. Everything is shown as if explored.
            app.photo = std::env::var("LL_HUD").is_err();
            app.panel = None;
            let g = app.g.as_mut().unwrap();
            g.decision = None;
            g.explored.iter_mut().for_each(|e| *e = 1);
            g.vis.iter_mut().for_each(|e| *e = 1);
            if let Some(t) = std::env::var("LL_TOD").ok().and_then(|v| v.parse::<f32>().ok()) {
                g.t = 720.0 + t - 40.0;
            }
            if let Ok(w) = std::env::var("LL_WX") {
                use weather::WK::*;
                if let Some(k) = [Clear, Cloudy, Rain, Storm, Fog, Wind, Snow, Dust, Heat].into_iter().find(|k| format!("{k:?}") == w) {
                    (g.wx.now, g.wx.next, g.wx.left) = (k, k, 999.0);
                    for _ in 0..400 {
                        g.wx.step(0.1);
                    }
                }
            }
            if let Err(e) = areas::check(&g.lots.iter().map(|l| (l.1, l.2)).collect::<Vec<_>>()) {
                eprintln!("map check FAILED: {e}");
            }
            eprintln!("lots {}  city blocks {}  river blocks {}", g.lots.len(), (0..1024).filter(|i| areas::is_city(i % 32, i / 32)).count(), (0..1024).filter(|i| areas::river_block(i % 32, i / 32)).count());
            for (k, spot) in list.split(';').filter(|s| !s.is_empty()).enumerate() {
                if spot == "map" {
                    let n = 1000u16;
                    let mut img = Image::gen_image_color(n, n, BLACK);
                    for py in 0..n {
                        for px in 0..n {
                            let (x, y) = ((px as f32 + 0.5) * WW / n as f32, (py as f32 + 0.5) * WH / n as f32);
                            let mut col = land::map_color(x, y);
                            let (bx, by) = areas::block_at(x, y);
                            if areas::is_city(bx, by) {
                                col = Color::from_hex([0x9fb4d0, 0xd070d0, 0xd06050, 0xb09070, 0x80b080, 0x808890, 0x6090b0, 0x90b070, 0xd0c890, 0xa07060][areas::area_of(bx, by)]);
                                if areas::water(x, y) > 0.0 {
                                    col = Color::from_hex(0x2f6f96);
                                }
                            }
                            if areas::road_dist(x, y) < 18.0 {
                                col = Color::from_hex(0x202020);
                            }
                            img.set_pixel(px as u32, py as u32, col);
                        }
                    }
                    let mut dot = |x: f32, y: f32, s: i32, col: Color| {
                        for d in 0..s * s {
                            img.set_pixel(((x / WW * n as f32) as i32 - s / 2 + d % s) as u32, ((y / WH * n as f32) as i32 - s / 2 + d / s) as u32, col);
                        }
                    };
                    app.g.as_ref().unwrap().lots.iter().for_each(|l| dot(l.1, l.2, 8, YELLOW));
                    HOMES.iter().for_each(|h| dot(h.0, h.1, 12, RED));
                    TURFS.iter().for_each(|h| dot(h.1, h.2, 6, WHITE));
                    img.export_png(&format!("{shot}_map.png"));
                    continue;
                }
                let v: Vec<&str> = spot.split(',').collect();
                let f = |i: usize, d: f32| v.get(i).and_then(|s| s.parse::<f32>().ok()).unwrap_or(d);
                (app.cx, app.cy, app.z) = (f(0, 16.0) * ROAD, f(1, 16.0) * ROAD, f(2, 1.0));
                render::set_tilt(f(3, render::PITCH));
                app.scene.clear();
                for _ in 0..30 {
                    clear_background(BLACK);
                    app.draw_world();
                    if !app.photo {
                        app.draw_hud();
                    }
                    next_frame().await;
                }
                let t0 = get_time();
                clear_background(BLACK);
                app.draw_world();
                if !app.photo {
                    app.draw_hud();
                }
                let ms = (get_time() - t0) * 1000.0;
                let nm = v.get(4).map(|s| s.to_string()).unwrap_or(format!("{k}"));
                get_screen_data().export_png(&format!("{shot}_{nm}.png"));
                eprintln!("{nm}: {ms:.1} ms to build, {} quads", app.scene_parts);
                next_frame().await;
            }
            return;
        }
        if let Ok(mode) = std::env::var("LL_VIS") {
            // looks for flicker: draw the same spot twice, a hair apart, and see which pixels flip
            app.photo = true;
            {
                let g = app.g.as_mut().unwrap();
                g.explored.iter_mut().for_each(|e| *e = 1);
                g.vis.iter_mut().for_each(|e| *e = 1);
            }
            app.scene.clear();
            let mut spots: Vec<(String, f32, f32)> = vec![("home".into(), HOMES[0].0, HOMES[0].1)];
            let n: i32 = mode.parse().unwrap_or(12);
            for i in 0..n {
                spots.push((format!("b{i}"), (2 + (i * 7) % 28) as f32 * ROAD + 200.0, (3 + (i * 11) % 26) as f32 * ROAD + 200.0));
            }
            let mut total = 0;
            for (nm, x, y) in &spots {
                for (z, tilt) in [(0.5, 0.94), (1.0, 0.94), (1.0, 1.3), (2.2, 0.94), (2.2, 0.68)] {
                    (app.cx, app.cy, app.z) = (*x, *y, z);
                    render::set_tilt(tilt);
                    let mut shots = vec![];
                    for k in 0..5 {
                        if k >= 3 { app.cx = *x + (k - 3) as f32 * 0.12 / z; }
                        clear_background(BLACK);
                        app.draw_world();
                        if k >= 3 { shots.push(get_screen_data()); }
                    }
                    let (a, b) = (&shots[0], &shots[1]);
                    let (w, h) = (a.width as usize, a.height as usize);
                    let mut tiles = std::collections::HashMap::new();
                    for py in 0..h {
                        for px in 0..w {
                            let i = (py * w + px) * 4;
                            if (0..3).any(|c| a.bytes[i + c].abs_diff(b.bytes[i + c]) > 70) {
                                *tiles.entry((px / 40, (h - 1 - py) / 40)).or_insert(0u32) += 1;
                            }
                        }
                    }
                    let mut bad: Vec<_> = tiles.into_iter().filter(|t| t.1 > 25).collect();
                    bad.sort_by_key(|t| std::cmp::Reverse(t.1));
                    if !bad.is_empty() || (z == 1.0 && tilt < 1.0) || z == 2.2 {
                        a.export_png(&format!("{shot}_{nm}_{}_{}.png", (z * 10.0) as i32, (tilt * 100.0) as i32));
                    }
                    if !bad.is_empty() {
                        total += bad.len();
                        let v = app.view();
                        let at: Vec<String> = bad.iter().take(5).map(|((tx, ty), k)| { let p = v.s2w(*tx as f32 * 40.0 + 20.0, *ty as f32 * 40.0 + 20.0); format!("{k}px at screen {},{} world {:.0},{:.0}", tx * 40 + 20, ty * 40 + 20, p.0, p.1) }).collect();
                        println!("{nm} z{z} tilt{tilt}: {} flickering patches: {}", bad.len(), at.join("; "));
                    }
                }
            }
            println!("flicker check: {total} patches over {} views", spots.len() * 5);
            return;
        }
        if std::env::var("LL_BLOCKS").is_ok() {
            // find one of each kind of block and look at it, by night in the rain and at a low tilt
            let g = app.g.as_mut().unwrap();
            g.explored.iter_mut().for_each(|e| *e = 1);
            app.panel = None;
            app.photo = true;
            let mut seen = std::collections::HashSet::new();
            for by in 1..31 {
                for bx in 1..31 {
                    let (cx, cy) = (bx as f32 * ROAD + 200.0, by as f32 * ROAD + 200.0);
                    if near_home(cx, cy) || TURFS.iter().any(|t| (t.1 - cx).abs() < 150.0 && (t.2 - cy).abs() < 150.0) {
                        continue;
                    }
                    
                    let nm = match town::kind(bx, by) { Some(town::BK::Church) => "church", Some(town::BK::Fair) => "fair", Some(town::BK::Market) => "market", Some(town::BK::Motel) => "motel", _ => continue };
                    if !seen.insert(nm) {
                        continue;
                    }
                    eprintln!("block {nm} at {bx},{by}");
                    app.g.as_mut().unwrap().vis.iter_mut().for_each(|e| *e = 1);
                    app.scene.clear();
                    (app.cx, app.cy, app.z) = (cx, cy + 20.0, 1.75);
                    for (k, tl) in [(0, render::PITCH), (1, 0.7)] {
                        render::set_tilt(tl);
                        clear_background(BLACK);
                        app.draw_world();
                        get_screen_data().export_png(&format!("{}_blk_{}{}.png", shot, nm, k));
                    }
                    render::set_tilt(render::PITCH);
                    next_frame().await;
                }
            }
            // storm, blimp and police helicopter
            let hq = HOMES[0];
            app.g.as_mut().unwrap().heat = 90.0;
            let keep = (app.t, app.g.as_ref().unwrap().t);
            (app.cx, app.cy, app.z) = (hq.0, hq.1 - 60.0, 1.0);
            app.g.as_mut().unwrap().t = 160.0 + 230.0 * 1.2;
            {
                let wx = &mut app.g.as_mut().unwrap().wx;
                (wx.now, wx.next, wx.left) = (weather::WK::Storm, weather::WK::Storm, 999.0);
                for _ in 0..200 {
                    wx.step(0.1);
                }
            }
            for (k, s) in [(0, 0.0), (1, 2.5)] {
                app.t = keep.0 + s;
                clear_background(BLACK);
                app.draw_world();
                get_screen_data().export_png(&format!("{}_sky{}.png", shot, k));
            }
            // find the moment of the next lightning flash
            let rain = app.g.as_ref().unwrap().wx.storm;
            let mut s = app.t;
            while more::lightning(s, rain) < 0.4 && s < app.t + 60.0 { s += 0.05; }
            app.t = s;
            clear_background(BLACK);
            app.draw_world();
            get_screen_data().export_png(&format!("{}_storm.png", shot));
            eprintln!("rain {rain:.2} flash {:.2}", more::lightning(s, rain));
            // follow the blimp
            app.t = keep.0;
            let bx = (app.t * 22.0 + 1500.0).rem_euclid(WW + 2400.0) - 1200.0;
            (app.cx, app.cy, app.z) = (bx.clamp(800.0, WW - 800.0), WH * 0.5 + (app.t * 0.011).sin() * WH * 0.36, 0.9);
            app.scene.clear();
            clear_background(BLACK);
            app.draw_world();
            get_screen_data().export_png(&format!("{}_blimp.png", shot));
            app.g.as_mut().unwrap().t = keep.1;
            app.photo = false;
        }
        if std::env::var("LL_PICK").is_ok() {
            // clicking the roof or the base of a building, or the body of a crew member, must hit it
            app.g.as_mut().unwrap().vis.iter_mut().for_each(|e| *e = 1);
            let (mut n, mut ok, mut front) = (0, 0, 0);
            for tl in [0.7, render::PITCH, 1.3] {
                render::set_tilt(tl);
                let g = app.g.as_ref().unwrap();
                for e in &g.ents {
                    (app.cx, app.cy) = (e.x + 60.0, e.y - 40.0);
                    let v = app.view();
                    let tops = match e.bt() { Some(b) if e.done => vec![2.0, builds::height(b)], Some(_) => vec![2.0], None => vec![14.0] };
                    for h in tops {
                        let (sx, sy) = v.w2sh(e.x, e.y, h);
                        n += 1;
                        match App::pick(g, &v, sx, sy) {
                            Some(id) if id == e.id => ok += 1,
                            // something else standing in front of it is fine
                            Some(_) => front += 1,
                            None => eprintln!("missed {:?} at tilt {tl}", e.bt()),
                        }
                    }
                }
            }
            render::set_tilt(render::PITCH);
            eprintln!("pick: {n} clicks, {ok} hit, {front} hit something in front");
        }
        if std::env::var("LL_PERF").is_ok() {
            // how long a frame takes to build and draw at each zoom, over the busiest rival and downtown
            for (nm, x, y) in [("home", app.cx, app.cy), ("rival", HOMES[3].0, HOMES[3].1), ("downtown", 6400.0, 6000.0)] {
                for z in [0.35, 0.5, 0.65, 0.73, 1.0, 1.6, 3.0] {
                    (app.cx, app.cy, app.z) = (x, y, z);
                    let mut ms = 0.0;
                    for k in 0..24 {
                        let t0 = get_time();
                        clear_background(BLACK);
                        app.draw_world();
                        if k >= 4 {
                            ms += (get_time() - t0) * 1000.0 / 20.0;
                        }
                        next_frame().await;
                    }
                    eprintln!("perf {nm} z={z}: {ms:.1} ms, {} faces", app.scene_parts);
                }
                clear_background(BLACK);
                app.z = 0.5;
                app.draw_world();
                get_screen_data().export_png(&format!("{}_perf_{}.png", shot, nm));
                next_frame().await;
            }
        }
        eprintln!("self-test ok");
        return;
    }

    // LL_BENCH: with a saved game (LL_SAVE), what the game's rules, the city and the readouts each cost on every level
    if std::env::var("LL_BENCH").is_ok() {
        (app.music_on, app.title) = (false, false);
        for (k, name) in low::LEVELS {
            if let Err(e) = app.load_game(save::Slot::Own) {
                eprintln!("bench: {e}");
                return;
            }
            app.set_graphics(k);
            if let (true, Some(g)) = (k as usize == 0, app.g.as_ref()) {
                eprintln!("t {:.0} rep {} hq {} might {:.2} you {:.0} them {:?}", g.t, g.rep, g.hq_lvl(0), g.might(1), g.fpow(0), (1..NG).map(|f| g.fpow(f) as i32).collect::<Vec<_>>());
            }
            for (place, (x, y), z) in [("home", HOMES[0], 1.0), ("home far", HOMES[0], 0.4), ("home near", HOMES[0], 2.0), ("downtown", (6400.0, 6000.0), 0.7)] {
                (app.cx, app.cy, app.z) = (x, y, z);
                let (mut a, mut b, mut c, mut worst) = (0.0, 0.0, 0.0, 0.0f64);
                for i in 0..90 {
                    let t0 = get_time();
                    app.t += 1.0 / 60.0;
                    app.g.as_mut().unwrap().step(1.0 / 60.0);
                    let t1 = get_time();
                    clear_background(BLACK);
                    app.draw_world();
                    let t2 = get_time();
                    app.draw_hud();
                    if i >= 30 {
                        a += t1 - t0;
                        b += t2 - t1;
                        worst = worst.max(t2 - t0);
                        c += get_time() - t2;
                    }
                    if i == 89 && std::env::var("LL_SHOT").is_ok() {
                        get_screen_data().export_png(&format!("{}_{}_{}.png", std::env::var("LL_SHOT").unwrap(), name, place).replace(' ', "_"));
                    }
                    next_frame().await;
                }
                let k = 1000.0 / 60.0;
                eprintln!("bench {name:10} {place:10} rules {:.2} city {:.2} readouts {:.2}, slowest {:.1} ms, {} faces", a * k, b * k, c * k, worst * 1000.0, app.scene_parts);
            }
        }
        return;
    }

    if let Some(n) = std::env::var("LL_THUMB").ok().and_then(|n| n.parse().ok()) {
        (app.music_on, app.title) = (false, false);
        app.start_game(Diff::Easy);
        phone::thumb(&mut app, n).await;
        return;
    }

    // LL_IDLE: a while in the menu, then the game over screen's way back to the saved game (LL_SAVE)
    if std::env::var("LL_IDLE").is_ok() {
        (app.music_on, app.title) = (false, false);
        for _ in 0..60 {
            app.frame();
            next_frame().await;
        }
        app.start_game(Diff::Easy);
        app.g.as_mut().unwrap().over = 2;
        app.state = State::End;
        app.frame();
        next_frame().await;
        app.ui.mouse = vec2(screen_width() / 2.0 + 259.0, screen_height() / 2.0 + 167.0);
        app.ui.pressed = true;
        app.draw_end();
        let back = app.state == State::Play && app.g.as_ref().is_some_and(|g| g.over == 0 && g.t > 60.0);
        for _ in 0..30 {
            app.frame();
            next_frame().await;
        }
        eprintln!("idle check: {}", if back { "ok" } else { "FAILED: the button did not load the save" });
        return;
    }

    // Discord (presence.rs). With it on, closing the window comes through here, to take the game off the profile first.
    #[cfg(windows)]
    let mut discord = presence::start();
    #[cfg(windows)]
    if discord.is_some() {
        prevent_quit();
    }
    loop {
        app.frame();
        #[cfg(not(target_arch = "wasm32"))]
        if is_key_pressed(KeyCode::F12) {
            let said = match snap() {
                Some(name) => format!("Picture saved: pictures/{name}"),
                None => "The picture could not be saved here.".to_string(),
            };
            if let Some(g) = &mut app.g {
                g.toast(&said, false);
            }
        }
        #[cfg(windows)]
        if let Some(d) = &mut discord {
            d.tick(&app);
            if is_quit_requested() {
                break;
            }
        }
        next_frame().await;
    }
    #[cfg(windows)]
    if let Some(d) = discord {
        d.finish();
    }
}
