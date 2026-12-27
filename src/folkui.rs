//! Screens for the people of the map: the talk card, the Clients tab and the labels over heads.
use super::*;
use crate::areas::{self, AREAS, CITY_N};
use crate::folk::{self, Npc, St, LOYAL, MOODS};
use crate::ui7::{bar, epic_frame, fmt_k};
use crate::ui9::clip;

const GOLD: Color = Color::new(1.0, 0.78, 0.24, 1.0);
const BLUE: Color = Color::new(0.5, 0.85, 1.0, 1.0);

thread_local! {
    /// the area the Clients tab is showing, or everyone
    static FILTER: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

/// One colour per area, the same everywhere in the interface.
pub fn area_col(a: usize) -> Color {
    const CITY: [u32; CITY_N] = [0x8fb4ff, 0xff6ad8, 0xff7a5a, 0xe0b070, 0x7ad88a, 0xaab4c0, 0x5ac0e8, 0xa8d070, 0xf0e090, 0xd88a6a];
    if a < CITY_N { c(CITY[a]) } else { lighten(crate::land::map_color(AREAS[a].at.0 * ROAD, AREAS[a].at.1 * ROAD), 0.35) }
}
fn st_col(n: &Npc) -> Color {
    match n.st {
        St::Loyal => ACID,
        St::Client => GOLD,
        St::Burned | St::Gone => BAD,
        _ => c(0xc8d2dc),
    }
}
/// What the player knows about the risk: a word and its colour.
fn risk(n: &Npc) -> (&'static str, Color) {
    if !n.checked {
        ("Not looked into", MUTED)
    } else if n.cop {
        ("UNDERCOVER COP", BAD)
    } else {
        ("Clean", ACID)
    }
}
/// A flat little face for lists.
fn mini_face(n: &Npc, x: f32, y: f32, s: f32, back: Color) {
    let k = s / 34.0;
    let l = &n.look;
    draw_rectangle(x, y, s, s, darken(back, 0.55));
    draw_rectangle(x + 5.0 * k, y + 25.0 * k, 24.0 * k, 9.0 * k, l.shirt);
    draw_rectangle(x + 9.0 * k, y + 8.0 * k, 16.0 * k, 17.0 * k, l.skin);
    let hat = match l.hat {
        1 | 4 => darken(l.shirt, 0.15),
        2 | 11 => c(0xe0c070),
        3 => c(0xf0b020),
        5 => c(0xf2efe6),
        6 => c(0x1c1c22),
        9 | 10 => c(0x7a4a26),
        _ => l.hair,
    };
    draw_rectangle(x + 8.0 * k, y + 4.0 * k, 18.0 * k, 6.0 * k, hat);
    if matches!(l.hat, 2 | 6 | 9 | 10 | 11) {
        draw_rectangle(x + 4.0 * k, y + 8.0 * k, 26.0 * k, 2.4 * k, hat);
    }
    for e in [12.5, 19.0] {
        draw_rectangle(x + e * k, y + 13.5 * k, 2.6 * k, 4.0 * k, c(0x17130f));
    }
    draw_rectangle(x + 13.5 * k, y + 20.5 * k, 7.0 * k, 1.6 * k, c(0x17130f));
}
fn chip(ui: &Ui, s: &str, x: f32, y: f32, col: Color) -> f32 {
    let w = ui.measure(s, 13) + 14.0;
    theme::fill(Rect::new(x, y, w, 20.0), 9.0, rgba(col, 0.2), rgba(col, 0.12));
    theme::edge(Rect::new(x, y, w, 20.0), 9.0, 1.0, rgba(col, 0.55));
    ui.text(s, x + 7.0, y + 14.5, 13, col);
    w + 6.0
}
/// Lines a wrapped text will take.
fn lines(ui: &Ui, s: &str, w: f32, size: u16) -> usize {
    let (mut n, mut line) = (1, String::new());
    for word in s.split(' ') {
        let trial = if line.is_empty() { word.to_string() } else { format!("{} {}", line, word) };
        if !line.is_empty() && ui.measure(&trial, size) > w {
            n += 1;
            line = word.to_string();
        } else {
            line = trial;
        }
    }
    n
}
fn heart(x: f32, y: f32, r: f32, col: Color) {
    draw_circle(x - r * 0.5, y, r * 0.62, col);
    draw_circle(x + r * 0.5, y, r * 0.62, col);
    draw_triangle(vec2(x - r * 1.08, y + r * 0.2), vec2(x + r * 1.08, y + r * 0.2), vec2(x, y + r * 1.35), col);
}

impl App {
    /// Move the camera to someone and close the panel.
    fn locate(&mut self, i: usize) {
        let Some(n) = self.g.as_ref().and_then(|g| g.folk.people.get(i)) else { return };
        (self.cx, self.cy) = (n.x, n.y);
        self.z = self.z.max(1.3);
        self.panel = None;
        self.clamp_cam();
    }

    /// The Clients tab of the Empire panel.
    pub(crate) fn emp_clients(&mut self, b: Rect) {
        let filter = FILTER.get();
        let (mut talk, mut find, mut pick) = (None, None, None);
        {
            let ui = &mut self.ui;
            let g = self.g.as_ref().unwrap();
            let (x, mut y, w) = (b.x, b.y + 4.0, b.w);
            let people = &g.folk.people;
            let met = people.iter().filter(|n| n.met && n.here()).count();
            let areas_met = g.folk.met_areas.iter().filter(|m| **m).count();
            let mut hx = x;
            for (n, what, col) in [(g.n_clients(), "clients", ACID), (met, "people met", GOLD), (areas_met, "areas reached", BLUE), (g.folk.displaced as usize, "had to move", MUTED)] {
                hx += ui.title(&n.to_string(), hx, y + 18.0, 20, col) + 6.0;
                hx += ui.text(what, hx, y + 17.0, 15, MUTED) + 22.0;
            }
            y += 32.0;
            // districts: where you have been, and how many people there you know
            ui.text("CITY DISTRICTS  (own land within two blocks of someone's home to meet them)", x, y + 12.0, 14, MUTED);
            if filter.is_some() && ui.button(Rect::new(x + w - 110.0, y - 4.0, 104.0, 22.0), "Show all", true, BLUE) {
                pick = Some(None);
            }
            y += 20.0;
            let per = 5;
            let cw = w / per as f32;
            let mut show: Vec<usize> = (0..CITY_N).collect();
            show.extend((CITY_N..AREAS.len()).filter(|&a| g.folk.met_areas[a] && g.area_people(a).1 > 0));
            for (k, &a) in show.iter().enumerate() {
                let r = Rect::new(x + (k % per) as f32 * cw, y + (k / per) as f32 * 42.0, cw - 6.0, 37.0);
                let open = g.folk.met_areas[a];
                let on = filter == Some(a);
                let hov = ui.hover(r) && open;
                let col = if open { area_col(a) } else { c(0x4a545e) };
                theme::card_a(r, Some(col), if on { 1.0 } else if hov { 0.6 } else { 0.0 });
                if on {
                    theme::edge(r, theme::RAD_S, 1.5, col);
                }
                ui.text(&clip(ui, AREAS[a].name, r.w - 16.0, 15), r.x + 11.0, r.y + 16.0, 15, if open { INK } else { MUTED });
                let (m, all) = g.area_people(a);
                let s = if open { format!("met {} of {}", m, all) } else { "not reached yet".to_string() };
                ui.text(&s, r.x + 11.0, r.y + 31.0, 13, if open { rgba(col, 0.9) } else { rgba(MUTED, 0.7) });
                if hov && ui.pressed {
                    ui.pressed = false;
                    pick = Some(if on { None } else { Some(a) });
                }
            }
            y += ((show.len() + per - 1) / per) as f32 * 42.0 + 8.0;
            let here = |n: &Npc| filter.map(|a| n.area as usize == a).unwrap_or(true);
            // clients: whoever wants something now first, then by trust
            let mut mine: Vec<usize> = (0..people.len()).filter(|&i| people[i].client() && here(&people[i])).collect();
            mine.sort_by(|&a, &b| (g.offer_of(b).is_some(), people[b].trust).partial_cmp(&(g.offer_of(a).is_some(), people[a].trust)).unwrap());
            ui.text(&format!("YOUR CLIENTS{}", filter.map(|a| format!(" IN {}", AREAS[a].name.to_uppercase())).unwrap_or_default()), x, y + 12.0, 14, MUTED);
            y += 20.0;
            if mine.is_empty() {
                ui.text("Nobody yet. Click people with a ? on the map, or buy land closer to town.", x, y + 14.0, 16, INK);
                y += 26.0;
            }
            for &i in &mine {
                let n = &people[i];
                let col = area_col(n.area as usize);
                let row = Rect::new(x, y, w, 50.0);
                theme::card_a(row, Some(st_col(n)), if ui.hover(row) { 0.5 } else { 0.0 });
                mini_face(n, x + 11.0, y + 7.0, 36.0, col);
                let tx = x + 56.0;
                let nw = ui.text(&n.name, tx, y + 19.0, 17, INK);
                if n.st == St::Loyal {
                    heart(tx + nw + 14.0, y + 11.0, 5.0, c(0xff6a8a));
                }
                if n.vip {
                    ui.text("VIP", tx + nw + 8.0, y + 19.0, 14, GOLD);
                }
                ui.text(&clip(ui, &format!("{}, {}", n.job, n.place()), 250.0, 14), tx, y + 38.0, 14, rgba(col, 0.95));
                // trust
                let bx = x + 316.0;
                ui.text(&format!("Trust {}", n.trust as i32), bx, y + 18.0, 13, MUTED);
                bar(bx, y + 25.0, 74.0, n.trust / 100.0, if n.trust >= LOYAL { ACID } else { GOLD });
                let (rs, rc) = risk(n);
                ui.text(&clip(ui, rs, 92.0, 12), bx, y + 44.0, 12, rc);
                // what they want
                let ox = x + 414.0;
                let room = (w - 414.0 - 176.0).max(60.0);
                if let Some(k) = g.offer_of(i) {
                    let d = &g.offers[k];
                    draw_rectangle(ox, y + 9.0, 10.0, 10.0, prod_color(d.lab));
                    ui.text(&clip(ui, &format!("{} {}", d.qty as i32, prod_name(d.lab)), room - 16.0, 15), ox + 15.0, y + 19.0, 15, INK);
                    let s = format!("{}  ends {}s  {}", fmt_k(d.pay), d.life as i32, folk::DEAL_KINDS[d.kind.min(5) as usize]);
                    ui.text(&clip(ui, &s, room, 14), ox, y + 38.0, 14, GOLD);
                } else if g.active.iter().any(|d| d.npc == Some(i as u16)) {
                    ui.text("Deal running", ox, y + 19.0, 15, ACID);
                    ui.text(&clip(ui, n.reason().0, room, 14), ox, y + 38.0, 14, MUTED);
                } else {
                    ui.text(&clip(ui, n.reason().0, room, 15), ox, y + 19.0, 15, INK);
                    let s = if n.told { format!("Likes {}", prod_name(n.fav)) } else { format!("{} deals so far", n.deals) };
                    ui.text(&clip(ui, &s, room, 14), ox, y + 38.0, 14, MUTED);
                }
                if ui.button(Rect::new(x + w - 168.0, y + 10.0, 78.0, 30.0), "Talk", true, ACID) {
                    talk = Some(i);
                }
                if ui.button(Rect::new(x + w - 86.0, y + 10.0, 80.0, 30.0), "Locate", true, BLUE) {
                    find = Some(i);
                }
                y += 54.0;
            }
            // everyone else you could talk to
            let mut new: Vec<usize> = (0..people.len()).filter(|&i| !people[i].client() && people[i].st != St::Burned && g.can_meet(i) && here(&people[i])).collect();
            new.sort_by_key(|&i| (!people[i].intro, people[i].area, people[i].home));
            y += 8.0;
            ui.text(&format!("PEOPLE YOU CAN MEET  ({})", new.len()), x, y + 12.0, 14, MUTED);
            y += 20.0;
            if new.is_empty() {
                ui.text(if filter.is_some() { "Nobody new here." } else { "Nobody new nearby. Buy land next to where people live." }, x, y + 14.0, 15, INK);
                y += 24.0;
            }
            for &i in &new {
                let n = &people[i];
                let col = area_col(n.area as usize);
                let row = Rect::new(x, y, w, 34.0);
                theme::card_a(row, Some(col), if ui.hover(row) { 0.5 } else { 0.0 });
                mini_face(n, x + 9.0, y + 4.0, 26.0, col);
                ui.text(&clip(ui, &n.name, 160.0, 15), x + 44.0, y + 22.0, 15, INK);
                ui.text(&clip(ui, &format!("{}, {}", n.job, n.place()), 250.0, 14), x + 212.0, y + 22.0, 14, rgba(col, 0.95));
                let (s, sc) = if n.checked { risk(n) } else if n.intro && !n.near { ("Introduced", BLUE) } else { (n.st.name(), MUTED) };
                ui.text(&clip(ui, s, (w - 474.0 - 172.0).max(40.0), 14), x + 474.0, y + 22.0, 14, sc);
                if ui.button(Rect::new(x + w - 168.0, y + 4.0, 78.0, 26.0), "Talk", true, GOLD) {
                    talk = Some(i);
                }
                if ui.button(Rect::new(x + w - 86.0, y + 4.0, 80.0, 26.0), "Locate", true, BLUE) {
                    find = Some(i);
                }
                y += 38.0;
            }
            ui.text("", x, y, 14, MUTED);
        }
        if let Some(f) = pick {
            FILTER.set(f);
            self.emp_scroll = 0;
            self.play(Sfx::Click);
        }
        if let Some(i) = find {
            self.locate(i);
            self.play(Sfx::Click);
        } else if let Some(i) = talk {
            self.g.as_mut().unwrap().talk_to(i);
            self.play(Sfx::Click);
        }
    }

    /// The card shown while you talk to someone (`Decision` with tag 2). The world is paused.
    pub(crate) fn draw_talk(&mut self, d: &crate::game::Decision) {
        let (sw, sh, t) = (screen_width(), screen_height(), self.t);
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, 0.5));
        let Some((id, n)) = self.g.as_ref().and_then(|g| g.folk.talk.and_then(|i| g.folk.people.get(i as usize).map(|n| (i, n.clone())))) else {
            // whoever it was is gone: close the card
            if let Some(g) = self.g.as_mut() {
                g.decision = None;
            }
            return;
        };
        let accent = area_col(n.area as usize);
        let key = format!("{}{}", d.title, d.body);
        if self.haggle_seen != Some((key.clone(), d.result.is_some())) {
            self.haggle_seen = Some((key, d.result.is_some()));
            self.haggle_age = 0.0;
        }
        self.haggle_age += get_frame_time().min(0.05);
        let haggling = d.opts.iter().flat_map(|o| &o.outs).flat_map(|o| &o.effs).any(|e| matches!(e, Eff::Deal(..)));
        // size the card to what is on it
        let w = 860.0f32.min(sw - 30.0);
        let pic = (w * 0.32).clamp(150.0, 270.0);
        let tw = w - pic - 48.0;
        let mut parts = d.result.as_ref().map(|r| r.0.split("  ").map(|s| s.to_string()).collect::<Vec<_>>()).unwrap_or_default();
        let text = if parts.is_empty() { d.body.clone() } else { parts.remove(0) };
        let text_h = lines(&self.ui, &text, tw, 18) as f32 * 22.5;
        let opts_h = if d.result.is_some() { 62.0 + parts.len() as f32 * 20.0 } else { d.opts.len() as f32 * 40.0 };
        let h = (132.0 + text_h + 14.0 + opts_h + 12.0).max(340.0);
        let r = Rect::new((sw - w) / 2.0, ((sh - h) / 2.0).max(if touch::on() { 8.0 } else { top_h() + 8.0 }), w, h);
        epic_frame(r, accent, t);

        // the person, in front of where they live
        let p = Rect::new(r.x + 12.0, r.y + 12.0, pic, h - 24.0);
        for i in 0..10 {
            let k = i as f32 / 10.0;
            draw_rectangle(p.x, p.y + p.h * k, p.w, p.h / 10.0 + 1.0, darken(accent, 0.72 - 0.34 * k));
        }
        let city = areas::is_city(n.home.0, n.home.1);
        for i in 0..7 {
            let q = hsh(n.area as i32, i, 91);
            let bw = p.w / 7.0;
            let bh = if city { p.h * (0.25 + 0.4 * q) } else { p.h * (0.1 + 0.1 * q) };
            draw_rectangle(p.x + i as f32 * bw, p.y + p.h - bh, bw + 1.0, bh, darken(accent, 0.62 + 0.1 * q));
            if city {
                for j in 0..(bh / 22.0) as i32 {
                    if hsh(i, j, 92) < 0.45 {
                        draw_rectangle(p.x + (i as f32 + 0.3) * bw, p.y + p.h - bh + 10.0 + j as f32 * 22.0, bw * 0.4, 8.0, rgba(c(0xffe0a0), 0.35));
                    }
                }
            }
        }
        // a live brick figure, cut off at the knees by the frame
        let s = p.w * 1.02;
        let talking = self.haggle_age * 60.0 < text.len() as f32;
        let nod = if talking { (t * 9.0).sin() * 0.5 } else { (t * 2.0).sin() * 0.2 };
        blocky::show(p.x + (p.w - s) / 2.0, p.y + p.h - s, s, 1.0, 40.0, 24.5, 0.12, |m| {
            let q = blocky::yaw(&blocky::at(0.0, 0.0, nod.max(0.0)), 1.3 + (t * 0.7).sin() * 0.08);
            folk::person(m, &q, &n.look, (t * 1.3).sin() * 0.06, None, false, 2);
        });
        draw_rectangle_lines(p.x, p.y, p.w, p.h, 2.0, rgba(accent, 0.7));
        // trust, along the bottom of the picture
        draw_rectangle(p.x, p.y + p.h - 34.0, p.w, 34.0, Color::new(0.02, 0.03, 0.04, 0.82));
        let tc = if n.trust >= LOYAL { ACID } else if n.trust >= 30.0 { GOLD } else { c(0xffb3ba) };
        heart(p.x + 16.0, p.y + p.h - 19.0, 6.0, c(0xff6a8a));
        bar(p.x + 32.0, p.y + p.h - 20.0, p.w - 78.0, n.trust / 100.0, tc);
        self.ui.text(&format!("{}", n.trust as i32), p.x + p.w - 36.0, p.y + p.h - 12.0, 15, tc);

        // who they are
        let tx = p.x + p.w + 18.0;
        let mut fs = 26u16;
        while fs > 16 && self.ui.measure_title(&n.name, fs) > tw - 110.0 {
            fs -= 2;
        }
        self.ui.title(&n.name, tx, r.y + 40.0, fs, accent);
        let tag = if haggling { "HAGGLING" } else if n.vip { "VIP" } else { "" };
        let lw = self.ui.measure(tag, 14);
        self.ui.text(tag, r.x + w - lw - 20.0, r.y + 30.0, 14, rgba(GOLD, 0.7 + 0.3 * (t * 4.0).sin().abs()));
        self.ui.text(&clip(&self.ui, &format!("{}, {}", cap_first(n.job), n.place()), tw, 17), tx, r.y + 63.0, 17, INK);
        let mut cx = tx;
        let (rs, rc) = risk(&n);
        let mut chips = vec![(n.st.name().to_string(), st_col(&n)), (rs.to_string(), rc), (MOODS[n.mood as usize % MOODS.len()].0.to_string(), c(0xc8d2dc))];
        if n.told {
            chips.push((format!("Likes {}", prod_name(n.fav)), prod_color(n.fav)));
        }
        if n.deals > 0 {
            chips.push((format!("{} deals, {}", n.deals, fmt_k(n.spent)), GOLD));
        }
        for (s, col) in chips {
            if cx + self.ui.measure(&s, 13) + 14.0 > r.x + w - 14.0 {
                break;
            }
            cx += chip(&self.ui, &s, cx, r.y + 74.0, col);
        }
        draw_line(tx, r.y + 104.0, r.x + w - 16.0, r.y + 104.0, 1.0, rgba(accent, 0.3));

        // what they say, typed out
        let mut cut = ((self.haggle_age * 60.0) as usize).min(text.len());
        while cut > 0 && !text.is_char_boundary(cut) {
            cut -= 1;
        }
        self.ui.wrap(&text[..cut], tx, r.y + 128.0, tw, 18, INK);
        let mut y = r.y + 122.0 + text_h + 14.0;
        let mut pick = None;
        let mut again = false;
        if let Some((_, good)) = &d.result {
            let col = if *good { ACID } else { BAD };
            for s in &parts {
                self.ui.text(s, tx, y + 14.0, 17, col);
                y += 20.0;
            }
            let by = r.y + h - 52.0;
            let still = self.g.as_ref().unwrap().can_meet(id as usize) && n.st != St::Burned && !haggling;
            if still && self.ui.button(Rect::new(tx, by, 150.0, 36.0), "Keep talking", true, accent) {
                again = true;
            }
            if self.ui.button(Rect::new(r.x + w - 192.0, by, 174.0, 36.0), "Continue (Space)", true, col) || is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter) {
                pick = Some(0);
            }
        } else {
            let keys = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4, KeyCode::Key5, KeyCode::Key6, KeyCode::Key7];
            y = y.max(r.y + h - opts_h - 12.0);
            for (i, o) in d.opts.iter().enumerate() {
                let br = Rect::new(tx, y, tw + 2.0, 34.0);
                let hov = self.ui.hover(br);
                theme::card_a(br, None, if hov { 1.0 } else { 0.0 });
                theme::fill(Rect::new(br.x, br.y, 28.0, br.h), theme::RAD_S, rgba(accent, 0.34), rgba(accent, 0.2));
                theme::edge(br, theme::RAD_S, if hov { 2.0 } else { 1.0 }, rgba(accent, if hov { 0.9 } else { 0.35 }));
                self.ui.title(&format!("{}", i + 1), br.x + 9.0, br.y + 24.0, 17, accent);
                self.ui.text(&clip(&self.ui, &o.label, br.w - 48.0, 17), br.x + 38.0, br.y + 23.0, 17, INK);
                if (hov && self.ui.pressed) || keys.get(i).map(|k| is_key_pressed(*k)).unwrap_or(false) {
                    self.ui.pressed = false;
                    pick = Some(i);
                }
                y += 40.0;
            }
            if is_key_pressed(KeyCode::Escape) {
                self.g.as_mut().unwrap().decision = None;
            }
        }
        if again {
            let g = self.g.as_mut().unwrap();
            g.decision = None;
            g.talk_to(id as usize);
            self.play(Sfx::Click);
        } else if let Some(k) = pick {
            self.g.as_mut().unwrap().decide(k);
            self.play(Sfx::Click);
        }
        self.ui.pressed = false;
    }

    /// Names, prices and marks over people's heads, drawn flat over the world.
    pub(crate) fn folk_labels(&mut self, v: &View) {
        let Some(g) = self.g.as_ref() else { return };
        if self.state == State::Menu {
            return;
        }
        let (sw, sh, t) = (screen_width(), screen_height(), self.t);
        let ui = &self.ui;
        let over = g.decision.is_none() && !self.over_ui(ui.mouse) && self.mode == Mode::None;
        let hot = if over { folk::pick(g, v, ui.mouse.x, ui.mouse.y) } else { None };
        // name tags already up, so the next one can move out of their way
        let mut tags: Vec<Rect> = vec![];
        for (i, n) in g.folk.people.iter().enumerate() {
            if n.show < 0.35 || !n.here() {
                continue;
            }
            let (x, y) = v.w2sh(n.x, n.y, 29.0);
            if x < -20.0 || y < top_h() || x > sw - self.side_w() + 20.0 || y > sh + 20.0 {
                continue;
            }
            let k = v.scale(n.x, n.y);
            let a = n.show;
            let hov = hot == Some(i);
            let y = y - 9.0 - (t * 2.4 + i as f32).sin() * 1.5;
            let back = Color::new(0.03, 0.04, 0.05, 0.85 * a);
            let mut top = y;
            if let Some(o) = g.offer_of(i).map(|o| &g.offers[o]).filter(|_| n.client()) {
                // what they want and what it pays; red and jumpy when it's about to run out
                let late = o.kind == 1 || o.life < 20.0;
                let col = if late { c(0xff6a5a) } else { GOLD };
                if k > 0.55 {
                    let s = if late { format!("! {}", fmt_k(o.pay)) } else { fmt_k(o.pay) };
                    let fs = if k > 1.1 { 15 } else { 13 };
                    let w = ui.measure(&s, fs) + 25.0;
                    let hop = if late { (t * 7.0).sin().abs() * 3.0 } else { 0.0 };
                    let r = Rect::new(x - w / 2.0, y - 18.0 - hop, w, 20.0);
                    draw_rectangle(r.x, r.y, r.w, r.h, back);
                    draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.5, rgba(col, a));
                    draw_triangle(vec2(x - 5.0, r.y + r.h), vec2(x + 5.0, r.y + r.h), vec2(x, r.y + r.h + 5.0), rgba(col, a));
                    draw_rectangle(r.x + 6.0, r.y + 5.0, 10.0, 10.0, rgba(prod_color(o.lab), a));
                    ui.text(&s, r.x + 20.0, r.y + 15.0, fs, rgba(col, a));
                    top = r.y;
                } else {
                    draw_circle(x, y, 5.5, back);
                    draw_circle(x, y, 4.0, rgba(col, a));
                }
            } else if n.emote.1 > 0.0 && k > 0.5 {
                let y = y - 6.0;
                match n.emote.0 {
                    1 => heart(x, y, 5.5, rgba(c(0xff6a8a), a)),
                    2 => {
                        draw_circle(x, y, 7.0, rgba(c(0x8a6410), a));
                        draw_circle(x, y, 5.6, rgba(GOLD, a));
                        ui.text("$", x - 3.6, y + 4.6, 13, rgba(c(0x6a4a08), a));
                    }
                    3 => {
                        draw_rectangle(x - 11.0, y - 7.0, 22.0, 12.0, rgba(WHITE, 0.9 * a));
                        draw_triangle(vec2(x - 4.0, y + 5.0), vec2(x + 3.0, y + 5.0), vec2(x - 3.0, y + 10.0), rgba(WHITE, 0.9 * a));
                        for j in 0..3 {
                            let on = (t * 4.0) as i32 % 3 == j;
                            draw_circle(x - 6.0 + j as f32 * 6.0, y - 1.0, 1.7, rgba(c(0x20262c), if on { a } else { 0.4 * a }));
                        }
                    }
                    4 => {
                        ui.title("!!", x - 7.0, y + 6.0, 16, rgba(BAD, a));
                    }
                    _ => {}
                }
                top = y - 8.0;
            } else if n.checked && n.cop {
                if k > 0.55 {
                    let w = ui.measure("COP", 13);
                    draw_rectangle(x - w / 2.0 - 5.0, y - 14.0, w + 10.0, 17.0, back);
                    ui.text("COP", x - w / 2.0, y - 1.0, 13, rgba(c(0x6aa8ff), a));
                    top = y - 14.0;
                }
            } else if g.can_meet(i) && !n.client() && n.st != St::Burned && k > 0.5 {
                // someone new to talk to
                let r = if k > 0.9 { 9.0 } else { 7.0 };
                let col = if n.st == St::Stranger || n.st == St::Moved { GOLD } else { c(0xb8c4cc) };
                draw_circle(x, y - 6.0, r + 1.5, rgba(col, a));
                draw_circle(x, y - 6.0, r, back);
                let fs = if k > 0.9 { 15 } else { 12 };
                let w = ui.measure("?", fs);
                ui.text("?", x - w / 2.0, y - 6.0 + fs as f32 * 0.34, fs, rgba(col, a));
                top = y - 8.0 - r;
            } else if n.client() && k > 0.8 {
                let col = if n.st == St::Loyal { ACID } else { GOLD };
                draw_circle(x, y - 2.0, 4.0, back);
                draw_circle(x, y - 2.0, 2.6, rgba(col, a));
                top = y - 8.0;
            }
            // names up close, more when pointed at
            if hov || (k > 1.9 && g.can_meet(i)) {
                let l1 = n.name.clone();
                let l2 = if !hov {
                    n.job.to_string()
                } else if g.can_meet(i) {
                    format!("{}  (click to talk)", n.job)
                } else if n.st == St::Burned {
                    "won't talk to you".to_string()
                } else {
                    "Buy land nearby to meet people here".to_string()
                };
                let w = ui.measure(&l1, 15).max(ui.measure(&l2, 13)) + 16.0;
                let mut r = Rect::new((x - w / 2.0).max(4.0), top - 42.0, w, 37.0);
                while let Some(q) = tags.iter().find(|q| q.overlaps(&r)) {
                    r.y = q.y - r.h - 3.0;
                }
                tags.push(r);
                draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.03, 0.04, 0.05, 0.9 * a));
                draw_rectangle(r.x, r.y, r.w, 2.0, rgba(area_col(n.area as usize), a));
                ui.text(&l1, r.x + 8.0, r.y + 17.0, 15, rgba(INK, a));
                ui.text(&l2, r.x + 8.0, r.y + 31.0, 13, rgba(if g.can_meet(i) { c(0xb8c4cc) } else { MUTED }, a));
            }
        }
    }

    /// A left click on the map landed on someone. Returns true if it was used.
    pub(crate) fn folk_click(&mut self, v: &View, sx: f32, sy: f32) -> bool {
        let Some(g) = self.g.as_mut() else { return false };
        let Some(i) = folk::pick(g, v, sx, sy).filter(|&i| g.folk.people[i].here()) else { return false };
        if g.can_meet(i) {
            g.talk_to(i);
            g.sfx(Sfx::Click);
        } else {
            let s = format!("Buy land nearby to meet people here ({}).", g.folk.people[i].place());
            g.toast(&s, false);
        }
        true
    }
}
