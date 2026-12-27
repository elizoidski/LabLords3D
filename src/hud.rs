//! What frames the game: the top bar, build panel, minimap and full map, area titles, messages, the pause card,
//! the keyboard page, the menu and the end screen. The shapes and widgets come from theme.rs.
use super::*;
use crate::neon;
use crate::theme::*;
use crate::theme::{BLUE, CYAN, DIM, GOLD, MUTED, PINK};
use std::sync::mpsc::{channel, Receiver};

/// How long the loading screen stays when a game starts, in seconds.
pub const CURTAIN: f32 = 1.5;
/// Shown on the title screen and the menu.
pub const VERSION: &str = "v3.2 - Pocket City";
/// Pixels along one side of the painted map.
const MAP_PX: usize = 640;

/// Interface state that belongs to no single panel.
pub struct Hud {
    /// the full-screen map is open; its zoom and the spot in the middle
    pub map: bool,
    pub map_z: f32,
    pub map_at: (f32, f32),
    /// the painted land, the city it was made for, and the thread painting a new one
    tex: Option<Texture2D>,
    tex_for: usize,
    job: Option<Receiver<Vec<u8>>>,
    /// who holds each block as far as you know (-1 nobody), worked out once a second
    pub holds: Vec<i8>,
    holds_t: f64,
    /// area titles: the area the camera is in, for how long, when each was last announced, and the one on screen
    area: usize,
    area_t: f32,
    seen: Vec<f32>,
    pub banner: Option<(usize, f32)>,
    /// black over everything, 1 to 0, after a change of scene
    pub fade: f32,
    /// seconds the neon city still hides a game that is starting
    pub curtain: f32,
    pub diff: usize,
    pub fs: bool,
    /// music and effects volume
    pub vol: [f32; 2],
    pub quit: bool,
    /// game time of the last save by hand, and what the save slots hold, newest first (None: look again)
    pub saved: Option<f32>,
    pub slots: Option<Vec<save::Kept>>,
    /// game time of the last autosave, and the one being written
    pub auto_t: f32,
    pub auto_job: Option<save::Writing>,
    /// the display settings while they are open, and what the window was last told (display.rs)
    pub display: Option<display::Page>,
    pub told: display::Told,
}
impl Hud {
    pub fn new() -> Hud {
        Hud { map: false, map_z: 1.0, map_at: (WW / 2.0, WH / 2.0), tex: None, tex_for: usize::MAX, job: None, holds: vec![], holds_t: -9.0, area: usize::MAX, area_t: 0.0, seen: vec![-999.0; areas::AREAS.len()], banner: None, fade: 1.0, curtain: 0.0, diff: 1, fs: false, vol: [1.0, 1.0], quit: false, saved: None, slots: None, auto_t: 0.0, auto_job: None, display: None, told: Default::default() }
    }
    /// A new game: forget what was announced.
    pub fn fresh(&mut self) {
        self.map = false;
        self.map_z = 1.0;
        self.holds_t = -9.0;
        self.area = usize::MAX;
        self.seen.iter_mut().for_each(|s| *s = -999.0);
        self.banner = None;
        self.fade = 1.0;
    }
}

/// Map tints of the ten city districts, in `AREAS` order.
pub const DISTRICT: [u32; areas::CITY_N] = [0x6f86a6, 0xa85ca6, 0xb8584a, 0x9a7c5c, 0x6f9a72, 0x7a7f86, 0x54839c, 0x86a068, 0xb3a877, 0x99664f];

/// Paint the land from above: ground colours with light from the north-west, water, streets and districts.
fn paint_land(n: usize) -> Vec<u8> {
    let step = WW / n as f32;
    let mut out = vec![255u8; n * n * 4];
    for py in 0..n {
        for px in 0..n {
            let (x, y) = ((px as f32 + 0.5) * step, (py as f32 + 0.5) * step);
            let (bx, by) = areas::block_at(x, y);
            let (rd, wet) = (areas::road_dist(x, y), areas::water(x, y));
            let city = areas::is_city(bx, by);
            let mut col;
            if city && wet <= 0.0 {
                // plots of different shades inside each block, so it reads as streets and roofs
                let base = lighten(c(DISTRICT[areas::area_of(bx, by)]), 0.14);
                let (qx, qy) = ((x / 100.0).floor() as i32, (y / 100.0).floor() as i32);
                let (ex, ey) = ((x / 100.0).fract() - 0.5, (y / 100.0).fract() - 0.5);
                col = darken(base, 0.24 * hsh(qx, qy, 5));
                if ex.abs().max(ey.abs()) > 0.4 {
                    col = darken(base, 0.34);
                }
                if matches!(areas::superblock(bx, by), Some((0, _))) || areas::river_block(bx, by) {
                    col = mix(c(0x4f8a4a), land::map_color(x, y), 0.15);
                }
            } else {
                col = if wet > 0.0 { mix(c(0x3f86ad), c(0x1d5578), (wet / 60.0).clamp(0.0, 1.0)) } else { land::map_color(x, y) };
                if wet <= 0.0 {
                    let slope = areas::hill(x + 22.0, y + 22.0) - areas::hill(x - 22.0, y - 22.0);
                    let k = (slope / 34.0).clamp(-0.45, 0.45);
                    col = if k < 0.0 { lighten(col, -k * 0.6) } else { darken(col, k) };
                    col = darken(col, 0.1 * hsh(px as i32, py as i32, 9));
                }
            }
            if wet > -14.0 && wet <= 0.0 {
                col = darken(col, 0.25);
            }
            if rd < if city { 34.0 } else { 20.0 } {
                let rail = ((y - RAIL_Y).abs() < 24.0) && !city;
                col = if city { c(0x3a424c) } else if rail { c(0x4a4038) } else { mix(col, c(0xd8c9a4), 0.55) };
            }
            let o = (py * n + px) * 4;
            for (i, v) in [col.r, col.g, col.b].into_iter().enumerate() {
                out[o + i] = (v.clamp(0.0, 1.0) * 255.0) as u8;
            }
        }
    }
    out
}

struct Cell {
    ic: Option<Ic>,
    col: Color,
    big: String,
    bcol: Color,
    sub: String,
    bar: Option<f32>,
    tip: String,
    /// what a click opens: an Empire tab, 100 the map, 101 land mode
    go: Option<usize>,
    /// the lowest goes first when there is no room
    keep: u8,
}

/// Hours and minutes of the game day, and which day it is. A day lasts six minutes.
pub(crate) fn day_time(t: f32) -> (f32, i32) {
    let d = (t + 40.0) / 360.0 + 0.5;
    (d.fract() * 24.0, d.floor() as i32 + 1)
}
/// A little dial: the sun or the moon crossing the sky.
fn dial(cx: f32, cy: f32, r: f32, hour: f32) {
    let day = 1.0 - (darkness((hour - 12.0) * 15.0) / 0.6).clamp(0.0, 1.0);
    draw_circle(cx, cy, r + 1.0, Color::new(0.82, 0.92, 1.0, 0.2));
    draw_circle(cx, cy, r, mix(c(0x101a3a), c(0x4aa3e0), day));
    let a = std::f32::consts::PI * (1.0 + ((hour - 6.0).rem_euclid(12.0)) / 12.0);
    let (x, y) = (cx + a.cos() * r * 0.62, cy + 2.0 + a.sin() * r * 0.62);
    draw_circle(x, y, 3.4, if (6.0..18.0).contains(&hour) { c(0xffdf70) } else { c(0xe4eaff) });
    let (g, n) = (mix(c(0x16301f), c(0x3f8a4a), day), 8);
    for i in 0..n {
        let f = |k: usize| { let a = 0.35 + (std::f32::consts::PI - 0.7) * k as f32 / n as f32; vec2(cx + a.cos() * r, cy + a.sin() * r) };
        draw_triangle(vec2(cx, cy + r * 0.34), f(i), f(i + 1), g);
    }
}

impl App {
    pub fn mini_rect(&self) -> Rect {
        // out of the way while the Empire panel would cover it
        let y = screen_height() - mini_w() - 12.0;
        let hidden = self.panel.is_some() && self.empire_rect().overlaps(&Rect::new(6.0, y - 30.0, mini_w() + 12.0, mini_w() + 36.0));
        Rect::new(if hidden { -9999.0 } else { 12.0 }, y, mini_w(), mini_w())
    }
    /// The minimap with its caption: takes the mouse.
    pub fn mini_frame(&self) -> Rect {
        let r = self.mini_rect();
        Rect::new(r.x - 6.0, r.y - 30.0, r.w + 12.0, r.h + 36.0)
    }
    pub fn pause_rect(&self) -> Rect {
        let (w, h) = (360.0, 470.0f32.min(screen_height() - top_h() - 30.0));
        Rect::new((screen_width() - self.side_w() - w) / 2.0, top_h() + (screen_height() - top_h() - h) / 2.0, w, h)
    }

    /// Keep the painted map, the block holders and the area titles up to date.
    fn hud_tick(&mut self, dt: f32) {
        self.map_paint();
        let g = self.g.as_ref().unwrap();
        if get_time() - self.hud.holds_t > 1.0 || self.hud.holds.len() != LN * LN {
            self.hud.holds_t = get_time();
            let mut h: Vec<i8> = (0..LN * LN).map(|i| g.land_owner(i % LN, i / LN)).collect();
            for e in g.ents.iter().filter(|e| e.f != 0 && e.f < NG && e.is_b() && !matches!(e.bt(), Some(BT::Front(_)))) {
                if let Some((bx, by)) = bidx(e.x, e.y) {
                    if h[by * LN + bx] < 0 && g.is_exp(e.x, e.y) {
                        h[by * LN + bx] = e.f as i8;
                    }
                }
                if e.is(BT::Hq) && g.is_exp(e.x, e.y) {
                    let r = BT::Hq.d().ter + 120.0 * (e.lvl.min(5) as f32 - 1.0);
                    for i in 0..LN * LN {
                        let (x, y) = (((i % LN) as f32 + 0.5) * ROAD, ((i / LN) as f32 + 0.5) * ROAD);
                        if h[i] < 0 && (x - e.x).hypot(y - e.y) < r {
                            h[i] = e.f as i8;
                        }
                    }
                }
            }
            self.hud.holds = h;
        }
        // a title when the camera settles in an area it has not been to for a while
        if self.ui.kit.still || self.state != State::Play {
            return;
        }
        let (bx, by) = areas::block_at(self.cx, self.cy);
        let a = areas::area_of(bx, by);
        if a != self.hud.area {
            self.hud.area = a;
            self.hud.area_t = 0.0;
        }
        self.hud.area_t += dt;
        let busy = self.panel.is_some() || self.cine.is_some() || self.hud.map || self.paused || g.decision.is_some() || g.raid_on_me().is_some();
        if !busy && self.hud.banner.is_none() && self.hud.area_t > 0.8 && self.t - self.hud.seen[a] > 300.0 {
            self.hud.seen[a] = self.t;
            self.hud.banner = Some((a, 0.0));
        }
        if let Some(b) = &mut self.hud.banner {
            b.1 += dt;
            if b.1 > 4.6 || busy {
                self.hud.banner = None;
            }
        }
    }
    /// Have the land painted for this city on another thread, once.
    fn map_paint(&mut self) {
        let h = &mut self.hud;
        if h.tex_for != biome() {
            h.tex_for = biome();
            let (tx, rx) = channel();
            h.job = Some(rx);
            let paint = move || {
                let _ = tx.send(paint_land(MAP_PX));
            };
            // (a browser page has only the one thread)
            if WEB {
                paint();
            } else {
                std::thread::spawn(paint);
            }
        }
        let got = h.job.as_ref().and_then(|j| if self.ui.kit.still { j.recv().ok() } else { j.try_recv().ok() });
        if let Some(b) = got {
            let t = Texture2D::from_rgba8(MAP_PX as u16, MAP_PX as u16, &b);
            t.set_filter(FilterMode::Linear);
            h.tex = Some(t);
            h.job = None;
        }
    }

    pub(crate) fn draw_hud(&mut self) {
        theme::neon(false);
        let dt = get_frame_time().min(0.05);
        self.hud_tick(dt);
        // a cinematic has the screen to itself
        if self.cine.is_some() {
            return;
        }
        if touch::on() {
            return self.draw_phone(dt);
        }
        self.draw_status();
        self.draw_news();
        self.draw_topbar();
        // v9: goal, act, street job and control tips, top left
        if self.panel.is_none() {
            self.draw_topleft();
        }
        self.draw_side();
        self.draw_minimap();
        self.draw_banner();
        self.draw_empire();
        self.draw_toasts(dt);
        if self.paused {
            self.draw_pause();
        }
        if self.hud.map {
            self.draw_bigmap();
        }
        if self.help {
            self.draw_help();
        }
        self.ui.draw_tip();
    }

    // ---------- top bar ----------
    fn draw_topbar(&mut self) {
        let sw = screen_width();
        vfade(0.0, top_h(), sw, 10.0, Color::new(0.0, 0.0, 0.0, 0.4), Color::new(0.0, 0.0, 0.0, 0.0));
        vfade(0.0, 0.0, sw, top_h(), rgba(PANEL_HI, 0.98), rgba(PANEL_LO, 0.98));
        draw_rectangle(0.0, top_h() - 1.0, sw, 1.0, Color::new(0.82, 0.92, 1.0, 0.13));
        // buttons on the right first, so the readouts know how much room is left
        let bcd = self.g.as_ref().unwrap().ai[0].bomb_cd;
        let bomb = if bcd > 0.0 { format!("Laced bomb (E)\nReady in {}s", bcd.ceil()) } else { "Laced bomb (E)\nThrow it near your Compound or a launcher".to_string() };
        let land = self.mode == Mode::Land;
        let list: [(Ic, bool, Color, &str); 10] = [
            (Ic::Pause, self.paused, GOLD, "Pause and settings (P)"),
            (Ic::Voice, self.voice.on, ACID, if self.voice.on { "Voices are on (N)" } else { "Voices are off (N)" }),
            (Ic::Note, self.music_on, ACID, if self.music_on { "Music is on (M)" } else { "Music is off (M)" }),
            (Ic::Home, false, ACID, "Go home (H)"),
            (Ic::Crown, false, ACID, "Find your boss (Space)"),
            (Ic::Crew, false, ACID, "Select all crew (C)"),
            (Ic::Bomb, self.mode == Mode::Bomb, BAD, &bomb),
            (Ic::Land, land, ACID, "Buy land (L)\nSee every block for sale and its price"),
            (Ic::Map, self.hud.map, ACID, "Map (O)"),
            (Ic::Trash, self.mode == Mode::Delete, BAD, "Delete buildings (Del)\nMark many at once and sell them together"),
        ];
        let mut bx = sw - 12.0;
        let mut clicked = None;
        for (i, (ic, on, col, tip)) in list.into_iter().enumerate() {
            bx -= 34.0;
            let r = Rect::new(bx, 11.0, 34.0, 34.0);
            // sound buttons show a stroke through them when off instead of lighting up when on
            let snd = i == 1 || i == 2;
            if self.ui.icon_button(r, ic, on && !snd, col, tip) {
                clicked = Some(i);
            }
            if snd && !on {
                draw_line(r.x + 8.0, r.y + 26.0, r.x + 26.0, r.y + 8.0, 2.0, BAD);
            }
            if i == 6 && bcd > 0.0 {
                fill(r, RAD_S, Color::new(0.03, 0.05, 0.07, 0.8), Color::new(0.03, 0.05, 0.07, 0.8));
                self.ui.text_c(&format!("{}", bcd.ceil()), r.x + 17.0, r.y + 22.0, 14, INK);
            }
            bx -= if matches!(i, 2 | 5) { 14.0 } else { 5.0 };
        }
        bx -= 97.0;
        let r = Rect::new(bx, 11.0, 96.0, 34.0);
        if self.ui.button(r, "", true, ACID) {
            clicked = Some(10);
        }
        icon(Ic::Tower, r.x + 18.0, r.y + 17.0, 18.0, ACID);
        self.ui.text("Empire", r.x + 33.0, r.y + 22.5, 16, INK);
        self.ui.tip(r, "Empire (G)\nDeals, clients, rivals, research and more");
        match clicked {
            Some(0) => self.paused = !self.paused,
            Some(1) => self.toggle_voices(),
            Some(2) => self.music_on = !self.music_on,
            Some(3) => self.go_home(),
            Some(4) => self.select_hero(),
            Some(5) => self.select_crew(),
            Some(6) => self.start_bomb(),
            Some(7) => self.mode = if land { Mode::None } else { Mode::Land },
            Some(8) => self.open_map(),
            Some(9) => self.toggle_delete(),
            Some(10) => {
                self.panel = if self.panel.is_some() { None } else { Some(0) };
                self.emp_scroll = 0;
            }
            _ => {}
        }
        if clicked.is_some() {
            self.play(Sfx::Click);
        }
        self.readouts(14.0, bx);
    }
    /// Cash, heat, rep and the rest along the top bar, from `x0` to `bx`: as many as fit.
    pub fn readouts(&mut self, x0: f32, bx: f32) {
        let land = self.mode == Mode::Land;
        // (a phone's bar is lower, and may start under a notch)
        let top = touch::safe()[1];
        let th = top_h() - top;
        let phone = touch::on();
        let (big_y, sub_y, bar_y) = if phone { (top + 20.0, top + 35.0, top + 27.0) } else { (27.0, 43.0, 35.0) };
        let cells = {
            let g = self.g.as_ref().unwrap();
            let (inc, turf) = (g.income(0), g.turf.iter().filter(|t| t.o == 0).count());
            let hc = if g.heat > 60.0 { BAD } else if g.heat > 30.0 { GOLD } else { BLUE };
            let (hour, day) = day_time(g.t);
            let (wi, wc) = wx_icon(g.wx.now, !(6.0..18.0).contains(&hour));
            let area = areas::area_at(self.cx, self.cy);
            let xp = if g.rep >= REP_MAX { 1.0 } else { (g.xp - rep_need(g.rep)) / (rep_need(g.rep + 1) - rep_need(g.rep)) };
            let cash = if g.cash[0] >= 1e8 { ui7::fmt_k(g.cash[0]) } else { fmt_cash(g.cash[0]) };
            let plain = |ic: Ic, col: Color, big: String, sub: String, tip: String, keep: u8| Cell { ic: Some(ic), col, big, bcol: INK, sub, bar: None, tip, go: None, keep };
            let mut v = vec![
                Cell { bcol: ACID, ..plain(Ic::Cash, ACID, cash, format!("+{:.0}/s", inc + g.wash_rate), "Clean cash\nWhat you can spend. Labs and washed money add to it.".into(), 99) },
                Cell { bcol: GOLD, go: Some(3), ..plain(Ic::Bag, GOLD, ui7::fmt_k(g.dirty), format!("wash {:.0}/s", g.wash_rate), "Dirty cash\nDeal money. Fronts wash it into cash you can spend. Click for your fronts.".into(), 90) },
                Cell { bar: Some(g.heat / 100.0), go: Some(5), ..plain(Ic::Flame, hc, format!("{}%", g.heat as i32), String::new(), "Heat\nOver 30% the police start raiding you. Click to bribe them.".into(), 80) },
                Cell { bar: Some(xp), go: Some(8), ..plain(Ic::Star, c(0xffd84a), format!("Rep {}", g.rep), String::new(), format!("{}\n{}", REP_TITLES[(g.rep as usize).clamp(1, 40) - 1], if g.rep >= REP_MAX { "Top of the ladder.".to_string() } else { format!("{} XP to go to rep {}", (rep_need(g.rep + 1) - g.xp).ceil() as i32, g.rep + 1) }), 70) },
                plain(Ic::Crew, c(0xb9c8d6), format!("{}/{}", g.pop_of(0), g.cap_of(0)), "crew".into(), "Crew\nHow many you have, and how many you have beds for.".into(), 60),
                Cell { go: Some(100), ..plain(Ic::Flag, c(0xb9c8d6), format!("{}/{}", turf, TURFS.len()), "turf".into(), "Turf\nStand in a $ circle to take it. Turf pays you and earns rep.".into(), 50) },
                Cell { go: Some(101), ..plain(Ic::Land, c(0xb9c8d6), format!("{}", g.land_count()), "blocks".into(), "Land (L)\nBlocks you own. Click to buy more.".into(), 40) },
                plain(Ic::Sun, INK, format!("{:02}:{:02}", hour as i32, (hour.fract() * 60.0) as i32), format!("day {day}"), format!("Day {day}\nYou have been playing for {}.", clock(g.t)), 56),
                plain(wi, wc, g.wx.now.name().into(), format!("{} in {}", g.wx.next.name().to_lowercase(), clock(g.wx.left.max(0.0))), format!("{}\nNext: {} in {}", g.wx.now.name(), g.wx.next.name(), clock(g.wx.left.max(0.0))), 45),
                Cell { go: Some(100), ..plain(Ic::Pin, ACID, area.name.into(), if area.city() { "the city" } else { "the country" }.into(), format!("{}\n{}", area.name, area.desc), 30) },
            ];
            v[7].ic = None;
            v
        };
        let hour = day_time(self.g.as_ref().unwrap().t).0;
        let big = |i: usize| if i == 0 { 19 } else { 16 };
        let mut ws: Vec<f32> = cells.iter().enumerate().map(|(i, k)| 27.0 + if i == 0 { self.ui.measure_title(&k.big, 19) } else { self.ui.measure(&k.big, big(i)) }.max(self.ui.measure(&k.sub, 12)).max(if k.bar.is_some() { 54.0 } else { 0.0 })).collect();
        let mut gap = if phone { 17.0 } else { 19.0 };
        loop {
            let on = ws.iter().filter(|w| **w > 0.0).count() as f32;
            if x0 + ws.iter().sum::<f32>() + on * gap < bx {
                break;
            }
            // sit closer together before anything is left out
            if gap > 13.0 {
                gap -= 1.0;
                continue;
            }
            let Some((i, _)) = cells.iter().enumerate().filter(|(i, _)| ws[*i] > 0.0).min_by_key(|(_, k)| k.keep) else { break };
            ws[i] = 0.0;
        }
        let mut x = x0;
        let mut go = None;
        for (i, k) in cells.iter().enumerate().filter(|(i, _)| ws[*i] > 0.0) {
            let w = ws[i];
            let r = Rect::new(x - 7.0, top + if phone { 1.0 } else { 5.0 }, w + 14.0, th - if phone { 2.0 } else { 11.0 });
            let (hov, hit) = if k.go.is_some() { self.ui.click(r) } else { (self.ui.hover(r), false) };
            if hov && k.go.is_some() {
                fill(r, RAD_S, rgba(WHITE, 0.06), rgba(WHITE, 0.03));
            }
            if hit {
                go = k.go;
            }
            self.ui.tip(r, &k.tip);
            let cy = top + th / 2.0 - 0.5;
            match k.ic {
                Some(ic) => icon(ic, x + 10.0, cy, 19.0, k.col),
                None => dial(x + 10.0, cy, 11.0, hour),
            }
            let tx = x + 27.0;
            if i == 0 { self.ui.title(&k.big, tx, big_y, 19, k.bcol) } else { self.ui.text(&k.big, tx, big_y, 16, k.bcol) };
            match k.bar {
                Some(p) => meter(Rect::new(tx, bar_y, w - 27.0, 6.0), p, k.col),
                None => {
                    self.ui.text(&k.sub, tx, sub_y, 12, MUTED);
                }
            }
            x += w + gap;
            if matches!(i, 1 | 3 | 6) {
                draw_rectangle((x - gap / 2.0).round(), top + th * 0.27, 1.0, th * 0.46, Color::new(0.82, 0.92, 1.0, 0.12));
            }
        }
        match go {
            Some(100) => self.open_map(),
            Some(101) => self.mode = if land { Mode::None } else { Mode::Land },
            Some(t) => {
                self.panel = if self.panel == Some(t) { None } else { Some(t) };
                self.emp_scroll = 0;
            }
            None => {}
        }
        if go.is_some() {
            self.play(Sfx::Click);
        }
    }

    /// Raids, police, ops and calm: pills along the top of the map, the most urgent first.
    pub fn draw_status(&mut self) {
        let px = screen_width() - self.side_w();
        let mut msgs: Vec<(Ic, String, Color)> = vec![];
        // on a phone a tap on a message goes to where it happens
        let mut places: Vec<Option<(f32, f32)>> = vec![];
        {
            let g = self.g.as_ref().unwrap();
            let home = g.ents.iter().find(|e| e.f == 0 && e.is(BT::Hq)).map(|e| (e.x, e.y));
            // the attacker closest to home that can be seen
            let seen = |f: usize| {
                let h = home?;
                g.ents.iter().filter(|e| e.f == f && !e.is_b() && g.can_see(e) && (f != POL || e.role == Role::Raid)).map(|e| (e.x, e.y)).min_by(|a, b| (a.0 - h.0).hypot(a.1 - h.1).total_cmp(&(b.0 - h.0).hypot(b.1 - h.1))).or(home)
            };
            if let Some((f, _, _, n, _)) = g.raid_warn {
                if g.raid_on_me() == Some(f) {
                    let ph = if g.ai[f].phase == 1 { "gathering" } else { "ATTACKING" };
                    let two = if g.ai[f].group2.is_empty() { "" } else { ", two groups" };
                    msgs.push((Ic::Warn, format!("RAID: {} - {} crew {}{}. Man the defenses!", fname(f), n, ph, two), BAD));
                    places.push(seen(f));
                }
            }
            let cops = g.police_raiding();
            if g.convoy.as_ref().is_some_and(|c| c.phase < 2) {
                msgs.push((Ic::Shield, "The police captain is pulling up. He wants money.".into(), BLUE));
                places.push(g.convoy.as_ref().map(|c| c.stop));
            } else if cops > 0 && g.mood >= 1 {
                msgs.push((Ic::Shield, format!("Police raid: {} officers. Fight or bribe (Empire > Police)", cops), BLUE));
                places.push(seen(POL));
            } else if let Some(j) = &g.joint {
                msgs.push((Ic::Swords, if j.go { format!("Joint attack on {} in progress", fname(j.foe)) } else { format!("Joint attack with {} in {}s. J sends crew to the marker", fname(j.ally), j.t.ceil() as i32) }, ACID));
                places.push(Some(if j.go { j.target } else { j.stage }));
            } else if let Some(f) = g.raid_on_me().filter(|_| msgs.is_empty()) {
                msgs.push((Ic::Warn, format!("Raid incoming: {}", fname(f)), BAD));
                places.push(seen(f));
            } else if g.calm_left() > 0.0 && msgs.is_empty() {
                msgs.push((Ic::Check, format!("Calm for {}", clock(g.calm_left())), c(0x7fd8ff)));
                places.push(None);
            }
            for op in &g.ops {
                let st = match op.stage { 0 => "sneaking in", 1 => if op.caught { "SPOTTED" } else { "inside" }, _ => "coming home" };
                msgs.push((Ic::Eye, format!("{} at {}: {}", game::Game::OP_NAMES[op.kind as usize], fname(op.foe), st), GOLD));
                places.push(op.units.iter().find_map(|u| g.get(*u)).map(|e| (e.x, e.y)));
            }
        }
        let phone = touch::on();
        let lx = if phone { self.phone_left() } else if self.panel.is_none() { 364.0 } else { 12.0 };
        let room = (px - lx - 12.0).max(120.0);
        let mut y = top_h() + if phone { self.phone_news() + 6.0 } else { 32.0 };
        self.tch.lines = msgs.len().min(3);
        if !phone && self.mode == Mode::Land && self.panel.is_none() {
            let r = Rect::new(lx + (room - 520.0f32.min(room)) / 2.0, y, 520.0f32.min(room), 34.0);
            glass(r, 9.0, 1.0);
            icon(Ic::Land, r.x + 20.0, r.y + 17.0, 18.0, GOLD);
            self.ui.text(&ui9::clip(&self.ui, "Buying land: click a gold block to buy it. L or Esc when you are done.", r.w - 48.0, 15), r.x + 38.0, r.y + 22.0, 15, INK);
            y += 40.0;
        }
        if !phone && self.mode == Mode::Delete && self.panel.is_none() {
            let r = Rect::new(lx + (room - 520.0f32.min(room)) / 2.0, y, 520.0f32.min(room), 34.0);
            glass(r, 9.0, 1.0);
            edge(r, 9.0, 1.0, rgba(BAD, 0.7));
            icon(Ic::Trash, r.x + 20.0, r.y + 17.0, 18.0, BAD);
            let n = self.marks.len();
            let s = if n == 0 { "Drag a box over buildings".to_string() } else { format!("{n} marked: press Delete twice") };
            self.ui.text(&ui9::clip(&self.ui, &s, r.w - 48.0, 15), r.x + 38.0, r.y + 22.0, 15, INK);
            y += 40.0;
        }
        for ((ic, m, col), place) in msgs.iter().zip(places).take(if phone { 3 } else { 4 }) {
            let m = ui9::clip(&self.ui, m, room - 48.0, 15);
            let w = self.ui.measure(&m, 15) + 46.0;
            let r = Rect::new((lx + (room - w) / 2.0).round(), y, w, 28.0);
            if let Some((x, y)) = place.filter(|_| phone && self.panel.is_none()) {
                self.tch.covers(r);
                if self.ui.click(grow(r, 2.0)).1 {
                    (self.cx, self.cy) = (x, y);
                    self.clamp_cam();
                    self.play(Sfx::Click);
                }
            }
            let urgent = if *col == BAD { 0.5 + 0.5 * (self.t * 5.0).sin() } else { 0.0 };
            if *col == BAD {
                halo(r, 14.0, 12.0, rgba(BAD, 0.12 + 0.2 * urgent));
            }
            glass(r, 14.0, 1.0);
            edge(r, 14.0, 1.0, rgba(*col, 0.55 + 0.4 * urgent));
            icon(*ic, r.x + 17.0, r.y + 14.0, 15.0, *col);
            self.ui.text(&m, r.x + 32.0, r.y + 19.0, 15, lighten(*col, 0.35));
            y += 33.0;
        }
    }

    // ---------- the build panel ----------
    fn draw_side(&mut self) {
        let (sw, sh) = (screen_width(), screen_height());
        let px = sw - self.side_w();
        hfade(px - 12.0, top_h(), 12.0, sh - top_h(), Color::new(0.0, 0.0, 0.0, 0.0), Color::new(0.0, 0.0, 0.0, 0.35));
        fill(Rect::new(px, top_h(), self.side_w(), sh - top_h()), 0.0, rgba(PANEL_HI, 0.97), rgba(PANEL_LO, 0.97));
        draw_rectangle(px, top_h(), 1.0, sh - top_h(), Color::new(0.82, 0.92, 1.0, 0.13));
        for (i, name) in TABS.iter().enumerate() {
            // two rows: the five lab tiers, then arms / base / biz / defense
            let (row, col, n) = if i < 5 { (0, i, 5) } else { (1, i - 5, 4) };
            let tw = (self.side_w() - 20.0) / n as f32;
            let r = Rect::new(px + 10.0 + col as f32 * tw, top_h() + 10.0 + row as f32 * 33.0, tw - 4.0, 29.0);
            if self.ui.choice(r, name, self.tab == i, ACID) {
                self.tab = i;
                self.play(Sfx::Click);
            }
        }
        let items = tab_items(self.tab);
        let bw = (self.side_w() - 30.0) / 2.0;
        // shorter rows on a small screen, to leave room for what is selected
        let bh = if sh < 800.0 { 42.0 } else { 48.0 };
        let gy = top_h() + 82.0;
        let cell = |i: usize| Rect::new(px + 10.0 + (i % 2) as f32 * (bw + 6.0), gy + (i / 2) as f32 * (bh + 5.0), bw, bh);
        let (place, over) = self.build_cells(&items, cell);
        if let Some(k) = place {
            self.start_place(k);
        }
        let rows = (items.len() + 1) / 2;
        let sy = gy + rows.max(4) as f32 * (bh + 5.0) + 5.0;
        self.draw_selection(px + 10.0, sy, self.side_w() - 20.0, sh - sy - 34.0);
        self.ui.cap("F1", px + 12.0, sh - 17.0);
        self.ui.text("every keyboard shortcut", px + 40.0, sh - 12.5, 13, DIM);
        // what the building under the mouse does
        if let Some((k, r, cost, afford, unlocked)) = over {
            let desc = build_desc(k);
            let w = 280.0;
            let h = 74.0 + self.ui.lines(&desc, w - 28.0, 15) as f32 * 19.0;
            let b = Rect::new(px - w - 12.0, (r.y - 4.0).min(sh - h - 10.0), w, h);
            panel(b);
            let fs = self.ui.fit_title(k.d().name, w - 28.0, 16);
            self.ui.title(k.d().name, b.x + 14.0, b.y + 26.0, fs, INK);
            self.ui.wrap(&desc, b.x + 14.0, b.y + 48.0, w - 28.0, 15, MUTED);
            let by = b.y + h - 19.0;
            let x = b.x + 14.0 + self.ui.pill(&fmt_cash(cost), b.x + 14.0, by, 13, if afford { ACID } else { BAD }) + 6.0;
            if !unlocked {
                self.ui.pill(&format!("Needs Compound {}", k.d().req), x, by, 13, BAD);
            } else if !afford {
                self.ui.text("Not enough cash yet", x + 2.0, by + 5.0, 13, MUTED);
            }
        }
    }
    /// The things of one build tab, each in its `cell`. Gives the one clicked, and the one under the mouse with its place,
    /// its price, and if it can be paid and is unlocked.
    pub fn build_cells(&mut self, items: &[BT], cell: impl Fn(usize) -> Rect) -> (Option<BT>, Option<(BT, Rect, f32, bool, bool)>) {
        let mut place = None;
        let mut over = None;
        for (i, k) in items.iter().enumerate() {
            let r = cell(i);
            let bh = r.h;
            let (cost, afford, unlocked) = {
                let g = self.g.as_ref().unwrap();
                let v = g.build_cost(*k, 0);
                (v, g.cash[0] >= v, g.req_ok(*k, 0))
            };
            let on = self.mode == Mode::Place(*k);
            let (hov, hit) = self.ui.click(r);
            if hit {
                place = Some(*k);
            }
            if hov {
                over = Some((*k, r, cost, afford, unlocked));
            }
            if on { card_hot(r, ACID) } else { card_a(r, None, if hov { 1.0 } else { 0.0 }) }
            let is = bh - 6.0;
            blocky::icon(*k, r.x + 2.0, r.y + 3.0, is, if unlocked { 1.0 } else { 0.3 });
            let title = if k.is_lab() { k.d().product } else { k.d().name };
            let tx = r.x + is + 5.0;
            let fs = self.ui.fit(title, r.x + r.w - tx - 16.0, 15, 12);
            let nm = ui9::clip(&self.ui, title, r.x + r.w - tx - 15.0, fs);
            self.ui.text(&nm, tx, r.y + bh * 0.42, fs, if afford && unlocked { INK } else { MUTED });
            if unlocked {
                self.ui.text(&fmt_cash(cost), tx, r.y + bh * 0.42 + 17.0, 14, if afford { ACID } else { DIM });
            } else {
                icon(Ic::Lock, tx + 5.0, r.y + bh * 0.42 + 12.0, 11.0, BAD);
                self.ui.text(&format!("Compound {}", k.d().req), tx + 14.0, r.y + bh * 0.42 + 17.0, 12, BAD);
            }
            if i < 10 && !touch::on() {
                self.ui.text_r(&format!("{}", (i + 1) % 10), r.x + r.w - 6.0, r.y + 13.0, 11, DIM);
            }
        }
        (place, over)
    }

    // ---------- maps ----------
    pub fn open_map(&mut self) {
        self.hud.map = !self.hud.map;
        self.hud.map_z = 1.0;
        self.hud.map_at = (WW / 2.0, WH / 2.0);
        self.ui.snap("map", 0.0);
        self.drag = None;
    }
    /// Where people who are waiting for an answer stand: (x, y, what they want).
    fn buyers(&self) -> Vec<(f32, f32, String)> {
        let g = self.g.as_ref().unwrap();
        g.offers.iter().filter_map(|d| {
            let p = g.folk.people.get(d.npc? as usize)?;
            Some((p.x, p.y, format!("{} wants {} {}", d.buyer, d.qty as i32, prod_name(d.lab))))
        }).collect()
    }
    /// The land from above in `r`, showing `span` units from (x0, y0).
    pub fn draw_chart(&self, r: Rect, x0: f32, y0: f32, span: f32, big: bool) {
        let g = self.g.as_ref().unwrap();
        let s = r.w / span;
        let (px, py) = (|x: f32| r.x + (x - x0) * s, |y: f32| r.y + (y - y0) * s);
        clip_on(r);
        draw_rectangle(r.x, r.y, r.w, r.h, c(0x24303a));
        if let Some(t) = &self.hud.tex {
            let k = MAP_PX as f32 / WW;
            draw_texture_ex(t, r.x, r.y, Color::new(0.94, 0.96, 0.98, 1.0), DrawTextureParams { dest_size: Some(vec2(r.w, r.h)), source: Some(Rect::new(x0 * k, y0 * k, span * k, span * k)), ..Default::default() });
        }
        let k = 1.0 / CELL;
        draw_texture_ex(&self.fog_tex, r.x, r.y, Color::new(1.0, 1.0, 1.0, 0.6), DrawTextureParams { dest_size: Some(vec2(r.w, r.h)), source: Some(Rect::new(x0 * k, y0 * k, span * k, span * k)), ..Default::default() });
        // who holds what: a tint, and a line where it ends
        let bs = ROAD * s;
        let at = |bx: i32, by: i32| if (0..LN as i32).contains(&bx) && (0..LN as i32).contains(&by) { self.hud.holds.get(by as usize * LN + bx as usize).copied().unwrap_or(-1) } else { -1 };
        for by in 0..LN as i32 {
            for bx in 0..LN as i32 {
                let o = at(bx, by);
                if o < 0 {
                    continue;
                }
                let col = FAC[o as usize].c;
                let (x, y) = (px(bx as f32 * ROAD), py(by as f32 * ROAD));
                let built = o == 0 && g.folk.taken.get(by as usize * LN + bx as usize) == Some(&2);
                draw_rectangle(x, y, bs, bs, rgba(col, if built { 0.42 } else { 0.28 }));
                let th = if big { 2.0 } else { 1.4 };
                if at(bx, by - 1) != o { draw_rectangle(x, y, bs, th, col) }
                if at(bx, by + 1) != o { draw_rectangle(x, y + bs - th, bs, th, col) }
                if at(bx - 1, by) != o { draw_rectangle(x, y, th, bs, col) }
                if at(bx + 1, by) != o { draw_rectangle(x + bs - th, y, th, bs, col) }
            }
        }
        for tf in &g.turf {
            let known = g.is_exp(tf.x, tf.y);
            let col = if tf.o >= 0 && known { FAC[tf.o as usize].c } else { c(0xd5dee6) };
            let (x, y, q) = (px(tf.x), py(tf.y), if big { 6.5 } else { 3.6 });
            draw_poly(x, y, 4, q + 1.4, 0.0, Color::new(0.03, 0.05, 0.07, 0.9));
            draw_poly(x, y, 4, q, 0.0, col);
        }
        for e in g.ents.iter().filter(|e| g.can_see(e)) {
            let col = if e.ut() == Some(UT::Chem) { HERO_ORANGE } else { FAC[e.f].c };
            let (x, y) = (px(e.x), py(e.y));
            if e.is_b() {
                let q = (e.rad() * 2.0 * s).max(3.0);
                draw_rectangle(x - q / 2.0 - 0.5, y - q / 2.0 - 0.5, q + 1.0, q + 1.0, Color::new(0.02, 0.04, 0.05, 0.8));
                draw_rectangle(x - q / 2.0, y - q / 2.0, q, q, col);
            } else {
                draw_circle(x, y, if big { 3.2 } else { 1.9 }, Color::new(0.02, 0.04, 0.05, 0.8));
                draw_circle(x, y, if big { 2.4 } else { 1.3 }, col);
            }
        }
        for (x, y, _) in self.buyers() {
            let (x, y) = (px(x), py(y));
            if big {
                icon(Ic::Pin, x, y - 8.0, 19.0, Color::new(0.03, 0.05, 0.07, 0.9));
                icon(Ic::Pin, x, y - 8.0, 16.0, GOLD);
            } else {
                draw_circle(x, y, 3.0, Color::new(0.03, 0.05, 0.07, 0.9));
                draw_circle(x, y, 2.1, GOLD);
            }
        }
        if let Some(cv) = &g.convoy {
            for i in 0..cv.cars {
                let (cx, cy, show, _) = cv.car(i);
                if show > 0.1 {
                    draw_circle(px(cx), py(cy), if big { 4.0 } else { 2.6 }, if ((self.t * 6.0) as usize + i) % 2 == 0 { c(0xff3030) } else { c(0x4f8cff) });
                }
            }
        }
        for p in &g.pings {
            draw_circle_lines(px(p.0), py(p.1), 4.0 + p.2 * 7.0, 2.0, Color::new(1.0, 0.25, 0.25, (1.0 - p.2 / 3.0).max(0.0)));
        }
        // what the camera sees
        let (v, sw, sh) = (self.view(), screen_width(), screen_height());
        let q = [v.s2flat(0.0, top_h()), v.s2flat(sw - self.side_w(), top_h()), v.s2flat(sw - self.side_w(), sh), v.s2flat(0.0, sh)].map(|p| (px(p.0), py(p.1)));
        for (w, col) in [(3.0, Color::new(0.0, 0.0, 0.0, 0.45)), (1.4, WHITE)] {
            for i in 0..4 {
                let (a, b) = (q[i], q[(i + 1) % 4]);
                draw_line(a.0, a.1, b.0, b.1, w, col);
            }
        }
        clip_off();
    }
    fn draw_minimap(&mut self) {
        let (r, f) = (self.mini_rect(), self.mini_frame());
        if r.x < 0.0 {
            return;
        }
        panel(f);
        self.draw_chart(r, 0.0, 0.0, WW, false);
        edge(grow(r, 1.0), 2.0, 1.0, Color::new(0.82, 0.92, 1.0, 0.2));
        let here = areas::area_at(self.cx, self.cy);
        let mut name = here.name.to_string();
        let m = self.ui.mouse;
        if self.ui.hover(r) && !self.hud.map {
            let (x, y) = ((m.x - r.x) / mini_w() * WW, (m.y - r.y) / mini_w() * WH);
            let a = areas::area_at(x, y);
            name = a.name.to_string();
            self.ui.tip(f, &format!("{}\n{}", a.name, a.desc));
        }
        icon(Ic::Pin, f.x + 16.0, f.y + 15.0, 13.0, ACID);
        self.ui.text(&ui9::clip(&self.ui, &name, f.w - 66.0, 14), f.x + 27.0, f.y + 20.0, 14, INK);
        if self.ui.icon_button(Rect::new(f.x + f.w - 29.0, f.y + 4.0, 23.0, 22.0), Ic::Full, false, ACID, "Open the map (O)") {
            self.open_map();
            self.play(Sfx::Click);
        }
    }

    fn draw_bigmap(&mut self) {
        let (sw, sh) = (screen_width(), screen_height());
        let k = self.ui.glide("map", 1.0, 16.0);
        dim(0.62 * k);
        let side = 292.0;
        let s = (sh - 52.0 - 44.0).min(sw - side - 90.0);
        let w = s + side + 48.0;
        let r = Rect::new(((sw - w) / 2.0).round(), ((sh - s - 68.0) / 2.0).round(), w, s + 68.0);
        push_open(r, k);
        let mut close = self.ui.window(r, Ic::Map, "MAP");
        self.ui.text("Click a spot to go there. Mouse wheel zooms.", r.x + 118.0, r.y + 32.0, 14, MUTED);
        let m = Rect::new(r.x + 16.0, r.y + 52.0, s, s);
        // zoom around the mouse
        let span0 = WW / self.hud.map_z;
        let (ax, ay) = self.hud.map_at;
        let org = |x: f32, span: f32| (x - span / 2.0).clamp(0.0, WW - span);
        let (mut x0, mut y0) = (org(ax, span0), org(ay, span0));
        let mouse = self.ui.mouse;
        let on = self.ui.hover(m);
        let wh = mouse_wheel().1;
        let mut span = span0;
        if on && wh != 0.0 {
            let (wx, wy) = (x0 + (mouse.x - m.x) / s * span, y0 + (mouse.y - m.y) / s * span);
            self.hud.map_z = (self.hud.map_z * if wh > 0.0 { 1.3 } else { 1.0 / 1.3 }).clamp(1.0, 6.0);
            span = WW / self.hud.map_z;
            self.hud.map_at = (wx - (mouse.x - m.x) / s * span + span / 2.0, wy - (mouse.y - m.y) / s * span + span / 2.0);
            (x0, y0) = (org(self.hud.map_at.0, span), org(self.hud.map_at.1, span));
            self.hud.map_at = (x0 + span / 2.0, y0 + span / 2.0);
        }
        let q = s / span;
        let (px, py) = (|x: f32| m.x + (x - x0) * q, |y: f32| m.y + (y - y0) * q);
        // the block under the mouse
        let spot = if on { bidx(x0 + (mouse.x - m.x) / q, y0 + (mouse.y - m.y) / q) } else { None };
        self.map_canvas(m, x0, y0, span, spot);
        // ---- the column on the right ----
        self.map_column(m.x + s + 16.0, m.y, side, m.y + s, spot);
        if on {
            let near = self.buyers().into_iter().find(|b| (px(b.0) - mouse.x).hypot(py(b.1) - 8.0 - mouse.y) < 12.0).map(|b| b.2);
            let turf = self.g.as_ref().unwrap().turf.iter().find(|t| (px(t.x) - mouse.x).hypot(py(t.y) - mouse.y) < 9.0).map(|t| format!("{}\nTurf", t.n));
            if let Some(s) = near.or(turf) {
                self.ui.tip(Rect::new(mouse.x - 10.0, mouse.y - 10.0, 20.0, 20.0), &s);
            }
        }
        pop();
        if self.ui.click(m).1 {
            self.cx = x0 + (mouse.x - m.x) / q;
            self.cy = y0 + (mouse.y - m.y) / q;
            self.clamp_cam();
            close = true;
        }
        if close {
            self.hud.map = false;
            self.play(Sfx::Click);
        }
    }
    /// The big map itself: names, what is for sale, and the block picked.
    pub fn map_canvas(&mut self, m: Rect, x0: f32, y0: f32, span: f32, spot: Option<(usize, usize)>) {
        let s = m.w;
        self.draw_chart(m, x0, y0, span, true);
        let q = s / span;
        let (px, py) = (|x: f32| m.x + (x - x0) * q, |y: f32| m.y + (y - y0) * q);
        clip_on(m);
        // names: the city first, and none over another
        let mut used: Vec<Rect> = vec![];
        let fs = ((12.0 + (self.hud.map_z - 1.0) * 2.0).min(18.0) + if s > 800.0 { 2.0 } else { 0.0 }) as u16;
        for a in areas::AREAS.iter() {
            // only what is in view
            if !m.contains(vec2(px(a.at.0 * ROAD), py(a.at.1 * ROAD))) {
                continue;
            }
            let (words, up) = (a.name.split(' ').collect::<Vec<_>>(), a.city());
            let rows: Vec<String> = if words.len() > 1 { vec![words[..words.len() - 1].join(" "), words[words.len() - 1].to_string()] } else { vec![a.name.to_string()] };
            let rows: Vec<String> = rows.iter().map(|l| if up { l.to_uppercase() } else { l.clone() }).collect();
            let (lw, lh) = (rows.iter().map(|l| self.ui.measure(l, fs)).fold(0.0, f32::max), rows.len() as f32 * fs as f32);
            let (x, y) = (px((a.at.0) * ROAD).clamp(m.x + lw / 2.0 + 4.0, m.x + s - lw / 2.0 - 4.0), py(a.at.1 * ROAD));
            let Some(dy) = [0.0, -0.8, 0.8, -1.5, 1.5].iter().map(|k| k * lh).find(|d| !used.iter().any(|u| u.overlaps(&Rect::new(x - lw / 2.0, y - lh / 2.0 + d, lw, lh)))) else { continue };
            used.push(Rect::new(x - lw / 2.0, y - lh / 2.0 + dy, lw, lh));
            for (i, l) in rows.iter().enumerate() {
                let ty = y + dy - lh / 2.0 + (i as f32 + 0.8) * fs as f32;
                for (ox, oy) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
                    self.ui.text_c(l, x + ox, ty + oy, fs, Color::new(0.02, 0.03, 0.05, 0.75));
                }
                self.ui.text_c(l, x, ty, fs, if up { WHITE } else { c(0xdff0d8) });
            }
        }
        if self.hud.map_z > 1.8 {
            for ((bx, by), n) in areas::HAMLETS {
                self.ui.text_c(n, px((bx as f32 + 0.5) * ROAD), py((by as f32 + 0.95) * ROAD), fs - 1, c(0xffe9b0));
            }
        }
        let g = self.g.as_ref().unwrap();
        for by in 0..LN {
            for bx in 0..LN {
                if g.can_buy_land(bx, by).map_or_else(|e| e.starts_with("Costs"), |_| true) {
                    edge(Rect::new(px(bx as f32 * ROAD) + 1.0, py(by as f32 * ROAD) + 1.0, ROAD * q - 2.0, ROAD * q - 2.0), 1.0, 1.4, rgba(GOLD, 0.9));
                }
            }
        }
        if let Some((bx, by)) = spot {
            edge(Rect::new(px(bx as f32 * ROAD), py(by as f32 * ROAD), ROAD * q, ROAD * q), 1.0, 2.0, WHITE);
        }
        clip_off();
        edge(grow(m, 1.0), 2.0, 1.0, Color::new(0.82, 0.92, 1.0, 0.2));
    }
    /// Beside the big map: a block, the weather and what the colours mean, from `y` to `low`.
    pub fn map_column(&mut self, x: f32, mut y: f32, cw: f32, low: f32, spot: Option<(usize, usize)>) {
        let (bx, by) = spot.unwrap_or_else(|| bidx(self.cx.min(WW - 1.0), self.cy.min(WH - 1.0)).unwrap_or((0, 0)));
        let a = areas::area(bx as i32, by as i32);
        let desc_n = self.ui.lines(a.desc, cw - 28.0, 14) as f32;
        let facts = self.block_facts(bx, by);
        let b = Rect::new(x, y, cw, 52.0 + desc_n * 17.5 + facts.len() as f32 * 21.0);
        card(b, None);
        let ts = self.ui.fit_title(&a.name.to_uppercase(), cw - 28.0, 17);
        self.ui.title(&a.name.to_uppercase(), x + 14.0, y + 26.0, ts, INK);
        let mut ty = self.ui.wrap(a.desc, x + 14.0, y + 46.0, cw - 28.0, 14, MUTED) + 5.0;
        for (n, v, col) in &facts {
            self.ui.text(n, x + 14.0, ty, 14, DIM);
            let nw = self.ui.measure(n, 14) + 10.0;
            self.ui.text_r(&ui9::clip(&self.ui, v, cw - 28.0 - nw, 14), x + cw - 14.0, ty, 14, *col);
            ty += 21.0;
        }
        y += b.h + 14.0;
        // weather
        let g = self.g.as_ref().unwrap();
        let (hour, _) = day_time(g.t);
        let night = !(6.0..18.0).contains(&hour);
        y = self.ui.head("WEATHER", "", x, y, cw);
        for (i, (wk, s)) in [(g.wx.now, "now".to_string()), (g.wx.next, format!("in {}", clock(g.wx.left.max(0.0))))].iter().enumerate() {
            let (ic, col) = wx_icon(*wk, night);
            let cx = x + i as f32 * cw / 2.0;
            icon(ic, cx + 12.0, y + 14.0, 22.0, col);
            self.ui.text(wk.name(), cx + 30.0, y + 12.0, 14, INK);
            self.ui.text(s, cx + 30.0, y + 27.0, 12, MUTED);
        }
        y += 44.0;
        // legend
        y = self.ui.head("LEGEND", "", x, y, cw);
        let mut rows: Vec<(u8, Color, String)> = vec![(0, ACID, format!("Your land ({} blocks)", g.land_count())), (1, GOLD, "For sale to you".into()), (2, c(0xd5dee6), "Turf to take".into()), (3, GOLD, "Client with an offer".into())];
        for f in 1..NG {
            rows.push((if g.alive[f] { 0 } else { 4 }, FAC[f].c, format!("{}{}", fname(f), if !g.alive[f] { " (gone)" } else if g.ally[0][f] { " (ally)" } else { "" })));
        }
        rows.push((0, FAC[POL].c, "City Police".into()));
        let rh = ((low - y) / rows.len() as f32).min(22.0);
        for (kind, col, s) in rows {
            if rh < 14.0 {
                break;
            }
            let cy = y + rh / 2.0;
            match kind {
                0 => { fill(Rect::new(x + 2.0, cy - 6.0, 13.0, 13.0), 2.0, rgba(col, 0.4), rgba(col, 0.4)); edge(Rect::new(x + 2.0, cy - 6.0, 13.0, 13.0), 2.0, 1.5, col); }
                1 => edge(Rect::new(x + 2.0, cy - 6.0, 13.0, 13.0), 2.0, 1.5, col),
                2 => draw_poly(x + 8.5, cy, 4, 6.0, 0.0, col),
                3 => icon(Ic::Pin, x + 8.5, cy, 14.0, col),
                _ => icon(Ic::Cross, x + 8.5, cy, 10.0, rgba(col, 0.6)),
            }
            self.ui.text(&s, x + 24.0, cy + 5.0, 14, if kind == 4 { DIM } else { INK });
            y += rh;
        }
    }
    /// What there is to know about a block: name, value, colour.
    pub fn block_facts(&self, bx: usize, by: usize) -> Vec<(&'static str, String, Color)> {
        let g = self.g.as_ref().unwrap();
        let mut v = vec![];
        let hold = self.hud.holds.get(by * LN + bx).copied().unwrap_or(-1);
        let seen = g.is_exp((bx as f32 + 0.5) * ROAD, (by as f32 + 0.5) * ROAD);
        let r = richness(bx, by);
        v.push(match (g.land_owner(bx, by), hold) {
            (0, _) => ("Owner", if g.folk.taken.get(by * LN + bx) == Some(&2) { "You (built on)".to_string() } else { "You".to_string() }, ACID),
            (_, f) if f > 0 => ("Claimed by", fname(f as usize).to_string(), FAC[f as usize].c),
            _ if !seen => ("Claimed by", "Not scouted yet".to_string(), MUTED),
            _ => ("Claimed by", "Nobody".to_string(), INK),
        });
        if g.land_owner(bx, by) != 0 {
            let p = g.land_price(bx, by);
            v.push(("Price", fmt_cash(p), if g.cash[0] >= p { GOLD } else { MUTED }));
        }
        v.push(("Land", format!("{}, labs earn x{:.2}", land_word(r), r), if r > 1.05 { GOLD } else { INK }));
        let u = areas::usable(bx as i32, by as i32);
        v.push(("Room to build", format!("{}%", (u * 100.0).round() as i32), if u < 0.3 { BAD } else { INK }));
        if let Some(h) = areas::hamlet(bx as i32, by as i32) {
            v.push(("Here", areas::HAMLETS[h].1.to_string(), INK));
        }
        if let Some(t) = g.turf.iter().find(|t| bidx(t.x, t.y) == Some((bx, by))) {
            v.push(("Turf", t.n.to_string(), if t.o >= 0 && seen { FAC[t.o as usize].c } else { INK }));
        }
        v
    }

    /// The name of the area you just came to, fading in and out near the top.
    pub fn draw_banner(&mut self) {
        let Some((a, t)) = self.hud.banner else { return };
        if self.cine.is_some() || self.panel.is_some() {
            return;
        }
        let ar = &areas::AREAS[a];
        let k = smooth(t / 0.7) * (1.0 - smooth((t - 3.7) / 0.9));
        let mid = (screen_width() - self.side_w()) / 2.0;
        let y = (screen_height() * 0.27).max(top_h() + if touch::on() { 86.0 } else { 150.0 });
        let name = ar.name.to_uppercase();
        let w = self.ui.measure_title(&name, 36).max(self.ui.measure(ar.desc, 17));
        let hw = w / 2.0 + 90.0;
        let (n, d) = (Color::new(0.02, 0.03, 0.05, 0.0), Color::new(0.02, 0.03, 0.05, 0.62 * k));
        hfade(mid - hw, y - 46.0, hw, 86.0, n, d);
        hfade(mid, y - 46.0, hw, 86.0, d, n);
        let lw = hw * smooth(t / 0.9);
        for ly in [y - 46.0, y + 39.0] {
            hfade(mid - lw, ly, lw, 1.0, rgba(ACID, 0.0), rgba(ACID, 0.8 * k));
            hfade(mid, ly, lw, 1.0, rgba(ACID, 0.8 * k), rgba(ACID, 0.0));
        }
        self.ui.title_c(&name, mid, y + 2.0 + (1.0 - smooth(t / 0.7)) * 8.0, 36, rgba(INK, k));
        self.ui.text_c(ar.desc, mid, y + 26.0, 17, rgba(c(0xc3d2df), k));
    }

    pub fn draw_toasts(&mut self, dt: f32) {
        let (sw, sh) = (screen_width(), screen_height());
        let px = sw - self.side_w();
        // v9: stay clear of the dialogue box and the Empire panel
        let talk_up = self.panel.is_none() && (self.tut.is_some() || !self.g.as_ref().unwrap().v9.talks.is_empty());
        let said = self.voice.subtitle().is_some();
        let (phone, y0) = (touch::on(), top_h() + 8.0 + self.phone_news() + self.tch.lines as f32 * 33.0);
        let phone_x = self.phone_left();
        let g = self.g.as_mut().unwrap();
        for t in &mut g.toasts {
            t.2 += dt;
        }
        g.toasts.retain(|t| t.2 < 4.5);
        let (left, room) = if self.panel.is_some() { (0.0, px) } else { (mini_w() + 24.0, px - mini_w() - 24.0) };
        let mut ty = if talk_up { sh - 356.0 } else { sh - 44.0 } - if said { 42.0 } else { 0.0 };
        let max_n = if self.panel.is_some() || phone { 2 } else { 4 };
        // (on a phone they come down from the top, where no thumb is)
        let (left, room) = if phone { (phone_x, px - phone_x) } else { (left, room) };
        // (but not over the row of the Empire's tabs)
        let down = phone && self.panel.is_none();
        if down {
            ty = y0;
        } else if phone {
            ty = sh - 40.0 - touch::safe()[3];
        }
        for (s, bad, age) in g.toasts.iter().rev().take(max_n) {
            let a = if *age > 4.0 { (4.5 - age) / 0.5 } else { smooth(age / 0.2) };
            let col = if *bad { BAD } else { ACID };
            let s = &ui9::clip(&self.ui, &touch::words(s), room - if phone { 56.0 } else { 90.0 }, 16);
            let w = self.ui.measure(s, 16) + 50.0;
            let r = Rect::new((left + (room - w) / 2.0).round(), ty + (1.0 - smooth(age / 0.2)) * 10.0, w, 32.0);
            glass(r, 9.0, a);
            fill(Rect::new(r.x + 5.0, r.y + 7.0, 3.0, 18.0), 1.5, rgba(col, a), rgba(col, a));
            icon(if *bad { Ic::Warn } else { Ic::Check }, r.x + 21.0, r.y + 16.0, 14.0, rgba(col, a));
            self.ui.text(s, r.x + 36.0, r.y + 21.5, 16, rgba(if *bad { c(0xffc4c9) } else { INK }, a));
            ty += if down { 37.0 } else { -38.0 };
        }
    }

    // ---------- pause and settings ----------
    fn draw_pause(&mut self) {
        let r = self.pause_rect();
        // light, so you can still look around and give orders
        draw_rectangle(0.0, top_h(), screen_width() - self.side_w(), screen_height() - top_h(), Color::new(0.01, 0.02, 0.03, 0.34));
        if self.ui.window(r, Ic::Pause, "PAUSED") {
            self.paused = false;
        }
        let (x, w) = (r.x + 18.0, r.w - 36.0);
        let mut y = r.y + 64.0;
        if self.ui.primary(Rect::new(x, y, w, 40.0), "RESUME", ACID) {
            self.paused = false;
        }
        y += 48.0;
        // nothing has happened since the last save (time stands still here)
        let kept = self.hud.saved.is_some() && self.hud.saved == self.g.as_ref().map(|g| g.t);
        if self.ui.button(Rect::new(x, y, w, 34.0), if kept { "Game saved" } else { "Save game (F5)" }, !kept, ACID) {
            self.save_game();
        }
        y += 46.0;
        y = self.ui.head("SETTINGS", "", x, y, w);
        let h = 34.0;
        if self.ui.switch(Rect::new(x, y, w, h), Ic::Note, "Music (M)", self.music_on) {
            self.music_on = !self.music_on;
        }
        y += h + 5.0;
        for (i, (ic, n)) in [(Ic::Note, "Music volume"), (Ic::Voice, "Effects volume")].into_iter().enumerate() {
            if let Some(v) = self.ui.slider(Rect::new(x, y, w, h), ic, n, self.hud.vol[i]) {
                self.hud.vol[i] = v;
            }
            y += h + 5.0;
        }
        if self.ui.switch(Rect::new(x, y, w, h), Ic::Chat, "Character voices (N)", self.voice.on) {
            self.toggle_voices();
        }
        y += h + 5.0;
        self.ui.text("Graphics (F3)", x + 10.0, y + h / 2.0 + 5.0, 16, INK);
        // (as wide as their names need)
        let (part, mut bx) = ((w - 112.0) / 4.7, x + 112.0);
        for (i, (k, n)) in crate::low::LEVELS.into_iter().enumerate() {
            let bw = part * [1.35, 1.0, 1.3, 1.05][i];
            let q = Rect::new(bx, y, bw - if i < 3 { 5.0 } else { 0.0 }, h);
            bx += bw;
            if self.ui.choice(q, n, crate::low::gfx() == k, ACID) {
                self.set_graphics(k);
                self.play(Sfx::Click);
            }
        }
        y += h + 5.0;
        if self.ui.switch(Rect::new(x, y, w - 128.0, h), Ic::Full, "Full screen (F11)", self.hud.fs) {
            self.toggle_fs();
        }
        if self.ui.button(Rect::new(x + w - 122.0, y, 122.0, h), "Display (F4)", true, ACID) {
            self.open_display();
        }
        y += h + 14.0;
        let hw = (w - 8.0) / 2.0;
        if self.ui.button(Rect::new(x, y, hw, 34.0), "Keyboard (F1)", true, rgba(ACID, 0.3)) {
            self.help = true;
        }
        let sure = self.confirm.as_ref().is_some_and(|(k, t)| k == "quit" && get_time() - t < 2.5);
        if self.ui.button(Rect::new(x + hw + 8.0, y, hw, 34.0), if sure { "Quit without saving?" } else { "Quit to menu" }, true, BAD) {
            if sure || kept {
                self.to_menu();
            } else {
                self.confirm = Some(("quit".into(), get_time()));
            }
        }
    }
    pub fn to_menu(&mut self) {
        self.hud.quit = true;
    }

    // ---------- keyboard page ----------
    pub fn draw_help(&mut self) {
        if touch::on() {
            return self.phone_help();
        }
        let (sw, sh) = (screen_width(), screen_height());
        let (w, h) = (900.0f32.min(sw - 40.0), 680.0f32.min(sh - 24.0));
        let r = Rect::new(((sw - w) / 2.0).round(), ((sh - h) / 2.0).round(), w, h);
        dim(0.6);
        self.ui.window(r, Ic::Help, "KEYBOARD");
        self.ui.text("Click anywhere or press F1 to close", r.x + 190.0, r.y + 32.0, 14, MUTED);
        let cols: [&[(&str, &str)]; 2] = [
            &[
                ("WASD / arrows", "Move the camera"),
                ("Wheel, Z / X", "Zoom out / in"),
                ("PgUp / PgDn, End", "Tilt the camera, reset it"),
                ("H", "Jump to your Compound"),
                ("F", "Center on the selection"),
                ("O", "Open the map"),
                ("Space", "Select your leader"),
                ("C", "Select all crew"),
                (".", "Select idle crew"),
                ("Double-click", "Select all of that type"),
                (if WEB { "Alt+1..0" } else { "Ctrl+1..0" }, "Save a control group"),
                ("Shift+1..0", "Select group (twice = jump)"),
                ("Right click", "Move, attack, set rally"),
                ("Alt+right click", "Move without stopping to fight"),
                ("Backspace / T", "Stop / hold position"),
                ("V", "Retreat to clinic to heal"),
                ("J", "Send crew to the joint attack"),
                ("Q / E", "Leader special / laced bomb"),
                ("1..4, Space", "Pick in an event / continue"),
                ("P, Esc", "Pause, cancel or close"),
                ("M, N", "Music, voices"),
                ("F2, F3", "Photo mode, graphics"),
                ("F4, F11", "Display settings, full screen"),
                ("F5", "Save the game"),
            ],
            &[
                ("1..0", "Build item from the current tab"),
                ("Tab / Shift+Tab", "Next / previous build tab"),
                ("Shift+click", "Place several in a row"),
                ("Drag", "Lay a line of walls or spikes"),
                ("B", "Build lock: grid snap on / off"),
                ("L", "Land mode: buy blocks"),
                ("1..0 (trainer)", "Train that unit"),
                ("U / Shift+U", "Upgrade it / all of that type"),
                ("R", "Repair selected building"),
                ("K", "Fuse with a nearby defense"),
                ("Delete", "Sell it / nothing picked: delete many"),
                ("[ / ]", "Change Mixing lab recipe"),
                ("G", "Empire panel"),
                ("1..0 (panel)", "Switch Empire tabs (0 = Ops)"),
                ("G > Clients", "The people you sell to"),
                ("G > Ops", "Covert ops and the $10M nuke"),
                ("G > Trade / Outposts", "Contracts, pacts, sabotage"),
                ("G > Rivals", "Sit-downs, shakedowns, backstabs"),
                ("G > Mix Lab", "Invent your own variants"),
                ("G > Crew / Luxury", "Crew upgrades, big buys"),
                ("Y", "Dance! (picked crew, or everyone)"),
                (if WEB { "" } else { "F12" }, if WEB { "" } else { "Save a picture of the game" }),
                ("F1 or ?", "This page"),
            ],
        ];
        let cw = (w - 56.0) / 2.0;
        let rh = ((h - 76.0) / 24.0).min(28.0);
        for (ci, col) in cols.iter().enumerate() {
            for (i, (k, d)) in col.iter().enumerate() {
                let cy = r.y + 66.0 + (i as f32 + 0.5) * rh;
                let x = r.x + 20.0 + ci as f32 * (cw + 16.0);
                if i % 2 == 0 {
                    fill(Rect::new(x, cy - rh / 2.0, cw, rh), 5.0, rgba(WHITE, 0.03), rgba(WHITE, 0.03));
                }
                if k.is_empty() {
                    continue;
                }
                let kw = self.ui.cap(k, x + 6.0, cy);
                self.ui.text(d, x + 156.0f32.max(kw + 18.0), cy + 5.0, 15, INK);
            }
        }
    }

    // ---------- the menu ----------
    pub fn draw_menu(&mut self) {
        if touch::on() {
            return self.phone_menu();
        }
        let (sw, sh) = (screen_width(), screen_height());
        let k = self.menu_shade();
        push_open(Rect::new(0.0, 0.0, sw, sh), k);
        self.menu_panels();
        pop();
    }
    /// The neon city is drawn behind the menu by the caller; it steps back a little as the panels come up. Gives how far.
    pub fn menu_shade(&mut self) -> f32 {
        let (sw, sh) = (screen_width(), screen_height());
        crate::theme::neon(true);
        let k = self.ui.glide("menu", 1.0, 7.0);
        dim(0.22 * k);
        let n = Color::new(0.035, 0.01, 0.11, 0.0);
        vfade(0.0, 0.0, sw, sh * 0.3, rgba(n, 0.6 * k), n);
        vfade(0.0, sh * 0.7, sw, sh * 0.3, n, rgba(n, 0.6 * k));
        k
    }
    fn menu_panels(&mut self) {
        let (sw, sh) = (screen_width(), screen_height());
        let w = 1240.0f32.min(sw - 48.0);
        let h = 668.0f32.min(sh - 44.0);
        let (x, y) = (((sw - w) / 2.0).round(), ((sh - h) / 2.0 - 4.0).round());
        // ---- your leader, large ----
        let lw = (w * 0.285).min(340.0);
        let l = ldr();
        let ph = ((lw - 20.0) * 1.25).min(h - 196.0);
        let pw = ph / 1.25;
        let left = Rect::new(x, y, lw, h);
        panel(left);
        portraits::portrait(Face::Leader(leader()), x + (lw - pw) / 2.0, y + 10.0, pw, self.t, false, 1.0);
        let ty = y + 10.0 + ph;
        let name = l.u.name.to_uppercase();
        let ns = self.ui.fit_title(&name, lw - 32.0, 20);
        self.ui.title(&name, x + 18.0, ty + 32.0, ns, l.col);
        self.ui.text(l.kind, x + 18.0, ty + 52.0, 15, MUTED);
        let ny = self.ui.wrap(&format!("{} Special (Q): {}.", l.blurb, l.ability), x + 18.0, ty + 78.0, lw - 36.0, 15, INK);
        self.ui.wrap(l.perks, x + 18.0, ny + 5.0, lw - 36.0, 15, ACID);
        // ---- the name of the game ----
        let rx = x + lw + 20.0;
        let rw = w - lw - 20.0;
        let tw = neon::logo(rx + 4.0, y + 55.0, neon::logo_fit(rw * 0.6, 50.0));
        self.ui.text("Cook. Expand. Take their turf.", rx + tw + 22.0, y + 32.0, 19, INK);
        self.ui.text(VERSION, rx + tw + 22.0, y + 53.0, 14, MUTED);
        // ---- the choices ----
        let r = Rect::new(rx, y + 74.0, rw, h - 74.0);
        panel(r);
        let (ix, iw) = (r.x + 20.0, r.w - 40.0);
        let tall = r.h > 580.0;
        let gap = if tall { 14.0 } else { 9.0 };
        let mut cy = r.y + 14.0;
        cy = self.ui.head("YOUR LEADER", "", ix, cy, iw);
        let n = LEADERS.len();
        let tw = (iw - 10.0 * (n - 1) as f32) / n as f32;
        let hs = if tall { 84.0 } else { 70.0 };
        for i in 0..n {
            let b = Rect::new(ix + i as f32 * (tw + 10.0), cy, tw, hs + 38.0);
            let on = leader() == i;
            let (hov, hit) = self.ui.click(b);
            let k = self.ui.glide(&format!("lead{i}"), if on || hov { 1.0 } else { 0.0 }, 14.0);
            if on { card_hot(b, LEADERS[i].col) } else { card_a(b, None, k) }
            portraits::head(Face::Leader(i), b.x + (tw - hs) / 2.0, b.y + 9.0, hs, self.t);
            if !on {
                let q = Rect::new(b.x + (tw - hs) / 2.0, b.y + 9.0, hs, hs);
                draw_rectangle(q.x, q.y, q.w, q.h, Color::new(0.03, 0.05, 0.07, 0.42 * (1.0 - k)));
            }
            self.ui.text_c(LEADERS[i].kind.trim_start_matches("The "), b.x + tw / 2.0, b.y + hs + 27.0, 15, if on { lighten(LEADERS[i].col, 0.3) } else { mix(MUTED, INK, k) });
            if hit && !on {
                set_leader(i);
                self.play(Sfx::Click);
                self.voice.introduce();
            }
        }
        cy += hs + 38.0 + gap;
        // city / biome
        cy = self.ui.head("YOUR WORLD", "", ix, cy, iw);
        let cw = (iw - 30.0) / 4.0;
        let bh = if tall { 62.0 } else { 54.0 };
        for (i, b) in BIOMES.iter().enumerate() {
            let q = Rect::new(ix + i as f32 * (cw + 10.0), cy, cw, bh);
            let on = biome() == i;
            let (hov, hit) = self.ui.click(q);
            if on { card_hot(q, ACID) } else { card_a(q, None, if hov { 1.0 } else { 0.0 }) }
            let v = Rect::new(q.x + 6.0, q.y + 6.0, bh * 1.05, bh - 12.0);
            tiny_city(v, i);
            let fs = self.ui.fit(b.name, q.x + q.w - v.x - v.w - 16.0, 17, 12);
            self.ui.text(b.name, v.x + v.w + 10.0, q.y + bh / 2.0 + 6.0, fs, if on { lighten(ACID, 0.3) } else { INK });
            if hit && !on {
                set_biome(i);
                self.play(Sfx::Click);
            }
        }
        cy += bh + 6.0;
        let b = &BIOMES[biome()];
        let types: Vec<&str> = b.types.iter().map(|&t| GTYPES[t].name).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
        self.ui.text(&ui9::clip(&self.ui, &format!("{} Gangs here: {}.", b.desc, types.join(", ")), iw, 14), ix, cy + 13.0, 14, MUTED);
        cy += 20.0 + gap;
        // how hard
        cy = self.ui.head("HOW TOUGH", "", ix, cy, iw);
        let bw = (iw - 20.0) / 3.0;
        for (i, d) in [Diff::Easy, Diff::Normal, Diff::Hard].iter().enumerate() {
            let q = Rect::new(ix + i as f32 * (bw + 10.0), cy, bw, 48.0);
            let on = self.hud.diff == i;
            let (hov, hit) = self.ui.click(q);
            let col = [ACID, GOLD, BAD][i];
            if on { card_hot(q, col) } else { card_a(q, None, if hov { 1.0 } else { 0.0 }) }
            for k in 0..3 {
                draw_circle(q.x + 18.0 + k as f32 * 11.0, q.y + 24.0, 3.6, if k <= i { col } else { rgba(WHITE, 0.12) });
            }
            self.ui.text(d.d().name, q.x + 56.0, q.y + 21.0, 16, if on { lighten(col, 0.35) } else { INK });
            self.ui.text(&ui9::clip(&self.ui, ["Softer rivals, long quiet spells", "The way it is meant to be", "They come early and hit hard"][i], bw - 64.0, 13), q.x + 56.0, q.y + 38.0, 13, MUTED);
            if hit {
                self.hud.diff = i;
                self.play(Sfx::Click);
            }
        }
        cy += 48.0 + gap;
        let sw3 = (iw - 40.0) / 5.0;
        if self.ui.switch(Rect::new(ix, cy, sw3, 36.0), Ic::Help, "Tutorial", self.tut_on) {
            self.tut_on = !self.tut_on;
            self.play(Sfx::Click);
        }
        if self.ui.switch(Rect::new(ix + sw3 + 10.0, cy, sw3, 36.0), Ic::Chat, "Voices", self.voice.on) {
            self.voice.toggle();
            self.play(Sfx::Click);
        }
        if self.ui.switch(Rect::new(ix + (sw3 + 10.0) * 2.0, cy, sw3, 36.0), Ic::Note, "Music", self.music_on) {
            self.music_on = !self.music_on;
            self.play(Sfx::Click);
        }
                if self.ui.button(Rect::new(ix + (sw3 + 10.0) * 3.0, cy, sw3, 36.0), &format!("Graphics: {}", crate::low::name()), true, ACID) {
            self.set_graphics(crate::low::next());
            self.play(Sfx::Click);
        }
        if self.ui.button(Rect::new(ix + (sw3 + 10.0) * 4.0, cy, sw3, 36.0), "Display (F4)", true, ACID) {
            self.open_display();
            self.play(Sfx::Click);
        }
        cy += 36.0 + gap;
        // go
        let by = (r.y + r.h - 50.0 - 34.0).max(cy);
        let slots = self.hud.slots.get_or_insert_with(save::peek_all).clone();
        crate::neon::tell(&l.u.name.to_uppercase(), slots.iter().find_map(|s| s.1.as_ref().ok()).map(|m| m.cash));
        let good: Vec<(save::Slot, save::Meta)> = slots.iter().filter_map(|(k, m)| Some((*k, m.clone().ok()?))).collect();
        let gw = iw - 316.0;
        let mut note = None;
        let mut go_on = None;
        let start = match good.first() {
            Some((k, m)) => {
                let who = LEADERS[m.leader.min(LEADERS.len() - 1)].kind;
                let what = if *k == save::Slot::Auto { "Autosave" } else { "Saved game" };
                note = Some((format!("{what}: {}, {}, day {}, {}", who, BIOMES[m.biome.min(BIOMES.len() - 1)].name, day_time(m.t).1, ui7::fmt_k(m.cash)), INK));
                // the newest is the one to go on with; the other gets a smaller button
                let wide = if good.len() > 1 { 0.4 } else { 0.6 };
                if self.ui.primary(Rect::new(ix, by, gw * wide - 6.0, 50.0), "CONTINUE", ACID) {
                    go_on = Some(*k);
                }
                let mut bx = ix + gw * wide + 6.0;
                if let Some((k, _)) = good.get(1) {
                    if self.ui.button(Rect::new(bx, by, gw * 0.3 - 6.0, 50.0), if *k == save::Slot::Auto { "Autosave" } else { "My last save" }, true, ACID) {
                        go_on = Some(*k);
                    }
                    bx += gw * 0.3;
                }
                self.ui.button(Rect::new(bx, by, ix + gw - bx, 50.0), "New game", true, ACID)
            }
            _ => {
                if let Some((_, Err(e))) = slots.first() {
                    note = Some((e.to_string(), BAD));
                }
                self.ui.primary(Rect::new(ix, by, gw, 50.0), "START THE GAME", ACID)
            }
        };
        if self.ui.button(Rect::new(ix + iw - 304.0, by, if WEB { 304.0 } else { 147.0 }, 50.0), "Keyboard (F1)", true, rgba(ACID, 0.3)) || is_key_pressed(KeyCode::F1) {
            self.help = !self.help;
            self.ui.pressed = false;
        }
        if !WEB && self.ui.button(Rect::new(ix + iw - 147.0, by, 147.0, 50.0), "Leave the game", true, rgba(BAD, 0.3)) {
            macroquad::miniquad::window::quit();
        }
        let (s, col) = note.unwrap_or(("Leaders, gangs and cities are made up. No story: just you, the city and everyone in your way. Music is synthesized by the game.".into(), DIM));
        self.ui.text(&ui9::clip(&self.ui, &s, iw, 13), ix, r.y + r.h - 12.0, 13, col);
        if self.help {
            self.draw_help();
            if self.ui.pressed || is_key_pressed(KeyCode::Escape) {
                self.help = false;
            }
            return;
        }
        self.ui.draw_tip();
        if let Some(k) = go_on {
            self.play(Sfx::Done);
            self.load_slot(k);
            return;
        }
        if start {
            self.play(Sfx::Done);
            self.start_game([Diff::Easy, Diff::Normal, Diff::Hard][self.hud.diff.min(2)]);
        }
    }
    /// The neon city over the whole window, or a plain skyline on a computer that cannot draw it.
    pub fn draw_city(&mut self, dt: f32) {
        city_or_skyline(dt, 1.0);
    }
    /// The strip at the foot of the city: what to press, or what is being made ready and how far that is.
    pub fn foot(&self, label: &str, p: Option<f32>) {
        foot(&self.ui.title, &self.ui.body, label, p, self.t);
    }
    /// The loading screen while a game starts, `p` 0..1.
    pub fn draw_waking(&mut self, dt: f32, p: f32) {
        crate::theme::neon(true);
        // (at the end the city melts away and the game is there)
        let a = ((1.0 - p) / 0.25).min(1.0);
        city_or_skyline(dt, a);
        if a >= 1.0 {
            self.foot(&BIOMES[biome()].name.to_uppercase(), Some(p / 0.75));
        }
    }

    // ---------- the end ----------
    pub fn draw_end(&mut self) {
        crate::theme::neon(false);
        let (sw, sh) = (screen_width(), screen_height());
        let k = self.ui.glide("end", 1.0, 5.0);
        dim(0.68 * k);
        let g = self.g.as_ref().unwrap();
        let win = g.over == 1;
        let col = if win { ACID } else { BAD };
        let (w, h) = (820.0f32.min(sw - 40.0), 420.0);
        let r = Rect::new(((sw - w) / 2.0).round(), ((sh - h) / 2.0).round(), w, h);
        halo(r, RAD, 40.0, rgba(col, 0.12 * k));
        panel(r);
        let pw = 232.0;
        portraits::portrait(Face::Leader(leader()), r.x + 20.0, r.y + 20.0, pw, self.t, false, 1.0);
        self.ui.title(&ldr().u.name.to_uppercase(), r.x + 20.0, r.y + 342.0, self.ui.fit_title(&ldr().u.name.to_uppercase(), pw, 17), ldr().col);
        self.ui.text(ldr().kind, r.x + 20.0, r.y + 362.0, 14, MUTED);
        let (x, iw) = (r.x + pw + 48.0, w - pw - 72.0);
        let head = if win { "YOU OWN THE CITY" } else { "EMPIRE BURNED" };
        self.ui.title(head, x, r.y + 56.0, self.ui.fit_title(head, iw, 34), col);
        let sub = if win { "Every gang is gone: betrayed, bought out or burned down. The whole map is yours." } else { "Your Compound fell. Somebody else runs the city tonight." };
        let mut y = self.ui.wrap(sub, x, r.y + 88.0, iw, 17, INK) + 8.0;
        let s = &g.st;
        let (_, day) = day_time(g.t);
        let tiles = [(Ic::Sun, "Time", format!("{} min, day {}", (g.t / 60.0) as i32, day)), (Ic::Cash, "Earned", ui7::fmt_k(g.earned)), (Ic::Crew, "Crew trained", s.trained.to_string()), (Ic::Swords, "Enemies dropped", s.kills.to_string()), (Ic::Bag, "Cash raided", fmt_cash(s.raided as f32)), (Ic::Home, "Built / lost", format!("{} / {}", s.built, s.lost))];
        let tw = (iw - 10.0) / 2.0;
        for (i, (ic, n, v)) in tiles.iter().enumerate() {
            let b = Rect::new(x + (i % 2) as f32 * (tw + 10.0), y + (i / 2) as f32 * 60.0, tw, 52.0);
            card(b, None);
            icon(*ic, b.x + 24.0, b.y + 26.0, 20.0, col);
            self.ui.text(n, b.x + 46.0, b.y + 20.0, 13, MUTED);
            self.ui.text(v, b.x + 46.0, b.y + 40.0, 17, INK);
        }
        y = r.y + h - 66.0;
        // a saved game to go back to
        let slots: Vec<save::Slot> = self.hud.slots.get_or_insert_with(save::peek_all).iter().filter(|s| s.1.is_ok()).map(|s| s.0).collect();
        let n = slots.len() as f32;
        let bw = (iw - 10.0 * n) / (n + 1.0);
        if self.ui.primary(Rect::new(x, y, bw, 46.0), "PLAY AGAIN", col) {
            self.to_menu();
        }
        for (i, k) in slots.into_iter().enumerate() {
            if self.ui.button(Rect::new(x + (bw + 10.0) * (i + 1) as f32, y, bw, 46.0), if k == save::Slot::Auto { "Load autosave" } else { "Load my last save" }, true, ACID) {
                self.load_slot(k);
                return;
            }
        }
    }

    /// The words of a spoken line that has no dialogue box, low on the map.
    pub fn draw_subtitle(&mut self) {
        let Some((who, col, say)) = self.voice.subtitle() else { return };
        let room = self.talk_rect(150.0);
        let nw = self.ui.measure_title(&who, 15) + 12.0;
        let w = nw + self.ui.measure(say, 17) + 34.0;
        let x = (room.x + (room.w - w).max(0.0) / 2.0).round();
        let y = if self.talk_open().is_some() { room.y - 62.0 } else { screen_height() - if touch::on() { 104.0 } else { 48.0 } };
        glass(Rect::new(x, y, w, 34.0), 9.0, 1.0);
        fill(Rect::new(x + 6.0, y + 8.0, 3.0, 18.0), 1.5, col, col);
        self.ui.title(&who, x + 18.0, y + 22.5, 15, col);
        self.ui.text(say, x + 18.0 + nw, y + 23.0, 17, INK);
    }
}

/// A tiny view of world `i` for its card in the menu.
pub fn tiny_city(v: Rect, i: usize) {
    // (sky, horizon, sun, houses: the light the neon city gets there)
    const LOOK: [[u32; 4]; 4] = [[0x3a18b0, 0xff7a3a, 0xff3fa0, 0x2a1470], [0x8a1450, 0xffa030, 0xff4a2a, 0x4a1238], [0x0c1a78, 0x2a9ae8, 0xe8f6ff, 0x101850], [0x084a60, 0x5ce08a, 0xfff6a8, 0x083040]];
    let p = LOOK[i].map(c);
    fill(v, 5.0, p[0], p[1]);
    clip_on(v);
    draw_circle(v.x + v.w * 0.6, v.y + v.h * 0.46, v.h * 0.27, p[2]);
    for (k, (bx, bw, top)) in [(0.0, 0.2, 0.42), (0.2, 0.17, 0.66), (0.37, 0.2, 0.52), (0.57, 0.22, 0.74), (0.79, 0.21, 0.36)].into_iter().enumerate() {
        let b = Rect::new(v.x + v.w * bx, v.y + v.h * top, v.w * bw, v.h * (1.0 - top));
        draw_rectangle(b.x, b.y, b.w, b.h, p[3]);
        draw_rectangle(b.x, b.y, b.w, 1.5, if k % 2 == 0 { PINK } else { CYAN });
        for q in 0..6 {
            let (wx, wy) = (b.x + b.w * if q % 2 == 0 { 0.24 } else { 0.62 }, b.y + 5.0 + (q / 2) as f32 * 6.0);
            if hsh(q, k as i32, 9) > 0.35 {
                draw_rectangle(wx, wy, 2.4, 3.0, c(0xffd070));
            }
        }
    }
    clip_off();
    edge(v, 5.0, 1.0, rgba(BLACK, 0.4));
}
fn city_or_skyline(dt: f32, a: f32) {
    if crate::neon::draw(dt, a) || a < 1.0 {
        return;
    }
    let (sw, sh) = (screen_width(), screen_height());
    let sky = [[0x140a4a, 0xb01ca0], [0x2a0a3a, 0xff4a1c], [0x040828, 0x2a2ab8], [0x04102c, 0x0ea07c]][biome()];
    vfade(0.0, 0.0, sw, sh, c(sky[0]), c(sky[1]));
    for k in 0..2 {
        let (mut x, mut i) = (-20.0, 0);
        while x < sw {
            let (bw, bh) = (34.0 + 50.0 * hsh(i, k, 71), sh * (0.12 + 0.3 * hsh(i, k, 72)) * (1.3 - 0.4 * k as f32));
            draw_rectangle(x, sh - bh, bw, bh, darken(c(sky[0]), 0.35 + 0.3 * k as f32));
            draw_rectangle(x, sh - bh, bw, 2.0, if (i + k) % 2 == 0 { PINK } else { CYAN });
            x += bw + 4.0;
            i += 1;
        }
    }
}
fn foot(title: &Font, body: &Font, label: &str, p: Option<f32>, t: f32) {
    let (sw, sh) = (screen_width(), screen_height());
    let (w, h) = (if p.is_some() { 420.0 } else { 300.0 }, 46.0);
    let r = Rect::new(((sw - w) / 2.0).round(), (sh - h - touch::safe()[3].max(14.0)).round(), w, h);
    let beat = 0.5 + 0.5 * (t * 2.6).sin();
    halo(r, h / 2.0, 20.0, rgba(PINK, if p.is_some() { 0.18 } else { 0.12 + 0.2 * beat }));
    glass(r, h / 2.0, 1.0);
    let line = |font: &Font, s: &str, size: u16, y: f32, col: Color| {
        let tw = measure_text(s, Some(font), size, 1.0).width;
        draw_text_ex(s, (r.x + (w - tw) / 2.0).round(), y.round(), TextParams { font: Some(font), font_size: size, color: col, ..Default::default() });
    };
    match p {
        Some(p) => {
            line(body, label, 16, r.y + 20.0, INK);
            neon_bar(Rect::new(r.x + 26.0, r.y + 28.0, w - 52.0, 7.0), p);
        }
        None => line(title, label, 20, r.y + 30.0, mix(c(0xb9f5ff), WHITE, beat)),
    }
}

// ---------- the start of the program ----------
/// What the loading screen says while each part of the sound is worked out. Not all of it is true.
const DOING: [&str; 10] = ["Tuning the slap bass...", "Feeding Beaker the cat...", "Polishing the crown...", "Teaching Skeeter to whistle...", "Warming up the saxophone...", "Bribing the traffic lights...", "Plugging in the Ferris wheel...", "Hiding the good beakers...", "Asking the raccoon to give the sandwich back...", "Mixing the soundtrack..."];
/// The loading screen before there is a menu: `p` 0..1 of the way.
pub fn draw_loading(title: &Font, body: &Font, p: f32, dt: f32) {
    crate::theme::neon(true);
    touch::measure_screen();
    clear_background(BLACK);
    city_or_skyline(dt, 1.0);
    // (in a browser the page has filled the first half of the bar)
    let q = if WEB { 0.5 + p * 0.5 } else { p };
    foot(title, body, DOING[((p * DOING.len() as f32) as usize).min(DOING.len() - 1)], Some(q), get_time() as f32);
    #[cfg(target_arch = "wasm32")]
    if p > 0.0 {
        web::shown();
    }
}

/// LL_CITY: pictures of the neon city in every world (LL_CITY is the second it is at), and of all that is shown in front of it.
pub async fn city_shots(app: &mut App, shot: &str) {
    crate::neon::shots(shot).await;
    for b in 0..4 {
        set_biome(b);
        let all = ["title", "menu", "hover", "help", "display", "waking"];
        for nm in if b == 0 { &all[..] } else { &all[1..2] } {
            app.ui.mouse = vec2(-50.0, -50.0);
            for k in 0..3 {
                clear_background(BLACK);
                if *nm == "waking" {
                    app.draw_waking(1.0, 0.6);
                } else {
                    app.draw_city(1.0);
                }
                app.help = *nm == "help";
                match *nm {
                    "title" => app.draw_title(),
                    "display" => {
                        app.open_display();
                        if touch::on() { app.phone_display() } else { app.draw_display() }
                    }
                    "waking" => {}
                    _ => {
                        if *nm == "hover" {
                            app.ui.mouse = vec2(screen_width() * 0.62, screen_height() * 0.52);
                        }
                        app.draw_menu();
                    }
                }
                if k == 2 {
                    get_screen_data().export_png(&format!("{shot}_{nm}{b}.png"));
                }
                next_frame().await;
            }
            (app.hud.display, app.help) = (None, false);
        }
    }
}

/// Pictures of the screens for LL_UI, with the time the interface takes.
pub async fn shots(app: &mut App, shot: &str) {
    app.state = State::Play;
    let snap = |app: &mut App, nm: &str| {
        for _ in 0..2 {
            if touch::on() {
                let m = app.ui.mouse;
                app.touch_tick();
                app.ui.mouse = m;
            }
            clear_background(BLACK);
            app.draw_world();
            app.ui.pressed = false;
            app.draw_land();
            app.draw_hud();
            app.tch.frame_done();
        }
        get_screen_data().export_png(&format!("{shot}_ui_{nm}.png"));
    };
    let away = vec2(-50.0, -50.0);
    let home = HOMES[0];
    app.panel = None;
    app.sel.clear();
    app.ui.mouse = away;
    {
        let g = app.g.as_mut().unwrap();
        g.decision = None;
        g.toasts.clear();
        g.t = 720.0 + 300.0;
        g.toast("Bought the block for $1,200 and started building.", false);
        g.toast("Not enough cash.", true);
        g.toasts.iter_mut().for_each(|t| t.2 = 1.0);
    }
    (app.cx, app.cy, app.z) = (home.0, home.1, 1.0);
    snap(app, "game");
    app.g.as_mut().unwrap().toasts.clear();
    app.hud.banner = Some((1, 2.0));
    snap(app, "banner");
    app.hud.banner = None;
    app.ui.mouse = vec2(200.0, 28.0);
    snap(app, "tip");
    app.ui.mouse = vec2(screen_width() - 220.0, top_h() + 110.0);
    snap(app, "build");
    app.ui.mouse = away;
    app.paused = true;
    snap(app, "pause");
    app.paused = false;
    // the full map: as explored so far, then all of it with the mouse on a block
    app.hud.map = true;
    app.ui.mouse = vec2(screen_width() * 0.36, screen_height() * 0.42);
    snap(app, "map");
    app.hud.map_z = 3.0;
    app.hud.map_at = home;
    snap(app, "map_zoom");
    app.hud.map = false;
    {
        let g = app.g.as_mut().unwrap();
        g.explored.iter_mut().for_each(|e| *e = 0);
        g.compute_fog();
    }
    app.hud.map_z = 1.0;
    app.hud.map = true;
    app.hud.holds_t = -9.0;
    snap(app, "map_fog");
    app.hud.map = false;
    app.mode = Mode::Land;
    app.g.as_mut().unwrap().explored.iter_mut().for_each(|e| *e = 1);
    app.hud.holds_t = -9.0;
    let spot = app.g.as_ref().and_then(|g| (0..LN * LN).find(|i| g.can_buy_land(i % LN, i / LN).is_ok()));
    if let Some(i) = spot {
        (app.cx, app.cy) = (((i % LN) as f32 + 1.0) * ROAD, ((i / LN) as f32 + 0.9) * ROAD);
    }
    for (nm, z) in [("land", 0.7), ("land_far", 0.36)] {
        app.z = z;
        app.ui.mouse = vec2(screen_width() * 0.36, screen_height() * 0.46);
        snap(app, nm);
    }
    app.mode = Mode::None;
    app.ui.mouse = away;
    (app.cx, app.cy, app.z) = (home.0, home.1, 1.0);
    for (nm, k) in [("hq", BT::Hq), ("lab", BT::Lab(0)), ("crew", BT::Crew), ("mixer", BT::Mixer), ("front", BT::Front(0))] {
        let id = app.g.as_ref().unwrap().ents.iter().find(|e| e.f == 0 && (e.is(k) || (nm == "front" && matches!(e.bt(), Some(BT::Front(_)))))).map(|e| e.id);
        app.sel = id.into_iter().collect();
        snap(app, &format!("sel_{nm}"));
    }
    app.sel = app.g.as_ref().unwrap().ents.iter().filter(|e| e.ut() == Some(UT::Chem) && e.f == 0).map(|e| e.id).collect();
    snap(app, "sel_boss");
    app.sel = app.g.as_ref().unwrap().ents.iter().filter(|e| e.f == 0 && !e.is_b()).map(|e| e.id).collect();
    snap(app, "sel_group");
    app.sel.clear();
    for i in 0..empire::EMP_TABS.len() {
        app.panel = Some(i);
        snap(app, &format!("emp{i:02}"));
    }
    app.panel = None;
    if touch::on() {
        phone::shots(app, &snap);
    }
    for nm in ["waking", "end", "menu"] {
        clear_background(BLACK);
        match nm {
            "waking" => app.draw_waking(1.0, 0.6),
            "end" => {
                app.draw_world();
                app.draw_hud();
                app.roomy("end", 850.0, 440.0, |a| a.draw_end());
            }
            _ => {
                app.draw_city(1.0);
                app.draw_menu();
            }
        }
        get_screen_data().export_png(&format!("{shot}_ui_{nm}.png"));
    }
    next_frame().await;
    for (nm, panel, map) in [("play", None, false), ("clients", Some(20), false), ("research", Some(7), false), ("map", None, true)] {
        (app.panel, app.hud.map) = (panel, map);
        let mut ms = 0.0;
        for _ in 0..40 {
            clear_background(BLACK);
            app.draw_world();
            let t0 = get_time();
            app.draw_hud();
            ms += (get_time() - t0) * 1000.0 / 40.0;
            next_frame().await;
        }
        eprintln!("interface time, {nm}: {ms:.2} ms");
    }
    neon::sleep();
    // the real frame loop: the menu, the loading screen of a new game, the game, a panel opening, back to the menu
    app.ui.kit.still = false;
    app.to_menu();
    app.title = false;
    for (nm, secs) in [("live_menu", 3.0), ("live_start", 0.5), ("live_game", 4.0), ("live_panel", 1.0), ("live_quit", 0.5)] {
        match nm {
            "live_start" => app.start_game(Diff::Normal),
            "live_game" => app.tut = None,
            "live_panel" => app.panel = Some(0),
            "live_quit" => app.to_menu(),
            _ => {}
        }
        let (t0, mut n, mut worst) = (get_time(), 0, 0.0f64);
        while get_time() - t0 < secs {
            let t1 = get_time();
            app.frame();
            worst = worst.max(get_time() - t1);
            n += 1;
            next_frame().await;
        }
        app.frame();
        get_screen_data().export_png(&format!("{shot}_ui_{nm}.png"));
        eprintln!("{nm}: {n} frames in {secs} s, slowest {:.0} ms", worst * 1000.0);
    }
    eprintln!("ui pictures ok");
}