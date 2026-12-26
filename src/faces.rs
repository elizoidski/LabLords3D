//! Brick people for the interface: the leader line-up and the takedown scene. Portraits are in portraits.rs.
use crate::blocky::*;
use crate::defs::*;
use crate::render::*;
use macroquad::prelude::*;

/// A leader standing with their feet at (x, floor); `s` is the size of the square they're drawn in.
/// `a` turns them: 0 faces right, half pi faces the player.
pub fn leader_at(who: usize, x: f32, floor: f32, s: f32, alpha: f32, a: f32, walk: f32, raise: f32, t: f32) {
    let (span, look, tilt) = (92.0, 30.0, 0.14f32);
    let top = floor - s / 2.0 - look * tilt.cos() * s / span;
    let lk = UnitLook { ang: 0.0, walk: 0.0, run: 1.0, flash: 0.0, swing: 0.0, rank: 0, hurt: 0.0, look: 0.0, alert: 1.0, act: (0, 0.0) };
    show(x - s / 2.0, top, s, alpha, span, look, tilt, |m| {
        let bob = if walk != 0.0 { 0.0 } else { (t * 2.0).sin() * 0.25 };
        let q = yaw(&at(0.0, 0.0, 0.0), a);
        m.disc(0.0, 0.0, 17.0, 0.0, Color::new(0.0, 0.0, 0.0, 0.5), true);
        leader_fig(m, &mv(&q, 0.0, 0.0, bob.max(0.0)), who, Step::new(walk, if walk != 0.0 { 1.0 } else { 0.0 }), &lk, t, Some(raise));
    });
}

/// The rival boss on their knees, facing right; `fall` tips them over backwards.
pub fn kneeling_boss(col: Color, x: f32, floor: f32, s: f32, alpha: f32, t: f32, fall: f32) {
    let (span, look, tilt) = (92.0, 30.0, 0.14f32);
    let top = floor - s / 2.0 - look * tilt.cos() * s / span;
    show(x - s / 2.0, top, s, alpha, span, look, tilt, |m| {
        m.disc(0.0, 0.0, 20.0, 0.0, Color::new(0.0, 0.0, 0.0, 0.5), true);
        let k = scl(&yaw(&at(-6.0, 0.0, 0.0), 0.35), 1.28);
        let (pants, skin) = (c(0x24242c), c(0xc99a74));
        for s in [-3.1, 3.1] {
            m.b(&k, -5.0, s, 0.0, 13.0, 5.6, 5.0, pants);
            m.b(&k, -12.0, s, 0.0, 4.0, 5.8, 5.6, c(0x111114));
            m.b(&k, 0.0, s, 2.0, 5.8, 5.7, 8.0, pants);
        }
        let breathe = if fall > 0.0 { 0.0 } else { (t * 2.2).sin() * 0.03 };
        let q = pitch(&mv(&k, 0.0, 0.0, 8.0), fall - 0.2 + breathe);
        let coat = darken(col, 0.4);
        m.b(&q, 0.0, 0.0, 0.0, 6.2, 12.4, 13.0, coat);
        m.b(&q, 0.0, 0.0, 11.0, 6.6, 12.8, 2.2, col);
        m.b(&q, 3.2, 0.0, 0.5, 0.6, 4.0, 10.5, c(0xe8e4da));
        // arms behind the back, tied
        for s in [-1.0, 1.0] {
            let a = pitch(&mv(&q, 0.0, s * 8.4, 12.0), -0.75);
            m.b(&a, 0.0, 0.0, -11.0, 5.0, 4.8, 12.0, darken(col, 0.5));
        }
        m.b(&q, -8.6, 0.0, 2.6, 3.0, 12.0, 2.4, c(0xc8b080));
        let h = pitch(&mv(&q, 0.0, 0.0, 13.0), if fall > 0.0 { 0.2 } else { -0.35 });
        m.cyl(&h, 0.0, 0.0, 1.0, 4.9, 8.4, skin);
        m.b(&h, -0.6, 0.0, 8.4, 9.6, 10.4, 2.6, c(0x1a1410));
        m.b(&h, -4.0, 0.0, 4.0, 2.4, 10.0, 5.0, c(0x1a1410));
        for s in [-1.0, 1.0] {
            m.b(&h, 4.6, s * 1.8, 4.6, 1.0, 1.8, if fall > 0.0 { 0.6 } else { 1.8 }, c(0x17130f));
        }
        m.b(&h, 4.7, 0.0, 2.4, 1.0, 2.6, 0.7, c(0x17130f));
    });
}
