//! Drawing: a small "pen" that maps local shape coordinates to the screen
//! (offset, scale, rotation), plus the building, unit and city renderers.
use crate::defs::*;
use macroquad::prelude::*;

#[derive(Clone, Copy)]
pub struct Pen {
    pub ox: f32,
    pub oy: f32,
    pub s: f32,
    pub c: f32,
    pub sn: f32,
    pub a: f32, // alpha multiplier
}
impl Pen {
    pub fn new(ox: f32, oy: f32, s: f32) -> Pen {
        Pen { ox, oy, s, c: 1.0, sn: 0.0, a: 1.0 }
    }
    pub fn rot(mut self, ang: f32) -> Pen {
        self.c = ang.cos();
        self.sn = ang.sin();
        self
    }
    pub fn alpha(mut self, a: f32) -> Pen {
        self.a = a;
        self
    }
    /// A pen moved to local point (x, y), keeping scale and rotation.
    pub fn at(&self, x: f32, y: f32) -> Pen {
        let p = self.p(x, y);
        Pen { ox: p.x, oy: p.y, ..*self }
    }
    fn col(&self, c: Color) -> Color {
        Color::new(c.r, c.g, c.b, c.a * self.a)
    }
    pub fn p(&self, x: f32, y: f32) -> Vec2 {
        vec2(self.ox + (x * self.c - y * self.sn) * self.s, self.oy + (x * self.sn + y * self.c) * self.s)
    }
    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32, col: Color) {
        let col = self.col(col);
        if self.sn == 0.0 && self.c == 1.0 {
            draw_rectangle(self.ox + x * self.s, self.oy + y * self.s, w * self.s, h * self.s, col);
        } else {
            let (a, b, c, d) = (self.p(x, y), self.p(x + w, y), self.p(x + w, y + h), self.p(x, y + h));
            draw_triangle(a, b, c, col);
            draw_triangle(a, c, d, col);
        }
    }
    pub fn rect_l(&self, x: f32, y: f32, w: f32, h: f32, th: f32, col: Color) {
        let col = self.col(col);
        let (a, b, c, d) = (self.p(x, y), self.p(x + w, y), self.p(x + w, y + h), self.p(x, y + h));
        for (p, q) in [(a, b), (b, c), (c, d), (d, a)] {
            draw_line(p.x, p.y, q.x, q.y, th * self.s.max(0.5), col);
        }
    }
    pub fn circ(&self, x: f32, y: f32, r: f32, col: Color) {
        let p = self.p(x, y);
        draw_circle(p.x, p.y, r * self.s, self.col(col));
    }
    pub fn circ_l(&self, x: f32, y: f32, r: f32, th: f32, col: Color) {
        let p = self.p(x, y);
        draw_circle_lines(p.x, p.y, r * self.s, th * self.s.max(0.5), self.col(col));
    }
    pub fn ell(&self, x: f32, y: f32, w: f32, h: f32, col: Color) {
        let p = self.p(x, y);
        draw_ellipse(p.x, p.y, w * self.s, h * self.s, self.sn.atan2(self.c).to_degrees(), self.col(col));
    }
    pub fn line(&self, x1: f32, y1: f32, x2: f32, y2: f32, th: f32, col: Color) {
        let (a, b) = (self.p(x1, y1), self.p(x2, y2));
        draw_line(a.x, a.y, b.x, b.y, th * self.s.max(0.5), self.col(col));
    }
    pub fn tri(&self, a: (f32, f32), b: (f32, f32), c: (f32, f32), col: Color) {
        draw_triangle(self.p(a.0, a.1), self.p(b.0, b.1), self.p(c.0, c.1), self.col(col));
    }
    /// Roof slab with a lit top edge and a dark bottom edge.
    pub fn roof(&self, x: f32, y: f32, w: f32, h: f32, base: Color) {
        self.rect(x, y, w, h, base);
        self.rect(x, y, w, 3.0, lighten(base, 0.18));
        self.rect(x, y + h - 3.0, w, 3.0, darken(base, 0.25));
    }
    /// Spinning rooftop fan.
    pub fn fan(&self, x: f32, y: f32, r: f32, t: f32) {
        self.circ(x, y, r, c(0x6b727c));
        self.circ(x, y, r - 2.0, c(0x2a2e33));
        let q = self.at(x, y).rot(t * 6.0);
        for k in 0..3 {
            let a = k as f32 * 2.094;
            q.tri((0.0, 0.0), (a.cos() * (r - 2.5), a.sin() * (r - 2.5)), ((a + 0.6).cos() * (r - 2.5), (a + 0.6).sin() * (r - 2.5)), c(0x8a929c));
        }
    }
}

pub fn rgba(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, a)
}
pub fn lighten(c: Color, k: f32) -> Color {
    Color::new(c.r + (1.0 - c.r) * k, c.g + (1.0 - c.g) * k, c.b + (1.0 - c.b) * k, c.a)
}
pub fn darken(c: Color, k: f32) -> Color {
    Color::new(c.r * (1.0 - k), c.g * (1.0 - k), c.b * (1.0 - k), c.a)
}
pub fn hsh(a: i32, b: i32, k: u32) -> f32 {
    let mut h = (a as u32).wrapping_mul(0x9E3779B1) ^ (b as u32).wrapping_mul(0x85EBCA77) ^ k.wrapping_mul(0xC2B2AE3D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A2D39);
    h ^= h >> 15;
    (h & 0xFFFFFF) as f32 / 16777216.0
}

pub fn blink(t: f32, rate: f32, off: f32) -> bool {
    ((t * rate + off) % 1.0) < 0.5
}

fn draw_lab(p: &Pen, style: u8, col: Color, s: f32, t: f32) {
    let h = s / 2.0;
    let dk = darken(col, 0.55);
    match style {
        0 => {
            // greenhouse: tinted glass, frame, grow lamps, plant rows
            p.rect(-h, -h, s, s, c(0x1d2a20));
            for row in 0..4 {
                let y = -h + 8.0 + row as f32 * (s - 16.0) / 3.5;
                for k in 0..6 {
                    let x = -h + 7.0 + k as f32 * (s - 14.0) / 5.2;
                    p.circ(x, y + 4.0, 4.5, darken(col, 0.35));
                    p.circ(x - 1.0, y + 3.0, 2.5, col);
                }
            }
            p.rect(-h, -h, s, s, Color::new(0.75, 1.0, 0.85, 0.16));
            let fr = Color::new(0.85, 1.0, 0.9, 0.5);
            for i in 0..5 {
                let x = -h + i as f32 * s / 4.0;
                p.line(x, -h, x, h, 1.2, fr);
            }
            p.line(-h, 0.0, h, 0.0, 1.5, fr);
            for i in 0..3 {
                p.rect(-h + 6.0 + i as f32 * s / 3.0, -2.0, 10.0, 4.0, Color::new(1.0, 0.85, 0.4, 0.9));
            }
        }
        1 => {
            // farm beds in dark soil, a shed in the corner
            p.rect(-h, -h, s, s, c(0x2e2419));
            for r in 0..4 {
                let y = -h + 6.0 + r as f32 * (s - 12.0) / 4.0;
                p.rect(-h + 6.0, y, s - 26.0, (s - 12.0) / 4.0 - 4.0, c(0x4a3422));
                for k in 0..5 {
                    let x = -h + 10.0 + k as f32 * (s - 34.0) / 4.0;
                    let glow = 0.6 + 0.4 * ((t * 2.0 + k as f32 + r as f32).sin() * 0.5 + 0.5);
                    p.circ(x, y + 5.0, 3.5, rgba(col, glow));
                    p.circ(x, y + 5.0, 1.5, lighten(col, 0.5));
                }
            }
            p.roof(h - 18.0, -h + 2.0, 16.0, s - 4.0, c(0x5a4632));
            for i in 0..6 {
                p.rect(-h + i as f32 * s / 5.0 - 1.5, h - 3.0, 3.0, 3.0, c(0x8a6a4a));
            }
        }
        2 => {
            // pill press factory: sawtooth roof, conveyor with moving pills, press head
            p.roof(-h, -h, s, s * 0.55, c(0x4c535c));
            for k in 0..4 {
                let x = -h + k as f32 * s / 4.0;
                p.tri((x, -h + s * 0.55), (x + s / 4.0, -h + s * 0.55), (x + s / 4.0, -h + 4.0), c(0x5d6670));
                p.rect(x + s / 4.0 - 3.0, -h + 6.0, 3.0, s * 0.45, Color::new(0.7, 0.9, 1.0, 0.35));
            }
            p.rect(-h, -h + s * 0.55, s, s * 0.45, c(0x30353b));
            let by = -h + s * 0.72;
            p.rect(-h + 4.0, by, s - 8.0, 8.0, c(0x1c1f22));
            for k in 0..8 {
                let x = -h + 6.0 + ((k as f32 * 9.0 + t * 22.0) % (s - 14.0));
                p.circ(x, by + 4.0, 2.4, col);
            }
            p.rect(-8.0, by - 8.0, 16.0, 10.0, c(0x7b848f));
            p.rect(-5.0, by - 5.0 + (t * 6.0).sin().abs() * 3.0, 10.0, 4.0, c(0xb9c2cc));
            p.fan(h - 12.0, -h + 12.0, 7.0, t);
        }
        3 => {
            // vats or a still: big round tanks of liquid, copper pipes
            p.rect(-h, -h, s, s, c(0x3a3630));
            p.rect(-h + 3.0, -h + 3.0, s - 6.0, s - 6.0, c(0x2c2925));
            let pos = [(-h * 0.45, -h * 0.4), (h * 0.45, -h * 0.4), (0.0, h * 0.4)];
            p.line(pos[0].0, pos[0].1, pos[1].0, pos[1].1, 3.0, c(0xc77b3a));
            p.line(pos[1].0, pos[1].1, pos[2].0, pos[2].1, 3.0, c(0xc77b3a));
            for (i, (x, y)) in pos.iter().enumerate() {
                p.circ(*x, *y, h * 0.36, c(0x9aa1a8));
                p.circ(*x, *y, h * 0.3, dk);
                let wob = (t * 2.0 + i as f32).sin() * 1.5;
                p.circ(*x + wob * 0.5, *y, h * 0.26, col);
                p.circ(*x - h * 0.08, *y - h * 0.08, h * 0.08, lighten(col, 0.6));
            }
        }
        4 => {
            // chem lab: hazard-striped roof edge, fume vents, glowing window strip
            p.roof(-h, -h, s, s, c(0x3b3550));
            for k in 0..((s / 10.0) as i32) {
                let x = -h + k as f32 * 10.0;
                p.rect(x, -h, 5.0, 4.0, c(0xe0b020));
                p.rect(x, h - 4.0, 5.0, 4.0, c(0xe0b020));
            }
            p.rect(-h + 6.0, h * 0.15, s - 12.0, 7.0, rgba(col, 0.55 + 0.35 * (t * 3.0).sin().abs()));
            for (x, y) in [(-h * 0.45, -h * 0.4), (h * 0.45, -h * 0.4)] {
                p.circ(x, y, h * 0.28, c(0x1c1828));
                p.circ(x, y, h * 0.22, col);
                p.circ(x - 2.0, y - 2.0, h * 0.07, WHITE);
            }
            p.fan(0.0, h * 0.62, 6.0, t);
            if blink(t, 1.2, 0.0) {
                p.circ(h - 6.0, -h + 8.0, 2.5, c(0xff4040));
            }
        }
        5 => {
            // refinery: silos, conveyor, a parked truck
            p.rect(-h, -h, s, s, c(0x34383d));
            for (i, x) in [-h * 0.5, 0.0, h * 0.5].iter().enumerate() {
                let y = -h * 0.35;
                p.circ(*x + 2.0, y + 3.0, h * 0.25, rgba(BLACK, 0.4));
                p.circ(*x, y, h * 0.25, c(0xd7dbe0));
                p.circ(*x, y, h * 0.17, if i == 1 { col } else { c(0xaeb4bb) });
                p.circ(*x, y, h * 0.05, c(0x60666d));
            }
            p.rect(-h + 4.0, h * 0.1, s - 8.0, 6.0, c(0x1c1f22));
            for k in 0..6 {
                let x = -h + 6.0 + ((k as f32 * 12.0 + t * 18.0) % (s - 14.0));
                p.rect(x, h * 0.1 + 1.0, 5.0, 4.0, col);
            }
            p.rect(-h + 6.0, h * 0.45, s * 0.45, h * 0.42, c(0xe8e8e0));
            p.rect(-h + 6.0 + s * 0.45, h * 0.5, s * 0.15, h * 0.34, c(0x2a3c5a));
            p.rect(-h + 6.0 + s * 0.48, h * 0.53, s * 0.1, h * 0.1, Color::new(0.6, 0.8, 1.0, 0.6));
        }
        7 => {
            // weapon workshop: workbench rows, a moving crate belt, a welding spark
            p.roof(-h, -h, s, s, c(0x3b3f36));
            p.rect(-h + 6.0, -h + 6.0, s - 12.0, s - 12.0, c(0x2c2f28));
            let belt_y = -h + s * 0.35;
            p.rect(-h + 6.0, belt_y - 6.0, s - 12.0, 12.0, c(0x1b1d1a));
            let off = (t * 18.0) % 16.0;
            let mut x = -h + 6.0 + off;
            while x < h - 18.0 {
                p.rect(x, belt_y - 5.0, 12.0, 10.0, c(0x6b5a3a));
                p.line(x, belt_y, x + 12.0, belt_y, 1.0, c(0x3a2e20));
                x += 16.0;
            }
            for k in 0..2 {
                let y = -h + s * 0.6 + k as f32 * 14.0;
                p.rect(-h + 8.0, y, s * 0.55, 8.0, c(0x5a5f66));
                p.rect(-h + 12.0, y + 2.0, 10.0, 3.0, c(0x1b1b1f));
                p.rect(-h + 28.0, y + 2.0, 14.0, 3.0, c(0x1b1b1f));
            }
            // stacked finished crates
            for (i, (cx, cy)) in [(h - 24.0, h - 22.0), (h - 12.0, h - 22.0), (h - 18.0, h - 32.0)].iter().enumerate() {
                p.rect(*cx - 5.0, *cy - 5.0, 11.0, 10.0, if i == 2 { col } else { c(0x7a6a44) });
                p.rect_l(*cx - 5.0, *cy - 5.0, 11.0, 10.0, 0.8, c(0x3a2e20));
            }
            if blink(t, 2.3, 0.4) {
                let sx = -h + 18.0 + (t * 3.0).sin() * 6.0;
                for k in 0..5 {
                    let a = k as f32 * 1.2 + t * 9.0;
                    p.line(sx, belt_y + 14.0, sx + a.cos() * 6.0, belt_y + 14.0 + a.sin() * 6.0, 1.0, c(0xffe08a));
                }
            }
        }
        8 => {
            // high-tech plant: a glowing reactor ring and coolant lines
            p.roof(-h, -h, s, s, c(0x2a3038));
            p.rect(-h + 5.0, -h + 5.0, s - 10.0, s - 10.0, c(0x1e232a));
            for k in 0..4 {
                let a = k as f32 * 1.5708;
                p.line(0.0, 0.0, a.cos() * (h - 6.0), a.sin() * (h - 6.0), 3.0, c(0x3a4450));
                p.line(0.0, 0.0, a.cos() * (h - 6.0), a.sin() * (h - 6.0), 1.0, rgba(col, 0.6));
            }
            let pulse = 0.55 + 0.45 * (t * 3.0).sin();
            p.circ(0.0, 0.0, s * 0.3, c(0x111418));
            p.circ_l(0.0, 0.0, s * 0.3, 3.0, rgba(col, 0.5 + 0.5 * pulse));
            p.circ(0.0, 0.0, s * 0.18, rgba(col, 0.35 + 0.35 * pulse));
            p.circ(0.0, 0.0, s * 0.08, lighten(col, 0.6));
            let q = p.rot(t * 1.4);
            for k in 0..3 {
                let a = k as f32 * 2.094;
                q.circ(a.cos() * s * 0.24, a.sin() * s * 0.24, 3.0, WHITE);
            }
            for (x, y) in [(-h + 10.0, -h + 10.0), (h - 10.0, -h + 10.0), (-h + 10.0, h - 16.0), (h - 10.0, h - 16.0)] {
                p.circ(x, y, 6.0, c(0x4a5560));
                p.circ(x, y, 3.0, rgba(col, pulse));
            }
        }
        _ => {
            // canisters on racks plus a forklift
            p.rect(-h, -h, s, s, c(0x3a3f44));
            for r in 0..3 {
                let y = -h + 9.0 + r as f32 * (s - 18.0) / 2.5;
                p.rect(-h + 4.0, y - 5.0, s - 8.0, 10.0, c(0x2a2e33));
                for k in 0..((s / 10.0) as i32 - 1) {
                    let x = -h + 9.0 + k as f32 * 10.0;
                    p.circ(x, y, 4.0, if (k + r) % 3 == 0 { col } else { c(0xb9c2cc) });
                    p.circ(x - 1.0, y - 1.0, 1.4, WHITE);
                }
            }
            p.rect(h * 0.2, h * 0.5, 14.0, 10.0, c(0xffb020));
            p.rect(h * 0.2 + 14.0, h * 0.5 + 2.0, 6.0, 2.0, c(0x222222));
            p.rect(h * 0.2 + 14.0, h * 0.5 + 6.0, 6.0, 2.0, c(0x222222));
        }
    }
    // drug-colored sign on the front
    p.rect(-h * 0.5, h - 6.0, s * 0.5, 5.0, col);
    p.rect(-h * 0.5, h - 6.0, s * 0.5, 1.5, lighten(col, 0.6));
}

pub fn draw_building(p: &Pen, bt: BT, f: usize, lvl: u8, done: bool, prog: f32, ang: f32, t: f32, flash: f32) {
    let d = bt.d();
    let s = d.s;
    let h = s / 2.0;
    let fc = FAC[f].c;
    // soft two-step drop shadow
    p.rect(-h + 4.0, -h + 6.0, s + 2.0, s + 2.0, rgba(BLACK, 0.22));
    p.rect(-h + 8.0, -h + 11.0, s, s, rgba(BLACK, 0.35));
    match bt {
        BT::Combo(i) => {
            let cb = &COMBOS[i as usize];
            // armoured plinth, both parent defenses fused on it, energy ring
            p.rect(-h - 4.0, -h - 4.0, s + 8.0, s + 8.0, c(0x23272c));
            p.rect_l(-h - 4.0, -h - 4.0, s + 8.0, s + 8.0, 2.0, darken(cb.col, 0.3));
            for (x, y) in [(-h, -h), (h, -h), (-h, h), (h, h)] {
                p.circ(x, y, 4.0, c(0x6b727c));
            }
            let pulse = 0.5 + 0.5 * (t * 3.0).sin();
            p.circ(0.0, 0.0, h + 2.0, rgba(cb.col, 0.12 + 0.12 * pulse));
            let q = |dx: f32, dy: f32| Pen { ox: p.p(dx, dy).x, oy: p.p(dx, dy).y, s: p.s * 0.62, ..*p };
            draw_building(&q(-h * 0.42, h * 0.2), cb.a, f, 1, true, 1.0, ang, t, flash);
            draw_building(&q(h * 0.42, -h * 0.2), cb.b, f, 1, true, 1.0, ang, t + 0.7, flash);
            p.line(-h * 0.42, h * 0.2, h * 0.42, -h * 0.2, 3.0, rgba(cb.col, 0.6 + 0.4 * pulse));
            p.circ_l(0.0, 0.0, h + 4.0 + pulse * 3.0, 2.0, rgba(cb.col, 0.5 + 0.4 * pulse));
            if flash > 0.0 {
                p.circ(0.0, 0.0, h * 0.5, rgba(cb.col, (flash * 5.0).min(0.7)));
            }
            p.circ(0.0, 0.0, 4.0, fc);
        }
        BT::Academy => {
            // training yard with dummies, a classroom block and a flag
            p.rect(-h, -h, s, s, c(0x2c3a2c));
            p.roof(-h, -h, s * 0.55, s, c(0x4a4f58));
            for i in 0..3 {
                p.rect(-h + 6.0, -h + 8.0 + i as f32 * 22.0, s * 0.55 - 12.0, 4.0, c(0x2a2e33));
            }
            for i in 0..3 {
                let (x, y) = (h - 14.0, -h + 14.0 + i as f32 * 22.0);
                p.circ(x, y, 6.0, c(0xc8a060));
                p.circ(x, y, 3.0, c(0xff4040));
                p.circ(x, y, 1.2, WHITE);
            }
            p.line(-h + 6.0, h - 6.0, -h + 6.0, h - 30.0, 2.0, c(0x9aa1a8));
            let wave = (t * 3.0).sin() * 2.0;
            p.tri((-h + 7.0, h - 30.0), (-h + 22.0, h - 26.0 + wave), (-h + 7.0, h - 22.0), fc);
            p.rect(-h, -h, s, 3.0, fc);
        }
        BT::Market => {
            // striped market stalls, crates of product and customers
            p.rect(-h, -h, s, s, c(0x3a3530));
            for i in 0..3 {
                let x = -h + 4.0 + i as f32 * (s - 8.0) / 3.0;
                let w = (s - 8.0) / 3.0 - 3.0;
                for k in 0..4 {
                    p.rect(x, -h + 4.0 + k as f32 * 6.0, w, 6.0, if k % 2 == 0 { fc } else { c(0xf0f0f0) });
                }
                p.rect(x + 2.0, -h + 30.0, w - 4.0, 10.0, c(0x6b4a2a));
                p.rect(x + 4.0, -h + 31.0, 5.0, 5.0, c(0x8dff5a));
            }
            for k in 0..4 {
                let a = t * 0.7 + k as f32 * 1.6;
                p.circ(a.cos() * h * 0.5, h * 0.45 + a.sin() * 6.0, 4.0, [c(0xe8bd94), c(0x8d5a3b), c(0xc99a74), c(0xf1d0b0)][k]);
            }
            p.rect_l(-h, -h, s, s, 2.0, fc);
        }
        BT::Lux(i) => draw_lux(p, i, fc, t),
        BT::Lab(_) => draw_lab(p, d.style, d.smoke.unwrap_or(WHITE), s, t),
        BT::Front(k) => draw_front(p, k, Some(fc), t),
        BT::Airstrip => draw_airstrip(p, fc, t),
        BT::Port => draw_port(p, fc, t),
        BT::Hq => {
            // yard with fence, inner compound, rooftop plant, helipad and faction neon
            p.rect(-h - 14.0, -h - 14.0, s + 28.0, s + 28.0, c(0x2b2f33));
            for k in 0..((s + 28.0) as i32 / 8) {
                let o = -h - 14.0 + k as f32 * 8.0;
                p.rect(o, -h - 15.0, 2.0, 3.0, c(0x9aa1a8));
                p.rect(o, h + 12.0, 2.0, 3.0, c(0x9aa1a8));
                p.rect(-h - 15.0, o, 3.0, 2.0, c(0x9aa1a8));
                p.rect(h + 12.0, o, 3.0, 2.0, c(0x9aa1a8));
            }
            p.rect_l(-h - 14.0, -h - 14.0, s + 28.0, s + 28.0, 1.0, c(0x6b727c));
            p.rect(-h - 12.0, h + 2.0, 20.0, 10.0, c(0x1b1e22));
            p.rect(-h - 10.0, h + 4.0, 16.0, 6.0, darken(fc, 0.3));
            p.roof(-h, -h, s, s, c(0x3a4049));
            p.rect(-h + 8.0, -h + 8.0, s - 16.0, s - 16.0, c(0x2f343b));
            p.rect(-h, -h, s, 8.0, fc);
            p.rect(-h, h - 8.0, s, 8.0, rgba(fc, 0.85));
            for (x, y) in [(-40.0, -34.0), (-18.0, -34.0), (-40.0, 26.0)] {
                p.rect(x, y, 16.0, 11.0, c(0x5d6670));
                p.fan(x + 8.0, y + 5.5, 4.0, t);
            }
            p.circ(14.0, 12.0, 26.0, c(0x23272b));
            p.circ_l(14.0, 12.0, 26.0, 2.0, c(0xe0b020));
            p.circ_l(14.0, 12.0, 20.0, 3.0, fc);
            p.rect(9.0, -2.0, 10.0, 9.0, fc);
            p.tri((9.0, 7.0), (19.0, 7.0), (28.0, 24.0), fc);
            p.tri((9.0, 7.0), (28.0, 24.0), (0.0, 24.0), fc);
            p.line(-h + 10.0, -h + 10.0, -h + 10.0, -h - 6.0, 2.0, c(0xcccccc));
            let wave = (t * 3.0).sin() * 2.0;
            p.tri((-h + 10.0, -h - 6.0), (-h + 28.0, -h - 2.0 + wave), (-h + 10.0, -h + 2.0), fc);
            if blink(t, 0.8, 0.3) {
                p.circ(h - 6.0, -h + 6.0, 2.5, c(0xff4040));
            }
        }
        BT::Safe => {
            p.rect(-h - 4.0, -h - 4.0, s + 8.0, s + 8.0, c(0x2c3a26));
            p.tri((-h, -h), (h, -h), (0.0, 0.0), c(0x6b4a3a));
            p.tri((-h, h), (h, h), (0.0, 0.0), c(0x5a3d30));
            p.tri((-h, -h), (0.0, 0.0), (-h, h), c(0x7a5544));
            p.tri((h, -h), (0.0, 0.0), (h, h), c(0x4d3428));
            p.line(-h, -h, h, h, 1.0, c(0x3a2820));
            p.line(h, -h, -h, h, 1.0, c(0x3a2820));
            p.rect(h * 0.3, -h * 0.7, 7.0, 7.0, c(0x555555));
            p.rect(-6.0, h - 2.0, 12.0, 5.0, c(0x8a6a4a));
            p.rect(-h + 4.0, h - 2.0, 6.0, 3.0, Color::new(1.0, 0.85, 0.5, 0.9));
        }
        BT::Crew => {
            p.roof(-h, -h, s, s, c(0x50463a));
            p.rect(-h + 6.0, -h + 6.0, s - 12.0, s - 26.0, c(0x625645));
            for i in 0..3 {
                p.rect(-h + 10.0 + i as f32 * 20.0, -h + 12.0, 12.0, 8.0, c(0x4a4035));
            }
            p.rect(-26.0, h - 18.0, 52.0, 18.0, c(0x2a2622));
            for i in 0..5 {
                let y = h - 16.0 + i as f32 * 3.6;
                p.line(-26.0, y, 26.0, y, 1.0, c(0x4a443c));
            }
            p.rect(-14.0, -h + 24.0, 28.0, 8.0, fc);
            p.circ(h - 14.0, h - 26.0, 5.0, c(0x8a2a2a));
            p.line(h - 14.0, h - 31.0, h - 14.0, h - 36.0, 1.5, c(0xaaaaaa));
        }
        BT::Armory => {
            p.roof(-h, -h, s, s, c(0x4a4f45));
            p.rect(-h + 5.0, -h + 5.0, s - 10.0, s - 10.0, c(0x3c4038));
            for i in 0..3 {
                for j in 0..2 {
                    let (x, y) = (-h + 10.0 + i as f32 * 18.0, -h + 12.0 + j as f32 * 18.0);
                    p.rect(x, y, 14.0, 12.0, c(0x5d6b3a));
                    p.line(x, y + 6.0, x + 14.0, y + 6.0, 1.0, c(0x3c4628));
                }
            }
            for k in 0..6 {
                let x = -h + 10.0 + k as f32 * 9.0;
                p.line(x, h - 20.0, x + 2.0, h - 8.0, 2.0, c(0x1b1e22));
            }
            if blink(t, 0.7, 0.0) {
                p.circ(h - 8.0, -h + 8.0, 3.0, c(0xff3030));
            }
            p.rect(-h, h - 5.0, s, 5.0, fc);
        }
        BT::Clinic => {
            p.roof(-h, -h, s, s, c(0xd9dde2));
            p.rect(-h + 4.0, -h + 4.0, s - 8.0, s - 8.0, c(0xc4c9cf));
            let tc = c(0x19c2b0);
            p.rect(-5.0, -16.0, 10.0, 32.0, tc);
            p.rect(-16.0, -5.0, 32.0, 10.0, tc);
            p.rect(-h, h - 6.0, s, 6.0, fc);
            p.fan(h - 10.0, -h + 10.0, 5.0, t);
            if blink(t, 1.0, 0.5) {
                p.circ(-h + 7.0, -h + 7.0, 2.5, c(0x40c0ff));
            }
        }
        BT::Pawn => {
            p.roof(-h, -h, s, s, c(0x5a4a3a));
            p.rect(-h + 4.0, -h + 4.0, s - 8.0, s * 0.5, c(0x4a3c30));
            p.rect(-h, h - 14.0, s, 14.0, c(0x2a2320));
            let neon = Color::new(1.0, 0.8, 0.2, 0.7 + 0.3 * (t * 4.0).sin().abs());
            for (x, y) in [(-8.0, -4.0), (8.0, -4.0), (0.0, 9.0)] {
                p.circ(x, y, 6.0, neon);
                p.circ(x - 1.5, y - 1.5, 2.0, WHITE);
            }
            p.line(-8.0, -12.0, 8.0, -12.0, 2.0, c(0xcfa040));
            p.rect(-h + 4.0, h - 11.0, s - 8.0, 8.0, Color::new(1.0, 0.9, 0.6, 0.35));
            p.rect(-h, h - 3.0, s, 3.0, fc);
        }
        BT::Stash => {
            p.roof(-h, -h, s, s, c(0x45403a));
            p.rect(-h + 5.0, -h + 5.0, s - 10.0, s - 10.0, c(0x37332e));
            p.rect(-10.0, -10.0, 20.0, 20.0, c(0x6b727c));
            p.circ(0.0, 0.0, 5.0, c(0x2a2e33));
            p.line(0.0, 0.0, 4.0, -2.0, 1.5, c(0xcccccc));
            for k in 0..4 {
                p.rect(-h + 8.0 + k as f32 * 6.0, h - 14.0, 5.0, 8.0, c(0x3d8a3d));
            }
            p.rect(-h, -h, s, 3.0, fc);
        }
        BT::Outpost => {
            for i in 0..5 {
                p.rect(-h + i as f32 * s / 5.0, -h, s / 5.0, s, if i % 2 == 1 { fc } else { c(0xe8e8e0) });
            }
            p.rect(-h, 0.0, s, h, rgba(BLACK, 0.25));
            p.rect(-12.0, -6.0, 24.0, 12.0, c(0x3a2a1a));
            p.rect(-10.0, -4.0, 6.0, 4.0, c(0x3d8a3d));
            p.rect(h - 10.0, h - 10.0, 9.0, 9.0, c(0x8a6a3a));
        }
        BT::Tower => {
            for (x, y) in [(-h + 3.0, -h + 3.0), (h - 6.0, -h + 3.0), (-h + 3.0, h - 6.0), (h - 6.0, h - 6.0)] {
                p.rect(x, y, 4.0, 4.0, c(0x777f88));
            }
            p.circ(0.0, 0.0, h - 2.0, c(0x555c66));
            p.circ(0.0, 0.0, h - 8.0, c(0x3a4048));
            p.circ_l(0.0, 0.0, h - 2.0, 1.5, c(0x8a929c));
            let r = p.rot(ang);
            let kick = flash * 30.0;
            r.rect(-kick, -2.5, h + 8.0, 5.0, c(0x1b1e22));
            if flash > 0.0 {
                r.circ(h + 10.0, 0.0, 5.0, c(0xfff0a0));
                r.circ(h + 16.0, 0.0, 3.0, rgba(WHITE, 0.7));
            }
            // searchlight cone
            let sl = p.rot(ang * 0.7 + t * 0.4);
            sl.tri((0.0, 0.0), (h * 3.2, -h * 0.9), (h * 3.2, h * 0.9), rgba(c(0xfff3c0), 0.07));
            r.circ(-2.0, 0.0, 7.0, darken(fc, 0.4));
            r.circ(-1.0, 0.0, 4.5, c(0xc99a74));
        }
        BT::Bunker => {
            p.circ(0.0, 0.0, h + 2.0, c(0x3a3a33));
            for k in 0..14 {
                let a = k as f32 * 0.449;
                let (x, y) = (a.cos() * (h - 4.0), a.sin() * (h - 4.0));
                p.ell(x, y, 7.0, 5.0, if k % 2 == 0 { c(0x9c8a62) } else { c(0x8a7a55) });
            }
            p.circ(0.0, 0.0, h - 11.0, c(0x2a2a26));
            let r = p.rot(ang);
            let kick = flash * 25.0;
            r.rect(-kick, -3.0, h + 4.0, 6.0, c(0x15171a));
            if flash > 0.0 {
                r.tri((h + 4.0, 0.0), (h + 18.0, -8.0), (h + 18.0, 8.0), c(0xffd070));
                r.circ(h + 22.0, 0.0, 5.0, rgba(c(0xdddddd), 0.5));
            }
            p.circ(0.0, 0.0, 6.0, darken(fc, 0.3));
            p.circ_l(0.0, 0.0, h + 2.0, 1.5, fc);
        }
        BT::Nest => {
            for (x, y) in [(-h, -h), (h - 4.0, -h), (-h, h - 4.0), (h - 4.0, h - 4.0)] {
                p.rect(x, y, 4.0, 4.0, c(0x6b5a40));
                p.line(x + 2.0, y + 2.0, 0.0, 0.0, 2.0, c(0x6b5a40));
            }
            p.rect(-h * 0.7, -h * 0.7, s * 0.7, s * 0.7, c(0x5a4a33));
            p.rect_l(-h * 0.7, -h * 0.7, s * 0.7, s * 0.7, 1.5, c(0x3a2e20));
            let r = p.rot(ang);
            let kick = flash * 40.0;
            r.rect(-kick, -1.5, h + 22.0, 3.0, c(0x15171a));
            r.rect(6.0 - kick, -3.0, 8.0, 6.0, c(0x2a2e33));
            // scope glint
            if blink(t, 0.7, 0.3) {
                r.circ(10.0 - kick, 0.0, 1.5, c(0xa0e0ff));
            }
            if flash > 0.0 {
                r.circ(h + 24.0, 0.0, 4.0, c(0xfff0a0));
            }
            r.circ(-3.0, 0.0, 6.0, c(0x4a5a3a));
            p.rect(-h, -h - 4.0, s, 3.0, fc);
        }
        BT::Launcher => {
            p.roof(-h, -h, s, s, c(0x3c4148));
            for k in 0..3 {
                let (lc, _) = (LABS[(k * 7 + 3) % LABS.len()].smoke.unwrap_or(WHITE), 0);
                p.rect(-h + 4.0 + k as f32 * 14.0, h - 14.0, 12.0, 10.0, c(0x6b5a40));
                p.circ(-h + 10.0 + k as f32 * 14.0, h - 9.0, 3.0, lc);
            }
            p.circ(0.0, -4.0, h * 0.5, c(0x5d6670));
            let r = p.at(0.0, -4.0).rot(ang);
            r.rect(-4.0, -6.0, h + 6.0, 12.0, c(0x2a2e33));
            r.rect(h - 2.0, -7.0, 6.0, 14.0, c(0x1b1e22));
            if flash > 0.0 {
                r.circ(h + 6.0, 0.0, 7.0, Color::new(1.0, 0.9, 0.6, 0.8));
            }
            p.circ(0.0, -4.0, 5.0, fc);
        }
        BT::Gym => {
            p.roof(-h, -h, s, s, c(0x4a3e3a));
            // boxing ring through a skylight
            p.rect(-h + 10.0, -h + 10.0, s - 20.0, s - 26.0, c(0x2a5a8a));
            for k in 0..3 {
                p.rect_l(-h + 12.0 + k as f32 * 3.0, -h + 12.0 + k as f32 * 3.0, s - 24.0 - k as f32 * 6.0, s - 30.0 - k as f32 * 6.0, 1.0, [c(0xd03030), c(0xf0f0f0), c(0x3050d0)][k]);
            }
            let bob = (t * 6.0).sin() * 3.0;
            p.circ(-6.0 + bob, -6.0, 4.0, c(0xd03030));
            p.circ(6.0 - bob, -2.0, 4.0, c(0x3050d0));
            p.rect(-h + 6.0, h - 12.0, 22.0, 6.0, c(0x1b1b1f));
            p.circ(h - 12.0, h - 10.0, 5.0, c(0x8a6a4a));
            p.rect(-h, -h, s, 3.0, fc);
        }
        BT::ChopShop => {
            p.rect(-h, -h, s, s, c(0x2c2f33));
            p.roof(-h, -h, s * 0.55, s, c(0x5a4a3a));
            for k in 0..3 {
                p.rect(-h + 4.0, -h + 6.0 + k as f32 * 22.0, s * 0.55 - 8.0, 16.0, c(0x1d2024));
            }
            draw_car(&p.at(h * 0.45, -h * 0.4).rot(1.57), c(0xcc3333));
            draw_car(&p.at(h * 0.45, h * 0.45).rot(1.4), c(0x3366cc));
            for k in 0..5 {
                p.circ(-h + 8.0 + k as f32 * 6.0, h - 6.0, 3.0, c(0x111111));
            }
            if blink(t, 2.0, 0.0) {
                p.circ(h * 0.45, -h * 0.4, 6.0, Color::new(1.0, 0.8, 0.3, 0.5));
            }
            p.rect(-h, -h, s, 3.0, fc);
        }
        BT::Depot => {
            p.roof(-h, -h, s, s, c(0x50565e));
            for i in 0..3 {
                for j in 0..3 {
                    p.rect(-h + 6.0 + i as f32 * 17.0, -h + 6.0 + j as f32 * 17.0, 14.0, 14.0, c(0x8a6a40));
                    p.line(-h + 6.0 + i as f32 * 17.0, -h + 13.0 + j as f32 * 17.0, -h + 20.0 + i as f32 * 17.0, -h + 13.0 + j as f32 * 17.0, 1.0, c(0x5a4528));
                }
            }
            p.rect(-h, -h, s, 3.0, fc);
        }
        BT::Camera => {
            p.circ(0.0, 0.0, h, c(0x2a2e33));
            p.circ(0.0, 0.0, 5.0, c(0x9aa1a8));
            let r = p.rot(t * 0.6);
            r.rect(0.0, -4.0, 16.0, 8.0, c(0xe0e0e0));
            r.circ(16.0, 0.0, 3.0, c(0x15171a));
            r.tri((16.0, 0.0), (120.0, -40.0), (120.0, 40.0), Color::new(0.6, 0.8, 1.0, 0.05));
            if blink(t, 1.0, 0.0) {
                p.circ(-4.0, -4.0, 2.0, c(0xff3030));
            }
        }
        BT::Mortar => {
            p.circ(0.0, 0.0, h, c(0x6b6150));
            for k in 0..12 {
                let a = k as f32 * 0.5236;
                p.circ(a.cos() * (h - 4.0), a.sin() * (h - 4.0), 5.0, c(0x8a7a5a));
            }
            p.circ(0.0, 0.0, h - 10.0, c(0x3a352c));
            let r = p.rot(ang);
            r.rect(-4.0, -5.0, 22.0, 10.0, c(0x2a3020));
            r.circ(0.0, 0.0, 7.0, c(0x404a30));
            if flash > 0.0 {
                r.circ(20.0, 0.0, 9.0, Color::new(1.0, 0.85, 0.5, 0.85));
            }
            p.rect(-h + 4.0, h - 8.0, 14.0, 6.0, c(0x5a6a3a));
            p.circ(0.0, 0.0, 3.0, fc);
        }
        BT::Spikes => {
            p.rect(-h, -6.0, s, 12.0, c(0x2a2a2a));
            for k in 0..8 {
                let x = -h + 3.0 + k as f32 * (s - 6.0) / 7.0;
                p.tri((x - 3.0, 4.0), (x + 3.0, 4.0), (x, -6.0), c(0xc0c4c8));
            }
            p.rect(-h, -7.0, 4.0, 14.0, fc);
            p.rect(h - 4.0, -7.0, 4.0, 14.0, fc);
        }
        BT::Phone => {
            p.roof(-h, -h, s, s - 8.0, c(0x3a4a5a));
            for i in 0..3 {
                p.rect(-h + 6.0 + i as f32 * 14.0, -h + 8.0, 10.0, 16.0, c(0x15171a));
                p.rect(-h + 7.0 + i as f32 * 14.0, -h + 9.0, 8.0, 10.0, rgba(c(0x4dc3ff), 0.5 + 0.5 * (t * 2.0 + i as f32).sin().abs()));
            }
            p.line(h - 8.0, -h - 10.0, h - 8.0, -h + 6.0, 2.0, c(0x9aa1a8));
            if blink(t, 1.5, 0.3) {
                p.circ(h - 8.0, -h - 10.0, 3.0, c(0xff3030));
            }
            for i in 0..6 {
                p.rect(-h + i as f32 * s / 6.0, h - 12.0, s / 6.0, 6.0, if i % 2 == 0 { c(0xffd84a) } else { c(0x15171a) });
            }
            p.rect(-h, -h, s, 3.0, fc);
        }
        BT::Rnd => {
            p.roof(-h, -h, s, s, c(0xd8dde2));
            p.rect(-h + 6.0, -h + 6.0, s - 12.0, s - 12.0, c(0xeef2f5));
            // clean-room grid, a server rack, a whiteboard
            for i in 0..5 {
                p.line(-h + 6.0 + i as f32 * (s - 12.0) / 4.0, -h + 6.0, -h + 6.0 + i as f32 * (s - 12.0) / 4.0, h - 6.0, 0.6, rgba(BLACK, 0.12));
            }
            p.rect(-h + 10.0, -h + 10.0, 14.0, 30.0, c(0x1d2024));
            for k in 0..6 {
                p.rect(-h + 12.0, -h + 13.0 + k as f32 * 4.5, 3.0, 2.0, if blink(t, 3.0, k as f32 * 0.3) { c(0x4dff88) } else { c(0x225533) });
            }
            p.rect(h - 30.0, -h + 10.0, 22.0, 14.0, WHITE);
            p.line(h - 27.0, -h + 15.0, h - 14.0, -h + 15.0, 1.0, c(0x3050d0));
            p.line(h - 27.0, -h + 19.0, h - 18.0, -h + 19.0, 1.0, c(0xd03030));
            for k in 0..3 {
                p.circ(-10.0 + k as f32 * 12.0, h - 18.0, 4.0, [c(0x4dc3ff), c(0xff5ad1), c(0x8dff5a)][k]);
            }
            p.rect(-h, -h, s, 3.0, fc);
        }
        BT::Mixer => {
            p.roof(-h, -h, s, s, c(0x3a4049));
            // two hoppers feeding a big drum
            p.circ(-h + 16.0, -h + 16.0, 10.0, c(0x8a929c));
            p.circ(h - 16.0, -h + 16.0, 10.0, c(0x8a929c));
            p.circ(-h + 16.0, -h + 16.0, 6.0, c(0x39ff6a));
            p.circ(h - 16.0, -h + 16.0, 6.0, c(0xff5ad1));
            let r = p.at(0.0, 8.0).rot(t * 2.0);
            r.circ(0.0, 0.0, 16.0, c(0x5d6670));
            for k in 0..4 {
                let a = k as f32 * 1.57;
                r.line(0.0, 0.0, a.cos() * 14.0, a.sin() * 14.0, 2.0, c(0x2a2e33));
            }
            p.circ(0.0, 8.0, 6.0, c(0xb05aff));
            p.rect(-h, -h, s, 3.0, fc);
        }
        BT::Sentry => {
            p.circ(0.0, 0.0, h, c(0x4a5058));
            p.circ_l(0.0, 0.0, h, 1.5, c(0x7d858e));
            for k in 0..3 {
                let a = k as f32 * 2.094 + 0.5;
                p.line(a.cos() * (h - 2.0), a.sin() * (h - 2.0), a.cos() * (h + 5.0), a.sin() * (h + 5.0), 3.0, c(0x2a2e33));
            }
            let r = p.rot(ang);
            let kick = flash * 30.0;
            r.rect(-8.0, -8.0, 16.0, 16.0, c(0x2f343b));
            r.rect(-6.0, -6.0, 12.0, 12.0, darken(fc, 0.35));
            for y in [-4.0, 4.0] {
                r.rect(4.0 - kick, y - 1.5, h + 4.0, 3.0, c(0x15171a));
            }
            r.rect(-10.0, -10.0, 6.0, 20.0, c(0x6b5a3a)); // ammo box
            if flash > 0.0 {
                let fy = if (t * 40.0) as i32 % 2 == 0 { -4.0 } else { 4.0 };
                r.circ(h + 10.0, fy, 4.0, c(0xfff0a0));
                r.circ(h + 14.0, fy, 2.0, WHITE);
            }
            p.circ(0.0, 0.0, 2.5, if blink(t, 1.5, 0.2) { c(0xff4040) } else { c(0x401010) });
        }
        BT::Flamer => {
            p.roof(-h, -h, s, s, c(0x4a3a30));
            p.rect(-h + 4.0, -h + 4.0, 14.0, s - 8.0, c(0x8a2a20));
            for k in 0..2 {
                let y = -h + 10.0 + k as f32 * (s - 20.0);
                p.circ(-h + 11.0, y, 6.0, c(0xc03a28));
                p.circ(-h + 11.0, y, 2.5, c(0xffd040));
            }
            p.line(-h + 18.0, 0.0, -4.0, 0.0, 3.0, c(0x2a2e33));
            p.circ(4.0, 0.0, h * 0.5, c(0x3a3f44));
            let r = p.at(4.0, 0.0).rot(ang);
            r.rect(0.0, -4.0, h + 4.0, 8.0, c(0x1b1e22));
            r.rect(h, -5.0, 6.0, 10.0, c(0x5a5f66));
            // pilot light, and a gout of fire when it fires
            let pl = 2.0 + (t * 25.0).sin().abs() * 1.5;
            r.circ(h + 8.0, 0.0, pl, c(0x4aa0ff));
            if flash > 0.0 {
                for k in 0..6 {
                    let d = 10.0 + k as f32 * 9.0;
                    let w = 4.0 + k as f32 * 2.2 + (t * 30.0 + k as f32).sin() * 2.0;
                    r.circ(h + d, (t * 20.0 + k as f32).sin() * 3.0, w, Color::new(1.0, 0.5 + 0.08 * k as f32, 0.15, 0.85 - k as f32 * 0.1));
                }
            }
            p.circ(4.0, 0.0, 5.0, fc);
        }
        BT::Shock => {
            p.rect(-h, -h, s, s, c(0x2a2f38));
            p.rect_l(-h, -h, s, s, 1.5, c(0x5a6470));
            for (x, y) in [(-h + 6.0, -h + 6.0), (h - 6.0, -h + 6.0), (-h + 6.0, h - 6.0), (h - 6.0, h - 6.0)] {
                p.circ(x, y, 4.0, c(0x6b7480));
            }
            let pulse = 0.5 + 0.5 * (t * 4.0).sin();
            for k in 0..4 {
                let rr = h - 6.0 - k as f32 * 4.5;
                p.circ_l(0.0, 0.0, rr, 2.5, if k % 2 == 0 { c(0xb87333) } else { c(0x8a5a2a) });
            }
            p.circ(0.0, 0.0, 8.0, c(0xd0e8ff));
            p.circ(0.0, 0.0, 12.0, Color::new(0.4, 0.7, 1.0, 0.25 + 0.3 * pulse));
            // idle crackle
            if blink(t, 3.0, 0.5) || flash > 0.0 {
                let a = (t * 13.0).sin() * 3.0;
                let mut px = 0.0;
                let mut py = 0.0;
                for k in 1..5 {
                    let nx = (a + k as f32).cos() * k as f32 * 5.0 + (t * 50.0 + k as f32).sin() * 3.0;
                    let ny = (a + k as f32).sin() * k as f32 * 5.0;
                    p.line(px, py, nx, ny, 1.2, c(0xbfe6ff));
                    px = nx;
                    py = ny;
                }
            }
            if flash > 0.0 {
                p.circ(0.0, 0.0, h, Color::new(0.6, 0.85, 1.0, flash * 4.0));
            }
        }
        BT::Rocket => {
            p.roof(-h, -h, s, s, c(0x3c4148));
            p.rect(-h + 4.0, h - 12.0, s - 8.0, 8.0, c(0x2a2e33));
            p.circ(0.0, 0.0, h * 0.6, c(0x5d6670));
            let r = p.rot(ang);
            let kick = flash * 20.0;
            r.rect(-12.0 - kick, -14.0, 30.0, 28.0, c(0x4a5560));
            r.rect_l(-12.0 - kick, -14.0, 30.0, 28.0, 1.0, c(0x2a2e33));
            for (i, y) in [-8.0, 0.0, 8.0].iter().enumerate() {
                for (j, x) in [10.0, 16.0].iter().enumerate() {
                    let loaded = !(flash > 0.0 && i == 1) || j == 0;
                    r.circ(*x - kick, *y, 3.0, c(0x15171a));
                    if loaded {
                        r.circ(*x - kick, *y, 2.0, c(0xd04030));
                    }
                }
            }
            if flash > 0.0 {
                r.circ(-18.0, 0.0, 8.0, Color::new(1.0, 0.8, 0.4, 0.6));
                r.circ(-26.0, 0.0, 6.0, rgba(c(0xcccccc), 0.4));
            }
            p.circ(0.0, 0.0, 4.0, fc);
        }
        BT::Cannon => {
            // armoured bastion with a heavy rotating gun
            p.rect(-h - 4.0, -h - 4.0, s + 8.0, s + 8.0, c(0x2b2f33));
            p.tri((-h - 4.0, -h - 4.0), (h + 4.0, -h - 4.0), (0.0, 0.0), c(0x4a5058));
            p.tri((-h - 4.0, h + 4.0), (h + 4.0, h + 4.0), (0.0, 0.0), c(0x3a3f44));
            p.tri((-h - 4.0, -h - 4.0), (0.0, 0.0), (-h - 4.0, h + 4.0), c(0x555c66));
            p.tri((h + 4.0, -h - 4.0), (0.0, 0.0), (h + 4.0, h + 4.0), c(0x353a40));
            for (x, y) in [(-h, -h), (h, -h), (-h, h), (h, h)] {
                p.circ(x, y, 6.0, c(0x6b727c));
                p.circ(x, y, 2.5, c(0x2a2e33));
            }
            p.circ(0.0, 0.0, h * 0.62, c(0x2a2e33));
            p.circ_l(0.0, 0.0, h * 0.62, 2.0, fc);
            let r = p.rot(ang);
            let kick = flash * 40.0;
            r.rect(-h * 0.45, -h * 0.4, h * 0.9, h * 0.8, c(0x4a5058));
            r.rect(h * 0.2 - kick, -6.0, h + 22.0, 12.0, c(0x1b1e22));
            r.rect(h * 1.1 - kick + 10.0, -8.0, 10.0, 16.0, c(0x2a2e33));
            if flash > 0.0 {
                r.circ(h + 38.0, 0.0, 14.0, Color::new(1.0, 0.85, 0.45, 0.9));
                r.circ(h + 50.0, 0.0, 10.0, rgba(c(0xdddddd), 0.6));
            }
            r.circ(-4.0, 0.0, 6.0, darken(fc, 0.3));
        }
        BT::Server => {
            p.roof(-h, -h, s, s, c(0x2c3038));
            for k in 0..4 {
                let x = -h + 8.0 + k as f32 * (s - 16.0) / 4.0;
                p.rect(x, -h + 8.0, (s - 16.0) / 4.0 - 4.0, s - 24.0, c(0x15181d));
                for j in 0..8 {
                    let y = -h + 11.0 + j as f32 * 5.0;
                    let on = ((t * 7.0 + (k * 8 + j) as f32 * 1.7).sin()) > 0.2;
                    p.rect(x + 2.0, y, 3.0, 2.0, if on { c(0x40ff80) } else { c(0x183020) });
                    p.rect(x + 7.0, y, 3.0, 2.0, if on && j % 3 == 0 { c(0x4ab0ff) } else { c(0x132030) });
                }
            }
            p.rect(-h + 6.0, h - 12.0, s - 12.0, 6.0, c(0x9aa1a8));
            p.fan(h - 12.0, h - 20.0, 5.0, t);
            p.line(h - 4.0, -h + 4.0, h - 4.0, -h - 12.0, 1.5, c(0xcccccc));
            if blink(t, 1.0, 0.0) {
                p.circ(h - 4.0, -h - 12.0, 2.0, c(0xff4040));
            }
        }
        BT::Precinct => {
            p.rect(-h - 12.0, -h - 12.0, s + 24.0, s + 24.0, c(0x30353c));
            p.rect_l(-h - 12.0, -h - 12.0, s + 24.0, s + 24.0, 1.5, c(0x8a929c));
            p.roof(-h, -h, s, s, c(0xd8d4c8));
            p.rect(-h + 8.0, -h + 8.0, s - 16.0, s - 16.0, c(0xc2beb2));
            p.rect(-h, -h + 18.0, s, 10.0, c(0x16234a));
            p.rect(-h, -h + 21.0, s, 3.0, WHITE);
            // star badge
            for k in 0..5 {
                let a = k as f32 * 1.2566 - 1.5708;
                let b = a + 0.6283;
                p.tri((0.0, 10.0), (a.cos() * 20.0, 10.0 + a.sin() * 20.0), (b.cos() * 9.0, 10.0 + b.sin() * 9.0), c(0xe0b020));
                let b2 = a - 0.6283;
                p.tri((0.0, 10.0), (a.cos() * 20.0, 10.0 + a.sin() * 20.0), (b2.cos() * 9.0, 10.0 + b2.sin() * 9.0), c(0xc89a18));
            }
            p.circ(0.0, 10.0, 6.0, c(0x16234a));
            // parked cruisers with flashing light bars
            for (i, x) in [-h + 4.0, -h + 34.0, h - 30.0].iter().enumerate() {
                let y = h + 2.0;
                p.rect(*x, y, 26.0, 12.0, c(0xf0f0f0));
                p.rect(*x + 7.0, y, 12.0, 12.0, c(0x111a33));
                let ph = blink(t + i as f32 * 0.3, 3.0, 0.5);
                p.rect(*x + 10.0, y + 1.0, 3.0, 4.0, if ph { c(0xff3030) } else { c(0x501010) });
                p.rect(*x + 10.0, y + 7.0, 3.0, 4.0, if ph { c(0x103060) } else { c(0x3070ff) });
            }
            let r = p.at(h - 14.0, -h + 14.0).rot(ang);
            r.rect(0.0, -2.0, 20.0, 4.0, c(0x1b1e22));
            r.circ(0.0, 0.0, 6.0, c(0x16234a));
            if flash > 0.0 {
                r.circ(22.0, 0.0, 4.0, c(0xfff0a0));
            }
        }
        BT::Wall => {
            p.rect(-h, -h, s, s, c(0x8d8f93));
            p.rect(-h + 3.0, -h + 3.0, s - 6.0, s - 6.0, c(0xa3a5a9));
            for i in 0..3 {
                p.rect(-h + i as f32 * 11.0, -h, 5.0, s, rgba(c(0xe0b020), 0.85));
            }
            p.rect_l(-h, -h, s, s, 2.0, c(0x5d6066));
        }
    }
    let roofed = !matches!(bt, BT::Wall | BT::Spikes | BT::Front(_) | BT::Airstrip | BT::Port | BT::Tower | BT::Mortar | BT::Camera | BT::Nest | BT::Sentry | BT::Shock | BT::Cannon | BT::Combo(_));
    if roofed {
        // bevel: lit top-left edge, dark bottom-right edge
        p.rect(-h, -h, s, 2.0, rgba(WHITE, 0.10));
        p.rect(-h, -h, 2.0, s, rgba(WHITE, 0.07));
        p.rect(-h, h - 2.0, s, 2.0, rgba(BLACK, 0.25));
        p.rect(h - 2.0, -h, 2.0, s, rgba(BLACK, 0.2));
        if done && p.s > 1.3 {
            draw_roof_detail(p, bt, f, s, t);
        }
    }
    if done && bt.is_lab() {
        // finished goods stacking up on a pallet, then a van hauls them off
        let cyc = (t * 0.12 + (s * 0.37).fract()).fract();
        let n = (cyc * 7.0) as i32;
        let (bx, by) = (h + 3.0, h - 16.0);
        p.rect(bx, by, 12.0, 14.0, c(0x8a6a44));
        for k in 0..n.min(6) {
            let (cx, cy) = (bx + 1.0 + (k % 2) as f32 * 5.5, by + 1.0 + (k / 2) as f32 * 4.5);
            p.rect(cx, cy, 5.0, 4.0, if k % 3 == 0 { d.smoke.unwrap_or(WHITE) } else { c(0xc8b088) });
        }
        if cyc > 0.86 {
            let vx = (cyc - 0.86) / 0.14 * 60.0;
            p.rect(bx + 14.0 + vx, by - 2.0, 18.0, 11.0, c(0xe8e8e8));
            p.rect(bx + 26.0 + vx, by - 1.0, 5.0, 9.0, c(0x2a3a4a));
        }
        if blink(t, 1.6, (s * 0.13).fract()) {
            p.circ(-h + 5.0, h - 5.0, 2.0, d.smoke.unwrap_or(WHITE));
        }
    }
    if done && lvl >= 2 && !matches!(bt, BT::Wall | BT::Spikes) {
        draw_level_style(p, bt, f, lvl, s, t, roofed);
    }
    if !matches!(bt, BT::Tower | BT::Bunker | BT::Hq) {
        p.rect_l(-h, -h, s, s, 1.5, rgba(fc, 0.8));
    }
    if !done {
        p.rect(-h, -h, s, s, rgba(c(0x141414), 0.6));
        let mut i = -s;
        let cl = |v: f32| v.clamp(-h, h);
        while i < s {
            let (sx, sy) = if i < -h { (-h, -h + (-h - i)) } else { (i, -h) };
            let e = i + s;
            let (ex, ey) = if e > h { (h, h - (e - h)) } else { (e, h) };
            if i < h && e > -h {
                p.line(cl(sx), cl(sy), cl(ex), cl(ey), 2.0, rgba(c(0xe0b020), 0.55));
            }
            i += 14.0;
        }
        p.rect_l(-h, -h, s, s, 2.0, c(0xe0b020));
        p.rect(-h, h + 4.0, s, 4.0, rgba(BLACK, 0.6));
        p.rect(-h, h + 4.0, s * prog, 4.0, c(0xe0b020));
    }
    // level pips: a gold star for every five levels, then a dot per level left over
    let stars = lvl / 5;
    let dots = lvl % 5;
    let mut x = h - 6.0;
    for _ in 0..stars {
        let (cx, cy) = (x, -h - 8.0);
        p.tri((cx, cy - 6.0), (cx - 5.5, cy + 4.0), (cx + 5.5, cy + 4.0), c(0xffcf4a));
        p.tri((cx, cy + 6.5), (cx - 5.5, cy - 2.5), (cx + 5.5, cy - 2.5), c(0xffcf4a));
        p.circ(cx, cy, 2.0, c(0xfff3c0));
        x -= 13.0;
    }
    for _ in 0..dots {
        p.circ(x, -h - 7.0, 3.5, fc);
        p.circ_l(x, -h - 7.0, 3.5, 1.0, BLACK);
        x -= 9.0;
    }
}

pub struct UnitLook {
    pub ang: f32,
    pub walk: f32,
    /// 0 standing still, 1 at a full walk
    pub run: f32,
    pub flash: f32,
    pub swing: f32,
    pub rank: usize,
    pub hurt: f32,
    /// turning the upper body to look around
    pub look: f32,
    /// 0 at ease, 1 with someone to fight
    pub alert: f32,
    /// what they are up to (blocky::STRETCH...) and how far along they are
    pub act: (u8, f32),
}

/// Upgrades change how a building looks, and each level adds to the last:
/// 2 steel trim and corner bolts, 3 a rooftop annex with a dish and razor wire,
/// 4 armour plates and corner floodlights, 5 gold corners, a neon rim and a crest.
fn draw_level_style(p: &Pen, bt: BT, f: usize, lvl: u8, s: f32, t: f32, roofed: bool) {
    let h = s / 2.0;
    let fc = FAC[f].c;
    let gold = c(0xffcf4a);
    let steel = c(0x8e97a1);
    // level 2: steel trim band and bolted corners
    p.rect_l(-h + 2.0, -h + 2.0, s - 4.0, s - 4.0, 2.0, rgba(steel, 0.9));
    for (cx, cy) in [(-h + 5.0, -h + 5.0), (h - 5.0, -h + 5.0), (-h + 5.0, h - 5.0), (h - 5.0, h - 5.0)] {
        p.circ(cx, cy, 2.0, c(0xc7ced6));
    }
    if lvl >= 3 {
        // razor wire ring around the lot
        let r = h + 8.0;
        let n = (s / 6.0) as i32;
        for i in 0..n {
            let k = -r + i as f32 * (2.0 * r / n as f32);
            for (x, y) in [(k, -r), (k, r), (-r, k), (r, k)] {
                p.circ_l(x, y, 2.2, 0.6, rgba(c(0xb8bec6), 0.75));
            }
        }
        if roofed {
            // rooftop annex with a satellite dish
            let aw = s * 0.34;
            let (ax, ay) = (h - aw - 6.0, -h + 6.0);
            p.rect(ax + 2.0, ay + 3.0, aw, aw * 0.7, rgba(BLACK, 0.35));
            p.roof(ax, ay, aw, aw * 0.7, c(0x4a525c));
            p.rect(ax, ay, aw, 2.0, fc);
            let (dx, dy) = (ax + aw * 0.5, ay + aw * 0.35);
            let q = p.at(dx, dy).rot(0.6 + (t * 0.15).sin() * 0.3);
            q.ell(0.0, 0.0, aw * 0.22, aw * 0.16, c(0xd9dde2));
            q.line(0.0, 0.0, aw * 0.18, 0.0, 1.2, c(0x6b727c));
        }
    }
    if lvl >= 4 {
        // armour plates down both sides
        let n = (s / 16.0) as i32;
        for i in 0..n {
            let y = -h + 6.0 + i as f32 * 16.0;
            p.rect(-h - 4.0, y, 4.0, 12.0, c(0x5a626c));
            p.rect(h, y, 4.0, 12.0, c(0x5a626c));
            p.rect(-h - 4.0, y, 4.0, 2.0, c(0x7d858e));
            p.rect(h, y, 4.0, 2.0, c(0x7d858e));
        }
        // corner floodlights sweeping the yard
        for (i, (cx, cy)) in [(-h - 6.0, -h - 6.0), (h + 6.0, h + 6.0)].iter().enumerate() {
            let a = t * 0.8 + i as f32 * 3.1;
            let (ex, ey) = (cx + a.cos() * 34.0, cy + a.sin() * 34.0);
            p.tri((*cx, *cy), (ex + a.sin() * 10.0, ey - a.cos() * 10.0), (ex - a.sin() * 10.0, ey + a.cos() * 10.0), rgba(c(0xfff3c0), 0.13));
            p.circ(*cx, *cy, 3.5, c(0x2a2e33));
            p.circ(*cx, *cy, 2.0, c(0xfff3c0));
        }
    }
    if lvl >= 5 {
        // gold corners, pulsing neon rim and a faction crest
        for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let (x, y) = (sx * h, sy * h);
            p.line(x, y, x - sx * 12.0, y, 3.0, gold);
            p.line(x, y, x, y - sy * 12.0, 3.0, gold);
        }
        let pulse = 0.45 + 0.35 * (t * 2.5).sin();
        p.rect_l(-h - 3.0, -h - 3.0, s + 6.0, s + 6.0, 2.5, rgba(fc, pulse));
        p.rect_l(-h - 6.0, -h - 6.0, s + 12.0, s + 12.0, 1.5, rgba(fc, pulse * 0.4));
        let (cx, cy) = (-h + 14.0, h - 14.0);
        p.circ(cx, cy, 8.0, c(0x1d2024));
        p.circ_l(cx, cy, 8.0, 1.5, gold);
        p.tri((cx, cy - 5.0), (cx + 4.5, cy + 3.5), (cx - 4.5, cy + 3.5), fc);
    }
    if lvl >= 10 {
        // gold-plated roof stripes and a beacon
        for k in 0..3 {
            let y = -h + s * (0.3 + 0.2 * k as f32);
            p.rect(-h + 4.0, y, s - 8.0, 2.0, rgba(gold, 0.75));
        }
        let b = 0.5 + 0.5 * (t * 4.0).sin();
        p.circ(0.0, -h + 6.0, 4.0, Color::new(1.0, 0.8, 0.3, 0.6 + 0.4 * b));
        p.circ(0.0, -h + 6.0, 10.0, Color::new(1.0, 0.8, 0.3, 0.15 * b));
    }
    if lvl >= 15 {
        // a turning holo ring in the gang colour
        let r = p.rot(t * 0.8);
        for k in 0..6 {
            let a = k as f32 * 1.047;
            r.circ(a.cos() * (h + 12.0), a.sin() * (h + 12.0), 3.0, rgba(fc, 0.8));
        }
        p.circ_l(0.0, 0.0, h + 12.0, 1.0, rgba(fc, 0.35));
    }
    if lvl >= 20 {
        // max level: diamond aura
        let pulse = 0.5 + 0.5 * (t * 2.0).sin();
        p.circ(0.0, 0.0, h * 1.6, Color::new(0.6, 0.9, 1.0, 0.07 + 0.06 * pulse));
        for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let (x, y) = (sx * (h + 8.0), sy * (h + 8.0));
            p.tri((x, y - 6.0), (x - 4.0, y), (x + 4.0, y), c(0xbff4ff));
            p.tri((x, y + 6.0), (x - 4.0, y), (x + 4.0, y), c(0x7fd8ff));
        }
    }
}

/// Extra close-up detail shared by every roofed building: seams, stains,
/// pipes, a ladder, a vent with steam, an AC box and a worker on break.
fn draw_roof_detail(p: &Pen, bt: BT, f: usize, s: f32, t: f32) {
    let h = s / 2.0;
    let k = (bt.d() as *const BDef as usize / 8) as i32 + f as i32 * 31;
    let a = (p.s - 1.3).min(0.5) * 2.0; // fade in with zoom
    let q = p.alpha(a * p.a);
    // roof seams
    let n = (s / 14.0) as i32;
    for i in 1..n {
        let x = -h + i as f32 * 14.0;
        q.line(x, -h + 3.0, x, h - 3.0, 0.5, rgba(BLACK, 0.16));
    }
    // weather stains
    for i in 0..3 {
        let sx = (hsh(k, i, 1) - 0.5) * (s - 20.0);
        let sy = (hsh(k, i, 2) - 0.5) * (s - 20.0);
        q.ell(sx, sy, 5.0 + hsh(k, i, 3) * 7.0, 3.0 + hsh(k, i, 4) * 4.0, rgba(BLACK, 0.12));
    }
    // pipe run along the top edge with brackets
    q.line(-h + 5.0, -h + 6.0, h - 12.0, -h + 6.0, 2.2, c(0x7d858e));
    q.line(h - 12.0, -h + 6.0, h - 12.0, -h + 16.0, 2.2, c(0x7d858e));
    let mut x = -h + 10.0;
    while x < h - 14.0 {
        q.rect(x, -h + 4.5, 1.5, 3.0, c(0x4a5058));
        x += 10.0;
    }
    // ladder down the left wall
    q.line(-h + 2.0, h * 0.1, -h + 2.0, h - 4.0, 0.8, c(0xb8bec6));
    q.line(-h + 6.0, h * 0.1, -h + 6.0, h - 4.0, 0.8, c(0xb8bec6));
    let mut y = h * 0.1 + 2.0;
    while y < h - 4.0 {
        q.line(-h + 2.0, y, -h + 6.0, y, 0.6, c(0xb8bec6));
        y += 3.5;
    }
    // vent stack with drifting steam
    let (vx, vy) = (h - 10.0, h - 12.0);
    q.circ(vx, vy, 3.6, c(0x5d6670));
    q.circ(vx, vy, 2.2, c(0x1d2024));
    for i in 0..3 {
        let ph = (t * 0.6 + i as f32 * 0.33 + hsh(k, 9, 9)).fract();
        q.circ(vx + ph * 8.0, vy - ph * 14.0, 2.0 + ph * 4.0, rgba(c(0xdddddd), 0.25 * (1.0 - ph)));
    }
    // small AC box with a fan
    if s >= 60.0 {
        let (ax, ay) = (-h + 12.0 + hsh(k, 5, 5) * 10.0, h - 20.0);
        q.rect(ax, ay, 13.0, 10.0, c(0x9aa1a8));
        q.rect_l(ax, ay, 13.0, 10.0, 0.6, c(0x4a5058));
        q.fan(ax + 6.5, ay + 5.0, 3.8, t + k as f32);
    }
    // a worker on a smoke break, pacing a little
    let wx = (t * 0.25 + hsh(k, 7, 7) * 6.0).sin() * (h - 16.0);
    let wy = -h + 18.0 + hsh(k, 8, 8) * (s - 40.0);
    q.circ(wx + 1.0, wy + 1.5, 3.0, rgba(BLACK, 0.3));
    q.circ(wx, wy, 2.8, darken(FAC[f].c, 0.2));
    q.circ(wx, wy - 0.6, 1.5, c(0xd9a77c));
    if blink(t + hsh(k, 6, 6), 0.5, 0.2) {
        q.circ(wx + 3.0, wy - 1.0, 0.8, c(0xff9a40));
    }
    // blinking status LED by the door
    q.circ(h - 4.0, h - 4.0, 1.3, if blink(t, 1.2, hsh(k, 3, 3)) { c(0x40ff80) } else { c(0x1a4020) });
}

pub fn draw_unit(p: &Pen, ut: UT, f: usize, lk: &UnitLook, t: f32, id: u32) {
    let r = ut.d().r;
    let fac = &FAC[f];
    p.ell(3.0, 5.0, r + 1.0, r * 0.75, rgba(BLACK, 0.4));
    let q = p.rot(lk.ang);
    let step = (lk.walk * 0.22).sin();
    let skin = [c(0xe8bd94), c(0xc99a74), c(0x8d5a3b), c(0xf1d0b0)][(id % 4) as usize];
    let jacket = fac.d;
    let hurt = lk.hurt > 0.0;
    // legs/feet swing under the body
    let foot = |q: &Pen, side: f32, ph: f32| q.ell(ph * 5.0, side * r * 0.45, 4.0, 2.6, c(0x1b1b1f));
    match ut {
        UT::Biker => {
            // dirt bike under the rider
            q.rect(-r - 6.0, -3.0, r * 2.0 + 14.0, 6.0, c(0x26292e));
            q.circ(-r - 5.0, 0.0, 4.0, c(0x111111));
            q.circ(r + 7.0, 0.0, 4.0, c(0x111111));
            q.rect(-2.0, -4.0, 9.0, 8.0, fac.c);
            q.line(r + 3.0, -6.0, r + 3.0, 6.0, 2.0, c(0x9aa1a8));
            q.ell(-2.0, 0.0, r * 0.75, r * 0.85, c(0x2a2a2a));
            q.circ(0.0, 0.0, 5.5, c(0x222222));
            q.circ(1.5, -1.5, 2.0, fac.c);
            if lk.swing > 0.0 {
                let a = (1.0 - lk.swing / 0.25) * 2.5 - 1.2;
                q.line(0.0, 4.0, a.cos() * 18.0, 4.0 + a.sin() * 18.0, 1.5, c(0xb0b0b0));
            }
        }
        UT::Chem => {
            foot(&q, -1.0, step);
            foot(&q, 1.0, -step);
            draw_leader_top(p, &q, r, step, lk, t, leader());
        }
        UT::Enforcer => {
            foot(&q, -1.0, step);
            foot(&q, 1.0, -step);
            q.rect(-r, -r, r * 2.0, r * 2.0, jacket);
            q.rect(-r + 3.0, -r + 3.0, r * 2.0 - 6.0, r * 2.0 - 6.0, darken(jacket, 0.25));
            q.rect_l(-r, -r, r * 2.0, r * 2.0, 2.5, fac.c);
            q.rect(-r + 2.0, -r + 2.0, 6.0, r * 2.0 - 4.0, c(0x30343a)); // armor plates
            let a = if lk.swing > 0.0 { (1.0 - lk.swing / 0.25) * 2.2 - 1.6 } else { -0.6 };
            q.line(4.0, r - 2.0, 4.0 + a.cos() * 26.0, r - 2.0 + a.sin() * 26.0, 3.0, c(0x6b4a2a));
            q.rect(2.0 + a.cos() * 26.0, r - 6.0 + a.sin() * 26.0, 8.0, 8.0, c(0x7b848f));
            q.circ(0.0, 0.0, 7.5, c(0x2f3338)); // helmet
            q.rect(3.0, -4.0, 4.0, 8.0, c(0x111111));
            q.rect(-2.0, -2.0, 5.0, 4.0, fac.c);
        }
        _ => {
            foot(&q, -1.0, step);
            foot(&q, 1.0, -step);
            let coat = match ut { UT::Medic => c(0xe6eaee), UT::Sniper => c(0x3d4a33), UT::Cop => c(0x1d2c5a), UT::Swat => c(0x22262c), UT::Spy => c(0x17191d), UT::Engineer => c(0xe08a20), _ => jacket };
            q.ell(0.0, 0.0, r * 0.75, r + 1.0, coat);
            q.ell(0.0, 0.0, r * 0.75, r + 1.0, rgba(BLACK, 0.0));
            q.rect(-r * 0.6, -r, 3.0, r * 2.0, fac.c); // faction stripe on the back
            // arms
            q.circ(3.0 + step * 2.0, -r + 1.0, 3.2, coat);
            q.circ(3.0 - step * 2.0, r - 1.0, 3.2, coat);
            match ut {
                UT::Shooter => {
                    q.rect(4.0, r - 3.0, r + 7.0, 3.0, c(0x111111));
                    if lk.flash > 0.0 {
                        q.circ(r + 12.0, r - 1.5, 4.0, c(0xfff0a0));
                    }
                }
                UT::Sniper => {
                    q.rect(-2.0, 1.0, r + 22.0, 2.5, c(0x15171a));
                    q.rect(6.0, -0.5, 7.0, 4.0, c(0x2a2e33));
                    if lk.flash > 0.0 {
                        q.circ(r + 21.0, 2.0, 4.5, c(0xfff0a0));
                    }
                }
                UT::Firebug => {
                    let th = if lk.swing > 0.0 || lk.flash > 0.0 { -6.0 } else { 0.0 };
                    q.rect(5.0, r - 3.0 + th, 7.0, 4.0, c(0x2d6a2d));
                    let fl = 2.5 + (t * 20.0 + id as f32).sin().abs() * 2.0;
                    q.circ(13.0, r - 1.0 + th, fl, c(0xffa030));
                    q.circ(13.0, r - 1.0 + th, fl * 0.5, c(0xffee90));
                }
                UT::Cop => {
                    q.rect(4.0, r - 3.0, r + 5.0, 3.0, c(0x111111));
                    q.circ(-2.0, -r * 0.4, 1.8, c(0xe0b020)); // badge
                    if lk.flash > 0.0 {
                        q.circ(r + 10.0, r - 1.5, 3.5, c(0xfff0a0));
                    }
                }
                UT::Swat => {
                    // riot shield up front, rifle at the side
                    q.rect(r - 1.0, -r - 2.0, 4.0, r * 1.6, rgba(c(0xb8d0e8), 0.85));
                    q.rect(2.0, r - 2.0, r + 12.0, 3.0, c(0x111111));
                    if lk.flash > 0.0 {
                        q.circ(r + 15.0, r - 0.5, 4.0, c(0xfff0a0));
                    }
                }
                UT::Spy => {
                    // silenced pistol and a long coat tail
                    q.rect(4.0, r - 3.0, r + 9.0, 2.5, c(0x0d0d0f));
                    q.ell(-r * 0.6, 0.0, 4.0, r * 0.9, c(0x0d0d0f));
                }
                UT::Courier => {
                    // big backpack of product
                    q.rect(-r - 3.0, -6.0, 9.0, 12.0, c(0x6b4a2a));
                    q.rect(-r - 2.0, -2.0, 7.0, 3.0, c(0x8dff5a));
                }
                UT::Engineer => {
                    // wrench in hand
                    q.line(4.0, r - 1.0, 18.0, r + 2.0, 3.0, c(0x9aa1a8));
                    q.circ(18.0, r + 2.0, 3.0, c(0x9aa1a8));
                }
                UT::Medic => {
                    q.rect(-4.0, -2.0, 8.0, 4.0, c(0x19c2b0));
                    q.rect(-2.0, -4.0, 4.0, 8.0, c(0x19c2b0));
                    q.rect(4.0, r - 4.0, 7.0, 6.0, c(0xffffff));
                }
                _ => {
                    // thug with a bat
                    let a = if lk.swing > 0.0 { (1.0 - lk.swing / 0.25) * 2.4 - 1.4 } else { 0.4 };
                    q.line(3.0, r - 1.0, 3.0 + a.cos() * 18.0, r - 1.0 + a.sin() * 18.0, 3.0, c(0x8a6a4a));
                }
            }
            q.circ(1.0, 0.0, 5.5, skin);
            match ut {
                UT::Sniper => q.circ(0.0, 0.0, 6.0, c(0x4a5a3a)),
                UT::Medic => q.circ(-1.0, 0.0, 4.5, c(0x19c2b0)),
                UT::Shooter => q.rect(-3.0, -5.0, 6.0, 10.0, c(0x1b1b1f)),
                UT::Cop => {
                    q.circ(-0.5, 0.0, 5.0, c(0x16234a));
                    q.rect(2.5, -4.0, 3.0, 8.0, c(0x0d1530));
                    q.circ(-1.0, 0.0, 1.4, c(0xe0b020));
                }
                UT::Swat => {
                    q.circ(0.0, 0.0, 6.2, c(0x15171a));
                    q.rect(3.0, -3.5, 2.5, 7.0, c(0x4a6a8a));
                }
                UT::Spy => {
                    q.circ(-0.5, 0.0, 6.5, c(0x0d0d0f)); // wide-brim hat
                    q.circ(-0.5, 0.0, 4.0, c(0x202226));
                }
                UT::Engineer => {
                    q.circ(-0.5, 0.0, 5.6, c(0xffd040)); // hard hat
                    q.rect(-1.0, -5.5, 2.0, 11.0, c(0xe0b020));
                }
                _ => {
                    q.circ(-1.5, 0.0, 4.5, darken(fac.c, 0.2)); // cap
                    q.rect(2.0, -3.0, 4.0, 6.0, darken(fac.c, 0.35));
                }
            }
        }
    }
    if p.s > 1.5 && ut != UT::Biker {
        // close-up: outline, eyes facing forward, jacket seams, shoe soles
        let q = p.rot(lk.ang);
        q.circ_l(0.0, 0.0, r * 0.95, 0.6, rgba(BLACK, 0.5));
        q.circ(4.6, -1.8, 0.9, c(0x111111));
        q.circ(4.6, 1.8, 0.9, c(0x111111));
        q.line(-r * 0.5, -r * 0.7, -r * 0.5, r * 0.7, 0.5, rgba(BLACK, 0.35));
        q.circ(-1.5, 0.0, 1.2, rgba(WHITE, 0.25));
    }
    if hurt {
        p.circ(0.0, 0.0, r + 1.0, Color::new(1.0, 1.0, 1.0, (lk.hurt / 0.12).min(1.0) * 0.5));
    }
    for k in 0..lk.rank {
        let x = -6.0 * (lk.rank as f32 - 1.0) / 2.0 + k as f32 * 6.0;
        p.tri((x, -r - 13.0), (x - 3.0, -r - 8.0), (x + 3.0, -r - 8.0), c(0xffd84a));
        p.tri((x - 3.0, -r - 11.0), (x + 3.0, -r - 11.0), (x, -r - 6.0), c(0xffd84a));
    }
}

/// Street props placed along the sidewalks: 0 parked car, 1 dumpster, 2 hydrant, 3 bicycle rack, 4 road works.
pub struct Decor {
    pub k: u8,
    pub x: f32,
    pub y: f32,
    pub a: f32,
    pub c: Color,
    /// what kind of car, when it is one
    pub ride: crate::life::Ride,
}
pub fn make_decor() -> Vec<Decor> {
    use crate::areas::{self, AK};
    use crate::life::Ride;
    let cols = [c(0xcc3333), c(0x3366cc), c(0xdddddd), c(0x555555), c(0xdd9933), c(0x22aa66), c(0x222222), c(0x7a5ab0)];
    let mut v = vec![];
    let n = (WW / ROAD) as i32;
    for bx in 0..n {
        for by in 0..n {
            let (x0, y0) = (bx as f32 * ROAD, by as f32 * ROAD);
            if !areas::is_city(bx, by) {
                continue;
            }
            // the big places take up the whole block: only cars park along them
            let big = areas::superblock(bx, by).is_some();
            let place = areas::area(bx, by).kind;
            let first = v.len();
            for k in 0..8 {
                let r = hsh(bx, by, 100 + k);
                let street = match k % 4 {
                    0 => areas::road(0, bx, by),
                    1 => areas::road(1, bx, by),
                    2 => areas::road(0, bx, by + 1),
                    _ => areas::road(1, bx + 1, by),
                };
                if r > 0.55 || street != areas::Road::Street {
                    continue;
                }
                let along = 60.0 + hsh(bx, by, 200 + k) * (ROAD - 120.0);
                let kind = if big || hsh(bx, by, 300 + k) < 0.7 { 0 } else { [1, 1, 2, 3, 3, 4][(hsh(bx, by, 400 + k) * 5.99) as usize] };
                let ride = {
                    let q = hsh(bx, by, 600 + k);
                    match place {
                        AK::Core | AK::Neon if q < 0.2 => Ride::Taxi,
                        AK::Core | AK::Villas if q > 0.9 => Ride::Limo,
                        AK::Neon | AK::Villas | AK::Core if q > 0.72 => Ride::Sport,
                        AK::Docks | AK::Iron if q < 0.35 => Ride::Van,
                        AK::Docks | AK::Iron | AK::Brick if q > 0.75 => Ride::Pickup,
                        AK::Lantern | AK::Old | AK::Campus if q < 0.3 => Ride::Scooter,
                        AK::Suburb if q < 0.12 => Ride::Camper,
                        _ if q > 0.9 => Ride::Post,
                        _ => Ride::Car,
                    }
                };
                let col = cols[(hsh(bx, by, 500 + k) * 7.99) as usize];
                // cars park with two wheels on the kerb, clear of the traffic; the rest stands on the sidewalk
                let e = if kind == 0 { 20.6 } else { 28.0 };
                let (x, y, a) = match k % 4 {
                    0 => (x0 + along, y0 + e, 3.14159),
                    1 => (x0 + e, y0 + along, 1.5708),
                    2 => (x0 + along, y0 + ROAD - e, 0.0),
                    _ => (x0 + ROAD - e, y0 + along, -1.5708),
                };
                // not on top of another one, or where a street tree or lamp stands
                let mut taken = v[first..].iter().any(|d: &Decor| (d.x - x).abs() < 38.0 && (d.y - y).abs() < 38.0);
                if k % 4 < 2 && hsh(bx, by, 7000) < 0.75 {
                    let mut q = 70.0;
                    while q < ROAD - 60.0 {
                        taken |= hsh(bx * 3 + (k % 4) as i32, by, q as u32) < 0.6 && (q - along).abs() < 23.0;
                        q += 85.0;
                    }
                }
                taken |= k % 4 == 3 && (along - 204.0).abs() < 22.0;
                // not on a bridge or a river bank
                taken |= areas::water(x, y) > -16.0;
                if taken {
                    continue;
                }
                if (y0 + 0.0 - RAIL_Y).abs() < 1.0 && k % 4 == 0 {
                    continue;
                }
                v.push(Decor { k: kind, x, y, a, c: if ride == Ride::Taxi { c(0xf2c21e) } else { col }, ride });
            }
        }
    }
    v
}

/// Camera: how steeply it looks down, and its vertical field of view.
pub const PITCH: f32 = 0.94;
static TILT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(PITCH.to_bits());
/// How steeply the camera looks down right now (PageUp / PageDown change it).
pub fn tilt() -> f32 {
    f32::from_bits(TILT.load(std::sync::atomic::Ordering::Relaxed))
}
pub fn set_tilt(a: f32) {
    TILT.store(a.clamp(0.66, 1.35).to_bits(), std::sync::atomic::Ordering::Relaxed);
}
const FOV: f32 = 0.62;
pub struct View {
    pub cx: f32,
    pub cy: f32,
    pub z: f32,
    pub sw: f32,
    pub sh: f32,
}
impl View {
    fn focal(&self) -> f32 {
        self.sh / 2.0 / (FOV / 2.0).tan()
    }
    /// Distance from the camera to the spot it looks at; there one world unit is z pixels.
    pub fn dist(&self) -> f32 {
        self.focal() / self.z
    }
    pub fn eye(&self) -> Vec3 {
        let d = self.dist();
        vec3(self.cx, tilt().sin() * d, self.cy + tilt().cos() * d)
    }
    pub fn camera(&self) -> Camera3D {
        let d = self.dist();
        Camera3D { position: self.eye(), target: vec3(self.cx, 0.0, self.cy), up: Vec3::Y, fovy: FOV, aspect: Some(self.sw / self.sh), z_near: d * 0.12, z_far: d * 5.0, ..Default::default() }
    }
    fn depth(&self, y: f32, h: f32) -> f32 {
        (self.dist() - tilt().sin() * h - tilt().cos() * (y - self.cy)).max(self.dist() * 0.05)
    }
    /// Pixels per world unit at a spot on the ground.
    pub fn scale(&self, _x: f32, y: f32) -> f32 {
        self.focal() / self.depth(y, 2.0)
    }
    /// World units from the middle to the side of the screen along this row of the map.
    pub fn half_width(&self, y: f32) -> f32 {
        self.sw / 2.0 / self.scale(0.0, y)
    }
    /// Project a point at height h to the screen.
    pub fn w2sh(&self, x: f32, y: f32, h: f32) -> (f32, f32) {
        let h = h + crate::areas::lift(x, y);
        let k = self.focal() / self.depth(y, h);
        let up = tilt().cos() * h - tilt().sin() * (y - self.cy);
        ((x - self.cx) * k + self.sw / 2.0, self.sh / 2.0 - up * k)
    }
    /// Project a point at height h over level ground, with the pixels per unit there. For things in the air.
    pub fn proj(&self, x: f32, y: f32, h: f32) -> (f32, f32, f32) {
        let k = self.focal() / self.depth(y, h);
        let up = tilt().cos() * h - tilt().sin() * (y - self.cy);
        ((x - self.cx) * k + self.sw / 2.0, self.sh / 2.0 - up * k, k)
    }
    pub fn w2s(&self, x: f32, y: f32) -> (f32, f32) {
        self.w2sh(x, y, 2.0)
    }
    /// Where the line of sight through a screen point crosses height h.
    pub fn s2wh(&self, x: f32, y: f32, h: f32) -> (f32, f32) {
        let (s, c) = (tilt().sin(), tilt().cos());
        let b = (self.sh / 2.0 - y) / self.focal();
        let dy = (b * (self.dist() - s * h) - c * h) / (b * c - s);
        let dep = self.dist() - s * h - c * dy;
        (self.cx + (x - self.sw / 2.0) / self.focal() * dep, self.cy + dy)
    }
    pub fn s2w(&self, x: f32, y: f32) -> (f32, f32) {
        // the ground may rise or fall here: walk the point along the line of sight until it sits on it
        let mut p = self.s2wh(x, y, 2.0);
        for _ in 0..5 {
            let l = crate::areas::lift(p.0, p.1);
            if l == 0.0 {
                break;
            }
            p = self.s2wh(x, y, 2.0 + l);
        }
        p
    }
    /// Like `s2w` on flat ground, whatever the hills do.
    pub fn s2flat(&self, x: f32, y: f32) -> (f32, f32) {
        self.s2wh(x, y, 2.0)
    }
    /// Outline a block of the map and tint it.
    pub fn quad(&self, x: f32, y: f32, w: f32, d: f32, fill: Color, edge: Color, th: f32) {
        let p = [self.w2s(x, y), self.w2s(x + w, y), self.w2s(x + w, y + d), self.w2s(x, y + d)].map(|p| vec2(p.0, p.1));
        if fill.a > 0.0 {
            draw_triangle(p[0], p[1], p[2], fill);
            draw_triangle(p[0], p[2], p[3], fill);
        }
        if edge.a > 0.0 {
            for i in 0..4 {
                let (a, b) = (p[i], p[(i + 1) % 4]);
                draw_line(a.x, a.y, b.x, b.y, th, edge);
            }
        }
    }
    pub fn pen(&self, x: f32, y: f32) -> Pen {
        let (sx, sy) = self.w2s(x, y);
        Pen::new(sx, sy, self.z)
    }
    pub fn world_rect(&self) -> Rect {
        let (a, b) = (self.s2flat(0.0, 0.0), self.s2flat(self.sw, 0.0));
        let y1 = self.s2flat(0.0, self.sh).1;
        Rect::new(a.0, a.1, b.0 - a.0, y1 - a.1)
    }
}

pub fn near_home(x: f32, y: f32) -> bool {
    HOMES.iter().any(|&(hx, hy)| (hx - x).hypot(hy - y) < 700.0)
}

/// One city block's interior (between the sidewalks), chosen deterministically by its grid position.
fn draw_block(p: &Pen, bx: i32, by: i32, t: f32) {
    let (x0, y0) = (bx as f32 * ROAD + 34.0, by as f32 * ROAD + 34.0);
    let w = ROAD - 68.0;
    let cx = x0 + w / 2.0;
    let cy = y0 + w / 2.0;
    let h = |k: u32| hsh(bx, by, k);
    if near_home(cx, cy) {
        // gang yard: cracked concrete, oil stains, painted lines
        p.rect(x0, y0, w, w, c(0x2b2e31));
        for k in 0..6 {
            p.ell(x0 + h(10 + k) * w, y0 + h(20 + k) * w, 18.0 + h(30 + k) * 20.0, 10.0 + h(40 + k) * 10.0, Color::new(0.08, 0.08, 0.1, 0.5));
        }
        for k in 0..4 {
            let (sx, sy) = (x0 + h(50 + k) * w, y0 + h(60 + k) * w);
            p.line(sx, sy, sx + (h(70 + k) - 0.5) * 80.0, sy + (h(80 + k) - 0.5) * 80.0, 1.0, c(0x1e2023));
        }
        return;
    }
    let kind = (h(1) * 7.0) as i32;
    match kind {
        0 => {
            // row houses: 3x3 roofs with chimneys and AC units
            p.rect(x0, y0, w, w, c(0x2c3a26));
            let cell = w / 3.0;
            for i in 0..3 {
                for j in 0..3 {
                    if h(100 + i * 3 + j) < 0.12 {
                        continue;
                    }
                    let (rx, ry) = (x0 + i as f32 * cell + 8.0, y0 + j as f32 * cell + 8.0);
                    let rc = [c(0x5a4a44), c(0x4a4f58), c(0x6b5040), c(0x3f4a52), c(0x5c5248)][(h(200 + i * 3 + j) * 4.99) as usize];
                    p.rect(rx + 5.0, ry + 6.0, cell - 16.0, cell - 16.0, rgba(BLACK, 0.4));
                    p.roof(rx, ry, cell - 16.0, cell - 16.0, rc);
                    p.line(rx, ry + (cell - 16.0) / 2.0, rx + cell - 16.0, ry + (cell - 16.0) / 2.0, 1.5, darken(rc, 0.3));
                    p.rect(rx + 8.0, ry + 6.0, 7.0, 7.0, c(0x3a3a3a));
                    if h(300 + i * 3 + j) < 0.5 {
                        p.rect(rx + cell - 34.0, ry + cell - 34.0, 10.0, 8.0, c(0x8a929c));
                    }
                    if h(400 + i * 3 + j) < 0.35 {
                        p.rect(rx + 4.0, ry + cell - 24.0, 5.0, 3.0, Color::new(1.0, 0.85, 0.5, 0.8));
                    }
                }
            }
        }
        1 => {
            // park: grass, footpaths, a pond, benches and trees
            p.rect(x0, y0, w, w, c(0x24402a));
            p.line(x0, y0, x0 + w, y0 + w, 10.0, c(0x6b6150));
            p.line(x0 + w, y0, x0, y0 + w, 10.0, c(0x6b6150));
            p.circ(cx, cy, 30.0, c(0x6b6150));
            p.circ(cx, cy, 18.0, c(0x2f5a8a));
            p.circ(cx - 5.0, cy - 5.0, 5.0, Color::new(0.7, 0.85, 1.0, 0.35));
            for k in 0..12 {
                let (tx, ty) = (x0 + 14.0 + h(500 + k) * (w - 28.0), y0 + 14.0 + h(600 + k) * (w - 28.0));
                if ((tx - cx).abs() - (ty - cy).abs()).abs() < 16.0 {
                    continue;
                }
                let r = 10.0 + h(700 + k) * 8.0;
                p.circ(tx + 4.0, ty + 5.0, r, rgba(BLACK, 0.35));
                p.circ(tx, ty, r, c(0x1f4d28));
                p.circ(tx - r * 0.3, ty - r * 0.3, r * 0.55, c(0x2f6a36));
            }
            p.rect(cx - 50.0, cy + 40.0, 18.0, 5.0, c(0x7a5a3a));
            p.rect(cx + 32.0, cy - 45.0, 18.0, 5.0, c(0x7a5a3a));
        }
        2 => {
            // parking lot with stall lines and cars
            p.rect(x0, y0, w, w, c(0x26292d));
            for row in 0..3 {
                let ry = y0 + 20.0 + row as f32 * (w - 40.0) / 2.0;
                for k in 0..9 {
                    let lx = x0 + 14.0 + k as f32 * (w - 28.0) / 8.0;
                    p.line(lx, ry - 18.0, lx, ry + 18.0, 1.5, Color::new(0.9, 0.9, 0.8, 0.35));
                    if k < 8 && h(800 + row * 10 + k) < 0.55 {
                        let col = [c(0xcc3333), c(0x3366cc), c(0xdddddd), c(0x555555), c(0xdd9933), c(0x22aa66)][(h(900 + row * 10 + k) * 5.99) as usize];
                        let car = p.at(lx + (w - 28.0) / 16.0, ry).rot(1.5708);
                        draw_car(&car, col);
                    }
                }
            }
        }
        3 => {
            // warehouse with skylights and loading docks
            p.rect(x0, y0, w, w, c(0x2a2d30));
            p.rect(x0 + 18.0, y0 + 26.0, w - 30.0, w - 44.0, rgba(BLACK, 0.4));
            p.roof(x0 + 12.0, y0 + 18.0, w - 30.0, w - 46.0, c(0x4b5058));
            for k in 0..5 {
                p.rect(x0 + 30.0 + k as f32 * (w - 70.0) / 4.0, y0 + 40.0, 14.0, w - 100.0, Color::new(0.6, 0.75, 0.9, 0.18));
            }
            for k in 0..4 {
                p.rect(x0 + 30.0 + k as f32 * 60.0, y0 + w - 28.0, 34.0, 10.0, c(0x1b1d20));
            }
            p.rect(x0 + 40.0, y0 + w - 20.0, 70.0, 18.0, c(0xe8e8e0));
            p.rect(x0 + 110.0, y0 + w - 18.0, 20.0, 14.0, c(0x2a3c5a));
        }
        4 => {
            // vacant lot: dirt, rubble, tires, a burned-out car
            p.rect(x0, y0, w, w, c(0x3a3226));
            for k in 0..20 {
                let (rx, ry) = (x0 + h(1000 + k) * w, y0 + h(1100 + k) * w);
                p.rect(rx, ry, 4.0 + h(1200 + k) * 8.0, 3.0 + h(1300 + k) * 6.0, c(0x6b6359));
            }
            for k in 0..4 {
                let (rx, ry) = (x0 + 20.0 + h(1400 + k) * (w - 40.0), y0 + 20.0 + h(1500 + k) * (w - 40.0));
                p.circ_l(rx, ry, 6.0, 3.0, c(0x151515));
            }
            draw_car(&p.at(cx + 30.0, cy - 20.0).rot(0.4), c(0x2a2420));
            p.circ(cx - 40.0, cy + 30.0, 22.0, Color::new(0.1, 0.1, 0.1, 0.35));
        }
        5 => {
            // basketball court
            p.rect(x0, y0, w, w, c(0x2c3a26));
            let (cw, ch) = (w * 0.7, w * 0.5);
            let (kx, ky) = (cx - cw / 2.0, cy - ch / 2.0);
            p.rect(kx, ky, cw, ch, c(0x2f5a7a));
            p.rect_l(kx, ky, cw, ch, 2.0, Color::new(1.0, 1.0, 1.0, 0.7));
            p.line(cx, ky, cx, ky + ch, 2.0, Color::new(1.0, 1.0, 1.0, 0.7));
            p.circ_l(cx, cy, 18.0, 2.0, Color::new(1.0, 1.0, 1.0, 0.7));
            p.circ_l(kx, cy, 30.0, 2.0, Color::new(1.0, 1.0, 1.0, 0.5));
            p.circ_l(kx + cw, cy, 30.0, 2.0, Color::new(1.0, 1.0, 1.0, 0.5));
            p.circ(kx + 8.0, cy, 4.0, c(0xff7a30));
            p.circ(kx + cw - 8.0, cy, 4.0, c(0xff7a30));
            for k in 0..((w / 12.0) as i32) {
                p.rect(x0 + k as f32 * 12.0, y0 + 4.0, 2.0, 2.0, c(0x9aa1a8));
            }
        }
        _ => {
            // apartment tower: big roof, water tower, stairwell, rooftop garden
            p.rect(x0, y0, w, w, c(0x2a2d30));
            p.rect(x0 + 22.0, y0 + 28.0, w - 32.0, w - 32.0, rgba(BLACK, 0.45));
            p.roof(x0 + 14.0, y0 + 14.0, w - 32.0, w - 32.0, c(0x555b63));
            p.rect(x0 + 24.0, y0 + 24.0, w - 52.0, w - 52.0, c(0x4a5058));
            p.circ(x0 + 70.0, y0 + 70.0, 26.0, c(0x6b4a30));
            p.circ(x0 + 70.0, y0 + 70.0, 20.0, c(0x7a5a3a));
            p.rect(x0 + w - 110.0, y0 + w - 90.0, 50.0, 40.0, c(0x3d4249));
            p.rect(x0 + w - 120.0, y0 + 40.0, 70.0, 50.0, c(0x2c4a2c));
            for k in 0..6 {
                p.circ(x0 + w - 112.0 + (k % 3) as f32 * 24.0, y0 + 52.0 + (k / 3) as f32 * 24.0, 7.0, c(0x3f7a3f));
            }
            if blink(t, 0.6, h(7)) {
                p.circ(x0 + 24.0, y0 + 24.0, 3.0, c(0xff3030));
            }
        }
    }
}

pub fn draw_car(p: &Pen, col: Color) {
    p.rect(-15.0, -7.0, 32.0, 16.0, rgba(BLACK, 0.4));
    p.rect(-16.0, -8.0, 32.0, 16.0, col);
    p.rect(-4.0, -6.5, 10.0, 13.0, darken(col, 0.25));
    p.rect(6.0, -6.0, 5.0, 12.0, Color::new(0.6, 0.8, 1.0, 0.45));
    p.rect(-11.0, -6.0, 5.0, 12.0, Color::new(0.6, 0.8, 1.0, 0.35));
    p.rect(14.0, -7.0, 2.0, 3.0, c(0xfff3c0));
    p.rect(14.0, 4.0, 2.0, 3.0, c(0xfff3c0));
    p.rect(-16.0, -7.0, 2.0, 3.0, c(0xd03030));
    p.rect(-16.0, 4.0, 2.0, 3.0, c(0xd03030));
}

pub fn draw_ground(v: &View, decor: &[Decor], t: f32) {
    clear_background(c(0x16191d));
    let w = v.world_rect();
    let pen = v.pen(0.0, 0.0);
    pen.rect(0.0, 0.0, WW, WH, c(0x202327));
    let n = (WW / ROAD) as i32;
    let bx0 = ((w.x / ROAD).floor() as i32).clamp(0, n - 1);
    let by0 = ((w.y / ROAD).floor() as i32).clamp(0, n - 1);
    let bx1 = (((w.x + w.w) / ROAD).floor() as i32).clamp(0, n - 1);
    let by1 = (((w.y + w.h) / ROAD).floor() as i32).clamp(0, n - 1);
    let lane = Color::new(0.95, 0.85, 0.4, 0.28);
    let zebra = Color::new(0.9, 0.9, 0.85, 0.22);
    for bx in bx0..=bx1 {
        for by in by0..=by1 {
            let (x, y) = (bx as f32 * ROAD, by as f32 * ROAD);
            // sidewalk ring with curb
            pen.rect(x + 22.0, y + 22.0, ROAD - 44.0, ROAD - 44.0, c(0x3a3e43));
            pen.rect_l(x + 22.0, y + 22.0, ROAD - 44.0, ROAD - 44.0, 1.5, c(0x55595e));
            draw_block(&pen, bx, by, t);
            draw_street_trees(&pen, bx, by);
            draw_biome_props(&pen, bx, by);
            if v.z > 1.25 {
                draw_block_detail(&pen, bx, by, t);
            }
            // road markings: center dashes (top and left edges of this cell), or rail line
            if (y - RAIL_Y).abs() < 1.0 {
                pen.rect(x, y - 12.0, ROAD, 24.0, c(0x2e2a26));
                let mut k = 0.0;
                while k < ROAD {
                    pen.rect(x + k, y - 11.0, 5.0, 22.0, c(0x5a4630));
                    k += 12.0;
                }
                pen.rect(x, y - 7.0, ROAD, 2.0, c(0x9aa1a8));
                pen.rect(x, y + 5.0, ROAD, 2.0, c(0x9aa1a8));
            } else {
                let mut k = 30.0;
                while k < ROAD - 30.0 {
                    pen.rect(x + k, y - 1.5, 16.0, 3.0, lane);
                    k += 34.0;
                }
            }
            let mut k = 30.0;
            while k < ROAD - 30.0 {
                pen.rect(x - 1.5, y + k, 3.0, 16.0, lane);
                k += 34.0;
            }
            // crosswalks at the intersection
            for i in 0..5 {
                let o = -12.0 + i as f32 * 6.0;
                pen.rect(x + o, y + 6.0, 3.5, 12.0, zebra);
                pen.rect(x + 6.0, y + o, 12.0, 3.5, zebra);
            }
            // manhole + streetlight with a warm pool of light
            pen.circ(x + ROAD * 0.5, y + 8.0, 4.0, c(0x1a1c1f));
            let (lx, ly) = (x + 26.0, y + 26.0);
            pen.circ(lx, ly, 46.0, Color::new(1.0, 0.85, 0.5, 0.05));
            pen.circ(lx, ly, 26.0, Color::new(1.0, 0.85, 0.5, 0.05));
            pen.circ(lx, ly, 3.0, c(0x777f88));
            pen.circ(lx, ly, 1.8, c(0xfff0c0));
        }
    }
    // the city's climate over the ground
    let tint = BIOMES[biome()].tint;
    if tint.a > 0.0 {
        pen.rect(0.0, 0.0, WW, WH, tint);
    }
    for d in decor {
        if d.x < w.x - 30.0 || d.x > w.x + w.w + 30.0 || d.y < w.y - 30.0 || d.y > w.y + w.h + 30.0 {
            continue;
        }
        let p = v.pen(d.x, d.y).rot(d.a);
        match d.k {
            0 => draw_car(&p, d.c),
            1 => {
                p.rect(-10.0, -6.0, 20.0, 12.0, c(0x2f5a3a));
                p.rect(-10.0, -6.0, 20.0, 3.0, c(0x3f7a4a));
                p.circ(14.0, 2.0, 4.0, c(0x1a1a1a));
            }
            _ => {
                p.circ(0.0, 0.0, 3.5, c(0xd04030));
                p.circ(0.0, 0.0, 1.5, c(0xf07060));
            }
        }
    }
    for car in traffic(v, t) {
        if car.2 > 50.0 {
            let p = v.pen(car.0, car.1);
            p.rect(-30.0, -9.0, 64.0, 22.0, rgba(BLACK, 0.35));
            p.roof(-32.0, -11.0, 64.0, 22.0, car.3);
            for k in 0..4 {
                p.rect(-26.0 + k as f32 * 14.0, -7.0, 10.0, 14.0, darken(car.3, 0.25));
            }
        } else {
            draw_car(&v.pen(car.0, car.1).rot(car.2), car.3);
        }
    }
    if v.z > 1.1 {
        draw_peds(v, t);
    }
    pen.rect_l(-6.0, -6.0, WW + 12.0, WH + 12.0, 12.0, c(0x0c0e10));
}

/// A storefront seen from above: lot, roof, awning on the street side, sign, and per-business props.
/// `owner` is the owning gang's color (None = for sale).
pub fn draw_front(p: &Pen, k: u8, owner: Option<Color>, t: f32) {
    let s = 76.0;
    let h = s / 2.0;
    let pal: [(u32, u32, u32); 10] = [
        (0x4a5a6a, 0x3aa0ff, 0xbfe3ff), // laundromat
        (0x5a4a3a, 0xff9a2a, 0xffe08a), // taco
        (0x5a4a55, 0xff6ab8, 0xffd0ea), // nails
        (0x3f5560, 0x29c6ff, 0xd8f6ff), // car wash
        (0x5a3e36, 0xe03a2a, 0xfff2d8), // pizza
        (0x5a4a30, 0xffa030, 0xffe0a0), // tanning
        (0x2e2a45, 0x8a5aff, 0xff4df0), // arcade
        (0x221d30, 0xb04dff, 0x4dfff0), // nightclub
        (0x3d4652, 0x7f8fa0, 0xe8eef5), // real estate
        (0x4a3a1e, 0xffc63d, 0xfff0b0), // casino
    ];
    let (roof, awn, glow) = (c(pal[k as usize].0), c(pal[k as usize].1), c(pal[k as usize].2));
    let lod = p.s > 1.3;
    // lot apron + parking
    p.rect(-h - 16.0, -h - 10.0, s + 32.0, s + 34.0, c(0x2c2f33));
    for i in 0..5 {
        p.line(-h - 10.0 + i as f32 * 22.0, h + 8.0, -h - 10.0 + i as f32 * 22.0, h + 22.0, 1.2, Color::new(0.9, 0.9, 0.8, 0.35));
    }
    p.rect(-h + 7.0, -h + 9.0, s, s, rgba(BLACK, 0.45));
    p.roof(-h, -h, s, s - 8.0, roof);
    // awning on the street side
    let stripes = 8;
    for i in 0..stripes {
        let col = if i % 2 == 0 { awn } else { lighten(awn, 0.55) };
        p.rect(-h + i as f32 * s / stripes as f32, h - 12.0, s / stripes as f32, 10.0, col);
    }
    p.rect(-h, h - 2.0, s, 2.0, darken(awn, 0.4));
    // sign plate with a glowing bar
    p.rect(-20.0, h - 24.0, 40.0, 10.0, c(0x15171a));
    let on = 0.6 + 0.4 * (t * 3.0 + k as f32).sin().abs();
    p.rect(-17.0, h - 22.0, 34.0, 6.0, rgba(glow, on));
    match k {
        0 => {
            for i in 0..3 {
                p.circ(-22.0 + i as f32 * 22.0, -14.0, 7.0, c(0x8a929c));
                p.circ(-22.0 + i as f32 * 22.0, -14.0, 4.5, c(0x2a2e33));
                if lod {
                    p.circ(-22.0 + i as f32 * 22.0 + (t * 4.0 + i as f32).cos() * 2.0, -14.0 + (t * 4.0).sin() * 2.0, 1.5, c(0xbfe3ff));
                }
            }
            p.rect(-28.0, 4.0, 18.0, 10.0, c(0x6b727c));
        }
        1 => {
            // food truck + picnic tables + string lights
            p.rect(-30.0, -24.0, 40.0, 20.0, c(0xf2f2ea));
            p.rect(-30.0, -24.0, 40.0, 4.0, awn);
            p.rect(4.0, -22.0, 8.0, 16.0, c(0x3a6ea5));
            for i in 0..2 {
                p.rect(-26.0 + i as f32 * 26.0, 4.0, 18.0, 10.0, c(0x7a5a3a));
            }
            for i in 0..8 {
                let col = [c(0xff4d4d), c(0xffd84a), c(0x4dff88), c(0x4dc3ff)][i % 4];
                p.circ(-32.0 + i as f32 * 9.0, -1.0 + (i as f32 * 1.3).sin() * 2.0, 1.6, rgba(col, 0.5 + 0.5 * ((t * 2.0 + i as f32).sin() > 0.0) as i32 as f32));
            }
        }
        2 => {
            p.rect(-26.0, -24.0, 16.0, 12.0, c(0x8a929c));
            p.fan(18.0, -14.0, 8.0, t);
            p.rect(-28.0, 2.0, 56.0, 6.0, rgba(awn, 0.35));
        }
        3 => {
            // drive-through tunnel with brushes and a car inside
            p.rect(-h + 6.0, -18.0, s - 12.0, 26.0, c(0x1d2a33));
            draw_car(&p.at(-4.0 + ((t * 18.0) % 50.0) - 20.0, -5.0), c(0xcc3333));
            for i in 0..3 {
                let x = -20.0 + i as f32 * 20.0;
                p.circ(x, -18.0, 5.0, c(0x29c6ff));
                p.circ(x, 8.0, 5.0, c(0x29c6ff));
                if lod {
                    p.line(x - 4.0, -18.0 + (t * 9.0 + i as f32).sin() * 3.0, x + 4.0, -18.0 - (t * 9.0).sin() * 3.0, 1.0, WHITE);
                }
            }
            p.ell(0.0, h + 14.0, 30.0, 6.0, Color::new(0.5, 0.8, 1.0, 0.18));
        }
        4 => {
            p.rect(14.0, -26.0, 12.0, 12.0, c(0x6b4a30));
            p.circ(20.0, -20.0, 4.0, c(0x2a1a10));
            if blink(t, 0.7, 0.0) {
                p.circ(20.0 + (t * 3.0).sin() * 2.0, -28.0, 5.0, Color::new(0.8, 0.8, 0.8, 0.25));
            }
            for i in 0..4 {
                for j in 0..2 {
                    if (i + j) % 2 == 0 {
                        p.rect(-28.0 + i as f32 * 8.0, -24.0 + j as f32 * 8.0, 8.0, 8.0, rgba(WHITE, 0.25));
                    }
                }
            }
        }
        5 => {
            for i in 0..3 {
                p.rect(-26.0 + i as f32 * 18.0, -22.0, 12.0, 22.0, rgba(c(0xffa030), 0.35 + 0.25 * (t * 1.5 + i as f32).sin().abs()));
            }
        }
        6 => {
            let n = 16;
            for i in 0..n {
                let col = [c(0xff4df0), c(0x4dfff0), c(0xffe04d), c(0x8a5aff)][(i + (t * 6.0) as usize) % 4];
                let a = i as f32 / n as f32;
                p.circ(-h + 4.0 + a * (s - 8.0), -h + 4.0, 2.0, col);
                p.circ(-h + 4.0 + a * (s - 8.0), h - 16.0, 2.0, col);
            }
            p.rect(-20.0, -20.0, 40.0, 20.0, c(0x1a1630));
            p.rect(-16.0, -16.0, 10.0, 12.0, rgba(c(0x4dfff0), 0.5));
            p.rect(6.0, -16.0, 10.0, 12.0, rgba(c(0xff4df0), 0.5));
        }
        7 => {
            // rotating spotlights, neon roof edge, line of people outside
            for i in 0..2 {
                let a = t * 0.9 + i as f32 * 3.14;
                let (sx, sy) = (-14.0 + i as f32 * 28.0, -14.0);
                p.tri((sx, sy), (sx + (a - 0.12).cos() * 90.0, sy + (a - 0.12).sin() * 90.0), (sx + (a + 0.12).cos() * 90.0, sy + (a + 0.12).sin() * 90.0), Color::new(0.7, 0.4, 1.0, 0.10));
                p.circ(sx, sy, 4.0, c(0xdedede));
            }
            p.rect_l(-h + 2.0, -h + 2.0, s - 4.0, s - 12.0, 2.0, rgba(c(0xb04dff), 0.6 + 0.4 * (t * 4.0).sin().abs()));
            for i in 0..7 {
                let x = -h - 8.0 + i as f32 * 9.0;
                p.circ(x, h + 6.0, 3.0, [c(0x1b1b1f), c(0x3a2a4a), c(0x6a2a3a)][i % 3]);
                if lod {
                    p.circ(x, h + 5.0, 1.6, c(0xd9a77a));
                }
            }
        }
        8 => {
            for i in 0..3 {
                for j in 0..2 {
                    p.rect(-28.0 + i as f32 * 20.0, -26.0 + j as f32 * 16.0, 16.0, 12.0, Color::new(0.6, 0.8, 1.0, 0.25));
                }
            }
            p.rect(h + 2.0, -10.0, 3.0, 22.0, c(0x9aa1a8));
            p.rect(h - 6.0, -14.0, 16.0, 10.0, c(0xd03030));
        }
        _ => {
            // casino: marquee bulbs chase around a gold roof, fountain out front
            let n = 24;
            for i in 0..n {
                let on = (i + (t * 10.0) as usize) % 3 == 0;
                let a = i as f32 / n as f32;
                let col = if on { c(0xfff0b0) } else { c(0x8a6a20) };
                p.circ(-h + 3.0 + a * (s - 6.0), -h + 3.0, 1.8, col);
                p.circ(-h + 3.0 + a * (s - 6.0), h - 14.0, 1.8, col);
            }
            p.rect(-16.0, -22.0, 32.0, 20.0, c(0xb08a2a));
            p.circ(0.0, -12.0, 7.0, c(0xffd84a));
            p.circ(-h - 8.0, h + 14.0, 8.0, c(0x2f5a8a));
            p.circ(-h - 8.0, h + 14.0, 3.0 + (t * 4.0).sin().abs() * 2.0, c(0xbfe3ff));
        }
    }
    if lod {
        // close-up details: roof seams, vents, door, a dumpster
        for i in 1..4 {
            p.line(-h, -h + i as f32 * 17.0, h, -h + i as f32 * 17.0, 0.6, rgba(BLACK, 0.18));
        }
        p.rect(-4.0, h - 2.0, 8.0, 3.0, c(0x15171a));
        p.rect(h - 4.0, -h + 4.0, 10.0, 6.0, c(0x2f5a3a));
        p.rect(-h + 4.0, -h + 4.0, 5.0, 5.0, c(0x8a929c));
    }
    match owner {
        Some(oc) => {
            p.rect(-h, -h - 3.0, s, 3.0, oc);
        }
        None => {
            // boarded up with a FOR SALE board
            p.rect(-h, -h, s, s - 8.0, rgba(BLACK, 0.45));
            p.line(-h, -h, h, h - 8.0, 2.0, c(0x7a5a3a));
            p.line(h, -h, -h, h - 8.0, 2.0, c(0x7a5a3a));
            p.rect(-14.0, -10.0, 28.0, 14.0, c(0xf0f0e8));
            p.rect(-12.0, -8.0, 24.0, 4.0, c(0xd03030));
            p.rect(-10.0, -2.0, 20.0, 2.0, c(0x333333));
        }
    }
}

pub fn draw_jet(p: &Pen, col: Color) {
    p.ell(4.0, 6.0, 22.0, 5.0, rgba(BLACK, 0.3));
    p.ell(0.0, 0.0, 22.0, 4.5, c(0xe8ecf0));
    p.tri((-4.0, 0.0), (6.0, -22.0), (10.0, -22.0), c(0xcfd6dc));
    p.tri((-4.0, 0.0), (6.0, 22.0), (10.0, 22.0), c(0xcfd6dc));
    p.tri((-18.0, 0.0), (-22.0, -9.0), (-16.0, -9.0), c(0xcfd6dc));
    p.tri((-18.0, 0.0), (-22.0, 9.0), (-16.0, 9.0), c(0xcfd6dc));
    p.rect(-12.0, -1.0, 20.0, 2.0, col);
    p.circ(16.0, 0.0, 2.5, c(0x2a3c5a));
}

pub fn draw_airstrip(p: &Pen, fc: Color, t: f32) {
    let h = 65.0;
    p.rect(-h, -h, 130.0, 130.0, c(0x2a2d30));
    // runway
    p.rect(-h, -22.0, 130.0, 44.0, c(0x1e2023));
    let mut k = -h + 6.0;
    while k < h - 10.0 {
        p.rect(k, -1.5, 10.0, 3.0, Color::new(1.0, 1.0, 1.0, 0.7));
        k += 18.0;
    }
    for i in 0..4 {
        p.rect(-h + 4.0, -18.0 + i as f32 * 10.0, 10.0, 4.0, Color::new(1.0, 1.0, 1.0, 0.6));
    }
    for i in 0..9 {
        let x = -h + 4.0 + i as f32 * 15.5;
        let on = ((t * 4.0 - i as f32 * 0.4) % 3.0) < 0.6;
        let col = if on { c(0xfff0a0) } else { c(0x5a5040) };
        p.circ(x, -24.0, 1.8, col);
        p.circ(x, 24.0, 1.8, col);
    }
    // hangar + tower
    p.rect(-h + 10.0, 32.0, 62.0, 30.0, rgba(BLACK, 0.4));
    p.roof(-h + 6.0, 30.0, 62.0, 28.0, c(0x5a616a));
    for i in 0..6 {
        p.line(-h + 6.0 + i as f32 * 10.0 + 5.0, 30.0, -h + 6.0 + i as f32 * 10.0 + 5.0, 58.0, 1.0, rgba(BLACK, 0.25));
    }
    p.rect(20.0, 34.0, 18.0, 18.0, c(0x3d4249));
    p.circ(29.0, 43.0, 7.0, Color::new(0.5, 0.8, 1.0, 0.55));
    p.rect(-h, -h, 130.0, 4.0, fc);
    // windsock
    p.line(48.0, -50.0, 48.0, -36.0, 1.5, c(0x9aa1a8));
    p.tri((48.0, -50.0), (60.0 + (t * 2.0).sin() * 2.0, -47.0), (48.0, -44.0), c(0xff7a30));
    draw_jet(&p.at(-30.0, -44.0), fc);
}

pub fn draw_port(p: &Pen, fc: Color, t: f32) {
    let h = 70.0;
    p.rect(-h, -h, 140.0, 140.0, c(0x34383d));
    // water side with a docked ship
    p.rect(-h, -h, 140.0, 40.0, c(0x1d3a55));
    for i in 0..6 {
        let x = -h + ((i as f32 * 27.0 + t * 8.0) % 140.0);
        p.line(x, -h + 8.0 + (i % 3) as f32 * 10.0, x + 8.0, -h + 8.0 + (i % 3) as f32 * 10.0, 1.0, Color::new(0.7, 0.85, 1.0, 0.25));
    }
    p.rect(-h + 10.0, -h + 6.0, 110.0, 26.0, c(0x2a2e33));
    p.tri((-h + 120.0, -h + 6.0), (-h + 134.0, -h + 19.0), (-h + 120.0, -h + 32.0), c(0x2a2e33));
    let cols = [c(0xc0392b), c(0x2e86c1), c(0xf39c12), c(0x27ae60), c(0x8e44ad), c(0xd0d3d4)];
    for i in 0..9 {
        p.rect(-h + 16.0 + i as f32 * 11.0, -h + 10.0, 10.0, 18.0, cols[i % 6]);
    }
    p.rect(-h, -h + 40.0, 140.0, 4.0, c(0x9aa1a8));
    // gantry crane moving along the quay
    let cx = -30.0 + (t * 0.4).sin() * 40.0;
    p.rect(cx - 2.0, -h + 4.0, 4.0, 52.0, c(0xffc63d));
    p.rect(cx - 14.0, -h + 40.0, 28.0, 6.0, c(0xffc63d));
    // container stacks in the yard
    for r in 0..3 {
        for k in 0..6 {
            let col = cols[(r * 6 + k * 5) % 6];
            p.rect(-h + 10.0 + k as f32 * 21.0, -10.0 + r as f32 * 24.0, 18.0, 20.0, darken(col, 0.15));
            p.rect(-h + 10.0 + k as f32 * 21.0, -10.0 + r as f32 * 24.0, 18.0, 3.0, lighten(col, 0.2));
            if p.s > 1.3 {
                for l in 1..4 {
                    p.line(-h + 10.0 + k as f32 * 21.0 + l as f32 * 4.5, -10.0 + r as f32 * 24.0, -h + 10.0 + k as f32 * 21.0 + l as f32 * 4.5, 10.0 + r as f32 * 24.0, 0.6, rgba(BLACK, 0.3));
                }
            }
        }
    }
    p.rect(-h, h - 4.0, 140.0, 4.0, fc);
}

/// Trees planted along the sidewalk edge of some blocks.
fn draw_street_trees(p: &Pen, bx: i32, by: i32) {
    if hsh(bx, by, 7000) > 0.55 || near_home(bx as f32 * ROAD + ROAD / 2.0, by as f32 * ROAD + ROAD / 2.0) {
        return;
    }
    let (x0, y0) = (bx as f32 * ROAD, by as f32 * ROAD);
    let mut k = 70.0;
    while k < ROAD - 60.0 {
        for (i, (tx, ty)) in [(x0 + k, y0 + 28.0), (x0 + 28.0, y0 + k)].iter().enumerate() {
            if hsh(bx * 3 + i as i32, by, k as u32) < 0.6 {
                let r = 9.0 + hsh(bx, by * 5 + i as i32, k as u32) * 4.0;
                if biome() != 0 {
                    draw_biome_plant(p, *tx, *ty, r, k + i as f32);
                    continue;
                }
                p.circ(tx + 4.0, ty + 5.0, r, rgba(BLACK, 0.32));
                p.circ(*tx, *ty, r, c(0x1f4a26));
                p.circ(tx - r * 0.3, ty - r * 0.3, r * 0.55, c(0x2f6a36));
                if p.s > 1.25 {
                    for j in 0..5 {
                        let a = j as f32 * 1.26 + k;
                        p.circ(tx + a.cos() * r * 0.55, ty + a.sin() * r * 0.55, r * 0.28, c(0x3a7a40));
                    }
                }
            }
        }
        k += 85.0;
    }
}

/// The city's own trees: cacti in the desert, snowy pines up north, palms by the river.
fn draw_biome_plant(p: &Pen, x: f32, y: f32, r: f32, seed: f32) {
    p.circ(x + 4.0, y + 5.0, r, rgba(BLACK, 0.3));
    match biome() {
        1 => {
            // saguaro-ish cactus from above plus a sand ring
            p.circ(x, y, r + 4.0, c(0xc9a66b));
            p.rect(x - 3.5, y - r, 7.0, r * 2.0, c(0x3f7a3a));
            p.rect(x - r * 0.8, y - 2.5, r * 0.8, 5.0, c(0x4a8a42));
            p.rect(x, y + 2.0, r * 0.7, 5.0, c(0x4a8a42));
            p.circ(x, y, 3.0, c(0x6aa85a));
        }
        2 => {
            // pine with snow on it
            for k in 0..3 {
                let rr = r * (1.0 - k as f32 * 0.28);
                p.circ(x, y, rr, if k % 2 == 0 { c(0x1d3d2a) } else { c(0x24503a) });
            }
            for j in 0..4 {
                let a = j as f32 * 1.57 + seed;
                p.circ(x + a.cos() * r * 0.5, y + a.sin() * r * 0.5, r * 0.3, c(0xeef4fa));
            }
            p.circ(x, y, 2.5, c(0xffffff));
        }
        _ => {
            // palm: fronds radiating out
            for j in 0..7 {
                let a = j as f32 * 0.9 + seed;
                p.line(x, y, x + a.cos() * (r + 6.0), y + a.sin() * (r + 6.0), 4.0, c(0x2f8a3a));
                p.circ(x + a.cos() * (r + 5.0), y + a.sin() * (r + 5.0), 3.0, c(0x3fa048));
            }
            p.circ(x, y, 4.0, c(0x7a5a30));
        }
    }
}

/// Ground cover per city on the far edges of a block: snow banks, sand drifts, puddles and ferns.
fn draw_biome_props(p: &Pen, bx: i32, by: i32) {
    let b = biome();
    if b == 0 {
        return;
    }
    let (x0, y0) = (bx as f32 * ROAD, by as f32 * ROAD);
    for k in 0..4u32 {
        let h = hsh(bx, by, 7700 + k);
        if h > 0.7 {
            continue;
        }
        let along = 60.0 + hsh(bx, by, 7800 + k) * (ROAD - 120.0);
        let (x, y) = if k % 2 == 0 { (x0 + along, y0 + ROAD - 30.0) } else { (x0 + ROAD - 30.0, y0 + along) };
        let w = 30.0 + h * 40.0;
        match b {
            1 => {
                p.ell(x, y, w, w * 0.35, Color::new(0.85, 0.68, 0.42, 0.55));
                p.ell(x + 6.0, y - 3.0, w * 0.6, w * 0.18, Color::new(0.95, 0.8, 0.55, 0.5));
                if k == 0 {
                    // tumbleweed
                    p.circ_l(x - w * 0.6, y + 4.0, 6.0, 1.5, c(0x8a6a3a));
                }
            }
            2 => {
                p.ell(x, y, w, w * 0.4, Color::new(0.93, 0.96, 1.0, 0.85));
                p.ell(x + 4.0, y - 3.0, w * 0.7, w * 0.25, c(0xffffff));
            }
            _ => {
                p.ell(x, y, w * 0.8, w * 0.3, Color::new(0.2, 0.35, 0.3, 0.6));
                for j in 0..4 {
                    let a = j as f32 * 1.6 + h * 9.0;
                    p.line(x + a.cos() * 6.0, y, x + a.cos() * 16.0, y + a.sin() * 10.0, 3.0, c(0x2f7a3a));
                }
            }
        }
    }
}

/// Extra close-up detail: road cracks, patches, oil stains, litter, storm drains, sidewalk slabs, graffiti.
fn draw_block_detail(p: &Pen, bx: i32, by: i32, t: f32) {
    let (x0, y0) = (bx as f32 * ROAD, by as f32 * ROAD);
    let h = |k: u32| hsh(bx, by, 9000 + k);
    // sidewalk slab joints
    let mut k = 22.0;
    while k < ROAD - 22.0 {
        p.line(x0 + k, y0 + 22.0, x0 + k, y0 + 34.0, 0.5, rgba(BLACK, 0.25));
        p.line(x0 + 22.0, y0 + k, x0 + 34.0, y0 + k, 0.5, rgba(BLACK, 0.25));
        k += 18.0;
    }
    // road cracks and patches
    for i in 0..4 {
        let (cx, cy) = (x0 + 30.0 + h(i) * (ROAD - 60.0), y0 + 6.0 + h(10 + i) * 10.0);
        let mut px = cx;
        let mut py = cy;
        for j in 0..4 {
            let nx = px + 6.0 + h(20 + i * 4 + j) * 8.0;
            let ny = py + (h(40 + i * 4 + j) - 0.5) * 8.0;
            p.line(px, py, nx, ny, 0.7, rgba(BLACK, 0.45));
            px = nx;
            py = ny;
        }
        p.rect(x0 + 6.0 + h(60 + i) * 8.0, y0 + 40.0 + h(70 + i) * (ROAD - 80.0), 10.0, 16.0, c(0x26292d));
        p.ell(x0 + 40.0 + h(80 + i) * (ROAD - 80.0), y0 - 6.0 + h(90 + i) * 12.0, 6.0 + h(95 + i) * 5.0, 3.0, rgba(BLACK, 0.35));
    }
    // litter and storm drains
    for i in 0..6 {
        let (lx, ly) = (x0 + 24.0 + h(100 + i) * (ROAD - 48.0), y0 + 24.0 + h(110 + i) * 8.0);
        p.rect(lx, ly, 2.5, 1.5, [c(0xdedede), c(0xd04030), c(0x3a8a3a)][i as usize % 3]);
    }
    p.rect(x0 + ROAD * 0.3, y0 + 19.0, 10.0, 3.0, c(0x15171a));
    for i in 0..4 {
        p.line(x0 + ROAD * 0.3 + 1.0 + i as f32 * 2.5, y0 + 19.0, x0 + ROAD * 0.3 + 1.0 + i as f32 * 2.5, y0 + 22.0, 0.5, c(0x55595e));
    }
    // graffiti tag on the curb
    if h(200) < 0.4 {
        let col = [c(0xff4df0), c(0x4dfff0), c(0xffe04d), c(0x8dff5a)][(h(201) * 3.99) as usize];
        let gx = x0 + 60.0 + h(202) * 200.0;
        for j in 0..6 {
            let a = j as f32 * 1.1 + h(203) * 6.0;
            p.line(gx + j as f32 * 3.0, y0 + 26.0 + a.sin() * 2.0, gx + j as f32 * 3.0 + 3.0, y0 + 26.0 + (a + 1.0).sin() * 2.0, 1.0, rgba(col, 0.7));
        }
    }
    // steam from a manhole
    let (mx, my) = (x0 + ROAD * 0.5, y0 + 8.0);
    p.circ(mx, my, 4.0, c(0x2a2c2f));
    p.circ_l(mx, my, 4.0, 0.6, c(0x55595e));
    if h(300) < 0.35 {
        for j in 0..3 {
            let k = ((t * 0.5 + j as f32 * 0.33) % 1.0) as f32;
            p.circ(mx + k * 10.0, my - k * 18.0, 3.0 + k * 6.0, Color::new(0.85, 0.85, 0.9, 0.18 * (1.0 - k)));
        }
    }
}

/// Moving traffic: (x, y, angle, color) for cars visible in the view.
pub fn traffic(v: &View, t: f32) -> Vec<(f32, f32, f32, Color)> {
    let cols = [c(0xcc3333), c(0x3366cc), c(0xdddddd), c(0x555555), c(0xdd9933), c(0x22aa66), c(0x222222), c(0xf2d230)];
    let w = v.world_rect();
    let n = (WW / ROAD) as i32;
    let mut out = vec![];
    for i in 1..n {
        let x = i as f32 * ROAD;
        if x < w.x - 40.0 || x > w.x + w.w + 40.0 {
            continue;
        }
        for k in 0..3 {
            let sp = 70.0 + hsh(i, k, 1) * 60.0;
            let dir = if k % 2 == 0 { 1.0 } else { -1.0 };
            let y = ((hsh(i, k, 2) * WH + t * sp * dir) % WH + WH) % WH;
            if y > w.y - 40.0 && y < w.y + w.h + 40.0 {
                out.push((x + dir * 7.0, y, if dir > 0.0 { 1.5708 } else { -1.5708 }, cols[(hsh(i, k, 3) * 7.99) as usize]));
            }
        }
    }
    for j in 1..n {
        let y = j as f32 * ROAD;
        if (y - RAIL_Y).abs() < 1.0 || y < w.y - 40.0 || y > w.y + w.h + 40.0 {
            continue;
        }
        for k in 0..3 {
            let sp = 70.0 + hsh(k, j, 4) * 60.0;
            let dir = if k % 2 == 0 { 1.0 } else { -1.0 };
            let x = ((hsh(k, j, 5) * WW + t * sp * dir) % WW + WW) % WW;
            if x > w.x - 40.0 && x < w.x + w.w + 40.0 {
                out.push((x, y - dir * 7.0, if dir > 0.0 { 0.0 } else { 3.14159 }, cols[(hsh(k, j, 6) * 7.99) as usize]));
            }
        }
    }
    // the train
    let tx = ((t * 160.0) % (WW + 1600.0)) - 800.0;
    if RAIL_Y > w.y - 40.0 && RAIL_Y < w.y + w.h + 40.0 {
        for k in 0..8 {
            out.push((tx - k as f32 * 70.0, RAIL_Y, 99.0, if k == 0 { c(0xe0a020) } else { c(0x6a6f76) }));
        }
    }
    out
}

/// Pedestrians walking laps of the sidewalks, only drawn when zoomed in.
fn draw_peds(v: &View, t: f32) {
    let w = v.world_rect();
    let n = (WW / ROAD) as i32;
    let bx0 = ((w.x / ROAD).floor() as i32).clamp(0, n - 1);
    let by0 = ((w.y / ROAD).floor() as i32).clamp(0, n - 1);
    let bx1 = (((w.x + w.w) / ROAD).floor() as i32).clamp(0, n - 1);
    let by1 = (((w.y + w.h) / ROAD).floor() as i32).clamp(0, n - 1);
    let per = (ROAD - 56.0) * 4.0;
    for bx in bx0..=bx1 {
        for by in by0..=by1 {
            if near_home(bx as f32 * ROAD + 200.0, by as f32 * ROAD + 200.0) {
                continue;
            }
            for k in 0..4 {
                let sp = 14.0 + hsh(bx, by, 50 + k) * 12.0;
                let d = (hsh(bx, by, 60 + k) * per + t * sp) % per;
                let side = (ROAD - 56.0);
                let (x0, y0) = (bx as f32 * ROAD + 28.0, by as f32 * ROAD + 28.0);
                let (x, y, a) = if d < side { (x0 + d, y0, 0.0) } else if d < side * 2.0 { (x0 + side, y0 + d - side, 1.57) } else if d < side * 3.0 { (x0 + side - (d - side * 2.0), y0 + side, 3.14) } else { (x0, y0 + side - (d - side * 3.0), -1.57) };
                let p = v.pen(x, y).rot(a);
                let step = (t * 8.0 + k as f32).sin() * 2.0;
                p.ell(1.0, 2.0, 4.0, 3.0, rgba(BLACK, 0.3));
                p.circ(step, -2.0, 1.4, c(0x1b1b1f));
                p.circ(-step, 2.0, 1.4, c(0x1b1b1f));
                p.ell(0.0, 0.0, 2.6, 4.0, [c(0x3a5a8a), c(0x8a3a3a), c(0x5a5a5a), c(0xb08a3a), c(0x3a7a5a)][(hsh(bx, by, 70 + k) * 4.99) as usize]);
                p.circ(0.5, 0.0, 2.2, [c(0xe8bd94), c(0x8d5a3b), c(0xc99a74)][(hsh(bx, by, 80 + k) * 2.99) as usize]);
            }
        }
    }
}

/// 0 at noon, up to ~0.5 deep at night. One day lasts 6 minutes.
pub fn darkness(t: f32) -> f32 {
    let ph = (t / 360.0 * std::f32::consts::TAU).cos(); // 1 at t=0 (day)
    ((0.15 - ph) / 1.15).clamp(0.0, 1.0) * 0.6
}
/// Night overlay plus glowing lights: streetlights, headlights, building windows and neon.
pub fn draw_lighting(v: &View, t: f32, dark: f32, lights: &[(f32, f32, f32, Color)], glow: &Texture2D) {
    let blob = |sx: f32, sy: f32, r: f32, col: Color| {
        draw_texture_ex(glow, sx - r, sy - r, col, DrawTextureParams { dest_size: Some(vec2(r * 2.0, r * 2.0)), ..Default::default() });
    };
    if dark < 0.01 {
        return;
    }
    let (sw, sh) = (v.sw, v.sh);
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.02, 0.03, 0.09, dark));
    let k = (dark / 0.5).min(1.0);
    let w = v.world_rect();
    let n = (WW / ROAD) as i32;
    // streetlights at every corner
    let bx0 = ((w.x / ROAD).floor() as i32).clamp(0, n - 1);
    let by0 = ((w.y / ROAD).floor() as i32).clamp(0, n - 1);
    let bx1 = (((w.x + w.w) / ROAD).floor() as i32 + 1).clamp(0, n);
    let by1 = (((w.y + w.h) / ROAD).floor() as i32 + 1).clamp(0, n);
    for bx in bx0..=bx1 {
        for by in by0..=by1 {
            let (lx, ly) = (bx as f32 * ROAD + 26.0, by as f32 * ROAD + 26.0);
            let (sx, sy) = v.w2s(lx, ly);
            blob(sx, sy, 95.0 * v.z, Color::new(1.0, 0.82, 0.5, 0.42 * k));
        }
    }
    // headlights
    for car in traffic(v, t) {
        if car.2 > 50.0 {
            continue;
        }
        let p = v.pen(car.0, car.1).rot(car.2);
        p.tri((16.0, -5.0), (80.0, -26.0), (80.0, 18.0), Color::new(1.0, 0.95, 0.75, 0.10 * k));
        p.circ(16.0, -5.0, 4.0, Color::new(1.0, 0.95, 0.8, 0.5 * k));
        p.circ(16.0, 5.0, 4.0, Color::new(1.0, 0.95, 0.8, 0.5 * k));
        p.circ(-16.0, 0.0, 6.0, Color::new(1.0, 0.1, 0.1, 0.25 * k));
    }
    for &(x, y, r, col) in lights {
        let (sx, sy) = v.w2s(x, y);
        let fl = 0.9 + 0.1 * (t * 3.0 + x).sin();
        blob(sx, sy, r * v.z, rgba(col, 0.5 * k * fl));
    }
}

/// Radial vignette baked into a texture once.
pub fn make_vignette() -> Texture2D {
    let n = 128u16;
    let mut img = Image::gen_image_color(n, n, Color::new(0.0, 0.0, 0.0, 0.0));
    for y in 0..n {
        for x in 0..n {
            let dx = x as f32 / n as f32 - 0.5;
            let dy = y as f32 / n as f32 - 0.5;
            let d = (dx * dx + dy * dy).sqrt() / 0.707;
            let a = ((d - 0.55) / 0.45).clamp(0.0, 1.0).powf(1.6) * 0.55;
            img.set_pixel(x as u32, y as u32, Color::new(0.0, 0.0, 0.03, a));
        }
    }
    let t = Texture2D::from_image(&img);
    t.set_filter(FilterMode::Linear);
    t
}

/// Fine grain overlay for asphalt and concrete.
pub fn make_grain() -> Texture2D {
    let n = 128u16;
    let mut img = Image::gen_image_color(n, n, Color::new(0.0, 0.0, 0.0, 0.0));
    for y in 0..n {
        for x in 0..n {
            let v = hsh(x as i32, y as i32, 77);
            let (col, a) = if v < 0.5 { (0.0, (0.5 - v) * 0.22) } else { (1.0, (v - 0.5) * 0.05) };
            img.set_pixel(x as u32, y as u32, Color::new(col, col, col, a));
        }
    }
    let t = Texture2D::from_image(&img);
    t.set_filter(FilterMode::Nearest);
    t
}

/// Soft round light falloff, tinted per light.
pub fn make_glow() -> Texture2D {
    let n = 64u16;
    let mut img = Image::gen_image_color(n, n, Color::new(1.0, 1.0, 1.0, 0.0));
    for y in 0..n {
        for x in 0..n {
            let dx = (x as f32 + 0.5) / n as f32 - 0.5;
            let dy = (y as f32 + 0.5) / n as f32 - 0.5;
            let d = (dx * dx + dy * dy).sqrt() * 2.0;
            let a = (1.0 - d).clamp(0.0, 1.0).powf(2.2);
            img.set_pixel(x as u32, y as u32, Color::new(1.0, 1.0, 1.0, a));
        }
    }
    let t = Texture2D::from_image(&img);
    t.set_filter(FilterMode::Linear);
    t
}

/// Prestige purchases shown next to your Compound.
pub fn draw_lux(p: &Pen, i: u8, fc: Color, t: f32) {
    let gold = c(0xffcf4a);
    match i {
        0 => {
            // penthouse tower roof with a rooftop pool
            p.rect(-35.0, -35.0, 70.0, 70.0, c(0x2a2f38));
            p.rect(-30.0, -30.0, 60.0, 60.0, c(0x3c4454));
            p.rect(-22.0, -20.0, 30.0, 18.0, c(0x2fb6e8));
            p.rect(-22.0, -20.0, 30.0, 3.0, rgba(WHITE, 0.5 + 0.3 * (t * 2.0).sin()));
            p.circ(18.0, 18.0, 6.0, c(0x2f6a36));
            p.rect_l(-35.0, -35.0, 70.0, 70.0, 2.0, gold);
        }
        1 => {
            // superyacht in a slip
            p.rect(-40.0, -26.0, 80.0, 52.0, c(0x1d4a6a));
            p.ell(0.0, 0.0, 34.0, 12.0, WHITE);
            p.ell(-4.0, 0.0, 20.0, 7.0, c(0xd8dde2));
            p.rect(-8.0, -4.0, 14.0, 8.0, c(0x1b1e22));
            p.line(-34.0, 0.0, -40.0, 0.0, 2.0, rgba(WHITE, 0.4));
        }
        2 => {
            p.rect(-40.0, -30.0, 80.0, 60.0, c(0x30343a));
            draw_jet(&p.at(-10.0, -8.0).rot(0.2), fc);
            draw_jet(&p.at(14.0, 12.0).rot(0.2), gold);
        }
        3 => {
            // casino resort: gold dome, neon ring, fountains
            p.rect(-36.0, -36.0, 72.0, 72.0, c(0x3a2030));
            p.circ(0.0, 0.0, 26.0, gold);
            p.circ(0.0, 0.0, 18.0, c(0xffe9a0));
            let pulse = 0.5 + 0.5 * (t * 3.0).sin();
            p.circ_l(0.0, 0.0, 31.0, 3.0, Color::new(1.0, 0.3, 0.8, 0.5 + 0.5 * pulse));
            for k in 0..4 {
                let a = k as f32 * 1.5708 + 0.785;
                p.circ(a.cos() * 30.0, a.sin() * 30.0, 4.0, c(0x4dc3ff));
            }
        }
        4 => {
            // a capitol-style dome with columns
            p.rect(-34.0, -30.0, 68.0, 60.0, c(0xd8d4c8));
            p.circ(0.0, -6.0, 18.0, c(0xeae6da));
            p.circ(0.0, -6.0, 6.0, c(0xb8b4a8));
            for k in 0..7 {
                p.rect(-30.0 + k as f32 * 10.0, 16.0, 4.0, 12.0, c(0xffffff));
            }
            p.rect(-34.0, -30.0, 68.0, 3.0, fc);
        }
        5 => {
            // private army barracks with parked armour
            p.rect(-38.0, -32.0, 76.0, 64.0, c(0x3a4030));
            for k in 0..2 {
                let y = -16.0 + k as f32 * 30.0;
                p.rect(-28.0, y - 7.0, 30.0, 14.0, c(0x5a6a3a));
                p.circ(-13.0, y, 6.0, c(0x4a5a2a));
                p.rect(-13.0, y - 1.5, 22.0, 3.0, c(0x2a3020));
            }
            p.rect(10.0, -28.0, 24.0, 56.0, c(0x4a4f58));
            p.rect_l(-38.0, -32.0, 76.0, 64.0, 2.0, fc);
        }
        6 => {
            // offshore bank: columns and a vault door
            p.rect(-34.0, -34.0, 68.0, 68.0, c(0xcfd6dc));
            for k in 0..5 {
                p.rect(-28.0 + k as f32 * 13.0, 18.0, 6.0, 14.0, WHITE);
            }
            p.circ(0.0, -4.0, 16.0, c(0x8e97a1));
            let r = p.at(0.0, -4.0).rot(t * 0.3);
            for k in 0..3 {
                let a = k as f32 * 2.094;
                r.line(0.0, 0.0, a.cos() * 13.0, a.sin() * 13.0, 2.0, c(0x4a525c));
            }
            p.circ(0.0, -4.0, 4.0, gold);
        }
        7 => {
            // satellite uplink dish
            p.rect(-32.0, -32.0, 64.0, 64.0, c(0x2a2e33));
            let r = p.rot(t * 0.2);
            r.ell(0.0, 0.0, 26.0, 18.0, c(0xe6eaee));
            r.ell(0.0, 0.0, 18.0, 12.0, c(0xc8ced6));
            r.line(0.0, 0.0, 22.0, 0.0, 2.0, c(0x6b727c));
            if (t * 2.0) as i32 % 2 == 0 {
                p.circ(0.0, 0.0, 3.0, c(0xff4040));
            }
        }
        8 => {
            // island fortress: a ring of sand and walls in a lagoon
            p.circ(0.0, 0.0, 44.0, c(0x1d6a8a));
            p.circ(0.0, 0.0, 32.0, c(0xe0c890));
            p.rect(-16.0, -16.0, 32.0, 32.0, c(0x5a626c));
            p.rect(-12.0, -12.0, 24.0, 24.0, darken(fc, 0.3));
            for k in 0..5 {
                let a = k as f32 * 1.256 + 0.3;
                p.circ(a.cos() * 26.0, a.sin() * 26.0, 5.0, c(0x2f8a3a));
            }
        }
        _ => {
            // golden statue of the Chemist on a plinth
            p.rect(-30.0, -30.0, 60.0, 60.0, c(0x3a3f44));
            p.rect(-22.0, -22.0, 44.0, 44.0, c(0x8a7a5a));
            let sh = 0.7 + 0.3 * (t * 1.5).sin();
            p.circ(0.0, 0.0, 30.0, Color::new(1.0, 0.85, 0.3, 0.15 * sh));
            p.ell(0.0, 0.0, 10.0, 14.0, gold);
            p.circ(2.0, 0.0, 8.0, c(0xffe08a));
            p.rect(9.0, 4.0, 10.0, 4.0, gold);
            p.circ(20.0, 6.0, 4.5, c(0xfff0b0));
        }
    }
}

/// v8: each playable leader seen from above (facing +x).
pub fn draw_leader_top(p: &Pen, q: &Pen, r: f32, step: f32, lk: &UnitLook, t: f32, who: usize) {
    let col = LEADERS[who].col;
    p.circ(0.0, 0.0, r + 7.0, rgba(col, 0.16 + 0.04 * (t * 3.0).sin()));
    let flash = |q: &Pen, x: f32, y: f32| {
        if lk.flash > 0.0 {
            q.circ(x, y, 4.5, c(0xfff0a0));
            q.circ(x, y, 2.0, WHITE);
        }
    };
    match who {
        1 => {
            // soldier: olive fatigues, vest, beret, rifle
            q.ell(0.0, 0.0, r * 0.8, r + 2.0, c(0x56633a));
            q.rect(-r * 0.5, -r * 0.7, r, r * 1.4, c(0x3a4428));
            q.rect(-r * 0.3, -r * 0.6, 4.0, 4.0, c(0x2a301c));
            q.rect(-r * 0.3, r * 0.2, 4.0, 4.0, c(0x2a301c));
            q.circ(3.0 + step * 2.0, -r + 1.0, 3.6, c(0x56633a));
            q.circ(4.0, r - 2.0, 3.6, c(0x56633a));
            q.rect(0.0, r - 4.5, r + 18.0, 3.5, c(0x15171a));
            q.rect(4.0, r - 6.0, 6.0, 6.0, c(0x2a2e33));
            flash(q, r + 20.0, r - 3.0);
            q.circ(1.0, 0.0, 7.0, c(0xc99a74));
            q.ell(-1.0, -1.5, 6.5, 6.0, c(0x8a2020)); // beret
            q.circ(-3.0, -4.0, 1.4, c(0xe0c040));
        }
        2 => {
            // gangster: pinstripe suit, fedora, twin pistols
            q.ell(0.0, 0.0, r * 0.8, r + 2.0, c(0x24262c));
            let mut y = -r;
            while y < r {
                q.line(-r * 0.6, y, r * 0.5, y, 0.5, c(0x5a5e68));
                y += 4.0;
            }
            q.circ(4.0, -r + 1.0, 3.4, c(0x24262c));
            q.circ(4.0, r - 1.0, 3.4, c(0x24262c));
            q.rect(5.0, -r - 1.0, r, 3.0, c(0x111111));
            q.rect(5.0, r - 2.0, r, 3.0, c(0x111111));
            flash(q, r + 7.0, if (t * 8.0).sin() > 0.0 { -r } else { r - 1.0 });
            q.circ(1.0, 0.0, 9.0, c(0x3a3026)); // hat brim
            q.circ(1.0, 0.0, 6.0, c(0x2a221a));
            q.line(-5.0, 0.0, 6.0, 0.0, 1.5, c(0xd8c070));
        }
        3 => {
            // hacker: black hoodie, neon visor, taser
            q.ell(0.0, 0.0, r * 0.8, r + 1.0, c(0x18191e));
            q.rect(-r * 0.7, -2.0, r * 0.5, 4.0, c(0x2a2d36));
            q.circ(3.0 + step * 2.0, -r + 1.0, 3.2, c(0x18191e));
            q.circ(4.0, r - 1.5, 3.2, c(0x18191e));
            q.rect(5.0, r - 3.5, r * 0.7, 3.0, c(0x2a2e33));
            q.circ(r + 3.0, r - 2.0, 2.0 + (t * 30.0).sin().abs() * 1.5, rgba(c(0x5be0ff), 0.9));
            if lk.flash > 0.0 {
                q.line(r + 3.0, r - 2.0, r + 16.0, r - 5.0 + (t * 70.0).sin() * 3.0, 1.4, c(0xbff4ff));
            }
            q.circ(0.0, 0.0, 7.5, c(0x22242a)); // hood
            q.rect(4.0, -5.0, 3.0, 10.0, c(0x5be0ff));
            q.rect(4.0, -5.0, 3.0, 10.0, rgba(WHITE, 0.25 + 0.2 * (t * 5.0).sin()));
        }
        4 => {
            // bruiser: big biker, leather vest, sledgehammer
            q.ell(0.0, 0.0, r * 0.85, r + 3.0, c(0x3a2a20));
            q.ell(0.0, 0.0, r * 0.5, r * 0.7, c(0xb07a58));
            q.circ(3.0, -r, 4.5, c(0xb07a58));
            q.circ(3.0, r, 4.5, c(0xb07a58));
            let a = if lk.swing > 0.0 { (1.0 - lk.swing / 0.25) * 2.4 - 1.7 } else { -0.5 + step * 0.1 };
            q.line(3.0, r, 3.0 + a.cos() * 28.0, r + a.sin() * 28.0, 3.0, c(0x6b4a2a));
            q.rect(-2.0 + a.cos() * 28.0, r - 5.0 + a.sin() * 28.0, 10.0, 10.0, c(0x7b848f));
            q.circ(1.0, 0.0, 8.0, c(0xb07a58));
            q.ell(-2.0, 0.0, 5.0, 7.0, c(0x6a4a30)); // ponytail/beard
            q.rect(4.0, -5.0, 3.0, 10.0, c(0x111111)); // shades
        }
        5 => {
            // tycoon: white suit, gold pistol
            q.ell(0.0, 0.0, r * 0.8, r + 1.0, c(0xf0f0f0));
            q.rect(-1.0, -2.0, r * 0.6, 4.0, c(0x202020)); // tie
            q.circ(3.0 + step * 2.0, -r + 1.0, 3.2, c(0xf0f0f0));
            q.circ(4.0, r - 1.5, 3.2, c(0xf0f0f0));
            q.rect(5.0, r - 3.0, r + 2.0, 3.0, c(0xd8b040));
            flash(q, r + 9.0, r - 1.5);
            q.circ(1.0, 0.0, 7.0, c(0xf1d0b0));
            q.ell(-2.0, 0.0, 6.5, 7.5, c(0x2a1a12)); // sleek hair
        }
        _ => {
            // the chemist: orange hazmat, bald, goggles, acid flask
            q.ell(0.0, 0.0, r * 0.8, r + 2.0, HERO_ORANGE);
            q.rect(-r * 0.6, -r - 1.0, r * 0.4, r * 2.0 + 2.0, c(0xe07410));
            q.rect(-r + 1.0, -4.0, 6.0, 8.0, c(0x2a2a2a)); // air tank
            q.circ(2.0 + step * 2.0, -r, 4.0, HERO_ORANGE);
            q.circ(r - 2.0, r * 0.6 + step, 4.0, HERO_ORANGE);
            q.rect(r - 1.0, r * 0.6 - 2.0 + step, 9.0, 4.0, c(0x7a3c00));
            q.circ(r + 9.0, r * 0.6 + step, 4.5, ACID);
            q.circ(r + 8.0, r * 0.6 + step - 1.5, 1.5, WHITE);
            q.circ(1.0, 0.0, 8.0, c(0xe8bd94)); // bald head
            q.circ(-1.0, -3.0, 3.0, Color::new(1.0, 1.0, 1.0, 0.6));
            q.rect(5.0, -6.5, 4.0, 13.0, c(0x16191c)); // goggles
            q.rect(7.0, -5.5, 2.0, 4.0, c(0x5be0ff));
            q.rect(7.0, 1.5, 2.0, 4.0, c(0x5be0ff));
        }
    }
}
