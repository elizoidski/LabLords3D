//! 3D brick models for every building, storefront, luxury and level upgrade.
//! Models stand at height 0 of the frame they are given; the street side is +y (towards the camera).
use crate::blocky::*;
use crate::defs::*;
use crate::render::*;
use macroquad::prelude::*;

pub struct Look {
    pub bt: BT,
    pub f: usize,
    pub lvl: u8,
    pub done: bool,
    pub prog: f32,
    pub ang: f32,
    pub flash: f32,
    pub boosts: u8,
    pub time: f32,
}

const GOLD: u32 = 0xffcf4a;
const STEEL: u32 = 0x8e97a1;

/// Rough height of the main roof, used for level upgrades, health bars and labels.
pub fn height(bt: BT) -> f32 {
    match bt {
        BT::Lab(i) => [36.0, 26.0, 44.0, 42.0, 48.0, 46.0, 34.0, 40.0, 42.0][LABS[i as usize].style.min(8) as usize],
        BT::Hq => 62.0,
        BT::Precinct => 58.0,
        BT::Safe => 34.0,
        BT::Crew | BT::Depot => 44.0,
        BT::Armory | BT::Clinic | BT::Server | BT::Rnd => 42.0,
        BT::Academy => 40.0,
        BT::Gym | BT::ChopShop | BT::Mixer => 38.0,
        BT::Pawn | BT::Phone | BT::Stash => 36.0,
        BT::Front(_) => 38.0,
        BT::Market | BT::Outpost => 26.0,
        BT::Tower => 64.0,
        BT::Nest => 56.0,
        BT::Camera => 50.0,
        BT::Cannon => 34.0,
        BT::Rocket | BT::Launcher => 30.0,
        BT::Bunker | BT::Sentry | BT::Flamer | BT::Shock | BT::Mortar => 24.0,
        BT::Combo(_) => 34.0,
        BT::Airstrip => 34.0,
        BT::Port => 40.0,
        BT::Wall => 22.0,
        BT::Spikes => 8.0,
        BT::Lux(i) => [80.0, 34.0, 24.0, 56.0, 56.0, 34.0, 48.0, 50.0, 40.0, 60.0][i.min(9) as usize],
    }
}

fn warm() -> Color {
    c(0xffd88a)
}

/// A row of lit and dark windows along the street side and both flanks.
fn windows(m: &mut M, t: &T, w: f32, d: f32, h: f32, wh: f32, n: i32, seed: i32, col: Color) {
    let dim = c(0x26303c);
    let step = w / n as f32;
    for i in 0..n {
        let x = -w / 2.0 + step * (i as f32 + 0.5);
        let on = hsh(seed, i, h as u32 + 3) < 0.6;
        let k = if on { Mat::Glow } else { Mat::Plain };
        m.b(t, x, d / 2.0 + 0.5, h - 1.2, step * 0.62 + 2.2, 1.0, wh + 2.4, c(0xb8bec6));
        m.part(t, x, d / 2.0 + 1.0, h, step * 0.62, 1.2, wh, if on { col } else { dim }, k);
    }
    let nd = ((d / 18.0) as i32).max(1);
    let sd = d / nd as f32;
    for s in [-1.0, 1.0] {
        for i in 0..nd {
            let on = hsh(seed + 9, i, h as u32 + s as i32 as u32) < 0.5;
            let y = -d / 2.0 + sd * (i as f32 + 0.5);
            m.part(t, s * (w / 2.0 + 0.4), y, h, 1.2, sd * 0.55, wh, if on { col } else { dim }, if on { Mat::Glow } else { Mat::Plain });
        }
    }
}

/// Low wall around a roof edge.
fn parapet(m: &mut M, t: &T, w: f32, d: f32, h: f32, th: f32, up: f32, col: Color) {
    m.b(t, 0.0, -d / 2.0 + th / 2.0, h, w, th, up, col);
    m.b(t, 0.0, d / 2.0 - th / 2.0, h, w, th, up, col);
    m.b(t, -w / 2.0 + th / 2.0, 0.0, h, th, d - th * 2.0, up, col);
    m.b(t, w / 2.0 - th / 2.0, 0.0, h, th, d - th * 2.0, up, col);
}

fn fan(m: &mut M, t: &T, x: f32, y: f32, h: f32, r: f32, time: f32) {
    m.b(t, x, y, h, r * 2.4, r * 2.4, r * 1.1, c(0x8a929c));
    m.cyl(t, x, y, h + r * 1.1, r, 0.8, c(0x22262b));
    let q = yaw(&mv(t, x, y, h + r * 1.1 + 0.8), time * 6.0);
    m.b(&q, 0.0, 0.0, 0.0, r * 1.8, r * 0.36, 0.6, c(0xb8c0c8));
    m.b(&q, 0.0, 0.0, 0.0, r * 0.36, r * 1.8, 0.6, c(0xb8c0c8));
}

fn smoke(m: &mut M, t: &T, x: f32, y: f32, h: f32, r: f32, col: Color, time: f32, seed: f32) {
    for i in 0..4 {
        let k = (time * 0.35 + i as f32 * 0.25 + seed).fract();
        m.ball(t, x + k * 10.0 + (time + i as f32).sin() * 1.5, y - k * 3.0, h + k * 34.0, r * (0.5 + k * 1.3), rgba(col, 0.34 * (1.0 - k)), Mat::Plain);
    }
}

/// Neon tube outline along the top of a w x d box.
fn neon(m: &mut M, t: &T, w: f32, d: f32, h: f32, col: Color) {
    m.e(t, 0.0, d / 2.0 + 0.6, h, w + 2.0, 1.4, 1.6, col);
    m.e(t, -w / 2.0 - 0.6, 0.0, h, 1.4, d, 1.6, col);
    m.e(t, w / 2.0 + 0.6, 0.0, h, 1.4, d, 1.6, col);
}

fn door(m: &mut M, t: &T, x: f32, y: f32, col: Color) {
    m.b(t, x, y + 0.6, 0.0, 12.0, 1.6, 19.0, c(0x15171b));
    m.b(t, x, y + 1.2, 0.0, 9.4, 1.4, 17.0, col);
    m.b(t, x + 3.0, y + 2.2, 8.0, 1.2, 1.0, 1.2, c(GOLD));
    m.s(t, x, y + 4.0, 0.0, 15.0, 6.0, 1.6, c(0x7d848c));
    m.e(t, x, y + 1.6, 21.0, 4.0, 2.0, 1.6, warm());
}

fn barrel(m: &mut M, t: &T, x: f32, y: f32, h: f32, r: f32, col: Color) {
    m.cyl(t, x, y, h, r, r * 2.6, col);
    m.cyl(t, x, y, h + r * 0.7, r * 1.06, r * 0.2, darken(col, 0.3));
    m.cyl(t, x, y, h + r * 1.7, r * 1.06, r * 0.2, darken(col, 0.3));
}

fn rooftop_bits(m: &mut M, t: &T, s: f32, h: f32, seed: i32, time: f32) {
    let r = |k: u32| hsh(seed, 3, k) - 0.5;
    let l = s * 0.5;
    fan(m, t, -l * 0.5 + r(1) * 8.0, -l * 0.45 + r(2) * 6.0, h, 4.4, time + r(3));
    // vent pipes
    for k in 0..2 {
        let (x, y) = (l * 0.45 + r(5 + k) * 10.0, -l * 0.5 + k as f32 * 9.0);
        m.cyl(t, x, y, h, 1.8, 8.0, c(0x8a929c));
        m.cone(t, x, y, h + 8.0, 3.0, 1.2, 2.0, c(0x6b727c), Mat::Plain);
    }
    m.bar(t, (-l + 6.0, l * 0.3, h + 1.6), (l * 0.1, l * 0.3, h + 1.6), 2.0, c(0x7d858e), Mat::Plain);
    m.b(t, l * 0.1, l * 0.3, h, 4.0, 4.0, 4.4, c(0x5d6670));
}

fn lab(m: &mut M, t: &T, style: u8, col: Color, s: f32, time: f32, seed: i32) {
    let h = s / 2.0;
    let dk = darken(col, 0.5);
    let pulse = 0.5 + 0.5 * (time * 3.0).sin();
    m.s(t, 0.0, 0.0, 0.0, s, s, 2.0, c(0x3a4046));
    let w = s - 10.0;
    match style {
        0 => {
            // glasshouse: plant rows under a glazed gable, grow lamps
            m.b(t, 0.0, 0.0, 2.0, w, w, 5.0, c(0x6b7a70));
            m.b(t, 0.0, 0.0, 7.0, w - 4.0, w - 4.0, 0.6, c(0x2a2018));
            for r in 0..4 {
                let y = -w / 2.0 + 9.0 + r as f32 * (w - 18.0) / 3.0;
                m.b(t, 0.0, y, 7.0, w - 10.0, 7.0, 3.0, c(0x5a4028));
                for k in 0..5 {
                    let x = -w / 2.0 + 9.0 + k as f32 * (w - 18.0) / 4.0;
                    let g = 5.0 + hsh(seed, r * 7 + k, 4) * 5.0;
                    m.b(t, x, y, 10.0, 6.5, 6.0, g, darken(col, 0.42));
                    m.b(t, x, y, 10.0 + g, 3.8, 3.6, 2.4, col);
                }
                if r < 3 {
                    m.e(t, 0.0, y + 7.0, 24.0, w - 14.0, 2.0, 1.2, c(0xffb8f4));
                }
            }
            let fr = c(0xe4efe8);
            for x in [-1.0, -0.5, 0.0, 0.5, 1.0] {
                let x = x * (w / 2.0 - 1.0);
                for s in [-1.0, 1.0] {
                    m.b(t, x, s * (w / 2.0 - 1.0), 7.0, 1.6, 1.6, 18.0, fr);
                    m.bar(t, (x, s * (w / 2.0 - 1.0), 25.0), (x, 0.0, 36.0), 1.6, fr, Mat::Plain);
                }
            }
            for (y, hh) in [(-w / 2.0 + 1.0, 25.0), (w / 2.0 - 1.0, 25.0), (0.0, 36.0)] {
                m.b(t, 0.0, y, hh, w, 1.8, 1.8, fr);
            }
            let gl = Color::new(0.65, 1.0, 0.85, 0.15);
            m.b(t, 0.0, w / 2.0 - 0.6, 7.0, w, 0.6, 18.0, gl);
            for s in [-1.0, 1.0] {
                let q = roll(&mv(t, 0.0, s * w / 4.0, 30.5), s * 0.42);
                m.b(&q, 0.0, 0.0, 0.0, w, w * 0.54, 0.5, gl);
            }
            m.b(t, 0.0, w / 2.0 + 1.0, 2.0, 12.0, 2.0, 17.0, c(0x2d6a4a));
        }
        1 => {
            // farm: raised soil beds with glowing caps, a wooden shed and a picket fence
            m.b(t, -6.0, 0.0, 2.0, s - 16.0, s - 6.0, 1.0, c(0x4a3524));
            for r in 0..4 {
                let y = -h + 12.0 + r as f32 * (s - 22.0) / 3.0;
                let bw = s - 32.0;
                m.b(t, -11.0, y, 3.0, bw, 9.0, 4.0, c(0x7a5636));
                m.b(t, -11.0, y, 6.6, bw - 2.5, 6.5, 1.0, c(0x2f2116));
                for k in 0..5 {
                    let x = -11.0 - bw / 2.0 + 5.0 + k as f32 * (bw - 10.0) / 4.0;
                    let z = 3.0 + hsh(seed, r * 5 + k, 8) * 3.0;
                    m.cyl(t, x, y, 7.0, 1.2, z, c(0xeae0cc));
                    m.cone(t, x, y, 7.0 + z, 3.8, 1.6, 2.4, col, if (k + r) % 2 == 0 { Mat::Glow } else { Mat::Plain });
                }
            }
            let q = mv(t, h - 11.0, -4.0, 2.0);
            m.b(&q, 0.0, 0.0, 0.0, 18.0, s - 20.0, 18.0, c(0x8a5a38));
            for k in 0..5 {
                m.b(&q, -9.3, -(s - 20.0) / 2.0 + 5.0 + k as f32 * (s - 30.0) / 4.0, 0.0, 0.8, 1.4, 18.0, c(0x6b4226));
            }
            let g = yaw(&q, std::f32::consts::FRAC_PI_2);
            m.gable(&g, 0.0, 0.0, 18.0, s - 16.0, 23.0, 9.0, c(0x5c3a2c), c(0x8a5a38));
            m.b(&q, 0.0, (s - 20.0) / 2.0 + 0.5, 0.0, 9.0, 1.4, 14.0, c(0x4a2e1c));
            let n = (s / 9.0) as i32;
            for i in 0..n {
                m.b(t, -h + 3.0 + i as f32 * (s - 6.0) / (n - 1) as f32, h - 1.6, 2.0, 2.6, 1.4, 8.0, c(0xd8c8a8));
            }
            m.b(t, 0.0, h - 1.6, 5.0, s - 4.0, 1.0, 1.6, c(0xd8c8a8));
            barrel(m, t, h - 10.0, h - 9.0, 2.0, 4.2, c(0x3a78a8));
        }
        2 => {
            // pill press factory: sawtooth roof, open bay with a conveyor
            let d = w * 0.62;
            let q = mv(t, 0.0, -w / 2.0 + d / 2.0, 2.0);
            m.b(&q, 0.0, 0.0, 0.0, w, d, 32.0, c(0x6a7480));
            windows(m, &q, w, d, 18.0, 7.0, 5, seed, c(0xbfe6ff));
            let n = 4;
            for k in 0..n {
                let x = -w / 2.0 + w / n as f32 * (k as f32 + 0.5);
                let a = mv(&q, x, 0.0, 32.0);
                let tilt = pitch(&mv(&a, -w / n as f32 / 2.0, 0.0, 0.0), 0.62);
                m.s(&tilt, w / n as f32 * 0.6, 0.0, 0.0, w / n as f32 * 1.2, d, 1.6, c(0x4c5661));
                m.part(&a, w / n as f32 / 2.0 - 0.8, 0.0, 0.0, 1.4, d - 4.0, 9.0, c(0xa8dcff), Mat::Glow);
            }
            let by = w / 2.0 - (w - d) / 2.0;
            m.b(t, 0.0, by, 2.0, w, 12.0, 5.0, c(0x2a2e33));
            m.b(t, 0.0, by, 7.0, w, 9.0, 0.8, c(0x14161a));
            for k in 0..7 {
                let x = -w / 2.0 + 4.0 + ((k as f32 * w / 7.0 + time * 14.0) % (w - 8.0));
                m.cyl(t, x, by, 7.8, 2.7, 2.0, col);
                m.b(t, x, by, 9.6, 4.0, 0.7, 0.4, lighten(col, 0.6));
            }
            for s in [-9.0, 9.0] {
                m.b(t, s, by, 2.0, 3.5, 13.0, 23.0, c(0xe0a020));
            }
            m.b(t, 0.0, by, 24.0, 22.0, 13.0, 5.0, c(0xe0a020));
            m.b(t, 0.0, by, 12.0 + (time * 5.0).sin().abs() * 8.0, 10.0, 8.0, 5.0, c(0xc8d0d8));
        }
        3 => {
            // three vats joined by copper pipes, on a plank deck
            m.b(t, 0.0, 0.0, 2.0, w, w, 4.0, c(0x7a5636));
            for k in 0..6 {
                m.b(t, 0.0, -w / 2.0 + k as f32 * w / 5.0, 5.6, w, 0.8, 0.6, c(0x553a22));
            }
            let pos = [(-h * 0.42, -h * 0.36, 32.0), (h * 0.44, -h * 0.30, 26.0), (-0.02 * h, h * 0.36, 22.0)];
            for (i, (x, y, z)) in pos.iter().enumerate() {
                let r = h * 0.34;
                m.cyl(t, *x, *y, 6.0, r, *z, if i == 1 { c(0xc07a44) } else { c(0xb4bcc4) });
                for b in 0..3 {
                    m.cyl(t, *x, *y, 8.0 + b as f32 * z * 0.36, r * 1.05, 1.6, c(0x6b5040));
                }
                m.cyl(t, *x, *y, 6.0 + z, r * 0.86, 0.6, col);
                m.part(t, *x, y + r * 0.95, 10.0, 3.0, 2.0, z * 0.62, col, Mat::Glow);
                for b in 0..2 {
                    let p = (time * 0.8 + b as f32 * 0.5 + i as f32 * 0.3).fract();
                    m.ball(t, x + (b as f32 - 0.5) * r * 0.8, *y, 6.4 + z + p, 2.4 * (1.0 - p), lighten(col, 0.35), Mat::Plain);
                }
            }
            let cu = c(0xd08848);
            m.bar(t, (pos[0].0, pos[0].1, 44.0), (pos[1].0, pos[1].1, 44.0), 3.0, cu, Mat::Plain);
            m.bar(t, (pos[0].0, pos[0].1, 37.0), (pos[0].0, pos[0].1, 45.4), 3.0, cu, Mat::Plain);
            m.bar(t, (pos[1].0, pos[1].1, 31.0), (pos[1].0, pos[1].1, 45.4), 3.0, cu, Mat::Plain);
            m.bar(t, (pos[1].0, pos[1].1, 36.0), (pos[2].0, pos[2].1, 27.0), 2.6, cu, Mat::Plain);
            smoke(m, t, pos[2].0, pos[2].1, 30.0, 4.5, lighten(col, 0.3), time, 0.2);
            barrel(m, t, h - 9.0, h - 10.0, 2.0, 4.6, c(0x8a5a30));
            barrel(m, t, h - 19.0, h - 8.0, 2.0, 4.6, c(0x9a6a3a));
        }
        4 => {
            // chem lab: clean white block, hazard band, glowing strip window, two domes
            m.b(t, 0.0, -2.0, 2.0, w, w - 6.0, 34.0, c(0xc9cfdc));
            m.b(t, 0.0, -2.0, 2.0, w + 1.5, w - 4.5, 4.0, c(0x4a4668));
            let n = (w / 7.0) as i32;
            for k in 0..n {
                m.b(t, -w / 2.0 + (k as f32 + 0.5) * w / n as f32, w / 2.0 - 4.4, 30.0, w / n as f32, 1.6, 4.0, if k % 2 == 0 { c(0xf0c020) } else { c(0x1a1a1e) });
            }
            m.e(t, 0.0, w / 2.0 - 4.4, 20.0, w - 12.0, 1.8, 6.0, lighten(col, 0.1 + 0.25 * pulse));
            for k in 0..5 {
                m.b(t, -w / 2.0 + 9.0 + k as f32 * (w - 18.0) / 4.0, w / 2.0 - 3.6, 19.0, 1.4, 1.8, 8.0, c(0x4a4668));
            }
            m.s(t, 0.0, -2.0, 36.0, w, w - 6.0, 1.2, c(0x5a5478));
            parapet(m, t, w, w - 4.0, 37.0, 2.4, 3.0, c(0xe4e8f0));
            for (i, (x, y)) in [(-h * 0.36, -h * 0.28), (h * 0.36, -h * 0.28)].iter().enumerate() {
                m.cyl(t, *x, *y, 37.0, h * 0.28, 4.0, c(0x8a929c));
                m.ball(t, *x, *y, 41.0, h * 0.25, if i == 0 { col } else { lighten(col, 0.25 * pulse) }, Mat::Glow);
                m.cyl(t, *x, *y, 41.0 + h * 0.22, 2.0, 4.0, c(0xd0d6dc));
            }
            fan(m, t, 0.0, h * 0.34, 37.0, 5.0, time);
            m.e(t, h - 10.0, h - 16.0, 40.0, 2.6, 2.6, 3.0, if blink(time, 1.2, 0.0) { c(0xff4040) } else { c(0x501818) });
            door(m, &mv(t, -h * 0.45, w / 2.0 - 5.0, 2.0), 0.0, 0.0, c(0x4a4668));
            smoke(m, t, h * 0.36, -h * 0.28, 50.0, 4.0, col, time, 0.6);
        }
        5 => {
            // refinery: silos with ladders, a conveyor and a delivery truck
            for (i, x) in [-h * 0.56, 0.0, h * 0.56].iter().enumerate() {
                let y = -h * 0.42;
                let (r, z) = (h * 0.26, 34.0 + (i % 2) as f32 * 6.0);
                m.cyl(t, *x, y, 2.0, r, z, c(0xd7dde4));
                for b in 0..3 {
                    m.cyl(t, *x, y, 8.0 + b as f32 * 11.0, r * 1.04, 1.4, c(0x9aa2ac));
                }
                m.cyl(t, *x, y, z - 8.0, r * 1.07, 4.0, if i == 1 { col } else { darken(col, 0.25) });
                m.cone(t, *x, y, 2.0 + z, r, r * 0.25, 5.0, c(0xaab2bc), Mat::Plain);
                for k in 0..6 {
                    m.b(t, *x, y + r, 5.0 + k as f32 * 5.0, 4.4, 1.2, 1.0, c(0x4a5058));
                }
            }
            m.b(t, 0.0, -h * 0.42, 40.0, h * 1.12, 3.0, 2.0, c(0xe0a020));
            m.b(t, 0.0, 4.0, 2.0, w, 8.0, 8.0, c(0x3a4048));
            m.b(t, 0.0, 4.0, 10.0, w, 6.5, 0.8, c(0x15171a));
            for k in 0..6 {
                let x = -w / 2.0 + 4.0 + ((k as f32 * w / 6.0 + time * 14.0) % (w - 8.0));
                m.b(t, x, 4.0, 10.8, 5.5, 5.0, 4.4, col);
            }
            let q = mv(t, -h * 0.2, h * 0.62, 2.0);
            for x in [-12.0, 0.0, 17.0] {
                for s in [-5.5, 5.5] {
                    m.b(&q, x, s, 0.0, 5.5, 2.6, 5.5, c(0x121315));
                }
            }
            m.b(&q, -5.0, 0.0, 4.0, 27.0, 13.0, 14.0, c(0xf0f0ea));
            m.b(&q, -5.0, 6.8, 8.0, 18.0, 0.6, 5.0, col);
            m.b(&q, 15.0, 0.0, 3.0, 11.0, 12.0, 12.0, c(0x2f5a96));
            m.b(&q, 18.5, 0.0, 9.0, 4.4, 12.4, 5.0, c(0x9fd0f0));
            smoke(m, t, 0.0, -h * 0.42, 48.0, 4.0, c(0xe0e4ea), time, 0.1);
        }
        7 => {
            // gun workshop: brick shop, crate belt, welding sparks
            m.b(t, 0.0, -h * 0.28, 2.0, w, w * 0.62, 30.0, c(0x7a4a3c));
            for k in 0..4 {
                m.b(t, 0.0, -h * 0.28, 7.0 + k as f32 * 7.0, w + 0.8, w * 0.62 + 0.8, 0.9, c(0x5c3429));
            }
            let q = mv(t, 0.0, -h * 0.28, 2.0);
            windows(m, &q, w, w * 0.62, 14.0, 8.0, 4, seed, c(0xffb860));
            m.s(&q, 0.0, 0.0, 30.0, w, w * 0.62, 1.4, c(0x4a5044));
            parapet(m, &q, w + 2.0, w * 0.62 + 2.0, 31.0, 2.6, 3.0, c(0x8e6656));
            m.b(&q, -w * 0.3, -6.0, 31.0, 9.0, 9.0, 13.0, c(0x8a4a3a));
            smoke(m, &q, -w * 0.3, -6.0, 44.0, 4.0, c(0x90959c), time, 0.4);
            fan(m, &q, w * 0.2, 0.0, 31.0, 5.0, time);
            let by = h * 0.36;
            m.b(t, 0.0, by, 2.0, w, 11.0, 5.0, c(0x2a2d28));
            for k in 0..4 {
                let x = -w / 2.0 + 6.0 + ((k as f32 * w / 4.0 + time * 12.0) % (w - 12.0));
                crate_box(m, t, x, by, 7.0, 7.5, c(0x9a7a4a));
            }
            for (x, y, z) in [(h - 18.0, h - 8.0, 2.0), (h - 8.0, h - 8.0, 2.0), (h - 13.0, h - 8.0, 11.0)] {
                crate_box(m, t, x, y, z, 9.0, if z > 5.0 { col } else { c(0x8a744a) });
            }
            m.b(t, -h + 16.0, h - 8.0, 2.0, 22.0, 8.0, 8.0, c(0x5a6068));
            m.b(t, -h + 16.0, h - 8.0, 10.0, 12.0, 2.4, 2.2, c(0x15171a));
            if blink(time, 2.3, 0.4) {
                for k in 0..5 {
                    let a = k as f32 * 1.2 + time * 9.0;
                    m.e(t, -h + 16.0 + a.cos() * 5.0, h - 8.0 + a.sin() * 4.0, 13.0 + (a * 2.0).sin() * 3.0, 1.2, 1.2, 1.2, c(0xffe890));
                }
            }
        }
        8 => {
            // high-tech plant: dark hull, glowing reactor with turning fins
            m.b(t, 0.0, 0.0, 2.0, w, w, 18.0, c(0x353d48));
            windows(m, &mv(t, 0.0, 0.0, 2.0), w, w, 8.0, 5.0, 6, seed, lighten(col, 0.3));
            m.s(t, 0.0, 0.0, 20.0, w, w, 1.2, c(0x2a3038));
            parapet(m, t, w + 2.0, w + 2.0, 20.0, 3.0, 3.6, c(0x505c6a));
            for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let (x, y) = (x * (h - 12.0), y * (h - 12.0));
                m.cyl(t, x, y, 21.0, 5.0, 15.0, c(0x566270));
                m.cyl(t, x, y, 27.0, 5.3, 3.0, col);
                m.e(t, x, y, 36.0, 4.0, 4.0, 2.0, col);
                m.bar(t, (x, y, 24.0), (0.0, 0.0, 24.0), 2.6, c(0x6a7684), Mat::Plain);
            }
            let r = s * 0.2;
            m.cyl(t, 0.0, 0.0, 21.0, r * 1.25, 4.0, c(0x15181c));
            m.cone(t, 0.0, 0.0, 25.0, r, r * 0.72, 14.0, lighten(col, 0.2 * pulse), Mat::Glow);
            m.cyl(t, 0.0, 0.0, 39.0, r * 0.9, 3.0, c(0x6a7684));
            let q = yaw(&mv(t, 0.0, 0.0, 30.0), time * 1.4);
            for k in 0..3 {
                let q = yaw(&q, k as f32 * 2.094);
                m.b(&q, r * 1.15, 0.0, -5.0, 3.0, 3.0, 14.0, c(0xdfe6ee));
            }
        }
        _ => {
            // gas canisters on racks, an office box and a forklift
            for r in 0..2 {
                let y = -h + 13.0 + r as f32 * 19.0;
                m.b(t, 0.0, y, 2.0, w, 13.0, 2.4, c(0x3a4048));
                for s in [-1.0, 1.0] {
                    m.b(t, s * (w / 2.0 - 0.7), y, 2.0, 2.0, 13.4, 25.0, c(0xe07a20));
                }
                m.b(t, 0.0, y + 6.0, 14.0, w, 1.4, 1.4, c(0xe07a20));
                let n = (w / 10.5) as i32;
                for k in 0..n {
                    let x = -w / 2.0 + 7.0 + k as f32 * (w - 14.0) / (n - 1) as f32;
                    let cc = if (k + r as i32) % 3 == 0 { col } else { c(0xc4ccd4) };
                    m.cyl(t, x, y, 4.4, 4.0, 15.0, cc);
                    m.cone(t, x, y, 19.4, 4.0, 1.6, 3.0, cc, Mat::Plain);
                    m.cyl(t, x, y, 22.4, 1.4, 2.4, c(0x4a5058));
                    m.cyl(t, x, y, 9.0, 4.15, 2.0, dk);
                }
            }
            let q = mv(t, -h + 16.0, h - 14.0, 2.0);
            m.b(&q, 0.0, 0.0, 0.0, 22.0, 18.0, 18.0, c(0x8a949e));
            m.s(&q, 0.0, 0.0, 18.0, 24.0, 20.0, 2.0, c(0x4a525c));
            m.e(&q, 0.0, 9.4, 8.0, 14.0, 1.0, 6.0, warm());
            let x = h * 0.35 + (time * 0.7).sin() * 8.0;
            let q = mv(t, x, h - 13.0, 2.0);
            m.b(&q, -2.0, 0.0, 2.0, 14.0, 9.0, 7.0, c(0xffb020));
            for (a, b) in [(-7.0, -4.0), (4.0, -4.0), (-7.0, 4.0), (4.0, 4.0)] {
                m.b(&q, a, b, 0.0, 4.5, 2.4, 4.5, c(0x15171a));
            }
            m.b(&q, 5.5, 0.0, 1.0, 1.6, 8.0, 20.0, c(0x3a3f46));
            m.b(&q, 10.0, 0.0, 2.0, 8.0, 6.0, 1.0, c(0x3a3f46));
            m.cyl(&q, 10.0, 0.0, 3.0, 3.0, 8.0, col);
            m.b(&q, -3.0, 0.0, 17.0, 10.0, 9.0, 1.2, c(0x3a3f46));
            for s in [-3.8, 3.8] {
                m.b(&q, -7.0, s, 9.0, 1.2, 1.2, 8.0, c(0x3a3f46));
            }
        }
    }
    // product-coloured sign on posts by the street
    m.b(t, 0.0, h - 1.4, 2.0, 2.0, 1.6, 8.0, c(0x2a2e33));
    m.b(t, 0.0, h - 0.8, 9.0, s * 0.42, 1.6, 8.0, c(0x15171b));
    m.e(t, 0.0, h + 0.2, 10.4, s * 0.42 - 3.0, 1.0, 5.2, col);
    // finished goods on a pallet
    let cyc = (time * 0.12 + seed as f32 * 0.37).fract();
    m.b(t, h + 8.0, h - 10.0, 0.4, 13.0, 14.0, 2.0, c(0x9a744a));
    for k in 0..((cyc * 7.0) as i32).min(6) {
        crate_box(m, t, h + 5.0 + (k % 2) as f32 * 6.0, h - 13.5 + ((k / 2) % 2) as f32 * 6.5, 2.4 + (k / 4) as f32 * 5.7, 5.4, if k % 3 == 0 { col } else { c(0xc8b088) });
    }
}

/// Storefront. `owner` is the owning gang's colour (None = for sale).
pub fn front(m: &mut M, t: &T, k: u8, owner: Option<Color>, time: f32) {
    let pal: [(u32, u32, u32); 10] = [
        (0x7f97ad, 0x3aa0ff, 0xbfe3ff),
        (0xb0875a, 0xff9a2a, 0xffe08a),
        (0xb892a6, 0xff6ab8, 0xffd0ea),
        (0x6f97a6, 0x29c6ff, 0xd8f6ff),
        (0xa8644e, 0xe03a2a, 0xfff2d8),
        (0xb89458, 0xffa030, 0xffe0a0),
        (0x4a4378, 0x8a5aff, 0xff4df0),
        (0x3a3154, 0xb04dff, 0x4dfff0),
        (0x8494a8, 0x9fb2c6, 0xe8eef5),
        (0x8a6a30, 0xffc63d, 0xfff0b0),
    ];
    let k = k.min(9);
    let open = owner.is_some();
    let (wall, awn, glow) = (c(pal[k as usize].0), c(pal[k as usize].1), c(pal[k as usize].2));
    let wall = if open { wall } else { darken(wall, 0.3) };
    // apron with parking bays
    m.s(t, 0.0, 2.0, 0.0, 108.0, 100.0, 1.2, c(0x3a3e44));
    for i in 0..5 {
        m.b(t, -48.0 + i as f32 * 24.0, 43.0, 1.2, 1.4, 14.0, 0.3, c(0xc8c8b8));
    }
    let (w, d, h) = (76.0, 60.0, 34.0);
    let q = mv(t, 0.0, -8.0, 1.2);
    m.b(&q, 0.0, 0.0, 0.0, w, d, h, wall);
    m.b(&q, 0.0, 0.0, 0.0, w + 1.6, d + 1.6, 5.0, darken(wall, 0.35));
    m.s(&q, 0.0, 0.0, h, w, d, 1.0, darken(wall, 0.3));
    parapet(m, &q, w + 2.0, d + 2.0, h, 3.0, 4.0, lighten(wall, 0.12));
    let fy = d / 2.0;
    // glass shopfront with shelves behind it
    let gl = if open { lighten(glow, 0.1) } else { c(0x1c2126) };
    let gm = if open { Mat::Glow } else { Mat::Plain };
    for x in [-24.0, 24.0] {
        m.b(&q, x, fy + 0.4, 5.0, 25.0, 1.2, 16.0, c(0xd8dee4));
        m.part(&q, x, fy + 0.9, 6.4, 22.0, 1.2, 13.0, darken(gl, 0.12), gm);
        for s in 0..3 {
            m.b(&q, x - 7.0 + s as f32 * 7.0, fy + 1.4, 6.4, 4.4, 1.0, 5.0 + ((s + k as i32) % 3) as f32 * 1.8, darken(awn, 0.35));
        }
    }
    door(m, &q, 0.0, fy, darken(awn, 0.45));
    // striped awning
    for i in 0..9 {
        let x = -w / 2.0 + (i as f32 + 0.5) * w / 9.0;
        let col = if i % 2 == 0 { awn } else { c(0xf4f0e6) };
        let a = roll(&mv(&q, x, fy, 26.0), 0.5);
        m.b(&a, 0.0, 6.0, 0.0, w / 9.0, 13.0, 1.4, if open { col } else { darken(col, 0.35) });
        m.b(&q, x, fy + 11.4, 18.2, w / 9.0, 1.2, 3.0, if open { darken(col, 0.1) } else { darken(col, 0.4) });
    }
    // lit sign board over the roof edge
    m.b(&q, 0.0, fy - 1.0, h + 3.0, 50.0, 2.6, 12.0, c(0x15171b));
    if open {
        m.e(&q, 0.0, fy + 0.6, h + 4.6, 46.0, 1.2, 8.8, glow);
        for i in 0..5 {
            m.b(&q, -16.0 + i as f32 * 8.0, fy + 1.4, h + 6.2, 5.0, 0.8, 5.6, darken(awn, 0.35));
        }
        let n = 12;
        for i in 0..n {
            let on = (i + (time * 5.0) as usize) % 3 == 0;
            m.e(&q, -24.0 + i as f32 * 48.0 / (n - 1) as f32, fy + 0.6, h + 14.6, 1.8, 1.8, 1.8, if on { c(0xfff3b0) } else { darken(awn, 0.3) });
        }
    }
    let top = h + 1.0;
    match k {
        0 => {
            // laundromat: giant washer drum on the roof
            let r = roll(&mv(&q, 0.0, 2.0, top + 13.0), std::f32::consts::FRAC_PI_2);
            m.b(&q, 0.0, -8.0, top, 30.0, 20.0, 26.0, c(0xe8ecf0));
            m.cyl(&r, 0.0, 0.0, 0.0, 10.0, 1.6, c(0x9aa4ae));
            m.cone(&r, 0.0, 0.0, 1.6, 7.6, 7.6, 0.8, c(0x4ab0ff), Mat::Glow);
            for i in 0..3 {
                let a = time * 4.0 + i as f32 * 2.1;
                m.b(&r, a.cos() * 4.0, a.sin() * 4.0, 2.2, 3.4, 3.4, 1.0, c(0xf4f8ff));
            }
            m.b(&q, 9.0, 2.6, top + 21.0, 5.0, 1.0, 2.6, c(0xff9a2a));
        }
        1 => {
            // taco: a huge taco on top, string lights over picnic tables
            let a = mv(&q, 0.0, -6.0, top);
            for s in [-1.0, 1.0] {
                let f = roll(&mv(&a, 0.0, s * 5.0, 0.0), -s * 0.22);
                for (w, z, l) in [(32.0, 0.0, 7.0), (27.0, 7.0, 6.0), (17.0, 13.0, 5.0)] {
                    m.b(&f, 0.0, 0.0, z, w, 3.0, l, c(0xf2b84a));
                }
            }
            for i in 0..6 {
                m.b(&a, -12.0 + i as f32 * 4.8, 0.0, 10.0 + (2.5 - (i as f32 - 2.5).abs()) * 2.4, 5.0, 7.0, 5.0, [c(0x5aa83a), c(0xd84030), c(0x8a5030)][i % 3]);
            }
            for x in [-38.0, 38.0] {
                m.b(t, x, 45.0, 1.0, 10.0, 6.0, 6.0, c(0x8a5a34));
            }
        }
        2 => {
            // nail salon: polish bottle
            m.b(&q, 0.0, -8.0, top, 18.0, 14.0, 16.0, awn);
            m.b(&q, -4.0, -0.8, top + 3.0, 4.0, 1.0, 9.0, lighten(awn, 0.5));
            m.cyl(&q, 0.0, -8.0, top + 16.0, 4.6, 14.0, c(0x18181c));
            fan(m, &q, 26.0, -14.0, top, 5.0, time);
        }
        3 => {
            // car wash: brushes beside an open bay, a car rolling through
            for (x, col) in [(-30.0, c(0x29c6ff)), (30.0, c(0xff5a8a))] {
                let b = yaw(&mv(t, x, 42.0, 1.2), time * 3.0);
                m.cyl(&b, 0.0, 0.0, 0.0, 1.6, 24.0, c(0xd8dee4));
                for i in 0..4 {
                    let b = yaw(&b, i as f32 * 0.8);
                    m.b(&b, 0.0, 0.0, 3.0, 11.0, 2.2, 18.0, if i % 2 == 0 { col } else { lighten(col, 0.4) });
                }
            }
            let x = -26.0 + (time * 9.0) % 52.0;
            car_t(m, &mv(t, x, 42.0, 1.2), c(0xcc3333));
            for i in 0..6 {
                let p = (time * 0.6 + i as f32 * 0.17).fract();
                m.ball(t, -20.0 + i as f32 * 8.0, 38.0 + (i % 2) as f32 * 8.0, 12.0 + p * 14.0, 2.6 * (1.0 - p), Color::new(0.8, 0.95, 1.0, 0.6), Mat::Plain);
            }
        }
        4 => {
            // pizzeria: slice sign and a smoking brick oven
            let a = mv(&q, -6.0, -6.0, top);
            for (i, w) in [26.0, 20.0, 14.0, 8.0].iter().enumerate() {
                let z = 24.0 - i as f32 * 7.0;
                m.b(&a, 0.0, 0.0, z - 4.0, *w, 5.0, 7.0, c(0xffc850));
            }
            m.b(&a, 0.0, 0.0, 27.0, 30.0, 7.0, 5.0, c(0xb06a34));
            for (x, z) in [(-6.0, 20.0), (5.0, 22.0), (0.0, 12.0)] {
                m.b(&a, x, 2.8, z, 5.0, 1.0, 5.0, c(0xc8302a));
            }
            m.b(&q, 27.0, -14.0, top, 12.0, 12.0, 14.0, c(0x8a4a38));
            m.b(&q, 27.0, -14.0, top + 14.0, 14.0, 14.0, 2.0, c(0x5a3228));
            smoke(m, &q, 27.0, -14.0, top + 16.0, 4.0, c(0xb0b4ba), time, 0.0);
        }
        5 => {
            // tanning: blocky sun
            let a = mv(&q, 0.0, -6.0, top + 15.0);
            m.ball(&a, 0.0, 0.0, 0.0, 8.5, c(0xffc030), Mat::Glow);
            for i in 0..8 {
                let r = pitch(&a, i as f32 * std::f32::consts::FRAC_PI_4 + time * 0.4);
                m.e(&r, 0.0, 0.0, 10.5, 2.6, 2.6, 6.0, c(0xff8a20));
            }
            m.b(&q, 0.0, -6.0, top, 3.0, 3.0, 8.0, c(0x4a4a4a));
        }
        6 => {
            // arcade: giant cabinet with a running screen
            m.b(&q, 0.0, -8.0, top, 26.0, 16.0, 27.0, c(0x2a2454));
            m.b(&q, 0.0, 1.6, top, 26.0, 6.0, 10.0, c(0x3a3274));
            m.part(&q, 0.0, 0.4, top + 12.0, 20.0, 1.2, 11.0, c(0x101830), Mat::Glow);
            for i in 0..6 {
                let p = ((time * 1.2 + i as f32 * 0.37).fract() * 16.0) - 8.0;
                m.e(&q, p, 1.2, top + 13.5 + (i % 3) as f32 * 3.0, 2.0, 0.8, 2.0, [c(0xff4df0), c(0x4dfff0), c(0xffe04d)][i % 3]);
            }
            m.e(&q, 0.0, 0.6, top + 24.0, 24.0, 1.2, 3.0, c(0xff4df0));
            m.ball(&q, -6.0, 3.0, top + 13.0, 2.0, c(0xff3030), Mat::Plain);
            neon(m, &q, w, d, h - 3.0, c(0x8a5aff));
        }
        7 => {
            // nightclub: sweeping beams, neon tubes and the queue outside
            let fl = 0.5 + 0.5 * (time * 4.0).sin();
            neon(m, &q, w, d, h - 3.0, lighten(c(0xb04dff), fl * 0.4));
            neon(m, &q, w, d, 3.0, c(0x4dfff0));
            for i in 0..2 {
                let a = yaw(&mv(&q, -18.0 + i as f32 * 36.0, -8.0, top), time * 0.9 + i as f32 * 3.14);
                m.cyl(&a, 0.0, 0.0, 0.0, 4.0, 5.0, c(0x2a2a34));
                let b = pitch(&mv(&a, 0.0, 0.0, 6.0), -0.7);
                if open {
                    m.cone(&b, 0.0, 0.0, 0.0, 2.4, 13.0, 70.0, Color::new(0.8, 0.5, 1.0, 0.10), Mat::Glow);
                }
                m.ball(&a, 0.0, 0.0, 6.0, 3.0, c(0xf0d8ff), Mat::Glow);
            }
            m.ball(&q, 0.0, -8.0, top + 13.0, 7.0, if blink(time, 2.0, 0.0) { c(0xd8e4f4) } else { c(0xb0c0e0) }, Mat::Plain);
            m.b(&q, 0.0, -8.0, top, 2.0, 2.0, 8.0, c(0x2a2a34));
            if open {
                for i in 0..5 {
                    person(m, &yaw(&scl(&mv(t, -44.0 + i as f32 * 8.5, 41.0, 1.2), 0.62), 0.0), i * 7 + 3, (time * 3.0 + i as f32).sin() * 0.12);
                }
                m.b(t, -27.0, 46.5, 1.2, 44.0, 1.0, 0.5, c(0x8a1c2a));
                for i in 0..4 {
                    m.b(t, -48.0 + i as f32 * 14.0, 47.0, 1.2, 1.6, 1.6, 10.0, c(GOLD));
                }
            }
        }
        8 => {
            // real estate: model house and a sale sign
            m.b(&q, 0.0, -8.0, top, 22.0, 16.0, 12.0, c(0xf0ece0));
            m.gable(&q, 0.0, -8.0, top + 12.0, 26.0, 20.0, 9.0, c(0xc83a30), c(0xf0ece0));
            m.b(&q, 0.0, 0.4, top, 6.0, 1.0, 9.0, c(0x3a5a8a));
            m.b(t, 44.0, 38.0, 1.0, 2.0, 2.0, 20.0, c(0xe8e8e8));
            m.b(t, 41.0, 39.0, 10.0, 14.0, 1.6, 9.0, c(0xd03030));
        }
        _ => {
            // casino: gold tower with dice and chasing bulbs, fountain in front
            m.b(&q, 0.0, -8.0, top, 34.0, 24.0, 10.0, c(0xd8a830));
            m.b(&q, 0.0, -8.0, top + 10.0, 24.0, 16.0, 8.0, c(0xffd04a));
            for (i, x) in [-8.0, 9.0].iter().enumerate() {
                let a = yaw(&mv(&q, *x, -8.0, top + 18.0), 0.4 + i as f32 * 0.6);
                m.b(&a, 0.0, 0.0, 0.0, 11.0, 11.0, 11.0, c(0xf8f8f4));
                for (px, pz) in [(-3.0, 2.0), (0.0, 4.6), (3.0, 7.4)] {
                    m.b(&a, px, 5.4, pz, 1.8, 0.8, 1.8, c(0xc02020));
                }
                for (px, py) in [(-2.6, -2.6), (2.6, 2.6)] {
                    m.b(&a, px, py, 11.0, 2.0, 2.0, 0.4, c(0xc02020));
                }
            }
            let n = 16;
            for i in 0..n {
                let on = (i + (time * 8.0) as usize) % 3 == 0;
                m.e(&q, -w / 2.0 + i as f32 * w / (n - 1) as f32, fy + 1.0, h + 1.0, 2.0, 2.0, 2.0, if on { c(0xfff4c0) } else { c(0xa07820) });
            }
            m.cyl(t, -42.0, 40.0, 1.0, 9.0, 4.0, c(0xd8d0c0));
            m.cone(t, -42.0, 40.0, 5.0, 7.6, 7.6, 0.4, c(0x4ab8ff), Mat::Glow);
            m.cone(t, -42.0, 40.0, 5.0, 1.0, 2.4, 9.0 + (time * 4.0).sin() * 2.0, Color::new(0.8, 0.95, 1.0, 0.7), Mat::Plain);
        }
    }
    m.b(t, 45.0, -20.0, 1.0, 12.0, 18.0, 11.0, c(0x2f6a44));
    m.b(t, 45.0, -20.0, 12.0, 13.0, 19.0, 1.6, c(0x24503a));
    match owner {
        Some(oc) => {
            m.e(&q, 0.0, fy + 1.0, 23.5, w + 2.0, 1.4, 1.6, oc);
            flag(m, &q, -w / 2.0 + 5.0, -d / 2.0 + 6.0, h, 26.0, oc, time);
        }
        None => {
            // boarded up
            for x in [-24.0, 24.0] {
                for (a, z) in [(0.35, 12.0), (-0.3, 13.0)] {
                    let b = pitch(&mv(&q, x, fy + 2.6, z), a);
                    m.b(&b, 0.0, 0.0, -2.0, 26.0, 1.2, 4.2, c(0xa87a4a));
                }
            }
            m.b(&q, 0.0, fy + 0.8, h + 4.4, 46.0, 1.4, 9.6, c(0xf4f2ea));
            m.b(&q, 0.0, fy + 1.4, h + 9.0, 40.0, 1.2, 3.6, c(0xd83030));
            m.b(&q, 0.0, fy + 1.4, h + 5.6, 28.0, 1.2, 1.8, c(0x3a3a3a));
        }
    }
}

/// A plain citizen, randomly dressed.
pub fn person(m: &mut M, t: &T, seed: i32, step: impl Into<Step>) {
    person_up(m, t, seed, step, 0.0);
}
/// The same with both hands this far up (0: they just swing).
pub fn person_up(m: &mut M, t: &T, seed: i32, step: impl Into<Step>, hands: f32) {
    let walk = step.into();
    let r = |k: u32| hsh(seed, 17, k);
    let shirt = [c(0x3f78c8), c(0xc84848), c(0x6a6f78), c(0xd8a040), c(0x46a070), c(0xe8e4da), c(0x8a5ac0)][(r(1) * 6.99) as usize];
    let pants = [c(0x2f3a58), c(0x2a2c32), c(0x6a5840)][(r(2) * 2.99) as usize];
    let skin = c(SKINS[(r(3) * 3.99) as usize]);
    let up = figure(m, t, &Body { shirt, pants, skin, sleeve: darken(shirt, 0.06), shoe: c(0x1c1c20) }, &Pose { walk, right: hands - walk.s * if hands > 0.0 { 0.2 } else { 0.8 }, left: hands + walk.s * if hands > 0.0 { 0.2 } else { 0.8 }, ..Default::default() }).2;
    let t = &up;
    let hair = [c(0x2a1c14), c(0x5a3a20), c(0xd8b060), c(0x15151a)][(r(4) * 3.99) as usize];
    if r(5) < 0.3 {
        m.cyl(t, 0.0, 0.0, 33.4, 5.3, 2.8, shirt);
        m.b(t, 6.0, 0.0, 33.4, 4.4, 7.4, 0.9, darken(shirt, 0.2));
    } else {
        m.b(t, -1.2, 0.0, 33.6, 9.2, 10.4, 3.0, hair);
        m.b(t, -4.2, 0.0, 28.0, 2.4, 10.4, 6.0, hair);
    }
}

pub fn jet(m: &mut M, t: &T, col: Color) {
    let w = c(0xeef2f6);
    m.b(t, 0.0, 0.0, 4.0, 40.0, 7.0, 7.0, w);
    m.b(t, 22.0, 0.0, 4.6, 6.0, 5.0, 5.0, w);
    m.b(t, 19.0, 0.0, 8.0, 5.0, 6.4, 3.2, c(0x24344a));
    m.b(t, 0.0, 0.0, 6.4, 40.4, 7.4, 1.6, col);
    for s in [-1.0, 1.0] {
        let q = yaw(&mv(t, 2.0, s * 3.0, 5.0), s * 0.45);
        m.b(&q, 0.0, s * 11.0, 0.0, 10.0, 22.0, 1.6, c(0xd4dce4));
        m.b(t, -8.0, s * 6.0, 3.0, 10.0, 4.4, 4.4, c(0x9aa4ae));
        m.b(t, -18.0, s * 5.0, 8.0, 6.0, 9.0, 1.2, c(0xd4dce4));
        m.b(t, 3.0, s * 4.0, 0.0, 3.0, 1.6, 4.0, c(0x15171a));
    }
    m.b(t, -18.0, 0.0, 10.0, 7.0, 1.6, 10.0, col);
    m.b(t, 16.0, 0.0, 0.0, 2.6, 1.6, 4.0, c(0x15171a));
}

fn airstrip(m: &mut M, t: &T, fc: Color, time: f32) {
    let h = 65.0;
    m.s(t, 0.0, 0.0, 0.0, 130.0, 130.0, 1.4, c(0x40464c));
    m.b(t, 0.0, 0.0, 1.4, 130.0, 44.0, 0.5, c(0x24272b));
    for k in 0..7 {
        m.b(t, -h + 12.0 + k as f32 * 18.0, 0.0, 1.9, 10.0, 2.6, 0.3, c(0xe8e8e0));
    }
    for i in 0..4 {
        m.b(t, -h + 8.0, -15.0 + i as f32 * 10.0, 1.9, 9.0, 4.0, 0.3, c(0xe8e8e0));
    }
    for i in 0..9 {
        let on = ((time * 4.0 - i as f32 * 0.4) % 3.0) < 0.6;
        for s in [-24.0, 24.0] {
            m.e(t, -h + 4.0 + i as f32 * 15.5, s, 1.4, 2.6, 2.6, 2.6, if on { c(0xfff0a0) } else { c(0x7a6a40) });
        }
    }
    // hangar with an arched roof, control tower
    let q = mv(t, -26.0, 45.0, 1.4);
    m.b(&q, 0.0, 0.0, 0.0, 62.0, 30.0, 14.0, c(0x7a8490));
    for (w, z) in [(30.0, 14.0), (24.0, 18.0), (14.0, 22.0)] {
        m.s(&q, 0.0, 0.0, z, 62.0, w, 4.0, c(0x8e99a6));
    }
    m.b(&q, 0.0, 15.4, 0.0, 44.0, 1.2, 13.0, c(0x2a2e34));
    for i in 0..5 {
        m.e(&q, -18.0 + i as f32 * 9.0, 16.0, 13.6, 5.0, 1.0, 1.4, warm());
    }
    let q = mv(t, 32.0, 44.0, 1.4);
    m.b(&q, 0.0, 0.0, 0.0, 14.0, 14.0, 28.0, c(0xd8dce0));
    m.b(&q, 0.0, 0.0, 8.0, 14.6, 14.6, 4.0, fc);
    m.cone(&q, 0.0, 0.0, 28.0, 8.0, 12.0, 8.0, c(0x8fd8ff), Mat::Glow);
    m.cyl(&q, 0.0, 0.0, 36.0, 12.5, 2.0, c(0x4a525c));
    m.b(&q, 0.0, 0.0, 38.0, 1.4, 1.4, 12.0, c(0xc8ced4));
    m.e(&q, 0.0, 0.0, 50.0, 2.6, 2.6, 2.6, if blink(time, 1.0, 0.0) { c(0xff4040) } else { c(0x501818) });
    m.b(t, 50.0, -42.0, 1.4, 1.6, 1.6, 18.0, c(0xc8ced4));
    for k in 0..3 {
        m.b(t, 53.0 + k as f32 * 4.5, -42.0 + (time * 2.0 + k as f32).sin(), 15.0, 4.5, 4.4 - k as f32, 4.4 - k as f32, if k % 2 == 0 { c(0xff7a30) } else { WHITE });
    }
    jet(m, &mv(t, -26.0, -43.0, 1.4), fc);
    barrel(m, t, 12.0, 34.0, 1.4, 4.6, c(0xd04030));
    barrel(m, t, 12.0, 44.0, 1.4, 4.6, c(0xd04030));
    m.b(t, 0.0, -h + 2.0, 1.4, 130.0, 3.0, 3.0, fc);
}

fn container(m: &mut M, t: &T, x: f32, y: f32, h: f32, col: Color) {
    m.b(t, x, y, h, 18.5, 9.0, 9.0, col);
    for k in 0..5 {
        m.b(t, x - 7.4 + k as f32 * 3.7, y + 4.6, h + 0.8, 1.2, 0.8, 7.4, darken(col, 0.28));
    }
    m.b(t, x, y, h + 8.6, 18.9, 9.4, 0.8, lighten(col, 0.14));
}

pub fn ship(m: &mut M, t: &T, len: f32) {
    let hull = c(0x30363e);
    m.b(t, 0.0, 0.0, 0.0, len, 26.0, 7.0, hull);
    m.b(t, 0.0, 0.0, 0.2, len + 1.0, 26.8, 2.4, c(0xa82c24));
    m.b(t, len / 2.0 + 4.0, 0.0, 1.0, 10.0, 16.0, 7.0, hull);
    m.b(t, len / 2.0 + 10.0, 0.0, 3.0, 6.0, 8.0, 6.0, hull);
    let cols = [c(0xd04434), c(0x2e86c1), c(0xf39c12), c(0x27ae60), c(0x9a52c0), c(0xd8dce0)];
    let n = ((len - 34.0) / 19.5) as i32;
    for i in 0..n {
        for j in 0..2 {
            let x = len / 2.0 - 12.0 - i as f32 * 19.5;
            container(m, t, x, -5.0 + j as f32 * 10.0, 7.0, cols[((i * 2 + j) % 6) as usize]);
            if (i + j) % 2 == 0 {
                container(m, t, x, -5.0 + j as f32 * 10.0, 16.6, cols[((i + j * 3 + 2) % 6) as usize]);
            }
        }
    }
    let q = mv(t, -len / 2.0 + 10.0, 0.0, 7.0);
    m.b(&q, 0.0, 0.0, 0.0, 14.0, 22.0, 16.0, c(0xeef0f2));
    m.e(&q, 7.2, 0.0, 10.0, 1.0, 19.0, 3.4, c(0xffe0a0));
    m.e(&q, 0.0, 11.2, 10.0, 11.0, 1.0, 3.4, c(0xffe0a0));
    m.s(&q, 0.0, 0.0, 16.0, 16.0, 24.0, 1.4, c(0xc8ced4));
    m.cyl(&q, -2.0, 0.0, 17.0, 3.4, 9.0, c(0xd04434));
}

fn port(m: &mut M, t: &T, fc: Color, time: f32) {
    let h = 70.0;
    m.s(t, 0.0, 20.0, 0.0, 140.0, 100.0, 2.4, c(0x4a5056));
    m.b(t, 0.0, -50.0, 0.0, 140.0, 40.0, 0.5, c(0x1f4a74));
    for i in 0..8 {
        let x = -h + 6.0 + ((i as f32 * 17.0 + time * 6.0) % 128.0);
        m.b(t, x, -66.0 + (i % 4) as f32 * 11.0, 0.5, 8.0, 1.2, 0.3, c(0x7fb4d8));
    }
    ship(m, &mv(t, -4.0, -51.0, (time * 1.2).sin() * 0.5 + 0.4), 100.0);
    for i in 0..6 {
        m.cyl(t, -60.0 + i as f32 * 24.0, -27.0, 2.4, 1.8, 4.0, c(0xe0b020));
    }
    // gantry crane travelling along the quay
    let cx = -20.0 + (time * 0.4).sin() * 40.0;
    let y = c(0xffc63d);
    let q = mv(t, cx, 0.0, 0.0);
    for x in [-9.0, 9.0] {
        for yy in [-24.0, -6.0] {
            m.b(&q, x, yy, 2.4, 2.6, 2.6, 40.0, y);
        }
        m.bar(&q, (x, -24.0, 8.0), (x, -6.0, 38.0), 1.6, darken(y, 0.2), Mat::Plain);
    }
    m.b(&q, 0.0, -15.0, 22.0, 20.0, 2.4, 2.4, y);
    m.b(&q, 0.0, -34.0, 42.0, 5.0, 70.0, 4.0, y);
    let ty = -50.0 + (time * 0.9).cos() * 16.0;
    m.b(&q, 0.0, ty, 38.5, 8.0, 7.0, 4.0, c(0x3a3f46));
    m.b(&q, 0.0, ty, 28.0, 0.8, 0.8, 11.0, c(0x1a1c1f));
    container(m, &q, 0.0, ty, 20.0, c(0x27ae60));
    let cols = [c(0xc0392b), c(0x2e86c1), c(0xf39c12), c(0x27ae60), c(0x8e44ad), c(0xd0d3d4)];
    for r in 0..3 {
        for k in 0..6 {
            let n = 1 + ((r * 3 + k * 5) % 3);
            for l in 0..n {
                container(m, t, -h + 14.0 + k as f32 * 22.4, 14.0 + r as f32 * 19.0, 2.4 + l as f32 * 9.6, cols[((r * 6 + k * 5 + l) % 6) as usize]);
            }
        }
    }
    m.b(t, 0.0, h - 2.0, 2.4, 140.0, 3.0, 3.0, fc);
}

fn lux(m: &mut M, t: &T, i: u8, fc: Color, time: f32) {
    let gold = c(GOLD);
    match i {
        0 => {
            // penthouse tower with a rooftop pool
            m.s(t, 0.0, 0.0, 0.0, 72.0, 72.0, 2.0, c(0x4a5260));
            m.b(t, 0.0, 0.0, 2.0, 58.0, 54.0, 64.0, c(0x44506a));
            for k in 0..5 {
                windows(m, &mv(t, 0.0, 0.0, 2.0), 58.0, 54.0, 6.0 + k as f32 * 11.5, 7.0, 6, k * 5, if k % 2 == 0 { warm() } else { c(0xbfe4ff) });
                m.b(t, 0.0, 0.0, 14.0 + k as f32 * 11.5, 60.0, 56.0, 1.4, gold);
            }
            m.s(t, 0.0, 0.0, 66.0, 58.0, 54.0, 1.4, c(0x8a745a));
            parapet(m, t, 60.0, 56.0, 66.0, 2.4, 5.0, gold);
            m.b(t, -8.0, 8.0, 67.0, 32.0, 20.0, 2.6, c(0xe8ecf0));
            m.part(t, -8.0, 8.0, 69.6, 28.0, 16.0, 0.4, lighten(c(0x2fb6e8), 0.12 + 0.1 * (time * 2.0).sin()), Mat::Glow);
            m.b(t, 8.0, -15.0, 67.0, 32.0, 16.0, 13.0, c(0xf0ece4));
            m.e(t, 8.0, -6.8, 70.0, 26.0, 1.0, 8.0, warm());
            m.s(t, 8.0, -15.0, 80.0, 36.0, 20.0, 1.6, c(0x2a2f38));
            for k in 0..2 {
                m.b(t, 20.0, 4.0 + k as f32 * 9.0, 67.0, 8.0, 4.0, 2.0, WHITE);
            }
        }
        1 => {
            // superyacht
            m.b(t, 0.0, 0.0, 0.0, 84.0, 56.0, 0.8, c(0x226a94));
            for k in 0..5 {
                m.b(t, -30.0 + k as f32 * 15.0, -22.0 + (k % 2) as f32 * 44.0, 0.8, 9.0, 1.2, 0.3, c(0x8ecbe8));
            }
            let q = mv(t, 0.0, 0.0, 0.6 + (time * 1.3).sin() * 0.5);
            m.b(&q, -3.0, 0.0, 0.0, 60.0, 20.0, 8.0, c(0xf8fafc));
            m.b(&q, 30.0, 0.0, 1.5, 10.0, 13.0, 7.0, c(0xf8fafc));
            m.b(&q, 37.0, 0.0, 3.5, 6.0, 6.0, 5.0, c(0xf8fafc));
            m.b(&q, -3.0, 0.0, 1.4, 60.6, 20.6, 1.6, c(0x1b2a4a));
            m.s(&q, -3.0, 0.0, 8.0, 58.0, 18.0, 0.8, c(0xc08a50));
            m.b(&q, -6.0, 0.0, 8.8, 36.0, 14.0, 8.0, WHITE);
            m.e(&q, -6.0, 7.2, 11.5, 31.0, 0.8, 3.4, c(0x7fc8f0));
            m.b(&q, -10.0, 0.0, 16.8, 22.0, 12.0, 6.5, WHITE);
            m.e(&q, 1.2, 0.0, 18.4, 0.9, 10.0, 3.4, c(0x7fc8f0));
            m.b(&q, -12.0, 0.0, 23.3, 14.0, 13.0, 1.4, gold);
            m.b(&q, -14.0, 0.0, 24.0, 1.4, 1.4, 11.0, c(0xc8ced4));
            flag(m, &q, -31.0, 0.0, 8.0, 14.0, fc, time);
        }
        2 => {
            m.s(t, 0.0, 0.0, 0.0, 82.0, 64.0, 1.6, c(0x4a5058));
            m.b(t, 0.0, -26.0, 1.6, 70.0, 10.0, 20.0, c(0x8a94a0));
            m.e(t, 0.0, -20.6, 14.0, 60.0, 1.0, 3.0, warm());
            jet(m, &yaw(&mv(t, -14.0, -4.0, 1.6), 0.25), fc);
            jet(m, &yaw(&mv(t, 12.0, 20.0, 1.6), 0.25), gold);
        }
        3 => {
            // casino resort with a gold dome
            m.s(t, 0.0, 0.0, 0.0, 74.0, 74.0, 2.0, c(0x5a2a44));
            m.b(t, 0.0, -4.0, 2.0, 60.0, 50.0, 24.0, c(0xb03a5a));
            windows(m, &mv(t, 0.0, -4.0, 2.0), 60.0, 50.0, 9.0, 9.0, 6, 7, c(0xffe08a));
            m.b(t, 0.0, -4.0, 26.0, 63.0, 53.0, 2.4, gold);
            m.cyl(t, 0.0, -4.0, 28.4, 19.0, 8.0, c(0xf4ead0));
            for (r, z) in [(18.0, 36.4), (15.0, 42.0), (9.5, 47.0)] {
                m.cone(t, 0.0, -4.0, z, r, r * 0.83, 5.6, gold, Mat::Plain);
            }
            m.ball(t, 0.0, -4.0, 56.0, 3.4, c(0xfff0b0), Mat::Glow);
            let p = 0.5 + 0.5 * (time * 3.0).sin();
            neon(m, &mv(t, 0.0, -4.0, 0.0), 63.0, 53.0, 24.0, Color::new(1.0, 0.3 + 0.4 * p, 0.8, 1.0));
            for s in [-1.0, 1.0] {
                m.cyl(t, s * 26.0, 30.0, 2.0, 6.0, 3.0, c(0xf4ead0));
                m.cone(t, s * 26.0, 30.0, 5.0, 1.0, 2.6, 8.0 + (time * 4.0 + s).sin() * 2.0, Color::new(0.75, 0.93, 1.0, 0.75), Mat::Plain);
            }
            m.b(t, 0.0, 26.0, 2.0, 16.0, 12.0, 0.6, c(0xc02040));
        }
        4 => {
            // capitol
            m.s(t, 0.0, 0.0, 0.0, 72.0, 64.0, 3.0, c(0xb8b4a8));
            m.b(t, 0.0, -6.0, 3.0, 64.0, 40.0, 22.0, c(0xeeeae0));
            for k in 0..7 {
                m.cyl(t, -27.0 + k as f32 * 9.0, 18.0, 5.0, 2.2, 18.0, WHITE);
            }
            m.b(t, 0.0, 17.0, 3.0, 64.0, 10.0, 2.0, c(0xd8d4c8));
            m.gable(&yaw(&mv(t, 0.0, 16.0, 25.0), std::f32::consts::FRAC_PI_2), 0.0, 0.0, 0.0, 10.0, 34.0, 9.0, c(0xd8d4c8), c(0xf4f0e6));
            m.b(t, 0.0, 16.0, 23.0, 66.0, 12.0, 2.6, c(0xf4f0e6));
            m.cyl(t, 0.0, -6.0, 25.0, 15.0, 9.0, c(0xf4f0e6));
            for (r, z) in [(14.0, 34.0), (12.0, 39.0), (8.0, 44.0)] {
                m.cone(t, 0.0, -6.0, z, r, r * 0.8, 5.0, c(0xdcd8cc), Mat::Plain);
            }
            m.cyl(t, 0.0, -6.0, 49.0, 3.0, 5.0, gold);
            flag(m, t, -28.0, -20.0, 25.0, 24.0, fc, time);
            for k in 0..3 {
                m.b(t, 0.0, 25.0 + k as f32 * 2.6, 3.15 - k as f32, 30.0, 2.6, 2.0, c(0xe4e0d4));
            }
        }
        5 => {
            // private army
            m.s(t, 0.0, 0.0, 0.0, 80.0, 68.0, 1.6, c(0x525c44));
            for k in 0..2 {
                let q = yaw(&mv(t, -16.0, -15.0 + k as f32 * 31.0, 1.6), 0.08);
                for s in [-8.0, 8.0] {
                    m.b(&q, 0.0, s, 0.0, 34.0, 6.0, 7.0, c(0x2a2e26));
                }
                m.b(&q, 0.0, 0.0, 4.0, 32.0, 14.0, 7.0, c(0x6a7c44));
                let r = yaw(&q, (time * 0.4 + k as f32 * 2.0).sin() * 0.5);
                m.b(&r, -2.0, 0.0, 11.0, 15.0, 12.0, 6.0, c(0x5c6e3a));
                m.b(&r, 14.0, 0.0, 12.6, 22.0, 3.0, 3.0, c(0x3a4430));
                m.b(&r, -3.0, 0.0, 17.0, 5.0, 5.0, 1.6, fc);
            }
            m.b(t, 25.0, 0.0, 1.6, 22.0, 56.0, 16.0, c(0x8a9070));
            m.gable(&yaw(&mv(t, 25.0, 0.0, 17.6), std::f32::consts::FRAC_PI_2), 0.0, 0.0, 0.0, 58.0, 26.0, 9.0, c(0x5c6840), c(0x8a9070));
            flag(m, t, 10.0, -28.0, 1.6, 30.0, fc, time);
            parapet(m, t, 82.0, 70.0, 0.0, 2.0, 5.0, c(0x3a4030));
        }
        6 => {
            // offshore bank with a turning vault door
            m.s(t, 0.0, 0.0, 0.0, 72.0, 72.0, 3.0, c(0xa8b0b8));
            m.b(t, 0.0, -6.0, 3.0, 62.0, 50.0, 32.0, c(0xe4eaee));
            for k in 0..6 {
                if k == 2 || k == 3 {
                    continue;
                }
                m.cyl(t, -27.0 + k as f32 * 10.8, 24.0, 3.0, 3.0, 30.0, WHITE);
            }
            m.b(t, 0.0, 22.0, 33.0, 66.0, 12.0, 5.0, c(0xf4f8fa));
            m.b(t, 0.0, 28.4, 34.2, 40.0, 1.0, 2.8, gold);
            m.s(t, 0.0, -6.0, 35.0, 62.0, 50.0, 1.4, c(0x8a949e));
            let q = roll(&mv(t, 0.0, 19.4, 17.0), std::f32::consts::FRAC_PI_2);
            m.cyl(&q, 0.0, 0.0, 0.0, 13.0, 3.0, c(0x8e97a1));
            let q = yaw(&q, time * 0.5);
            for k in 0..3 {
                let q = yaw(&q, k as f32 * 2.094);
                m.b(&q, 5.0, 0.0, 3.0, 10.0, 2.2, 2.0, c(0x4a525c));
            }
            m.cyl(&q, 0.0, 0.0, 3.0, 3.4, 3.0, gold);
            for (k, (x, y)) in [(-12.0, -8.0), (0.0, -14.0), (10.0, -4.0)].iter().enumerate() {
                for l in 0..3 - k {
                    m.b(t, *x, *y, 36.4 + l as f32 * 4.0, 13.0, 7.0, 3.6, gold);
                }
            }
        }
        7 => {
            // satellite uplink
            m.s(t, 0.0, 0.0, 0.0, 68.0, 68.0, 2.0, c(0x3a4048));
            m.b(t, 0.0, 0.0, 2.0, 30.0, 30.0, 12.0, c(0x8a949e));
            windows(m, &mv(t, 0.0, 0.0, 2.0), 30.0, 30.0, 5.0, 4.0, 4, 3, c(0x7fe0ff));
            m.cyl(t, 0.0, 0.0, 14.0, 5.0, 10.0, c(0x5d6670));
            let q = pitch(&yaw(&mv(t, 0.0, 0.0, 27.0), 0.9 + (time * 0.2).sin() * 0.9), -0.75);
            for (r0, r1, z) in [(4.0, 12.0, 0.0), (12.0, 20.0, 3.4), (20.0, 26.0, 8.0)] {
                m.cone(&q, 0.0, 0.0, z, r0, r1, if z > 4.0 { 6.0 } else { z + 3.4 }, c(0xe8edf2), Mat::Plain);
            }
            for k in 0..3 {
                let a = k as f32 * 2.094;
                m.bar(&q, (a.cos() * 18.0, a.sin() * 18.0, 12.0), (0.0, 0.0, 28.0), 1.4, c(0x9aa4ae), Mat::Plain);
            }
            m.ball(&q, 0.0, 0.0, 28.0, 2.8, if blink(time, 2.0, 0.0) { c(0xff4040) } else { c(0x601818) }, Mat::Glow);
            for (x, y) in [(-27.0, -27.0), (27.0, -27.0), (-27.0, 27.0), (27.0, 27.0)] {
                m.b(t, x, y, 2.0, 8.0, 8.0, 12.0, c(0x2a2e34));
                m.e(t, x, y + 4.2, 8.0, 5.0, 0.8, 1.6, fc);
            }
        }
        8 => {
            // island fortress
            m.cyl(t, 0.0, 0.0, 0.0, 45.0, 0.9, c(0x238ab0));
            m.cyl(t, 0.0, 0.0, 0.0, 35.0, 3.0, c(0xf0d89a));
            m.cyl(t, 0.0, 0.0, 2.0, 31.0, 3.0, c(0x58a85a));
            m.b(t, 0.0, 0.0, 5.0, 34.0, 34.0, 18.0, c(0x8a94a0));
            for (x, y) in [(-17.0, -17.0), (17.0, -17.0), (-17.0, 17.0), (17.0, 17.0)] {
                m.cyl(t, x, y, 5.0, 6.0, 26.0, c(0x9aa4b0));
                m.cone(t, x, y, 31.0, 7.5, 0.6, 9.0, fc, Mat::Plain);
            }
            for k in 0..4 {
                m.b(t, -10.5 + k as f32 * 7.0, 16.0, 23.0, 4.0, 2.4, 4.0, c(0x9aa4b0));
            }
            m.b(t, 0.0, 17.4, 5.0, 10.0, 1.2, 13.0, c(0x5a3a22));
            m.b(t, 0.0, -2.0, 23.0, 14.0, 14.0, 12.0, c(0xb0bac4));
            flag(m, t, 0.0, -2.0, 35.0, 18.0, fc, time);
            for k in 0..5 {
                let a = k as f32 * 1.256 + 0.3;
                let (x, y) = (a.cos() * 28.5, a.sin() * 28.5);
                m.b(t, x, y, 4.0, 2.4, 2.4, 13.0, c(0x8a6a3a));
                m.b(t, x, y, 17.0, 13.0, 3.4, 1.6, c(0x3fa048));
                m.b(t, x, y, 17.4, 3.4, 13.0, 1.6, c(0x2f8a3a));
            }
        }
        _ => {
            // golden statue of the boss
            m.s(t, 0.0, 0.0, 0.0, 64.0, 64.0, 3.0, c(0x6a7078));
            m.b(t, 0.0, 0.0, 3.0, 40.0, 40.0, 8.0, c(0xd8d0bc));
            m.b(t, 0.0, 0.0, 11.0, 30.0, 30.0, 6.0, c(0xeae4d4));
            m.b(t, 0.0, 15.4, 12.0, 20.0, 1.0, 4.0, gold);
            let q = scl(&yaw(&mv(t, 0.0, 0.0, 17.0), std::f32::consts::FRAC_PI_2), 1.35);
            let g = Body { shirt: gold, pants: c(0xe8b434), skin: c(0xffe08a), sleeve: gold, shoe: c(0xd8a020) };
            let (r, ..) = figure(m, &q, &g, &Pose { walk: 0.1.into(), right: 2.6, left: 0.2, ..Default::default() });
            m.cone(&r, 0.0, 0.0, -9.0, 4.4, 1.6, 7.0, c(0xfff0b0), Mat::Glow);
            for k in 0..4 {
                let a = time * 0.7 + k as f32 * 1.57;
                let z = 30.0 + (time * 2.0 + k as f32 * 1.7).sin() * 14.0;
                m.e(t, a.cos() * 24.0, a.sin() * 24.0, z, 1.8, 1.8, 1.8, c(0xfff6c8));
            }
            for (x, y) in [(-27.0, 27.0), (27.0, 27.0)] {
                m.b(t, x, y, 3.0, 5.0, 5.0, 5.0, c(0x3a3f46));
                m.ball(t, x, y, 9.0, 2.8, c(0xfff0b0), Mat::Glow);
            }
        }
    }
}

fn muzzle(m: &mut M, t: &T, x: f32, h: f32, r: f32, flash: f32) {
    if flash > 0.0 {
        m.ball(t, x, 0.0, h, r, c(0xfff0a0), Mat::Glow);
        m.ball(t, x + r * 1.5, 0.0, h, r * 0.6, c(0xff9a30), Mat::Glow);
    }
}

fn sandbags(m: &mut M, t: &T, r: f32, n: i32, rows: i32) {
    for l in 0..rows {
        for k in 0..n {
            let a = (k as f32 + l as f32 * 0.5) / n as f32 * std::f32::consts::TAU;
            let q = yaw(&mv(t, a.cos() * (r - l as f32), a.sin() * (r - l as f32), l as f32 * 4.6), a);
            m.b(&q, 0.0, 0.0, 0.0, 7.0, std::f32::consts::TAU * r / n as f32 * 0.92, 4.8 + (k % 2) as f32 * 0.15, if (k + l) % 2 == 0 { c(0xb8a274) } else { c(0xa08c60) });
        }
    }
}

fn gunner(m: &mut M, t: &T, f: usize, id: u32, time: f32) {
    unit(m, t, UT::Shooter, f, &UnitLook { ang: 0.0, walk: 0.0, run: 1.0, flash: 0.0, swing: 0.0, rank: 0, hurt: 0.0, look: 0.0, alert: 1.0, act: (0, 0.0) }, time, id);
}

/// The finished building body, without levels or construction dressing.
fn body(m: &mut M, t: &T, k: &Look) {
    let d = k.bt.d();
    let s = d.s;
    let h = s / 2.0;
    let f = k.f;
    let fc = FAC[f].c;
    let (time, ang, flash) = (k.time, k.ang, k.flash);
    let seed = (d.s as i32) * 7 + d.cost;
    let w = s - 6.0;
    match k.bt {
        BT::Lab(i) => lab(m, t, d.style, d.smoke.unwrap_or(WHITE), s, time, seed + i as i32),
        BT::Front(i) => front(m, t, i, Some(fc), time),
        BT::Lux(i) => lux(m, t, i, fc, time),
        BT::Airstrip => airstrip(m, t, fc, time),
        BT::Port => port(m, t, fc, time),
        BT::Combo(i) => {
            let cb = &COMBOS[i as usize % COMBOS.len()];
            m.s(t, 0.0, 0.0, 0.0, s + 8.0, s + 8.0, 5.0, c(0x39404a));
            let pulse = 0.5 + 0.5 * (time * 3.0).sin();
            for (x, y) in [(-h, -h), (h, -h), (-h, h), (h, h)] {
                m.cyl(t, x, y, 5.0, 4.0, 10.0, c(0x7a848e));
                m.ball(t, x, y, 17.0, 3.0, lighten(cb.col, pulse * 0.4), Mat::Glow);
            }
            neon(m, t, s + 8.0, s + 8.0, 2.0, cb.col);
            let sub = |b: BT, x: f32, y: f32| (b, scl(&mv(t, x, y, 5.0), 0.66 * (s * 0.62 / b.d().s).clamp(0.7, 1.3)));
            let (a, b) = (sub(cb.a, -h * 0.40, h * 0.20), sub(cb.b, h * 0.40, -h * 0.20));
            for (bt, q) in [b, a] {
                body(m, &q, &Look { bt, f, lvl: 1, done: true, prog: 1.0, ang, flash, boosts: 0, time });
            }
            m.bar(t, (-h * 0.4, h * 0.2, 24.0), (h * 0.4, -h * 0.2, 24.0), 2.2, lighten(cb.col, pulse * 0.4), Mat::Glow);
        }
        BT::Hq => {
            // walled compound: main block, tower, helipad, gate and neon
            let o = s + 26.0;
            m.s(t, 0.0, 0.0, 0.0, o, o, 1.6, c(0x3c4248));
            let wl = c(0x6a727c);
            for (x, y, a, b) in [(0.0, -o / 2.0, o, 4.0), (-o / 2.0, 0.0, 4.0, o), (o / 2.0, 0.0, 4.0, o), (-o * 0.32, o / 2.0, o * 0.36, 4.0), (o * 0.32, o / 2.0, o * 0.36, 4.0)] {
                m.b(t, x, y, 1.6, a, b, 13.0, wl);
                m.b(t, x, y, 14.6, a + 0.8, b + 0.8, 1.6, darken(wl, 0.3));
            }
            for x in [-o * 0.14, o * 0.14, -o / 2.0, o / 2.0] {
                m.b(t, x, o / 2.0, 1.6, 7.0, 7.0, 20.0, c(0x4a525c));
                m.e(t, x, o / 2.0, 21.6, 4.0, 4.0, 3.0, warm());
            }
            let q = mv(t, 0.0, -6.0, 1.6);
            let (bw, bd) = (s - 8.0, s - 22.0);
            m.b(&q, 0.0, 0.0, 0.0, bw, bd, 40.0, c(0x586270));
            m.b(&q, 0.0, 0.0, 0.0, bw + 2.0, bd + 2.0, 6.0, c(0x3a424e));
            for r in 0..2 {
                windows(m, &q, bw, bd, 11.0 + r as f32 * 14.0, 8.0, 8, f as i32 * 11 + r, warm());
            }
            m.b(&q, 0.0, bd / 2.0 + 0.8, 0.0, 20.0, 2.0, 22.0, c(0x20242a));
            m.e(&q, 0.0, bd / 2.0 + 2.0, 2.0, 14.0, 1.0, 16.0, darken(fc, 0.35));
            m.b(&q, 0.0, bd / 2.0 + 6.0, 22.0, 26.0, 12.0, 2.4, fc);
            m.s(&q, 0.0, 0.0, 40.0, bw, bd, 1.2, c(0x3a424c));
            parapet(m, &q, bw + 3.0, bd + 3.0, 38.0, 3.6, 6.0, c(0x707c8a));
            neon(m, &q, bw + 3.0, bd + 3.0, 36.0, fc);
            // corner tower
            let r = mv(&q, -bw / 2.0 + 18.0, -bd / 2.0 + 16.0, 41.0);
            m.b(&r, 0.0, 0.0, 0.0, 28.0, 24.0, 20.0, c(0x667180));
            windows(m, &r, 28.0, 24.0, 7.0, 8.0, 3, f as i32 + 40, warm());
            m.s(&r, 0.0, 0.0, 20.0, 31.0, 27.0, 2.4, fc);
            flag(m, &r, 0.0, 0.0, 22.0, 30.0, fc, time);
            // helipad with a parked chopper
            let r = mv(&q, bw / 2.0 - 30.0, 2.0, 41.2);
            m.cyl(&r, 0.0, 0.0, 0.0, 23.0, 2.0, c(0x2c3136));
            m.cyl(&r, 0.0, 0.0, 2.0, 20.0, 0.3, c(0xe0b020));
            m.cyl(&r, 0.0, 0.0, 2.3, 17.0, 0.3, c(0x2c3136));
            let r = yaw(&mv(&r, 0.0, 0.0, 2.6), -0.5);
            m.b(&r, 4.0, 0.0, 3.0, 15.0, 9.0, 9.0, darken(fc, 0.25));
            m.b(&r, 10.0, 0.0, 5.0, 5.0, 8.0, 6.4, c(0x9fd8f4));
            m.b(&r, -11.0, 0.0, 7.0, 18.0, 3.0, 3.4, darken(fc, 0.25));
            m.b(&r, -19.0, 0.0, 8.0, 3.0, 1.4, 8.0, fc);
            for s in [-4.5, 4.5] {
                m.b(&r, 4.0, s, 0.0, 18.0, 1.2, 1.2, c(0x1a1c1f));
            }
            let p = yaw(&mv(&r, 4.0, 0.0, 13.0), time * 0.6);
            m.b(&p, 0.0, 0.0, 0.0, 34.0, 2.0, 0.8, c(0x1a1c1f));
            m.b(&p, 0.0, 0.0, 0.0, 2.0, 34.0, 0.8, c(0x1a1c1f));
            fan(m, &q, -4.0, bd / 2.0 - 12.0, 41.0, 5.0, time);
            fan(m, &q, -20.0, bd / 2.0 - 12.0, 41.0, 5.0, time + 0.4);
            m.e(&q, bw / 2.0 - 3.0, -bd / 2.0 + 3.0, 44.0, 3.0, 3.0, 3.0, if blink(time, 0.8, 0.3) { c(0xff4040) } else { c(0x501818) });
            car_t(m, &yaw(&mv(t, -o * 0.33, o / 2.0 - 16.0, 1.6), 0.0), darken(fc, 0.45));
            crate_box(m, t, o * 0.36, o / 2.0 - 14.0, 1.6, 10.0, c(0x8a6a40));
            crate_box(m, t, o * 0.28, o / 2.0 - 13.0, 1.6, 8.0, c(0x9a7a4a));
        }
        BT::Safe => {
            // family house with a porch and hedge
            m.s(t, 0.0, 0.0, 0.0, s + 8.0, s + 8.0, 1.4, c(0x3f6a3a));
            m.b(t, 0.0, -4.0, 1.4, s - 8.0, s - 18.0, 19.0, c(0xc8a888));
            windows(m, &mv(t, 0.0, -4.0, 1.4), s - 8.0, s - 18.0, 8.0, 7.0, 3, seed, warm());
            m.gable(t, 0.0, -4.0, 20.4, s, s - 8.0, 16.0, c(0x8a4434), c(0xb89878));
            m.b(t, h * 0.45, -h * 0.35, 24.0, 7.0, 7.0, 17.0, c(0x8a5a4a));
            smoke(m, t, h * 0.45, -h * 0.35, 41.0, 3.4, c(0xc0c4c8), time, 0.3);
            door(m, &mv(t, 0.0, h - 13.0, 1.4), 0.0, 0.0, darken(fc, 0.3));
            m.s(t, 0.0, h - 5.0, 1.4, 18.0, 12.0, 1.2, c(0x9a9488));
            for x in [-1.0, 1.0] {
                m.b(t, x * (h - 8.0), h, 1.4, 18.0, 5.0, 6.0, c(0x2f7a3a));
                m.b(t, x * (h - 2.0), h, 1.4, 5.0, 5.4, 8.0, c(0x378a44));
            }
        }
        BT::Crew => {
            // garage barracks: roll-up door, lockers, punch bag
            m.s(t, 0.0, 0.0, 0.0, s, s, 1.6, c(0x40444a));
            let q = mv(t, 0.0, -5.0, 1.6);
            m.b(&q, 0.0, 0.0, 0.0, w, s - 16.0, 34.0, c(0x98744c));
            for r in 0..4 {
                m.b(&q, 0.0, 0.0, 5.0 + r as f32 * 8.0, w + 0.8, s - 15.2, 1.0, c(0x7a5a38));
            }
            m.b(&q, -6.0, (s - 16.0) / 2.0 + 0.6, 0.0, 40.0, 1.6, 24.0, c(0x2a2c30));
            for r in 0..6 {
                m.b(&q, -6.0, (s - 16.0) / 2.0 + 1.4, 1.0 + r as f32 * 3.8, 36.0, 1.0, 3.0, if r % 2 == 0 { c(0x8a929c) } else { c(0x7a828c) });
            }
            m.e(&q, w / 2.0 - 11.0, (s - 16.0) / 2.0 + 0.8, 12.0, 9.0, 1.2, 8.0, warm());
            m.b(&q, 0.0, (s - 16.0) / 2.0 + 1.0, 27.0, w, 1.8, 5.0, fc);
            m.s(&q, 0.0, 0.0, 34.0, w, s - 16.0, 1.4, c(0x5c4a38));
            parapet(m, &q, w + 2.0, s - 14.0, 34.0, 3.0, 4.0, c(0xb08a5c));
            rooftop_bits(m, &q, s - 8.0, 35.4, seed, time);
            m.b(t, h - 8.0, h - 7.0, 1.6, 2.4, 2.4, 24.0, c(0x6a6e74));
            m.b(t, h - 12.0, h - 7.0, 24.0, 9.0, 2.0, 2.0, c(0x6a6e74));
            let g = pitch(&mv(t, h - 15.0, h - 7.0, 24.0), (time * 2.4).sin() * 0.12);
            m.cyl(&g, 0.0, 0.0, -16.0, 3.4, 13.0, c(0xb03030));
            m.b(t, -h + 10.0, h - 6.0, 1.6, 16.0, 6.0, 5.0, c(0x7a5636));
        }
        BT::Armory => {
            // concrete bunker store with crates, rifle rack and alarm
            m.s(t, 0.0, 0.0, 0.0, s, s, 1.6, c(0x3c403a));
            let q = mv(t, 0.0, -5.0, 1.6);
            m.b(&q, 0.0, 0.0, 0.0, w, s - 16.0, 32.0, c(0x6a7460));
            m.b(&q, 0.0, 0.0, 0.0, w + 3.0, s - 13.0, 9.0, c(0x525a4a));
            m.b(&q, 0.0, (s - 16.0) / 2.0 + 2.0, 0.0, 18.0, 2.4, 21.0, c(0x2a2e28));
            for r in 0..4 {
                m.b(&q, 0.0, (s - 16.0) / 2.0 + 3.4, 2.0 + r as f32 * 4.6, 14.0, 1.0, 2.0, c(0x8a9484));
            }
            for x in [-1.0, 1.0] {
                m.e(&q, x * w * 0.34, (s - 16.0) / 2.0 + 0.6, 20.0, 13.0, 1.0, 3.6, c(0xffa040));
            }
            m.b(&q, 0.0, (s - 16.0) / 2.0 + 1.0, 26.0, w, 2.0, 4.0, fc);
            m.s(&q, 0.0, 0.0, 32.0, w + 2.0, s - 14.0, 2.4, c(0x4a5244));
            for i in 0..3 {
                for j in 0..2 {
                    let (x, y) = (-w * 0.28 + i as f32 * 14.0, -10.0 + j as f32 * 13.0);
                    m.b(&q, x, y, 34.4, 12.0, 10.0, 6.0, c(0x6b7c42));
                    m.b(&q, x, y, 37.0, 12.4, 10.4, 1.0, c(0x47532c));
                }
            }
            m.b(&q, -w * 0.28, -10.0, 40.4, 12.0, 10.0, 6.0, c(0x7a8c4c));
            m.b(t, h - 14.0, h - 5.0, 1.6, 20.0, 3.0, 12.0, c(0x5a4028));
            for k in 0..5 {
                m.bar(t, (h - 22.0 + k as f32 * 4.0, h - 3.0, 2.0), (h - 22.0 + k as f32 * 4.0, h - 5.0, 18.0), 1.4, c(0x1b1e22), Mat::Plain);
            }
            m.e(&q, w / 2.0 - 5.0, -10.0, 34.4, 4.0, 4.0, 4.0, if blink(time, 0.7, 0.0) { c(0xff3030) } else { c(0x501818) });
        }
        BT::Clinic => {
            let tc = c(0x19c2b0);
            m.s(t, 0.0, 0.0, 0.0, s, s, 1.6, c(0x7a848c));
            let q = mv(t, 0.0, -4.0, 1.6);
            m.b(&q, 0.0, 0.0, 0.0, w, s - 14.0, 32.0, c(0xeef2f4));
            m.b(&q, 0.0, 0.0, 12.0, w + 1.0, s - 13.0, 2.0, tc);
            windows(m, &q, w, s - 14.0, 18.0, 8.0, 5, seed, c(0xc8f4ff));
            door(m, &q, 0.0, (s - 14.0) / 2.0 + 0.6, tc);
            m.b(&q, 0.0, (s - 14.0) / 2.0 + 6.0, 19.0, 24.0, 12.0, 2.0, fc);
            m.s(&q, 0.0, 0.0, 32.0, w, s - 14.0, 1.4, c(0xc8d0d6));
            parapet(m, &q, w + 2.0, s - 12.0, 32.0, 2.6, 4.0, WHITE);
            m.e(&q, 0.0, 0.0, 34.4, 9.0, 28.0, 3.4, tc);
            m.e(&q, 0.0, 0.0, 34.4, 28.0, 9.0, 3.4, tc);
            fan(m, &q, w / 2.0 - 10.0, -s * 0.28, 33.4, 4.0, time);
            let a = mv(t, -h + 15.0, h - 6.0, 1.6);
            m.b(&a, 0.0, 0.0, 2.0, 24.0, 10.0, 11.0, WHITE);
            m.b(&a, 0.0, 5.2, 6.0, 24.0, 0.6, 2.0, c(0xd03030));
            m.b(&a, 10.0, 0.0, 7.0, 5.0, 10.4, 4.0, c(0x24344a));
            for x in [-7.0, 7.0] {
                m.b(&a, x, 0.0, 0.0, 5.0, 10.8, 5.0, c(0x15171a));
            }
            m.e(&a, 4.0, 0.0, 13.0, 3.0, 7.0, 2.0, if blink(time, 2.0, 0.5) { c(0xff3030) } else { c(0x3070ff) });
        }
        BT::Pawn => {
            m.s(t, 0.0, 0.0, 0.0, s, s, 1.6, c(0x44403c));
            let q = mv(t, 0.0, -4.0, 1.6);
            let d2 = s - 14.0;
            m.b(&q, 0.0, 0.0, 0.0, w, d2, 30.0, c(0x8a6444));
            m.b(&q, 0.0, d2 / 2.0 + 0.4, 4.0, w - 6.0, 1.4, 15.0, c(0xd8c8a8));
            m.e(&q, 0.0, d2 / 2.0 + 1.0, 5.0, w - 10.0, 1.2, 13.0, c(0xffdc90));
            for i in 0..5 {
                m.b(&q, -w * 0.34 + i as f32 * w * 0.17, d2 / 2.0 + 1.8, 5.0, 5.0, 1.0, 4.0 + (i % 3) as f32 * 2.4, [c(0x6a4020), c(0xb0b8c0), c(0x2a2a30)][i % 3]);
            }
            for i in 0..8 {
                m.b(&q, -w / 2.0 + 5.0 + i as f32 * (w - 10.0) / 7.0, d2 / 2.0 + 2.6, 4.0, 1.0, 1.0, 15.0, c(0x2a2a2e));
            }
            m.b(&q, 0.0, d2 / 2.0 + 1.0, 21.0, w, 2.0, 4.0, fc);
            m.s(&q, 0.0, 0.0, 30.0, w, d2, 1.4, c(0x5a4636));
            parapet(m, &q, w + 2.0, d2 + 2.0, 30.0, 2.8, 4.0, c(0xa88058));
            // the three gold balls
            let g = c(0xffd040);
            m.b(&q, 0.0, 6.0, 31.4, 2.4, 2.0, 21.6, c(0x5a4a30));
            m.b(&q, 0.0, 6.0, 51.0, 22.0, 2.4, 2.4, c(0xcfa040));
            for (x, z) in [(-10.0, 44.0), (10.0, 44.0), (0.0, 40.0)] {
                m.ball(&q, x, 8.0, z, 5.2, g, if blink(time, 0.5, x) { Mat::Glow } else { Mat::Plain });
            }
        }
        BT::Stash => {
            m.s(t, 0.0, 0.0, 0.0, s, s, 1.6, c(0x3a3834));
            let q = mv(t, 0.0, -4.0, 1.6);
            let d2 = s - 14.0;
            m.b(&q, 0.0, 0.0, 0.0, w, d2, 30.0, c(0x706658));
            for x in [-1.0, 1.0] {
                m.b(&q, x * (w / 2.0 - 2.0), 0.0, 0.0, 6.0, d2 + 2.0, 31.0, c(0x585044));
            }
            // round vault door
            let r = roll(&mv(&q, 0.0, d2 / 2.0, 14.0), std::f32::consts::FRAC_PI_2);
            m.cyl(&r, 0.0, 0.0, 0.0, 12.0, 2.4, c(0x9aa4ae));
            m.cyl(&r, 0.0, 0.0, 2.4, 9.0, 1.6, c(0x7a848e));
            let r = yaw(&r, time * 0.4);
            for k in 0..3 {
                let r = yaw(&r, k as f32 * 1.047);
                m.b(&r, 0.0, 0.0, 4.0, 13.0, 1.8, 1.6, c(0xd0d6dc));
            }
            m.b(&q, 0.0, d2 / 2.0 + 1.0, 27.0, w, 1.8, 3.0, fc);
            m.s(&q, 0.0, 0.0, 30.0, w, d2, 1.4, c(0x4a443c));
            for (i, (x, y, z)) in [(-14.0, -4.0, 0.0), (-4.0, -4.0, 0.0), (6.0, -4.0, 0.0), (-9.0, -4.0, 5.0), (1.0, -4.0, 5.0), (-4.0, -4.0, 10.0)].iter().enumerate() {
                m.b(&q, *x, *y, 31.4 + z, 9.0, 12.0, 4.6, if i % 2 == 0 { c(0x58b058) } else { c(0x4a9a4a) });
                m.b(&q, *x, *y, 31.6 + z, 3.0, 12.4, 4.6, c(0xe8f0d8));
            }
        }
        BT::Outpost => {
            // corner stall under a striped canopy
            m.s(t, 0.0, 0.0, 0.0, s, s, 1.2, c(0x44484e));
            for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                m.b(t, x * (h - 3.0), y * (h - 3.0), 1.2, 2.2, 2.2, 22.0, c(0xd8d8d0));
            }
            m.b(t, 0.0, 4.0, 1.2, s - 12.0, 10.0, 9.0, c(0x8a5a34));
            m.b(t, 0.0, 4.0, 10.2, s - 9.0, 13.0, 1.4, c(0xa87444));
            for k in 0..4 {
                m.b(t, -11.0 + k as f32 * 7.0, 4.0, 11.6, 4.6, 6.0, 3.0, [c(0x58b058), c(0xe8e0d0), c(0xd070c0), c(0x70a8e0)][k]);
            }
            gunner(m, &scl(&yaw(&mv(t, 0.0, -7.0, 1.2), 1.57), 0.8), f, 2, time);
            for i in 0..6 {
                m.b(t, -h + (i as f32 + 0.5) * s / 6.0, 0.0, 23.0 + if i % 2 == 0 { 0.4 } else { 0.0 }, s / 6.0, s + 3.0, 2.0, if i % 2 == 0 { fc } else { c(0xf0f0e8) });
                m.b(t, -h + (i as f32 + 0.5) * s / 6.0, h + 1.8, 19.4, s / 6.0, 1.0, 4.0, if i % 2 == 0 { darken(fc, 0.1) } else { c(0xdcdcd4) });
            }
            crate_box(m, t, h - 7.0, h - 5.0, 1.2, 8.0, c(0x9a7444));
        }
        BT::Tower => {
            let wd = c(0x77828e);
            m.s(t, 0.0, 0.0, 0.0, s, s, 2.0, c(0x444a52));
            for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                m.bar(t, (x * (h - 3.0), y * (h - 3.0), 2.0), (x * (h - 8.0), y * (h - 8.0), 42.0), 3.0, wd, Mat::Plain);
            }
            for k in 0..3 {
                let (a, b) = (3.0 + k as f32 * 13.0, 16.0 + k as f32 * 13.0);
                let q = h - 4.0 - k as f32 * 1.6;
                m.bar(t, (-q, q, a), (q, q, b), 1.6, darken(wd, 0.2), Mat::Plain);
                m.bar(t, (q, q, a), (-q, q, b), 1.6, darken(wd, 0.2), Mat::Plain);
                m.b(t, 0.0, q, b, q * 2.0, 1.8, 1.8, wd);
            }
            let q = mv(t, 0.0, 0.0, 42.0);
            m.s(&q, 0.0, 0.0, 0.0, s - 4.0, s - 4.0, 2.4, c(0x8a6a44));
            parapet(m, &q, s - 4.0, s - 4.0, 2.4, 2.0, 7.0, darken(fc, 0.25));
            let g = yaw(&mv(&q, 0.0, 0.0, 2.4), ang);
            gunner(m, &scl(&g, 0.72), f, 1, time);
            m.b(&g, 14.0 - flash * 25.0, 4.0, 15.0, 22.0, 2.6, 2.8, c(0x15181c));
            muzzle(m, &mv(&g, 0.0, 4.0, 0.0), 27.0, 16.4, 4.0, flash);
            for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                m.b(&q, x * (h - 4.0), y * (h - 4.0), 2.4, 1.8, 1.8, 27.0, wd);
            }
            m.b(&q, 0.0, 0.0, 29.0, s, s, 1.6, rgba(darken(fc, 0.2), 0.55));
            m.e(&q, h - 5.0, h - 4.0, 8.0, 4.0, 4.0, 4.0, c(0xfff3c0));
        }
        BT::Bunker => {
            m.cyl(t, 0.0, 0.0, 0.0, h + 2.0, 1.4, c(0x4a4840));
            sandbags(m, &mv(t, 0.0, 0.0, 1.4), h - 4.0, 12, 3);
            m.cyl(t, 0.0, 0.0, 1.4, h - 9.0, 9.0, c(0x5c5a50));
            let q = yaw(&mv(t, 0.0, 0.0, 10.4), ang);
            m.b(&q, 0.0, 0.0, 0.0, 20.0, 18.0, 8.0, c(0x6a7268));
            m.b(&q, 0.0, 0.0, 8.0, 15.0, 14.0, 4.0, darken(fc, 0.2));
            m.e(&q, 10.2, 0.0, 4.0, 0.8, 12.0, 2.0, c(0xffb040));
            m.b(&q, h * 0.75 - flash * 20.0, 0.0, 2.0, h, 4.4, 4.4, c(0x15181c));
            muzzle(m, &q, h + 8.0, 4.0, 7.0, flash);
            flag(m, t, -h + 8.0, -h + 12.0, 10.0, 22.0, fc, time);
        }
        BT::Nest => {
            let wd = c(0x8a6c48);
            m.s(t, 0.0, 0.0, 0.0, s, s, 1.6, c(0x4a4438));
            for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                m.bar(t, (x * (h - 2.0), y * (h - 2.0), 1.0), (x * h * 0.55, y * h * 0.55, 40.0), 3.4, wd, Mat::Plain);
            }
            m.bar(t, (-h * 0.8, h * 0.8, 8.0), (h * 0.65, h * 0.65, 28.0), 2.0, darken(wd, 0.2), Mat::Plain);
            m.bar(t, (h * 0.8, h * 0.8, 8.0), (-h * 0.65, h * 0.65, 28.0), 2.0, darken(wd, 0.2), Mat::Plain);
            let q = mv(t, 0.0, 0.0, 39.0);
            m.b(&q, 0.0, 0.0, 0.0, s * 0.82, s * 0.82, 2.6, wd);
            parapet(m, &q, s * 0.82, s * 0.82, 2.6, 2.4, 6.0, c(0x4f6238));
            let g = yaw(&mv(&q, 0.0, 0.0, 2.0), ang);
            unit(m, &scl(&g, 0.72), UT::Sniper, f, &UnitLook { ang: 0.0, walk: 0.0, run: 1.0, flash: 0.0, swing: 0.0, rank: 0, hurt: 0.0, look: 0.0, alert: 1.0, act: (0, 0.0) }, time, 1);
            m.b(&g, 20.0 - flash * 30.0, 4.0, 14.6, 34.0, 1.8, 2.0, c(0x15181c));
            m.e(&g, 10.0, 4.0, 17.0, 5.0, 2.0, 2.0, if blink(time, 0.7, 0.3) { c(0xa0e0ff) } else { c(0x2a2e33) });
            muzzle(m, &mv(&g, 0.0, 4.0, 0.0), 40.0, 15.6, 4.0, flash);
            m.b(&q, 0.0, s * 0.42, 3.0, s * 0.5, 0.8, 4.0, fc);
        }
        BT::Launcher => {
            m.s(t, 0.0, 0.0, 0.0, s, s, 2.0, c(0x4a5058));
            m.b(t, 0.0, -4.0, 2.0, s - 12.0, s - 20.0, 8.0, c(0x5c6670));
            for k in 0..3 {
                let x = -h + 10.0 + k as f32 * 14.0;
                crate_box(m, t, x, h - 8.0, 2.0, 10.0, c(0x8a6c44));
                m.ball(t, x, h - 8.0, 13.0, 3.4, LABS[(k * 7 + 3) % LABS.len()].smoke.unwrap_or(WHITE), Mat::Glow);
            }
            m.cyl(t, 0.0, -4.0, 10.0, h * 0.5, 4.0, c(0x7a848e));
            let q = yaw(&mv(t, 0.0, -4.0, 14.0), ang);
            for s in [-7.0, 7.0] {
                m.b(&q, 0.0, s, 0.0, 10.0, 2.4, 12.0, fc);
            }
            let q = pitch(&mv(&q, -flash * 14.0, 0.0, 9.0), -0.85);
            m.cyl(&q, 0.0, 0.0, -8.0, 6.0, h + 12.0, c(0x3a424a));
            m.cyl(&q, 0.0, 0.0, h, 7.0, 4.4, c(0x24282d));
            if flash > 0.0 {
                m.ball(&q, 0.0, 0.0, h + 8.0, 7.0, c(0xffe8a0), Mat::Glow);
            }
        }
        BT::Gym => {
            // open-air boxing ring with two sparring partners
            m.s(t, 0.0, 0.0, 0.0, s, s, 1.6, c(0x44484e));
            m.b(t, 0.0, -h + 8.0, 1.6, w, 12.0, 34.0, c(0x9a4a3c));
            m.b(t, 0.0, -h + 14.4, 25.0, w * 0.8, 1.0, 7.0, c(0x1a1a20));
            m.e(t, 0.0, -h + 15.0, 26.4, w * 0.7, 1.0, 4.2, fc);
            let r = s - 30.0;
            let q = mv(t, 0.0, 4.0, 1.6);
            m.b(&q, 0.0, 0.0, 0.0, r + 6.0, r, 6.0, c(0x24384a));
            m.b(&q, 0.0, 0.0, 6.0, r + 4.0, r - 2.0, 0.8, c(0x5aa0d8));
            for (x, y, col) in [(-1.0, -1.0, 0xd03030), (1.0, -1.0, 0xf0f0f0), (-1.0, 1.0, 0xf0f0f0), (1.0, 1.0, 0x3050d0)] {
                m.b(&q, x * (r / 2.0 + 1.0), y * (r / 2.0 - 2.0), 6.0, 3.0, 3.0, 16.0, c(col));
            }
            for k in 0..3 {
                let z = 11.0 + k as f32 * 4.0;
                let col = [c(0xd03030), c(0xf0f0f0), c(0x3050d0)][k];
                for s in [-1.0, 1.0] {
                    m.b(&q, 0.0, s * (r / 2.0 - 2.0), z, r, 0.8, 0.9, col);
                    m.b(&q, s * (r / 2.0 + 1.0), 0.0, z, 0.8, r - 4.0, 0.9, col);
                }
            }
            for s in [-1.0f32, 1.0] {
                let p = (time * 6.0 + s).sin();
                let a = scl(&yaw(&mv(&q, s * (9.0 + p), 0.0, 6.8), if s < 0.0 { 0.0 } else { 3.14 }), 0.6);
                let col = if s < 0.0 { c(0xd03030) } else { c(0x3050d0) };
                let (ra, la) = (1.3 + p * 0.4, 1.3 - p * 0.4);
                let (r, l, _) = figure(m, &a, &Body { shirt: c(SKINS[(s > 0.0) as usize * 2]), pants: col, skin: c(SKINS[(s > 0.0) as usize * 2]), sleeve: c(SKINS[(s > 0.0) as usize * 2]), shoe: WHITE }, &Pose { walk: (p * 0.3).into(), right: ra, left: la, lean: 0.12, twist: p * 0.35 });
                m.b(&r, 0.0, 0.0, -4.0, 7.0, 7.0, 6.0, col);
                m.b(&l, 0.0, 0.0, -4.0, 7.0, 7.0, 6.0, col);
            }
            m.b(t, -h + 12.0, h - 6.0, 1.6, 18.0, 2.0, 2.0, c(0x8a929c));
            for x in [-1.0, 1.0] {
                m.b(t, -h + 12.0 + x * 8.0, h - 6.0, 0.8, 3.0, 8.0, 8.0, c(0x1a1c1f));
            }
        }
        BT::ChopShop => {
            m.s(t, 0.0, 0.0, 0.0, s, s, 1.6, c(0x3a3e44));
            let q = mv(t, -s * 0.2, -4.0, 1.6);
            let (bw, bd) = (s * 0.54, s - 14.0);
            m.b(&q, 0.0, 0.0, 0.0, bw, bd, 28.0, c(0x9a5a34));
            m.b(&q, 0.0, bd / 2.0 + 0.4, 0.0, bw - 8.0, 1.4, 20.0, c(0x1a1c20));
            m.e(&q, 0.0, bd / 2.0 + 1.0, 17.6, bw - 10.0, 0.8, 1.6, warm());
            m.b(&q, 0.0, bd / 2.0 + 1.0, 22.0, bw, 1.8, 4.0, fc);
            m.s(&q, 0.0, 0.0, 28.0, bw, bd, 1.4, c(0x5a4a3c));
            m.gable(&yaw(&mv(&q, 0.0, 0.0, 29.0), std::f32::consts::FRAC_PI_2), 0.0, 0.0, 0.0, bd + 2.0, bw + 3.0, 8.0, c(0x707a84), c(0x9a5a34));
            // car on a lift, another on blocks
            let l = mv(t, h * 0.55, -h * 0.42, 1.6);
            for y in [-11.0, 11.0] {
                m.b(&l, 0.0, y, 0.0, 4.0, 3.0, 22.0, c(0xe0a020));
            }
            car_t(m, &yaw(&mv(&l, 0.0, 0.0, 11.0), 0.0), c(0xd83a3a));
            let b = yaw(&mv(t, h * 0.52, h * 0.48, 3.0), 0.15);
            car_t(m, &b, c(0x3a78d0));
            for k in 0..4 {
                m.cyl(t, -h + 8.0, h - 8.0, 1.6 + k as f32 * 3.4, 5.0, 3.0, c(0x1c1d20));
            }
            if blink(time, 2.0, 0.0) {
                for k in 0..5 {
                    let a = k as f32 * 1.3 + time * 8.0;
                    m.e(t, h * 0.55 + a.cos() * 8.0, -h * 0.42 + 8.0 + a.sin() * 3.0, 12.0 + (a * 1.7).sin() * 4.0, 1.3, 1.3, 1.3, c(0xffe890));
                }
            }
        }
        BT::Depot => {
            m.s(t, 0.0, 0.0, 0.0, s, s, 1.6, c(0x40454c));
            let q = mv(t, 0.0, -7.0, 1.6);
            let d2 = s - 20.0;
            m.b(&q, 0.0, 0.0, 0.0, w, d2, 32.0, c(0x5a7896));
            let n = (w / 5.0) as i32;
            for k in 0..n {
                m.b(&q, -w / 2.0 + (k as f32 + 0.5) * w / n as f32, d2 / 2.0 + 0.4, 0.0, 1.6, 1.0, 32.0, c(0x4a6480));
            }
            for x in [-1.0, 1.0] {
                m.b(&q, x * w * 0.24, d2 / 2.0 + 1.0, 0.0, w * 0.34, 1.4, 20.0, c(0xd8dee4));
                m.b(&q, x * w * 0.24, d2 / 2.0 + 1.8, 0.0, w * 0.30, 1.0, 12.0 + x * 5.0, c(0x2a2e34));
            }
            m.b(&q, 0.0, d2 / 2.0 + 1.4, 24.0, w, 1.8, 4.0, fc);
            m.gable(&q, 0.0, 0.0, 32.0, w + 3.0, d2 + 4.0, 11.0, c(0x8a98a6), c(0x5a7896));
            for (x, y, z) in [(-18.0, h - 6.0, 1.6), (-7.0, h - 6.0, 1.6), (-12.0, h - 6.0, 11.6), (14.0, h - 6.0, 1.6)] {
                crate_box(m, t, x, y, z, 10.0, c(0xa8804c));
            }
        }
        BT::Camera => {
            m.s(t, 0.0, 0.0, 0.0, s, s, 2.0, c(0x4a5058));
            m.b(t, 0.0, 0.0, 2.0, 8.0, 8.0, 5.0, c(0x2a2e34));
            m.b(t, 0.0, 0.0, 7.0, 3.6, 3.6, 34.0, c(0xa8b0b8));
            let q = pitch(&yaw(&mv(t, 0.0, 0.0, 44.0), time * 0.6), -0.35);
            m.b(&q, 4.0, 0.0, -3.0, 18.0, 8.0, 8.0, c(0xf0f2f4));
            m.b(&q, 5.0, 0.0, 5.0, 22.0, 10.0, 1.2, c(0xc8ced4));
            m.b(&q, 14.0, 0.0, -1.6, 4.0, 5.4, 5.4, c(0x14181c));
            m.e(&q, 16.4, 0.0, 0.0, 0.8, 2.6, 2.6, c(0x60b8ff));
            m.e(&q, -4.0, 4.4, 1.0, 1.6, 0.8, 1.6, if blink(time, 1.0, 0.0) { c(0xff3030) } else { c(0x501010) });
            m.b(t, 0.0, 2.4, 30.0, 8.0, 2.0, 5.0, fc);
        }
        BT::Mortar => {
            m.cyl(t, 0.0, 0.0, 0.0, h, 1.4, c(0x5a5344));
            sandbags(m, &mv(t, 0.0, 0.0, 1.4), h - 4.0, 12, 2);
            m.cyl(t, 0.0, 0.0, 1.4, h * 0.4, 2.0, c(0x4a525a));
            let q = yaw(&mv(t, 0.0, 0.0, 3.4), ang);
            m.bar(&q, (13.0, -5.0, 0.0), (6.0, 0.0, 14.0), 2.0, c(0x3a4236), Mat::Plain);
            m.bar(&q, (13.0, 5.0, 0.0), (6.0, 0.0, 14.0), 2.0, c(0x3a4236), Mat::Plain);
            let q = pitch(&mv(&q, -4.0, 0.0, 0.0), -0.6);
            m.cyl(&q, 0.0, 0.0, 0.0, 5.0, 26.0, c(0x5a6a40));
            m.cyl(&q, 0.0, 0.0, 22.0, 5.8, 4.4, c(0x3a4630));
            if flash > 0.0 {
                m.ball(&q, 0.0, 0.0, 31.0, 7.5, c(0xffe0a0), Mat::Glow);
            }
            for k in 0..3 {
                m.cyl(t, -h + 12.0 + k as f32 * 5.0, h - 14.0, 1.4, 2.0, 9.0, c(0x7a8c4c));
                m.cone(t, -h + 12.0 + k as f32 * 5.0, h - 14.0, 10.4, 2.0, 0.3, 3.0, fc, Mat::Plain);
            }
        }
        BT::Spikes => {
            m.b(t, 0.0, 0.0, 0.0, s, 13.0, 1.8, c(0x2c2f33));
            for k in 0..8 {
                let x = -h + 4.0 + k as f32 * (s - 8.0) / 7.0;
                for y in [-3.0, 3.0] {
                    m.cone(t, x, y, 1.8, 2.2, 0.2, 7.0, c(0xd4dae0), Mat::Plain);
                }
            }
            for x in [-1.0, 1.0] {
                m.b(t, x * (h - 1.5), 0.0, 0.0, 3.0, 14.0, 4.0, fc);
            }
        }
        BT::Phone => {
            // booths under a checkered taxi-office sign, antenna
            m.s(t, 0.0, 0.0, 0.0, s, s, 1.6, c(0x40454c));
            m.b(t, 0.0, -6.0, 1.6, w, s - 18.0, 28.0, c(0x5a7a98));
            let y0 = -6.0 + (s - 18.0) / 2.0;
            for i in 0..3 {
                let x = -w * 0.3 + i as f32 * w * 0.3;
                m.b(t, x, y0 + 3.0, 1.6, 11.0, 7.0, 22.0, c(0xc02c2c));
                let on = 0.2 + 0.3 * (time * 2.0 + i as f32).sin().abs();
                m.e(t, x, y0 + 6.8, 6.0, 8.0, 0.8, 14.0, lighten(c(0x4dc3ff), on));
                m.b(t, x, y0 + 7.4, 12.0, 3.0, 0.8, 5.0, c(0x14181c));
            }
            for i in 0..10 {
                for j in 0..2 {
                    m.b(t, -w / 2.0 + (i as f32 + 0.5) * w / 10.0, y0 + 1.0, 24.0 + j as f32 * 3.0, w / 10.0, 2.0, 3.0, if (i + j) % 2 == 0 { c(0xffd84a) } else { c(0x15171a) });
                }
            }
            m.s(t, 0.0, -6.0, 29.6, w, s - 18.0, 1.4, c(0x3a4a5a));
            parapet(m, t, w + 1.0, s - 5.0 - 12.0, 30.0, 2.4, 3.0, fc);
            m.b(t, w * 0.3, -12.0, 31.0, 2.0, 2.0, 28.0, c(0xc8ced4));
            for k in 0..3 {
                m.b(t, w * 0.3, -12.0, 40.0 + k as f32 * 6.0, 13.0 - k as f32 * 3.0, 1.2, 1.2, c(0xc8ced4));
            }
            m.e(t, w * 0.3, -12.0, 59.0, 3.0, 3.0, 3.0, if blink(time, 1.5, 0.3) { c(0xff3030) } else { c(0x501010) });
        }
        BT::Rnd => {
            m.s(t, 0.0, 0.0, 0.0, s, s, 1.6, c(0x8a949c));
            let q = mv(t, 0.0, -4.0, 1.6);
            let d2 = s - 14.0;
            m.b(&q, 0.0, 0.0, 0.0, w, d2, 30.0, c(0xf0f4f6));
            m.e(&q, 0.0, d2 / 2.0 + 0.6, 8.0, w - 8.0, 1.2, 15.0, c(0xb8ecff));
            for i in 0..6 {
                m.b(&q, -w / 2.0 + 4.0 + i as f32 * (w - 8.0) / 5.0, d2 / 2.0 + 1.2, 7.0, 1.4, 1.2, 17.0, c(0xd0d8de));
            }
            for (k, x) in [-16.0, 2.0, 18.0].iter().enumerate() {
                m.b(&q, *x, d2 / 2.0 + 1.7, 8.0, 5.0, 0.8, 9.0, [c(0x1d2430), c(0x3a8a6a), c(0x8a4ac0)][k]);
            }
            m.b(&q, 0.0, d2 / 2.0 + 1.2, 25.0, w, 1.8, 3.0, fc);
            m.s(&q, 0.0, 0.0, 30.0, w, d2, 1.4, c(0xc0c8ce));
            parapet(m, &q, w + 2.0, d2 + 2.0, 30.0, 2.6, 3.4, WHITE);
            // giant flasks bubbling on the roof
            for k in 0..3 {
                let x = -18.0 + k as f32 * 18.0;
                let col = [c(0x4dc3ff), c(0xff5ad1), c(0x8dff5a)][k];
                m.cone(&q, x, 4.0, 31.4, 8.0, 2.6, 11.0, rgba(col, 1.0), Mat::Glow);
                m.cyl(&q, x, 4.0, 42.4, 2.6, 6.0, c(0xe0f0f4));
                m.cyl(&q, x, 4.0, 48.4, 3.6, 1.4, WHITE);
                let p = (time * 0.7 + k as f32 * 0.3).fract();
                m.ball(&q, x, 4.0, 51.0 + p * 12.0, 2.8 * (1.0 - p), rgba(col, 0.7), Mat::Plain);
            }
            fan(m, &q, 0.0, -d2 * 0.34, 31.4, 4.4, time);
        }
        BT::Mixer => {
            m.s(t, 0.0, 0.0, 0.0, s, s, 1.6, c(0x3c424a));
            m.b(t, 0.0, -8.0, 1.6, w, s - 24.0, 14.0, c(0x5c6876));
            for (x, col) in [(-1.0, c(0x39ff6a)), (1.0, c(0xff5ad1))] {
                let x = x * (h - 17.0);
                m.cone(t, x, -h * 0.4, 20.0, 4.0, 11.0, 12.0, c(0xb4bcc6), Mat::Plain);
                m.cyl(t, x, -h * 0.4, 32.0, 11.0, 5.0, c(0xc8d0d8));
                m.cone(t, x, -h * 0.4, 37.0, 9.5, 8.0, 1.0, col, Mat::Glow);
                m.bar(t, (x, -h * 0.4, 20.0), (0.0, 8.0, 18.0), 3.4, col, Mat::Glow);
            }
            let r = roll(&mv(t, 0.0, 10.0, 18.0), std::f32::consts::FRAC_PI_2);
            let r = yaw(&r, time * 2.0);
            m.cyl(&r, 0.0, 0.0, -12.0, 14.0, 24.0, c(0x7c8896));
            m.cyl(&r, 0.0, 0.0, 12.0, 10.0, 1.6, c(0x2a2e34));
            m.cone(&r, 0.0, 0.0, 13.6, 6.0, 6.0, 0.8, c(0xb05aff), Mat::Glow);
            for k in 0..4 {
                let r = yaw(&r, k as f32 * 1.57);
                m.b(&r, 11.6, 0.0, -12.5, 4.0, 4.0, 25.4, c(0xe0a020));
            }
            m.b(t, 0.0, h - 3.0, 1.6, w, 3.0, 3.6, fc);
        }
        BT::Sentry => {
            m.cyl(t, 0.0, 0.0, 0.0, h, 4.0, c(0x5a626c));
            for k in 0..3 {
                let q = yaw(t, k as f32 * 2.094 + 0.5);
                m.bar(&q, (h * 0.4, 0.0, 10.0), (h + 4.0, 0.0, 0.6), 3.4, c(0x3a4048), Mat::Plain);
            }
            m.cyl(t, 0.0, 0.0, 4.0, 6.0, 8.0, c(0x3a4048));
            let q = yaw(&mv(t, 0.0, 0.0, 12.0), ang);
            m.b(&q, 0.0, 0.0, 0.0, 18.0, 15.0, 9.0, darken(fc, 0.15));
            m.b(&q, -1.0, 0.0, 9.0, 13.0, 11.0, 2.4, c(0x3a4048));
            m.b(&q, -11.0, 0.0, 1.0, 6.0, 18.0, 9.0, c(0x8a7444));
            for (i, y) in [-4.0, 4.0].iter().enumerate() {
                let k = if (time * 40.0) as usize % 2 == i { flash * 30.0 } else { 0.0 };
                m.b(&q, 18.0 - k, *y, 3.0, 22.0, 3.0, 3.0, c(0x15181c));
                if flash > 0.0 && k > 0.0 {
                    m.ball(&q, 31.0, *y, 4.5, 4.2, c(0xfff0a0), Mat::Glow);
                }
            }
            m.e(&q, 9.2, 0.0, 5.0, 0.8, 2.6, 2.6, if blink(time, 1.5, 0.2) { c(0xff4040) } else { c(0x501010) });
        }
        BT::Flamer => {
            m.s(t, 0.0, 0.0, 0.0, s, s, 2.0, c(0x4c4440));
            for k in 0..2 {
                let y = -h + 11.0 + k as f32 * (s - 22.0);
                m.cyl(t, -h + 11.0, y, 2.0, 7.0, 18.0, c(0xd04030));
                m.cone(t, -h + 11.0, y, 20.0, 7.0, 2.4, 4.0, c(0xd04030), Mat::Plain);
                m.cyl(t, -h + 11.0, y, 10.0, 7.2, 2.4, c(0xffd040));
                m.bar(t, (-h + 11.0, y, 14.0), (4.0, 0.0, 8.0), 2.6, c(0x2a2e33), Mat::Plain);
            }
            m.cyl(t, 5.0, 0.0, 2.0, h * 0.46, 7.0, c(0x4a525a));
            let q = yaw(&mv(t, 5.0, 0.0, 9.0), ang);
            m.b(&q, 0.0, 0.0, 0.0, 15.0, 14.0, 10.0, fc);
            m.b(&q, h * 0.6, 0.0, 2.6, h + 2.0, 5.4, 5.4, c(0x24282d));
            m.b(&q, h + 8.0, 0.0, 1.4, 6.0, 8.0, 8.0, c(0x7a828a));
            m.ball(&q, h + 13.0, 0.0, 5.4, 1.8 + (time * 25.0).sin().abs(), c(0x5ab0ff), Mat::Glow);
            if flash > 0.0 {
                for k in 0..6 {
                    let d = 14.0 + k as f32 * 10.0;
                    m.ball(&q, h + d, (time * 20.0 + k as f32).sin() * 3.0, 5.4, 4.0 + k as f32 * 1.8, Color::new(1.0, 0.45 + 0.08 * k as f32, 0.1, 0.95 - k as f32 * 0.1), Mat::Glow);
                }
            }
        }
        BT::Shock => {
            m.s(t, 0.0, 0.0, 0.0, s, s, 2.4, c(0x3c4452));
            for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                m.cyl(t, x * (h - 6.0), y * (h - 6.0), 2.4, 4.0, 9.0, c(0xe8ecf0));
                m.cyl(t, x * (h - 6.0), y * (h - 6.0), 6.0, 4.8, 2.0, c(0x8a94a0));
            }
            for k in 0..5 {
                m.cyl(t, 0.0, 0.0, 2.4 + k as f32 * 4.6, h * 0.5 - k as f32 * 1.4, 3.6, if k % 2 == 0 { c(0xd08a44) } else { c(0xa8662c) });
            }
            let p = 0.5 + 0.5 * (time * 4.0).sin();
            m.ball(t, 0.0, 0.0, 31.0, 7.0 + flash * 10.0, lighten(c(0x8fd0ff), p * 0.5), Mat::Glow);
            if blink(time, 3.0, 0.5) || flash > 0.0 {
                let n = if flash > 0.0 { 5 } else { 2 };
                for j in 0..n {
                    let a = j as f32 * 1.7 + (time * 13.0).floor();
                    let mut q = (0.0, 0.0, 31.0);
                    for k in 1..5 {
                        let r = k as f32 * h * 0.26;
                        let z = 31.0 - k as f32 * 5.0 + (time * 50.0 + k as f32 + j as f32).sin() * 3.0;
                        let e = ((a + k as f32 * 0.2).cos() * r + (time * 47.0 + k as f32).sin() * 2.0, (a + k as f32 * 0.2).sin() * r, z);
                        m.bar(t, q, e, 1.3, c(0xd8f0ff), Mat::Glow);
                        q = e;
                    }
                }
            }
            m.b(t, 0.0, h - 1.4, 2.4, s * 0.5, 2.0, 3.0, fc);
        }
        BT::Rocket => {
            m.s(t, 0.0, 0.0, 0.0, s, s, 2.0, c(0x4a5058));
            m.cyl(t, 0.0, 0.0, 2.0, h * 0.62, 5.0, c(0x7a848e));
            let q = yaw(&mv(t, 0.0, 0.0, 7.0), ang);
            for y in [-15.0, 15.0] {
                m.b(&q, 0.0, y, 0.0, 10.0, 3.0, 16.0, fc);
            }
            let q = pitch(&mv(&q, -flash * 16.0, 0.0, 12.0), 0.0);
            m.b(&q, 0.0, 0.0, -2.0, 30.0, 26.0, 18.0, c(0x5c6a4a));
            m.b(&q, 15.2, 0.0, -2.0, 1.4, 26.6, 18.6, c(0x3a4430));
            for i in 0..3 {
                for j in 0..2 {
                    let (y, z) = (-8.0 + i as f32 * 8.0, 1.0 + j as f32 * 8.0);
                    m.b(&q, 16.0, y, z, 1.0, 5.6, 5.6, c(0x14161a));
                    if !(flash > 0.0 && i == 1 && j == 0) {
                        m.b(&q, 17.2, y, z + 1.2, 2.4, 3.2, 3.2, c(0xe04030));
                    }
                }
            }
            if flash > 0.0 {
                m.ball(&q, -20.0, 0.0, 6.0, 8.0, c(0xffc870), Mat::Glow);
            }
        }
        BT::Cannon => {
            m.s(t, 0.0, 0.0, 0.0, s + 6.0, s + 6.0, 3.0, c(0x3c424a));
            m.b(t, 0.0, 0.0, 3.0, s - 4.0, s - 4.0, 8.0, c(0x646e7a));
            m.b(t, 0.0, 0.0, 11.0, s - 16.0, s - 16.0, 4.0, c(0x4e5864));
            for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                m.cyl(t, x * (h - 3.0), y * (h - 3.0), 3.0, 7.0, 14.3, c(0x7a8692));
                m.cyl(t, x * (h - 3.0), y * (h - 3.0), 17.0, 5.0, 2.0, fc);
            }
            m.cyl(t, 0.0, 0.0, 15.0, h * 0.55, 4.0, c(0x343a42));
            let q = yaw(&mv(t, 0.0, 0.0, 19.0), ang);
            m.b(&q, -2.0, 0.0, 0.0, h * 1.0, h * 0.86, 13.0, c(0x5a6470));
            m.b(&q, -4.0, 0.0, 13.0, h * 0.6, h * 0.5, 3.4, fc);
            let g = flash * 36.0;
            m.b(&q, h * 0.85 - g, 0.0, 2.6, h + 10.0, 8.0, 8.0, c(0x24282e));
            m.b(&q, h * 1.45 - g, 0.0, 1.0, 10.0, 11.0, 11.0, c(0x343a42));
            muzzle(m, &q, h * 1.45 + 14.0, 6.6, 13.0, flash);
        }
        BT::Server => {
            m.s(t, 0.0, 0.0, 0.0, s, s, 1.6, c(0x343a42));
            let q = mv(t, 0.0, -4.0, 1.6);
            let d2 = s - 14.0;
            m.b(&q, 0.0, 0.0, 0.0, w, d2, 30.0, c(0x3a4452));
            // glass front showing the racks
            for k in 0..4 {
                let x = -w * 0.36 + k as f32 * w * 0.24;
                m.b(&q, x, d2 / 2.0 + 0.5, 3.0, w * 0.2, 1.4, 22.0, c(0x101418));
                for j in 0..6 {
                    for i in 0..3 {
                        let on = (time * 7.0 + (k * 8 + j * 3 + i) as f32 * 1.7).sin() > 0.1;
                        m.e(&q, x - 3.6 + i as f32 * 3.6, d2 / 2.0 + 1.5, 5.0 + j as f32 * 3.2, 2.0, 0.6, 1.4, if !on { c(0x183828) } else if i == 1 { c(0x4ab0ff) } else { c(0x40ff80) });
                    }
                }
            }
            m.b(&q, 0.0, d2 / 2.0 + 1.0, 26.6, w, 1.8, 3.0, fc);
            m.s(&q, 0.0, 0.0, 30.0, w, d2, 1.4, c(0x2a323c));
            for k in 0..3 {
                fan(m, &q, -w * 0.3 + k as f32 * w * 0.3, 4.0, 31.4, 6.0, time + k as f32);
            }
            m.b(&q, w / 2.0 - 5.0, -d2 * 0.36, 31.4, 1.8, 1.8, 24.0, c(0xc8ced4));
            m.e(&q, w / 2.0 - 5.0, -d2 * 0.36, 55.4, 2.8, 2.8, 2.8, if blink(time, 1.0, 0.0) { c(0xff4040) } else { c(0x501818) });
        }
        BT::Precinct => {
            let navy = c(0x1f3268);
            let o = s + 22.0;
            m.s(t, 0.0, 0.0, 0.0, o, o, 1.6, c(0x4a5058));
            let q = mv(t, 0.0, -8.0, 1.6);
            let d2 = s - 18.0;
            m.b(&q, 0.0, 0.0, 0.0, w, d2, 38.0, c(0xd8d2c2));
            m.b(&q, 0.0, 0.0, 0.0, w + 2.0, d2 + 2.0, 5.0, c(0x9a9484));
            for r in 0..2 {
                windows(m, &q, w, d2, 9.0 + r as f32 * 13.0, 8.0, 8, 90 + r, c(0xcfe4ff));
            }
            m.b(&q, 0.0, d2 / 2.0 + 1.0, 33.0, w, 2.0, 5.0, navy);
            // columned entrance
            for x in [-15.0, -5.0, 5.0, 15.0] {
                m.cyl(&q, x, d2 / 2.0 + 9.0, 0.0, 2.2, 24.0, c(0xf0ece0));
            }
            m.b(&q, 0.0, d2 / 2.0 + 6.0, 24.0, 40.0, 13.0, 6.0, navy);
            m.e(&q, 0.0, d2 / 2.0 + 13.0, 25.4, 26.0, 1.0, 3.2, c(0xdfeaff));
            m.s(&q, 0.0, 0.0, 38.0, w, d2, 1.4, c(0xa8a292));
            parapet(m, &q, w + 2.0, d2 + 2.0, 38.0, 3.0, 4.0, c(0xe8e2d2));
            // gold star badge on the roof
            m.cyl(&q, 0.0, 0.0, 39.4, 19.0, 4.0, navy);
            for k in 0..5 {
                let r = yaw(&mv(&q, 0.0, 0.0, 43.4), k as f32 * 1.2566 - 1.5708);
                m.b(&r, 8.0, 0.0, 0.0, 12.0, 6.0, 2.6, c(0xf0c030));
                m.b(&r, 14.0, 0.0, 0.0, 6.0, 3.0, 2.6, c(0xf0c030));
            }
            m.cyl(&q, 0.0, 0.0, 43.4, 6.5, 3.6, c(0xf0c030));
            // dish gun on the corner
            let r = yaw(&mv(&q, w / 2.0 - 13.0, -d2 / 2.0 + 13.0, 39.4), ang);
            m.cyl(&r, 0.0, 0.0, 0.0, 7.0, 6.0, navy);
            m.b(&r, 12.0, 0.0, 6.0, 24.0, 4.0, 4.0, c(0x15181c));
            muzzle(m, &r, 27.0, 8.0, 4.5, flash);
            for (i, x) in [-h + 14.0, -h + 50.0, h - 14.0].iter().enumerate() {
                let r = mv(t, *x, o / 2.0 - 9.0, 1.6);
                cruiser(m, &r, blink(time + i as f32 * 0.3, 3.0, 0.5));
            }
        }
        BT::Wall => {
            m.b(t, 0.0, 0.0, 0.0, s, s, 5.0, c(0x8a8e94));
            m.s(t, 0.0, 0.0, 5.0, s - 5.0, s - 5.0, 16.0, c(0xb4b8bd));
            for i in 0..4 {
                let x = -s / 2.0 + 5.0 + i as f32 * (s - 10.0) / 3.0;
                m.b(t, x, s / 2.0 - 2.2, 9.0, (s - 10.0) / 6.0, 1.0, 5.0, if i % 2 == 0 { c(0xf0b820) } else { c(0x22242a) });
            }
        }
        BT::Academy => {
            m.s(t, 0.0, 0.0, 0.0, s, s, 1.6, c(0x3f5a3c));
            let q = mv(t, -s * 0.2, -3.0, 1.6);
            let (bw, bd) = (s * 0.55, s - 12.0);
            m.b(&q, 0.0, 0.0, 0.0, bw, bd, 32.0, c(0xa84a3c));
            m.b(&q, 0.0, 0.0, 15.0, bw + 1.0, bd + 1.0, 1.6, c(0xe8e0d0));
            windows(m, &q, bw, bd, 19.0, 8.0, 3, seed, warm());
            door(m, &q, 0.0, bd / 2.0, darken(fc, 0.4));
            m.s(&q, 0.0, 0.0, 32.0, bw, bd, 1.4, c(0x5c4a44));
            parapet(m, &q, bw + 2.0, bd + 2.0, 32.0, 2.6, 4.0, c(0xe8e0d0));
            m.b(&q, 0.0, 4.0, 33.4, 16.0, 14.0, 12.0, c(0xe8e0d0));
            m.e(&q, 0.0, 11.4, 36.0, 7.0, 0.8, 7.0, c(0xfff0c0));
            m.gable(&q, 0.0, 4.0, 45.4, 19.0, 17.0, 7.0, fc, c(0xe8e0d0));
            for i in 0..3 {
                let a = mv(t, h - 13.0, -h + 14.0 + i as f32 * 22.0, 1.6);
                m.b(&a, 0.0, 0.0, 0.0, 2.6, 2.6, 8.0, c(0x8a6a3a));
                m.b(&a, 0.0, 0.0, 8.0, 10.0, 6.0, 11.0, c(0xd8b070));
                m.ball(&a, 0.0, 0.0, 22.0, 4.0, c(0xd8b070), Mat::Plain);
                m.b(&a, 0.0, 3.2, 11.0, 6.0, 0.8, 5.4, c(0xe03030));
                m.b(&a, 0.0, 3.8, 12.4, 2.6, 0.8, 2.6, WHITE);
                m.b(&a, 0.0, 0.0, 15.0, 20.0, 2.0, 2.0, c(0x8a6a3a));
            }
            flag(m, t, h - 6.0, h - 5.0, 1.6, 34.0, fc, time);
        }
        BT::Market => {
            m.s(t, 0.0, 0.0, 0.0, s, s, 1.2, c(0x54493e));
            for i in 0..3 {
                let x = -s / 3.0 + i as f32 * s / 3.0;
                let wd = s / 3.0 - 4.0;
                let q = mv(t, x, -h + 19.0, 1.2);
                for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                    m.b(&q, a * (wd / 2.0 - 1.0), b * 12.0, 0.0, 1.8, 1.8, 20.0, c(0xa87a4a));
                }
                m.b(&q, 0.0, 8.0, 0.0, wd, 8.0, 8.0, c(0x8a5a34));
                for k in 0..3 {
                    m.b(&q, -wd / 3.0 + k as f32 * wd / 3.0, 8.0, 8.0, wd / 4.0, 6.0, 3.0, [c(0x8dff5a), c(0xffb040), c(0xff6ab8)][(k + i) % 3]);
                }
                let tp = roll(&mv(&q, 0.0, 0.0, 20.0), 0.16);
                for k in 0..4 {
                    m.b(&tp, -wd / 2.0 + (k as f32 + 0.5) * wd / 4.0, 1.0, 0.0, wd / 4.0, 30.0, 1.6, if k % 2 == 0 { fc } else { c(0xf4f0e8) });
                }
            }
            for k in 0..4 {
                let a = time * 0.5 + k as f32 * 1.6;
                let p = mv(t, a.cos() * h * 0.6, h * 0.45 + a.sin() * 8.0, 1.2);
                person(m, &scl(&yaw(&p, a + 1.57), 0.62), k * 5 + 11, (time * 6.0 + k as f32).sin() * 0.7);
            }
            for i in 0..7 {
                m.e(t, -h + 5.0 + i as f32 * (s - 10.0) / 6.0, h - 3.0, 18.0 + (i as f32 * 1.3).sin(), 2.0, 2.0, 2.0, [c(0xff6a6a), c(0xffe04d), c(0x6affa0)][i % 3]);
            }
            for x in [-1.0, 1.0] {
                m.b(t, x * (h - 3.0), h - 3.0, 1.2, 1.8, 1.8, 18.0, c(0xa87a4a));
            }
        }
    }
}

/// Police car with a working light bar.
pub fn cruiser(m: &mut M, t: &T, ph: bool) {
    car_t(m, t, c(0xf2f4f6));
    m.b(t, -2.0, 0.0, 3.0, 12.0, 15.4, 4.8, c(0x15203c));
    m.b(t, -2.0, 0.0, 14.2, 4.0, 11.0, 0.8, c(0x22262c));
    m.e(t, -2.0, -3.4, 15.0, 3.4, 5.0, 2.4, if ph { c(0xff3030) } else { c(0x601818) });
    m.e(t, -2.0, 3.4, 15.0, 3.4, 5.0, 2.4, if ph { c(0x142a60) } else { c(0x3a78ff) });
}

/// Police van for the SWAT team, with the same light bar.
pub fn swat_van(m: &mut M, t: &T, ph: bool) {
    let (body, dark) = (c(0x1c2230), c(0x0f1218));
    for (wx, wy) in [(-11.0, -8.0), (11.0, -8.0), (-11.0, 8.0), (11.0, 8.0)] {
        m.b(t, wx, wy, 0.0, 7.4, 2.8, 7.0, c(0x15171b));
    }
    m.b(t, -3.0, 0.0, 3.0, 31.0, 16.4, 15.0, body);
    m.b(t, 15.0, 0.0, 3.0, 7.0, 16.0, 7.0, body);
    m.b(t, 13.4, 0.0, 10.0, 3.0, 14.4, 6.0, c(0x243240));
    m.b(t, -3.0, 0.0, 8.6, 31.4, 16.8, 1.8, c(0xf2f4f6));
    m.b(t, 18.8, 0.0, 3.0, 1.2, 17.0, 3.0, dark);
    for s in [-1.0, 1.0] {
        m.e(t, 18.6, s * 5.8, 7.0, 0.8, 3.0, 2.0, c(0xfff3c0));
        m.e(t, -18.6, s * 6.0, 6.0, 0.8, 2.6, 2.0, c(0xe03030));
    }
    m.b(t, 6.0, 0.0, 18.0, 4.0, 12.0, 0.8, c(0x22262c));
    m.e(t, 6.0, -3.6, 18.8, 3.4, 5.2, 2.4, if ph { c(0xff3030) } else { c(0x601818) });
    m.e(t, 6.0, 3.6, 18.8, 3.4, 5.2, 2.4, if ph { c(0x142a60) } else { c(0x3a78ff) });
}

/// Upgrades change how a building looks, and each adds to the last: 2 steel trim and corner posts,
/// 3 rooftop annex with a dish and razor wire, 4 armour plates and floodlights, 5 gold corners, neon and crest,
/// 10 gold bands and a beacon, 15 a turning holo ring, 20 a diamond aura.
fn levels(m: &mut M, t: &T, k: &Look) {
    let s = k.bt.d().s;
    let h = s / 2.0;
    let fc = FAC[k.f].c;
    let gold = c(GOLD);
    let steel = c(STEEL);
    let top = height(k.bt);
    let roofed = !matches!(k.bt, BT::Front(_) | BT::Airstrip | BT::Port | BT::Tower | BT::Mortar | BT::Camera | BT::Nest | BT::Sentry | BT::Shock | BT::Cannon | BT::Combo(_) | BT::Bunker | BT::Launcher | BT::Rocket | BT::Flamer | BT::Outpost | BT::Market | BT::Gym | BT::Lux(_));
    let corners = [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)];
    let time = k.time;
    parapet(m, t, s + 3.0, s + 3.0, 0.0, 2.0, 4.0, steel);
    for (x, y) in corners {
        m.b(t, x * (h + 1.0), y * (h + 1.0), 0.0, 5.0, 5.0, 12.0, steel);
        m.b(t, x * (h + 1.0), y * (h + 1.0), 12.0, 3.0, 3.0, 2.0, c(0xd8dee4));
    }
    if k.lvl >= 3 {
        // razor wire between the posts
        for z in [7.0, 10.0] {
            m.b(t, 0.0, h + 1.0, z, s, 0.6, 0.6, c(0xc8ced6));
            m.b(t, -h - 1.0, 0.0, z, 0.6, s, 0.6, c(0xc8ced6));
            m.b(t, h + 1.0, 0.0, z, 0.6, s, 0.6, c(0xc8ced6));
        }
        if roofed {
            let aw = s * 0.3;
            let q = mv(t, h - aw * 0.5 - 8.0, -h + aw * 0.4 + 8.0, top - 4.0);
            m.b(&q, 0.0, 0.0, 0.0, aw, aw * 0.8, 15.0, c(0x707c8a));
            m.e(&q, 0.0, aw * 0.4 + 0.4, 6.0, aw * 0.6, 0.8, 4.4, warm());
            m.s(&q, 0.0, 0.0, 15.0, aw + 2.0, aw * 0.8 + 2.0, 1.6, fc);
            m.b(&q, 0.0, 0.0, 16.6, 2.0, 2.0, 5.0, steel);
            let d = pitch(&yaw(&mv(&q, 0.0, 0.0, 22.0), 0.8 + (time * 0.15).sin() * 0.5), -0.8);
            m.cone(&d, 0.0, 0.0, 0.0, 2.0, aw * 0.36, 4.0, c(0xe8edf2), Mat::Plain);
            m.b(&d, 0.0, 0.0, 2.0, 1.0, 1.0, 8.0, c(0x6b727c));
        }
    }
    if k.lvl >= 4 {
        let n = (s / 16.0) as i32;
        for i in 0..n {
            let y = -h + (i as f32 + 0.5) * s / n as f32;
            for x in [-1.0, 1.0] {
                m.b(t, x * (h + 2.6), y, 0.0, 2.6, s / n as f32 - 2.4, 17.0, c(0x66707c));
                m.b(t, x * (h + 3.0), y, 13.0, 2.8, s / n as f32 - 2.0, 1.6, fc);
            }
        }
        for (i, (x, y)) in [(-1.0f32, -1.0f32), (1.0, 1.0)].iter().enumerate() {
            let q = mv(t, x * (h + 7.0), y * (h + 7.0), 0.0);
            m.b(&q, 0.0, 0.0, 0.0, 2.4, 2.4, 28.0, c(0x4a525c));
            let a = yaw(&mv(&q, 0.0, 0.0, 28.0), time * 0.8 + i as f32 * 3.1);
            m.b(&a, 0.0, 0.0, 0.0, 5.0, 7.0, 5.0, c(0x2a2e34));
            m.e(&a, 2.8, 0.0, 0.8, 0.8, 5.6, 3.6, c(0xfff6d0));
            let b = pitch(&mv(&a, 3.0, 0.0, 2.0), 1.0);
            m.cone(&b, 0.0, 0.0, -42.0, 13.0, 2.0, 42.0, Color::new(1.0, 0.95, 0.75, 0.07), Mat::Glow);
        }
    }
    if k.lvl >= 5 {
        for (x, y) in corners {
            m.b(t, x * (h + 1.0), y * (h + 1.0), 0.0, 6.4, 6.4, 15.4, gold);
            m.ball(t, x * (h + 1.0), y * (h + 1.0), 17.0, 3.4, gold, Mat::Plain);
        }
        let p = 0.25 + 0.25 * (time * 2.5).sin();
        neon(m, t, s + 4.0, s + 4.0, 3.0, lighten(fc, p));
        let q = mv(t, -h + 10.0, h + 4.0, 0.0);
        m.b(&q, 0.0, 0.0, 0.0, 2.0, 2.0, 12.0, gold);
        m.b(&q, 0.0, 0.0, 12.0, 14.0, 2.4, 12.0, gold);
        m.e(&q, 0.0, 1.2, 14.0, 9.0, 1.2, 8.0, fc);
    }
    if k.lvl >= 10 {
        for z in [0.35, 0.7] {
            m.b(t, 0.0, h - 2.0, top * z, s - 4.0, 1.4, 1.8, gold);
        }
        let b = 0.5 + 0.5 * (time * 4.0).sin();
        let q = mv(t, 0.0, -h + 5.0, top);
        m.b(&q, 0.0, 0.0, -4.0, 4.0, 4.0, 18.0, gold);
        m.ball(&q, 0.0, 0.0, 17.0, 4.6 + b, lighten(c(0xffc84a), b * 0.5), Mat::Glow);
        m.cone(&q, 0.0, 0.0, 17.0, 1.4, 4.0, 70.0, Color::new(1.0, 0.85, 0.4, 0.10 + 0.08 * b), Mat::Glow);
    }
    if k.lvl >= 15 {
        let q = yaw(&mv(t, 0.0, 0.0, top + 16.0), time * 0.8);
        for j in 0..10 {
            let a = yaw(&q, j as f32 * std::f32::consts::TAU / 10.0);
            m.part(&a, h + 8.0, 0.0, (time * 2.0 + j as f32).sin() * 1.5, 2.2, (h + 8.0) * 0.46, 3.0, rgba(lighten(fc, 0.2), 0.8), Mat::Glow);
        }
    }
    if k.lvl >= 20 {
        for (j, (x, y)) in corners.iter().enumerate() {
            let q = yaw(&mv(t, x * (h + 12.0), y * (h + 12.0), 24.0 + (time * 2.0 + j as f32).sin() * 3.0), time);
            m.cone(&q, 0.0, 0.0, 0.0, 0.4, 5.4, 7.0, c(0x8fe4ff), Mat::Glow);
            m.cone(&q, 0.0, 0.0, 7.0, 5.4, 2.6, 4.0, c(0xd8f8ff), Mat::Glow);
        }
        m.cone(t, 0.0, 0.0, 0.0, h * 1.5, h * 1.35, top + 18.0, Color::new(0.6, 0.9, 1.0, 0.05), Mat::Glow);
    }
}

/// Everything a placed building shows: body, upgrades, boosts and construction work.
pub fn building(m: &mut M, t: &T, k: &Look) {
    let s = k.bt.d().s;
    let h = s / 2.0;
    let top = height(k.bt);
    if k.done {
        body(m, t, k);
        if k.lvl >= 2 && !matches!(k.bt, BT::Wall | BT::Spikes) {
            levels(m, t, k);
        }
        // one crate-sized module per installed boost, on the kerb
        let mut x = -h + 6.0;
        for (b, col) in [0x8dff5a, 0x4dc3ff, 0xb8c0c8].iter().enumerate() {
            if k.boosts & (1 << b) != 0 {
                m.b(t, x, h + 7.0, 0.0, 9.0, 8.0, 10.0, c(0x1c2026));
                m.e(t, x, h + 11.2, 2.6, 6.0, 0.8, 5.0, c(*col));
                m.e(t, x, h + 7.0, 10.0, 5.0, 4.0, 1.2, c(*col));
                x += 11.0;
            }
        }
        return;
    }
    // under construction: rising shell inside scaffolding, hazard fence round the lot
    let p = k.prog.clamp(0.0, 1.0);
    m.s(t, 0.0, 0.0, 0.0, s + 0.6, s + 0.6, 1.5, c(0x6a5a44));
    if p > 0.04 {
        body(m, &scl_h(t, 0.06 + 0.94 * p), k);
    }
    let y = c(0xe8b428);
    let th = top.max(14.0) + 8.0;
    let n = (s / 24.0).ceil() as i32;
    for i in 0..=n {
        let x = -h + i as f32 * s / n as f32;
        for yy in [-h - 3.0, h + 3.0] {
            m.b(t, x, yy, 0.0, 1.8, 1.8, th, c(0xa8b0b8));
        }
    }
    for z in [0.45, 0.95] {
        m.b(t, 0.0, h + 3.0, th * z, s + 4.0, 5.0, 1.2, c(0xa87c4c));
        m.b(t, -h - 3.0, 0.0, th * z, 2.0, s + 6.0, 1.2, c(0xa8b0b8));
        m.b(t, h + 3.0, 0.0, th * z, 2.0, s + 6.0, 1.2, c(0xa8b0b8));
    }
    let nb = (s / 10.0) as i32;
    for i in 0..nb {
        m.b(t, -h + (i as f32 + 0.5) * s / nb as f32, h + 6.6, 2.0, s / nb as f32, 1.4, 5.0, if i % 2 == 0 { y } else { c(0x1c1c20) });
    }
    if s > 50.0 {
        // small tower crane swinging a beam
        let q = mv(t, -h - 2.0, -h - 2.0, 0.0);
        m.b(&q, 0.0, 0.0, 0.0, 4.4, 4.4, th + 26.0, y);
        let r = yaw(&mv(&q, 0.0, 0.0, th + 26.0), 0.7 + (k.time * 0.5).sin() * 0.5);
        m.b(&r, s * 0.36, 0.0, 0.0, s * 1.05, 3.0, 3.0, y);
        m.b(&r, -8.0, 0.0, -4.0, 8.0, 6.0, 6.0, c(0x5a626c));
        m.b(&r, s * 0.6, 0.0, -18.0, 0.8, 0.8, 18.0, c(0x1c1c20));
        m.b(&r, s * 0.6, 0.0, -21.0, 18.0, 3.4, 3.0, c(0xc04a30));
    }
}
