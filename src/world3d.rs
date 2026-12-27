//! Draws the running game as a 3D brick city, then lays the flat readouts (bars, names, prices) on top.
use super::*;
use crate::blocky::*;
use crate::builds::{building, cruiser, front, height, jet, ship, swat_van, Look};
use crate::areas::lift;
use crate::city::{train_car, City};
use crate::low::{Gfx, House, What, STILL};
use macroquad::models::Vertex;
use std::collections::HashMap;

/// What the renderer remembers between frames.
pub struct Scene {
    pub studs: Texture2D,
    sink: HashMap<(i32, i32, i32), f32>,
    fog: Vec<f32>,
    cars: Vec<crate::life::Auto>,
    poses: crate::life::Poses,
    /// a driver leaned on the horn here this frame
    pub horn: Option<(f32, f32)>,
    last: f64,
    /// the Low graphics: the still tiles, the lists used again every frame, frames drawn, where a new building waits
    pub low: Option<crate::low::Low>,
    lists: (Vec<Vertex>, Vec<Vertex>),
    count: u32,
    rest: (Option<(BT, (f32, f32))>, f64),
    /// rivals left the last time we looked, and when the last one went down
    pub foes: usize,
    cheer: f32,
    /// fights of the last few seconds: where, and when the last blow or shot fell
    scare: Vec<(f32, f32, f32)>,
    cat: crate::quirks::Cat,
    /// a rival fell while you looked here: fireworks
    show: (f32, f32),
    /// who dances because you asked (key Y), and since when
    pub party: (Vec<u32>, f32),
}

/// How long a dance lasts.
const PARTY: f32 = 8.0;
/// How long somebody lies on the ground.
const DOWN: f32 = 3.2;

/// What idle crew member `id` does at this moment, if anything, and how far along it is.
fn pastime(id: u32, t: f32) -> (u8, f32) {
    let t = t + id as f32 * 3.7;
    let (slot, into) = ((t / 11.0) as i32, t % 11.0);
    let (r, long) = (hsh(id as i32, slot, 4), 3.0);
    let what = if r < 0.14 { STRETCH } else if r < 0.28 { PHONE } else if r < 0.36 { DANCE } else if r < 0.42 { WAVE } else { 0 };
    if into < long { (what, into / long) } else { (0, 0.0) }
}
impl Scene {
    pub fn new(studs: Texture2D) -> Scene {
        Scene { studs, sink: HashMap::new(), fog: vec![], cars: crate::life::fleet(), poses: Default::default(), horn: None, last: 0.0, low: None, lists: Default::default(), count: 0, rest: (None, 0.0), foes: 0, cheer: -99.0, scare: vec![], cat: Default::default(), show: (0.0, 0.0), party: (vec![], -99.0) }
    }
}

impl Scene {
    /// Forget eased fog and cutaways (after a jump).
    pub fn clear(&mut self) {
        self.fog.clear();
        self.sink.clear();
        self.poses.clear();
        // (another city has other rivals: nobody has just fallen)
        (self.foes, self.cheer) = (0, -99.0);
        FALLEN.lock().unwrap().clear();
        if let Some(l) = &mut self.low {
            l.clear();
        }
    }
}

/// The lamps and neon of one block.
pub fn block_lamps(m: &mut M, bx: i32, by: i32, lod: u8, t: f32) {
    let (x, y) = (bx as f32 * ROAD, by as f32 * ROAD);
    if !crate::areas::is_city(bx, by) {
        crate::land::lights(m, bx, by, t);
        return;
    }
    let warm = c(0xffd08a);
    m.light(x + 14.0, y + 14.0, 135.0, warm, 0.85);
    m.light(x + 359.0, y + 191.0, 110.0, warm, 0.7);
    crate::more::block_lights(m, bx, by);
    if hsh(bx, by, 77) < 0.5 && lod > 0 {
        // neon spilling onto the pavement
        let col = [c(0xff4df0), c(0x4dfff0), c(0xff7a3a), c(0x7a6aff)][(hsh(bx, by, 78) * 3.99) as usize];
        m.light(x + 80.0 + hsh(bx, by, 79) * 240.0, y + 380.0, 110.0, col, 0.55);
    }
}
/// The light a finished building gives off.
fn glow_of(e: &Ent, bt: BT) -> Option<(f32, f32, f32, Color, f32)> {
    let d = bt.d();
    Some(match bt {
        BT::Lab(_) => (e.x, e.y + d.s * 0.4, d.s * 1.7, d.smoke.unwrap_or(WHITE), 0.75),
        BT::Front(_) => (e.x, e.y + 52.0, 140.0, if e.shut > 0.0 { c(0x4060ff) } else { c(0xffb060) }, 0.9),
        BT::Hq => (e.x, e.y + 50.0, 230.0, lighten(FAC[e.f].c, 0.2), 0.8),
        BT::Airstrip | BT::Port => (e.x, e.y, 200.0, c(0xfff0c0), 0.8),
        BT::Wall | BT::Spikes => return None,
        _ if d.atk.is_some() => (e.x, e.y, 90.0, c(0xfff0c0), 0.7),
        _ => (e.x, e.y + d.s * 0.4, d.s * 1.4, c(0xffd890), 0.7),
    })
}
/// One finished building with its shadow and level marks.
pub fn house(m: &mut M, x: f32, y: f32, k: &Look) {
    let (s, q) = (k.bt.d().s, at(x, y, G + lift(x, y)));
    if !matches!(k.bt, BT::Spikes | BT::Airstrip) {
        m.shadow(x - s * 0.42, y - s * 0.42, s * 0.84, s * 0.84, height(k.bt) * if k.done { 0.85 } else { k.prog.clamp(0.1, 0.85) });
    }
    building(m, &q, k);
    if k.done {
        level_marks(m, &q, k.lvl, s, k.f);
    }
}
/// A storefront nobody bought yet.
pub fn lot(m: &mut M, x: f32, y: f32, k: u8, t: f32) {
    m.shadow(x - 42.0, y - 36.0, 84.0, 72.0, 34.0);
    front(m, &at(x, y, G), k, None, t);
}
/// Lots are numbered from here, well above any building.
const LOT: u32 = 4_000_000_000;

/// What clears the ground, lights it or must not be hidden, for the still tiles of the Low graphics.
fn low_plan(g: &Game, ghost: Option<(BT, (f32, f32))>) -> crate::low::Plan {
    use crate::low::print;
    let mut p = crate::low::Plan::default();
    let still = crate::low::low();
    for e in g.ents.iter() {
        let Some(bt) = e.bt() else { continue };
        let s = bt.d().s + if bt == BT::Hq { 24.0 } else { 8.0 };
        p.solid.push(Rect::new(e.x - s / 2.0, e.y - s / 2.0, s, s + 6.0));
        if e.shut > 0.0 {
            p.solid.push(Rect::new(e.x - 60.0, e.y + 30.0, 120.0, 50.0));
        }
        if e.done {
            p.lamps.extend(glow_of(e, bt));
        }
        p.marks.push((e.x, e.y, print(&[1, e.x.to_bits() as u64, e.y.to_bits() as u64, bt.d() as *const _ as usize as u64, e.f as u64, e.done as u64, (e.shut > 0.0) as u64])));
        // on Low, whatever never turns or shoots becomes part of its tile
        if still && e.done && e.hp > 0.0 && bt.d().atk.is_none() {
            p.houses.push(House { id: e.id, x: e.x, y: e.y, what: What::Built(Look { bt, f: e.f, lvl: e.lvl, done: true, prog: 1.0, ang: e.ang, flash: 0.0, boosts: e.boosts, time: STILL }) });
            p.own.push((e.x, e.y, print(&[5, e.id as u64, e.lvl as u64, e.boosts as u64])));
        }
    }
    for (i, l) in g.lots.iter().enumerate() {
        if still && g.lot_owner(i).is_none() {
            p.houses.push(House { id: LOT + i as u32, x: l.1, y: l.2, what: What::Lot(l.0) });
            p.own.push((l.1, l.2, print(&[6, i as u64])));
        }
        p.solid.push(Rect::new(l.1 - 54.0, l.2 - 54.0, 108.0, 116.0));
        p.lamps.push((l.1, l.2 + 50.0, 100.0, c(0xffd890), 0.8));
        p.marks.push((l.1, l.2, print(&[2, i as u64, l.1.to_bits() as u64, l.2.to_bits() as u64])));
    }
    for tf in &g.turf {
        p.solid.push(Rect::new(tf.x - 46.0, tf.y - 46.0, 92.0, 92.0));
        p.hot.push((tf.x, tf.y));
        p.lamps.push((tf.x, tf.y, 130.0, if tf.o >= 0 { lighten(FAC[tf.o as usize].c, 0.2) } else { c(0xcfd6c8) }, 0.7));
        p.marks.push((tf.x, tf.y, print(&[3, tf.x.to_bits() as u64, tf.y.to_bits() as u64, tf.o as u64])));
    }
    if let Some((k, (x, y))) = ghost {
        let s = k.d().s + 6.0;
        p.solid.push(Rect::new(x - s / 2.0, y - s / 2.0, s, s));
        p.hot.push((x, y));
        p.marks.push((x, y, print(&[4, x.to_bits() as u64, y.to_bits() as u64, s.to_bits() as u64])));
    }
    p
}

/// Feet height: the top of the sidewalks.
const G: f32 = 2.0;

/// A box in the middle of nowhere that puffs: smoke, dust, sparks.
fn puff(m: &mut M, x: f32, y: f32, h: f32, s: f32, spin: f32, col: Color, mat: Mat) {
    let t = roll(&yaw(&at(x, y, h), spin), spin * 0.7);
    m.part(&t, 0.0, 0.0, -s / 2.0, s, s, s, col, mat);
}

/// Level marks along the street edge: a gold block for every five levels, a small stud for the rest.
fn level_marks(m: &mut M, t: &T, lvl: u8, s: f32, f: usize) {
    if lvl < 2 {
        return;
    }
    let (stars, dots) = ((lvl / 5) as i32, (lvl % 5) as i32);
    let w = stars as f32 * 10.0 + dots as f32 * 6.0;
    let y = s / 2.0 + 5.0;
    m.b(t, 0.0, y, 0.0, w + 6.0, 8.0, 2.0, c(0x15171a));
    let mut x = -w / 2.0;
    for _ in 0..stars {
        let q = yaw(&mv(t, x + 5.0, y, 2.0), std::f32::consts::FRAC_PI_4);
        m.e(&q, 0.0, 0.0, 0.0, 5.6, 5.6, 3.4, c(0xffc63d));
        x += 10.0;
    }
    for _ in 0..dots {
        m.e(t, x + 3.0, y, 2.0, 3.6, 3.6, 2.2, lighten(FAC[f].c, 0.25));
        x += 6.0;
    }
}

impl App {
    /// The entity drawn under this screen point: crew first, then whichever building is in front.
    pub fn pick(g: &Game, v: &View, mx: f32, my: f32) -> Option<u32> {
        let mut best: Option<(f32, u32)> = None;
        for e in g.ents.iter().filter(|e| !e.is_b() && g.can_see(e)) {
            let (ax, ay) = v.w2s(e.x, e.y);
            let (bx, by) = v.w2sh(e.x, e.y, 36.0);
            let k = (((mx - ax) * (bx - ax) + (my - ay) * (by - ay)) / ((bx - ax).powi(2) + (by - ay).powi(2)).max(1.0)).clamp(0.0, 1.0);
            let d = (mx - ax - (bx - ax) * k).hypot(my - ay - (by - ay) * k);
            if d < (e.rad() + 4.0) * v.scale(e.x, e.y) + 3.0 && best.map(|b| d < b.0).unwrap_or(true) {
                best = Some((d, e.id));
            }
        }
        if let Some((_, id)) = best {
            return Some(id);
        }
        let mut top: Option<(f32, u32)> = None;
        for e in g.ents.iter().filter(|e| e.is_b() && g.can_see(e)) {
            let Some(bt) = e.bt() else { continue };
            let (s, h) = (bt.d().s / 2.0, if e.done { height(bt) } else { 20.0 });
            let hit = (0..=6).any(|i| {
                let (x, y) = v.s2wh(mx, my, G + h * i as f32 / 6.0);
                (x - e.x).abs() <= s && (y - e.y).abs() <= s
            });
            if hit && top.map(|t| e.y > t.0).unwrap_or(true) {
                top = Some((e.y, e.id));
            }
        }
        top.map(|t| t.1)
    }
    /// The unowned storefront lot drawn under this screen point.
    pub fn pick_lot(g: &Game, v: &View, mx: f32, my: f32) -> Option<usize> {
        (0..5).find_map(|i| {
            let (x, y) = v.s2wh(mx, my, G + i as f32 * 9.0);
            g.lot_at(x, y)
        })
    }

    pub(crate) fn draw_world(&mut self) {
        let v = self.view();
        let t = self.t;
        let now = get_time();
        let dt = ((now - self.scene.last) as f32).clamp(0.0, 0.1);
        self.scene.last = now;
        let (mx, my) = self.point();
        let (mwx, mwy) = v.s2w(mx, my);
        // on Low nothing moves by itself except what fights and who walks
        let (calm, ultra) = (crate::low::low(), crate::low::ultra());
        let ts = if calm { STILL } else { t };
        let g = self.g.as_mut().unwrap();
        g.view = v.world_rect();
        let wr = g.view;
        let z = v.z;
        // on Low and Medium the scenery is kept in tiles (low.rs) and only what moves is worked out here
        let low = crate::low::tiled();
        let lod: u8 = match crate::low::gfx() {
            Gfx::Low | Gfx::Medium => crate::low::near(z).min(1),
            Gfx::Ultra => 0,
            Gfx::High => if z < 0.72 { 0 } else if z < 1.5 { 1 } else { 2 },
        };

        // fog of war: the minimap texture, and a smoothed copy for the world
        if self.scene.fog.len() != GN * GN {
            self.scene.fog = (0..GN * GN).map(|i| if g.vis[i] > 0 { 0.0 } else if g.explored[i] > 0 { 0.46 } else { 1.0 }).collect();
        }
        let ease = 1.0 - (-6.0 * dt).exp();
        // (everything is in sight, so on Low this is only looked at now and then)
        self.scene.count = self.scene.count.wrapping_add(1);
        let fog_due = !low || self.scene.count % 30 == 1;
        for i in 0..if fog_due { GN * GN } else { 0 } {
            let (a, w) = if g.vis[i] > 0 { (0.0, 0.0) } else if g.explored[i] > 0 { (0.55, 0.46) } else { (0.62, 1.0) };
            // the lay of the land always shows; whose it is stays secret until you have been there
            let k = Color::new(0.02, 0.03, 0.04, if g.explored[i] > 0 { a * 0.6 } else { a });
            self.fog_img.set_pixel((i % GN) as u32, (i / GN) as u32, k);
            let f = &mut self.scene.fog[i];
            *f += (w - *f) * ease;
        }
        if fog_due {
            self.fog_tex.update(&self.fog_img);
        }

        g.wx.clock = ((g.t + 40.0) / 360.0).rem_euclid(1.0);
        // heavy cloud makes it dusky enough for the street lamps
        let dark = darkness(g.t + 40.0).max(g.wx.gloom());
        let eye = v.eye();
        let mut m = if low {
            let (v, a) = std::mem::take(&mut self.scene.lists);
            M::live(eye, dark, v, a)
        } else {
            M::world(eye, dark, self.scene.fog.clone())
        };
        if ultra {
            m.rough = 2.6;
        }
        let inside = |x: f32, y: f32, r: f32| x > wr.x - r && x < wr.x + wr.w + r && y > wr.y - r && y < wr.y + wr.h + r * 2.0;

        // who and what is in view
        // scorch marks and rubble where buildings fell; they fade over four minutes
        if let Ok(sc) = SCARS.lock() {
            for &(x, y, sz, t0) in sc.iter() {
                let age = g.t - t0;
                if age < 0.0 || age > 240.0 || !inside(x, y, sz) || !g.is_exp(x, y) {
                    continue;
                }
                let a = (1.0 - age / 240.0).min(1.0);
                let r = sz * 0.62;
                let seed = (x * 0.37 + y * 0.11).sin() * 43758.5;
                let rnd = |k: f32| ((seed + k * 12.9898).sin() * 43758.5453).fract().abs();
                m.disc(x, y, r * 1.3, 2.4, Color::new(0.04, 0.035, 0.03, 0.95 * a), true);
                m.disc(x, y, r * 0.75, 2.45, Color::new(0.03, 0.025, 0.02, 0.85 * a), false);
                if age < 25.0 {
                    // embers still glowing for a little while
                    let ea = (1.0 - age / 25.0) * (0.6 + 0.4 * (t * 5.0 + seed).sin());
                    for i in 0..6 {
                        let k = i as f32 + 3.3;
                        let ang = rnd(k) * 6.283;
                        let d = r * 0.5 * rnd(k + 0.4);
                        let es = 4.0 + 5.0 * rnd(k + 0.2);
                        let hot = Color::new(1.0, 0.35 + 0.3 * ea, 0.08, 1.0);
                        m.part(&at(x + ang.cos() * d, y + ang.sin() * d, G), 0.0, 0.0, 0.0, es, es, 2.0 + 2.0 * ea, hot, Mat::Glow);
                    }
                    m.light(x, y, r * 1.6, Color::new(1.0, 0.45, 0.15, 1.0), 0.5 * ea);
                }
                if a > 0.15 {
                    let n = (6.0 + sz / 12.0).min(16.0) as i32;
                    for i in 0..n {
                        let k = i as f32;
                        let ang = rnd(k) * 6.283;
                        let d = r * (0.15 + 0.8 * rnd(k + 0.5));
                        let (bx, by) = (x + ang.cos() * d, y + ang.sin() * d);
                        let bs = 6.0 + 9.0 * rnd(k + 0.25);
                        let shade = 0.22 + 0.25 * rnd(k + 0.75);
                        let col = if i % 4 == 0 { Color::new(0.45, 0.2, 0.15, 1.0) } else { Color::new(shade, shade, shade * 0.95, 1.0) };
                        m.b(&yaw(&at(bx, by, G), ang), 0.0, 0.0, 0.0, bs, bs * 0.7, bs * (0.3 + 0.5 * rnd(k + 0.1)), col);
                    }
                }
            }
        }
        let list: Vec<usize> = (0..g.ents.len()).filter(|&i| { let e = &g.ents[i]; inside(e.x, e.y, e.rad() + 60.0) && g.can_see(e) }).collect();
        let lots: Vec<usize> = (0..g.lots.len()).filter(|&i| inside(g.lots[i].1, g.lots[i].2, 120.0) && g.is_exp(g.lots[i].1, g.lots[i].2)).collect();

        // ---------- lights ----------
        let n = (WW / ROAD) as i32;
        let (bx0, by0) = (((wr.x - 60.0) / ROAD).floor().max(0.0) as i32, ((wr.y - 60.0) / ROAD).floor().max(0.0) as i32);
        let (bx1, by1) = ((((wr.x + wr.w + 60.0) / ROAD).ceil() as i32).min(n), (((wr.y + wr.h + 200.0) / ROAD).ceil() as i32).min(n));
        // only blocks the screen's trapezoid really touches
        let mut blocks = vec![];
        for by in by0..by1 {
            for bx in bx0..bx1 {
                let (x, y) = (bx as f32 * ROAD, by as f32 * ROAD);
                let yy = (y + ROAD).min(wr.y + wr.h).max(wr.y);
                let half = v.half_width(y.min(yy)).max(v.half_width(yy)) + 130.0;
                if x + ROAD > v.cx - half && x - 30.0 < v.cx + half {
                    blocks.push((bx, by));
                }
            }
        }
        if !low || lod > 0 {
            for &(bx, by) in &blocks {
                block_lamps(&mut m, bx, by, lod, t);
            }
        }
        for &i in &list {
            let e = &g.ents[i];
            let Kind::B(bt) = e.kind else { continue };
            if !e.done || ultra {
                continue;
            }
            if let Some((x, y, r, col, k)) = glow_of(e, bt) {
                m.light(x, y, r, col, k);
            }
            if e.is(BT::Tower) {
                m.light(e.x + e.ang.cos() * 150.0, e.y + e.ang.sin() * 150.0, 90.0, c(0xfffac8), 0.7);
            }
            if e.shut > 0.0 {
                let on = (t * 6.0) as i32 % 2 == 0;
                m.light(e.x - 30.0, e.y + 60.0, 90.0, if on { c(0xff2a2a) } else { c(0x2a6aff) }, 1.4);
                m.light(e.x + 30.0, e.y + 60.0, 90.0, if on { c(0x2a6aff) } else { c(0xff2a2a) }, 1.4);
            }
        }
        for &i in lots.iter().filter(|_| !ultra) {
            m.light(g.lots[i].1, g.lots[i].2 + 50.0, 100.0, c(0xffd890), 0.8);
        }
        for tf in &g.turf {
            if !ultra && inside(tf.x, tf.y, 140.0) {
                m.light(tf.x, tf.y, 130.0, if tf.o >= 0 { lighten(FAC[tf.o as usize].c, 0.2) } else { c(0xcfd6c8) }, 0.7);
            }
        }
        for x in &g.fx {
            match x.k {
                FxK::Fire => m.light(x.x, x.y, x.r * 2.4, c(0xff8020), 1.1 + 0.2 * (t * 17.0 + x.x).sin()),
                FxK::Pool => m.light(x.x, x.y, x.r * 1.8, x.c, 0.9),
                FxK::Boom => m.light(x.x, x.y, x.r * 3.4, c(0xffb040), 2.2 * (1.0 - x.t / x.m)),
                _ => {}
            }
        }
        if let Some(h) = g.hero() {
            m.light(h.x, h.y, 130.0, HERO_ORANGE, 0.7);
        }
        // headlights on moving traffic
        let train = (t * 160.0) % (WW + 1600.0) - 800.0;
        if !ultra {
            let mut feet: Vec<(f32, f32)> = g.ents.iter().filter(|e| !e.is_b()).map(|e| (e.x, e.y)).collect();
            let mut walls: Vec<Rect> = g.ents.iter().filter(|e| e.is_b() && !e.is(BT::Spikes)).map(|e| Rect::new(e.x - e.rad(), e.y - e.rad(), e.rad() * 2.0, e.rad() * 2.0)).collect();
            walls.extend(g.lots.iter().map(|l| Rect::new(l.1 - 50.0, l.2 - 50.0, 100.0, 108.0)));
            walls.extend(g.turf.iter().map(|t| Rect::new(t.x - 34.0, t.y - 34.0, 68.0, 68.0)));
            feet.extend(g.folk.people.iter().map(|p| (p.x, p.y)));
            if let Some(cv) = &g.convoy {
                // everyone else makes way for the police
                feet.extend(cv.crew.iter().filter(|_| cv.out > 0.3).map(|o| o.to));
                walls.extend((0..cv.cars).filter(|&i| cv.car(i).2 > 0.0).map(|i| cv.rect(i, 4.0)));
            }
            self.scene.horn = crate::life::drive(&mut self.scene.cars, dt, t, &feet, &walls, (train - 530.0, train + 40.0));
        } else {
            self.scene.horn = None;
        }
        self.scene.poses.tidy(t);
        if lod > 0 && m.night > 0.2 {
            for a in self.scene.cars.iter().filter(|a| a.show > 0.5 && inside(a.x, a.y, 90.0)) {
                let (x, y, a) = (a.x, a.y, a.ang());
                m.light(x + a.cos() * 48.0, y + a.sin() * 48.0, 62.0, c(0xfff0cc), 0.9);
            }
        }
        if lod > 0 && m.night > 0.2 {
            for &i in &list {
                let e = &g.ents[i];
                if e.ut() == Some(UT::Biker) {
                    m.light(e.x + e.ang.cos() * 44.0, e.y + e.ang.sin() * 44.0, 52.0, c(0xfff0cc), 0.8);
                }
            }
        }
        if let Some(cv) = &g.convoy {
            for i in 0..cv.cars {
                let (x, y, show, _) = cv.car(i);
                if show > 0.3 && inside(x, y, 120.0) {
                    let on = ((t * 6.0) as usize + i) % 2 == 0;
                    m.light(x, y, 80.0, if on { c(0xff2a2a) } else { c(0x2a6aff) }, 0.55 * show);
                    m.light(x + cv.car_ang(i).cos() * 52.0, y + cv.car_ang(i).sin() * 52.0, 55.0, c(0xfff0cc), if i == 0 { 0.7 } else { 0.0 } * show);
                }
            }
        }
        // the police helicopter comes out when your heat is high
        let chop = if g.heat > 60.0 { g.ents.iter().find(|e| e.f == 0 && e.is(BT::Hq)).map(|e| (e.x, e.y)) } else { None };
        if let Some((hx, hy)) = chop {
            let (sx, sy) = crate::more::search_spot(hx, hy, t);
            m.light(sx, sy, 80.0, c(0xfffae0), 1.5);
        }

        // ---------- the city ----------
        let mut solid: Vec<Rect> = vec![];
        for &i in &list {
            if let Some(bt) = g.ents[i].bt() {
                let (e, s) = (&g.ents[i], bt.d().s + if bt == BT::Hq { 24.0 } else { 8.0 });
                solid.push(Rect::new(e.x - s / 2.0, e.y - s / 2.0, s, s + 6.0));
                if e.shut > 0.0 {
                    solid.push(Rect::new(e.x - 60.0, e.y + 30.0, 120.0, 50.0));
                }
            }
        }
        for &i in &lots {
            solid.push(Rect::new(g.lots[i].1 - 54.0, g.lots[i].2 - 54.0, 108.0, 116.0));
        }
        let mut hot: Vec<(f32, f32)> = list.iter().filter(|&&i| !g.ents[i].is_b()).map(|&i| (g.ents[i].x, g.ents[i].y)).collect();
        for tf in &g.turf {
            solid.push(Rect::new(tf.x - 46.0, tf.y - 46.0, 92.0, 92.0));
            hot.push((tf.x, tf.y));
        }
        let ghost = if let Mode::Place(k) = self.mode { Some((k, g.snap_place(k, mwx, mwy, self.build_lock))) } else { None };
        if let Some((k, (gx, gy))) = ghost {
            let s = k.d().s + 6.0;
            solid.push(Rect::new(gx - s / 2.0, gy - s / 2.0, s, s));
            hot.push((gx, gy));
        }
        if matches!(self.mode, Mode::Flask | Mode::Bomb) {
            hot.push((mwx, mwy));
        }
        let rain = g.wx.rain;
        let flash = crate::more::lightning(t, g.wx.storm);
        m.flash(flash);
        m.scenery = true;
        let mut tiles = vec![];
        let mut gaps = vec![];
        if low {
            // a building being placed clears its spot once the mouse rests
            if self.scene.rest.0 != ghost {
                self.scene.rest = (ghost, now);
            }
            let still = ghost.filter(|_| now - self.scene.rest.1 > 0.18);
            let l = self.scene.low.get_or_insert_with(crate::low::Low::new);
            if now - l.plan_t > if ultra { 0.5 } else { 0.2 } || l.plan_t < 0.0 {
                l.plan_t = now;
                l.set_plan(low_plan(g, still), &g.folk.taken);
            }
            if std::env::var("LL_TILES").is_ok() && self.scene.count % 40 == 3 {
                l.measure(&v, &crate::low::Now { taken: &g.folk.taken, decor: &self.decor, night: m.night, snow: g.wx.snow });
            }
            tiles = l.update(&v, &crate::low::Now { taken: &g.folk.taken, decor: &self.decor, night: m.night, snow: g.wx.snow });
            gaps = l.gaps.clone();
            for &(i, j) in &gaps {
                let n = crate::low::TILE;
                crate::land::stand_in(&mut m, Rect::new(i as f32 * n, j as f32 * n, n, n), t);
            }
        } else {
            // give the tiles' memory back
            self.scene.low = None;
            crate::land::terrain(&mut m, wr, t, lod);
        }
        let foes = (1..NG).filter(|&f| f != POL && g.alive[f]).count();
        if foes < self.scene.foes && g.alive[0] {
            self.scene.cheer = self.t;
            self.scene.show = (self.cx, self.cy);
        }
        self.scene.foes = foes;
        // where shots were fired just now
        let scare: Vec<(f32, f32)> = g.ents.iter().filter(|e| e.flash > 0.0 || e.swing > 0.0).map(|e| (e.x, e.y)).collect();
        let now = self.t;
        self.scene.scare.retain(|s| (0.0..5.0).contains(&(now - s.2)));
        for (x, y) in scare {
            match self.scene.scare.iter_mut().find(|s| (s.0 - x).hypot(s.1 - y) < 60.0) {
                Some(s) => s.2 = now,
                None => self.scene.scare.push((x, y, now)),
            }
        }
        let scare = self.scene.scare.iter().map(|s| (s.0, s.1)).collect();
        let mut city = City { scare, solid: vec![], hot: vec![], eye, sink: &mut self.scene.sink, dt, t, lod, taken: &g.folk.taken, wet: g.wx.wet, snow: g.wx.snow, rec: None };
        for &(bx, by) in blocks.iter().filter(|b| !ultra || gaps.contains(&(b.0.div_euclid(2), b.1.div_euclid(2)))) {
            let area = Rect::new(bx as f32 * ROAD - 40.0, by as f32 * ROAD - 340.0, ROAD + 80.0, ROAD + 380.0);
            let wide = Rect::new(area.x - 170.0, area.y, area.w + 340.0, area.h);
            city.solid = solid.iter().copied().filter(|r| r.overlaps(&wide)).collect();
            city.hot = hot.iter().copied().filter(|p| wide.contains(vec2(p.0, p.1))).collect();
            if low {
                if gaps.contains(&(bx.div_euclid(2), by.div_euclid(2))) {
                    city.streets(&mut m, bx, by);
                    crate::land::roads(&mut m, bx, by, 0);
                    if crate::areas::is_city(bx, by) && !crate::areas::river_block(bx, by) {
                        let lot = crate::kit::mix(c(0x8a8f94), c(crate::hud::DISTRICT[crate::areas::area_of(bx, by)]), 0.2);
                        // under it all, for the streets that a big block closes
                        m.ground(bx as f32 * ROAD, by as f32 * ROAD, ROAD, ROAD, -1.5, lot, false, 200.0);
                        m.ground(bx as f32 * ROAD + 22.0, by as f32 * ROAD + 22.0, 356.0, 356.0, 2.0, lot, false, 178.0);
                    }
                }
                if lod > 0 && crate::areas::is_city(bx, by) {
                    city.peds(&mut m, bx, by);
                }
                if !crate::low::low() && crate::areas::is_city(bx, by) {
                    city.wet(&mut m, bx, by, rain);
                }
                continue;
            }
            city.streets(&mut m, bx, by);
            crate::land::roads(&mut m, bx, by, lod);
            if !crate::areas::is_city(bx, by) {
                crate::land::wild(&mut city, &mut m, bx, by);
                continue;
            }
            city.block(&mut m, bx, by);
            if lod > 0 {
                city.peds(&mut m, bx, by);
            }
            city.wet(&mut m, bx, by, rain);
        }
        for d in &self.decor {
            if !low && inside(d.x, d.y, 30.0) && lod > 0 && !solid.iter().any(|s| d.x + 14.0 > s.x && d.x - 14.0 < s.x + s.w && d.y + 14.0 > s.y && d.y - 14.0 < s.y + s.h) {
                crate::life::draw_decor(&mut m, d, lod);
            }
        }
        m.scenery = false;
        if !ultra {
            crate::land::animals(&mut m, wr, t, lod);
        }
        crate::folk::draw(&mut m, g, wr, t, lod);
        for a in self.scene.cars.iter().filter(|_| !ultra) {
            if inside(a.x, a.y, 40.0) && m.fog_at(a.x, a.y) < 0.4 && a.show > 0.02 {
                m.alpha = a.show;
                crate::life::draw_auto(&mut m, a, t, lod);
                m.alpha = 1.0;
            }
        }
        if let Some(cv) = &g.convoy {
            for i in 0..cv.cars {
                let (x, y, show, van) = cv.car(i);
                if show > 0.02 && inside(x, y, 50.0) && m.fog_at(x, y) < 0.4 {
                    m.alpha = show;
                    m.disc(x, y, 21.0, crate::life::ride(x, y) + 0.7, Color::new(0.0, 0.0, 0.0, 0.45), true);
                    let on = ((t * 6.0) as usize + i) % 2 == 0;
                    let q = scl(&yaw(&at(x, y, crate::life::ride(x, y)), cv.car_ang(i)), 0.9);
                    if van { swat_van(&mut m, &q, on) } else { cruiser(&mut m, &q, on) }
                    m.alpha = 1.0;
                }
            }
        }
        for k in 0..if ultra { 0 } else { 8 } {
            let x = train - k as f32 * 70.0;
            if inside(x, RAIL_Y, 60.0) && m.fog_at(x, RAIL_Y) < 0.4 {
                train_car(&mut m, x, RAIL_Y, if k == 0 { c(0xe0a020) } else { c(0x6a6f76) }, k == 0);
            }
        }
        // where everyone on foot is shown this frame
        let mut boxes: Vec<Rect> = self.scene.cars.iter().filter(|a| !ultra && a.show > 0.5 && inside(a.x, a.y, 60.0)).map(|a| a.rect(7.0)).collect();
        boxes.extend(self.decor.iter().filter(|d| d.k < 2 && inside(d.x, d.y, 60.0)).map(|d| {
            let (w, h) = if d.a.cos().abs() > 0.5 { (22.0, 14.0) } else { (14.0, 22.0) };
            Rect::new(d.x - w, d.y - h, w * 2.0, h * 2.0)
        }));
        if let Some(cv) = &g.convoy {
            boxes.extend((0..cv.cars).filter(|&i| cv.car(i).2 > 0.5).map(|i| cv.rect(i, 5.0)));
        }
        for &i in list.iter().filter(|&&i| !g.ents[i].is_b()) {
            let e = &g.ents[i];
            self.scene.poses.follow(e.id, e.x, e.y, e.ang, e.walk, e.tg != 0 || e.flash > 0.0 || e.swing > 0.0, dt, t, &boxes);
        }
        let pos = |e: &Ent| self.scene.poses.get(e.id).map(|p| (p.x, p.y)).unwrap_or((e.x, e.y));

        // ---------- weather on the ground ----------
        if ultra {
        } else if calm {
            crate::more::bolts(&mut m, wr, t, g.wx.storm);
        } else {
            crate::weather::sky_marks(&mut m, &g.wx, wr, t);
        }

        // ---------- ground markings ----------
        m.drape = true;
        for f in 0..NG {
            if !g.alive[f] {
                continue;
            }
            let a = if f == 0 { if ghost.is_some() { 0.13 } else { 0.05 } } else { 0.045 };
            for (cx, cy, r) in g.terr(f) {
                if inside(cx, cy, r) && (f == 0 || g.is_exp(cx, cy)) {
                    m.disc(cx, cy, r, 2.5, rgba(FAC[f].c, a), false);
                }
            }
        }
        for tf in &g.turf {
            if !inside(tf.x, tf.y, 130.0) || !g.is_exp(tf.x, tf.y) {
                continue;
            }
            let col = if tf.o >= 0 { FAC[tf.o as usize].c } else { c(0xcfd6c8) };
            m.arc(tf.x, tf.y, 110.0, 4.0, 2.8, rgba(col, 0.85), ts * 0.1, 1.0, true);
            let q = at(tf.x, tf.y, G);
            m.cyl(&q, 0.0, 0.0, 0.0, 34.0, 3.0, c(0x2a2f35));
            m.cyl(&q, 0.0, 0.0, 3.0, 30.0, 2.0, col);
            m.cyl(&q, 0.0, 0.0, 5.0, 26.0, 1.4, c(0x1a1e22));
            // a slowly turning coin, and the owner's flag
            let k = yaw(&mv(&q, 0.0, 0.0, 22.0 + (ts * 2.0).sin() * 2.0), ts * 1.2);
            let coin = roll(&k, std::f32::consts::FRAC_PI_2);
            m.cyl(&coin, 0.0, 0.0, -2.0, 11.0, 4.0, c(0xf0b828));
            m.cyl(&coin, 0.0, 0.0, -2.4, 8.4, 4.8, c(0xffd75a));
            for s in [-2.9, 2.9] {
                m.b(&k, 0.0, s, -6.0, 2.2, 0.8, 12.0, c(0x8a5a10));
                for (h, w) in [(-4.5, 7.0), (-0.9, 7.0), (2.7, 7.0)] {
                    m.b(&k, 0.0, s, h, w, 0.7, 1.8, c(0x8a5a10));
                }
            }
            if tf.o >= 0 {
                flag(&mut m, &q, -22.0, -14.0, 4.0, 46.0, col, ts);
            }
            if tf.p > 0.0 && tf.p < 100.0 {
                let pc = if tf.o >= 0 { col } else if tf.c >= 0 { FAC[tf.c as usize].c } else { WHITE };
                m.arc(tf.x, tf.y, 42.0, 8.0, 2.9, rgba(pc, 0.95), -std::f32::consts::FRAC_PI_2, tf.p / 100.0, false);
            }
        }
        if self.mode == Mode::Delete {
            for e in g.ents.iter().filter(|e| self.marks.contains(&e.id)) {
                let s = e.rad() + 7.0;
                m.frame(e.x - s, e.y - s, s * 2.0, s * 2.0, 4.0, 2.9, BAD);
            }
        }
        for id in &self.sel {
            let Some(e) = g.get(*id) else { continue };
            if e.is_b() {
                let s = e.rad() + 7.0;
                m.frame(e.x - s, e.y - s, s * 2.0, s * 2.0, 2.6, 2.9, WHITE);
                if let Some(r) = e.rally {
                    m.line((e.x, e.y), (r.x, r.y), 2.4, 2.8, rgba(ACID, 0.6));
                    flag(&mut m, &at(r.x, r.y, G), 0.0, 0.0, 0.0, 30.0, ACID, ts);
                }
            } else {
                let (px, py) = pos(e);
                m.ring(px, py, e.rad() + 6.0, 2.4, 2.9, if e.hold { c(0x7fd8ff) } else { WHITE });
                let dest = match e.order { Order::Move(x, y) => Some((x, y, c(0x7fd8ff))), Order::AMove(x, y) => Some((x, y, ACID)), Order::Atk(t) => g.get(t).map(|t| (t.x, t.y, BAD)), _ => None };
                if let Some((x, y, col)) = dest {
                    m.line((px, py), (x, y), 1.4, 2.8, rgba(col, 0.35));
                    m.disc(x, y, 4.0, 2.9, rgba(col, 0.6), false);
                }
            }
        }
        for x in &g.fx {
            if matches!(x.k, FxK::Pool | FxK::Fire) && inside(x.x, x.y, x.r) {
                let a = (x.m - x.t).min(1.0);
                let fire = x.k == FxK::Fire;
                for i in 0..4 {
                    let rr = x.r * (1.0 - i as f32 * 0.2) * (1.0 + 0.04 * (t * 5.0 + i as f32).sin());
                    let col = if fire { Color::new(1.0, 0.45 + i as f32 * 0.1, 0.1, 0.16 * a) } else { rgba(lighten(x.c, i as f32 * 0.1), 0.2 * a) };
                    m.disc(x.x, x.y, rr, 2.7 + i as f32 * 0.05, col, false);
                }
                for i in 0..14u32 {
                    let (r, w) = (hsh(i as i32, 3, 1).sqrt() * x.r * 0.85, hsh(i as i32, 3, 2) * 6.28);
                    let (px, py) = (x.x + w.cos() * r, x.y + w.sin() * r);
                    let k = (t * if fire { 1.6 } else { 0.7 } + hsh(i as i32, 3, 3)).fract();
                    if fire {
                        let s = (9.0 * (1.0 - k) + 1.5) * a;
                        puff(&mut m, px, py, 4.0 + k * 22.0, s, k * 3.0 + i as f32, [c(0xff6a20), c(0xff9a30), c(0xffe070)][i as usize % 3], Mat::Glow);
                    } else {
                        let s = (2.0 + 4.0 * k) * a;
                        m.ball(&at(px, py, G), 0.0, 0.0, s * 0.4 + k * 5.0, s, rgba(lighten(x.c, 0.2), 0.75 * (1.0 - k)), Mat::Glow);
                    }
                }
            }
        }
        if let Some(h) = g.hero() {
            m.arc(h.x, h.y, AURA, 2.4, 2.8, rgba(HERO_ORANGE, 0.4), ts * 0.1, 1.0, true);
        }

        // ---------- storefront lots, buildings, crew ----------
        // (what is part of a tile already is not drawn twice)
        let there = self.scene.low.as_ref().filter(|_| calm).map(|l| l.holds(&tiles)).unwrap_or_default();
        for &i in &lots {
            let (k, lx, ly) = g.lots[i];
            if g.lot_owner(i).is_none() {
                if !there.contains(&(LOT + i as u32)) {
                    lot(&mut m, lx, ly, k, ts);
                }
                if self.lot_sel == Some(i) {
                    m.frame(lx - 54.0, ly - 54.0, 108.0, 108.0, 2.6, 2.9, WHITE);
                }
            }
        }
        for &i in &list {
            let e = &g.ents[i];
            let Kind::B(bt) = e.kind else { continue };
            let s = bt.d().s;
            let q = at(e.x, e.y, G + lift(e.x, e.y));
            if !there.contains(&e.id) {
                house(&mut m, e.x, e.y, &Look { bt, f: e.f, lvl: e.lvl, done: e.done, prog: e.prog, ang: e.ang, flash: e.flash, boosts: e.boosts, time: if e.flash > 0.0 { t } else { ts } });
            }
            if e.done {
                let p = e.hp / e.mhp;
                if p < 0.5 {
                    // badly hurt buildings burn
                    for j in 0..3 {
                        let k = (t * 0.6 + j as f32 * 0.33 + e.id as f32 * 0.1).fract();
                        let (ox, oy) = ((hsh(e.id as i32, j, 1) - 0.5) * s * 0.6, (hsh(e.id as i32, j, 2) - 0.2) * s * 0.5);
                        puff(&mut m, e.x + ox, e.y + oy, height(bt) * 0.7 + k * 26.0, 4.0 + k * 9.0, k * 2.0, Color::new(0.12, 0.12, 0.14, 0.55 * (1.0 - k)), Mat::Plain);
                        puff(&mut m, e.x + ox, e.y + oy, height(bt) * 0.7 + k * 9.0, 6.0 * (1.0 - k), k * 4.0, c(0xff8a28), Mat::Glow);
                    }
                }
            }
            if e.is(BT::Tower) && e.done {
                let r = BT::Tower.d().atk.unwrap().1 * lv(e.lvl.min(8), 0.15);
                let (ca, sa) = (e.ang.cos(), e.ang.sin());
                let p = |f: f32, w: f32| (e.x + ca * f - sa * w, e.y + sa * f + ca * w);
                let col = Color::new(1.0, 0.98, 0.78, 0.07);
                m.decal([p(0.0, 0.0), p(r * 0.97, -r * 0.24), p(r * 0.97, r * 0.24), p(0.0, 0.0)], 3.0, col);
                m.decal([p(0.0, 0.0), p(r * 0.6, -r * 0.1), p(r * 0.6, r * 0.1), p(0.0, 0.0)], 3.0, col);
            }
            if e.shut > 0.0 {
                // police raid: two cruisers and tape
                let on = (t * 6.0) as i32 % 2 == 0;
                for k in 0..2 {
                    let a = if k == 0 { 0.25 } else { 2.9 };
                    cruiser(&mut m, &yaw(&at(e.x - 30.0 + k as f32 * 60.0, e.y + 62.0, G), a), on ^ (k == 1));
                }
                for k in 0..10 {
                    let x = -46.0 + k as f32 * 9.2 + 4.6;
                    m.b(&q, x, 47.0, 9.0, 9.2, 0.8, 2.6, if k % 2 == 0 { c(0xffd400) } else { c(0x111111) });
                }
                for x in [-46.0, 0.0, 46.0] {
                    m.cone(&q, x, 47.0, 0.0, 3.4, 0.8, 11.0, c(0xff7a28), Mat::Plain);
                }
            }
        }
        let crew = (m.v.len(), m.a.len());
        let dancing = (0.0..PARTY).contains(&(self.t - self.scene.party.1));
        for &i in &list {
            let e = &g.ents[i];
            let Kind::U(ut) = e.kind else { continue };
            let p = self.scene.poses.get(e.id).copied().unwrap_or(crate::life::Pose::still(e.x, e.y, e.ang));
            m.disc(p.x, p.y, e.rad() + 3.0, 2.65, Color::new(0.0, 0.0, 0.0, 0.45), true);
            m.alpha = if e.op { 0.55 } else { 1.0 };
            let hurt = 0.12 - (g.t - e.hit_t).min(0.12);
            m.tint = (hurt / 0.12 * 0.75, WHITE);
            let bike = ut == UT::Biker;
            // (people rise and sink by themselves, see blocky::figure)
            let bob = if bike { (e.walk * 0.5).sin().abs() * 0.7 * p.run } else { 0.0 };
            // standing around: breathe, shift about and look over a shoulder now and then
            let idle = (1.0 - p.run) * if e.tg == 0 && e.flash <= 0.0 && e.swing <= 0.0 { 1.0 } else { 0.0 };
            let s = e.id as f32 * 1.7;
            let look = idle * 0.3 * (t * 0.5 + s).sin() * (t * 0.23 + s).cos();
            let rise = 1.0 + idle * 0.014 * (t * 2.2 + s).sin();
            if ut == UT::Biker && p.run > 0.4 && lod > 0 {
                for j in 0..3 {
                    let k = (t * 2.4 + j as f32 / 3.0 + s).fract();
                    let d = 17.0 + k * 20.0;
                    puff(&mut m, p.x - p.ang.cos() * d, p.y - p.ang.sin() * d, G + lift(p.x, p.y) + 2.0 + k * 6.0, 2.0 + k * 5.0, k * 3.0, Color::new(0.62, 0.6, 0.58, 0.32 * (1.0 - k) * p.run), Mat::Plain);
                }
            }
            // your crew cheers when a rival goes down; with nothing to do, people find something now and then
            let cheer = self.t - self.scene.cheer;
            let act = if e.f == 0 && (0.0..3.4).contains(&cheer) && p.alert < 0.3 && !bike {
                (CHEER, cheer / 3.4)
            } else if dancing && p.calm > 0.3 && !bike && self.scene.party.0.contains(&e.id) {
                (DANCE, (self.t - self.scene.party.1) / PARTY)
            } else if p.calm > 4.0 && !bike && !e.op {
                pastime(e.id, t)
            } else {
                (0, 0.0)
            };
            let stand = yaw(&at(p.x, p.y, G + bob + lift(p.x, p.y)), p.ang + if bike { look } else { 0.0 });
            // into the bend, bikes above all
            let stand = roll(&stand, (p.turn * p.run * if bike { 0.13 } else { 0.04 }).clamp(-0.45, 0.45));
            unit(&mut m, &scl_h(&stand, rise), ut, e.f, &UnitLook { ang: p.ang, walk: if ultra { p.legs } else { e.walk }, run: p.run, flash: e.flash, swing: e.swing, rank: e.rank(), hurt, look: look * 1.6, alert: p.alert, act }, t, e.id);
            m.alpha = 1.0;
            m.tint = (0.0, WHITE);
        }

        // the cat, if your leader is about
        let boss = g.hero().map(|h| (h.x, h.y, h.ang));
        self.scene.cat.tick(boss, dt);
        self.scene.cat.draw(&mut m, t, dancing);
        let age = self.t - self.scene.cheer;
        if (0.0..crate::quirks::SHOW).contains(&age) {
            crate::quirks::fireworks(&mut m, self.scene.show.0, self.scene.show.1, age);
        }

        // whoever just went down: over they go, a moment on the ground, then gone
        for d in FALLEN.lock().unwrap().iter() {
            let age = g.t - d.t;
            if !(0.0..DOWN).contains(&age) || !inside(d.x, d.y, 30.0) || !g.is_exp(d.x, d.y) {
                continue;
            }
            let bike = d.ut == UT::Biker;
            let k = (age / 0.42).min(1.0);
            // faster and faster, with one small bounce
            let over = k * k * 1.5 - if (0.42..0.62).contains(&age) { ((age - 0.42) / 0.2 * 3.14).sin() * 0.12 } else { 0.0 };
            let q = at(d.x, d.y, G + lift(d.x, d.y) + 3.0 * k);
            let q = yaw(&q, d.ang + (hsh(d.id as i32, 1, 9) - 0.5) * k);
            let q = if bike { roll(&q, over) } else { pitch(&q, over) };
            let a = ((DOWN - age) / 0.8).clamp(0.0, 1.0);
            m.disc(d.x, d.y, 14.0, 2.65, Color::new(0.0, 0.0, 0.0, 0.4 * a), true);
            m.alpha = a;
            unit(&mut m, &q, d.ut, d.f, &UnitLook { ang: d.ang, walk: 3.0, run: 0.35 * (1.0 - k), flash: 0.0, swing: 0.0, rank: 0, hurt: 0.0, look: 0.0, alert: 0.0, act: (LIMP, 0.5) }, t, d.id);
            m.alpha = 1.0;
        }

        // the captain and his officers beside their cars
        if let Some(cv) = g.convoy.as_ref().filter(|cv| cv.out > 0.0) {
            for (i, o) in cv.crew.iter().enumerate() {
                let k = cv.out * cv.out * (3.0 - 2.0 * cv.out);
                let (x, y) = (o.from.0 + (o.to.0 - o.from.0) * k, o.from.1 + (o.to.1 - o.from.1) * k);
                if !inside(x, y, 30.0) || m.fog_at(x, y) > 0.4 {
                    continue;
                }
                let run = if cv.out < 1.0 { 1.0 } else { 0.0 };
                let s = i as f32 * 1.7;
                // out of the car, then eyes on your Compound
                let walk = (o.to.1 - o.from.1).atan2(o.to.0 - o.from.0) + if cv.phase == 3 { std::f32::consts::PI } else { 0.0 };
                let a = if run > 0.0 { walk } else { (cv.hq.1 - y).atan2(cv.hq.0 - x) + 0.25 * (t * 0.5 + s).sin() };
                m.disc(x, y, 13.0, 2.65, Color::new(0.0, 0.0, 0.0, 0.45), true);
                unit(&mut m, &yaw(&at(x, y, G), a), o.ut, POL, &UnitLook { ang: a, walk: t * 60.0 + s, run, flash: 0.0, swing: 0.0, rank: 0, hurt: 0.0, look: 0.0, alert: 1.0, act: (0, 0.0) }, t, 9000 + i as u32);
            }
        }

        let crew = [crew.0..m.v.len(), crew.1..m.a.len()];

        // ---------- shipments ----------
        for d in g.active.iter().filter(|d| d.route > 0) {
            let k = (d.t / d.dur).clamp(0.0, 1.0);
            let hub = if d.route == 1 { BT::Airstrip } else { BT::Port };
            if let Some(h) = g.ents.iter().find(|e| e.f == 0 && e.is(hub)) {
                let out = if k < 0.5 { k * 2.0 } else { (1.0 - k) * 2.0 };
                let dir = if h.x < WW / 2.0 { -1.0 } else { 1.0 };
                let away = if k < 0.5 { dir } else { -dir };
                let a = if away > 0.0 { 0.0 } else { std::f32::consts::PI };
                if d.route == 1 {
                    let dist = out * 2600.0;
                    let x = h.x + dir * dist;
                    let hh = 6.0 + (dist - 60.0).max(0.0) * 0.16;
                    m.disc(x, h.y, 34.0 + dist * 0.02, 2.7, Color::new(0.0, 0.0, 0.0, 0.4), true);
                    let climb = if k < 0.5 { 0.16 } else { -0.16 } * (dist / 80.0).min(1.0);
                    jet(&mut m, &pitch(&yaw(&at(x, h.y, G + hh), a), climb), ACID);
                } else {
                    let x = h.x + dir * out * 1800.0;
                    let y = h.y - 66.0;
                    m.disc(x - away * 50.0, y, 46.0, 2.7, Color::new(0.5, 0.8, 1.0, 0.3), true);
                    ship(&mut m, &yaw(&at(x, y, G), a), 120.0);
                }
            }
        }

        // ---------- shots, sparks and blasts ----------
        for p in g.projs.iter().map(|p| p.ahead(self.owed)) {
            if (p.f != 0 && !g.is_vis(p.x, p.y)) || !inside(p.x, p.y, 60.0) {
                continue;
            }
            let (dx, dy) = (p.tx - p.x0, p.ty - p.y0);
            let len = dx.hypot(dy).max(1.0);
            let a = dy.atan2(dx);
            match p.k {
                PK::Bottle | PK::Lob => {
                    let k = 1.0 - (p.tx - p.x).hypot(p.ty - p.y) / len;
                    let h = 18.0 * (1.0 - k) + 4.0 + (k * 3.14).sin() * len * 0.3;
                    m.disc(p.x, p.y, 5.0, 2.7, Color::new(0.0, 0.0, 0.0, 0.4), true);
                    let q = pitch(&yaw(&at(p.x, p.y, h + lift(p.x, p.y)), a), t * 14.0);
                    if p.k == PK::Bottle {
                        m.cyl(&q, 0.0, 0.0, -4.0, 2.6, 6.0, c(0x2d8a3a));
                        m.cyl(&q, 0.0, 0.0, 2.0, 1.2, 3.0, c(0xd8c8a8));
                        m.ball(&q, 0.0, 0.0, 6.0, 3.0, c(0xffa030), Mat::Glow);
                    } else {
                        m.b(&q, 0.0, 0.0, -4.0, 10.0, 9.0, 8.0, c(0xd8c8a8));
                        m.e(&q, 0.0, 0.0, -4.4, 10.4, 2.4, 8.8, c(0xff5ad1));
                    }
                }
                PK::Rocket => {
                    let q = yaw(&at(p.x, p.y, 22.0 + lift(p.x, p.y)), a);
                    m.b(&q, 0.0, 0.0, -2.0, 14.0, 4.0, 4.0, c(0xe0e0e0));
                    m.b(&q, 8.0, 0.0, -1.6, 4.0, 3.2, 3.2, c(0xe03c30));
                    m.b(&q, -6.0, 0.0, -1.0, 3.0, 11.0, 1.4, c(0x5a626c));
                    m.ball(&q, -10.0, 0.0, 0.0, 3.6, c(0xffb040), Mat::Glow);
                    for k in 1..8 {
                        let b = -8.0 - k as f32 * 7.0;
                        puff(&mut m, p.x + a.cos() * b, p.y + a.sin() * b, 22.0 + k as f32, 4.0 + k as f32 * 1.6, k as f32 + t, Color::new(0.8, 0.8, 0.82, 0.5 - k as f32 * 0.06), Mat::Plain);
                    }
                }
                PK::Shell => {
                    let k = 1.0 - (p.tx - p.x).hypot(p.ty - p.y) / len;
                    let h = 20.0 * (1.0 - k) + 5.0 + (k * 3.14).sin() * len * 0.06;
                    m.ball(&at(p.x, p.y, h + lift(p.x, p.y)), 0.0, 0.0, 0.0, 5.4, c(0x2a2e33), Mat::Plain);
                    puff(&mut m, p.x - a.cos() * 10.0, p.y - a.sin() * 10.0, h, 6.0, t * 9.0, rgba(c(0xffd080), 0.7), Mat::Glow);
                }
                _ => {
                    let q = yaw(&at(p.x, p.y, 20.0 + lift(p.x, p.y)), a);
                    m.e(&q, 0.0, 0.0, -1.2, 11.0, 2.4, 2.4, lighten(FAC[p.f].c, 0.4));
                }
            }
        }
        for (i, p) in g.parts.iter().enumerate() {
            if !inside(p.x, p.y, 60.0) || !g.is_exp(p.x, p.y) || m.v.len() + m.a.len() > 900_000 {
                continue;
            }
            let k = p.t / p.m;
            // what drifted up the flat map now really rises
            let up = (-p.vy).max(0.0) * p.t;
            let base = if p.r < 2.5 { 14.0 } else if p.vx.abs() < 14.0 && p.r > 4.0 { 30.0 } else { 10.0 };
            let spark = p.r < 2.5;
            let h = if spark { base + up * 0.6 - 60.0 * p.t * p.t } else { base + up * 1.1 };
            let s = (p.r * (1.0 + k) * if spark { 1.6 } else { 1.25 }).min(30.0);
            puff(&mut m, p.x, p.y + up, h.max(3.0) + lift(p.x, p.y), s, i as f32 + k * 2.0, rgba(p.c, (1.0 - k) * if spark { 0.95 } else { 0.42 }), if spark { Mat::Glow } else { Mat::Plain });
        }
        for x in &g.fx {
            if !inside(x.x, x.y, x.r.max(60.0)) {
                continue;
            }
            let k = x.t / x.m;
            let q = at(x.x, x.y, G + lift(x.x, x.y));
            match x.k {
                FxK::Boom => {
                    // the nuke has its own cloud
                    let r = x.r.min(150.0);
                    m.disc(x.x, x.y, r * (0.5 + k), 2.75, Color::new(0.05, 0.03, 0.02, 0.5 * (1.0 - k)), true);
                    m.ball(&q, 0.0, 0.0, r * 0.35 * k, r * (0.35 + k * 0.5), Color::new(1.0, 0.55, 0.12, 0.75 * (1.0 - k)), Mat::Glow);
                    m.ball(&q, 0.0, 0.0, r * 0.35 * k, r * 0.45 * (1.0 - k), Color::new(1.0, 0.95, 0.7, 1.0 - k), Mat::Glow);
                    for j in 0..14 {
                        let (w, sp) = (hsh(j, x.x as i32, 1) * 6.28, 0.5 + hsh(j, x.x as i32, 2));
                        let d = r * sp * (1.0 - (1.0 - k).powi(2)) * 1.3;
                        let h = 4.0 + r * 1.6 * sp * k * (1.1 - k).max(0.0);
                        puff(&mut m, x.x + w.cos() * d, x.y + w.sin() * d, h, (r * 0.16 * (1.2 - k)).max(1.0), k * 7.0 + j as f32, [c(0xffb040), c(0xff7a28), c(0x2a2a2e)][j as usize % 3], if j % 3 == 2 { Mat::Plain } else { Mat::Glow });
                    }
                }
                FxK::Hit => {
                    for j in 0..5 {
                        let w = j as f32 * 1.257 + x.x;
                        puff(&mut m, x.x + w.cos() * (4.0 + k * 13.0), x.y + w.sin() * (4.0 + k * 13.0), 20.0 + k * 8.0, 3.0 * (1.0 - k) + 0.4, k * 5.0 + w, c(0xfff4c0), Mat::Glow);
                    }
                }
                FxK::Die if x.m > 0.45 => {
                    // falls apart into bricks
                    for j in 0..6 {
                        let w = j as f32 * 1.047 + x.x;
                        let d = k * 24.0;
                        let h = (18.0 + (j % 3) as f32 * 8.0 + k * 46.0 - k * k * 78.0).max(3.0);
                        let q = roll(&yaw(&at(x.x + w.cos() * d, x.y + w.sin() * d, h), w + k * 5.0), k * 6.0);
                        let col = if j % 3 == 0 { c(0xe8bd94) } else if j % 3 == 1 { x.c } else { c(0x2b3550) };
                        m.b(&q, 0.0, 0.0, -3.0, 6.0, 6.0, 10.0, rgba(col, (2.0 * (1.0 - k)).min(1.0)));
                    }
                    m.ring(x.x, x.y, 8.0 + k * 18.0, 3.0, 2.9, rgba(x.c, 1.0 - k));
                }
                FxK::Die => m.ring(x.x, x.y, 8.0 + k * 18.0, 3.4, 2.9, rgba(x.c, 1.0 - k)),
                FxK::Ring => {
                    m.ring(x.x, x.y, 30.0 + k * 90.0, 5.0, 2.9, rgba(x.c, 1.0 - k));
                    for j in 0..12 {
                        let w = j as f32 * 0.5236;
                        puff(&mut m, x.x + w.cos() * (20.0 + k * 60.0), x.y + w.sin() * (20.0 + k * 60.0), 8.0 + k * 60.0, 4.0 * (1.0 - k) + 0.3, k * 6.0, lighten(x.c, 0.2), Mat::Glow);
                    }
                }
                FxK::Tracer => {
                    let col = rgba(lighten(x.c, 0.5), 0.9 * (1.0 - k));
                    m.bar(&Affine3A::IDENTITY, (x.x0, x.y0, 26.0 + lift(x.x0, x.y0)), (x.x, x.y, 18.0 + lift(x.x, x.y)), 1.8, col, Mat::Glow);
                }
                FxK::Heal => {
                    let h = 26.0 + k * 24.0;
                    m.e(&q, 0.0, 0.0, h - 6.0, 4.0, 2.4, 12.0, rgba(x.c, 1.0 - k));
                    m.e(&q, 0.0, 0.0, h - 2.0, 12.0, 2.6, 4.0, rgba(x.c, 1.0 - k));
                }
                FxK::Bomb if !x.done => {
                    let (px, py) = (x.x0 + (x.x - x.x0) * k, x.y0 + (x.y - x.y0) * k);
                    let h = 10.0 + (k * 3.14).sin() * 240.0;
                    m.disc(px, py, 14.0, 2.75, Color::new(0.0, 0.0, 0.0, 0.4), true);
                    let q = pitch(&yaw(&at(px, py, h), 0.6), t * 5.0);
                    m.b(&q, 0.0, 0.0, -10.0, 22.0, 20.0, 20.0, c(0xd8c8a8));
                    m.e(&q, 0.0, 0.0, -10.4, 22.6, 5.0, 20.8, x.c);
                    m.e(&q, 0.0, 0.0, -10.4, 5.0, 20.6, 20.8, x.c);
                    m.ring(x.x, x.y, x.r * (1.0 - k * 0.3), 3.0, 2.9, rgba(x.c, 0.7));
                }
                FxK::Flask if !x.done => {
                    let (px, py) = (x.x0 + (x.x - x.x0) * k, x.y0 + (x.y - x.y0) * k);
                    let q = pitch(&at(px, py, 20.0 * (1.0 - k) + 4.0 + (k * 3.14).sin() * 90.0), t * 12.0);
                    m.disc(px, py, 7.0, 2.75, Color::new(0.0, 0.0, 0.0, 0.4), true);
                    m.cone(&q, 0.0, 0.0, -6.0, 7.0, 2.4, 9.0, c(0xb8ff4a), Mat::Glow);
                    m.cyl(&q, 0.0, 0.0, 3.0, 2.2, 4.6, c(0xe8f8ec));
                }
                _ => {}
            }
        }
        // nuke: scorched ground, rising mushroom cloud
        if let Some((nx, ny, nt)) = g.nuke_at {
            let fade = (1.0 - nt / 30.0).clamp(0.0, 1.0);
            m.disc(nx, ny, 1500.0, 2.8, Color::new(0.08, 0.05, 0.03, 0.45 * fade), true);
            m.disc(nx, ny, 700.0, 2.85, Color::new(0.12, 0.06, 0.02, 0.6 * fade), true);
            let grow = 1.0 - (1.0 - (nt / 5.0).min(1.0)).powi(2);
            // thins out from the bottom once it has burned down
            let thin = ((30.0 - nt) / 12.0).clamp(0.0, 1.0);
            let rise = 90.0 + 480.0 * grow + nt * 4.0;
            let o = at(nx, ny, 0.0);
            let cool = (nt / 12.0).min(1.0);
            let mix = |a: u32, b: u32, k: f32| { let (a, b, k) = (c(a), c(b), k.clamp(0.0, 1.0)); Color::new(a.r + (b.r - a.r) * k, a.g + (b.g - a.g) * k, a.b + (b.b - a.b) * k, 1.0) };
            // every puff is either burning or smoke, and more of them go out as it cools
            let puffy = |m: &mut M, x: f32, y: f32, h: f32, r: f32, seed: i32, heat: f32| {
                let burn = hsh(seed, 5, 77) < heat * (1.0 - cool);
                let v = hsh(seed, 8, 31);
                let col = if burn { mix(0xffe07a, 0xff6a1e, v * 0.7 + cool * 0.6) } else { mix(0x8a6a58, 0x3c3638, v * 0.6 + cool * 0.5) };
                m.ball(&o, x, y, h, r * thin.max(0.02), col, if burn { Mat::Glow } else { Mat::Plain });
            };
            for k in 0..34i32 {
                // stem, twisting as it climbs and flaring at the foot
                let f = k as f32 / 34.0;
                let a = k as f32 * 2.4 + nt * 0.9;
                let w = 24.0 + 52.0 * (1.0 - f).powi(4) + 18.0 * f * f;
                puffy(&mut m, a.cos() * w * 0.75, a.sin() * w * 0.75, rise * f, w * (0.9 + hsh(k, 2, 5) * 0.4), k, 0.85 - f * 0.25);
            }
            // cap: a fat rolling ring, a dome on top, and the fire showing underneath
            for (row, (n, rad, up, size, heat)) in [(16i32, 165.0, 0.0, 62.0, 0.45), (14, 130.0, 52.0, 66.0, 0.25), (9, 72.0, 96.0, 66.0, 0.15), (1, 0.0, 118.0, 74.0, 0.1), (9, 78.0, -26.0, 50.0, 1.4)].into_iter().enumerate() {
                for k in 0..n {
                    let seed = 100 + row as i32 * 40 + k;
                    let a = k as f32 / n as f32 * 6.283 + nt * (0.22 - row as f32 * 0.1);
                    let r = (rad * grow + rad * 0.12) * (0.92 + hsh(seed, 1, 3) * 0.16);
                    puffy(&mut m, a.cos() * r, a.sin() * r, rise + up * grow + (a * 3.0 + nt).sin() * 8.0, (size * grow + 12.0) * (0.85 + hsh(seed, 3, 9) * 0.35), seed, heat);
                }
            }
            // a thin ring of cloud around the stem
            if nt > 1.0 && nt < 14.0 {
                let k = ((nt - 1.0) / 3.0).min(1.0);
                for i in 0..22i32 {
                    let a = i as f32 * 0.2856;
                    m.ball(&o, a.cos() * 120.0 * k, a.sin() * 120.0 * k, rise * 0.55, (15.0 + hsh(i, 4, 4) * 8.0) * k * ((14.0 - nt) / 5.0).min(1.0), c(0xb8a898), Mat::Plain);
                }
            }
            // dust wall racing outwards, tallest at the front
            let d = 90.0 + 620.0 * (1.0 - (-nt * 0.5).exp());
            if nt < 9.0 {
                let left = 1.0 - nt / 9.0;
                for k in 0..150i32 {
                    let a = k as f32 * 0.0419 * 3.0 + hsh(k, 6, 2) * 0.1;
                    let back = hsh(k, 7, 2) * 90.0;
                    let s = (36.0 + 30.0 * hsh(k, 1, 4)) * left * (1.0 - back / 160.0);
                    let col = mix(0xc8a888, 0x6a5848, back / 90.0 + cool * 0.4);
                    m.ball(&o, a.cos() * (d - back), a.sin() * (d - back), s * 0.45 + back * 0.25 * left, s, col, Mat::Plain);
                }
            }
        }

        // ---------- in the sky ----------
        if z < 1.5 && !ultra {
            crate::more::sky(&mut m, wr, t);
            crate::quirks::visitor(&mut m, wr, t, crate::hud::day_time(g.t).1);
            if let Some((hx, hy)) = chop {
                crate::more::chopper(&mut m, hx, hy, t);
            }
        }
        if lod > 0 {
            crate::more::birds(&mut m, wr, t);
        }

        // ---------- aiming aids on the ground ----------
        let mut tip: Option<(String, Color)> = None;
        let mut tally: Option<String> = None;
        if let Some((k, (gx, gy))) = ghost {
            if self.build_lock {
                // faint 20 px grid around the cursor
                let r = 200.0;
                for i in -10..=10 {
                    let (a, b) = (((mwx / 20.0).floor() + i as f32) * 20.0, ((mwy / 20.0).floor() + i as f32) * 20.0);
                    m.line((a, mwy - r), (a, mwy + r), 0.8, 2.8, rgba(ACID, 0.12));
                    m.line((mwx - r, b), (mwx + r, b), 0.8, 2.8, rgba(ACID, 0.12));
                }
            }
            let cost = g.build_cost(k, 0);
            let ok = g.can_place(k, 0, gx, gy) && g.cash[0] >= cost && g.req_ok(k, 0);
            // v9: past your edge? show what the land would cost
            let buy = if ok || !g.req_ok(k, 0) || !g.can_place_ex(k, 0, gx, gy, false) { None } else { g.land_needed(k, gx, gy).map(|(_, p)| p) };
            let col = if ok { ACID } else if buy.is_some() { c(0xffc63d) } else { c(0xff4040) };
            let s = k.d().s / 2.0;
            let plan = |m: &mut M, x: f32, y: f32, col: Color, th: f32| {
                m.alpha = 0.72;
                m.tint = (0.28, col);
                building(m, &at(x, y, G), &Look { bt: k, f: 0, lvl: 1, done: true, prog: 1.0, ang: 0.0, flash: 0.0, boosts: 0, time: t });
                m.alpha = 1.0;
                m.tint = (0.0, WHITE);
                m.decal([(x - s, y - s), (x + s, y - s), (x + s, y + s), (x - s, y + s)], 2.85, rgba(col, 0.15));
                m.frame(x - s, y - s, s * 2.0, s * 2.0, th, 2.95, col);
            };
            plan(&mut m, gx, gy, col, 3.4);
            if let Some((_, range, _)) = k.d().atk {
                m.ring(gx, gy, range, 3.0, 2.95, col);
            }
            let ring = match k { BT::Stash => STASH_R, BT::Depot => DEPOT_R, _ => 0.0 };
            if ring > 0.0 {
                m.disc(gx, gy, ring, 2.9, rgba(c(0xffc63d), 0.06), false);
                m.ring(gx, gy, ring, 3.0, 2.95, rgba(c(0xffc63d), 0.7));
            }
            // why it can't go here / what it will earn
            let why = if !g.req_ok(k, 0) {
                format!("Needs Compound level {}", k.d().req)
            } else if g.cash[0] < cost {
                format!("Need {} more", fmt_cash(cost - g.cash[0]))
            } else if let Some(p) = buy {
                if g.cash[0] >= p + cost {
                    format!("Click to buy this land ({}) and build ({})", fmt_cash(p), fmt_cash(cost))
                } else {
                    format!("Land {} + build {}: need {} more", fmt_cash(p), fmt_cash(cost), fmt_cash(p + cost - g.cash[0]))
                }
            } else if !ok {
                if g.land_ok(k, gx, gy) { "Too close to another building".to_string() } else { "Not your land (press L to see what you can buy)".to_string() }
            } else if k.d().inc > 0.0 {
                format!("{}  about +${:.1}/s", fmt_cash(cost), k.d().inc * g.inc_mult[0])
            } else {
                fmt_cash(cost)
            };
            let land = game::bidx(gx, gy).map(|(bx, by)| richness(bx, by)).unwrap_or(1.0);
            let why = if k.is_lab() && ok { format!("{}  ({} land x{:.2})", why, land_word(land), land) } else { why };
            let lock = if touch::on() { "" } else if self.build_lock { "  [lock on, B]" } else { "  [lock off, B]" };
            tip = Some((if matches!(k, BT::Wall | BT::Spikes) { format!("{}   (drag to lay a line){}", why, lock) } else { format!("{}{}", why, lock) }, col));
            // drag-line ghosts for walls and spikes
            if let Some(d) = &self.drag {
                if d.btn == MouseButton::Left && d.moved && matches!(k, BT::Wall | BT::Spikes) {
                    let (ax, ay) = v.s2w(d.sx, d.sy);
                    let step = k.d().s + 9.0;
                    let dist = (mwx - ax).hypot(mwy - ay);
                    let n = ((dist / step).floor() as i32 + 1).min(30);
                    for i in 0..n {
                        let kk = if n > 1 { i as f32 / (n - 1) as f32 } else { 0.0 };
                        let (px, py) = (((ax + (mwx - ax) * kk) / 10.0).round() * 10.0, ((ay + (mwy - ay) * kk) / 10.0).round() * 10.0);
                        plan(&mut m, px, py, if g.can_place(k, 0, px, py) { ACID } else { c(0xff4040) }, 2.4);
                    }
                    tally = Some(format!("{} x {} = {}", n, k.d().name, fmt_cash(n as f32 * cost)));
                }
            }
        }
        let pulse = 0.5 + 0.5 * (t * 4.0).sin();
        if let Some(j) = &g.joint {
            let (x, y) = j.stage;
            m.disc(x, y, 90.0, 2.8, rgba(ACID, 0.08), false);
            m.ring(x, y, 90.0, 4.0, 2.9, rgba(ACID, 0.5 + 0.4 * pulse));
            m.line((x - 14.0, y), (x + 14.0, y), 3.0, 2.9, ACID);
            m.line((x, y - 14.0), (x, y + 14.0), 3.0, 2.9, ACID);
            m.ring(j.target.0, j.target.1, 70.0, 3.6, 2.9, rgba(BAD, 0.6 + 0.3 * pulse));
        }
        for r in g.reqs.iter().filter(|r| r.kind == 2) {
            if let Some(e) = g.get(r.target) {
                let rr = e.bt().map(|b| b.d().s).unwrap_or(60.0) * 0.8 + 10.0 * (t * 3.0).sin().abs();
                m.ring(e.x, e.y, rr, 3.6, 2.9, c(0xffd84a));
            }
        }
        if self.mode == Mode::Bomb {
            for e in g.ents.iter().filter(|e| e.f == 0 && e.done && (e.is(BT::Hq) || e.is(BT::Launcher))) {
                let r = if e.is(BT::Hq) { BOMB_HQ_RANGE } else { BOMB_LAUNCHER_RANGE };
                m.disc(e.x, e.y, r, 2.8, rgba(ACID, 0.05), false);
                m.ring(e.x, e.y, r, 3.6, 2.9, rgba(ACID, 0.6));
            }
            let ok = g.bomb_origin(0, mwx, mwy).is_some();
            m.disc(mwx, mwy, BOMB_R, 2.85, rgba(c(0xff5ad1), 0.12), false);
            m.ring(mwx, mwy, BOMB_R, 4.0, 2.95, if ok { c(0xff5ad1) } else { c(0xff4040) });
        }
        if self.mode == Mode::Flask {
            if let Some(h) = g.hero() {
                m.ring(h.x, h.y, FLASK_RANGE, 3.0, 2.9, rgba(HERO_ORANGE, 0.6));
                m.ring(mwx, mwy, FLASK_R, 3.0, 2.95, c(0xb8ff4a));
            }
        }

        // ---------- to the screen ----------
        let m_night = m.night;
        let rt = self.post.target();
        let mut cam = v.camera();
        cam.render_target = rt.clone();
        set_camera(&cam);
        clear_background(Color::new(0.022, 0.03, 0.045, 1.0));
        self.scene_parts = (m.v.len() + m.a.len()) / 4;
        if let (true, Some(l)) = (low, &mut self.scene.low) {
            self.scene_parts += l.quads(&tiles);
            l.draw(&tiles, &mut m, crew, &self.scene.studs, &cam, m_night, flash);
            self.scene.lists = (std::mem::take(&mut m.v), std::mem::take(&mut m.a));
        } else {
            m.flush(&self.scene.studs);
        }
        set_default_camera();
        if rt.is_some() {
            // glow is stronger at night, when the neon carries the picture
            self.post.finish((dark / 0.6).min(1.0), 0.55 + 1.1 * dark, crate::weather::grade(&g.wx, dark), t);
        }

        // ---------- flat readouts ----------
        if self.photo {
            crate::weather::draw_weather(&v, t, &g.wx, dark);
            draw_texture_ex(&self.vignette, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(screen_width(), screen_height())), ..Default::default() });
            return;
        }
        let vis_label = |x: f32, y: f32| inside(x, y, 60.0) && g.is_exp(x, y);
        for tf in g.turf.iter().filter(|tf| vis_label(tf.x, tf.y)) {
            let col = if tf.o >= 0 { FAC[tf.o as usize].c } else { c(0xcfd6c8) };
            let (sx, sy) = v.w2s(tf.x, tf.y + 62.0);
            let s = qsize(17.0 * z);
            let w = self.ui.measure(tf.n, s);
            draw_rectangle(sx - w / 2.0 - 6.0, sy - s as f32, w + 12.0, s as f32 + 7.0, rgba(BLACK, 0.5));
            self.ui.text(tf.n, sx - w / 2.0, sy, s, lighten(col, 0.2));
        }
        if z > 0.55 {
            for &i in &lots {
                if g.lot_owner(i).is_none() {
                    let (k, lx, ly) = g.lots[i];
                    let d = BT::Front(k).d();
                    let s = format!("{}  {}", d.name, fmt_cash(d.cost as f32));
                    let fs = qsize(15.0 * z.max(0.8));
                    let w = self.ui.measure(&s, fs);
                    let (sx, sy) = v.w2s(lx, ly + 72.0);
                    draw_rectangle(sx - w / 2.0 - 6.0, sy - fs as f32, w + 12.0, fs as f32 + 8.0, rgba(BLACK, 0.6));
                    self.ui.text(&s, sx - w / 2.0, sy, fs, c(0xffc63d));
                }
            }
        }
        self.folk_labels(&v);
        let g = self.g.as_mut().unwrap();
        for &i in &list {
            let e = &g.ents[i];
            let sel = self.sel.contains(&e.id);
            let top = match e.kind { Kind::B(bt) => if e.done { height(bt) + 14.0 } else { 34.0 }, Kind::U(u) => 30.0 + u.d().r * 2.0 };
            if self.mode == Mode::Delete && self.marks.contains(&e.id) {
                let (cx, cy) = v.w2sh(e.x, e.y, G + top * 0.6);
                let r = (13.0 * v.scale(e.x, e.y)).clamp(5.0, 16.0);
                draw_circle(cx, cy, r, BAD);
                let q = r * 0.45;
                draw_line(cx - q, cy - q, cx + q, cy + q, (r * 0.28).max(1.5), WHITE);
                draw_line(cx - q, cy + q, cx + q, cy - q, (r * 0.28).max(1.5), WHITE);
            }
            if sel || e.hp < e.mhp {
                let k = v.scale(e.x, e.y);
                let w = if e.is_b() { (e.rad() * 1.7).max(30.0) } else { 30.0 } * k;
                let (ex, ey) = if e.is_b() { (e.x, e.y) } else { self.scene.poses.get(e.id).map(|p| (p.x, p.y)).unwrap_or((e.x, e.y)) };
                let (cx, cy) = v.w2sh(ex, ey, G + top);
                let p = (e.hp / e.mhp).clamp(0.0, 1.0);
                let (x, y) = ((cx - w / 2.0).round(), cy.round());
                draw_rectangle(x - 1.0, y - 1.0, w + 2.0, 7.0, rgba(BLACK, 0.75));
                let col = if p > 0.5 { FAC[e.f].c } else if p > 0.25 { c(0xffb020) } else { c(0xff4040) };
                draw_rectangle(x, y, w * p, 5.0, col);
                draw_rectangle(x, y, w * p, 2.0, rgba(WHITE, 0.25));
            }
            if sel && e.hold {
                let (hx, hy) = v.w2sh(e.x, e.y, G + top + 12.0);
                draw_rectangle(hx - 3.0, hy - 3.0, 6.0, 6.0, c(0x7fd8ff));
            }
        }
        for p in &g.floats {
            let (sx, sy) = v.w2sh(p.x, p.y, 44.0 + p.t * 40.0);
            let w = self.ui.measure_title(&p.s, 26);
            self.ui.title(&p.s, sx - w / 2.0 + 2.0, sy + 2.0, 26, rgba(BLACK, 0.6 * (1.0 - p.t / 1.6).max(0.0)));
            self.ui.title(&p.s, sx - w / 2.0, sy, 26, rgba(ACID, 1.0 - p.t / 1.6));
        }
        if let Some(j) = &g.joint {
            let (sx, sy) = v.w2sh(j.stage.0, j.stage.1, 70.0);
            let l = if j.go { "ATTACK".to_string() } else { format!("MEET HERE  {}s", j.t.ceil() as i32) };
            let w = self.ui.measure(&l, 16);
            self.ui.text(&l, sx - w / 2.0, sy, 16, ACID);
        }
        for r in g.reqs.iter().filter(|r| r.kind == 2) {
            if let Some(e) = g.get(r.target) {
                let (sx, sy) = v.w2sh(e.x, e.y, 90.0);
                self.ui.text(&format!("BOUNTY {}", fmt_cash(r.amt)), sx - 40.0, sy, 14, c(0xffd84a));
            }
        }
        let (sw, sh) = (screen_width(), screen_height());
        if g.nuke_flash > 0.0 {
            draw_rectangle(0.0, 0.0, sw, sh, Color::new(1.0, 0.97, 0.85, (g.nuke_flash / 1.6).min(1.0) * 0.9));
        }
        crate::weather::draw_weather(&v, t, &g.wx, dark);
        if !crate::low::low() {
            draw_texture_ex(&self.vignette, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(sw, sh)), ..Default::default() });
        }
        if touch::on() {
            // (the bar with the buttons says it)
            self.tch.note = tip.map(|(s, col)| (tally.take().unwrap_or(s), col));
            tip = None;
        }
        if let Some((s, col)) = tip {
            let tw = self.ui.measure(&s, 15) + 14.0;
            draw_rectangle(mx + 18.0, my + 14.0, tw, 24.0, Color::new(0.03, 0.04, 0.05, 0.85));
            self.ui.text(&s, mx + 25.0, my + 31.0, 15, col);
        }
        if let Some(s) = tally {
            self.ui.text(&s, mx + 25.0, my + 56.0, 15, INK);
        }
        if let Some(d) = &self.drag {
            if d.boxing {
                let (x, y) = (d.sx.min(mx), d.sy.min(my));
                let (w, h) = ((mx - d.sx).abs(), (my - d.sy).abs());
                let col = if self.mode == Mode::Delete { BAD } else { ACID };
                draw_rectangle(x, y, w, h, rgba(col, 0.08));
                draw_rectangle_lines(x, y, w, h, 1.5, col);
            }
        }
    }
}
