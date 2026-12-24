//! Finding the way: crew walk round buildings, houses and towers instead of bumping along them.
//! Everything in the way only costs more to cross, so there is always some route and nobody gets trapped.
use crate::defs::*;
use macroquad::prelude::Rect;
use std::cell::RefCell;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

/// Owner's rule: every gang's crew walks straight through buildings, walls, houses and scenery.
/// Set to false for the old behaviour, where they plan a way round.
pub const PHASE: bool = true;

const C: f32 = 20.0;
const N: usize = (WW / C) as usize;
/// How far ahead a route is planned before it is extended.
const REACH: f32 = 1000.0;
/// Room left between a walker's middle and a wall.
const ROOM: f32 = 17.0;

const FREE: u8 = 0;
const SCENERY: u8 = 1;
// 2 + faction * 2, plus 1 for a wall

#[derive(Clone, Default)]
struct Walk {
    goal: (f32, f32),
    pts: Vec<(f32, f32)>,
    i: usize,
    ver: u32,
    /// best distance to the goal so far, and when it last got better
    best: f32,
    when: f32,
    planned: f32,
}

#[derive(Clone)]
struct Work {
    g: Vec<f32>,
    from: Vec<u32>,
    mark: Vec<u32>,
    stamp: u32,
}

#[derive(Clone)]
pub struct Nav {
    cell: Vec<u8>,
    /// the city before anyone built on it
    base: Vec<u8>,
    sum: u64,
    ver: u32,
    walks: RefCell<HashMap<u32, Walk>>,
    work: RefCell<Work>,
    budget: RefCell<i32>,
}

pub enum Way {
    /// walk this way
    Go(f32, f32),
    /// as close as this one is going to get
    Here,
}

fn idx(x: f32, y: f32) -> (usize, usize) {
    (((x / C).max(0.0) as usize).min(N - 1), ((y / C).max(0.0) as usize).min(N - 1))
}

impl Nav {
    pub fn new() -> Nav {
        Nav {
            cell: vec![FREE; N * N],
            base: vec![],
            sum: 1,
            ver: 0,
            walks: RefCell::new(HashMap::new()),
            work: RefCell::new(Work { g: vec![0.0; N * N], from: vec![0; N * N], mark: vec![0; N * N], stamp: 0 }),
            budget: RefCell::new(0),
        }
    }

    /// Call once a step with every standing building: (x, y, half size, faction, is a wall, id).
    pub fn update(&mut self, blds: &[(f32, f32, f32, usize, bool, u32)], lots: &[Rect], now: f32) {
        *self.budget.borrow_mut() = 6;
        if (now * 60.0) as i32 % 600 == 0 {
            self.walks.borrow_mut().retain(|_, w| now - w.planned.max(w.when) < 20.0);
        }
        if PHASE {
            return; // nothing is ever in the way
        }
        let sum = blds.iter().fold(blds.len() as u64 + 7, |a, b| a.wrapping_add((b.5 as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ ((b.3 as u64) << 40)));
        if sum == self.sum {
            return;
        }
        self.sum = sum;
        self.ver += 1;
        if self.base.is_empty() {
            let parked: Vec<Rect> = crate::render::make_decor().iter().filter(|d| d.k < 2).map(|d| if d.a.cos().abs() > 0.5 { Rect::new(d.x - 15.0, d.y - 7.0, 30.0, 14.0) } else { Rect::new(d.x - 7.0, d.y - 15.0, 14.0, 30.0) }).collect();
            self.cell.iter_mut().for_each(|c| *c = FREE);
            for r in crate::city::footprints().iter().chain(&parked) {
                // a tree needs less room than a house
                let k = if r.w.min(r.h) > 30.0 { 9.0 } else { 4.0 };
                self.fill(r.x - k, r.y - k, r.x + r.w + k, r.y + r.h + k, |_| SCENERY);
            }
            self.base = self.cell.clone();
        }
        self.cell.copy_from_slice(&self.base);
        // scenery steps aside for real buildings, so it isn't in the way there either
        let near: Vec<Rect> = blds.iter().map(|b| Rect::new(b.0 - b.2 - 4.0, b.1 - b.2 - 4.0, b.2 * 2.0 + 8.0, b.2 * 2.0 + 14.0)).chain(lots.iter().copied()).collect();
        let mut grid: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
        for (i, r) in near.iter().enumerate() {
            self.fill(r.x, r.y, r.x + r.w, r.y + r.h, |_| FREE);
            for gy in (r.y / 400.0).floor() as i32..=((r.y + r.h) / 400.0).floor() as i32 {
                for gx in (r.x / 400.0).floor() as i32..=((r.x + r.w) / 400.0).floor() as i32 {
                    grid.entry((gx, gy)).or_default().push(i);
                }
            }
        }
        for r in crate::city::footprints().iter().filter(|r| r.w.min(r.h) > 30.0) {
            let key = (((r.x + r.w / 2.0) / 400.0).floor() as i32, ((r.y + r.h / 2.0) / 400.0).floor() as i32);
            if grid.get(&key).is_some_and(|v| v.iter().any(|&i| near[i].overlaps(r))) {
                self.fill(r.x - 9.0, r.y - 9.0, r.x + r.w + 9.0, r.y + r.h + 9.0, |_| FREE);
            }
        }
        // a shop pad is still somewhere to walk round
        for r in lots {
            self.fill(r.x, r.y, r.x + r.w, r.y + r.h, |_| SCENERY);
        }
        for &(x, y, h, f, wall, _) in blds {
            let v = 2 + (f as u8) * 2 + wall as u8;
            let k = h + ROOM;
            self.fill(x - k, y - k, x + k, y + k, |old| if wall && old >= 2 && old % 2 == 0 { old } else { v });
        }
    }
    fn fill(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, v: impl Fn(u8) -> u8) {
        // cells whose middle is inside
        let lo = |a: f32| ((a / C - 0.5).ceil().max(0.0) as usize).min(N);
        let hi = |a: f32| (((a / C - 0.5).floor() + 1.0).max(0.0) as usize).min(N);
        for cy in lo(y0)..hi(y1) {
            for cx in lo(x0)..hi(x1) {
                let c = &mut self.cell[cy * N + cx];
                *c = v(*c);
            }
        }
    }

    fn cost(v: u8, f: usize) -> f32 {
        match v {
            FREE => 1.0,
            SCENERY => 7.0,
            v => {
                let (of, wall) = ((v as usize - 2) / 2, v % 2 == 1);
                match (of == f, wall) {
                    (true, true) => 2.0,
                    (true, false) => 14.0,
                    (false, true) => 30.0,
                    (false, false) => 60.0,
                }
            }
        }
    }

    /// Nothing in the way on a straight line?
    fn clear(&self, a: (f32, f32), b: (f32, f32), f: usize) -> bool {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let d = dx.hypot(dy);
        let n = (d / 9.0).ceil().max(1.0) as i32;
        let (first, last) = (self.at(a), self.at(b));
        for i in 0..=n {
            let k = i as f32 / n as f32;
            let v = self.at((a.0 + dx * k, a.1 + dy * k));
            if v != FREE {
                // leaving where we stand, or arriving where we were sent, doesn't count
                let edge = (v == first && k * d < 30.0) || (v == last && (1.0 - k) * d < 90.0);
                if !edge && Self::cost(v, f) > 2.0 {
                    return false;
                }
            }
        }
        true
    }
    fn at(&self, p: (f32, f32)) -> u8 {
        let (x, y) = idx(p.0, p.1);
        self.cell[y * N + x]
    }

    fn plan(&self, a: (f32, f32), b: (f32, f32), f: usize) -> Vec<(f32, f32)> {
        let w = &mut *self.work.borrow_mut();
        w.stamp += 1;
        let st = w.stamp;
        let (s, e) = (idx(a.0, a.1), idx(b.0, b.1));
        let (si, ei) = (s.1 * N + s.0, e.1 * N + e.0);
        let h = |i: usize| {
            let (dx, dy) = ((i % N).abs_diff(e.0) as f32, (i / N).abs_diff(e.1) as f32);
            (dx.max(dy) + 0.414 * dx.min(dy)) * 1.15
        };
        let mut open: BinaryHeap<(Reverse<u32>, u32)> = BinaryHeap::new();
        let key = |v: f32| Reverse((v * 64.0) as u32);
        w.g[si] = 0.0;
        w.mark[si] = st;
        w.from[si] = si as u32;
        open.push((key(h(si)), si as u32));
        let (mut best, mut best_h, mut seen) = (si, h(si), 0);
        while let Some((Reverse(k), i)) = open.pop() {
            let i = i as usize;
            if k > ((w.g[i] + h(i)) * 64.0) as u32 {
                continue;
            }
            if h(i) < best_h {
                best_h = h(i);
                best = i;
            }
            seen += 1;
            if i == ei || seen > 9000 {
                break;
            }
            let (x, y) = ((i % N) as i32, (i / N) as i32);
            for (dx, dy, len) in [(1, 0, 1.0), (-1, 0, 1.0), (0, 1, 1.0), (0, -1, 1.0), (1, 1, 1.414), (1, -1, 1.414), (-1, 1, 1.414), (-1, -1, 1.414f32)] {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx >= N as i32 || ny >= N as i32 {
                    continue;
                }
                let j = ny as usize * N + nx as usize;
                let g = w.g[i] + len * Self::cost(self.cell[j], f);
                if w.mark[j] != st || g < w.g[j] - 0.001 {
                    w.mark[j] = st;
                    w.g[j] = g;
                    w.from[j] = i as u32;
                    open.push((key(g + h(j)), j as u32));
                }
            }
        }
        let mut cells = vec![];
        let mut i = best;
        while i != si {
            cells.push((((i % N) as f32 + 0.5) * C, ((i / N) as f32 + 0.5) * C));
            i = w.from[i] as usize;
        }
        cells.reverse();
        if best == ei {
            if let Some(l) = cells.last_mut() {
                *l = b;
            }
        }
        // pull the string tight: keep only the corners
        let mut out = vec![];
        let mut at = a;
        let mut k = 0;
        while k < cells.len() {
            let mut far = k;
            let mut step = 16;
            while step > 0 {
                while far + step < cells.len() && self.clear(at, cells[far + step], f) {
                    far += step;
                }
                step /= 2;
            }
            at = cells[far];
            out.push(at);
            k = far + 1;
        }
        out
    }

    /// Which way should walker `id` of gang `f` head from `a` to reach `b`? None: no route worked out yet.
    pub fn way(&self, id: u32, f: usize, a: (f32, f32), b: (f32, f32), now: f32) -> Option<Way> {
        let mut walks = self.walks.borrow_mut();
        let w = walks.entry(id).or_insert_with(|| Walk { goal: (f32::MIN, 0.0), best: f32::MAX, when: now, planned: -9.0, ..Default::default() });
        let d = (b.0 - a.0).hypot(b.1 - a.1);
        let moved = (w.goal.0 - b.0).hypot(w.goal.1 - b.1);
        if moved > 45.0 {
            w.goal = b;
            w.pts.clear();
            w.i = 0;
            w.best = f32::MAX;
            w.when = now;
        }
        // getting anywhere? measured along the route, so going round something counts
        let left = if w.i < w.pts.len() {
            let p = w.pts[w.i];
            (p.0 - a.0).hypot(p.1 - a.1) + (w.pts.len() - w.i) as f32 * 4000.0
        } else {
            d
        };
        if left < w.best - 5.0 || now < w.when {
            w.best = left;
            w.when = now;
        }
        let idle = now - w.when;
        // a crowd is standing where we were sent, or it can't be reached: that's close enough
        if (d < 80.0 && idle > 0.5) || (f == 0 && d < 260.0 && idle > 3.0) {
            return Some(Way::Here);
        }
        let k = (REACH / d).min(1.0);
        let aim = (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k);
        let dir = |p: (f32, f32)| {
            let (dx, dy) = (p.0 - a.0, p.1 - a.1);
            let l = dx.hypot(dy).max(0.01);
            Some(Way::Go(dx / l, dy / l))
        };
        while w.i < w.pts.len() {
            let p = w.pts[w.i];
            let l = (p.0 - a.0).hypot(p.1 - a.1);
            if l < 10.0 || (w.i + 1 < w.pts.len() && l < 46.0 && self.clear(a, w.pts[w.i + 1], f)) {
                w.i += 1;
                w.best = f32::MAX;
            } else {
                break;
            }
        }
        let stale = w.ver != self.ver && now - w.planned > 0.5;
        let lost = idle > 0.9 && now - w.planned > 0.9;
        if w.i < w.pts.len() && !stale && !lost {
            return dir(w.pts[w.i]);
        }
        if self.clear(a, aim, f) && !lost {
            w.pts.clear();
            w.i = 0;
            return dir(b);
        }
        let budget = &mut *self.budget.borrow_mut();
        if *budget <= 0 {
            return if w.i < w.pts.len() { dir(w.pts[w.i]) } else { None };
        }
        *budget -= 1;
        w.pts = self.plan(a, aim, f);
        w.i = 0;
        w.best = f32::MAX;
        w.ver = self.ver;
        w.planned = now;
        if w.pts.is_empty() { dir(b) } else { dir(w.pts[0]) }
    }
}

// ---------- saving (see save.rs) ----------
save_struct!(Walk { goal, pts, i, ver, best, when, planned });
/// Only the routes people are on. The grid is worked out again.
use crate::save::Save;
impl Save for Nav {
    fn put(&self, o: &mut Vec<u8>) {
        let w = self.walks.borrow();
        let mut ids: Vec<&u32> = w.keys().collect();
        ids.sort();
        ids.len().put(o);
        for id in ids {
            id.put(o);
            w[id].put(o);
        }
    }
    fn get(r: &mut crate::save::R) -> Option<Self> {
        let nav = Nav::new();
        for _ in 0..usize::get(r)? {
            let id = u32::get(r)?;
            nav.walks.borrow_mut().insert(id, Walk::get(r)?);
        }
        Some(nav)
    }
}
