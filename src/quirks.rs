//! Small surprises: the lab cat, fireworks when a rival falls, and whatever that is over the fields some nights. Looks
//! only: nothing in here touches the rules or the saved game.
use crate::areas::lift;
use crate::blocky::*;
use crate::defs::*;
use crate::render::*;
use macroquad::prelude::*;
use std::f32::consts::TAU;

/// Beaker, the cat who goes wherever your leader goes.
#[derive(Default)]
pub struct Cat {
    x: f32,
    y: f32,
    ang: f32,
    walk: f32,
    run: f32,
    /// seconds of sitting still
    rest: f32,
    here: bool,
}
impl Cat {
    /// The cat in one pose, for the pictures of LL_MOVES.
    pub fn posed(rest: f32, run: f32, walk: f32) -> Cat {
        Cat { ang: 0.75, walk, run, rest, here: true, ..Default::default() }
    }
    /// Follow the leader at `boss` (place and heading), or wait where they were last seen.
    pub fn tick(&mut self, boss: Option<(f32, f32, f32)>, dt: f32) {
        let Some((bx, by, ba)) = boss else {
            self.rest += dt;
            return;
        };
        // a little behind and to the side
        let (tx, ty) = (bx - ba.cos() * 20.0 - ba.sin() * 15.0, by - ba.sin() * 20.0 + ba.cos() * 15.0);
        if !self.here || (tx - self.x).hypot(ty - self.y) > 420.0 {
            *self = Cat { x: tx, y: ty, ang: ba, here: true, ..Default::default() };
        }
        if dt <= 0.0 {
            return;
        }
        let (dx, dy) = (tx - self.x, ty - self.y);
        let d = dx.hypot(dy);
        // cats do not get up for a step or two
        let go = d > if self.rest > 1.0 { 34.0 } else { 7.0 };
        let v = if go { (d * 3.2).clamp(24.0, 260.0) } else { 0.0 };
        let k = |r: f32| 1.0 - (-r * dt).exp();
        if go {
            let s = (v * dt).min(d);
            self.x += dx / d * s;
            self.y += dy / d * s;
            self.walk += s;
            let mut a = (dy.atan2(dx) - self.ang).rem_euclid(TAU);
            if a > TAU / 2.0 {
                a -= TAU;
            }
            self.ang += a * k(10.0);
            self.rest = 0.0;
        } else {
            self.rest += dt;
        }
        self.run += (if go { 1.0 } else { 0.0 } - self.run) * k(9.0);
    }

    pub fn draw(&self, m: &mut M, t: f32, dance: bool) {
        if !self.here {
            return;
        }
        let (fur, dark, pink) = (c(0xe8963c), c(0xc06f22), c(0xf2a0a0));
        m.disc(self.x, self.y, 7.0, 2.65, Color::new(0.0, 0.0, 0.0, 0.4), true);
        let hop = if dance { (t * 7.0).sin().abs() * 3.0 } else { 0.0 };
        let spin = if dance { t * 3.0 } else { 0.0 };
        let q = scl(&yaw(&at(self.x, self.y, 2.6 + hop + lift(self.x, self.y)), self.ang + spin), 0.95);
        let tail = |m: &mut M, t0: &T, up: f32, wag: f32| {
            let mut j = *t0;
            for i in 0..4 {
                j = mv(&pitch(&yaw(&j, wag * 0.35), if i == 0 { up } else { -0.32 }), 0.0, 0.0, 2.4);
                m.b(&j, 0.0, 0.0, -2.6, 1.3, 1.3, 2.8, if i == 3 { c(0xfff4e4) } else if i % 2 == 0 { fur } else { dark });
            }
        };
        let head = |m: &mut M, h: &T, shut: bool| {
            m.b(h, 0.0, 0.0, 0.0, 4.6, 5.2, 4.4, fur);
            m.b(h, 2.4, 0.0, 0.4, 1.0, 2.8, 1.7, c(0xfff4e4));
            m.b(h, 2.95, 0.0, 1.5, 0.5, 0.9, 0.6, pink);
            for s in [-1.0, 1.0] {
                m.cone(h, -0.4, s * 1.7, 4.2, 1.3, 0.2, 2.2, dark, Mat::Plain);
                m.b(h, 2.3, s * 1.45, if shut { 2.5 } else { 2.2 }, 0.5, 1.0, if shut { 0.3 } else { 1.2 }, c(0x17130f));
                // lab goggles, pushed up
                m.b(h, 1.7, s * 1.3, 3.9, 1.3, 1.9, 1.3, c(0x5be0ff));
            }
            m.b(h, 0.0, 0.0, 4.1, 4.9, 5.4, 0.7, c(0x2a2d33));
        };
        let asleep = self.rest > 14.0 && !dance;
        if self.run > 0.25 || dance {
            // trotting: legs in pairs across, back rising with every bound
            let a = self.walk * 0.32 + if dance { t * 14.0 } else { 0.0 };
            for (x, y, p) in [(3.3, -1.5, 0.0), (3.3, 1.5, 0.5), (-3.3, -1.5, 0.5), (-3.3, 1.5, 0.0)] {
                m.b(&pitch(&mv(&q, x, y, 4.4), (a + p * TAU).sin() * 0.75), 0.0, 0.0, -4.4, 1.4, 1.4, 4.6, if x > 0.0 { c(0xfff4e4) } else { fur });
            }
            let b = pitch(&mv(&q, 0.0, 0.0, 4.0 + (a * 2.0).sin().abs() * 0.6), (a * 2.0).sin() * 0.05);
            m.b(&b, 0.0, 0.0, 0.0, 9.0, 4.0, 3.8, fur);
            for x in [-2.6, 0.0, 2.6] {
                m.b(&b, x, 0.0, 0.3, 1.0, 4.3, 3.8, dark);
            }
            head(m, &mv(&b, 5.6, 0.0, 1.9), false);
            tail(m, &mv(&b, -4.4, 0.0, 3.2), 0.25, (t * 5.0).sin());
        } else if asleep {
            let br = 1.0 + (t * 1.8).sin() * 0.04;
            m.s(&q, 0.0, 0.0, 0.0, 9.0, 7.4, 3.6 * br, fur);
            m.b(&q, -1.0, 0.0, 0.4, 1.2, 7.7, 3.5 * br, dark);
            head(m, &mv(&yaw(&q, 1.0), 3.0, 2.0, 0.3), true);
            tail(m, &mv(&yaw(&q, 1.4), -3.0, 2.6, 0.6), 1.5, 1.2);
            for i in 0..3 {
                let k = (t * 0.35 + i as f32 / 3.0).fract();
                let z = at(self.x + 4.0 + k * 7.0, self.y, 12.0 + k * 15.0 + lift(self.x, self.y));
                let (s, col) = (1.2 + k * 1.8, Color::new(1.0, 1.0, 1.0, 0.85 * (1.0 - k)));
                // a small Z of three bars
                m.bar(&z, (-s, 0.0, s), (s, 0.0, s), 0.7, col, Mat::Glow);
                m.bar(&z, (s, 0.0, s), (-s, 0.0, -s), 0.7, col, Mat::Glow);
                m.bar(&z, (-s, 0.0, -s), (s, 0.0, -s), 0.7, col, Mat::Glow);
            }
        } else {
            // sitting; now and then a paw gets washed
            let wash = (t * 0.21).fract() < 0.3;
            m.b(&q, -1.8, 0.0, 0.0, 6.0, 5.0, 3.4, fur);
            let b = pitch(&mv(&q, -1.6, 0.0, 1.8), -0.35);
            m.b(&b, 0.0, 0.0, 0.0, 4.0, 4.2, 6.6, fur);
            m.b(&b, 2.0, 0.0, 0.8, 0.5, 2.6, 5.0, c(0xfff4e4));
            for s in [-1.0, 1.0] {
                if wash && s > 0.0 {
                    m.b(&pitch(&mv(&q, 1.6, s * 1.3, 5.4), 2.1 + (t * 9.0).sin() * 0.25), 0.0, 0.0, -4.4, 1.3, 1.3, 4.4, c(0xfff4e4));
                } else {
                    m.b(&q, 1.9, s * 1.3, 0.0, 1.4, 1.4, 5.2, c(0xfff4e4));
                }
            }
            head(m, &pitch(&yaw(&mv(&q, 1.4, 0.0, 7.6), (t * 0.6).sin() * 0.5 * !wash as u8 as f32), if wash { -0.3 } else { 0.0 }), (t * 0.37).fract() < 0.03);
            tail(m, &mv(&q, -4.4, 0.0, 0.8), 1.45, (t * 1.6).sin() * 1.4);
        }
    }
}

/// How long the fireworks last.
pub const SHOW: f32 = 8.0;
/// Fireworks over (x, y), `age` seconds in.
pub fn fireworks(m: &mut M, x: f32, y: f32, age: f32) {
    const COLS: [u32; 6] = [0xff5a5a, 0x8dff5a, 0x5be0ff, 0xffd84a, 0xff6ae0, 0xffffff];
    for i in 0..12 {
        let r = |k: u32| hsh(i, 77, k);
        let from = i as f32 * 0.5 + r(1) * 0.3;
        let (px, py, top) = (x + (r(2) - 0.5) * 460.0, y + (r(3) - 0.5) * 300.0, 90.0 + r(4) * 70.0);
        let a = age - from;
        if !(0.0..2.1).contains(&a) {
            continue;
        }
        let col = c(COLS[(r(5) * 5.99) as usize]);
        if a < 0.55 {
            // going up
            let k = 1.0 - (1.0 - a / 0.55).powi(2);
            for j in 0..4 {
                m.ball(&at(px, py, top * (k - j as f32 * 0.05).max(0.0)), 0.0, 0.0, 0.0, 2.4 - j as f32 * 0.5, c(0xffe0a0), Mat::Glow);
            }
            continue;
        }
        let b = (a - 0.55) / 1.55;
        let reach = (1.0 - (1.0 - b).powi(3)) * (74.0 + r(6) * 40.0);
        let size = 6.0 * (1.0 - b * b);
        for j in 0..34 {
            // evenly over a ball
            let h = 1.0 - (j as f32 + 0.5) / 17.0;
            let (s, w) = ((1.0 - h * h).sqrt(), j as f32 * 2.399);
            // each spark drags a dimmer one behind it
            for (back, thin, lit) in [(1.0, 1.0, 1.0), (0.84, 0.65, 0.6), (0.7, 0.4, 0.35)] {
                let d = reach * back;
                let q = at(px + w.cos() * s * d, py + w.sin() * s * d, top + h * d - b * b * 34.0 * back);
                let z = size * thin;
                m.part(&q, 0.0, 0.0, 0.0, z, z, z, rgba(if j % 3 == 0 { c(0xfff6d8) } else { col }, lit), Mat::Glow);
            }
        }
        m.disc(px, py, reach * 1.6, 2.9, rgba(col, 0.3 * (1.0 - b)), true);
    }
}

/// Every third night something round crosses the map, and takes a cow along. `day` counts from 1.
pub fn visitor(m: &mut M, w: Rect, t: f32, day: i32) {
    if m.night < 0.55 || day % 3 != 2 {
        return;
    }
    let (x, y) = course(t);
    if !w.contains(vec2(x, y)) || m.fog_at(x, y) > 0.6 {
        return;
    }
    saucer(m, x, y, t);
}
/// Where it is at time `t`.
fn course(t: f32) -> (f32, f32) {
    ((t * 62.0).rem_euclid(WW + 1200.0) - 600.0, WH * (0.55 + 0.3 * (t * 0.031).sin()))
}
pub fn saucer(m: &mut M, x: f32, y: f32, t: f32) {
    let g = lift(x, y);
    let q = roll(&at(x, y, 118.0 + g + (t * 1.3).sin() * 4.0), (t * 0.9).sin() * 0.09);
    let steel = c(0xaab4c0);
    m.cone(&q, 0.0, 0.0, -5.0, 12.0, 34.0, 6.0, darken(steel, 0.3), Mat::Plain);
    m.cone(&q, 0.0, 0.0, 1.0, 34.0, 13.0, 7.0, steel, Mat::Plain);
    m.ball(&q, 0.0, 0.0, 10.0, 11.0, c(0x9affc8), Mat::Glow);
    for i in 0..10 {
        let a = i as f32 * TAU / 10.0 + t * 1.6;
        let on = (t * 6.0) as i32 % 2 == i % 2;
        m.ball(&q, a.cos() * 29.0, a.sin() * 29.0, 1.0, 2.6, if on { c(0xffe45a) } else { c(0xff5ad1) }, Mat::Glow);
    }
    // the beam, and somebody's cow
    for (r, a) in [(26.0, 0.10), (18.0, 0.13)] {
        m.cone(&at(x, y, 2.0 + g), 0.0, 0.0, 0.0, r, 9.0, 110.0, Color::new(0.6, 1.0, 0.75, a), Mat::Glow);
    }
    m.disc(x, y, 34.0, 2.9, Color::new(0.6, 1.0, 0.75, 0.35), true);
    let cow = scl(&pitch(&yaw(&at(x, y, 46.0 + g + (t * 0.8).sin() * 20.0), t * 0.9), (t * 1.1).sin() * 0.3), 1.1);
    let (w, k) = (c(0xf4f0e8), c(0x2a2624));
    m.b(&cow, 0.0, 0.0, 6.0, 18.0, 9.0, 9.0, w);
    m.b(&cow, 3.0, 0.0, 7.5, 5.0, 9.4, 6.0, k);
    m.b(&cow, -5.5, 0.0, 9.0, 4.0, 9.4, 6.4, k);
    m.b(&cow, 11.0, 0.0, 11.0, 6.0, 6.0, 6.0, w);
    m.b(&cow, 14.2, 0.0, 11.0, 1.6, 5.0, 3.0, c(0xf0a8a0));
    for (a, b) in [(-6.5, -3.0), (-6.5, 3.0), (6.5, -3.0), (6.5, 3.0)] {
        m.b(&pitch(&mv(&cow, a, b, 6.5), (t * 7.0 + a + b).sin() * 0.6), 0.0, 0.0, -7.0, 2.6, 2.6, 7.0, w);
    }
}

/// Pictures of all of this in the real world, for LL_QUIRKS.
pub async fn pictures(app: &mut crate::App, shot: &str) {
    use crate::game::{Fallen, FALLEN};
    app.photo = true;
    app.panel = None;
    let (hx, hy) = {
        let g = app.g.as_mut().unwrap();
        g.decision = None;
        g.explored.iter_mut().for_each(|e| *e = 1);
        g.vis.iter_mut().for_each(|e| *e = 1);
        g.hero().map(|h| (h.x, h.y)).unwrap_or(HOMES[0])
    };
    for name in ["cat", "calm", "dance", "cheer", "fall", "visitor", "low"] {
        let g = app.g.as_mut().unwrap();
        g.t = if name == "cheer" || name == "visitor" { 720.0 + 140.0 - 360.0 } else { 720.0 };
        let (mut z, mut at) = (2.4, (hx, hy));
        match name {
            "calm" | "dance" => {
                z = 2.0;
                app.scene.party = (g.ents.iter().filter(|e| e.f == 0 && !e.is_b()).map(|e| e.id).collect(), if name == "dance" { app.t } else { -99.0 });
            }
            "cheer" => {
                z = 1.2;
            }
            "visitor" | "low" => {
                z = 1.3;
                g.t = 480.0;
                app.t = 100.0;
                at = course(app.t + 1.5);
                at.1 -= 60.0;
            }
            _ => {}
        }
        if name == "low" {
            app.set_graphics(crate::low::Gfx::Low);
        }
        app.scene.clear();
        app.scene.foes = if name == "cheer" { 99 } else { 0 };
        for k in 0..60 {
            app.t += 1.0 / 30.0;
            let g = app.g.as_mut().unwrap();
            g.t += 1.0 / 30.0;
            if name == "fall" && k % 8 == 0 {
                let i = k / 8;
                let (ut, t) = ([UT::Thug, UT::Biker, UT::Shooter, UT::Enforcer][i as usize % 4], g.t);
                FALLEN.lock().unwrap().push(Fallen { ut, f: 1, id: i, x: hx - 90.0 + i as f32 * 26.0, y: hy + 40.0, ang: 1.0, t });
            }
            (app.cx, app.cy, app.z) = (at.0, at.1, z);
            clear_background(BLACK);
            app.draw_world();
            if k == 30 || k == 59 {
                get_screen_data().export_png(&format!("{shot}_quirk_{name}{}.png", k / 59));
            }
            next_frame().await;
        }
    }
}
