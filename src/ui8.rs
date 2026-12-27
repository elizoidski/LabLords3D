//! v8 interface: market board and the rest of the v8 screens.
use super::*;
use crate::ui7::{epic_frame, fmt_k};

impl App {
    pub fn emp_market(&mut self, b: Rect) {
        let ui = &mut self.ui;
        let g = self.g.as_mut().unwrap();
        let (x, mut y, w) = (b.x, b.y + 4.0, b.w);
        y = ui.wrap("Street prices move all the time, and every so often a bust or a glut sends one flying or crashing. Your labs earn more when their drug is up, and deals pay on the current price. Sell into a spike; sit on stock in a crash.", x, y + 12.0, w, 14, MUTED) + 6.0;
        let items: Vec<usize> = (0..NPROD).filter(|&i| g.stock[i] >= 1.0 || (i < LABS.len() && g.ents.iter().any(|e| e.f == 0 && e.is(BT::Lab(i as u8))))).collect();
        if items.is_empty() {
            ui.text("Build a lab or stock a product to track its price here.", x, y + 14.0, 15, INK);
            return;
        }
        let cw = (w - 12.0) / 3.0;
        let ch = 46.0;
        let per = 3;
        let rows = ((b.y + b.h - y) / (ch + 4.0)).floor().max(1.0) as usize;
        for (n, &i) in items.iter().take(rows * per).enumerate() {
            let (cx, cy) = (x + (n % per) as f32 * (cw + 6.0), y + (n / per) as f32 * (ch + 4.0));
            let m = g.market[i];
            let hist = g.v8.mhist.get(i).cloned().unwrap_or_default();
            let first = hist.first().copied().unwrap_or(m);
            let ch_pct = (m / first.max(0.01) - 1.0) * 100.0;
            let col = if ch_pct > 3.0 { ACID } else if ch_pct < -3.0 { BAD } else { INK };
            theme::card(Rect::new(cx, cy, cw, ch), Some(prod_color(i)));
            ui.text(prod_name(i), cx + 14.0, cy + 17.0, 14, INK);
            ui.text(&format!("${:.0}/unit", prod_price(i) * m), cx + 14.0, cy + 36.0, 14, col);
            ui.text(&format!("{:+.0}%", ch_pct), cx + 90.0, cy + 36.0, 13, col);
            // sparkline
            let (sx, sy, sw, sh) = (cx + cw * 0.55, cy + 6.0, cw * 0.42, ch - 12.0);
            theme::well(Rect::new(sx, sy, sw, sh));
            if hist.len() > 1 {
                let (lo, hi) = (0.4f32, 2.45f32);
                let pt = |k: usize, v: f32| (sx + sw * k as f32 / (hist.len() - 1) as f32, sy + sh - sh * (v - lo) / (hi - lo));
                let base = sy + sh - sh * (1.0 - lo) / (hi - lo);
                draw_line(sx, base, sx + sw, base, 1.0, rgba(MUTED, 0.3));
                for k in 1..hist.len() {
                    let (a, bb) = (pt(k - 1, hist[k - 1]), pt(k, hist[k]));
                    draw_line(a.0, a.1, bb.0, bb.1, 1.5, col);
                }
            }
            if g.stock[i] >= 1.0 {
                ui.text(&format!("{:.0} held", g.stock[i]), cx + 14.0 + ui.measure(prod_name(i), 14) + 8.0, cy + 17.0, 12, MUTED);
            }
        }
        let _ = (epic_frame, fmt_k);
    }
}

impl App {
    pub fn emp_arms(&mut self, b: Rect) {
        let ui = &mut self.ui;
        let g = self.g.as_mut().unwrap();
        let (x, mut y, w) = (b.x, b.y + 4.0, b.w);
        y = ui.wrap("Your weapon factories (Arms build tab) make crates. Issue gear to your whole crew for permanent power, one grade at a time, or sell shipments to gangs for big money. Anyone you arm hits harder, including against you.", x, y + 12.0, w, 14, MUTED) + 4.0;
        let crates: Vec<String> = (0..4).map(|n| format!("{} {:.0}", prod_name(ARMS0 + n), g.stock[ARMS0 + n])).collect();
        ui.text(&format!("Crates: {}", crates.join("   ")), x, y + 14.0, 15, GOLD);
        y += 26.0;
        y = ui.head("ISSUE GEAR TO YOUR CREW", "", x, y, w);
        let mut act: Option<(u8, usize, usize)> = None;
        for k in 0..GRADES.len() {
            let gr = &GRADES[k];
            let got = g.v8.grades & (1 << k) != 0;
            if got { theme::card_hot(Rect::new(x, y, w, 46.0), c(0xff8a3a)) } else { theme::card(Rect::new(x, y, w, 46.0), Some(c(0xff8a3a))) }
            ui.text(gr.name, x + 16.0, y + 19.0, 16, if got { GOLD } else { INK });
            ui.text(&ui9::clip(ui, gr.desc, w - 260.0, 13), x + 16.0, y + 38.0, 13, MUTED);
            let r = g.can_issue(k);
            let l = if got { "ISSUED".to_string() } else { format!("{} crates + {}", gr.crates as i32, fmt_k(gr.cash)) };
            if got {
                ui.text(&l, x + w - 90.0, y + 28.0, 15, GOLD);
            } else {
                if ui.button(Rect::new(x + w - 230.0, y + 8.0, 222.0, 30.0), &l, r.is_ok(), c(0xff8a3a)) {
                    act = Some((0, k, 0));
                }
                if let Err(e) = &r {
                    ui.text_r(e, x + w - 242.0, y + 19.0, 13, BAD);
                }
            }
            y += 50.0;
        }
        y += 6.0;
        y = ui.head("SELL A SHIPMENT", "40 crates", x, y, w);
        let bw = (w - 200.0) / 4.0;
        for f in 1..NG {
            if !g.alive[f] || y > b.y + b.h - 28.0 {
                continue;
            }
            ui.text(&format!("{} (armed x{})", fname(f), g.v8.armed[f]), x, y + 19.0, 13, FAC[f].c);
            for n in 0..4 {
                let p = g.arms_sale_price(f, n);
                let ok = g.stock[ARMS0 + n] >= 40.0 && g.att[f] >= -50.0;
                let l = format!("{} {}", prod_name(ARMS0 + n).split(' ').next().unwrap_or(""), fmt_k(p));
                if ui.button(Rect::new(x + 200.0 + n as f32 * bw, y + 2.0, bw - 4.0, 26.0), &l, ok, GOLD) {
                    act = Some((1, f, n));
                }
            }
            y += 30.0;
        }
        match act {
            Some((0, k, _)) => {
                if confirm_twice(&mut self.confirm, &format!("issue{}", k), g, &format!("issue {} to your crew", GRADES[k].name)) {
                    g.issue_grade(k);
                }
            }
            Some((1, f, n)) => {
                g.sell_arms(f, n);
            }
            _ => {}
        }
    }
}

// ---------- v8 cinematics ----------
/// Title font sizes baked at startup (zoomed titles snap to these).
pub const TITLE_SIZES: [u16; 23] = [12, 13, 14, 15, 16, 17, 18, 20, 22, 24, 26, 28, 30, 32, 36, 40, 44, 48, 56, 64, 72, 88, 104];
fn tsnap(s: f32) -> u16 {
    *TITLE_SIZES.iter().min_by(|a, b| (**a as f32 - s).abs().partial_cmp(&(**b as f32 - s).abs()).unwrap()).unwrap()
}
fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn hexc(v: u32) -> Color {
    Color::from_rgba((v >> 16) as u8, (v >> 8) as u8, v as u8, 255)
}

/// A cinematic being played.
pub struct CinePlay {
    pub c: Cine,
    pub t: f32,
    pub from: (f32, f32, f32),
    pub hit: bool,
}
impl CinePlay {
    pub fn len(&self) -> f32 {
        match self.c.kind {
            0 => 4.6,
            1 => 7.2,
            _ => 4.4,
        }
    }
    /// when the big hit lands
    pub fn hit_at(&self) -> f32 {
        match self.c.kind {
            0 => 1.3,
            1 => 3.0,
            _ => 0.35,
        }
    }
}

impl App {
    /// Start the next queued cinematic if nothing else is on screen. Returns true while one is playing.
    pub fn cine_tick(&mut self, dt: f32) -> bool {
        let Some(g) = self.g.as_mut() else { return false };
        if self.cine.is_none() {
            if g.decision.is_some() || g.v8.cines.is_empty() || self.state != State::Play {
                return false;
            }
            let c = g.v8.cines.remove(0);
            self.cine = Some(CinePlay { c, t: 0.0, from: (self.cx, self.cy, self.z), hit: false });
            self.play(Sfx::Riser);
            self.mode = Mode::None;
            self.drag = None;
        }
        let skip = is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter) || is_mouse_button_pressed(MouseButton::Left) || self.tch.tap;
        let mut hit_now = false;
        let mut done = false;
        if let Some(cp) = self.cine.as_mut() {
            cp.t += dt;
            if skip && cp.t > 0.8 {
                cp.t = cp.t.max(cp.len() - 0.35);
                cp.hit = true;
            }
            if !cp.hit && cp.t >= cp.hit_at() {
                cp.hit = true;
                hit_now = true;
            }
            // camera
            let (fx, fy, fz) = cp.from;
            match cp.c.kind {
                0 => {
                    // frame the raiders below the title card
                    let k = ease(cp.t / 1.3);
                    // (the side panel covers the right, so aim at the middle of the open map)
                    let tx = cp.c.x + if touch::on() { 0.0 } else { SIDE_W } * 0.5 / 0.95;
                    self.cx = fx + (tx - fx) * k;
                    self.cy = fy + (cp.c.y - 180.0 - fy) * k;
                    self.z = fz + (0.95 - fz) * k + if cp.t > 1.3 { (cp.t - 1.3) * 0.03 } else { 0.0 };
                }
                1 => {
                    let k = ease(cp.t / 0.8);
                    self.cx = fx + (cp.c.x - fx) * k;
                    self.cy = fy + (cp.c.y - fy) * k;
                }
                _ => {}
            }
            done = cp.t >= cp.len();
        }
        if hit_now {
            self.play(Sfx::Impact);
            let kind = self.cine.as_ref().map(|c| c.c.kind).unwrap_or(2);
            if kind == 0 {
                // the raid theme slams in at full volume right on the title
                self.mix[5] = 0.95;
                self.mix[0] = 0.2;
            }
            if let Some(g) = self.g.as_mut() {
                g.shake = if kind == 2 { 0.5 } else { 0.9 };
            }
        }
        if done {
            self.cine = None;
            self.clamp_cam();
        }
        true
    }

    pub fn draw_cine(&mut self) {
        let Some(cp) = self.cine.as_ref() else { return };
        let (c, t, len) = (cp.c.clone(), cp.t, cp.len());
        match c.kind {
            0 => self.draw_cine_raid(&c, t, len),
            1 => self.draw_cine_takedown(&c, t, len),
            _ => self.draw_cine_reveal(&c, t, len),
        }
        if t > 0.8 && t < len - 0.4 {
            let (sw, sh) = (screen_width(), screen_height());
            let s = &*touch::words("click or Esc to skip");
            self.ui.text(s, sw - self.ui.measure(s, 13) - 16.0, sh - 12.0, 13, rgba(MUTED, 0.7));
        }
    }

    fn cine_bars(&self, t: f32, len: f32, col: Color) -> f32 {
        let (sw, sh) = (screen_width(), screen_height());
        let k = ease(t / 0.4) * (1.0 - ease((t - (len - 0.4)) / 0.4));
        let h = sh * 0.12 * k;
        draw_rectangle(0.0, 0.0, sw, h, BLACK);
        draw_rectangle(0.0, sh - h, sw, h, BLACK);
        // hazard stripes on the bars
        if h > 4.0 && col.a > 0.0 {
            let mut x = -40.0 + (self.t * 60.0) % 40.0;
            while x < sw + 40.0 {
                for y0 in [h - 6.0, sh - h] {
                    draw_triangle(vec2(x, y0), vec2(x + 14.0, y0), vec2(x + 20.0, y0 + 6.0), col);
                    draw_triangle(vec2(x, y0), vec2(x + 20.0, y0 + 6.0), vec2(x + 6.0, y0 + 6.0), col);
                }
                x += 40.0;
            }
        }
        k
    }

    fn slam_title(&self, s: &str, cx: f32, y: f32, size: f32, age: f32, col: Color) {
        self.slam_title_g(s, cx, y, size, age, col, 1.2);
    }

    fn slam_title_g(&self, s: &str, cx: f32, y: f32, size: f32, age: f32, col: Color, grow: f32) {
        if age < 0.0 {
            return;
        }
        let k = ease(age / 0.18);
        let sz = tsnap(size * (1.0 + grow * (1.0 - k)));
        let a = k.min(1.0);
        let w = self.ui.measure_title(s, sz);
        // a hard shadow, then the title
        self.ui.title(s, cx - w / 2.0 + 4.0, y + 4.0, sz, Color::new(0.0, 0.0, 0.0, 0.7 * a));
        self.ui.title(s, cx - w / 2.0, y, sz, rgba(col, a));
        if age < 0.25 {
            let f = 1.0 - age / 0.25;
            self.ui.title(s, cx - w / 2.0, y, sz, Color::new(1.0, 1.0, 1.0, f * 0.8));
        }
    }

    fn draw_cine_raid(&mut self, cn: &Cine, t: f32, len: f32) {
        let (sw, sh) = (screen_width(), screen_height());
        let col = FAC[cn.f].c;
        let out = 1.0 - ease((t - (len - 0.5)) / 0.5);
        // red pulse over the city, harder once the title hits
        let pulse = 0.5 + 0.5 * (self.t * 7.0).sin();
        let red = if t < 1.3 { 0.08 + 0.1 * t / 1.3 } else { 0.18 + 0.08 * pulse };
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.5, 0.0, 0.0, red * out));
        self.cine_bars(t, len, rgba(col, 0.55));
        // crosshair on the staging point while the camera flies
        let v = self.view();
        let (px, py) = v.w2s(cn.x, cn.y);
        let p = vec2(px, py);
        let r = 80.0 + 40.0 * (1.0 - ease(t / 1.3));
        draw_circle_lines(p.x, p.y, r, 2.0, rgba(BAD, 0.8 * out));
        draw_line(p.x - r - 20.0, p.y, p.x - r + 14.0, p.y, 2.0, rgba(BAD, out));
        draw_line(p.x + r - 14.0, p.y, p.x + r + 20.0, p.y, 2.0, rgba(BAD, out));
        draw_line(p.x, p.y - r - 20.0, p.x, p.y - r + 14.0, 2.0, rgba(BAD, out));
        draw_line(p.x, p.y + r - 14.0, p.x, p.y + r + 20.0, 2.0, rgba(BAD, out));
        if t < 1.3 {
            let s = "INCOMING";
            let blink = (self.t * 6.0).sin() > 0.0;
            if blink {
                self.ui.title(s, sw / 2.0 - self.ui.measure_title(s, 24) / 2.0, sh * 0.2, 24, BAD);
            }
            return;
        }
        let age = t - 1.3;
        // title card
        let bh = 190.0;
        let by = sh * 0.5 - bh / 2.0 - 40.0;
        let wipe = ease(age / 0.2);
        draw_rectangle(0.0, by, sw * wipe, bh, Color::new(0.03, 0.0, 0.0, 0.78 * out));
        draw_rectangle(0.0, by, sw * wipe, 3.0, rgba(col, out));
        draw_rectangle(sw * (1.0 - wipe), by + bh - 3.0, sw * wipe, 3.0, rgba(col, out));
        if out < 0.05 {
            return;
        }
        // their boss, large, sliding in from the left
        let pw = (sh * 0.44).min(sw * 0.3);
        let px = sw * 0.05 - (1.0 - ease(age / 0.3)) * (pw + sw * 0.05 + 20.0);
        portraits::portrait(Face::Boss(cn.f), px, by + bh / 2.0 - pw * 0.625, pw, self.t, false, out);
        // the words share the space that is left
        let left = sw * 0.05 + pw + 20.0;
        let (mx, room) = ((left + sw) / 2.0, sw - left - 30.0);
        self.slam_title("RAID", mx, by + 76.0, 80.0, age, rgba(BAD, out));
        // the gang name lands after RAID has settled, sized to fit the screen
        let mut ns = 40.0;
        while ns > 20.0 && self.ui.measure_title(&cn.title, tsnap(ns)) > room {
            ns -= 4.0;
        }
        self.slam_title_g(&cn.title, mx, by + 140.0, ns, age - 0.22, rgba(col, out), 0.25);
        if age > 0.3 {
            let a = ease((age - 0.3) / 0.3) * out;
            let mut fs = 22u16;
            while fs > 13 && self.ui.measure(&cn.sub, fs) > room {
                fs -= 1;
            }
            let w = self.ui.measure(&cn.sub, fs);
            self.ui.text(&cn.sub, mx - w / 2.0, by + 172.0, fs, rgba(INK, a));
        }
    }

    fn draw_cine_reveal(&mut self, cn: &Cine, t: f32, len: f32) {
        let (sw, sh) = (screen_width(), screen_height());
        let col = hexc(cn.col);
        let inn = ease(t / 0.3);
        let out = 1.0 - ease((t - (len - 0.45)) / 0.45);
        let a = inn * out;
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, 0.78 * a));
        let (cx, cy) = (sw / 2.0, sh * 0.44);
        // light rays turning behind the title
        let n = 18;
        let rr = sw.max(sh);
        for i in 0..n {
            let ang = i as f32 / n as f32 * std::f32::consts::TAU + self.t * 0.25;
            let w = 0.07;
            draw_triangle(vec2(cx, cy), vec2(cx + (ang - w).cos() * rr, cy + (ang - w).sin() * rr), vec2(cx + (ang + w).cos() * rr, cy + (ang + w).sin() * rr), rgba(col, 0.07 * a));
        }
        // glow ring burst on the hit
        let age = t - 0.35;
        if age > 0.0 {
            let k = (age / 0.6).min(1.0);
            draw_circle_lines(cx, cy, 40.0 + k * 420.0, 6.0 * (1.0 - k) + 1.0, rgba(col, (1.0 - k) * a));
            draw_circle_lines(cx, cy, 20.0 + k * 260.0, 3.0, rgba(WHITE, (1.0 - k) * 0.6 * a));
        }
        // sparks
        for i in 0..40 {
            let h = (i as f32 * 12.9898).sin() * 43758.545;
            let h = h - h.floor();
            let ang = h * std::f32::consts::TAU;
            let d = 60.0 + ((self.t * 0.6 + h * 5.0) % 1.0) * 360.0;
            draw_circle(cx + ang.cos() * d, cy + ang.sin() * d * 0.6, 1.5 + h * 2.0, rgba(lighten(col, 0.4), a * 0.7 * (1.0 - d / 420.0)));
        }
        let lbl = if cn.title == "BACKSTAB" { "BETRAYAL" } else { "UNLOCKED" };
        if a > 0.05 {
            let w = self.ui.measure_title(lbl, 20);
            self.ui.title(lbl, cx - w / 2.0, cy - 70.0, 20, rgba(MUTED, a));
            let size = if cn.title.len() > 22 { 44.0 } else if cn.title.len() > 14 { 56.0 } else { 72.0 };
            self.slam_title(&cn.title, cx, cy + 20.0, size, age, rgba(col, a));
            if age > 0.25 {
                let ww = 640.0f32.min(sw - 80.0);
                let k = ease((age - 0.25) / 0.3) * out;
                draw_line(cx - ww / 2.0, cy + 46.0, cx + ww / 2.0, cy + 46.0, 2.0, rgba(col, 0.6 * k));
                self.ui.wrap(&cn.sub, cx - ww / 2.0, cy + 76.0, ww, 20, rgba(INK, k));
            }
        }
    }

    fn draw_cine_takedown(&mut self, cn: &Cine, t: f32, len: f32) {
        let (sw, sh) = (screen_width(), screen_height());
        let fc = FAC[cn.f].c;
        let me = ldr();
        let inn = ease((t - 0.5) / 0.4);
        let out = 1.0 - ease((t - (len - 0.6)) / 0.6);
        let a = inn * out;
        // fade the world to black first
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, ease(t / 0.6).min(1.0) * out.max(if t < len - 0.6 { 1.0 } else { 0.0 })));
        if a <= 0.0 {
            return;
        }
        let floor = sh * 0.74;
        // the room: back wall, bricks, a window on the city, a neon sign in their colors
        for i in 0..24 {
            let y = i as f32 / 24.0 * floor;
            let k = i as f32 / 24.0;
            draw_rectangle(0.0, y, sw, floor / 24.0 + 1.0, Color::new(0.05 + 0.05 * k, 0.04 + 0.03 * k, 0.06 + 0.03 * k, a));
        }
        let mut row = 0;
        let mut y = 30.0;
        while y < floor {
            draw_line(0.0, y, sw, y, 1.0, Color::new(0.0, 0.0, 0.0, 0.35 * a));
            let mut x = if row % 2 == 0 { 0.0 } else { 30.0 };
            while x < sw {
                draw_line(x, y, x, y + 22.0, 1.0, Color::new(0.0, 0.0, 0.0, 0.25 * a));
                x += 60.0;
            }
            y += 22.0;
            row += 1;
        }
        let (wx, wy, ww, wh) = (sw * 0.08, sh * 0.23, sw * 0.22, sh * 0.3);
        draw_rectangle(wx, wy, ww, wh, Color::new(0.04, 0.06, 0.12, a));
        for i in 0..18 {
            let h = hsh(i, 3, 61);
            let bx = wx + h * ww * 0.9;
            let bh = wh * (0.3 + h * 0.6);
            draw_rectangle(bx, wy + wh - bh, ww * 0.08, bh, Color::new(0.08, 0.09, 0.14, a));
            if (self.t * 0.5 + h * 9.0).sin() > -0.2 {
                draw_rectangle(bx + 3.0, wy + wh - bh + 8.0, 3.0, 3.0, Color::new(1.0, 0.85, 0.4, 0.8 * a));
            }
        }
        draw_rectangle_lines(wx, wy, ww, wh, 6.0, Color::new(0.12, 0.1, 0.1, a));
        draw_line(wx + ww / 2.0, wy, wx + ww / 2.0, wy + wh, 4.0, Color::new(0.12, 0.1, 0.1, a));
        let sign = fname(cn.f).to_uppercase();
        let flick = if (self.t * 13.0).sin() > 0.93 { 0.3 } else { 1.0 };
        let sx = sw * 0.62;
        let sy = sh * 0.24;
        let w = self.ui.measure_title(&sign, 40);
        draw_rectangle(sx - w / 2.0 - 20.0, sy - 46.0, w + 40.0, 64.0, rgba(fc, 0.08 * a * flick));
        self.ui.title(&sign, sx - w / 2.0, sy, 40, rgba(fc, a * flick));
        // a hanging lamp over the boss
        let bx = sw * 0.4;
        draw_line(bx, 0.0, bx, sh * 0.12, 2.0, Color::new(0.2, 0.2, 0.2, a));
        draw_triangle(vec2(bx - 26.0, sh * 0.12 + 14.0), vec2(bx + 26.0, sh * 0.12 + 14.0), vec2(bx, sh * 0.12 - 4.0), Color::new(0.25, 0.25, 0.25, a));
        draw_triangle(vec2(bx - 22.0, sh * 0.12 + 14.0), vec2(bx + 22.0, sh * 0.12 + 14.0), vec2(bx + 260.0, floor), Color::new(1.0, 0.9, 0.6, 0.06 * a));
        draw_triangle(vec2(bx - 22.0, sh * 0.12 + 14.0), vec2(bx - 260.0, floor), vec2(bx + 260.0, floor), Color::new(1.0, 0.9, 0.6, 0.07 * a));
        // floor
        draw_rectangle(0.0, floor, sw, sh - floor, Color::new(0.07, 0.06, 0.07, a));
        draw_ellipse(bx, floor + 4.0, 230.0, 26.0, 0.0, Color::new(1.0, 0.9, 0.6, 0.06 * a));
        // dust in the light
        for i in 0..30 {
            let h = ((i as f32 * 3.77).sin() * 4375.0).fract().abs();
            let px = bx - 160.0 + h * 320.0 + (self.t * 0.3 + h * 6.0).sin() * 12.0;
            let py = sh * 0.2 + ((self.t * 0.05 + h) % 1.0) * (floor - sh * 0.2);
            draw_circle(px, py, 1.2, Color::new(1.0, 0.95, 0.8, 0.25 * a));
        }
        let sc = (sh / 520.0).max(0.8);
        // slow push in
        let push = 1.0 + 0.06 * ease((t - 0.5) / 5.0);
        let sc = sc * push;
        // the rival boss kneels under the lamp, falls when hit
        let hit = 3.0;
        let fall = ease((t - hit) / 0.55) * 1.45;
        let size = 92.0 * 2.7 * sc;
        faces::kneeling_boss(fc, bx, floor, size, a, t, fall);
        // you walk in from the right and finish it
        let stop = bx + 150.0 * sc;
        let walk_k = ease((t - 0.8) / 1.8);
        let px = sw + 80.0 + (stop - sw - 80.0) * walk_k;
        let walking = t > 0.8 && t < 2.6;
        let raise = match me.kill {
            2 => {
                // overhead swing: up by 2.6, down at the hit
                if t < 2.6 { 0.0 } else if t < hit { -ease((t - 2.6) / 0.3) * 2.2 } else { -2.2 + ease((t - hit) / 0.12) * 3.0 }
            }
            _ => ease((t - 2.4) / 0.35),
        };
        faces::leader_at(leader(), px, floor, size, a, std::f32::consts::PI - 0.35, if walking { t * 9.0 } else { 0.0 }, raise, t);
        // the hit itself
        let hx = px - 70.0 * sc;
        let hy = floor - 82.0 * sc;
        let head = (bx + 12.0 * sc, floor - 68.0 * sc);
        if t >= hit - 0.4 && t < hit + 0.5 {
            match me.kill {
                1 => {
                    // a flask arcs over and bursts
                    let k = ((t - (hit - 0.4)) / 0.4).min(1.0);
                    if t < hit {
                        let fx = hx + (head.0 - hx) * k;
                        let fy = hy + (head.1 - hy) * k - (k * (1.0 - k)) * 160.0 * sc;
                        draw_circle(fx, fy, 7.0 * sc, rgba(ACID, a));
                        draw_circle(fx - 2.0, fy - 2.0, 2.5 * sc, rgba(WHITE, a));
                    } else {
                        let b = (t - hit) / 0.5;
                        for i in 0..14 {
                            let ang = i as f32 * 0.45;
                            let d = b * 90.0 * sc * (0.6 + 0.4 * (i as f32 * 1.7).sin().abs());
                            draw_circle(head.0 + ang.cos() * d, head.1 + ang.sin() * d * 0.7, (1.0 - b) * 9.0 * sc, rgba(ACID, (1.0 - b) * a));
                        }
                    }
                }
                3 => {
                    if t >= hit - 0.2 && t < hit + 0.2 {
                        let mut prev = (hx, hy);
                        for i in 1..=8 {
                            let k = i as f32 / 8.0;
                            let nx = hx + (head.0 - hx) * k;
                            let ny = hy + (head.1 - hy) * k + if i < 8 { ((self.t * 80.0 + i as f32 * 2.0).sin()) * 12.0 * sc } else { 0.0 };
                            draw_line(prev.0, prev.1, nx, ny, 3.0, rgba(c(0xbff4ff), a));
                            draw_line(prev.0, prev.1, nx, ny, 8.0, rgba(c(0x5be0ff), 0.3 * a));
                            prev = (nx, ny);
                        }
                    }
                }
                2 => {
                    if t >= hit && t < hit + 0.3 {
                        let b = (t - hit) / 0.3;
                        for i in 0..8 {
                            let ang = i as f32 * 0.785;
                            draw_line(head.0 + ang.cos() * 10.0, head.1 + ang.sin() * 10.0, head.0 + ang.cos() * (20.0 + 50.0 * b), head.1 + ang.sin() * (20.0 + 50.0 * b), 3.0, rgba(WHITE, (1.0 - b) * a));
                        }
                    }
                }
                _ => {
                    if t >= hit && t < hit + 0.12 {
                        draw_circle(hx - 8.0 * sc, hy, 14.0 * sc, rgba(c(0xfff0a0), a));
                        draw_line(hx - 8.0 * sc, hy, head.0, head.1, 3.0, rgba(c(0xfff6c0), a));
                    }
                }
            }
        }
        // white flash on the hit
        if t >= hit && t < hit + 0.15 {
            draw_rectangle(0.0, 0.0, sw, sh, Color::new(1.0, 1.0, 1.0, 0.5 * (1.0 - (t - hit) / 0.15)));
        }
        self.cine_bars(t, len, Color::new(0.0, 0.0, 0.0, 0.0));
        // the card
        let lbl = format!("{}  {}", me.u.name.to_uppercase(), me.kind.to_uppercase());
        if t > 1.0 && t < hit {
            let k = ease((t - 1.0) / 0.4) * a;
            self.ui.title(&lbl, 40.0, sh * 0.12 + 40.0, 18, rgba(me.col, k));
            self.ui.text("pays a visit", 40.0, sh * 0.12 + 64.0, 18, rgba(INK, k));
            portraits::portrait(Face::Leader(leader()), 40.0, sh * 0.12 + 80.0, (sh * 0.36).min(sw * 0.24), self.t, false, k);
        }
        let age = t - (hit + 0.35);
        if age > 0.0 {
            let ty = sh * 0.88 - 20.0;
            self.slam_title(&cn.title, sw / 2.0, ty - 30.0, if cn.title.len() > 22 { 44.0 } else { 56.0 }, age, rgba(fc, out));
            if age > 0.3 {
                let k = ease((age - 0.3) / 0.3) * out;
                let w = self.ui.measure(&cn.sub, 18);
                if w < sw - 60.0 {
                    self.ui.text(&cn.sub, sw / 2.0 - w / 2.0, ty + 6.0, 18, rgba(INK, k));
                } else {
                    self.ui.wrap(&cn.sub, 30.0, ty + 6.0, sw - 60.0, 16, rgba(INK, k));
                }
            }
        }
    }
}


// ---------- v8: rivals and the mix lab ----------
impl App {
    pub fn emp_rivals(&mut self, b: Rect) {
        let ui = &mut self.ui;
        let g = self.g.as_mut().unwrap();
        let (x, mut y, w) = (b.x, b.y + 4.0, b.w);
        let (left, allied) = g.goal_left();
        let goal = if left == 0 { "The city is yours.".to_string() } else { format!("GOAL: own the whole city. {} gang{} left{}.", left, if left == 1 { "" } else { "s" }, if allied > 0 { format!(", {} of them your allies (they have to go too: backstab them)", allied) } else { String::new() }) };
        y = ui.wrap(&goal, x, y + 14.0, w, 16, c(0xffd84a)) + 2.0;
        y = ui.wrap("Work the other gangs directly. Every move has a 45 s cooldown per gang. Ultimatums need 2.5x their strength; a backstab only works on an ally.", x, y + 2.0, w, 13, MUTED) + 4.0;
        let me = g.fpow(0);
        let mut act: Option<(usize, usize)> = None;
        let mut tip: Option<String> = None;
        let rh = 56.0;
        let bw = (w - 250.0) / 6.0;
        for f in 1..NG {
            if !g.alive[f] {
                continue;
            }
            theme::card(Rect::new(x, y, w, rh - 4.0), Some(FAC[f].c));
            portraits::head(Face::Boss(f), x + 4.0, y, rh - 4.0, self.t);
            ui.text(fname(f), x + 64.0, y + 18.0, 15, FAC[f].c);
            let ratio = me / g.fpow(f);
            let rel = if g.ally[0][f] { ("ALLY".to_string(), ACID) } else if g.att[f] < -40.0 { ("WAR".to_string(), BAD) } else { (format!("mood {:+.0}", g.att[f]), INK) };
            ui.text(&rel.0, x + 64.0, y + 36.0, 13, rel.1);
            ui.text(&format!("you {:.1}x", ratio), x + 134.0, y + 36.0, 13, if ratio >= 2.5 { ACID } else { MUTED });
            if g.v8.rcd[f] > 0.0 {
                ui.text(&format!("{}s", g.v8.rcd[f].ceil()), x + 204.0, y + 36.0, 13, MUTED);
            }
            for k in 0..RIVAL_ACTS.len() {
                let cost = g.rival_cost(f, k);
                let l = if cost > 0.0 { format!("{} {}", RIVAL_ACTS[k].0, fmt_k(cost)) } else { RIVAL_ACTS[k].0.to_string() };
                let r = Rect::new(x + 246.0 + k as f32 * bw, y + 8.0, bw - 4.0, rh - 20.0);
                let ok = g.rival_ok(f, k);
                let col = match k {
                    4 => BAD,
                    5 => c(0xffd84a),
                    _ => ACID,
                };
                if ui.hover(r) {
                    tip = Some(format!("{}{}: {}{}", RIVAL_ACTS[k].0, if cost > 0.0 { format!(" ({})", fmt_k(cost)) } else { String::new() }, RIVAL_ACTS[k].1, match &ok { Err(e) => format!("  ({})", e), Ok(_) => String::new() }));
                }
                let lab = if ui.measure(&l, 17) > r.w - 10.0 { RIVAL_ACTS[k].0.to_string() } else { l };
                if ui.button(r, &lab, ok.is_ok(), col) {
                    act = Some((f, k));
                }
            }
            y += rh;
        }
        if let Some(t) = tip {
            theme::card_a(Rect::new(x, y, w, 40.0), None, 0.6);
            ui.wrap(&t, x + 12.0, y + 17.0, w - 24.0, 13, INK);
        }
        y += 46.0;
        y = ui.head("WHAT HAPPENED", "", x, y - 6.0, w) - 4.0;
        for (f, s, good) in g.v8.rlog.iter().rev().take(((b.y + b.h - y) / 18.0).max(5.0) as usize) {
            draw_rectangle(x, y + 4.0, 3.0, 14.0, FAC[*f].c);
            ui.text(s, x + 8.0, y + 16.0, 13, if *good { INK } else { c(0xff9a8a) });
            y += 18.0;
        }
        if let Some((f, k)) = act {
            let big = k >= 2;
            if !big || confirm_twice(&mut self.confirm, &format!("rival{}{}", f, k), g, &format!("{} {}", RIVAL_ACTS[k].0.to_lowercase(), fname(f))) {
                g.rival_act(f, k);
            }
        }
    }

    pub fn emp_mix(&mut self, b: Rect) {
        let ui = &mut self.ui;
        let g = self.g.as_mut().unwrap();
        let (x, mut y, w) = (b.x, b.y + 4.0, b.w);
        if !g.ents.iter().any(|e| e.f == 0 && e.done && e.is(BT::Mixer)) {
            ui.title("MIX LAB LOCKED", x, y + 40.0, 32, c(0xb05aff));
            ui.wrap("Build a Mixing lab (Base build tab) to open the Mix Lab. There you invent brand-new street variants that have never existed: pick two products you make, a cut and a finish, give it a name, and your Mixing labs start turning it out.", x, y + 70.0, w, 16, INK);
            return;
        }
        y = ui.wrap("Invent a brand-new variant from two products you make. The cut and finish set its street price and how fast your Mixing labs turn it out. Then set a Mixing lab to it with [ and ].", x, y + 12.0, w, 14, MUTED) + 4.0;
        let ins = g.mix_inputs();
        if ins.len() < 1 {
            ui.text("Build a lab first.", x, y + 16.0, 15, INK);
            return;
        }
        let (mut a, mut bb, mut cut, mut fin, mut seed) = g.v8.mix_pick;
        if !ins.contains(&a) {
            a = ins[0];
        }
        if !ins.contains(&bb) {
            bb = ins[ins.len().min(2) - 1];
        }
        let half = (w - 12.0) / 2.0;
        // the two inputs
        for (side, cur) in [(0usize, a), (1, bb)] {
            let px = x + side as f32 * (half + 12.0);
            theme::card(Rect::new(px, y, half, 58.0), None);
            ui.text(if side == 0 { "PRODUCT A" } else { "PRODUCT B" }, px + 52.0, y + 15.0, 11, MUTED);
            ui.text(prod_name(cur), px + 52.0, y + 34.0, 17, prod_color(cur));
            ui.text(&format!("${:.0}/unit  ({:.0} held)", prod_price(cur) * g.market[cur], g.stock[cur]), px + 52.0, y + 51.0, 12, MUTED);
            let i = ins.iter().position(|&v| v == cur).unwrap_or(0);
            if ui.button(Rect::new(px + 8.0, y + 12.0, 36.0, 34.0), "<", true, c(0xb05aff)) {
                let n = ins[(i + ins.len() - 1) % ins.len()];
                if side == 0 { a = n } else { bb = n }
            }
            if ui.button(Rect::new(px + half - 44.0, y + 12.0, 36.0, 34.0), ">", true, c(0xb05aff)) {
                let n = ins[(i + 1) % ins.len()];
                if side == 0 { a = n } else { bb = n }
            }
        }
        y += 66.0;
        let ow = (w - 80.0) / 4.0;
        ui.text("CUT", x, y + 22.0, 13, MUTED);
        for k in 0..CUTS.len() {
            let r = Rect::new(x + 80.0 + k as f32 * ow, y + 2.0, ow - 6.0, 30.0);
            if ui.choice(r, CUTS[k].0, k as u8 == cut, c(0xb05aff)) {
                cut = k as u8;
            }
        }
        ui.text(CUTS[cut as usize].3, x + 80.0, y + 48.0, 12, MUTED);
        y += 56.0;
        ui.text("FINISH", x, y + 22.0, 13, MUTED);
        for k in 0..FINISHES.len() {
            let r = Rect::new(x + 80.0 + k as f32 * ow, y + 2.0, ow - 6.0, 30.0);
            if ui.choice(r, FINISHES[k].0, k as u8 == fin, c(0xb05aff)) {
                fin = k as u8;
            }
        }
        y += 44.0;
        // the result card
        let (mult, price, cost) = g.mix_preview(a, bb, cut, fin);
        let name = g.mix_name(seed, fin);
        let (ca, cb) = (prod_color(a), prod_color(bb));
        let col = Color::new(((ca.r + cb.r) * 0.5 + 0.1).min(1.0), (ca.g + cb.g) * 0.5, ((ca.b + cb.b) * 0.5 + 0.1).min(1.0), 1.0);
        theme::card_hot(Rect::new(x, y, w, 96.0), col);
        let pulse = 0.5 + 0.5 * (self.t * 3.0).sin();
        draw_circle(x + 44.0, y + 48.0, 26.0 + pulse * 3.0, rgba(col, 0.25));
        draw_circle(x + 44.0, y + 48.0, 18.0, col);
        draw_circle(x + 38.0, y + 42.0, 5.0, rgba(WHITE, 0.5));
        ui.title(&name.to_uppercase(), x + 86.0, y + 34.0, ui.fit_title(&name.to_uppercase(), w - 100.0, 24), col);
        let sp = CUTS[cut as usize].2 * FINISHES[fin as usize].2;
        ui.text(&format!("Sells about ${:.0}/unit (x{:.2} on the two inputs).  Mixes x{:.2} speed.{}", price, mult, sp, if cut == 3 { "  Draws heat." } else { "" }), x + 86.0, y + 58.0, 14, INK);
        if ui.button(Rect::new(x + 86.0, y + 64.0, 120.0, 26.0), "New name", true, MUTED) {
            seed = seed.wrapping_mul(31).wrapping_add(7);
        }
        let used = (0..NCUST).filter(|&k| custom(k).is_some()).count();
        let ok = g.can_invent();
        let r = Rect::new(x + w - 250.0, y + 62.0, 240.0, 30.0);
        let mut go = false;
        if ui.button(r, &format!("INVENT  {}", fmt_k(cost)), ok.is_ok(), c(0xb05aff)) {
            go = true;
        }
        if let Err(e) = &ok {
            ui.text(e, r.x - ui.measure(e, 13) - 10.0, r.y + 20.0, 13, BAD);
        }
        y += 104.0;
        g.v8.mix_pick = (a, bb, cut, fin, seed);
        if go && confirm_twice(&mut self.confirm, "invent", g, &format!("invent {} for {}", name, fmt_k(cost))) {
            g.invent();
        }
        ui.text(&format!("YOUR VARIANTS  {}/{}", used, NCUST), x, y + 12.0, 13, MUTED);
        y += 18.0;
        let cw = (w - 6.0) / 2.0;
        for k in 0..NCUST {
            let Some(cu) = custom(k) else { continue };
            let i = NBASE + k;
            let n = (0..NCUST).filter(|&j| j < k && custom(j).is_some()).count();
            let (cx, cy) = (x + (n % 2) as f32 * (cw + 6.0), y + (n / 2) as f32 * 40.0);
            if cy > b.y + b.h - 36.0 {
                break;
            }
            theme::card(Rect::new(cx, cy, cw, 36.0), Some(cu.color));
            ui.text(cu.name, cx + 14.0, cy + 15.0, 14, cu.color);
            ui.text(&format!("{} + {}  ${:.0}/u  {:.0} held", prod_name(cu.a), prod_name(cu.b), prod_price(i) * g.market[i], g.stock[i]), cx + 14.0, cy + 31.0, 12, MUTED);
        }
    }
}
