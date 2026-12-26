//! LL_CLIP: finds surfaces that lie in the same place and face the same way but have different colours. Those flicker
//! through each other. Only in builds with `--features clip`, since every brick then notes where in the code it came from.
use macroquad::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::panic::Location;

type Quad = ([Vec3; 4], [u8; 4], &'static Location<'static>);
thread_local!(static PAUSED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
thread_local!(static SEEN: RefCell<Option<Vec<Quad>>> = const { RefCell::new(None) });

#[track_caller]
pub fn note(p: [Vec3; 4], col: [u8; 4]) {
    if PAUSED.get() {
        return;
    }
    let at = Location::caller();
    SEEN.with_borrow_mut(|s| if let Some(s) = s && col[3] == 255 { s.push((p, col, at)) });
}
/// Stop noting (a tile is worked out twice, by day and by night: the first is enough).
pub fn pause() {
    PAUSED.set(true);
}
pub fn start() {
    PAUSED.set(false);
    SEEN.set(Some(vec![]));
}

/// Part of polygon `p` inside the convex polygon `by`.
fn cut(p: &[Vec2], by: &[Vec2]) -> Vec<Vec2> {
    let side = |a: Vec2, b: Vec2, q: Vec2| (b - a).perp_dot(q - a);
    let area = |p: &[Vec2]| (0..p.len()).map(|i| p[i].perp_dot(p[(i + 1) % p.len()])).sum::<f32>();
    let turn = area(by).signum();
    let mut out = p.to_vec();
    for i in 0..by.len() {
        let (a, b) = (by[i], by[(i + 1) % by.len()]);
        if a.distance(b) < 1e-3 {
            continue;
        }
        let old = std::mem::take(&mut out);
        for k in 0..old.len() {
            let (c, d) = (old[k], old[(k + 1) % old.len()]);
            let (sc, sd) = (side(a, b, c) * turn, side(a, b, d) * turn);
            if sc >= 0.0 {
                out.push(c);
            }
            if sc * sd < 0.0 {
                out.push(c + (d - c) * (sc / (sc - sd)));
            }
        }
    }
    out
}
fn size(p: &[Vec2]) -> f32 {
    (0..p.len()).map(|i| p[i].perp_dot(p[(i + 1) % p.len()])).sum::<f32>().abs() / 2.0
}

/// Is something in front of this spot, for a camera in the south at the usual tilt?
fn buried(q: &[Quad], at: Vec3) -> bool {
    let dir = vec3(0.0, 0.94f32.sin(), 0.94f32.cos());
    q.iter().any(|(p, _, _)| {
        let n = (p[2] - p[0]).cross(p[3] - p[1]);
        let k = n.dot(dir);
        if k.abs() < 1e-6 {
            return false;
        }
        let t = n.dot(p[0] - at) / k;
        let h = at + dir * t;
        t > 0.1 && {
            let s = [0, 1, 2, 3].map(|i| (p[(i + 1) % 4] - p[i]).cross(h - p[i]).dot(n));
            s.iter().all(|v| *v >= -1e-3) || s.iter().all(|v| *v <= 1e-3)
        }
    })
}

/// Everything noted since `start`: pairs of lines in the code, how often, how much area, and one place to look.
pub fn finish(sum: &mut HashMap<(String, String), (usize, f32, Vec3)>, gap: f32) {
    let Some(q) = SEEN.take() else { return };
    let mut grid: HashMap<(i32, i32, i32), Vec<usize>> = HashMap::new();
    let mut plane = vec![];
    for (i, (p, _, _)) in q.iter().enumerate() {
        // which way it faces does not depend on the order of the corners here, so the caller culls: only visible sides are noted
        let n = (p[2] - p[0]).cross(p[3] - p[1]).normalize_or_zero();
        plane.push(n);
        let (lo, hi) = (p[0].min(p[1]).min(p[2]).min(p[3]), p[0].max(p[1]).max(p[2]).max(p[3]));
        let c = |v: f32| (v / 40.0).floor() as i32;
        if (hi - lo).max_element() > 900.0 || n == Vec3::ZERO {
            continue;
        }
        for x in c(lo.x)..=c(hi.x) {
            for y in c(lo.y)..=c(hi.y) {
                for z in c(lo.z)..=c(hi.z) {
                    grid.entry((x, y, z)).or_default().push(i);
                }
            }
        }
    }
    let mut tried: HashMap<(String, String), (usize, usize)> = HashMap::new();
    let mut done = std::collections::HashSet::new();
    for list in grid.values() {
        for (k, &i) in list.iter().enumerate() {
            for &j in &list[k + 1..] {
                let (a, b) = (&q[i], &q[j]);
                if a.1.iter().zip(&b.1).all(|(a, b)| a.abs_diff(*b) < 14) || plane[i].dot(plane[j]).abs() < 0.9999 {
                    continue;
                }
                let n = plane[i];
                if (b.0[0] - a.0[0]).dot(n).abs() > gap || !done.insert((i, j)) {
                    continue;
                }
                let u = n.any_orthonormal_vector();
                let w = n.cross(u);
                let o = a.0[0];
                let flat = |p: &[Vec3; 4]| p.map(|p| vec2((p - o).dot(u), (p - o).dot(w)));
                let part = cut(&flat(&a.0), &flat(&b.0));
                let both = size(&part);
                if both > 1.5 {
                    let nm = |l: &Location| format!("{}:{}", l.file(), l.line());
                    let (x, y) = (nm(a.2), nm(b.2));
                    let key = if x < y { (x, y) } else { (y, x) };
                    let mid = part.iter().copied().sum::<Vec2>() / part.len() as f32;
                    let mid = o + u * mid.x + w * mid.y;
                    // buried spots never show: only look closely at the first few of each pair
                    let t = tried.entry(key.clone()).or_insert((0, 0));
                    if t.0 < 6 {
                        t.0 += 1;
                        t.1 += !buried(&q, mid) as usize;
                    }
                    if t.1 == 0 {
                        continue;
                    }
                    let e = sum.entry(key).or_insert((0, 0.0, mid));
                    e.0 += 1;
                    e.1 += both;
                }
            }
        }
    }
}
