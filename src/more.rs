//! More city: the fairground, night market, church and motel, plus weather on the streets and
//! things in the sky. All of it is scenery; nothing here touches the rules of the game.
use crate::blocky::*;
use crate::city::*;
use crate::defs::*;
use crate::render::*;
use crate::areas::AK;
use crate::town::{kind, BK};
use macroquad::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const PARTY: [u32; 6] = [0xff5a4a, 0xffd84a, 0x4ad0ff, 0x7aff6a, 0xff6ad8, 0xff9a3a];

pub(crate) fn party(i: i32) -> Color {
    c(PARTY[i.rem_euclid(6) as usize])
}

/// Bulbs on a sagging wire between two points (x, y, height), chasing along it.
fn bulbs(m: &mut M, t: &T, a: (f32, f32, f32), b: (f32, f32, f32), n: i32, time: f32) {
    let at_k = |k: f32| (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k, a.2 + (b.2 - a.2) * k - (k * PI).sin() * 7.0);
    for i in 0..n {
        let p = at_k((i as f32 + 0.5) / n as f32);
        let lit = ((time * 3.0) as i32 + i) % 3 != 0;
        m.part(t, p.0, p.1, p.2, 2.6, 2.6, 2.6, if lit { party(i) } else { darken(party(i), 0.55) }, if lit { Mat::Glow } else { Mat::Plain });
    }
}

/// A round tent with striped sides and a pointed top.
fn tent(m: &mut M, t: &T, r: f32, a: Color, b: Color, time: f32) {
    let n = 12;
    for i in 0..n {
        let k = (i as f32 + 0.5) / n as f32 * TAU;
        let q = yaw(&mv(t, k.cos() * r * 0.94, k.sin() * r * 0.94, 0.0), k);
        m.b(&q, 0.0, 0.0, 0.0, 1.6, r * 0.52, 18.0, if i % 2 == 0 { a } else { b });
    }
    m.cone(t, 0.0, 0.0, 18.0, r * 1.1, r * 0.5, 11.0, a, Mat::Plain);
    m.cone(t, 0.0, 0.0, 29.0, r * 0.5, 1.5, 12.0, b, Mat::Plain);
    m.b(t, 0.0, 0.0, 41.0, 1.2, 1.2, 10.0, c(0xd0d4d8));
    m.b(t, 4.0 + (time * 3.0).sin() * 0.6, 0.0, 46.0, 7.0, 0.8, 4.5, a);
    m.e(t, 0.0, r * 0.95, 0.0, 10.0, 2.0, 13.0, c(0xffd890));
}

/// A market stall: counter, goods, posts and a striped awning. The front is +y.
pub(crate) fn stall(m: &mut M, t: &T, seed: i32, time: f32, lod: u8) {
    let col = party(seed);
    m.b(t, 0.0, 4.0, 0.0, 30.0, 8.0, 8.0, c(0x7a5434));
    for (x, y) in [(-15.0, -9.0), (15.0, -9.0), (-15.0, 9.0), (15.0, 9.0)] {
        m.b(t, x, y, 0.0, 1.6, 1.6, 22.0, c(0x4a3a2c));
    }
    for i in 0..6 {
        m.b(t, -13.5 + i as f32 * 5.4, 0.0, 22.0, 5.4, 24.0, 1.8, if i % 2 == 0 { col } else { c(0xf2ecdc) });
        m.b(t, -13.5 + i as f32 * 5.4, 12.4, 18.6, 5.4, 1.0, 4.0, if i % 2 == 0 { darken(col, 0.12) } else { c(0xd8d2c4) });
    }
    m.e(t, 0.0, 6.0, 18.0, 4.0, 4.0, 3.4, c(0xffdc90));
    if lod > 0 {
        for i in 0..5 {
            let g = party(seed * 3 + i);
            m.b(t, -11.0 + i as f32 * 5.5, 4.0, 8.0, 4.4, 5.6, 2.0 + hsh(seed, i, 4) * 3.0, g);
        }
        if seed % 3 == 0 {
            // something on the grill
            for i in 0..3 {
                let k = (time * 0.35 + i as f32 / 3.0 + hsh(seed, i, 9)).fract();
                m.ball(t, -8.0 + k * 5.0, -2.0, 24.0 + k * 26.0, 2.4 + k * 4.0, Color::new(0.8, 0.8, 0.84, 0.26 * (1.0 - k)), Mat::Plain);
            }
        }
    }
}

impl City<'_> {
    pub fn fair(&mut self, m: &mut M, bx: i32, by: i32, x0: f32, y0: f32, w: f32) {
        let (cx, t) = (x0 + w / 2.0, self.t);
        self.floor(m, x0, y0, w, grass(), true);
        m.ground(cx - 14.0, y0 + 130.0, 28.0, w - 130.0, 2.3, c(0x9a8a6a), true, 60.0);
        m.ground(x0 + 20.0, y0 + 180.0, w - 40.0, 26.0, 2.32, c(0x9a8a6a), true, 60.0);
        // ---- big wheel ----
        let (wx, wy) = (cx, y0 + 78.0);
        if let Some(s) = self.stand((bx, by, 300), wx, wy, 130.0, 44.0, 150.0) {
            let o = at(wx, wy, 2.0);
            m.shadow(wx - 60.0, wy - 16.0, 120.0, 32.0, 60.0 * s);
            m.s(&o, 0.0, 0.0, 0.0, 78.0, 42.0, 5.0, c(0x8a5ad0));
            if s > 0.6 {
                let hub = 80.0;
                for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                    m.bar(&o, (sx * 30.0, sy * 17.0, 5.0), (0.0, sy * 12.0, hub), 3.6, c(0xe8ecf2), Mat::Plain);
                }
                m.b(&o, 0.0, 0.0, hub - 4.0, 8.0, 28.0, 8.0, c(0xffd84a));
                let spin = t * 0.22;
                let p = |a: f32, r: f32, y: f32| (a.cos() * r, y, hub + a.sin() * r);
                for side in [-8.0, 8.0] {
                    for i in 0..16 {
                        let (a, b) = (i as f32 / 16.0 * TAU + spin, (i + 1) as f32 / 16.0 * TAU + spin);
                        let lit = (i + (t * 4.0) as i32) % 4 < 2;
                        m.bar(&o, p(a, 62.0, side), p(b, 62.0, side), 2.6, if lit { c(0xff6ad8) } else { c(0x6ae8ff) }, Mat::Glow);
                        if i % 2 == 0 {
                            m.bar(&o, (0.0, side, hub), p(a, 62.0, side), 1.6, c(0xd8dce8), Mat::Plain);
                        }
                    }
                }
                for i in 0..8 {
                    let q = p(i as f32 / 8.0 * TAU + spin, 62.0, 0.0);
                    let g = party(i);
                    m.e(&o, q.0, 0.0, q.2 - 13.0, 13.0, 12.0, 6.0, darken(g, 0.12));
                    m.b(&o, q.0, 0.0, q.2 - 2.0, 14.0, 13.0, 2.0, darken(g, 0.2));
                    for sx in [-5.6, 5.6] {
                        m.b(&o, q.0 + sx, 0.0, q.2 - 8.0, 1.0, 10.0, 7.0, c(0xe8ecf2));
                    }
                }
            }
        }
        // ---- carousel ----
        let (kx, ky) = (x0 + 72.0, y0 + w - 62.0);
        if self.free(kx, ky, 40.0) {
            let o = at(kx, ky, 2.0);
            m.shadow(kx - 30.0, ky - 30.0, 60.0, 60.0, 34.0);
            m.cyl(&o, 0.0, 0.0, 0.0, 38.0, 4.0, c(0xd04a5a));
            m.cyl(&o, 0.0, 0.0, 4.0, 8.0, 26.0, c(0xf4e0a0));
            for i in 0..8 {
                let a = i as f32 / 8.0 * TAU + t * 0.6;
                let up = 6.0 + (t * 2.4 + i as f32 * 1.57).sin() * 2.6;
                let q = yaw(&mv(&o, a.cos() * 26.0, a.sin() * 26.0, 0.0), a + FRAC_PI_2);
                m.b(&q, 0.0, 0.0, 4.0, 1.2, 1.2, 27.0, c(0xffd84a));
                if self.lod > 0 {
                    let g = if i % 2 == 0 { c(0xf4f0e8) } else { c(0x8a5a3a) };
                    m.b(&q, 0.0, 0.0, up + 3.0, 11.0, 4.0, 5.0, g);
                    m.b(&q, 6.0, 0.0, up + 6.0, 3.4, 3.0, 7.0, g);
                    m.b(&q, 0.0, 0.0, up + 7.6, 4.0, 4.6, 1.4, party(i));
                }
            }
            m.cone(&o, 0.0, 0.0, 31.0, 41.0, 37.0, 4.0, c(0xffd84a), Mat::Plain);
            m.cone(&o, 0.0, 0.0, 35.0, 37.0, 4.0, 14.0, c(0xd04a5a), Mat::Plain);
            for i in 0..14 {
                let a = i as f32 / 14.0 * TAU;
                let lit = (i + (t * 5.0) as i32) % 2 == 0;
                m.part(&o, a.cos() * 40.5, a.sin() * 40.5, 31.5, 2.6, 2.6, 2.6, if lit { c(0xfff0b0) } else { c(0x8a6a2a) }, if lit { Mat::Glow } else { Mat::Plain });
            }
        }
        // ---- tents and stalls ----
        for (i, (dx, dy, r)) in [(w - 60.0, w - 64.0, 32.0), (48.0, 62.0, 26.0), (w - 46.0, 64.0, 26.0)].into_iter().enumerate() {
            if self.free(x0 + dx, y0 + dy, r) {
                m.shadow(x0 + dx - r, y0 + dy - r, r * 2.0, r * 2.0, 30.0);
                tent(m, &at(x0 + dx, y0 + dy, 2.0), r, party(i as i32 * 2 + bx), c(0xf4ecdc), t);
            }
        }
        for (i, dx) in [58.0, 110.0, w - 110.0, w - 58.0].into_iter().enumerate() {
            if self.free(x0 + dx, y0 + 160.0, 17.0) {
                stall(m, &at(x0 + dx, y0 + 160.0, 2.0), bx * 5 + by * 3 + i as i32, t, self.lod);
            }
        }
        // ---- gate ----
        if self.free(cx, y0 + w - 8.0, 24.0) {
            let o = at(cx, y0 + w - 8.0, 2.0);
            for s in [-24.0, 24.0] {
                m.b(&o, s, 0.0, 0.0, 5.0, 5.0, 34.0, c(0xd04a5a));
                m.e(&o, s, 0.0, 34.0, 6.0, 6.0, 5.0, c(0xffd84a));
            }
            m.b(&o, 0.0, 0.0, 26.0, 46.0, 3.0, 10.0, c(0x5a2a8a));
            for i in 0..7 {
                m.e(&o, -18.0 + i as f32 * 6.0, 2.0, 28.0, 3.4, 0.8, 6.0, party(i + (t * 2.0) as i32));
            }
        }
        if self.lod > 0 {
            let o = at(cx, y0, 0.0);
            for s in [-1.0, 1.0] {
                for k in 0..2 {
                    let (a, b) = (140.0 + k as f32 * 90.0, 230.0 + k as f32 * 90.0);
                    m.b(&o, s * 20.0, a, 2.0, 1.6, 1.6, 30.0, c(0x4a4038));
                    bulbs(m, &o, (s * 20.0, a, 31.0), (s * 20.0, b, 31.0), 9, t);
                }
            }
            for k in 0..9 {
                let (px, py) = (x0 + 34.0 + hsh(bx, by, 320 + k) * (w - 68.0), y0 + 184.0 + hsh(bx, by, 340 + k) * 18.0);
                self.person_at(m, px, py, bx * 17 + by * 5 + k as i32, hsh(bx, by, 360 + k) * TAU);
            }
            // a balloon seller
            let (px, py) = (cx + 40.0, y0 + 250.0);
            if self.free(px, py, 8.0) {
                self.person_at(m, px, py, bx + by * 11, 1.4);
                let o = at(px + 5.0, py, 2.0);
                for i in 0..6 {
                    let (dx, dy) = ((i % 3) as f32 * 5.0 - 5.0 + (t + i as f32).sin(), (i / 3) as f32 * 5.0);
                    m.bar(&o, (0.0, 0.0, 12.0), (dx, dy, 36.0 + (i % 2) as f32 * 5.0), 0.5, c(0xd8d8d8), Mat::Plain);
                    m.ball(&o, dx, dy, 39.0 + (i % 2) as f32 * 5.0, 3.8, party(i), Mat::Plain);
                }
            }
        }
        // ---- fireworks, now and then, once it's dark ----
        if m.night > 0.5 {
            let show = (t / 7.0 + hsh(bx, by, 380) * 5.0).fract() * 7.0;
            let n = (t / 7.0 + hsh(bx, by, 380) * 5.0).floor() as i32;
            let col = party(n);
            let o = at(cx + (hsh(n, bx, 381) - 0.5) * 160.0, y0 + 60.0, 2.0);
            if show < 1.0 {
                m.e(&o, 0.0, 0.0, show * 190.0, 2.0, 2.0, 8.0, c(0xfff0c0));
            } else if show < 2.6 {
                let k = (show - 1.0) / 1.6;
                let r = 64.0 * (1.0 - (1.0 - k).powi(3));
                for i in 0..36 {
                    let (a, b) = (i as f32 * 2.4, (1.0 - 2.0 * (i as f32 + 0.5) / 36.0).acos());
                    let s = 3.6 * (1.0 - k);
                    m.e(&o, a.cos() * b.sin() * r, a.sin() * b.sin() * r, 190.0 + b.cos() * r - k * k * 26.0, s, s, s, if i % 4 == 0 { WHITE } else { col });
                }
            }
        }
    }

    pub fn market(&mut self, m: &mut M, bx: i32, by: i32, x0: f32, y0: f32, w: f32) {
        let t = self.t;
        self.floor(m, x0, y0, w, c(0x4a4440), true);
        for r in 0..4 {
            let y = y0 + 44.0 + r as f32 * 76.0;
            for i in 0..7 {
                let x = x0 + 34.0 + i as f32 * 44.0;
                if hsh(bx, by, (400 + r * 8 + i) as u32) > 0.12 && self.free(x, y, 18.0) {
                    m.shadow(x - 15.0, y - 11.0, 30.0, 22.0, 22.0);
                    stall(m, &at(x, y, 2.0), bx * 3 + by * 7 + r * 7 + i, t, self.lod);
                }
            }
            if self.lod > 0 {
                let o = at(x0, y + 36.0, 2.0);
                for k in 0..3 {
                    let (a, b) = (14.0 + k as f32 * 102.0, 14.0 + (k + 1) as f32 * 102.0);
                    if self.free(x0 + a, y + 36.0, 4.0) && self.free(x0 + b, y + 36.0, 4.0) {
                        m.b(&o, a, 0.0, 0.0, 1.6, 1.6, 36.0, c(0x3a322c));
                        m.b(&o, b, 0.0, 0.0, 1.6, 1.6, 36.0, c(0x3a322c));
                        // paper lanterns
                        for j in 0..5 {
                            let u = (j as f32 + 0.5) / 5.0;
                            let sag = (u * PI).sin() * 8.0;
                            m.ball(&o, a + (b - a) * u, (t * 1.3 + j as f32).sin() * 0.8, 31.0 - sag, 4.2, if (j + k + r) % 3 == 0 { c(0xffd060) } else { c(0xff5a3c) }, Mat::Glow);
                        }
                    }
                }
                for k in 0..7 {
                    let sp = if k % 2 == 0 { 9.0 } else { -7.0 };
                    let px = x0 + 14.0 + (hsh(bx + r, by, 440 + k) * (w - 28.0) + t * sp).rem_euclid(w - 28.0);
                    let py = y + 24.0 + (k % 3) as f32 * 6.0;
                    if k < 3 {
                        self.person_at(m, px, py, bx * 13 + by * 3 + r * 9 + k as i32, if sp > 0.0 { 0.0 } else { PI });
                    } else if k < 5 {
                        self.person_at(m, x0 + 34.0 + hsh(bx + r, by, 450 + k) * (w - 68.0), y + 19.0, bx * 13 + by * 3 + r * 9 + k as i32, -FRAC_PI_2);
                    }
                }
            }
        }
    }

    pub fn church(&mut self, m: &mut M, bx: i32, by: i32, x0: f32, y0: f32, w: f32) {
        self.floor(m, x0, y0, w, grass(), true);
        let (cx, cy) = (x0 + w * 0.36, y0 + 120.0);
        m.ground(cx - 10.0, cy, 20.0, y0 + w - cy, 2.3, c(0x8a8478), true, 60.0);
        let (wall, roof, trim) = (c(0xc8bca8), c(0x3e4658), c(0xe8e0d0));
        if let Some(s) = self.stand((bx, by, 500), cx, cy, 92.0, 150.0, 120.0) {
            let o = at(cx, cy, 2.0);
            m.shadow(cx - 42.0, cy - 66.0, 84.0, 132.0, 56.0 * s);
            let q = scl_h(&o, s);
            m.b(&q, 0.0, 0.0, 0.0, 90.0, 140.0, 4.0, c(0x7a766e));
            m.b(&q, 0.0, -8.0, 4.0, 72.0, 120.0, 40.0, wall);
            if s > 0.5 {
                m.gable(&yaw(&q, FRAC_PI_2), -8.0, 0.0, 44.0, 126.0, 82.0, 34.0, roof, wall);
                for i in 0..4 {
                    // buttresses and stained glass down both sides
                    let y = -56.0 + i as f32 * 30.0;
                    for sx in [-1.0, 1.0] {
                        m.b(&q, sx * 38.0, y - 13.0, 4.0, 6.0, 6.0, 32.0, trim);
                        m.e(&q, sx * 36.4, y, 14.0, 1.0, 9.0, 20.0, party(i + if sx > 0.0 { 2 } else { 0 }));
                    }
                }
                // bell tower over the door
                m.b(&q, 0.0, 58.0, 4.0, 34.0, 30.0, 74.0, wall);
                m.b(&q, 0.0, 58.0, 54.0, 37.0, 33.0, 3.0, trim);
                m.b(&q, 0.0, 58.0, 78.0, 38.0, 34.0, 3.0, trim);
                m.b(&q, 0.0, 73.4, 60.0, 14.0, 1.0, 16.0, c(0x1c1e26));
                let swing = pitch(&mv(&q, 0.0, 74.2, 74.0), (self.t * 1.8).sin() * 0.3);
                m.cone(&swing, 0.0, 0.0, -11.0, 4.6, 2.4, 8.0, c(0xe0b040), Mat::Plain);
                m.cone(&q, 0.0, 58.0, 81.0, 22.0, 2.0, 34.0, roof, Mat::Plain);
                m.b(&q, 0.0, 58.0, 115.0, 2.0, 2.0, 15.0, c(0xffd870));
                m.b(&q, 0.0, 58.0, 123.0, 9.0, 2.0, 2.0, c(0xffd870));
                // round window and doors
                for i in 0..8 {
                    let a = i as f32 * TAU / 8.0;
                    m.e(&q, a.cos() * 6.0, 73.4, 42.0 + a.sin() * 6.0, 4.2, 1.0, 4.2, party(i));
                }
                m.b(&q, 0.0, 73.2, 4.0, 18.0, 1.4, 25.0, trim);
                m.b(&q, 0.0, 74.0, 4.0, 14.0, 1.4, 22.0, c(0x5a3620));
                m.b(&q, 0.0, 74.6, 4.0, 1.0, 1.4, 22.0, c(0x2c1a10));
                for k in 0..2 {
                    m.b(&q, 0.0, 78.0 + k as f32 * 5.0, 0.0, 28.0 + k as f32 * 6.0, 6.0, 4.0 - k as f32 * 2.0, c(0x9a968c));
                }
                for sx in [-13.0, 13.0] {
                    m.e(&q, sx, 74.0, 20.0, 3.0, 2.0, 4.0, c(0xffd890));
                }
            }
        }
        // graveyard
        let (gx, gy) = (x0 + w * 0.66, y0 + 22.0);
        let (gw, gd) = (w * 0.31, 250.0);
        if self.lod > 0 {
            for (a, b) in [((gx, gy), (gx + gw, gy)), ((gx + gw, gy), (gx + gw, gy + gd)), ((gx, gy), (gx, gy + gd))] {
                if self.free((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0, 30.0) {
                    fence(m, a.0, a.1, b.0, b.1, 12.0, c(0x24282e));
                }
            }
        }
        for j in 0..6 {
            for i in 0..4 {
                let k = (510 + j * 4 + i) as u32;
                let (x, y) = (gx + 15.0 + i as f32 * 25.0, gy + 24.0 + j as f32 * 40.0);
                if hsh(bx, by, k) < 0.15 || !self.free(x, y, 8.0) {
                    continue;
                }
                let lean = (hsh(bx, by, k + 40) - 0.5) * 0.25;
                let o = roll(&at(x, y, 2.0), lean);
                let st = [c(0x8a8e94), c(0x9a9688), c(0x74787e)][(hsh(bx, by, k + 80) * 2.99) as usize];
                match (hsh(bx, by, k + 120) * 4.0) as i32 {
                    0 => {
                        m.b(&o, 0.0, 0.0, 0.0, 3.0, 3.0, 16.0, st);
                        m.b(&o, 0.0, 0.0, 9.0, 10.0, 3.0, 3.0, st);
                    }
                    1 => {
                        m.b(&o, 0.0, 0.0, 0.0, 9.0, 9.0, 4.0, st);
                        m.cone(&o, 0.0, 0.0, 4.0, 4.0, 1.6, 18.0, lighten(st, 0.06), Mat::Plain);
                    }
                    _ => {
                        m.b(&o, 0.0, 0.0, 0.0, 10.0, 3.0, 10.0, st);
                        m.b(&o, 0.0, 0.0, 10.0, 7.0, 3.0, 2.4, st);
                    }
                }
                if self.lod > 0 {
                    m.b(&at(x, y + 10.0, 2.0), 0.0, 0.0, 0.0, 9.0, 16.0, 1.2, c(0x54452f));
                    if hsh(bx, by, k + 160) < 0.4 {
                        m.b(&at(x + 2.0, y + 5.0, 2.0), 0.0, 0.0, 1.2, 3.0, 3.0, 3.0, party(i + j));
                    }
                }
            }
        }
        for k in 0..7u32 {
            let (tx, ty) = [(16.0, 26.0), (18.0, 112.0), (16.0, 210.0), (34.0, 300.0), (206.0, 296.0), (262.0, 304.0), (312.0, 296.0)][k as usize];
            let (tx, ty) = (x0 + tx, y0 + ty);
            if self.free(tx, ty, 12.0) {
                if let Some(s) = self.stand((bx, by, 520 + k as i32), tx, ty, 16.0, 14.0, 36.0) {
                    if s > 0.6 { tree(m, tx, ty, 11.0 + hsh(bx, by, 700 + k) * 3.0, k as f32) } else { bush(m, tx, ty, 7.0) }
                }
            }
        }
        if self.lod > 0 {
            // low mist between the stones
            for k in 0..8 {
                let u = (self.t * 0.02 + hsh(bx, by, 740 + k)).fract();
                let a = (u * PI).sin() * 0.10 * (0.3 + 0.7 * m.night);
                m.disc(gx + u * gw, gy + 20.0 + hsh(bx, by, 750 + k) * (gd - 40.0), 34.0, 9.0, Color::new(0.75, 0.82, 0.9, a), true);
            }
            self.lamp_lot(m, cx + 26.0, y0 + w - 60.0);
            self.person_at(m, cx + 16.0, y0 + w - 76.0, bx * 3 + by, 2.0);
        }
    }

    pub fn motel(&mut self, m: &mut M, bx: i32, by: i32, x0: f32, y0: f32, w: f32) {
        let t = self.t;
        self.floor(m, x0, y0, w, c(0x363a40), false);
        let (wall, door) = ([c(0xd8a890), c(0x9ac0b8), c(0xd8c890)][(hsh(bx, by, 600) * 2.99) as usize], c(0x2a7a7a));
        // two wings round a parking lot: (id, centre, length, turn)
        for (id, x, y, len, a) in [(600, x0 + w / 2.0, y0 + 36.0, 300.0, 0.0f32), (601, x0 + 36.0, y0 + 192.0, 226.0, -FRAC_PI_2)] {
            let (fw, fd) = if a == 0.0 { (len, 56.0) } else { (56.0, len) };
            let Some(s) = self.stand((bx, by, id), x, y, fw, fd, 52.0) else { continue };
            m.shadow(x - fw / 2.0, y - fd / 2.0, fw, fd, 46.0 * s);
            let q = scl_h(&yaw(&at(x, y, 2.0), a), s);
            m.b(&q, 0.0, -6.0, 0.0, len, 42.0, 44.0, wall);
            m.s(&q, 0.0, 0.0, 44.0, len + 6.0, 60.0, 4.0, c(0x5a4038));
            m.b(&q, 0.0, 30.4, 44.0, len + 8.0, 2.0, 5.0, c(0xf0e8d8));
            if s > 0.5 {
                let n = (len / 37.0) as i32;
                m.b(&q, 0.0, 21.0, 21.0, len - 0.6, 14.0, 2.4, c(0x9a948a));
                m.b(&q, 0.0, 27.4, 30.0, len, 1.2, 1.4, c(0xf0e8d8));
                for i in 0..n {
                    let dx = (i as f32 - (n - 1) as f32 / 2.0) * len / n as f32;
                    m.b(&q, dx + len / n as f32 / 2.0, 27.2, 0.0, 2.0, 2.0, 44.0, c(0xf0e8d8));
                    for f in 0..2 {
                        let h = f as f32 * 22.5;
                        let lit = hsh(bx * 31 + i, by * 17 + f, id as u32) < 0.5;
                        m.b(&q, dx - 8.0, 15.4, h + 1.0, 9.0, 1.0, 17.0, door);
                        m.part(&q, dx + 6.0, 15.4, h + 7.0, 12.0, 1.0, 9.0, if lit { c(0xffd27a) } else { c(0x243040) }, if lit { Mat::Glow } else { Mat::Plain });
                        if self.lod > 0 {
                            m.b(&q, dx + 6.0, 16.4, h + 2.0, 10.0, 2.0, 4.0, c(0xb8bec4));
                        }
                    }
                }
                if self.lod > 0 {
                    ac(m, &q, -len * 0.3, 0.0, 48.0, t);
                    ac(m, &q, len * 0.22, 0.0, 48.0, t + 1.0);
                }
            }
        }
        // pool
        let (px, py) = (x0 + w - 84.0, y0 + 124.0);
        if self.free(px, py, 54.0) {
            let o = at(px, py, 2.0);
            m.s(&o, 0.0, 0.0, 0.0, 128.0, 76.0, 2.0, c(0xb8ac98));
            m.b(&o, 0.0, 0.0, 2.0, 98.0, 48.0, 1.2, c(0xf0f4f6));
            m.part(&o, 0.0, 0.0, 2.4, 92.0, 42.0, 1.0, c(0x38c0e0), if m.night > 0.3 { Mat::Glow } else { Mat::Plain });
            if self.lod > 0 {
                for i in 0..6 {
                    let u = (t * 0.1 + i as f32 / 6.0).fract();
                    m.e(&o, -40.0 + u * 80.0, -15.0 + i as f32 * 6.0, 3.4, 13.0 * (u * PI).sin(), 1.2, 0.2, c(0xb0f0ff));
                }
                for i in 0..4 {
                    let lx = -42.0 + i as f32 * 28.0;
                    m.b(&o, lx, 31.0, 3.4, 8.0, 12.0, 1.4, party(i + bx));
                    m.b(&roll(&mv(&o, lx, 25.0, 4.0), -0.5), 0.0, 0.0, 0.0, 8.0, 1.2, 8.0, party(i + bx));
                }
                m.b(&o, 56.0, 30.0, 2.0, 1.4, 1.4, 22.0, c(0xe8e8e8));
                m.cone(&o, 56.0, 30.0, 22.0, 14.0, 1.0, 6.0, c(0xff5a6a), Mat::Plain);
                m.ball(&o, 18.0 + (t * 0.5).sin() * 8.0, (t * 0.4).cos() * 6.0, 5.0, 4.0, c(0xff6ad8), Mat::Plain);
            }
        }
        // parking
        for k in 0..6 {
            let lx = x0 + 96.0 + k as f32 * 38.0;
            let ry = y0 + w - 76.0;
            m.ground(lx - 18.0, ry - 22.0, 1.6, 44.0, 2.2, c(0xb8bcb4), false, 500.0);
            if hsh(bx, by, 640 + k) < 0.65 && self.free(lx, ry, 17.0) {
                car(m, lx, ry, 2.3, FRAC_PI_2, [c(0xc84040), c(0x3a6ac0), c(0xe0e0e0), c(0x2a2c32), c(0xe0b040)][(hsh(bx, by, 650 + k) * 4.99) as usize], false);
            }
        }
        // the sign
        let (sx, sy) = (x0 + w - 24.0, y0 + w - 20.0);
        if let Some(s) = self.stand((bx, by, 602), sx, sy, 34.0, 10.0, 84.0) {
            let q = scl_h(&at(sx, sy, 2.0), s);
            m.b(&q, 12.0, 0.0, 0.0, 4.0, 4.0, 80.0, c(0x4a5058));
            m.b(&q, -4.0, 0.0, 44.0, 36.0, 5.0, 34.0, c(0x2a1c48));
            let on = (t * 1.2).sin() > -0.9;
            let pink = if on { c(0xff5ac8) } else { c(0x5a2a4a) };
            // M O T E L down the board as five blocky tiles, with a star on top
            for i in 0..5 {
                m.e(&q, -16.0 + i as f32 * 6.0, 2.8, 62.0, 4.4, 1.0, 9.0, pink);
            }
            m.e(&q, -4.0, 2.8, 50.0, 26.0, 1.0, 4.0, if (t * 2.0) as i32 % 2 == 0 { c(0x5affc8) } else { c(0x2a8a6a) });
            for i in 0..4 {
                let lit = (t * 4.0) as i32 % 4 == i;
                m.e(&q, -24.0 - i as f32 * 1.5, 0.0, 40.0 - i as f32 * 5.0, 5.0, 4.0, 4.0, if lit { c(0xffe060) } else { c(0x6a5420) });
            }
            let star = roll(&mv(&q, -4.0, 0.0, 84.0), 0.0);
            m.e(&star, 0.0, 0.0, -2.0, 13.0, 3.0, 4.0, c(0xffe060));
            m.e(&star, 0.0, 0.0, -6.5, 4.0, 3.0, 13.0, c(0xffe060));
        }
        self.lamp_lot(m, x0 + 110.0, y0 + w - 130.0);
        if self.lod > 0 {
            self.person_at(m, x0 + 100.0, y0 + 110.0, bx * 5 + by * 9, 1.0);
            self.person_at(m, px - 30.0, py + 50.0, bx * 5 + by * 9 + 1, -1.2);
        }
    }

    /// Rain on the streets of one block: long reflections under the lights, splashes, steam.
    pub fn wet(&self, m: &mut M, bx: i32, by: i32, rain: f32) {
        let (x, y) = (bx as f32 * ROAD, by as f32 * ROAD);
        let damp = match biome() {
            1 | 2 => 0.0,
            3 => 0.25 + 0.75 * rain,
            _ => 0.45 + 0.55 * rain,
        } * m.night;
        if damp > 0.05 {
            for (w, a) in [(22.0, 0.10), (9.0, 0.16)] {
                m.streak(x + 1.0, y + 4.0, w, 120.0, 0.9, Color::new(1.0, 0.84, 0.55, a * damp));
            }
            let p = ((self.t / 9.0 + hsh(bx, by, 5)).fract() * 3.0) as usize;
            m.streak(x + 22.0, y + 10.0, 7.0, 60.0, 0.95, rgba([c(0x40ff70), c(0xffc030), c(0xff3838)][p.min(2)], 0.16 * damp));
            if hsh(bx, by, 77) < 0.5 {
                let col = [c(0xff4df0), c(0x4dfff0), c(0xff7a3a), c(0x7a6aff)][(hsh(bx, by, 78) * 3.99) as usize];
                let nx = x + 80.0 + hsh(bx, by, 79) * 240.0;
                for (dx, w, a) in [(-24.0, 8.0, 0.13), (-4.0, 20.0, 0.16), (18.0, 6.0, 0.11)] {
                    m.streak(nx + dx, y + 380.0, w, 42.0, 0.9, rgba(col, a * damp));
                }
            }
        }
        if rain > 0.1 && self.lod > 0 && biome() != 1 && biome() != 2 {
            let n = if self.lod == 2 { 70 } else { 34 };
            for i in 0..n {
                let ph = self.t * 2.6 + hsh(bx + i, by, 900);
                let (k, s) = (ph.fract(), ph.floor() as i32);
                if hsh(i, s, 901) > rain {
                    continue;
                }
                let (px, py) = (x + hsh(i + bx, s, 902) * ROAD, y + hsh(i, s + by, 903) * ROAD);
                if self.free(px, py, 2.0) {
                    m.ring(px, py, 1.0 + k * 5.0, 0.7, 2.95, Color::new(0.75, 0.86, 1.0, 0.34 * (1.0 - k)));
                }
            }
        }
        // a steaming manhole on some corners
        if self.lod > 0 && hsh(bx, by, 910) < 0.3 {
            let o = at(x + 9.0, y + 120.0 + hsh(bx, by, 911) * 160.0, 0.0);
            m.cyl(&o, 0.0, 0.0, 0.2, 6.5, 0.7, c(0x1a1c20));
            m.cyl(&o, 0.0, 0.0, 0.3, 5.0, 0.8, c(0x3a3e44));
            for i in 0..6 {
                let k = (self.t * 0.22 + i as f32 / 6.0).fract();
                let dx = (self.t * 0.8 + i as f32 * 2.0).sin() * 3.0 * k + k * 12.0;
                m.ball(&o, dx, 0.0, 3.0 + k * 46.0, 2.6 + k * 9.0, Color::new(0.78, 0.82, 0.88, 0.17 * (1.0 - k)), Mat::Plain);
            }
        }
    }
}


/// Ad blimp: crosses the city slowly, high over the roofs.
pub fn blimp(m: &mut M, t: f32) {
    let x = (t * 22.0 + 1500.0).rem_euclid(WW + 2400.0) - 1200.0;
    let y = WH * 0.5 + (t * 0.011).sin() * WH * 0.36;
    if m.fog_at(x, y) > 0.6 {
        return;
    }
    let o = at(x, y, 250.0 + (t * 0.5).sin() * 5.0);
    m.disc(x - 60.0, y + 50.0, 74.0, 2.95, Color::new(0.0, 0.0, 0.0, 0.28), true);
    let skin = c(0xc8ced8);
    let seg = [(-78.0, 9.0), (-60.0, 20.0), (-34.0, 27.0), (0.0, 30.0), (34.0, 27.0), (58.0, 19.0), (74.0, 8.0)];
    let lie = pitch(&o, -FRAC_PI_2);
    for k in seg.windows(2) {
        m.cone(&lie, 0.0, 0.0, k[0].0, k[0].1, k[1].1, k[1].0 - k[0].0, if k[0].0 < -50.0 || k[0].0 > 50.0 { c(0x6aff5a) } else { skin }, Mat::Plain);
    }
    for (dy, dh) in [(16.0, 0.0), (-16.0, 0.0), (0.0, 16.0), (0.0, -16.0)] {
        m.b(&o, -68.0, dy, dh - if dh == 0.0 { 1.0 } else { 10.0 }, 22.0, if dy == 0.0 { 2.0 } else { 20.0 }, if dy == 0.0 { 20.0 } else { 2.0 }, c(0x4ac83a));
    }
    m.b(&o, 6.0, 0.0, -40.0, 34.0, 12.0, 11.0, c(0x2c3440));
    m.e(&o, 8.0, 6.2, -36.0, 26.0, 0.8, 4.0, c(0xffe0a0));
    // lit message board on the camera side
    m.b(&o, 0.0, 28.0, -16.0, 66.0, 4.0, 26.0, c(0x14161c));
    for i in 0..11 {
        for j in 0..4 {
            let on = hsh((i + (t * 3.0) as i32) % 23, j, 12) < 0.5;
            if on {
                m.e(&o, -28.0 + i as f32 * 5.6, 30.4, -13.0 + j as f32 * 5.4, 4.4, 0.8, 4.2, if j < 2 { c(0x8dff5a) } else { c(0xffd84a) });
            }
        }
    }
    if (t * 1.4).fract() < 0.2 {
        m.e(&o, 0.0, 0.0, -44.0, 4.0, 4.0, 4.0, c(0xff3030));
    }
}

/// Where the police helicopter is while it circles a spot, and which way it faces.
pub fn chopper_at(hx: f32, hy: f32, t: f32) -> (f32, f32, f32) {
    let a = t * 0.28;
    (hx + a.cos() * 270.0, hy - 40.0 + a.sin() * 210.0, a + FRAC_PI_2)
}

/// Police helicopter with a searchlight sweeping the streets.
pub fn chopper(m: &mut M, hx: f32, hy: f32, t: f32) {
    let (x, y, a) = chopper_at(hx, hy, t);
    let o = roll(&yaw(&at(x, y, 120.0 + (t * 1.1).sin() * 4.0), a), 0.12);
    m.disc(x - 24.0, y + 20.0, 26.0, 2.95, Color::new(0.0, 0.0, 0.0, 0.35), true);
    let (navy, white) = (c(0x1c3468), c(0xe8ecf2));
    m.b(&o, 0.0, 0.0, 0.0, 30.0, 14.0, 13.0, navy);
    m.b(&o, 0.0, 0.0, 4.0, 30.4, 14.4, 4.0, white);
    m.b(&o, 13.0, 0.0, 3.0, 10.0, 12.0, 11.0, c(0x8ad8f0));
    m.b(&o, -28.0, 0.0, 5.0, 30.0, 4.0, 5.0, navy);
    m.b(&o, -42.0, 0.0, 6.0, 5.0, 2.0, 12.0, white);
    let tail = pitch(&mv(&o, -42.0, 2.6, 14.0), t * 26.0);
    m.b(&tail, 0.0, 0.0, -6.0, 1.6, 0.8, 12.0, c(0x2a2c30));
    for s in [-7.0, 7.0] {
        m.b(&o, 0.0, s, -6.0, 30.0, 1.6, 1.6, c(0x2a2c30));
        for k in [-9.0, 9.0] {
            m.b(&o, k, s, -5.0, 1.4, 1.4, 6.0, c(0x2a2c30));
        }
    }
    m.b(&o, 0.0, 0.0, 13.0, 3.0, 3.0, 5.0, c(0x2a2c30));
    let r = yaw(&mv(&o, 0.0, 0.0, 18.0), t * 22.0);
    for k in 0..2 {
        m.b(&yaw(&r, k as f32 * FRAC_PI_2), 0.0, 0.0, 0.0, 68.0, 2.6, 0.8, c(0x2a2c30));
    }
    m.cyl(&mv(&o, 0.0, 0.0, 18.2), 0.0, 0.0, 0.0, 34.0, 0.5, Color::new(0.8, 0.85, 0.9, 0.10));
    let on = (t * 4.0) as i32 % 2 == 0;
    m.e(&o, -4.0, 0.0, -2.4, 4.0, 4.0, 2.4, if on { c(0xff3030) } else { c(0x3070ff) });
    let (lx, ly) = search_spot(hx, hy, t);
    m.disc(lx, ly, 46.0, 2.97, Color::new(1.0, 0.98, 0.85, 0.22), true);
    // the beam, as a thin fan of long pieces
    for k in 0..6 {
        let b = k as f32 / 6.0 * TAU;
        m.bar(&at(0.0, 0.0, 0.0), (x, y, 118.0), (lx + b.cos() * 22.0, ly + b.sin() * 22.0, 3.0), 13.0, Color::new(1.0, 0.98, 0.85, 0.022), Mat::Glow);
    }
}

pub fn search_spot(hx: f32, hy: f32, t: f32) -> (f32, f32) {
    (hx + (t * 0.53).sin() * 190.0, hy + (t * 0.41).cos() * 150.0)
}

/// Everything that floats or flies high: the blimp, hot air balloons over the country by day, a plane with its trail.
pub fn sky(m: &mut M, w: Rect, t: f32) {
    blimp(m, t);
    let keep = m.scenery;
    m.scenery = true;
    let inside = |x: f32, y: f32, r: f32| x > w.x - r && x < w.x + w.w + r && y > w.y - r && y < w.y + w.h + r * 2.0;
    if m.night < 0.6 {
        for i in 0..7i32 {
            // each keeps to its own stretch of country
            let (hx, hy) = [(8.0, 26.5), (12.0, 28.6), (16.5, 4.6), (28.0, 25.5), (4.5, 15.0), (25.5, 7.0), (18.5, 27.5)][i as usize];
            let s = i as f32;
            let (x, y) = ((hx + 1.4 * (t * 0.011 + s * 1.9).sin()) * ROAD, (hy + 0.9 * (t * 0.014 + s * 2.7).cos()) * ROAD);
            if !inside(x, y, 260.0) {
                continue;
            }
            let h = 165.0 + 40.0 * hsh(i, 1, 64) + (t * 0.35 + s).sin() * 9.0 + crate::areas::hill(x, y).max(0.0);
            m.disc(x - 40.0, y + 34.0, 40.0, 2.9 + crate::areas::lift(x - 40.0, y + 34.0), Color::new(0.0, 0.0, 0.0, 0.26 * (1.0 - m.night)), true);
            let (a, b) = [(0xe8453a, 0xfff0d0), (0xf0a020, 0x3a6ac0), (0x7a4ac0, 0xf0d040), (0x2a9a8a, 0xfff4e0), (0xe85a9a, 0x5ac8e8), (0x3a7ad0, 0xf4f4f4), (0xf0d040, 0xe05a2a)][i as usize];
            let o = yaw(&at(x, y, h), t * 0.05 + s);
            // the bag: rings of coloured panels, wide at the shoulder and narrow at the mouth
            let ring = [(26.0, 7.0, 15.0), (39.0, 15.0, 26.0), (56.0, 26.0, 33.0), (74.0, 33.0, 31.0), (90.0, 31.0, 21.0), (101.0, 21.0, 6.0)];
            for (q, w) in ring.windows(2).enumerate() {
                let (r0, r1, h0, h1) = (w[0].1, w[1].1, w[0].0, w[1].0);
                m.cone(&yaw(&o, q as f32 * 0.31), 0.0, 0.0, h0, r0, r1, h1 - h0, c(if q % 2 == 0 { a } else { b }), Mat::Plain);
            }
            m.cone(&o, 0.0, 0.0, 101.0, 21.0, 5.0, 6.0, c(a), Mat::Plain);
            for (dx, dy) in [(-5.0, -5.0), (5.0, -5.0), (-5.0, 5.0), (5.0, 5.0)] {
                m.bar(&o, (dx, dy, 9.0), (dx * 1.2, dy * 1.2, 27.0), 0.8, c(0x6a5238), Mat::Plain);
            }
            m.b(&o, 0.0, 0.0, 0.0, 13.0, 13.0, 9.0, c(0xa8763c));
            m.b(&o, 0.0, 0.0, 8.0, 14.4, 14.4, 1.6, c(0x6a4424));
            for (dx, col) in [(-3.0, 0x3a6ac0u32), (3.0, 0xd04a3a)] {
                m.b(&o, dx, 0.0, 6.0, 3.6, 4.4, 6.0, c(col));
                m.b(&o, dx, 0.0, 12.0, 3.2, 3.2, 3.4, c(0xe8bd94));
            }
            if (t * 0.4 + s * 0.7).fract() < 0.3 {
                m.ball(&o, 0.0, 0.0, 23.0, 3.4 + (t * 30.0).sin() * 0.6, c(0xffa030), Mat::Glow);
            }
        }
    }
    // an airliner every so often, high up, drawing a white line behind it
    let n = (t / 38.0).floor();
    let i = n as i32 % 9973;
    let k = (t - n * 38.0) / 30.0;
    if k < 1.3 {
        let up = hsh(i, 1, 66) < 0.5;
        let a = (hsh(i, 2, 66) - 0.5) * 0.9 + if up { 0.0 } else { PI };
        let run = WW * 1.5;
        let (cx, cy) = (WW * 0.5, WH * (0.2 + 0.6 * hsh(i, 3, 66)));
        let p = |d: f32| (cx + a.cos() * d, cy + a.sin() * d);
        let head = (k - 0.5) * run;
        let (x, y) = p(head);
        let h = 330.0;
        if inside(x, y, 200.0) && k < 1.0 {
            crate::builds::jet(m, &yaw(&at(x, y, h), a), c(0x3a7ad0));
            m.disc(x - 80.0, y + 70.0, 34.0, 2.9 + crate::areas::lift(x - 80.0, y + 70.0), Color::new(0.0, 0.0, 0.0, 0.2 * (1.0 - m.night)), true);
            if (t * 1.3).fract() < 0.25 {
                m.e(&at(x, y, h - 4.0), 0.0, 0.0, 0.0, 4.0, 4.0, 4.0, c(0xff4040));
            }
        }
        for q in 0..34 {
            let back = 46.0 + q as f32 * 90.0;
            let (x, y) = p(head - back);
            if !inside(x, y, 150.0) {
                continue;
            }
            let age = q as f32 / 34.0;
            let o = yaw(&at(x, y, h), a);
            for s in [-1.0, 1.0] {
                m.b(&o, 0.0, s * (7.0 + age * 12.0), 0.0, 90.0, 3.0 + age * 16.0, 1.0, Color::new(1.0, 1.0, 1.0, 0.30 * (1.0 - age) * (1.0 - 0.6 * m.night)));
            }
        }
    }
    m.scenery = keep;
}

/// Flocks of birds by day and at dusk, each with a home it keeps to: gulls on the coast and the water, crows over the
/// farms, geese and starlings in between, parrots in the jungle port, vultures round the canyon.
pub fn birds(m: &mut M, w: Rect, t: f32) {
    if m.night > 0.85 {
        return;
    }
    // home in blocks, reach, sort: 0 gull, 1 crow, 2 small brown, 3 vulture, 4 parrot, 5 pigeon
    const HOME: [(f32, f32, f32, u8); 22] = [
        (30.6, 10.0, 1.8, 0), (30.8, 14.0, 1.6, 0), (30.6, 18.5, 1.8, 0), (28.6, 9.6, 1.0, 0), (23.6, 16.5, 1.4, 0), (21.5, 29.8, 1.3, 0),
        (9.0, 25.2, 1.6, 1), (7.4, 24.0, 1.0, 1), (15.6, 26.8, 1.4, 1), (11.4, 29.2, 1.3, 1),
        (5.0, 26.6, 1.8, 2), (3.0, 22.8, 1.5, 2), (6.0, 20.6, 1.3, 2), (16.0, 4.4, 1.8, 2), (22.4, 6.4, 1.4, 2), (3.2, 29.6, 1.3, 2),
        (27.6, 27.0, 1.4, 3), (29.2, 22.4, 1.2, 3),
        (18.4, 14.0, 1.0, 5), (14.4, 11.0, 1.6, 5), (10.6, 18.4, 1.4, 5), (17.0, 20.4, 1.6, 5),
    ];
    for (f, &(hx, hy, reach, sort)) in HOME.iter().enumerate() {
        let f = f as i32;
        let sort = if biome() == 3 && matches!(sort, 2 | 5) { 4 } else { sort };
        let sp = 0.045 + 0.03 * hsh(f, 1, 60);
        let a = t * sp * if f % 2 == 0 { 1.0 } else { -1.0 } + hsh(f, 2, 60) * TAU;
        // round and round in a figure that never quite repeats
        let place = |a: f32| ((hx + reach * (a + 0.6 * (a * 0.37).sin()).cos()) * ROAD, (hy + reach * 0.75 * (a * 1.31 + 0.5).sin()) * ROAD);
        let (x, y) = place(a);
        if !w.contains(vec2(x, y)) || m.fog_at(x, y) > 0.8 {
            continue;
        }
        let (x2, y2) = place(a + 0.02 * if f % 2 == 0 { 1.0 } else { -1.0 });
        let dir = (y2 - y).atan2(x2 - x);
        let base = crate::areas::hill(x, y).max(0.0) + match sort { 3 => 120.0, 5 => 105.0, 1 => 48.0, 0 => 62.0, _ => 75.0 } + hsh(f, 5, 60) * 25.0;
        let (body, wing, tip, size, n) = match sort {
            0 => (0xf4f6f8, 0xd4dae0, 0x3a4048, 1.15, 6),
            1 => (0x1c1e24, 0x26282e, 0x14161a, 1.0, 8),
            3 => (0x3a2c24, 0x46362a, 0x201814, 1.9, 3),
            4 => ([0xe84030, 0x30a8e0, 0x40c050][f as usize % 3], [0xf0b020, 0x2a70d0, 0xe0d030][f as usize % 3], 0x2050b0, 1.0, 6),
            5 => (0x8a94a4, 0xa8b2c0, 0x5a6470, 0.9, 9),
            _ => (0x7a6248, 0x92785a, 0x4a3a2a, 0.8, 9),
        };
        for i in 0..n {
            // geese fly in a V, the rest in a loose crowd
            let (back, side) = if sort == 2 { (((i + 1) / 2) as f32 * 11.0, if i % 2 == 0 { 1.0 } else { -1.0 } * ((i + 1) / 2) as f32 * 9.0) } else { (hsh(f, i, 61) * 60.0 * size, (hsh(f, i, 62) - 0.5) * 80.0 * size + (t * 0.9 + i as f32).sin() * 7.0) };
            let o = scl(&yaw(&at(x - dir.cos() * back - dir.sin() * side, y - dir.sin() * back + dir.cos() * side, base + (t * 0.8 + i as f32 * 2.0).sin() * 5.0), dir + (t * 0.5 + i as f32).sin() * 0.15), size);
            // gulls and vultures glide more than they flap
            let ph = t * if sort == 3 { 2.0 } else { 8.5 } + i as f32 * 1.7;
            let flap = if matches!(sort, 0 | 3) { ph.sin() * 0.55 * (0.25 + 0.75 * ((t * 0.5 + i as f32).sin() > 0.2) as i32 as f32) + 0.12 } else { ph.sin() * 0.7 };
            m.b(&o, 0.0, 0.0, 0.0, 7.0, 2.0, 1.8, c(body));
            m.b(&o, 4.2, 0.0, 0.6, 1.8, 1.0, 0.8, c(0xf0a030));
            for s in [-1.0, 1.0] {
                let r = roll(&mv(&o, 0.0, s * 0.8, 1.0), s * flap);
                m.b(&r, 0.2, s * 3.0, 0.0, 3.2, 5.6, 0.7, c(wing));
                m.b(&r, -0.4, s * 7.0, 0.0, 2.2, 2.6, 0.6, c(tip));
            }
        }
    }
}

/// The strike going on right now, if any: its number and how many seconds old it is.
fn strike(t: f32, storm: f32) -> Option<(i32, f32)> {
    if storm < 0.35 {
        return None;
    }
    let n = (t / 11.0).floor();
    let k = t - n * 11.0 - 1.5 - hsh(n as i32, 4, 70) * 7.0;
    (0.0..1.1).contains(&k).then_some((n as i32, k))
}
/// How bright the sky is from lightning right now (0 most of the time). Soft double pulses, well apart.
/// `storm` is the strength of the thunderstorm, see `Weather`.
pub fn lightning(t: f32, storm: f32) -> f32 {
    strike(t, storm).map_or(0.0, |(_, k)| (1.0 - k / 1.1).powi(2) * if k < 0.35 { 0.55 } else { 0.8 } * storm)
}
/// The bolt itself: jagged, forked, from the clouds down to the ground somewhere in view.
pub fn bolts(m: &mut M, w: Rect, t: f32, storm: f32) {
    let Some((n, k)) = strike(t, storm) else { return };
    // it flickers twice and is gone
    let lit = if k < 0.12 { 1.0 } else if k < 0.17 { 0.25 } else if k < 0.5 { 1.0 - (k - 0.17) / 0.33 } else { return };
    let len = 2f32.powf(w.w.max(w.h).max(64.0).log2().ceil());
    let fit = |a: f32, lo: f32, size: f32| lo + (a - lo).rem_euclid(len).min(len - 1.0) / len * size;
    let (x, y) = (fit(hsh(n, 1, 71) * len, w.x, w.w * 0.8) + w.w * 0.1, fit(hsh(n, 2, 71) * len, w.y, w.h * 0.6) + w.h * 0.12);
    let foot = 2.0 + crate::areas::hill(x, y).max(crate::areas::WATER);
    let o = at(0.0, 0.0, 0.0);
    let (core, glow) = (Color::new(0.95, 0.97, 1.0, 1.0), Color::new(0.55, 0.65, 1.0, 0.28 * lit));
    let thick = 2.4 + w.w / 900.0;
    let mut fork = |m: &mut M, from: (f32, f32, f32), to: (f32, f32, f32), parts: i32, wild: f32, th: f32, seed: i32| {
        let mut p = from;
        for i in 1..=parts {
            let f = i as f32 / parts as f32;
            let j = |q: u32| (hsh(n * 13 + i, seed, q) - 0.5) * wild * (1.0 - f * f);
            let q = (from.0 + (to.0 - from.0) * f + j(72), from.1 + (to.1 - from.1) * f + j(73), from.2 + (to.2 - from.2) * f);
            m.bar(&o, p, q, th * (0.6 + 0.4 * lit), core, Mat::Glow);
            m.bar(&o, p, q, th * 4.0, glow, Mat::Glow);
            p = q;
        }
    };
    let top = (x + 90.0 * (hsh(n, 3, 71) - 0.5), y - 60.0, foot + 640.0);
    fork(m, top, (x, y, foot), 12, 120.0, thick, 1);
    for b in 0..4 {
        let f = 0.25 + 0.16 * b as f32;
        let at = (top.0 + (x - top.0) * f, top.1 + (y - top.1) * f, top.2 + (foot - top.2) * f);
        let side = if b % 2 == 0 { 1.0 } else { -1.0 };
        fork(m, at, (at.0 + side * (90.0 + 60.0 * hsh(n, b, 74)), at.1 + 30.0, at.2 - 170.0), 5, 50.0, thick * 0.5, 5 + b);
    }
    m.disc(x, y, 90.0, foot + 0.9, Color::new(0.75, 0.82, 1.0, 0.6 * lit), true);
}
/// How close the nearest fairground is to this spot: 1 right at it, 0 out of earshot.

/// How close the nearest fairground is to this spot: 1 right at it, 0 out of earshot.
pub fn fair_near(x: f32, y: f32) -> f32 {
    let (bx, by) = ((x / ROAD).floor() as i32, (y / ROAD).floor() as i32);
    let mut best = 0.0f32;
    for gy in by - 2..=by + 2 {
        for gx in bx - 2..=bx + 2 {
            let (cx, cy) = (gx as f32 * ROAD + 200.0, gy as f32 * ROAD + 200.0);
            if kind(gx, gy) == Some(BK::Fair) && !near_home(cx, cy) {
                best = best.max(1.0 - ((cx - x).hypot(cy - y) - 120.0).max(0.0) / 700.0);
            }
        }
    }
    best * best
}

/// Coloured light from the city blocks, by what town.rs puts on them.
pub fn block_lights(m: &mut M, bx: i32, by: i32) {
    let (x, y) = (bx as f32 * ROAD, by as f32 * ROAD);
    if near_home(x + 200.0, y + 200.0) {
        return;
    }
    let Some(k) = kind(bx, by) else { return };
    if k == BK::Super(1) {
        // floodlight on this quarter of the pitch
        let (sx, sy) = (if bx == 10 { -1.0 } else { 1.0 }, if by == 17 { -1.0 } else { 1.0 });
        m.light(4400.0 + sx * 90.0, 7200.0 + sy * 50.0, 190.0, c(0xf0fff0), 0.45);
        return;
    }
    let spots: &[(f32, f32, f32, u32, f32)] = match k {
        BK::Church => &[(154.0, 250.0, 110.0, 0xffd890, 0.9)],
        BK::Fair => &[(200.0, 130.0, 190.0, 0xff8ae8, 1.0), (106.0, 304.0, 110.0, 0xffd070, 1.2), (306.0, 290.0, 110.0, 0x8ae0ff, 0.8), (200.0, 240.0, 130.0, 0xfff0c0, 0.9)],
        BK::Market | BK::Food => &[(110.0, 120.0, 150.0, 0xff9a50, 1.1), (290.0, 120.0, 150.0, 0xff9a50, 1.1), (110.0, 280.0, 150.0, 0xff9a50, 1.1), (290.0, 280.0, 150.0, 0xff9a50, 1.1)],
        BK::Motel => &[(282.0, 158.0, 130.0, 0x50d0ff, 1.1), (342.0, 346.0, 100.0, 0xff5ac8, 1.2), (180.0, 100.0, 130.0, 0xffd890, 0.7)],
        BK::Casino => &[(200.0, 320.0, 190.0, 0xffc050, 1.3), (110.0, 340.0, 120.0, 0xff5a8a, 1.0), (290.0, 340.0, 120.0, 0xff5a8a, 1.0)],
        BK::Theatre => &[(200.0, 330.0, 180.0, 0xffe0a0, 1.2), (200.0, 260.0, 120.0, 0xff6a6a, 0.8)],
        BK::Arcade => &[(130.0, 330.0, 150.0, 0x50f0ff, 1.1), (280.0, 330.0, 150.0, 0xff5af0, 1.1)],
        BK::Screens => &[(200.0, 320.0, 210.0, 0x7ab8ff, 1.0), (110.0, 330.0, 130.0, 0xff7ac0, 0.8)],
        BK::Temple => &[(200.0, 250.0, 180.0, 0xffa050, 1.0)],
        BK::Smelter => &[(200.0, 220.0, 180.0, 0xff7a30, 1.3)],
        BK::Cafes | BK::Clock => &[(200.0, 280.0, 180.0, 0xffd890, 0.9)],
        BK::Glass => &[(200.0, 180.0, 170.0, 0xa0ffb0, 0.7)],
        BK::Mansion | BK::Modern => &[(200.0, 260.0, 150.0, 0x60d0f0, 0.8)],
        BK::Super(2) => &[(200.0, 200.0, 170.0, 0xffe0a8, 0.6)],
        BK::Super(3) => &[(200.0, 240.0, 230.0, 0xffdca0, 1.0)],
        BK::River => &[(120.0, 120.0, 130.0, 0xffd8a0, 0.6), (280.0, 280.0, 130.0, 0xffd8a0, 0.6)],
        BK::Rows | BK::Ring | BK::Slant | BK::Close | BK::Ell => match crate::areas::area(bx, by).kind {
            AK::Neon => &[(110.0, 360.0, 150.0, 0xff4df0, 1.0), (290.0, 360.0, 150.0, 0x4dd8ff, 1.0), (200.0, 194.0, 130.0, 0xa06aff, 0.8)],
            AK::Lantern => &[(110.0, 360.0, 140.0, 0xff8a40, 0.9), (290.0, 360.0, 140.0, 0xff8a40, 0.9), (200.0, 194.0, 130.0, 0xff7040, 0.9)],
            AK::Core => &[(200.0, 366.0, 180.0, 0xffe4b8, 0.7)],
            AK::Old => &[(200.0, 220.0, 150.0, 0xffd090, 0.6)],
            _ => &[],
        },
        _ => &[],
    };
    for &(a, b, r, col, k) in spots {
        m.light(x + a, y + b, r, c(col), k);
    }
}
