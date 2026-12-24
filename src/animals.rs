//! What moves about in the country: animals, boats, the balloon, race cars, the cable car and dust devils.
//! Everything follows from the clock, nothing is remembered between frames.
use crate::areas;
use crate::blocky::*;
use crate::defs::*;
use crate::land::{TRACK, WET, depth, floor_at, iced, open_ground};
use crate::render::*;
use macroquad::prelude::*;

const PI: f32 = std::f32::consts::PI;

#[derive(Clone, Copy, PartialEq)]
enum B {
    Deer,
    Moose,
    Sheep,
    Cow,
    Horse,
    Goat,
    Rabbit,
    Wolf,
    Fox,
    Bear,
    Penguin,
    Frog,
    Duck,
    Heron,
    Gull,
    Butterfly,
    Hen,
    Crab,
    Camel,
}
/// Who lives where: kind, middle of their range in blocks, how far they stray, how many.
const HERDS: [(B, f32, f32, f32, i32); 47] = [
    (B::Deer, 1.7, 21.9, 150.0, 4),
    (B::Deer, 3.2, 24.4, 120.0, 3),
    (B::Deer, 5.4, 19.1, 130.0, 3),
    (B::Deer, 25.3, 4.4, 150.0, 3),
    (B::Moose, 20.6, 5.7, 120.0, 1),
    (B::Moose, 8.4, 6.4, 120.0, 1),
    (B::Sheep, 17.6, 5.9, 150.0, 8),
    (B::Sheep, 14.8, 3.0, 110.0, 6),
    (B::Sheep, 12.1, 24.8, 100.0, 5),
    (B::Cow, 9.0, 25.6, 120.0, 5),
    (B::Cow, 11.9, 27.0, 110.0, 5),
    (B::Horse, 10.2, 24.4, 120.0, 4),
    (B::Horse, 25.0, 23.3, 130.0, 3),
    (B::Hen, 7.5, 24.4, 60.0, 5),
    (B::Hen, 10.3, 26.2, 50.0, 6),
    (B::Goat, 10.9, 3.9, 90.0, 4),
    (B::Goat, 22.6, 3.6, 90.0, 4),
    (B::Rabbit, 1.4, 26.6, 120.0, 5),
    (B::Rabbit, 10.4, 30.2, 130.0, 4),
    (B::Rabbit, 14.6, 26.6, 130.0, 4),
    (B::Rabbit, 2.4, 25.6, 110.0, 4),
    (B::Wolf, 7.7, 5.6, 150.0, 4),
    (B::Wolf, 2.6, 6.8, 140.0, 3),
    (B::Fox, 1.0, 25.0, 130.0, 2),
    (B::Fox, 6.4, 19.4, 130.0, 2),
    (B::Fox, 19.2, 26.0, 130.0, 2),
    (B::Bear, 29.0, 4.5, 130.0, 2),
    (B::Bear, 8.6, 5.3, 110.0, 1),
    (B::Bear, 24.3, 5.5, 110.0, 1),
    (B::Penguin, 6.15, 2.75, 55.0, 7),
    (B::Frog, 3.7, 30.2, 80.0, 6),
    (B::Frog, 25.6, 24.9, 80.0, 4),
    (B::Heron, 25.55, 24.55, 60.0, 3),
    (B::Heron, 27.2, 24.4, 60.0, 3),
    (B::Heron, 3.6, 31.3, 60.0, 2),
    (B::Duck, 21.3, 30.1, 240.0, 8),
    (B::Duck, 9.6, 27.2, 50.0, 4),
    (B::Duck, 26.4, 24.2, 110.0, 5),
    (B::Duck, 15.2, 30.3, 50.0, 4),
    (B::Gull, 31.1, 10.2, 200.0, 7),
    (B::Gull, 31.1, 17.4, 200.0, 6),
    (B::Gull, 21.0, 29.8, 200.0, 4),
    (B::Butterfly, 2.2, 27.0, 150.0, 7),
    (B::Butterfly, 11.0, 29.8, 180.0, 9),
    (B::Butterfly, 16.0, 26.0, 160.0, 7),
    (B::Crab, 30.9, 18.6, 80.0, 5),
    (B::Camel, 28.6, 25.3, 130.0, 4),
];

/// Stroll from place to place, stopping in between. Gives where, facing, stride (0 when standing) and time stood still.
fn stroll(k: i32, cx: f32, cy: f32, r: f32, t: f32, pace: f32, ok: &dyn Fn(f32, f32) -> bool) -> (f32, f32, f32, f32, f32) {
    let span = 7.0 + hsh(k, 1, 90) * 6.0;
    let at_t = t / span + hsh(k, 2, 90) * 50.0;
    let (n, f) = (at_t.floor() as i32, at_t.fract());
    let goal = |n: i32| {
        for tries in 0..3 {
            let (a, d) = (hsh(k, n, 91 + tries) * 2.0 * PI, hsh(k, n, 95 + tries).sqrt() * r);
            let p = (cx + a.cos() * d, cy + a.sin() * d);
            if ok(p.0, p.1) {
                return p;
            }
        }
        (cx, cy)
    };
    let (a, b) = (goal(n), goal(n + 1));
    let d = (b.0 - a.0).hypot(b.1 - a.1);
    // long ways take longer, but always end before it is time to go again
    let part = (d / (pace * span)).clamp(0.08, 0.85);
    let g = (f / part).min(1.0);
    let ang = (b.1 - a.1).atan2(b.0 - a.0);
    (a.0 + (b.0 - a.0) * g, a.1 + (b.1 - a.1) * g, ang, if g < 1.0 { (t * 9.0 + k as f32).sin() } else { 0.0 }, if g < 1.0 { 0.0 } else { (f - part) * span })
}

struct Look {
    len: f32,
    wide: f32,
    tall: f32,
    leg: f32,
    coat: Color,
    face: Color,
    /// how far the neck lifts the head
    neck: f32,
}
/// A four-legged animal facing +x with its feet at height 0.
fn beast(m: &mut M, t: &T, k: B, l: &Look, step: f32, graze: f32, seed: i32) {
    let dark = darken(l.coat, 0.25);
    let lw = l.wide * 0.3;
    for (i, (a, b)) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)].iter().enumerate() {
        let swing = step * if i == 0 || i == 3 { 0.5 } else { -0.5 };
        let hip = pitch(&mv(t, a * (l.len * 0.5 - lw * 0.7), b * (l.wide * 0.5 - lw * 0.6), l.leg), swing);
        m.b(&hip, 0.0, 0.0, -l.leg, lw, lw, l.leg + 1.0, if k == B::Sheep || k == B::Cow { c(0x2c2826) } else { dark });
    }
    let body = if k == B::Sheep { Mat::Studs } else { Mat::Plain };
    m.part(t, 0.0, 0.0, l.leg, l.len, l.wide, l.tall, l.coat, body);
    let nod = graze.min(1.0) * (0.75 + 0.1 * (graze * 2.0).sin());
    // neck and head hang from the shoulder and dip to the grass
    let nk = pitch(&mv(t, l.len * 0.44, 0.0, l.leg + l.tall * 0.62), -0.55 + nod * -1.5);
    m.b(&nk, 0.0, 0.0, 0.0, l.wide * 0.46, l.wide * 0.46, l.neck, l.coat);
    let hd = pitch(&mv(&nk, 0.0, 0.0, l.neck), 0.55 + nod * 0.6);
    let hs = l.wide * 0.56;
    m.b(&hd, hs * 0.35, 0.0, -hs * 0.3, hs * 1.5, hs, hs * 0.95, l.face);
    m.b(&hd, hs * 1.1, 0.0, -hs * 0.3, hs * 0.6, hs * 0.8, hs * 0.55, darken(l.face, 0.12));
    for s in [-1.0, 1.0] {
        m.b(&hd, hs * 0.55, s * hs * 0.5, hs * 0.25, hs * 0.18, 0.8, hs * 0.2, c(0x141210));
        let (ew, eh) = match k { B::Rabbit => (0.3, 1.3), B::Horse | B::Wolf | B::Fox => (0.24, 0.5), _ => (0.3, 0.3) };
        m.b(&hd, -hs * 0.2, s * hs * if k == B::Rabbit { 0.25 } else { 0.42 }, hs * 0.6, hs * ew, hs * 0.26, hs * eh, dark);
    }
    match k {
        B::Deer | B::Moose => {
            let horn = c(0xe0cca0);
            if seed % 2 == 0 || k == B::Moose {
                for s in [-1.0, 1.0] {
                    if k == B::Moose {
                        m.bar(&hd, (0.0, s * 1.6, hs * 0.6), (-1.0, s * 7.0, hs * 1.1), 1.6, horn, Mat::Plain);
                        m.b(&hd, -1.0, s * 10.0, hs * 1.0, 6.0, 6.5, 1.8, horn);
                        m.b(&hd, 2.0, s * 12.0, hs * 1.4, 1.6, 1.6, 4.0, horn);
                        m.b(&hd, -3.0, s * 12.0, hs * 1.4, 1.6, 1.6, 4.0, horn);
                    } else {
                        m.bar(&hd, (0.0, s * 1.2, hs * 0.6), (-2.0, s * 4.4, hs * 2.0), 1.0, horn, Mat::Plain);
                        m.bar(&hd, (-1.0, s * 3.0, hs * 1.4), (2.4, s * 4.4, hs * 2.2), 0.9, horn, Mat::Plain);
                    }
                }
            }
            m.b(t, -l.len * 0.52, 0.0, l.leg + l.tall * 0.6, 1.6, 2.4, 3.0, c(0xf4ecd8));
        }
        B::Cow => {
            for (a, b, w) in [(-2.0, 0.5, 8.0), (6.0, -0.5, 5.0)] {
                m.b(t, a, b, l.leg + 1.4, w, l.wide + 0.5, l.tall - 0.8, if seed % 3 == 0 { c(0x7a4a2c) } else { c(0x26262a) });
            }
            for s in [-1.0, 1.0] {
                m.b(&hd, -0.6, s * hs * 0.55, hs * 0.6, 1.4, 1.4, 3.0, c(0xe8e0c8));
            }
            m.b(&hd, hs * 1.35, 0.0, -hs * 0.24, 1.2, hs * 0.8, hs * 0.46, c(0xf0a8a0));
        }
        B::Horse => {
            m.b(&nk, -l.wide * 0.28, 0.0, 1.0, 1.8, 2.0, l.neck + 2.0, darken(l.coat, 0.5));
            let q = pitch(&mv(t, -l.len * 0.5, 0.0, l.leg + l.tall * 0.8), -0.4 + step * 0.1);
            m.b(&q, 0.0, 0.0, -9.0, 2.0, 2.4, 9.0, darken(l.coat, 0.5));
        }
        B::Goat => {
            for s in [-1.0, 1.0] {
                m.bar(&hd, (0.0, s * 1.2, hs * 0.6), (-3.0, s * 2.0, hs * 1.6), 1.0, c(0x5a5048), Mat::Plain);
            }
            m.b(&hd, hs * 0.9, 0.0, -hs * 0.8, 1.2, 1.2, 2.4, c(0xf4f0e8));
        }
        B::Wolf | B::Fox => {
            let q = pitch(&mv(t, -l.len * 0.5, 0.0, l.leg + l.tall * 0.7), -0.9 + step * 0.15);
            m.b(&q, 0.0, 0.0, -l.len * 0.55, l.wide * 0.4, l.wide * 0.4, l.len * 0.55, l.coat);
            m.b(&q, 0.0, 0.0, -l.len * 0.6, l.wide * 0.42, l.wide * 0.42, l.len * 0.16, if k == B::Fox { c(0xf8f4ec) } else { dark });
        }
        B::Rabbit => m.b(t, -l.len * 0.55, 0.0, l.leg + 1.0, 2.0, 2.0, 2.0, c(0xfaf8f4)),
        B::Camel => {
            m.cone(t, 0.0, 0.0, l.leg + l.tall, l.wide * 0.5, 1.6, 6.0, l.coat, Mat::Plain);
            m.b(t, 0.0, 0.0, l.leg + l.tall - 1.0, 8.0, l.wide + 1.0, 2.0, c(0xc0443a));
        }
        _ => {}
    }
}
fn animal(m: &mut M, k: B, i: i32, x: f32, y: f32, a: f32, step: f32, still: f32, t: f32, lod: u8) {
    let h = floor_at(x, y) + 0.8;
    let q = yaw(&at(x, y, h), a);
    let r = hsh(i, 5, 92);
    let shadow = |m: &mut M, r: f32| {
        m.drape = true;
        m.disc(x, y, r, 2.62, Color::new(0.0, 0.0, 0.02, 0.30), true);
        m.drape = false;
    };
    let graze = if (still * 0.16 + r).fract() < 0.7 { still * 1.2 } else { 0.0 };
    let l = |len, wide, tall, leg, neck, coat: u32, face: u32| Look { len, wide, tall, leg, neck, coat: c(coat), face: c(face) };
    let pick = |v: &[u32]| v[((r * v.len() as f32) as usize).min(v.len() - 1)];
    let snow = biome() == 2;
    let look = match k {
        B::Deer => l(16.0, 6.4, 7.4, 9.0, 7.0, 0xa8703c, 0xb47c48),
        B::Moose => l(26.0, 11.0, 13.0, 14.0, 8.0, 0x5a3e2a, 0x664832),
        B::Sheep => l(14.0, 10.0, 9.0, 4.6, 3.0, if r < 0.12 { 0x3a3634 } else { 0xf4f0e6 }, 0x3a3432),
        B::Cow => l(21.0, 10.0, 10.0, 7.0, 4.0, 0xf2eee6, 0xf2eee6),
        B::Horse => {
            let col = pick(&[0x7a4a2a, 0xa86c3a, 0x3a2c26, 0xe4dccc]);
            l(22.0, 8.4, 9.6, 11.0, 9.0, col, col)
        }
        B::Goat => l(13.0, 6.6, 7.4, 6.0, 4.0, 0xe4dcd0, 0xd4c8b8),
        B::Rabbit => l(6.4, 4.4, 4.0, 1.6, 1.0, if snow { 0xf4f6f8 } else { pick(&[0xb09070, 0x8a6e52, 0xd8d0c4]) }, 0xb89878),
        B::Wolf => l(16.0, 6.6, 6.6, 7.0, 4.0, pick(&[0x7c8188, 0x9aa0a8, 0x5c6068]), 0xa8adb4),
        B::Fox => l(12.0, 5.2, 5.0, 4.4, 2.6, 0xe0702c, 0xe87c38),
        B::Bear => l(25.0, 14.0, 13.0, 7.0, 3.0, if snow { 0xf0f4f8 } else { 0x5a3c28 }, if snow { 0xf0f4f8 } else { 0x6a4830 }),
        B::Camel => l(22.0, 9.0, 9.0, 14.0, 11.0, 0xd0a468, 0xd8b078),
        _ => l(0.0, 0.0, 0.0, 0.0, 0.0, 0, 0),
    };
    match k {
        B::Rabbit => {
            shadow(m, 5.0);
            let hop = step.abs() * 3.4;
            beast(m, &mv(&q, 0.0, 0.0, hop), k, &look, 0.0, 0.0, i);
        }
        B::Penguin => {
            shadow(m, 5.0);
            let q = roll(&q, step * 0.18);
            m.b(&q, 0.0, 0.0, 1.0, 5.4, 7.0, 10.0, c(0x24282e));
            m.b(&q, 1.6, 0.0, 1.6, 3.4, 5.0, 8.4, c(0xf6f8fa));
            m.b(&q, 0.0, 0.0, 11.0, 5.0, 5.4, 4.6, c(0x24282e));
            m.b(&q, 3.4, 0.0, 12.0, 2.6, 1.8, 1.4, c(0xf0a030));
            for s in [-1.0, 1.0] {
                m.b(&roll(&mv(&q, 0.0, s * 3.8, 9.0), s * -0.3 * (1.0 + step.abs())), 0.0, 0.0, -6.0, 3.0, 1.0, 6.4, c(0x1c2026));
                m.b(&q, 1.0, s * 1.8, 0.0, 3.6, 2.2, 1.0, c(0xf0a030));
            }
        }
        B::Hen => {
            shadow(m, 4.0);
            let w = c(pick(&[0xf4f0e6, 0xb8683a, 0xf4f0e6]));
            let peck = if still > 0.0 { (t * 5.0 + r * 9.0).sin().max(0.0) * 0.6 } else { 0.0 };
            m.b(&q, 0.0, 0.0, 2.0, 5.6, 4.0, 4.0, w);
            m.b(&q, -3.0, 0.0, 4.6, 1.8, 3.0, 3.0, w);
            let n = pitch(&mv(&q, 2.4, 0.0, 5.0), -peck * 2.0);
            m.b(&n, 0.0, 0.0, 0.0, 2.4, 2.4, 4.4, w);
            m.b(&n, 0.0, 0.0, 4.4, 1.8, 0.8, 1.2, c(0xe03a30));
            m.b(&n, 1.8, 0.0, 2.6, 1.4, 1.0, 0.9, c(0xf0b030));
            m.b(&q, 0.0, 0.0, 0.0, 0.9, 2.2, 2.0, c(0xf0b030));
        }
        B::Frog => {
            let hop = if step != 0.0 { step.abs() * 6.0 } else { 0.0 };
            let g = c(pick(&[0x4cb848, 0x7ac840, 0x3a9a58]));
            let q = mv(&q, 0.0, 0.0, hop);
            m.b(&q, 0.0, 0.0, 0.0, 5.0, 4.4, 2.6, g);
            for s in [-1.4, 1.4] {
                m.b(&q, 1.6, s, 2.4, 1.5, 1.4, 1.5, c(0xf4f0c0));
                m.b(&q, -1.6, s * 1.9, 0.0, 3.2, 1.6, 1.6, darken(g, 0.15));
            }
        }
        B::Crab => {
            // sideways, of course
            let q = yaw(&q, PI / 2.0);
            let red = c(0xe8553a);
            m.b(&q, 0.0, 0.0, 1.4, 4.6, 6.4, 2.4, red);
            for s in [-1.0, 1.0] {
                m.b(&q, 3.4, s * 4.0, 1.6 + step * s * 0.6, 2.8, 2.6, 2.2, lighten(red, 0.1));
                m.b(&q, 0.0, s * 4.4, 0.0, 4.0, 1.0, 1.8, darken(red, 0.15));
                m.b(&q, 1.6, s * 1.2, 3.8, 0.8, 0.8, 1.4, c(0x1c1c20));
            }
        }
        _ => {
            shadow(m, look.len * 0.62);
            beast(m, &q, k, &look, step, if matches!(k, B::Wolf | B::Fox | B::Bear) { graze * 0.35 } else { graze }, i);
            let _ = lod;
        }
    }
}

/// A little rowing boat, floor at height 0.
pub fn rowboat(m: &mut M, t: &T, col: Color) {
    m.b(t, 0.0, 0.0, 0.0, 26.0, 10.0, 2.0, darken(col, 0.3));
    for s in [-1.0, 1.0] {
        m.b(t, 0.0, s * 5.4, 0.4, 27.0, 1.6, 5.4, col);
        m.b(&yaw(&mv(t, 15.0, s * 2.7, 0.4), -s * 0.7), 0.0, 0.0, 0.0, 7.0, 1.6, 5.4, col);
    }
    m.b(t, -13.4, 0.0, 0.4, 1.6, 11.0, 5.4, col);
    for x in [-5.0, 5.0] {
        m.b(t, x, 0.0, 3.4, 3.4, 9.6, 1.0, c(0xc89a60));
    }
}
fn wake(m: &mut M, x: f32, y: f32, a: f32, len: f32, wide: f32) {
    let (s, k) = a.sin_cos();
    let p = |f: f32, o: f32| (x + k * f - s * o, y + s * f + k * o);
    for o in [-1.0, 1.0] {
        m.line(p(len * 0.3, o * wide * 0.4), p(-len, o * wide * 1.5), 2.4, WET + 0.32, Color::new(1.0, 1.0, 1.0, 0.30));
    }
}
fn sailboat(m: &mut M, t: &T, r: f32) {
    let hull = c([0xf4f4f0, 0x2a5a9a, 0xc8443a, 0xf0c840][(r * 3.99) as usize]);
    m.b(t, -2.0, 0.0, -2.0, 40.0, 14.0, 8.0, hull);
    m.b(t, 21.0, 0.0, -1.0, 9.0, 8.0, 7.4, hull);
    m.s(t, -2.0, 0.0, 6.0, 37.0, 11.0, 0.8, c(0xc89a60));
    m.b(t, -12.0, 0.0, 6.4, 12.0, 9.0, 4.0, c(0xf4f4f0));
    m.b(t, 3.0, 0.0, 6.0, 1.8, 1.8, 54.0, c(0xe0dcd0));
    let sail = c([0xfaf8f0, 0xfaf8f0, 0xff9a50, 0x70c8e8][(r * 3.99) as usize]);
    for j in 0..6 {
        let k = j as f32 / 6.0;
        m.b(t, 1.0 - (1.0 - k) * 10.0, 0.6, 11.0 + k * 46.0, (1.0 - k) * 20.0 + 1.0, 0.9, 7.8, if j == 3 { hull } else { sail });
        m.b(t, 5.0 + (1.0 - k) * 7.0, -0.6, 10.0 + k * 36.0, (1.0 - k) * 13.0 + 1.0, 0.9, 6.2, sail);
    }
}
fn fisher(m: &mut M, t: &T, r: f32, time: f32) {
    let hull = c([0x2f7a8a, 0xb8443a, 0x3a6a4a][(r * 2.99) as usize]);
    m.b(t, 0.0, 0.0, -3.0, 50.0, 20.0, 11.0, hull);
    m.b(t, 28.0, 0.0, -1.0, 11.0, 13.0, 11.0, hull);
    m.b(t, 0.0, 0.0, 7.4, 52.0, 21.0, 1.6, c(0xf4f0e6));
    m.b(t, 8.0, 0.0, 8.0, 15.0, 14.0, 15.0, c(0xf4f0e6));
    m.b(t, 9.0, 0.0, 15.0, 13.6, 14.6, 5.0, c(0x2c3e4c));
    m.b(t, 8.0, 0.0, 23.0, 18.0, 17.0, 1.8, hull);
    m.b(t, -12.0, 0.0, 8.0, 2.0, 2.0, 30.0, c(0x5a4030));
    m.bar(t, (-12.0, 0.0, 34.0), (-32.0, 0.0, 20.0), 1.4, c(0x5a4030), Mat::Plain);
    m.b(t, -16.0, 5.0, 8.4, 9.0, 7.0, 6.0, c(0xe0a040));
    m.e(t, 8.0, 0.0, 24.8, 3.0, 3.0, 3.0, if blink(time, 0.5, r) { c(0xff5040) } else { c(0x5a2018) });
}

/// Draw everything that moves in the country inside what the camera sees.
pub fn draw(m: &mut M, wr: Rect, t: f32, lod: u8) {
    let seen = |x: f32, y: f32, r: f32| x > wr.x - r && x < wr.x + wr.w + r && y > wr.y - r && y < wr.y + wr.h + r * 1.6;
    for (h, &(k, cx, cy, r, n)) in HERDS.iter().enumerate() {
        let (cx, cy) = (cx * ROAD, cy * ROAD);
        if !seen(cx, cy, r + 60.0) {
            continue;
        }
        let n = if lod == 0 { (n + 1) / 2 } else { n };
        for i in 0..n {
            let id = h as i32 * 40 + i;
            let q = hsh(id, 3, 90);
            match k {
                B::Gull => {
                    let (rr, sp) = (r * (0.35 + 0.65 * q), 0.22 + 0.2 * hsh(id, 4, 90));
                    let a = t * sp + q * 40.0;
                    let (x, y) = (cx + a.cos() * rr, cy + a.sin() * rr * 0.7);
                    let g = roll(&yaw(&at(x, y, 62.0 + q * 40.0 + (t * 0.5 + q * 9.0).sin() * 8.0), a + PI / 2.0), 0.25);
                    m.b(&g, 0.0, 0.0, 0.0, 9.0, 3.4, 3.2, c(0xfafafa));
                    m.b(&g, 5.4, 0.0, 1.0, 3.0, 2.6, 2.6, c(0xfafafa));
                    m.b(&g, 7.6, 0.0, 1.4, 2.0, 1.2, 1.0, c(0xf0a030));
                    let flap = if (t * 0.4 + q * 7.0).sin() > 0.0 { (t * 9.0 + q * 20.0).sin() * 0.6 } else { 0.12 };
                    for s in [-1.0, 1.0] {
                        let w = roll(&mv(&g, 0.0, s * 1.4, 2.4), s * flap);
                        m.b(&w, 0.0, s * 6.0, 0.0, 4.4, 11.0, 0.8, c(0xd8dee4));
                        m.b(&w, -0.6, s * 12.4, 0.0, 3.2, 3.0, 0.8, c(0x3a3e44));
                    }
                }
                B::Butterfly => {
                    if lod == 0 || biome() == 2 {
                        continue;
                    }
                    let (x, y) = (cx + (t * 0.31 + q * 60.0).sin() * r * (0.3 + 0.7 * q) + (t * 1.9 + q * 9.0).sin() * 9.0, cy + (t * 0.23 + q * 90.0).cos() * r * 0.8);
                    let g = yaw(&at(x, y, 14.0 + (t * 2.6 + q * 20.0).sin() * 5.0), t * 0.7 + q * 9.0);
                    let col = c([0xff9a30, 0x50a8f0, 0xf8e050, 0xf070c0, 0xffffff][(q * 4.99) as usize]);
                    let f = (t * 16.0 + q * 30.0).sin() * 0.9;
                    m.b(&g, 0.0, 0.0, 0.0, 4.0, 0.9, 0.9, c(0x2a2420));
                    for s in [-1.0, 1.0] {
                        m.b(&roll(&g, s * f), 0.0, s * 2.4, 0.4, 3.8, 4.0, 0.5, col);
                    }
                }
                B::Duck => {
                    let (x, y, a, _, _) = stroll(id, cx, cy, r, t, 16.0, &|x, y| depth(x, y) > 20.0);
                    if depth(x, y) < 12.0 || iced(x, y) {
                        continue;
                    }
                    let g = yaw(&at(x, y, WET - 0.6 + (t * 2.0 + q * 9.0).sin() * 0.3), a);
                    let white = q < 0.3;
                    let body = if white { c(0xf8f8f4) } else { c(0x8a6a48) };
                    m.b(&g, 0.0, 0.0, 0.0, 9.0, 6.0, 4.0, body);
                    m.b(&g, -5.0, 0.0, 2.4, 3.0, 3.0, 2.4, body);
                    m.b(&g, 4.0, 0.0, 3.0, 3.0, 3.0, 5.0, if white { body } else { c(0x2a7a4a) });
                    m.b(&g, 6.4, 0.0, 5.4, 2.8, 2.4, 1.2, c(0xf0a030));
                    if lod > 0 {
                        wake(m, x, y, a, 15.0, 4.0);
                    }
                }
                B::Heron => {
                    let (x, y, a, step, _) = stroll(id, cx, cy, r, t, 9.0, &|x, y| depth(x, y) > -24.0 && depth(x, y) < 24.0);
                    let h = floor_at(x, y).max(WET - 3.0);
                    let g = yaw(&at(x, y, h), a);
                    let w = c(if i % 2 == 0 { 0x9ab0c0 } else { 0xf4f6f8 });
                    m.b(&pitch(&mv(&g, 0.0, 0.8, 11.0), step * 0.4), 0.0, 0.0, -11.0, 0.8, 0.8, 11.0, c(0x4a4238));
                    m.b(&pitch(&mv(&g, 0.0, -0.8, 11.0), -step * 0.4), 0.0, 0.0, -11.0, 0.8, 0.8, 11.0, c(0x4a4238));
                    m.b(&g, -1.0, 0.0, 10.0, 9.0, 4.0, 4.6, w);
                    m.bar(&g, (3.0, 0.0, 13.0), (5.4, 0.0, 21.0), 1.7, w, Mat::Plain);
                    m.b(&g, 6.0, 0.0, 20.0, 3.4, 2.2, 2.2, w);
                    m.b(&g, 9.6, 0.0, 20.6, 5.0, 0.9, 0.9, c(0xe8a030));
                }
                _ => {
                    let pace = match k { B::Rabbit => 34.0, B::Wolf | B::Fox => 26.0, B::Horse => 28.0, B::Frog => 18.0, _ => 13.0 };
                    let ok = |x: f32, y: f32| open_ground(x, y);
                    let (x, y, a, step, still) = stroll(id, cx, cy, r, t, pace, &ok);
                    if areas::hill(x, y) < -0.5 || !seen(x, y, 40.0) {
                        continue;
                    }
                    animal(m, k, id, x, y, a, step, still, t, lod);
                }
            }
        }
    }

    // --- boats ---
    for i in 0..8 {
        // sails far out, going up and down the coast
        let r = hsh(i, 1, 93);
        let (x, reach, speed) = (32.5 * ROAD + i as f32 * 90.0, 2600.0, 0.010 + 0.006 * r);
        let a = t * speed + r * 20.0;
        let (px, py) = (x + (a * 2.0).cos() * 60.0, 16.0 * ROAD + a.sin() * reach);
        if seen(px, py, 80.0) && depth(px, py) > 60.0 {
            let ang = if a.cos() > 0.0 { PI / 2.0 } else { -PI / 2.0 } + (a * 2.0).sin() * 0.2;
            wake(m, px, py, ang, 60.0, 12.0);
            let g = roll(&yaw(&at(px, py, WET + (t * 1.2 + r * 9.0).sin() * 0.8), ang), 0.10 + (t * 0.8 + r * 7.0).sin() * 0.05);
            sailboat(m, &g, r);
        }
    }
    for i in 0..4 {
        let (x, y) = (31.75 * ROAD + hsh(i, 2, 93) * 90.0, (9.0 + i as f32 * 0.72) * ROAD);
        if seen(x, y, 70.0) && depth(x, y) > 30.0 {
            let g = roll(&yaw(&at(x, y, WET + (t * 1.3 + i as f32).sin() * 0.9), 0.4 + i as f32 * 1.9 + (t * 0.2 + i as f32).sin() * 0.15), (t * 1.1 + i as f32).sin() * 0.05);
            fisher(m, &g, hsh(i, 3, 93), t);
        }
    }
    if biome() != 2 {
        for i in 0..4 {
            // rowers on the lake, one asleep
            let r = hsh(i, 4, 93);
            let a = t * 0.05 * (1.0 + r) + i as f32 * 1.57;
            let (x, y) = (21.45 * ROAD + a.cos() * (120.0 + i as f32 * 60.0), 30.45 * ROAD + a.sin() * (90.0 + i as f32 * 50.0));
            if seen(x, y, 40.0) && depth(x, y) > 24.0 {
                let ang = a + PI / 2.0;
                wake(m, x, y, ang, 26.0, 8.0);
                let g = yaw(&at(x, y, WET - 1.0 + (t * 1.4 + r * 9.0).sin() * 0.4), ang);
                rowboat(m, &g, c([0xd84a3a, 0x3a7ab8, 0xf0d050, 0x4a9a5a][i as usize]));
                let row = (t * 1.6 + r * 9.0).sin();
                for s in [-1.0, 1.0] {
                    m.bar(&g, (row * 2.0, s * 5.0, 6.0), (-row * 9.0, s * 17.0, 1.0 + row.max(0.0) * 3.0), 1.1, c(0xd8b27c), Mat::Plain);
                }
                if lod > 0 {
                    crate::builds::person(m, &scl(&mv(&g, 0.0, 0.0, -1.0), 0.56), i * 7 + 3, 0.0);
                }
            }
        }
    }
    // something big comes up for air now and then
    let (wx, wy) = (33.2 * ROAD, 16.6 * ROAD);
    let p = (t / 24.0).fract();
    if seen(wx, wy, 120.0) && p < 0.3 {
        let f = p / 0.3;
        let g = pitch(&yaw(&at(wx + f * 90.0, wy, WET - 16.0 + (f * PI).sin() * 16.0), 0.0), 0.5 - f);
        m.b(&g, 0.0, 0.0, -8.0, 70.0, 28.0, 18.0, c(0x3a5a78));
        m.b(&g, 8.0, 0.0, -9.0, 50.0, 24.0, 6.0, c(0xc8d8e4));
        m.b(&g, -44.0, 0.0, -2.0, 26.0, 12.0, 8.0, c(0x3a5a78));
        m.b(&g, -60.0, 0.0, 2.0, 12.0, 36.0, 4.0, c(0x2f4c68));
        for j in 0..5 {
            let k = (t * 1.4 + j as f32 * 0.2).fract();
            m.b(&g, 18.0 + (j as f32 - 2.0) * k * 4.0, 0.0, 10.0 + k * 26.0, 4.0, 4.0, 5.0, Color::new(0.9, 0.97, 1.0, 0.8 * (1.0 - k)));
        }
    }

    // --- the hot air balloon over the wild flowers ---
    let (bx, by) = (1.25 * ROAD + (t * 0.05).sin() * 110.0, 26.4 * ROAD + (t * 0.037).cos() * 140.0);
    if seen(bx, by, 230.0) {
        let z = 74.0 + (t * 0.21).sin() * 22.0;
        m.disc(bx + z * 0.5, by - z * 0.36, 34.0, 2.7, Color::new(0.0, 0.0, 0.02, 0.26), true);
        let g = yaw(&at(bx, by, z), t * 0.04);
        m.b(&g, 0.0, 0.0, 0.0, 15.0, 15.0, 11.0, c(0xa8743c));
        m.b(&g, 0.0, 0.0, 10.0, 17.0, 17.0, 2.0, c(0x7a5030));
        for (a, b) in [(-7.0, -7.0), (7.0, -7.0), (-7.0, 7.0), (7.0, 7.0)] {
            m.bar(&g, (a, b, 11.0), (a * 1.5, b * 1.5, 32.0), 0.8, c(0x3a3028), Mat::Plain);
        }
        let puff = (t * 0.35).fract() < 0.3;
        if puff {
            m.e(&g, 0.0, 0.0, 17.0, 3.0, 3.0, 9.0 + (t * 30.0).sin() * 2.0, c(0xffc040));
        }
        let cols = [0xf04a3a, 0xf8b030, 0xf8f0d8, 0x30a0b0, 0xf04a3a, 0xf8b030];
        let rings = [(11.0, 24.0, 13.0), (24.0, 35.0, 13.0), (35.0, 40.0, 13.0), (40.0, 38.0, 13.0), (38.0, 28.0, 12.0), (28.0, 8.0, 10.0)];
        let mut h = 30.0;
        for (j, (r0, r1, d)) in rings.iter().enumerate() {
            m.cone(&g, 0.0, 0.0, h, *r0, *r1, *d, c(cols[j]), if puff && m.night > 0.2 { Mat::Glow } else { Mat::Plain });
            h += d;
        }
        crate::builds::person(m, &scl(&mv(&g, 0.0, 0.0, 2.0), 0.5), 12, 0.0);
    }

    // --- three cars chasing each other round the oval ---
    let (cx, cy, rx, ry) = TRACK;
    if seen(cx, cy, 520.0) {
        for i in 0..4 {
            let lap = t * (0.36 + 0.012 * (t * 0.11 + i as f32 * 2.0).sin()) + i as f32 * 0.24;
            let off = 12.0 * (t * 0.5 + i as f32 * 1.7).sin();
            let (s, k) = lap.sin_cos();
            let (x, y) = (cx + k * (rx + off), cy + s * (ry + off));
            let ang = (k * ry).atan2(-s * rx);
            let g = scl(&yaw(&at(x, y, floor_at(x, y) + 0.4), ang + 0.16 * s.abs()), 0.95);
            m.disc(x, y, 20.0, 2.55, Color::new(0.0, 0.0, 0.0, 0.4), true);
            car_t(m, &g, c([0xe03a30, 0x2a6ad8, 0xf0c030, 0x30b060][i]));
            m.b(&g, -17.0, 0.0, 12.0, 5.0, 17.0, 1.4, c(0x18181c));
            if lod > 0 {
                for j in 0..5 {
                    let p = (t * 1.6 + j as f32 * 0.2).fract();
                    let (bs, bk) = ang.sin_cos();
                    m.ball(&at(x - bk * (20.0 + p * 46.0), y - bs * (20.0 + p * 46.0), 0.0), 0.0, 0.0, 4.0 + p * 9.0, 3.0 + p * 9.0, Color::new(0.80, 0.68, 0.48, 0.30 * (1.0 - p)), Mat::Plain);
                }
            }
        }
    }

    // --- dust devils ---
    if biome() != 2 {
        for (i, (x, y)) in [(28.6, 26.4), (25.4, 28.7), (27.0, 23.3), (30.9, 27.6)].iter().enumerate() {
            let k = i as f32;
            let (x, y) = (x * ROAD + (t * 0.17 + k * 2.0).sin() * 150.0, y * ROAD + (t * 0.13 + k).cos() * 90.0);
            if !seen(x, y, 60.0) || depth(x, y) > -20.0 {
                continue;
            }
            let h = floor_at(x, y);
            for j in 0..if lod == 0 { 6 } else { 13 } {
                let f = j as f32 / 13.0 * if lod == 0 { 2.0 } else { 1.0 };
                let a = t * 6.0 + f * 11.0 + k;
                let r = 3.0 + f * 15.0;
                m.b(&yaw(&at(x + a.cos() * r + (t * 2.0 + f * 4.0).sin() * 5.0 * f, y + a.sin() * r, h + f * 76.0), a), 0.0, 0.0, 0.0, 9.0 + f * 9.0, 5.0 + f * 5.0, 6.0, Color::new(0.86, 0.66, 0.42, 0.42 * (1.0 - f * 0.6)));
            }
        }
    }

    // --- the cable car up the Timberline peak ---
    let (a, b) = ((26.2 * ROAD, 3.35 * ROAD - 20.0), (24.45 * ROAD, 1.55 * ROAD));
    let mid = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    if seen(mid.0, mid.1, 460.0) {
        let o = at(0.0, 0.0, 0.0);
        let top = |x: f32, y: f32, h: f32| (x, y, floor_at(x, y) + h);
        let pts = [top(a.0, a.1, 34.0), top(a.0 + (b.0 - a.0) * 0.33, a.1 + (b.1 - a.1) * 0.33, 64.0), top(a.0 + (b.0 - a.0) * 0.68, a.1 + (b.1 - a.1) * 0.68, 64.0), top(b.0, b.1, 34.0)];
        for (i, q) in pts.iter().enumerate() {
            let h = floor_at(q.0, q.1);
            m.b(&at(q.0, q.1, h - 6.0), 0.0, 0.0, 0.0, 5.0, 5.0, q.2 - h + 6.0, c(0xc0443a));
            m.b(&yaw(&at(q.0, q.1, q.2), 0.8 + PI / 2.0), 0.0, 0.0, -2.0, 5.0, 26.0, 3.0, c(0x4a525c));
            if i > 0 {
                let p = pts[i - 1];
                for s in [-9.0, 9.0] {
                    m.bar(&o, (p.0 - s * 0.7, p.1 + s * 0.7, p.2), (q.0 - s * 0.7, q.1 + s * 0.7, q.2), 1.0, c(0x24282e), Mat::Plain);
                }
            }
        }
        let g = at(b.0, b.1, floor_at(b.0, b.1));
        m.b(&g, 0.0, -14.0, -4.0, 40.0, 26.0, 26.0, c(0x9a6a3c));
        m.gable(&g, 0.0, -14.0, 22.0, 48.0, 36.0, 13.0, c(0xf0f6fb), c(0x9a6a3c));
        m.e(&g, 0.0, -0.6, 5.0, 26.0, 0.8, 9.0, if m.night > 0.15 { c(0xffd68a) } else { c(0x4a6a80) });
        for (s, ph) in [(-9.0, 0.0), (9.0, 0.5)] {
            // up, a pause, and down again
            let f = (t / 40.0 + ph).fract() * 2.0;
            let k = if f < 1.0 { f } else { 2.0 - f };
            let k = ((k - 0.06) / 0.88).clamp(0.0, 1.0) * 3.0;
            let i = (k as usize).min(2);
            let u = k - i as f32;
            let (p, q) = (pts[i], pts[i + 1]);
            let (x, y, z) = (p.0 + (q.0 - p.0) * u - s * 0.7, p.1 + (q.1 - p.1) * u + s * 0.7, p.2 + (q.2 - p.2) * u - (u * PI).sin() * 3.0);
            let g = roll(&yaw(&at(x, y, z), 0.8), (t * 1.1 + ph * 9.0).sin() * 0.06);
            m.b(&g, 0.0, 0.0, -9.0, 1.6, 1.6, 9.0, c(0x4a525c));
            m.b(&g, 0.0, 0.0, -25.0, 21.0, 13.0, 16.0, if s < 0.0 { c(0xf0c030) } else { c(0xe04a3a) });
            m.b(&g, 0.0, 0.0, -18.0, 21.6, 13.6, 7.0, if m.night > 0.15 { c(0xffe0a0) } else { c(0x3a5a70) });
        }
    }
}
