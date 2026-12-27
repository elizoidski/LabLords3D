//! v7 interface: decision pop-ups, land buying, news ticker, and the Trade / Outposts / Crew / Luxury tabs.
use super::*;

/// A window with a line of its own colour around it.
pub fn epic_frame(r: Rect, accent: Color, t: f32) {
    let pulse = 0.5 + 0.5 * (t * 2.2).sin();
    theme::halo(r, theme::RAD, 26.0, rgba(accent, 0.1 + 0.05 * pulse));
    theme::panel(r);
    theme::edge(r, theme::RAD, 1.5, rgba(accent, 0.55));
}
/// What the people living on a block have to say about it (shown on the land card).
fn block_note(g: &Game, bx: usize, by: usize) -> Option<String> {
    g.block_note(bx as _, by as _)
}
impl App {
    /// The event / negotiation card. The world is frozen while it's up.
    pub fn draw_decision(&mut self) {
        let Some(d) = self.g.as_ref().and_then(|g| g.decision.clone()) else { return };
        if d.tag >= 10 {
            // v9: negotiations are face to face with a gang boss
            self.draw_haggle_talk(&d, (d.tag - 10) as usize);
            return;
        }
        if d.tag == 2 {
            self.draw_talk(&d);
            return;
        }
        let (sw, sh) = (screen_width(), screen_height());
        theme::dim(0.6);
        // a slow sweep of light behind the card
        let t = self.t;
        let accent = if d.tag == 1 { GOLD } else { c(0xff5a4a) };
        for i in 0..6 {
            let a = t * 0.12 + i as f32 * 1.047;
            let (cx, cy) = (sw / 2.0, sh / 2.0);
            draw_triangle(vec2(cx, cy), vec2(cx + a.cos() * sw, cy + a.sin() * sw), vec2(cx + (a + 0.12).cos() * sw, cy + (a + 0.12).sin() * sw), rgba(accent, 0.025));
        }
        let w = 660.0f32.min(sw - 40.0);
        let iw = w - 60.0;
        let body_h = self.ui.lines(&d.body, iw, 18) as f32 * 22.5;
        let opts_h = match &d.result { Some((res, _)) => 112.0 + res.split('\n').map(|l| self.ui.lines(l, iw, 17)).sum::<usize>() as f32 * 22.0, None => 34.0 + d.opts.len() as f32 * 50.0 };
        let h = 118.0 + body_h + opts_h;
        let r = Rect::new(((sw - w) / 2.0).round(), ((sh - h) / 2.0).max(if touch::on() { 10.0 } else { top_h() + 10.0 }).round(), w, h);
        epic_frame(r, accent, t);
        let (x, mut y) = (r.x + 30.0, r.y + 28.0);
        self.ui.pill(if d.tag == 1 { "NEGOTIATION" } else { "BREAKING" }, x, y, 12, accent);
        let ts = self.ui.fit_title(&d.title, iw, 28);
        self.ui.title(&d.title, x, r.y + 70.0, ts, lighten(accent, 0.15));
        y = self.ui.wrap(&d.body, x, r.y + 100.0, iw, 18, INK) + 6.0;
        let mut pick = None;
        if let Some((res, good)) = &d.result {
            let col = if *good { ACID } else { BAD };
            draw_rectangle(x, y - 8.0, iw, 1.0, rgba(WHITE, 0.1));
            self.ui.title(if *good { "IT PAID OFF" } else { "IT WENT WRONG" }, x, y + 22.0, 22, col);
            y += 48.0;
            for (i, line) in res.split('\n').enumerate() {
                y = self.ui.wrap(line, x, y, iw, 17, if i == 0 { INK } else { col });
            }
            if self.ui.primary(Rect::new(r.x + w - 210.0, r.y + h - 56.0, 180.0, 38.0), "Continue (Space)", col) || is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter) {
                pick = Some(0);
            }
        } else {
            self.ui.text("Choose. You won't know how it plays out until you do.", x, y, 14, MUTED);
            y += 14.0;
            let keys = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4];
            for (i, o) in d.opts.iter().enumerate() {
                let br = Rect::new(x, y, iw, 43.0);
                let hit = self.ui.option(br, i + 1, &o.label, true, accent);
                if hit || keys.get(i).map(|k| is_key_pressed(*k)).unwrap_or(false) {
                    pick = Some(i);
                }
                y += 50.0;
            }
        }        if let Some(k) = pick {
            let g = self.g.as_mut().unwrap();
            g.decide(k);
            self.play(Sfx::Click);
        }
        self.ui.pressed = false;
    }

    /// City blocks you own, and the one under the mouse with its price, while in land mode.
    pub fn draw_land(&mut self) {
        let v = self.view();
        let g = self.g.as_ref().unwrap();
        let land_mode = self.mode == Mode::Land;
        let place_mode = matches!(self.mode, Mode::Place(_));
        if !land_mode && !place_mode {
            return;
        }
        let wr = v.world_rect();
        let (bx0, by0) = ((wr.x / ROAD).floor().max(0.0) as usize, (wr.y / ROAD).floor().max(0.0) as usize);
        let (bx1, by1) = (((wr.x + wr.w) / ROAD).ceil().min(LN as f32) as usize, ((wr.y + wr.h) / ROAD).ceil().min(LN as f32) as usize);
        let z = v.z;
        let mut labels = vec![];
        for by in by0..by1 {
            for bx in bx0..bx1 {
                let (wx, wy) = (bx as f32 * ROAD, by as f32 * ROAD);
                let o = g.land_owner(bx, by);
                if o == 0 {
                    v.quad(wx + 2.0, wy + 2.0, ROAD - 4.0, ROAD - 4.0, rgba(ACID, 0.07), rgba(ACID, 0.55), 2.0);
                } else if land_mode {
                    let r = richness(bx, by);
                    let col = if r > 1.3 { GOLD } else if r > 1.05 { c(0x7fd8ff) } else if r > 0.85 { c(0x9aa59a) } else { c(0x6a5a4a) };
                    v.quad(wx + 5.0, wy + 5.0, ROAD - 10.0, ROAD - 10.0, BLANK, rgba(col, 0.3), 1.0);
                    // v9: every block you could buy right now shows its price
                    let buyable = match g.can_buy_land(bx, by) {
                        Ok(_) => Some(true),
                        Err(e) if e.starts_with("Costs") => Some(false),
                        _ => None,
                    };
                    if let Some(afford) = buyable {
                        let bc = if afford { GOLD } else { rgba(GOLD, 0.45) };
                        let pulse = 0.5 + 0.5 * (self.t * 3.0).sin();
                        v.quad(wx + 3.0, wy + 3.0, ROAD - 6.0, ROAD - 6.0, rgba(GOLD, if afford { 0.07 + 0.05 * pulse } else { 0.03 }), bc, 2.5);
                        labels.push((bx, by, afford));
                    }
                }
            }
        }
        // price tags on top of every outline
        for (bx, by, afford) in labels {
            let (cx, cy) = v.w2s((bx as f32 + 0.5) * ROAD, (by as f32 + 0.5) * ROAD);
            if cy < top_h() + 40.0 || cx > screen_width() - self.side_w() {
                continue;
            }
            let price = fmt_cash(g.land_price(bx, by));
            let col = if afford { GOLD } else { theme::mix(GOLD, MUTED, 0.6) };
            let big = ROAD * z > 170.0;
            let fs = if big { 18 } else { 14 };
            if ROAD * z < 80.0 {
                continue;
            }
            let area = areas::area(bx as i32, by as i32).name;
            let use_s = format!("{}% room to build", (areas::usable(bx as i32, by as i32) * 100.0).round() as i32);
            let pw = self.ui.measure(&price, fs);
            let w = if big { pw.max(self.ui.measure(area, 13)).max(self.ui.measure(&use_s, 12)) } else { pw } + 24.0;
            let h = if big { 58.0 } else { 24.0 };
            let b = Rect::new((cx - w / 2.0).round(), (cy - h / 2.0).round(), w, h);
            theme::glass(b, 8.0, 0.95);
            theme::edge(b, 8.0, 1.0, rgba(col, 0.55));
            self.ui.text_c(&price, cx, b.y + if big { 21.0 } else { 17.0 }, fs, col);
            if big {
                self.ui.text_c(area, cx, b.y + 36.0, 13, INK);
                self.ui.text_c(&use_s, cx, b.y + 50.0, 12, MUTED);
            }
        }
        // a finger picks a block and gets its card at the side
        let phone = touch::on();
        if !land_mode || (!phone && self.over_ui(self.ui.mouse)) {
            return;
        }
        let (wx, wy) = v.s2w(self.ui.mouse.x, self.ui.mouse.y);
        if let Some((bx, by)) = if phone { self.tch.block } else { bidx(wx, wy) } {
            let (lx, ly) = (bx as f32 * ROAD, by as f32 * ROAD);
            let res = g.can_buy_land(bx, by);
            let mine = g.land_owner(bx, by) == 0;
            let col = match &res { Ok(_) => ACID, Err(_) if mine => ACID, Err(_) => BAD };
            v.quad(lx, ly, ROAD, ROAD, rgba(col, 0.12), col, 3.0);
            if phone {
                return;
            }
            // everything worth knowing before you pay
            let a = areas::area(bx as i32, by as i32);
            let facts: Vec<_> = self.block_facts(bx, by).into_iter().filter(|f| f.0 != "Price").collect();
            let note = block_note(g, bx, by);
            let last = match &res {
                Ok(p) => format!("Click to buy for {}", fmt_cash(*p)),
                Err(e) if !mine && e.starts_with("Costs") => format!("{}, you have {}", e, fmt_cash(g.cash[0])),
                Err(e) => e.clone(),
            };
            let (w, iw) = (308.0, 280.0);
            let h = 74.0 + self.ui.lines(a.desc, iw, 14) as f32 * 17.5 + facts.len() as f32 * 20.0 + note.as_ref().map_or(0.0, |n| self.ui.lines(n, iw, 14) as f32 * 17.5 + 6.0) + (self.ui.lines(&last, iw, 15) as f32 - 1.0) * 18.75;
            let (sw, sh) = (screen_width() - self.side_w(), screen_height());
            let mx = if self.ui.mouse.x + 22.0 + w > sw - 8.0 { self.ui.mouse.x - 22.0 - w } else { self.ui.mouse.x + 22.0 };
            let my = (self.ui.mouse.y + 12.0).min(sh - h - 10.0).max(top_h() + 10.0);
            let b = Rect::new(mx.round(), my.round(), w, h);
            theme::panel(b);
            let x = b.x + 14.0;
            let nm = a.name.to_uppercase();
            self.ui.title(&nm, x, b.y + 26.0, self.ui.fit_title(&nm, iw, 16), INK);
            let mut y = self.ui.wrap(a.desc, x, b.y + 46.0, iw, 14, MUTED) + 4.0;
            for (n, val, vc) in &facts {
                self.ui.text(n, x, y, 14, DIM);
                let nw = self.ui.measure(n, 14) + 10.0;
                self.ui.text_r(&ui9::clip(&self.ui, val, iw - nw, 14), x + iw, y, 14, *vc);
                y += 20.0;
            }
            if let Some(n) = &note {
                y = self.ui.wrap(n, x, y, iw, 14, GOLD) + 6.0;
            }
            draw_rectangle(x, y - 11.0, iw, 1.0, rgba(WHITE, 0.1));
            self.ui.wrap(&last, x, y + 7.0, iw, 15, col);
        }
    }
    /// Headlines and running effects under the top bar.
    pub fn draw_news(&mut self) {
        let sw = screen_width() - self.side_w();
        let y = top_h();
        let h = 24.0;
        if touch::on() {
            self.tch.covers(Rect::new(0.0, y, sw, 20.0));
        }
        let g = self.g.as_ref().unwrap();
        let mods: Vec<(String, bool)> = g
            .mods
            .iter()
            .map(|m| {
                let what = match m.k {
                    ModK::Income => "income",
                    ModK::DealPay => "deal pay",
                    ModK::DealQty => "deal size",
                    ModK::Build => "build cost",
                    ModK::Heat => "heat",
                };
                let good = if matches!(m.k, ModK::Build | ModK::Heat) { m.mult < 1.0 } else { m.mult > 1.0 };
                (format!("{} {:+.0}% {}", what, (m.mult - 1.0) * 100.0, clock(m.t)), good)
            })
            .collect();
        if g.newsfeed.is_empty() && mods.is_empty() {
            return;
        }
        draw_rectangle(0.0, y, sw, h, Color::new(0.03, 0.045, 0.06, 0.86));
        draw_rectangle(0.0, y + h - 1.0, sw, 1.0, Color::new(0.82, 0.92, 1.0, 0.08));
        theme::fill(Rect::new(0.0, y, 58.0, h - 1.0), 0.0, c(0xd03a40), c(0xa82a32));
        self.ui.text("NEWS", 12.0, y + 17.0, 14, WHITE);
        // effect chips on the right
        let mut rx = sw - 8.0;
        for (s, good) in mods.iter().rev() {
            let w = self.ui.measure(s, 12) + 16.0;
            rx -= w;
            self.ui.pill(s, rx, y + 11.5, 12, if *good { ACID } else { BAD });
            rx -= 5.0;
        }        // scrolling headlines
        let text: String = g.newsfeed.iter().rev().map(|n| n.0.as_str()).collect::<Vec<_>>().join("     //     ");
        if text.is_empty() {
            return;
        }
        let tw = self.ui.measure(&text, 15) + 120.0;
        let strip = Rect::new(66.0, y, (rx - 70.0).max(50.0), h - 1.0);
        let off = (self.t * 60.0) % (tw + strip.w);
        theme::clip_on(strip);
        self.ui.text(&text, strip.x + strip.w - off, y + 17.0, 15, c(0xd5dfe8));
        theme::clip_off();
    }
    // ---------- Empire tabs ----------
    pub fn emp_trade(&mut self, b: Rect) {
        let ui = &mut self.ui;
        let g = self.g.as_mut().unwrap();
        let (x, mut y, w) = (b.x, b.y + 4.0, b.w);
        y = ui.wrap("Gangs offer contracts that swing your money hard. Supply runs pay every minute but you must deliver. Ventures can double your stake, or vanish. Leases rent out your turf. Buyouts pay big now and cost you later.", x, y + 12.0, w, 14, MUTED) + 4.0;
        y = ui.head("OFFERS", &format!("a new one about every 35s, {} of 3 running", g.contracts.len()), x, y, w);
        let mut sign = None;
        if g.contract_offers.is_empty() {
            ui.text("No gang wants to talk business right now.", x, y + 14.0, 15, INK);
            y += 24.0;
        }
        for (i, ct) in g.contract_offers.iter().enumerate() {
            theme::card(Rect::new(x, y, w, 52.0), Some(FAC[ct.f].c));
            ui.text(&format!("{} with {}", CONTRACT_NAMES[ct.kind as usize].to_uppercase(), fname(ct.f)), x + 16.0, y + 18.0, 15, FAC[ct.f].c);
            ui.text_r(&format!("{}s left", ct.life as i32), x + w - 108.0, y + 18.0, 13, MUTED);
            let s = ui9::clip(ui, &Game::contract_desc(ct), w - 126.0, 14);
            ui.text(&s, x + 16.0, y + 40.0, 14, INK);
            if ui.button(Rect::new(x + w - 96.0, y + 10.0, 88.0, 32.0), "Sign", g.contracts.len() < 3, ACID) {
                sign = Some(i);
            }
            y += 56.0;
        }
        if let Some(i) = sign {
            if g.contract_offers[i].kind != 1 || confirm_twice(&mut self.confirm, &format!("sign{}", i), g, &format!("invest {}", fmt_cash(g.contract_offers[i].amt))) {
                g.sign_contract(i);
            }
        }
        y += 6.0;
        y = ui.head("ACTIVE CONTRACTS", "", x, y, w);
        if g.contracts.is_empty() {
            ui.text("None.", x, y + 14.0, 15, INK);
            y += 22.0;
        }
        for c in &g.contracts {
            let l = match c.kind {
                0 => format!("{}: {} {} a minute to {} for ${} each time ({} left, next in {}s)", CONTRACT_NAMES[0], c.qty as i32, prod_name(c.prod), fname(c.f), c.amt as i64, c.left as i32, c.tick as i32),
                1 => format!("{}: ${} with {}, pays out in {}", CONTRACT_NAMES[1], c.amt as i64, fname(c.f), clock(c.left)),
                _ => format!("{}: ${} a minute from {} ({} left)", CONTRACT_NAMES[2], c.amt as i64, fname(c.f), c.left as i32),
            };
            y = ui.wrap(&l, x, y + 14.0, w, 14, INK) - 11.0;
        }
        y += 10.0;
        y = ui.head("GANG PACTS", "rivals trading with each other move your prices", x, y, w);
        if g.pacts.is_empty() {
            ui.text("No pacts between rivals right now.", x, y + 14.0, 15, INK);
        }
        for p in &g.pacts {
            ui.text(&format!("{} and {} are trading together ({} left)", fname(p.0), fname(p.1), clock(p.2)), x, y + 14.0, 14, GOLD);
            y += 20.0;
        }
    }

    pub fn emp_outposts(&mut self, b: Rect) {
        let ui = &mut self.ui;
        let g = self.g.as_mut().unwrap();
        let (x, mut y, w) = (b.x, b.y + 4.0, b.w);
        y = ui.wrap("Open a selling outpost inside an ally's turf. It sells your best stock for clean cash at 2.2x street price. From an outpost you can plan sabotage on any gang: it takes three stages and about 5.5 minutes, and if it fails they find out.", x, y + 12.0, w, 14, MUTED) + 4.0;
        ui.text(&format!("Outposts have earned you {} so far. Next outpost costs {}.", fmt_cash(g.outpost_paid), fmt_cash(g.outpost_cost())), x, y + 12.0, 15, ACID);
        y += 24.0;
        let mut act: Option<(u8, usize, u8)> = None;
        let allies: Vec<usize> = (1..NG).filter(|&f| g.alive[f] && g.ally[0][f]).collect();
        if allies.is_empty() {
            ui.text("You have no allies. Make one in the Gangs tab first.", x, y + 14.0, 15, GOLD);
            y += 26.0;
        }
        for f in allies {
            theme::card(Rect::new(x, y, w, 36.0), Some(FAC[f].c));
            let open = g.outpost_in(f).map(|e| e.lvl);
            ui.text(fname(f), x + 16.0, y + 23.0, 16, FAC[f].c);
            match open {
                Some(l) => {
                    ui.text(&format!("Outpost open (level {}). Select it on the map to upgrade.", l), x + 220.0, y + 23.0, 14, INK);
                }
                None => {
                    let r = g.can_outpost(f);
                    let l = match &r { Ok(c) => format!("Open {}", fmt_k(*c)), Err(e) => e.clone() };
                    if ui.button(Rect::new(x + w - 170.0, y + 3.0, 162.0, 30.0), &l, r.is_ok(), ACID) {
                        act = Some((0, f, 0));
                    }
                }
            }
            y += 40.0;
        }
        y += 6.0;
        y = ui.head("SABOTAGE PLANS", "", x, y, w);
        for (i, s) in g.sabos.iter().enumerate() {
            theme::card(Rect::new(x, y, w, 50.0), Some(FAC[s.foe].c));
            ui.text(&format!("{} on {}", SABO_NAMES[s.kind as usize], fname(s.foe)), x + 16.0, y + 18.0, 15, INK);
            ui.text(&format!("Stage {}/4: {}", s.stage + 1, SABO_STAGES[s.stage as usize]), x + 16.0, y + 38.0, 14, GOLD);
            if s.stage < 3 {
                let need = SABO_TIME[s.stage as usize];
                bar(x + w * 0.5, y + 32.0, w * 0.3, s.t / need, GOLD);
                if s.stage == 2 {
                    ui.text(&format!("{} of 3 crew there", s.units.len()), x + w * 0.5, y + 24.0, 13, MUTED);
                }
            } else {
                ui.text(&format!("{}% odds", (g.sabo_odds(s) * 100.0) as i32), x + w * 0.5, y + 30.0, 16, ACID);
                if ui.button(Rect::new(x + w - 160.0, y + 9.0, 152.0, 32.0), "GIVE THE WORD", true, BAD) {
                    act = Some((2, i, 0));
                }
            }
            y += 54.0;
        }
        if g.sabos.is_empty() {
            ui.text("No plans running.", x, y + 14.0, 15, INK);
            y += 22.0;
        }
        y += 6.0;
        y = ui.head("PLAN A NEW ONE", "costs about a minute of your income up front", x, y, w);
        let bw = (w - 150.0) / 4.0;
        for f in 1..NG {
            if !g.alive[f] || y > b.y + b.h - 30.0 {
                continue;
            }
            ui.text(fname(f), x, y + 20.0, 14, FAC[f].c);
            let ok = g.can_sabo(f);
            for k in 0..4u8 {
                let l = format!("{} {}", SABO_NAMES[k as usize].split(' ').next().unwrap_or(""), fmt_k(g.sabo_cost(k)));
                if ui.button(Rect::new(x + 150.0 + k as f32 * bw, y + 2.0, bw - 4.0, 26.0), &l, ok.is_ok() && g.cash[0] >= g.sabo_cost(k), BAD) {
                    act = Some((1, f, k));
                }
            }
            y += 30.0;
        }
        match act {
            Some((0, f, _)) => {
                g.open_outpost(f);
            }
            Some((1, f, k)) => {
                g.start_sabo(f, k);
            }
            Some((2, i, _)) => {
                if confirm_twice(&mut self.confirm, &format!("sabo{}", i), g, "give the word on the sabotage") {
                    g.execute_sabo(i);
                }
            }
            _ => {}
        }
    }

    pub fn emp_crew(&mut self, b: Rect) {
        let ui = &mut self.ui;
        let g = self.g.as_mut().unwrap();
        let (x, mut y, w) = (b.x, b.y + 4.0, b.w);
        let has = g.has_academy();
        y = ui.wrap("Train your crews up to level 10 in three areas. Every crew type upgrades on its own. The Crew academy (Base tab) also trains specialists: Spies make covert ops and sabotage safer, Couriers raise what deals and outposts pay, Engineers repair and speed up buildings on their own.", x, y + 12.0, w, 14, MUTED) + 4.0;
        if !has {
            ui.text("Build a Crew academy (Base tab, Compound 2) to unlock crew upgrades.", x, y + 14.0, 16, GOLD);
            y += 26.0;
        }
        let cols = ["Health", "Damage", "Speed"];
        let cw = (w - 170.0) / 3.0;
        for (k, n) in cols.iter().enumerate() {
            ui.text(n, x + 170.0 + k as f32 * cw, y + 14.0, 15, MUTED);
        }
        y += 22.0;
        let mut buy = None;
        for ut in CREW_TYPES.iter() {
            if y > b.y + b.h - 28.0 {
                break;
            }
            let n = g.ents.iter().filter(|e| e.f == 0 && e.ut() == Some(*ut)).count();
            theme::card(Rect::new(x, y, w, 30.0), None);
            ui.text(&format!("{} ({})", ut.d().name, n), x + 8.0, y + 20.0, 15, INK);
            for k in 0..3 {
                let l = g.crew_up[*ut as usize][k];
                let bx = x + 170.0 + k as f32 * cw;
                for p in 0..CREW_UP_MAX {
                    draw_rectangle(bx + p as f32 * 6.0, y + 8.0, 4.0, 14.0, if p < l { ACID } else { c(0x2c3844) });
                }
                let label = if l >= CREW_UP_MAX { "MAX".to_string() } else { fmt_k(crew_up_cost(*ut, k, l)) };
                let ok = has && l < CREW_UP_MAX && g.cash[0] >= crew_up_cost(*ut, k, l);
                if ui.button(Rect::new(bx + 64.0, y + 2.0, cw - 70.0, 26.0), &label, ok, ACID) {
                    buy = Some((*ut, k));
                }
            }
            y += 33.0;
        }
        if let Some((ut, k)) = buy {
            g.buy_crew_up(ut, k);
        }
    }

    pub fn emp_lux(&mut self, b: Rect) {
        let ui = &mut self.ui;
        let g = self.g.as_mut().unwrap();
        let (x, mut y, w) = (b.x, b.y + 4.0, b.w);
        ui.text(&format!("Lifetime earnings: {}    Land owned: {} blocks", fmt_cash(g.earned), g.land_count()), x, y + 14.0, 16, GOLD);
        y += 26.0;
        let mut buy = None;
        let cw = (w - 8.0) / 2.0;
        for i in 0..LUXURY.len() {
            let (cx, cy) = (x + (i % 2) as f32 * (cw + 8.0), y + (i / 2) as f32 * 78.0);
            let got = g.lux[i];
            let row = Rect::new(cx, cy, cw, 72.0);
            if got { theme::card_hot(row, GOLD) } else { theme::card(row, None) }
            ui.text(LUXURY[i].d.name, cx + 10.0, cy + 19.0, 16, if got { GOLD } else { INK });
            // wrap the effect into up to three lines left of the button
            let mut ly = cy + 36.0;
            let mut line = String::new();
            for word in LUXURY[i].effect.split(' ') {
                let trial = if line.is_empty() { word.to_string() } else { format!("{} {}", line, word) };
                if ui.measure(&trial, 13) > cw - 140.0 && !line.is_empty() {
                    ui.text(&line, cx + 10.0, ly, 13, MUTED);
                    ly += 15.0;
                    line = word.to_string();
                } else {
                    line = trial;
                }
            }
            ui.text(&line, cx + 10.0, ly, 13, MUTED);
            if got {
                ui.pill("OWNED", cx + cw - 70.0, cy + 36.0, 12, GOLD);
            } else if ui.button(Rect::new(cx + cw - 122.0, cy + 26.0, 112.0, 30.0), &fmt_cash(LUXURY[i].cost), g.cash[0] >= LUXURY[i].cost, GOLD) {
                buy = Some(i);
            }
        }
        if let Some(i) = buy {
            if confirm_twice(&mut self.confirm, &format!("lux{}", i), g, &format!("buy the {} for {}", LUXURY[i].d.name, fmt_cash(LUXURY[i].cost))) {
                g.buy_lux(i);
            }
        }
    }
}

pub fn bar(x: f32, y: f32, w: f32, p: f32, col: Color) {
    theme::meter(Rect::new(x, y, w, 6.0), p, col);
}
pub fn fmt_k(v: f32) -> String {
    if v >= 1_000_000.0 {
        format!("${:.2}M", v / 1_000_000.0)
    } else if v >= 10000.0 {
        format!("${:.1}k", v / 1000.0)
    } else {
        fmt_cash(v)
    }
}
