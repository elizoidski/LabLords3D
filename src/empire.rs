//! The Empire panel (G): street deals, overseas shipping, laundering fronts, gang diplomacy, hits and rep.
use super::*;

pub const EMP_TABS: [&str; 21] = ["Deals", "Shipping", "Dark Web", "Fronts", "Gangs", "Police", "Hits", "R&D", "Rep", "Ops", "Trade", "Outposts", "Crew", "Luxury", "Market", "Arms", "Rivals", "Mix Lab", "Goals", "Stocks", "Clients"];

use crate::ui7::{bar, fmt_k};

/// The tabs in the order they are listed, by group.
const GROUPS: [(&str, &[usize]); 5] = [("BUSINESS", &[0, 20, 1, 2, 10, 11]), ("MONEY", &[3, 14, 19, 13]), ("POWER", &[4, 16, 6, 9, 5, 15]), ("LAB", &[7, 17]), ("PEOPLE", &[12, 8, 18])];
const TAB_IC: [Ic; 21] = [Ic::Tag, Ic::Plane, Ic::Globe, Ic::Shop, Ic::Gangs, Ic::Shield, Ic::Aim, Ic::Flask, Ic::Star, Ic::Eye, Ic::Paper, Ic::Mast, Ic::Crew, Ic::Gem, Ic::Chart, Ic::Crate, Ic::Swords, Ic::Drops, Ic::Trophy, Ic::Candles, Ic::Chat];
/// What each tab is for, next to its name.
const TAB_SAY: [&str; 21] = ["Sell what your labs make", "Big loads overseas", "Orders from all over the world", "Wash dirty money", "Friends and enemies", "Heat, raids and bribes", "Send a hitter", "Upgrades and new blends", "Your name on the street", "Sneak in and steal", "Contracts with other gangs", "Sell inside allied turf", "Make every crew tougher", "Spend it, show it", "Street prices", "Gear and gun crates", "Lean on the other bosses", "Invent your own product", "Acts and street jobs", "Buy low, sell high", "The people you sell to"];
/// Width of the list of tabs.
const NAV: f32 = 172.0;

impl App {
    pub fn empire_rect(&self) -> Rect {
        let (sw, sh) = (screen_width(), screen_height());
        if touch::on() {
            return Rect::new(0.0, top_h(), sw, sh - top_h());
        }
        let w = (sw - self.side_w() - 24.0).min(1048.0);
        // leave room under it for messages
        let h = (sh - top_h() - 122.0).min(760.0);
        Rect::new(((sw - self.side_w() - w) / 2.0).round(), top_h() + 34.0, w, h)
    }

    pub fn draw_empire(&mut self) {
        let Some(tab) = self.panel else {
            self.ui.snap("empire", 0.0);
            return;
        };
        let badge = |g: &Game, i: usize| match i {
            0 => {
                let free = g.active.iter().filter(|d| d.route == 0).count() < g.deal_slots();
                g.offers.iter().filter(|d| free && g.stock[d.lab] >= d.qty).count()
            }
            4 => g.reqs.len(),
            10 => g.contract_offers.len(),
            _ => 0,
        };
        let counts: Vec<usize> = (0..EMP_TABS.len()).map(|i| badge(self.g.as_ref().unwrap(), i)).collect();
        if touch::on() {
            let order: Vec<usize> = GROUPS.iter().flat_map(|g| g.1).copied().collect();
            if let Some(i) = self.phone_empire(tab, &order, &TAB_IC, &counts) {
                self.panel = Some(i);
                self.play(Sfx::Click);
            }
            return;
        }
        let r = self.empire_rect();
        let k = self.ui.glide("empire", 1.0, 16.0);
        theme::push_open(r, k);
        theme::panel(r);
        // the list of tabs, in groups
        theme::fill(Rect::new(r.x + 1.0, r.y + 1.0, NAV, r.h - 2.0), theme::RAD - 1.0, Color::new(0.0, 0.0, 0.0, 0.24), Color::new(0.0, 0.0, 0.0, 0.3));
        draw_rectangle(r.x + NAV, r.y + 1.0, 1.0, r.h - 2.0, Color::new(0.82, 0.92, 1.0, 0.08));
        let hh = if r.h < 600.0 { 17.0 } else { 23.0 };
        let rh = ((r.h - 14.0 - hh * GROUPS.len() as f32) / EMP_TABS.len() as f32).min(26.0);
        let mut y = r.y + 7.0;
        let mut go = None;
        for (name, tabs) in GROUPS {
            self.ui.text(name, r.x + 14.0, y + hh - 5.0, 11, DIM);
            y += hh;
            for &i in tabs {
                let b = Rect::new(r.x + 7.0, y, NAV - 13.0, rh - 1.0);
                let on = i == tab;
                let (hov, hit) = self.ui.click(b);
                let lit = self.ui.glide(&format!("nav{i}"), if hov || on { 1.0 } else { 0.0 }, 18.0);
                if on {
                    theme::fill(b, 5.0, rgba(ACID, 0.22), rgba(ACID, 0.13));
                    theme::fill(Rect::new(b.x, b.y + 4.0, 3.0, b.h - 8.0), 1.5, ACID, ACID);
                } else if lit > 0.0 {
                    theme::fill(b, 5.0, rgba(WHITE, 0.07 * lit), rgba(WHITE, 0.04 * lit));
                }
                let col = if on { lighten(ACID, 0.35) } else { theme::mix(MUTED, INK, 0.35 + 0.65 * lit) };
                let cy = b.y + b.h / 2.0;
                icon(TAB_IC[i], b.x + 17.0, cy, 14.0, if on { ACID } else { theme::mix(MUTED, INK, 0.4 * lit) });
                self.ui.text(EMP_TABS[i], b.x + 31.0, cy + 5.0, 15, col);
                if counts[i] > 0 {
                    let s = counts[i].to_string();
                    let bw = self.ui.measure(&s, 12) + 11.0;
                    theme::fill(Rect::new(b.x + b.w - 26.0 - bw, cy - 7.5, bw, 15.0), 7.5, rgba(GOLD, 0.9), rgba(GOLD, 0.8));
                    self.ui.text_c(&s, b.x + b.w - 26.0 - bw / 2.0, cy + 4.3, 12, c(0x241a04));
                }
                if i < 10 {
                    self.ui.text_c(&format!("{}", (i + 1) % 10), b.x + b.w - 12.0, cy + 4.3, 12, DIM);
                }
                if hit {
                    go = Some(i);
                }
                y += rh;
            }
        }
        // header
        let bx = r.x + NAV + 18.0;
        let bw = r.w - NAV - 34.0;
        icon(TAB_IC[tab], bx + 12.0, r.y + 28.0, 22.0, ACID);
        let nm = EMP_TABS[tab].to_uppercase();
        let tw = self.ui.title(&nm, bx + 34.0, r.y + 36.0, 22, INK);
        self.ui.text(TAB_SAY[tab], bx + 34.0 + tw + 14.0, r.y + 35.0, 15, MUTED);
        let shut = self.ui.icon_button(Rect::new(r.x + r.w - 42.0, r.y + 13.0, 30.0, 30.0), Ic::Cross, false, BAD, "Close (G or Esc)");
        let (cash, dirty) = {
            let g = self.g.as_ref().unwrap();
            (g.cash[0], g.dirty)
        };
        let mut hx = r.x + r.w - 58.0;
        for (s, note, col) in [(fmt_k(dirty), "dirty", GOLD), (fmt_k(cash), "clean", ACID)] {
            hx -= self.ui.text_r(note, hx, r.y + 34.0, 13, MUTED) + 5.0;
            hx -= self.ui.text_r(&s, hx, r.y + 34.0, 17, col) + 18.0;
        }
        draw_rectangle(bx, r.y + 55.0, bw, 1.0, Color::new(0.82, 0.92, 1.0, 0.1));
        let body0 = Rect::new(bx, r.y + 64.0, bw - 8.0, r.h - 74.0);
        // v9: every tab except Fronts and Gangs (which page by rows) scrolls by pixels
        // inside a clipped area, so tall tabs never spill out of the panel
        let pix = tab != 3 && tab != 4;
        let off = if pix { self.ui.glide(&format!("scroll{tab}"), self.emp_scroll as f32 * 40.0, 20.0).round() } else { 0.0 };
        let body = Rect::new(body0.x, body0.y - off, body0.w, body0.h);
        let clip = Rect::new(body0.x - 6.0, body0.y - 4.0, body0.w + 12.0, body0.h);
        if pix {
            theme::clip_on(clip);
            self.ui.clip = Some(clip);
            self.ui.maxy.set(0.0);
        }
        self.emp_tab(tab, body);
        if pix {
            theme::clip_off();
            self.ui.clip = None;
            let bottom = self.ui.maxy.get() + off + 12.0;
            let over = bottom - (clip.y + clip.h);
            let max_scroll = if over > 0.0 { (over / 40.0).ceil() as usize } else { 0 };
            if self.emp_scroll > max_scroll {
                self.emp_scroll = max_scroll;
            }
            if max_scroll > 0 {
                // more below: fade the edge and show where you are
                if self.emp_scroll < max_scroll {
                    theme::vfade(clip.x, clip.y + clip.h - 26.0, clip.w, 26.0, rgba(theme::PANEL_LO, 0.0), rgba(theme::PANEL_LO, 0.96));
                }
                let (track, sx) = (clip.h - 8.0, r.x + r.w - 11.0);
                let total = clip.h + max_scroll as f32 * 40.0;
                let bh = (track * clip.h / total).max(30.0);
                let by = clip.y + 4.0 + (track - bh) * (off / (max_scroll as f32 * 40.0)).min(1.0);
                theme::fill(Rect::new(sx, clip.y + 4.0, 5.0, track), 2.5, theme::WELL, theme::WELL);
                theme::fill(Rect::new(sx, by, 5.0, bh), 2.5, rgba(ACID, 0.85), rgba(ACID, 0.6));
            }
        }
        theme::pop();
        if let Some(i) = go {
            self.panel = Some(i);
            self.emp_scroll = 0;
            self.play(Sfx::Click);
        }
        if shut {
            self.panel = None;
            self.play(Sfx::Click);
        }
    }
    pub fn emp_tab(&mut self, tab: usize, body: Rect) {
        match tab {
            0 => self.emp_deals(body),
            1 => self.emp_ship(body),
            2 => self.emp_dw(body),
            3 => self.emp_fronts(body),
            4 => self.emp_gangs(body),
            5 => self.emp_police(body),
            6 => self.emp_hits(body),
            7 => self.emp_rnd(body),
            9 => self.emp_ops(body),
            10 => self.emp_trade(body),
            11 => self.emp_outposts(body),
            12 => self.emp_crew(body),
            13 => self.emp_lux(body),
            14 => self.emp_market(body),
            15 => self.emp_arms(body),
            16 => self.emp_rivals(body),
            17 => self.emp_mix(body),
            18 => self.emp_goals(body),
            19 => self.emp_stocks(body),
            20 => self.emp_clients(body),
            _ => self.emp_rep(body),
        }
    }

    fn emp_deals(&mut self, b: Rect) {
        let ui = &mut self.ui;
        let g = self.g.as_mut().unwrap();
        let (x, mut y, w) = (b.x, b.y + 4.0, b.w);
        // stock
        y = ui.head("STOCK", &format!("room for {} of each, more with Stash houses and Safehouses", g.stock_cap() as i32), x, y, w);
        let held: Vec<usize> = (0..NPROD).filter(|&i| g.stock[i] >= 1.0).collect();
        if held.is_empty() {
            ui.text("Nothing in stock yet. Labs fill the stash over time.", x, y + 14.0, 16, INK);
            y += 24.0;
        } else {
            // v9: column width from the widest label so names never run into each other
            let widest = held.iter().map(|&i| ui.measure(&format!("{} {}  {}%^", prod_name(i), g.stock[i] as i32, (g.market[i] * 100.0) as i32), 14)).fold(0.0f32, f32::max);
            let per = ((w / (widest + 30.0)) as usize).max(1);
            let cw = w / per as f32;
            for (n, &i) in held.iter().enumerate() {
                let cx = x + (n % per) as f32 * cw;
                let cy = y + (n / per) as f32 * 22.0;
                draw_circle(cx + 5.0, cy + 7.0, 5.0, prod_color(i));
                let m = g.market[i];
                let arrow = if m > 1.08 { "^" } else if m < 0.92 { "v" } else { "" };
                ui.text(&format!("{} {}  {}%{}", prod_name(i), g.stock[i] as i32, (m * 100.0) as i32, arrow), cx + 16.0, cy + 12.0, 14, if m > 1.08 { ACID } else if m < 0.92 { c(0xffb3ba) } else { INK });
            }
            y += ((held.len() + per - 1) / per) as f32 * 22.0 + 4.0;
        }
        // offers
        let slots = g.deal_slots();
        let busy = g.active.iter().filter(|d| d.route == 0).count();
        y += 10.0;
        y = ui.head("BUYERS", &format!("{} of {} street deals running, more at higher rep", busy, slots), x, y, w);
        let mut take = None;
        let mut haggle = None;
        for (i, d) in g.offers.iter().enumerate() {
            let row = Rect::new(x, y, w, 46.0);
            theme::card_a(row, Some(prod_color(d.lab)), if ui.hover(row) { 0.5 } else { 0.0 });
            let have = g.stock[d.lab];
            let nw = ui.text(&ui9::clip(ui, &d.buyer, w - 470.0, 16), x + 16.0, y + 20.0, 16, INK);
            let boss = Game::boss_of(d);
            if d.npc.is_some() || boss.is_some() {
                // a gang boss, or somebody you met in the street
                let gc = boss.map(|f| FAC[f].c).unwrap_or(GOLD);
                icon(if boss.is_some() { Ic::Crown } else { Ic::Pin }, x + 16.0 + nw + 13.0, y + 14.0, 12.0, gc);
                ui.text(&ui9::clip(ui, &crate::folk::deal_note(g, d), w - 440.0 - nw, 13), x + 16.0 + nw + 22.0, y + 19.0, 13, gc);
            }
            ui.text(&format!("wants {} {} (you have {})", d.qty as i32, prod_name(d.lab), have as i32), x + 16.0, y + 38.0, 14, if have >= d.qty { MUTED } else { c(0xffb3ba) });
            ui.text_r(&fmt_k(d.pay), x + w - 206.0, y + 21.0, 18, GOLD);
            ui.text_r(&format!("takes {}s, offer ends in {}s", d.dur as i32, d.life as i32), x + w - 206.0, y + 38.0, 13, MUTED);
            let ok = have >= d.qty && busy < slots;
            if ui.button(Rect::new(x + w - 94.0, y + 8.0, 86.0, 30.0), "Deal", ok, ACID) {
                take = Some(i);
            }
            if ui.button(Rect::new(x + w - 188.0, y + 8.0, 88.0, 30.0), "Haggle", ok, GOLD) {
                haggle = Some(i);
            }
            y += 51.0;
        }
        if let Some(i) = take {
            g.accept_deal(i);
        }
        if let Some(i) = haggle {
            g.haggle(i);
        }
        // active
        y += 6.0;
        y = ui.head("IN PROGRESS", "pays dirty money: wash it through Fronts", x, y, w);
        let act: Vec<Deal> = g.active.iter().filter(|d| d.route == 0).cloned().collect();
        if act.is_empty() {
            ui.text("No deals running.", x, y + 14.0, 15, INK);
        }
        for d in act {
            ui.text(&format!("{} {} to {} - {}", d.qty as i32, prod_name(d.lab), d.buyer, fmt_k(d.pay)), x, y + 14.0, 15, INK);
            bar(x + w * 0.6, y + 6.0, w * 0.4, d.t / d.dur, GOLD);
            y += 22.0;
        }
    }

    fn emp_ship(&mut self, b: Rect) {
        let ui = &mut self.ui;
        let g = self.g.as_mut().unwrap();
        let (x, mut y, w) = (b.x, b.y + 4.0, b.w);
        let (air, sea) = (g.hub_lvl(1), g.hub_lvl(2));
        let intro = "Ship big loads to other countries. A Private airstrip (Compound 2) flies mid-size loads fast. A Shipping port (Compound 3) moves huge loads slowly for the best margins. Customs can seize a load: upgrading the hub lowers the risk and adds a slot.";
        y = ui.wrap(intro, x, y + 12.0, w, 15, MUTED) + 6.0;
        ui.text(&format!("Airstrip: {}    Port: {}", if air > 0 { format!("level {} ({} slots)", air, air) } else { "none".into() }, if sea > 0 { format!("level {} ({} slots)", sea, sea) } else { "none".into() }), x, y + 10.0, 16, INK);
        y += 26.0;
        if air == 0 && sea == 0 {
            ui.text("Build one from the Base tab to unlock overseas buyers.", x, y + 14.0, 17, GOLD);
            return;
        }
        let mut take = None;
        for (i, d) in g.ov_offers.iter().enumerate() {
            let rc = if d.route == 1 { c(0x8fd3ff) } else { c(0x4a9fd8) };
            theme::card(Rect::new(x, y, w, 42.0), Some(rc));
            let have = g.stock[d.lab];
            ui.text(&format!("{} to {}", if d.route == 1 { "AIR" } else { "SEA" }, d.dest), x + 16.0, y + 18.0, 16, rc);
            ui.text(&format!("{} {} (you have {})  customs risk {}%", d.qty as i32, prod_name(d.lab), have as i32, (d.risk * 100.0).round() as i32), x + 16.0, y + 35.0, 14, if have >= d.qty { MUTED } else { c(0xffb3ba) });
            ui.text_r(&fmt_k(d.pay), x + w - 106.0, y + 19.0, 18, GOLD);
            ui.text_r(&format!("in {}s", d.dur as i32), x + w - 106.0, y + 35.0, 13, MUTED);
            let busy = g.active.iter().filter(|a| a.route == d.route).count();
            let ok = have >= d.qty && busy < g.ship_slots(d.route);
            if ui.button(Rect::new(x + w - 92.0, y + 5.0, 86.0, 30.0), "Ship", ok, ACID) {
                take = Some(i);
            }
            y += 47.0;
        }
        if let Some(i) = take {
            g.accept_overseas(i);
        }
        y += 6.0;
        y = ui.head("IN TRANSIT", "", x, y, w);
        let act: Vec<Deal> = g.active.iter().filter(|d| d.route > 0).cloned().collect();
        if act.is_empty() {
            ui.text("Nothing in transit.", x, y + 14.0, 15, INK);
        }
        for d in act {
            ui.text(&format!("{} {} to {} by {} - {}", d.qty as i32, prod_name(d.lab), d.dest, if d.route == 1 { "air" } else { "sea" }, fmt_k(d.pay)), x, y + 14.0, 15, INK);
            bar(x + w * 0.62, y + 6.0, w * 0.38, d.t / d.dur, c(0x8fd3ff));
            y += 22.0;
        }
    }

    fn emp_fronts(&mut self, b: Rect) {
        let (x, mut y, w) = (b.x, b.y + 4.0, b.w);
        let mut jump = None;
        {
            let ui = &mut self.ui;
            let g = self.g.as_mut().unwrap();
            let fw = g.front_wash().max(0.0);
            y = ui.wrap(&format!("Deals pay dirty money. Fronts wash it into clean cash you can spend, keeping 90%. Your Compound washes ${}/s on its own but keeps only 55%. Fronts wash ${:.0}/s right now. Police can raid a front and shut it down; security lowers the odds.", HQ_WASH as i32, fw), x, y + 12.0, w, 15, MUTED) + 6.0;
            let mut act: Option<(u8, usize, u32)> = None;
            // yours first, then the closest ones for sale, then rivals'
            let home = g.ents.iter().find(|e| e.f == 0 && e.is(BT::Hq)).map(|h| (h.x, h.y)).unwrap_or(HOMES[0]);
            let mut order: Vec<(usize, f32)> = (0..g.lots.len())
                .map(|i| {
                    let d = (g.lots[i].1 - home.0).hypot(g.lots[i].2 - home.1);
                    let grp = match g.lot_owner(i) { Some(e) if e.f == 0 => 0.0, None => 100000.0, _ => 200000.0 };
                    (i, grp + d)
                })
                .collect();
            order.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
            let rows_fit = ((b.y + b.h - y - 8.0) / 35.0).floor().max(1.0) as usize;
            let max_scroll = order.len().saturating_sub(rows_fit);
            self.emp_scroll = self.emp_scroll.min(max_scroll);
            if max_scroll > 0 {
                ui.text_r(&format!("{}-{} of {}, scroll for more", self.emp_scroll + 1, (self.emp_scroll + rows_fit).min(order.len()), order.len()), x + w, y - 1.0, 13, DIM);
                y += 8.0;
            }
            for &(i, _) in order.iter().skip(self.emp_scroll) {
                if y > b.y + b.h - 34.0 {
                    break;
                }
                let (k, lx, ly) = g.lots[i];
                let d = BT::Front(k).d();
                let owner = g.lot_owner(i).cloned();
                theme::card(Rect::new(x, y, w, 32.0), Some(owner.as_ref().map_or(theme::GOLD, |e| FAC[e.f].c)));
                let seen = g.is_exp(lx, ly);
                ui.text(&ui9::clip(ui, d.name, 170.0, 15), x + 16.0, y + 21.0, 15, INK);
                let mut bx = x + w;
                match &owner {
                    Some(e) if e.f == 0 => {
                        let st = if !e.done {
                            "renovating".to_string()
                        } else if e.shut > 0.0 {
                            format!("RAIDED - closed {}s", e.shut as i32)
                        } else {
                            format!("level {}, washes ${:.0}/s, security {}/3, raid odds {:.1}%/min", e.lvl, FRONT_WASH[k as usize] * lv(e.lvl, 0.5) * g.rm().wash, e.sec, Game::raid_chance(e.sec) * 100.0)
                        };
                        ui.text(&ui9::clip(ui, &st, w - 190.0 - if e.sec < 3 { 216.0 } else { 74.0 }, 14), x + 190.0, y + 21.0, 14, if e.shut > 0.0 { BAD } else { MUTED });
                        if e.sec < 3 && e.done {
                            let cst = Game::sec_cost(e);
                            let l = format!("Security {}", fmt_k(cst));
                            let bw = ui.measure(&l, 17) + 16.0;
                            bx -= bw + 4.0;
                            if ui.button(Rect::new(bx, y + 2.0, bw, 28.0), &l, g.cash[0] >= cst, ACID) {
                                act = Some((1, i, e.id));
                            }
                        }
                    }
                    Some(e) => {
                        ui.text(&format!("owned by {}", fname(e.f)), x + 190.0, y + 21.0, 14, FAC[e.f].c);
                    }
                    None => {
                        let need = FRONT_REP[k as usize];
                        let st = if g.rep < need { format!("for sale {} - needs rep {}", fmt_k(d.cost as f32), need) } else { format!("for sale {}  washes ${:.0}/s", fmt_k(d.cost as f32), FRONT_WASH[k as usize]) };
                        ui.text(&st, x + 190.0, y + 21.0, 14, if g.rep < need { c(0xffb3ba) } else { GOLD });
                        bx -= 64.0;
                        if ui.button(Rect::new(bx, y + 2.0, 60.0, 28.0), "Buy", g.can_buy_lot(0, i).is_ok() && seen, ACID) {
                            act = Some((0, i, 0));
                        }
                    }
                }
                bx -= 64.0;
                if ui.button(Rect::new(bx, y + 2.0, 60.0, 28.0), "Show", true, rgba(ACID, 0.4)) {
                    jump = Some((lx, ly, i));
                }
                y += 35.0;
            }
            match act {
                Some((0, i, _)) => {
                    g.buy_lot(0, i);
                }
                Some((1, _, id)) => {
                    g.upgrade_security(id);
                }
                _ => {}
            }
        }
        if let Some((lx, ly, i)) = jump {
            self.cx = lx;
            self.cy = ly;
            self.lot_sel = Some(i);
            self.panel = None;
        }
    }

    fn emp_gangs(&mut self, b: Rect) {
        let ui = &mut self.ui;
        let g = self.g.as_mut().unwrap();
        let (x, mut y, w) = (b.x, b.y + 4.0, b.w);
        let mut act: Option<(u8, usize, usize)> = None;
        // calm / raid status
        let (st, col) = match g.raid_on_me() {
            Some(f) => (format!("{} is coming for you.", fname(f)), BAD),
            None if g.calm_left() > 0.0 => (format!("Calm period: no gang will raid you for {}.", clock(g.calm_left())), ACID),
            None => ("No calm period: a raid can start any time.".to_string(), GOLD),
        };
        ui.text(&st, x, y + 14.0, 15, col);
        let na = g.n_allies();
        if na > 0 {
            let perk = format!("Alliance perks: +{}% income, +{} deal slot(s), +{}% research, bribes {}% cheaper, tribute about ${} every 90s", (na as f32 * ALLY_TRADE * 100.0) as i32, na / 2, na * 10, (na * 12).min(50), g.tribute_est() as i32);
            y = ui.wrap(&perk, x, y + 32.0, w, 13, ACID);
        } else {
            let perk = "Allies give +6% income each, deal slots, faster research, cheaper bribes and a cut every 90s. Rich-area gangs grow their Compounds faster.";
            y = ui.wrap(perk, x, y + 32.0, w, 13, MUTED);
        }
        y -= 4.0;
        // joint attack in progress
        if let Some(j) = g.joint.clone() {
            theme::card_hot(Rect::new(x, y, w, 44.0), ACID);
            let l = if j.go { format!("JOINT ATTACK on {} with {}: in progress ({} of theirs)", fname(j.foe), fname(j.ally), j.units.len()) } else { format!("JOINT ATTACK on {} with {}: go in {}s. Get your crew to the marker.", fname(j.foe), fname(j.ally), j.t.ceil() as i32) };
            ui.text(&ui9::clip(ui, &l, w - 176.0, 15), x + 14.0, y + 27.0, 15, lighten(ACID, 0.3));
            if !j.go && ui.button(Rect::new(x + w - 150.0, y + 6.0, 140.0, 32.0), "Send idle (J)", true, ACID) {
                act = Some((5, 0, 0));
            }
            y += 52.0;
        }
        // ally requests
        for (i, r) in g.reqs.clone().iter().enumerate() {
            theme::card(Rect::new(x, y, w, 40.0), Some(FAC[r.ally].c));
            let (l, can) = match r.kind {
                0 => (format!("{} asks for a {} loan.", fname(r.ally), fmt_cash(r.amt)), g.cash[0] >= r.amt),
                1 => (format!("{} wants {} {} ({:.0} in stock), pays clean.", fname(r.ally), r.amt as i32, prod_name(r.prod), g.stock[r.prod]), g.stock[r.prod] >= r.amt),
                _ => (format!("{} pays {} if you burn the marked building.", fname(r.ally), fmt_cash(r.amt)), true),
            };
            ui.text(&format!("{}  ({}s)", l, r.t as i32), x + 12.0, y + 25.0, 14, INK);
            if r.kind == 2 {
                if ui.button(Rect::new(x + w - 190.0, y + 5.0, 90.0, 30.0), "Show", true, ACID) {
                    act = Some((6, i, 0));
                }
            } else if ui.button(Rect::new(x + w - 190.0, y + 5.0, 90.0, 30.0), "Accept", can, ACID) {
                act = Some((7, i, 0));
            }
            if ui.button(Rect::new(x + w - 94.0, y + 5.0, 90.0, 30.0), "Decline", true, BAD) {
                act = Some((8, i, 0));
            }
            y += 46.0;
        }
        // gang rows (scrollable)
        let rows: Vec<usize> = (1..NG).collect();
        let row_h = |f: usize| if g.alive[f] && g.ally[0][f] { 116.0 } else if g.alive[f] { 80.0 } else { 34.0 };
        let total: f32 = rows.iter().map(|&f| row_h(f) + 6.0).sum();
        let room = b.y + b.h - y;
        if total > room {
            let mut skip_max = 0;
            let mut acc = total;
            while skip_max < rows.len() - 1 && acc > room {
                acc -= row_h(rows[skip_max]) + 6.0;
                skip_max += 1;
            }
            self.emp_scroll = self.emp_scroll.min(skip_max);
            ui.text_r("scroll for more gangs", x + w, b.y + 18.0, 13, DIM);
        } else {
            self.emp_scroll = 0;
        }
        for &f in rows.iter().skip(self.emp_scroll) {
            let h = row_h(f);
            if y + h > b.y + b.h + 2.0 {
                break;
            }
            theme::card(Rect::new(x, y, w, h), Some(FAC[f].c));
            ui.title(fname(f), x + 16.0, y + 23.0, ui.fit_title(fname(f), 230.0, 16), FAC[f].c);
            if !g.alive[f] {
                ui.text("Gone.", x + 260.0, y + 22.0, 15, MUTED);
                y += h + 6.0;
                continue;
            }
            let st = if g.ally[0][f] { ("ALLY", ACID) } else { ("AT WAR", BAD) };
            let sw = ui.measure(st.0, 12) + 16.0;
            ui.pill(st.0, x + w - sw - 10.0, y + 18.0, 12, st.1);
            let att = g.att[f];
            theme::well(Rect::new(x + 260.0, y + 13.0, 200.0, 8.0));
            let mid = x + 360.0;
            let wv = att;
            draw_rectangle(if wv < 0.0 { mid + wv } else { mid }, y + 14.0, wv.abs(), 6.0, if att >= ALLY_ATT { ACID } else if att < 0.0 { BAD } else { GOLD });
            draw_line(x + 260.0 + (ALLY_ATT + 100.0), y + 9.0, x + 260.0 + (ALLY_ATT + 100.0), y + 25.0, 1.5, rgba(WHITE, 0.8));
            ui.text(&format!("{}", att as i32), x + 466.0, y + 22.0, 13, INK);
            let crew = g.ents.iter().filter(|e| e.f == f && !e.is_b()).count();
            let pacts: Vec<&str> = (1..NG).filter(|&o| o != f && g.ally[f][o]).map(|o| fname(o).split(' ').next().unwrap_or("")).collect();
            let word = g.area_word(f);
            let mut info = format!("{} ({}), {} crew, Compound level {} in {} {} area", gtype(f).name, gtype(f).desc, crew, g.hq_lvl(f), if word.starts_with(['a', 'e', 'o']) { "an" } else { "a" }, word);
            if !pacts.is_empty() {
                info += &format!(", allied with {}", pacts.join(", "));
            }
            let a = &g.ai[f];
            if a.dis_frozen > 0.0 {
                info += &format!(", leaderless {}s", a.dis_frozen as i32);
            } else if a.dis_labs > 0.0 {
                info += &format!(", labs dark {}s", a.dis_labs as i32);
            } else if a.dis_inc > 0.0 {
                info += &format!(", crippled {}s", a.dis_inc as i32);
            }
            ui.text(&ui9::clip(ui, &info, w - 28.0, 13), x + 16.0, y + 41.0, 13, MUTED);
            let mut by = y + 46.0;
            let mut bx = x + 14.0;
            let btn = |ui: &mut Ui, bx: &mut f32, by: f32, l: &str, ok: bool, col: Color| -> bool {
                let bw = ui.measure(l, 15) + 22.0;
                let r = ui.button(Rect::new(*bx, by, bw, 28.0), l, ok, col);
                *bx += bw + 6.0;
                r
            };
            if btn(ui, &mut bx, by, &format!("Gift {}", fmt_cash(GIFT)), g.cash[0] >= GIFT, ACID) {
                act = Some((0, f, 0));
            }
            if !g.ally[0][f] {
                if btn(ui, &mut bx, by, &format!("Offer alliance {}", fmt_cash(g.ally_cost(f))), true, ACID) {
                    act = Some((1, f, 0));
                }
            } else {
                let bl = if g.borrow_cd[f] > 0.0 { format!("Borrow crew {}s", g.borrow_cd[f] as i32) } else { format!("Borrow 4 crew {}", fmt_cash(g.borrow_cost())) };
                if btn(ui, &mut bx, by, &bl, g.borrow_cd[f] <= 0.0 && g.cash[0] >= g.borrow_cost(), ACID) {
                    act = Some((3, f, 0));
                }
                match g.merge_cost(f) {
                    Some(mc) => {
                        if btn(ui, &mut bx, by, &format!("Take over gang {}", fmt_k(mc)), g.cash[0] >= mc, c(0xffd84a)) {
                            act = Some((4, f, 0));
                        }
                    }
                    None => {
                        ui.text("Take over: needs attitude 75+ and a smaller crew than yours", bx, by + 19.0, 13, MUTED);
                        bx += ui.measure("Take over: needs attitude 75+ and a smaller crew than yours", 13) + 12.0;
                    }
                }
                if btn(ui, &mut bx, by, "Break", true, BAD) {
                    act = Some((2, f, 0));
                }
                // planned attacks
                by += 34.0;
                let mut px = x + 16.0;
                ui.text("Plan joint attack on:", px, by + 19.0, 14, INK);
                px += 150.0;
                let busy = g.joint.is_some() || g.joint_cd > 0.0;
                let mut any = false;
                for o in 1..NG {
                    if o == f || !g.alive[o] || !g.hostile(0, o) || !g.hostile(f, o) {
                        continue;
                    }
                    any = true;
                    let n = fname(o).split(' ').next().unwrap_or("");
                    if btn(ui, &mut px, by, n, !busy, FAC[o].c) {
                        act = Some((9, f, o));
                    }
                }
                if !any {
                    ui.text("no common enemy", px, by + 19.0, 14, MUTED);
                } else if g.joint_cd > 0.0 && g.joint.is_none() {
                    ui.text(&format!("ready in {}s", g.joint_cd as i32), px, by + 19.0, 13, MUTED);
                }
            }
            y += h + 6.0;
        }
        match act {
            Some((0, f, _)) => {
                g.gift(f);
            }
            Some((1, f, _)) => {
                g.propose(f);
            }
            Some((2, f, _)) => g.declare_war(f),
            Some((3, f, _)) => {
                g.borrow(f);
            }
            Some((4, f, _)) => {
                g.merge(f);
            }
            Some((5, _, _)) => {
                let n = g.send_to_joint(&[]);
                g.toast(&format!("Sent {} idle crew to the joint attack marker.", n), false);
            }
            Some((6, i, _)) => {
                if let Some(t) = g.get(g.reqs[i].target) {
                    let (tx, ty) = (t.x, t.y);
                    self.cx = tx;
                    self.cy = ty;
                    self.panel = None;
                }
            }
            Some((7, i, _)) => g.answer_req(i, true),
            Some((8, i, _)) => g.answer_req(i, false),
            Some((9, f, o)) => {
                if g.plan_joint(f, o) {
                    if let Some(j) = &g.joint {
                        self.cx = j.stage.0;
                        self.cy = j.stage.1;
                    }
                    self.panel = None;
                } else {
                    g.sfx(Sfx::Err);
                }
            }
            _ => {}
        }
    }

    fn emp_dw(&mut self, b: Rect) {
        let ui = &mut self.ui;
        let g = self.g.as_mut().unwrap();
        let (x, mut y, w) = (b.x, b.y + 4.0, b.w);
        let slots = g.dw_slots();
        if slots == 0 {
            y = ui.wrap("Build a Server room (Biz tab, Compound 2) to open your dark web store. You can ship drugs and weapon crates to buyers all over the world, and import product you can't make yet. Payment comes in crypto that's already clean, minus a 15% tumbling fee.", x, y + 14.0, w, 16, INK);
            ui.wrap("Parcels can be intercepted. Higher Server room levels and the Hidden compartments upgrade lower the odds.", x, y + 10.0, w, 15, MUTED);
            return;
        }
        ui.text(&format!("Orders in transit {}/{}   Completed {}", g.dw_active.len(), slots, g.dw_done), x, y + 14.0, 15, INK);
        y += 26.0;
        let mut take = None;
        for (i, d) in g.dw_offers.clone().iter().enumerate() {
            if y > b.y + b.h - 150.0 {
                break;
            }
            let sell = d.route == 3;
            theme::card(Rect::new(x, y, w, 50.0), Some(if sell { c(0x9a5aff) } else { c(0x4ab0ff) }));
            ui.text(&format!("@{}  ({})", d.buyer, d.dest), x + 16.0, y + 20.0, 15, if sell { c(0xc9a0ff) } else { c(0x8fd3ff) });
            let have = g.stock[d.lab];
            let line = if sell {
                format!("WANTS {} {} ({:.0} in stock), pays {}, {}s, {}% intercept risk", d.qty as i32, prod_name(d.lab), have, fmt_k(d.pay), d.dur as i32, (d.risk * 100.0) as i32)
            } else {
                format!("SELLING {} {} for {}, arrives in {}s, {}% intercept risk", d.qty as i32, prod_name(d.lab), fmt_k(d.pay), d.dur as i32, (d.risk * 100.0) as i32)
            };
            draw_circle(x + 21.0, y + 37.0, 4.0, prod_color(d.lab));
            ui.text(&ui9::clip(ui, &line, w - 150.0, 14), x + 31.0, y + 42.0, 14, INK);
            let ok = g.dw_active.len() < slots && if sell { have >= d.qty } else { g.cash[0] >= d.pay };
            if ui.button(Rect::new(x + w - 110.0, y + 8.0, 100.0, 34.0), if sell { "Ship" } else { "Buy" }, ok, if sell { c(0x9a5aff) } else { c(0x4ab0ff) }) {
                take = Some(i);
            }
            y += 56.0;
        }
        if let Some(i) = take {
            g.accept_dw(i);
        }
        y = ui.head("IN TRANSIT", "", x, y + 4.0, w);
        for d in g.dw_active.clone() {
            if y > b.y + b.h - 10.0 {
                break;
            }
            ui.text(&format!("{} {} {} @{} ({})", if d.route == 3 { "To" } else { "From" }, d.qty as i32, prod_name(d.lab), d.buyer, d.dest), x, y + 12.0, 14, INK);
            bar(x + 360.0, y + 6.0, w - 360.0, d.t / d.dur, if d.route == 3 { c(0x9a5aff) } else { c(0x4ab0ff) });
            y += 22.0;
        }
    }

    fn emp_police(&mut self, b: Rect) {
        let ui = &mut self.ui;
        let g = self.g.as_mut().unwrap();
        let (x, mut y, w) = (b.x, b.y + 4.0, b.w);
        ui.title("HEAT", x, y + 22.0, 18, c(0x4f8cff));
        let hc = if g.heat > 60.0 { BAD } else if g.heat > 30.0 { GOLD } else { ACID };
        theme::meter(Rect::new(x + 80.0, y + 9.0, w - 160.0, 14.0), g.heat / 100.0, hc);
        draw_line(x + 80.0 + (w - 160.0) * 0.3, y + 4.0, x + 80.0 + (w - 160.0) * 0.3, y + 28.0, 1.5, WHITE);
        ui.text(&format!("{}%", g.heat as i32), x + w - 70.0, y + 22.0, 17, hc);
        y += 40.0;
        y = ui.wrap("Heat rises with every lab you run, deals and shipments, a big pile of dirty money, and hurting cops. Over 30% the City Police start raiding you from their precinct in the middle of the city. The Lawyer upgrade cuts heat gain.", x, y + 8.0, w, 15, MUTED) + 8.0;
        let status = if g.precinct().is_none() {
            (format!("Precinct destroyed. Rebuilt in {}.", clock(g.pol_down)), ACID)
        } else if g.police_raiding() > 0 {
            (format!("{} officers are out on a raid right now.", g.police_raiding()), BAD)
        } else if g.bribe_t > 0.0 {
            (format!("Paid off: no raids on you for {}.", clock(g.bribe_t)), ACID)
        } else if g.heat >= 30.0 {
            (format!("They're coming. Next raid check in {}s.", g.pol_t as i32), GOLD)
        } else {
            ("Quiet. The police are busy with other gangs.".to_string(), INK)
        };
        ui.text(&status.0, x, y + 16.0, 17, status.1);
        y += 34.0;
        let cost = g.bribe_cost();
        let l = format!("Bribe the captain {}  (-45% heat, 4 min of peace)", fmt_cash(cost));
        let ok = g.cash[0] >= cost && g.precinct().is_some();
        if ui.button(Rect::new(x, y, w.min(520.0), 40.0), &l, ok, c(0x4f8cff)) {
            g.bribe();
        }
        y += 64.0;
        let cops = g.ents.iter().filter(|e| e.f == POL && !e.is_b()).count();
        y = ui.wrap(&format!("Precinct: {} officers on duty, {} raids on you so far. Or take the fight to them: destroy the precinct to wipe your heat and keep the police out for 5 minutes. It's well defended.", cops, g.pol_raids), x, y, w, 15, INK) + 8.0;
        if let Some((px, py)) = g.precinct().map(|p| (p.x, p.y)) {
            if ui.button(Rect::new(x, y, 220.0, 34.0), "Show the precinct", true, c(0x4f8cff)) {
                g.explored[Game::cell(px, py)] = 1;
                self.cx = px;
                self.cy = py;
                self.panel = None;
            }
        }
    }

    fn emp_rnd(&mut self, b: Rect) {
        let ui = &mut self.ui;
        let g = self.g.as_mut().unwrap();
        let (x, mut y, w) = (b.x, b.y + 4.0, b.w);
        let sp = g.rnd_speed();
        let head = match g.research {
            Some((k, i, t, d)) => {
                let n = if k == 0 { TECHS[i].name } else { BLENDS[i].name };
                bar(x, y + 22.0, w, t / d, c(0x5ad1ff));
                format!("Researching {}: {}%, {}s left at speed x{:.1}", n, (t / d * 100.0) as i32, ((d - t) / sp.max(0.01)) as i32, sp)
            }
            None if sp == 0.0 => "Build an R&D lab (Biz tab) to research. More and higher-level R&D labs research faster.".to_string(),
            None => format!("Idle. Pick something to research. Speed x{:.1}.", sp),
        };
        ui.text(&head, x, y + 14.0, 15, INK);
        y += 36.0;
        let colw = (w - 16.0) / 2.0;
        ui.title("UPGRADES", x, y + 14.0, 15, c(0x5ad1ff));
        ui.title("NEW BLENDS", x + colw + 16.0, y + 14.0, 15, c(0xff5ad1));
        y += 22.0;
        let rh = ((b.y + b.h - y - 40.0) / TECHS.len() as f32).min(30.0);
        let mut start = None;
        let mut tip: Option<String> = None;
        for (i, tc) in TECHS.iter().enumerate() {
            let ry = y + i as f32 * rh;
            let ok = g.tech_ok(i);
            let done = g.techs[i];
            let r = Rect::new(x, ry, colw, rh - 3.0);
            if done { theme::card_hot(r, rgba(ACID, 0.5)) } else { theme::card(r, None) }
            ui.text(tc.name, x + 8.0, ry + rh * 0.62, 14, if done { ACID } else { INK });
            let l = match &ok { Ok(()) => format!("{} / {}s", fmt_k(tc.cost), tc.time as i32), Err(e) => e.clone() };
            let bw = 130.0;
            if done {
                ui.text("Done", x + colw - 50.0, ry + rh * 0.62, 14, ACID);
            } else if l.starts_with("Needs") || l.starts_with("Build") {
                let tw = ui.measure(&l, 13);
                ui.text(&l, x + colw - tw - 6.0, ry + rh * 0.62, 13, MUTED);
            } else if ui.button(Rect::new(x + colw - bw, ry, bw, rh - 3.0), &l, ok.is_ok(), c(0x5ad1ff)) {
                start = Some((0u8, i));
            }
            if ui.hover(r) {
                tip = Some(format!("{}: {}", tc.name, tc.desc));
            }
        }
        let bx = x + colw + 16.0;
        let bh = ((b.y + b.h - y - 40.0) / BLENDS.len() as f32).min(30.0);
        for (i, bl) in BLENDS.iter().enumerate() {
            let ry = y + i as f32 * bh;
            let ok = g.blend_ok(i);
            let done = g.blends[i];
            let r = Rect::new(bx, ry, colw, bh - 3.0);
            if done { theme::card_hot(r, rgba(bl.color, 0.5)) } else { theme::card(r, None) }
            draw_circle(bx + 12.0, ry + (bh - 3.0) * 0.5, 5.0, bl.color);
            ui.text(bl.name, bx + 23.0, ry + bh * 0.62, 14, if done { bl.color } else { INK });
            ui.text(&format!("${:.0}", prod_price(LABS.len() + i)), bx + 150.0, ry + bh * 0.62, 13, GOLD);
            let l = match &ok { Ok(()) => fmt_k(blend_cost(i)), Err(e) => e.clone() };
            let bw = 130.0;
            if done {
                ui.text(&format!("{:.0} made", g.stock[LABS.len() + i]), bx + colw - 80.0, ry + bh * 0.62, 13, bl.color);
            } else if l.starts_with("Needs") || l.starts_with("Build") {
                let tw = ui.measure(&l, 13);
                ui.text(&l, bx + colw - tw - 6.0, ry + bh * 0.62, 13, MUTED);
            } else if ui.button(Rect::new(bx + colw - bw, ry, bw, bh - 3.0), &l, ok.is_ok(), c(0xff5ad1)) {
                start = Some((1u8, i));
            }
            if ui.hover(r) {
                tip = Some(format!("{} = {} + {}. Sells for ${:.0} a unit, {:.1}x the two inputs. Make it at a Mixing lab; blends also show up in deals.", bl.name, prod_name(bl.a), prod_name(bl.b), prod_price(LABS.len() + i), bl.mult));
            }
        }
        let ty = b.y + b.h - 30.0;
        let t = tip.unwrap_or_else(|| "Hover an item for details. Blends are made up for the game: a Mixing lab combines two products you already stock.".to_string());
        ui.wrap(&t, x, ty, w, 14, MUTED);
        if let Some((k, i)) = start {
            g.start_research(k, i);
        }
    }

    fn emp_hits(&mut self, b: Rect) {
        let (x, mut y, w) = (b.x, b.y + 4.0, b.w);
        let mut pick_man = None;
        {
            let ui = &mut self.ui;
            y = ui.wrap("Hire a hitter to take out a rival's leadership. Better hitters cost more but rarely miss. A miss tells them who sent it, and they come for you.", x, y + 12.0, w, 15, MUTED) + 6.0;
            let bw = (w - 16.0) / 3.0;
            for (i, hm) in HITMEN.iter().enumerate() {
                let r = Rect::new(x + i as f32 * (bw + 8.0), y, bw, 52.0);
                let on = self.hit_man == i;
                let hov = ui.hover(r);
                if on { theme::card_hot(r, ACID) } else { theme::card_a(r, None, hov as u8 as f32) }
                ui.text(hm.name, r.x + 10.0, r.y + 20.0, 16, if on { ACID } else { INK });
                ui.text(&ui9::clip(ui, &format!("{}  {}% base odds", hm.desc, (hm.odds * 100.0) as i32), bw - 18.0, 13), r.x + 10.0, r.y + 40.0, 13, MUTED);
                if hov && ui.pressed {
                    ui.pressed = false;
                    pick_man = Some(i);
                }
            }
            y += 62.0;
        }
        if let Some(i) = pick_man {
            self.hit_man = i;
            self.play(Sfx::Click);
        }
        let man = self.hit_man;
        let ui = &mut self.ui;
        let g = self.g.as_mut().unwrap();
        let mut order = None;
        for f in 1..NG {
            let rh = 52.0;
            theme::card(Rect::new(x, y, w, rh), Some(FAC[f].c));
            let nm = fname(f).split(' ').next().unwrap_or("");
            ui.title(nm, x + 16.0, y + 31.0, ui.fit_title(nm, 90.0, 15), FAC[f].c);
            let lx = x + 110.0;
            if !g.alive[f] {
                ui.text("Gone.", lx, y + 31.0, 15, MUTED);
                y += rh + 5.0;
                continue;
            }
            if let Some(h) = g.hits.iter().find(|h| h.f == f) {
                ui.text(&format!("{} is going after their {}...", HITMEN[h.man].name, HIT_TARGETS[h.target].name), lx, y + 24.0, 15, GOLD);
                bar(lx, y + 34.0, w - 122.0, h.t / h.dur, GOLD);
                y += rh + 5.0;
                continue;
            }
            let bw = (w - 122.0 - 16.0) / 3.0;
            for (k, ht) in HIT_TARGETS.iter().enumerate() {
                let cost = Game::hit_cost(k, man);
                let odds = ((HITMEN[man].odds - ht.odds_pen).max(0.1) * 100.0) as i32;
                let l = format!("{} {} ({}%)", ht.name, fmt_k(cost), odds);
                if ui.button(Rect::new(lx + k as f32 * (bw + 8.0), y + 9.0, bw, 34.0), &l, g.cash[0] >= cost, BAD) {
                    order = Some((f, k));
                }
            }
            y += rh + 5.0;
        }
        if let Some((f, k)) = order {
            g.order_hit(f, k, man);
        }
        for (k, ht) in HIT_TARGETS.iter().enumerate() {
            if y > b.y + b.h - 20.0 {
                break;
            }
            let _ = k;
            y = ui.wrap(&format!("{}: {}", ht.name, ht.desc), x, y + 12.0, w, 14, MUTED);
        }
    }

    fn emp_ops(&mut self, b: Rect) {
        let (x, mut y, w) = (b.x, b.y + 4.0, b.w);
        let ui = &mut self.ui;
        let g = self.g.as_mut().unwrap();
        y = ui.wrap("Covert ops: pick a job and 2-3 idle crew sneak into that gang's compound on their own. You can't order them until they're back. Guns can't see them, but they may get spotted inside.", x, y + 8.0, w, 14, MUTED);
        let line = format!("Ops done {}   Crew damage from stolen guns x{:.2}   Nukes used {}", g.ops_done, g.crew_dmg, g.nukes);
        ui.text(&line, x, y + 12.0, 14, INK);
        y += 22.0;
        let mut go = None;
        let mut boom = None;
        for f in 1..NG {
            let rh = 62.0;
            theme::card(Rect::new(x, y, w, rh), Some(FAC[f].c));
            ui.title(fname(f), x + 12.0, y + 22.0, 15, FAC[f].c);
            if !g.alive[f] {
                ui.text("Gone.", x + 12.0, y + 46.0, 14, MUTED);
                y += rh + 5.0;
                continue;
            }
            let ty = gtype(f);
            ui.text(&format!("{}  -  spot risk {}%", ty.name, (g.op_risk(f) * 100.0) as i32), x + 12.0, y + 42.0, 13, MUTED);
            if let Some(op) = g.ops.iter().find(|o| o.foe == f) {
                let st = match op.stage { 0 => "sneaking in...", 1 => if op.caught { "SPOTTED!" } else { "inside, working..." }, _ => "heading home with the goods..." };
                ui.text(&format!("{}: {} crew {}", Game::OP_NAMES[op.kind as usize], op.units.len(), st), x + 12.0, y + 57.0, 12, GOLD);
            }
            let bx = x + 250.0;
            let bw = (w - 250.0 - 8.0 * 3.0) / 4.0;
            for k in 0..3u8 {
                let ok = g.can_op(k, f);
                let l = match &ok { Ok(()) => format!("{} {}", Game::OP_NAMES[k as usize], fmt_k(Game::op_cost(k))), Err(e) => e.clone() };
                if ui.button(Rect::new(bx + k as f32 * (bw + 8.0), y + 8.0, bw, 46.0), &l, ok.is_ok(), ACID) {
                    go = Some((k, f));
                }
            }
            let ok = g.can_nuke(f);
            let armed = g.nuke_arm.map(|(af, t)| af == f && g.t - t < 4.0).unwrap_or(false);
            let l = match &ok { Ok(()) if armed => "CONFIRM LAUNCH".to_string(), Ok(()) => "NUKE $10M".to_string(), Err(e) => format!("Nuke: {}", e) };
            if ui.button(Rect::new(bx + 3.0 * (bw + 8.0), y + 8.0, bw, 46.0), &l, ok.is_ok(), c(0xff3030)) {
                boom = Some(f);
            }
            y += rh + 5.0;
        }
        if let Some((k, f)) = go {
            if !g.start_op(k, f) {
                g.sfx(Sfx::Err);
            }
        }
        if let Some(f) = boom {
            if g.nuke_arm.map(|(af, t)| af == f && g.t - t < 4.0).unwrap_or(false) {
                g.nuke_arm = None;
                g.nuke(f);
            } else {
                g.nuke_arm = Some((f, g.t));
                g.toast("Press CONFIRM LAUNCH to fire the nuke.", true);
            }
        }
        if y < b.y + b.h - 30.0 {
            ui.wrap("Mix plans: a blend recipe you haven't researched.  Cash: 30% of their money.  Weapons: +6% damage for all your crew (stacks).  Nuke: wipes 75% of the buildings and crew in their base and leaves the Compound burning; heat goes to max.", x, y + 12.0, w, 14, MUTED);
        }
    }

    fn emp_rep(&mut self, b: Rect) {
        let ui = &mut self.ui;
        let g = self.g.as_ref().unwrap();
        let (x, mut y, w) = (b.x, b.y + 4.0, b.w);
        let next = if g.rep >= REP_MAX { "max".to_string() } else { format!("{} / {} XP to level {}", g.xp as i32, rep_need(g.rep + 1) as i32, g.rep + 1) };
        ui.title(&format!("Rep {}: {}", g.rep, REP_TITLES[(g.rep as usize).clamp(1, 40) - 1]), x, y + 22.0, 20, c(0xffd84a));
        ui.text_r(&next, x + w, y + 20.0, 15, INK);
        let (prv, nxt) = (rep_need(g.rep), rep_need(g.rep + 1));
        theme::meter(Rect::new(x, y + 34.0, w, 8.0), if g.rep >= REP_MAX { 1.0 } else { (g.xp - prv) / (nxt - prv) }, c(0xffd84a));
        y += 48.0;
        y = ui.wrap("Earn rep by building, upgrading, winning fights, taking turf, closing deals, buying land and fronts and making alliances. Each Compound level needs more rep (up to rep 40 for level 20), and other buildings can only go as high as the Compound.", x, y + 12.0, w, 14, MUTED) + 4.0;
        let colw = w / 3.0;
        for l in 2..=REP_MAX as usize {
            let i = l - 2;
            let cx = x + (i / 13) as f32 * colw;
            let cy = y + (i % 13) as f32 * 27.0;
            let got = g.rep as usize >= l;
            let row = Rect::new(cx, cy, colw - 8.0, 24.0);
            if got { theme::card_hot(row, rgba(ACID, 0.5)) } else { theme::card(row, None) }
            ui.text(&format!("{:>2}", l), cx + 8.0, cy + 18.0, 15, if got { ACID } else { MUTED });
            let size = ui.fit(REP_PERKS[l], colw - 50.0, 13, 11);
            let s = crate::ui9::clip(ui, REP_PERKS[l], colw - 50.0, size);
            ui.text(&s, cx + 36.0, cy + 17.0, size, if got { INK } else { MUTED });
            if s != REP_PERKS[l] {
                ui.tip(row, REP_PERKS[l]);
            }
        }
    }
}
