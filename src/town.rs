//! The city's layout: which kind of place fills each block, and the places that are bigger than a block
//! (Central Park, the Stadium, the University, Grand Station and the riverside).
use crate::areas::{self, AK};
use crate::blocky::*;
use crate::city::*;
use crate::defs::*;
use crate::kit::*;
use crate::landmarks::*;
use crate::more::{party, stall};
use crate::render::*;
use macroquad::prelude::*;
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::OnceLock;

/// Every kind of city block. The first five are street patterns filled with the district's own buildings.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum BK {
    Rows,
    Ring,
    Slant,
    Close,
    Ell,
    // big places
    River,
    Super(u8),
    // downtown
    Spire,
    Twin,
    Screens,
    Heli,
    Bank,
    Mall,
    Site,
    // neon
    Casino,
    Theatre,
    Arcade,
    Fair,
    Motel,
    // lantern
    Temple,
    Market,
    Food,
    // old
    Clock,
    Cafes,
    Church,
    Covered,
    // campus
    Dome,
    Track,
    Library,
    Dorms,
    Glass,
    Skate,
    // iron
    Smelter,
    Tanks,
    Conveyor,
    Scrap,
    Cooling,
    // docks
    Gantry,
    Drydock,
    Light,
    Sheds,
    // suburb
    Culdesac,
    Gardens,
    School,
    Play,
    Court,
    Gas,
    Park,
    // villas
    Mansion,
    Modern,
    Tennis,
    Golf,
    Maze,
    // brick
    Alley,
    Allotment,
    Hoops,
    Vacant,
}

/// What a district is made of: kind, and how often it may turn up.
fn menu(k: AK) -> &'static [(BK, u8)] {
    use BK::*;
    match k {
        AK::Core => &[(Twin, 2), (Screens, 2), (Heli, 1), (Bank, 2), (Mall, 2), (Rows, 9), (Slant, 4), (Site, 1)],
        AK::Neon => &[(Casino, 3), (Theatre, 2), (Arcade, 2), (Fair, 1), (Motel, 2), (Rows, 5), (Slant, 3)],
        AK::Lantern => &[(Temple, 1), (Market, 2), (Food, 2), (Rows, 3), (Slant, 2)],
        AK::Old => &[(Clock, 1), (Cafes, 2), (Church, 1), (Covered, 2), (Rows, 5), (Slant, 5), (Close, 3)],
        AK::Campus => &[(Dome, 1), (Track, 1), (Library, 1), (Dorms, 2), (Glass, 1), (Skate, 1)],
        AK::Iron => &[(Smelter, 1), (Tanks, 2), (Conveyor, 1), (Scrap, 1), (Cooling, 1), (Rows, 2)],
        AK::Docks => &[(Gantry, 3), (Drydock, 2), (Light, 1), (Sheds, 2), (Rows, 3), (Slant, 2)],
        AK::Suburb => &[(Culdesac, 3), (Gardens, 4), (School, 1), (Play, 1), (Court, 1), (Gas, 1), (Park, 1), (Close, 2)],
        AK::Villas => &[(Mansion, 2), (Modern, 3), (Tennis, 1), (Golf, 2), (Maze, 1)],
        _ => &[(Alley, 3), (Allotment, 2), (Hoops, 1), (Vacant, 1), (Slant, 1)],
    }
}

/// The plan of the whole city, made once: no two neighbours alike as far as the menus allow.
fn plan() -> &'static HashMap<(i32, i32), BK> {
    static T: OnceLock<HashMap<(i32, i32), BK>> = OnceLock::new();
    T.get_or_init(|| {
        let mut out: HashMap<(i32, i32), BK> = HashMap::new();
        let lots = crate::game::make_lots();
        let n = areas::LN as i32;
        // blocks with a shop pad or a capture spot in the middle need a layout that is open there
        let open = |bx: i32, by: i32| {
            let (cx, cy) = (bx as f32 * ROAD + 200.0, by as f32 * ROAD + 200.0);
            let near = |x: f32, y: f32| (x - cx).abs() < 150.0 && (y - cy).abs() < 150.0;
            lots.iter().any(|l| near(l.1, l.2)) || TURFS.iter().any(|t| near(t.1, t.2))
        };
        // the tallest tower goes as near the middle of downtown as it can
        let spire = (0..n * n)
            .map(|i| (i % n, i / n))
            .filter(|&(x, y)| areas::is_city(x, y) && areas::area(x, y).kind == AK::Core && !areas::river_block(x, y) && areas::superblock(x, y).is_none() && !open(x, y))
            .min_by(|a, b| sky_line(b.0, b.1).total_cmp(&sky_line(a.0, a.1)));
        if let Some(s) = spire {
            out.insert(s, BK::Spire);
        }
        let mut used: HashMap<(u8, BK), u8> = HashMap::new();
        for by in 0..n {
            for bx in 0..n {
                if !areas::is_city(bx, by) || out.contains_key(&(bx, by)) {
                    continue;
                }
                let k = if let Some((i, _)) = areas::superblock(bx, by) {
                    BK::Super(i as u8)
                } else if areas::river_block(bx, by) {
                    BK::River
                } else {
                    let a = areas::area(bx, by).kind;
                    let list: &[(BK, u8)] = if open(bx, by) { &[(BK::Ring, 9), (BK::Close, 9), (BK::Ell, 9)] } else { menu(a) };
                    let score = |k: BK, max: u8| {
                        let u = used.get(&(a as u8, k)).copied().unwrap_or(0) as f32;
                        let mut s = u / max as f32 * 3.0 + hsh(bx, by, 30_000 + k_id(k)) * 1.2 + if u >= max as f32 { 20.0 } else { 0.0 };
                        for (d, p) in [(1, 7.0), (2, 1.5)] {
                            for y in -d..=0i32 {
                                for x in -d..=d {
                                    if out.get(&(bx + x, by + y)) == Some(&k) {
                                        s += p;
                                    }
                                }
                            }
                        }
                        s
                    };
                    let best = list.iter().min_by(|p, q| score(p.0, p.1).total_cmp(&score(q.0, q.1))).unwrap().0;
                    *used.entry((a as u8, best)).or_insert(0) += 1;
                    best
                };
                out.insert((bx, by), k);
            }
        }
        out
    })
}
fn k_id(k: BK) -> u32 {
    format!("{k:?}").bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32))
}
/// What fills this city block. None out in the country.
pub fn kind(bx: i32, by: i32) -> Option<BK> {
    plan().get(&(bx, by)).copied()
}

/// Which sides of a city block have a street or the railway: top, right, bottom, left.
pub fn sides(bx: i32, by: i32) -> [bool; 4] {
    let on = |a, i, j| areas::road(a, i, j) != areas::Road::None;
    [on(0, bx, by), on(1, bx + 1, by), on(0, bx, by + 1), on(1, bx, by)]
}

impl City<'_> {
    /// Fill one city block between its sidewalks.
    pub(crate) fn district(&mut self, m: &mut M, bx: i32, by: i32) {
        let b = Bk::new(bx, by);
        let (x0, y0) = (b.x, b.y);
        let (cx, cy) = (x0 + W / 2.0, y0 + W / 2.0);
        let Some(k) = kind(bx, by) else { return };
        if known_home(m, cx, cy) {
            self.yard(m, bx, by, x0, y0, W);
            return;
        }
        let owned = self.taken.get((by * 32 + bx) as usize).copied().unwrap_or(0);
        if owned == 2 && !matches!(k, BK::River | BK::Super(_)) {
            self.cleared(m, &b);
            return;
        }
        let a = areas::area(bx, by).kind;
        match k {
            BK::Rows | BK::Ring | BK::Slant | BK::Close | BK::Ell => self.pattern(m, &b, a, k),
            BK::River => self.riverside(m, &b),
            BK::Super(0) => self.central_park(m, &b),
            BK::Super(1) => self.stadium(m, &b),
            BK::Super(2) => self.university(m, &b),
            BK::Super(_) => self.station(m, &b),
            BK::Spire => self.spire(m, &b),
            BK::Twin => self.twin(m, &b),
            BK::Screens => self.screens(m, &b),
            BK::Heli => self.heli(m, &b),
            BK::Bank => self.bank(m, &b),
            BK::Mall => self.mall(m, &b),
            BK::Site => self.site(m, bx, by, x0, y0, W),
            BK::Casino => self.casino(m, &b),
            BK::Theatre => self.theatre(m, &b),
            BK::Arcade => self.arcade(m, &b),
            BK::Fair => self.fair(m, bx, by, x0, y0, W),
            BK::Motel => self.motel(m, bx, by, x0, y0, W),
            BK::Temple => self.temple(m, &b),
            BK::Market => self.market(m, bx, by, x0, y0, W),
            BK::Food => self.food(m, &b),
            BK::Clock => self.clock(m, &b),
            BK::Cafes => self.cafes(m, &b),
            BK::Church => self.church(m, bx, by, x0, y0, W),
            BK::Covered => self.covered(m, &b),
            BK::Dome => self.dome(m, &b),
            BK::Track => self.track(m, &b),
            BK::Library => self.library(m, &b),
            BK::Dorms => self.dorms(m, &b),
            BK::Glass => self.glasshouse(m, &b),
            BK::Skate => self.skate(m, bx, by, x0, y0, W),
            BK::Smelter => self.smelter(m, &b),
            BK::Tanks => self.tanks(m, &b),
            BK::Conveyor => self.conveyor(m, &b),
            BK::Scrap => self.scrap(m, &b),
            BK::Cooling => self.cooling(m, &b),
            BK::Gantry => self.gantry(m, &b),
            BK::Drydock => self.drydock(m, &b),
            BK::Light => self.lighthouse(m, &b),
            BK::Sheds => self.warehouse(m, bx, by, x0, y0, W),
            BK::Culdesac => self.culdesac(m, &b),
            BK::Gardens => self.gardens(m, &b),
            BK::School => self.school(m, &b),
            BK::Play => self.playground(m, bx, by, x0, y0, W),
            BK::Court => self.court(m, bx, by, x0, y0, W),
            BK::Gas => self.gas_corner(m, &b),
            BK::Park => self.park(m, bx, by, x0, y0, W),
            BK::Mansion => self.mansion(m, &b),
            BK::Modern => self.modern(m, &b),
            BK::Tennis => self.tennis(m, &b),
            BK::Golf => self.golf(m, &b),
            BK::Maze => self.maze(m, &b),
            BK::Alley => self.alley(m, &b),
            BK::Allotment => self.allotment(m, &b),
            BK::Hoops => self.hoops(m, &b),
            BK::Vacant => self.vacant(m, bx, by, x0, y0, W),
        }
        if owned > 0 {
            self.sold(m, &b);
        }
    }

    // ---------- patterns ----------

    fn base(&mut self, m: &mut M, b: &Bk, k: AK) {
        let (col, studs) = match k {
            AK::Core => (c(0x646e7a), true),
            AK::Neon => (c(0x3c3050), true),
            AK::Lantern => (c(0x74503e), true),
            AK::Old => return self.cobbles(m, b),
            AK::Iron => (c(0x5a5046), false),
            AK::Docks => (c(0x5a666e), false),
            AK::Brick => (c(0x5a4c42), true),
            _ => (lawn(m), true),
        };
        self.floor(m, b.x, b.y, W, if k as u8 == AK::Campus as u8 || k as u8 >= AK::Suburb as u8 && k != AK::Brick { col } else { frost(col, 0.45) }, studs);
    }

    fn pattern(&mut self, m: &mut M, b: &Bk, a: AK, k: BK) {
        self.base(m, b, a);
        // slots: middle x, middle y, width, depth
        let mut s: Vec<(f32, f32, f32, f32)> = vec![];
        let row = |s: &mut Vec<(f32, f32, f32, f32)>, y: f32, d: f32, x0: f32, x1: f32, n: usize, gap: f32, k: u32| {
            // uneven widths, and a front that steps in and out a little
            let w: Vec<f32> = (0..n).map(|i| 0.8 + 0.5 * b.h(k + i as u32)).collect();
            let sum: f32 = w.iter().sum();
            let mut x = x0;
            for (i, w) in w.iter().enumerate() {
                let full = (x1 - x0) * w / sum;
                let dd = d - 12.0 * b.h(k + 20 + i as u32);
                s.push((x + full / 2.0, y - (d - dd) / 2.0, full - gap, dd));
                x += full;
            }
        };
        let (n, gap) = match a {
            AK::Core => (2 + (b.h(1) * 1.99) as usize, 9.0),
            AK::Neon => (3, 6.0),
            AK::Lantern => (4, 10.0),
            AK::Old => (4, 1.0),
            AK::Brick => (4, 0.8),
            AK::Suburb => (3, 4.0),
            _ => (2, 14.0),
        };
        let mid;
        match k {
            BK::Rows => {
                row(&mut s, 66.0, 112.0, 10.0, 322.0, n, gap, 100);
                row(&mut s, 250.0, 104.0, 10.0, 322.0, (n + (b.h(2) * 1.99) as usize).min(5), gap, 140);
                mid = (W / 2.0, 160.0, 26.0);
            }
            BK::Slant => {
                let f = b.h(3) < 0.5;
                for (x, y, w, d) in [(78.0, 70.0, 128.0, 116.0), (50.0, 180.0, 78.0, 70.0), (192.0, 42.0, 66.0, 62.0), (254.0, 262.0, 128.0, 112.0), (284.0, 152.0, 74.0, 72.0), (144.0, 288.0, 62.0, 60.0)] {
                    s.push((if f { W - x } else { x }, y, w, d));
                }
                let t = |x: f32| b.x + if f { W - x } else { x };
                let col = match a {
                    AK::Core => c(0x8c96a2),
                    AK::Neon => c(0x6a3a8a),
                    AK::Lantern => c(0xa8704c),
                    AK::Old => c(0xc0ac88),
                    AK::Docks | AK::Iron => c(0x7a7e80),
                    _ => c(0x8a7c6a),
                };
                let col = frost(mix(col, c(0x6a6a68), 0.35), 0.6);
                for j in 0..12 {
                    let p = |k: f32| (t(6.0 + k * 320.0 / 12.0), b.y + 326.0 - k * 320.0 / 12.0);
                    path(m, p(j as f32), p(j as f32 + 0.92), 25.0, 2.34, if j % 2 == 0 { col } else { darken(col, 0.12) });
                }
                mid = (W / 2.0, W / 2.0, 24.0);
            }
            BK::Ring => {
                row(&mut s, 56.0, 90.0, 10.0, 322.0, n.max(3), gap, 100);
                for x in [54.0, 278.0] {
                    s.push((x, 160.0, 88.0, 78.0));
                    s.push((x, 262.0, 88.0, 92.0));
                }
                mid = (W / 2.0, 180.0, 48.0);
            }
            BK::Close => {
                row(&mut s, 52.0, 82.0, 10.0, 322.0, n.max(3), gap, 100);
                for x in [48.0, 284.0] {
                    s.push((x, 150.0, 76.0, 88.0));
                    s.push((x, 262.0, 76.0, 104.0));
                }
                s.push((116.0, 290.0, 50.0, 50.0));
                s.push((216.0, 290.0, 50.0, 50.0));
                mid = (W / 2.0, 176.0, 48.0);
            }
            _ => {
                row(&mut s, 56.0, 90.0, 10.0, 322.0, n.max(3), gap, 100);
                let left = b.h(4) < 0.5;
                for y in [150.0, 262.0] {
                    s.push((if left { 54.0 } else { 278.0 }, y, 88.0, if y < 200.0 { 76.0 } else { 96.0 }));
                }
                mid = (if left { 214.0 } else { 118.0 }, 222.0, 60.0);
            }
        }
        for (i, (x, y, w, d)) in s.into_iter().enumerate() {
            self.unit(m, b, a, 100 + i as i32, b.x + x, b.y + y, w, d);
        }
        self.middle(m, b, a, k, b.x + mid.0, b.y + mid.1, mid.2);
    }

    /// What people have put in the open space of a pattern block.
    fn middle(&mut self, m: &mut M, b: &Bk, a: AK, k: BK, x: f32, y: f32, r: f32) {
        let v = self.cx();
        let wide = r > 45.0;
        let lane = k == BK::Rows;
        match a {
            AK::Core => {
                if wide && self.free(x, y, 40.0) {
                    if b.h(9) < 0.5 {
                        fountain(m, &v, x, y, 1.0);
                    } else {
                        // a bent red loop of a sculpture
                        let t = at(x, y, 2.0);
                        m.cyl(&t, 0.0, 0.0, 0.0, 30.0, 2.4, c(0xa8b0b8));
                        for j in 0..7 {
                            let (p, q) = (j as f32 / 7.0 * PI, (j + 1) as f32 / 7.0 * PI);
                            m.bar(&t, (p.cos() * 20.0, p.sin() * 5.0, 2.0 + p.sin() * 34.0), (q.cos() * 20.0, q.sin() * 5.0, 2.0 + q.sin() * 34.0), 7.0, c(0xe0402c), Mat::Plain);
                        }
                    }
                } else if lane && v.lod > 0 {
                    self.lane_clutter(m, b, y);
                }
                for j in 0..2 {
                    self.tre(m, b, 40 + j, x - 26.0 + j as f32 * 52.0, y + if lane { 0.0 } else { 78.0 }, 9.0);
                }
            }
            AK::Neon => {
                if lane {
                    self.lane_clutter(m, b, y);
                }
                // an arch of light to walk through
                if let Some(t) = self.seat(m, b, 60, x, y + if lane { 0.0 } else { 74.0 }, 60.0, 8.0, 46.0) {
                    let col = party(b.bx + b.by * 2);
                    for s in [-1.0, 1.0] {
                        m.b(&t, s * 26.0, 0.0, 0.0, 5.0, 5.0, 34.0, c(0x1c1428));
                        m.e(&t, s * 26.0, 2.8, 2.0, 2.0, 0.8, 30.0, col);
                    }
                    m.b(&t, 0.0, 0.0, 32.0, 57.0, 4.0, 14.0, c(0x1c1428));
                    if let Some(wl) = Wall::facing(m, &v, &t, 56.0, 2.4) {
                        wl.text(m, &v, one(&["OPEN", "HELLO", "VIP", "PARTY", "24H"], b.h(8)), 0.0, 34.5, 1.9, 0.4, col, true);
                    }
                }
                if wide {
                    self.beam(m, b, x - 34.0, y + 90.0, 1.0);
                    self.beam(m, b, x + 34.0, y + 90.0, -1.0);
                }
            }
            AK::Lantern => {
                let t = at(b.x, b.y, 2.0);
                let (lx, ly) = (x - b.x, y - b.y);
                for j in 0..if lane { 1 } else { 3 } {
                    let yy = ly + if lane { 0.0 } else { j as f32 * 50.0 - 46.0 };
                    let h = if lane { 128.0 } else { 50.0 };
                    if self.free(b.x + lx - h, b.y + yy, 4.0) && self.free(b.x + lx + h, b.y + yy, 4.0) {
                        for s in [-1.0, 1.0] {
                            m.b(&t, lx + s * h, yy, 0.0, 2.0, 2.0, 36.0, c(0x8a2a24));
                        }
                        lanterns(m, &v, &t, (lx - h, yy, 36.0), (lx + h, yy, 36.0), if v.lod == 0 { 5 } else { (h / 9.0) as i32 });
                    }
                }
                for j in 0..3 {
                    let (px, py) = if lane { (x - 90.0 + j as f32 * 90.0, y) } else { (x - 44.0 + j as f32 * 44.0, y + 104.0) };
                    if self.free(px, py, 17.0) {
                        stall(m, &at(px, py, 2.0), b.seed() + j * 5, v.t, v.lod);
                    }
                }
                self.blossom(m, b, 44, x + 34.0, y + if lane { 4.0 } else { -44.0 }, 11.0, c(0xf49ac0));
            }
            AK::Old => {
                if wide {
                    if self.free(x, y, 26.0) {
                        // the old well
                        let t = at(x, y, 2.0);
                        m.cyl(&t, 0.0, 0.0, 0.0, 13.0, 9.0, c(0xa89a80));
                        m.cyl(&t, 0.0, 0.0, 9.0, 10.0, 0.4, c(0x24404e));
                        for s in [-1.0, 1.0] {
                            m.b(&t, s * 11.0, 0.0, 8.0, 2.4, 2.4, 18.0, c(0x5a3c28));
                        }
                        gab(m, &t, 0.0, 0.0, 26.0, 32.0, 22.0, 9.0, snowy(c(TERRA[0])), c(0x5a3c28));
                    }
                    self.cafe(m, b, x, y + 58.0, 1);
                    self.tre(m, b, 40, x - 36.0, y - 40.0, 12.0);
                    self.tre(m, b, 41, x + 38.0, y - 38.0, 12.0);
                } else {
                    self.cafe(m, b, x, y - 8.0, 2);
                }
                if v.lod > 0 {
                    let t = at(b.x, b.y, 2.0);
                    bunting(m, &t, (x - b.x - 60.0, y - b.y, 34.0), (x - b.x + 60.0, y - b.y, 34.0), 15, v.t);
                }
            }
            AK::Campus => {
                m.ground(x - 11.0, y - 60.0, 22.0, b.y + W - y + 60.0, 2.3, c(0xc0b08c), true, 60.0);
                if self.free(x, y, 16.0) {
                    statue(m, &v, x, y, 1.1, c(0x6aa08a));
                }
                for j in 0..4 {
                    self.tre(m, b, 40 + j, x + [-34.0, 34.0][j as usize % 2], y + [-40.0, 60.0][j as usize / 2], 11.0);
                }
            }
            AK::Iron => {
                for j in 0..3 {
                    let (px, py) = (x - 40.0 + j as f32 * 40.0, y + if lane { 0.0 } else { 92.0 });
                    if self.free(px, py, 18.0) {
                        match (b.h(50 + j as u32) * 3.0) as i32 {
                            0 => barrels(m, px - 14.0, py, 4, b.seed() + j),
                            1 => m.cone(&at(px, py, 2.0), 0.0, 0.0, 0.0, 17.0, 3.0, 11.0, c(0x3a3430), Mat::Plain),
                            _ => {
                                for l in 0..3 {
                                    m.bar(&at(px, py, 2.0), (-18.0, l as f32 * 7.0 - 7.0, 4.0), (18.0, l as f32 * 7.0 - 7.0, 4.0), 6.0, c(0xa86a44), Mat::Plain);
                                }
                                m.bar(&at(px, py, 2.0), (-18.0, 0.0, 10.0), (18.0, 0.0, 10.0), 6.0, c(0xa86a44), Mat::Plain);
                            }
                        }
                    }
                }
            }
            AK::Docks => {
                for j in 0..3 {
                    let (px, py) = (x - 74.0 + j as f32 * 74.0, y + if lane { 2.0 } else { 100.0 });
                    if !lane && j != 1 {
                        continue;
                    }
                    if self.free(px, py, 26.0) {
                        if (j + b.bx) % 2 == 0 {
                            truck(m, &at(px, py, 2.0), party(b.seed() + j));
                        } else {
                            let t = at(px, py, 2.0);
                            for (a, e, z) in [(0.0, 0.0, 0.0), (13.0, 0.0, 0.0), (6.0, 1.0, 11.0), (-13.0, 1.0, 0.0)] {
                                crate_box(m, &t, a, e, z, 11.0, c(0xa8804c));
                            }
                        }
                    }
                }
            }
            AK::Brick => {
                let t = at(b.x, b.y, 2.0);
                if v.lod > 0 && self.free(x, y, 20.0) {
                    laundry(m, &v, &t, (x - b.x - 40.0, y - b.y, 30.0), (x - b.x + 40.0, y - b.y, 30.0), b.seed());
                }
                self.mural(m, b, x, y + 60.0, 3);
            }
            _ => {
                // a shared garden
                m.ground(x - 9.0, y - 20.0, 18.0, b.y + W - y + 20.0, 2.3, c(0xb0a488), true, 60.0);
                for j in 0..4 {
                    let col = pick(&[0x4a9a4c, 0xe08030, 0x6aa84a, 0xd8a030], b.h(30 + j as u32));
                    self.blossom(m, b, 40 + j, x + [-32.0, 32.0][j as usize % 2], y + [-34.0, 62.0][j as usize / 2], 11.0, col);
                }
                if self.free(x, y, 16.0) {
                    let t = at(x, y, 2.0);
                    m.cyl(&t, 0.0, 0.0, 0.0, 15.0, 3.0, c(0x9a8a70));
                    for (px, py, a) in round(6, 9.0) {
                        m.b(&t, px, py, 3.0, 5.0, 5.0, 4.0, party((a * 3.0) as i32));
                    }
                }
            }
        }
        if wide {
            for s in [-1.0, 1.0] {
                if self.free(x + s * 30.0, y + 132.0, 10.0) && v.lod > 0 {
                    bench(m, &at(x + s * 30.0, y + 132.0, 2.0), 0.0, 0.0);
                }
            }
            self.lamp_lot(m, x + 44.0, y + 136.0);
            self.person_at(m, x - 12.0, y + 122.0, b.seed(), 1.2);
        } else {
            self.person_at(m, x + 20.0, y + 6.0, b.seed(), b.h(7) * TAU);
        }
    }
    /// Bins, boxes and a cat in the lane behind the shops.
    fn lane_clutter(&mut self, m: &mut M, b: &Bk, y: f32) {
        for i in 0..4u32 {
            let px = b.x + 30.0 + i as f32 * 80.0 + b.h(50 + i) * 20.0;
            if !self.free(px, y, 12.0) {
                continue;
            }
            let t = at(px, y, 2.0);
            if b.h(60 + i) < 0.5 {
                dumpster(m, &t);
                m.b(&t, 16.0, 2.0, 0.0, 7.0, 7.0, 6.0, c(0x22252a));
            } else if self.lod > 0 {
                crate_box(m, &t, 0.0, 0.0, 0.0, 9.0, c(0xa8804c));
                crate_box(m, &t, 10.0, 1.0, 0.0, 8.0, c(0x98744a));
            }
        }
        if self.lod > 0 && self.free(b.x + 150.0, y + 8.0, 5.0) {
            let t = scl(&yaw(&at(b.x + 150.0 + (self.t * 0.3).sin() * 40.0, y + 9.0, 2.0), if (self.t * 0.3).cos() > 0.0 { 0.0 } else { PI }), 0.6);
            dog(m, &t, c(0x2a2a30), self.t);
        }
    }

    /// Corner shop and petrol pumps with a few houses behind.
    fn gas_corner(&mut self, m: &mut M, b: &Bk) {
        self.floor(m, b.x, b.y, W, lawn(m), true);
        for i in 0..3 {
            self.house(m, (b.bx, b.by, i), b.x + 58.0 + i as f32 * 108.0, b.y + 60.0, 102.0);
        }
        m.ground(b.x + 8.0, b.y + 132.0, W - 16.0, 192.0, 2.25, c(0x4a4e55), false, 60.0);
        self.gas_station(m, b.bx, b.by, b.x + W / 2.0 - 4.0, b.y + 186.0);
        for k in 0..6 {
            let x = b.x + 40.0 + k as f32 * 42.0;
            m.ground(x - 21.0, b.y + 264.0, 1.6, 44.0, 2.4, c(0xb8bcb4), false, 500.0);
            if b.h(10 + k as u32) < 0.55 && self.free(x, b.y + 286.0, 17.0) {
                car(m, x, b.y + 286.0, 2.4, FRAC_PI_2, pick(&[0xcc3333, 0x3366cc, 0xdddddd, 0xdd9933, 0x22aa66], b.h(20 + k as u32)), false);
            }
        }
        self.lamp_lot(m, b.x + 300.0, b.y + 270.0);
        self.person_at(m, b.x + 92.0, b.y + 222.0, b.seed(), 0.6);
    }

    // ---------- bought blocks ----------

    /// Signs and tape round a block that has just changed hands.
    fn sold(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        for (x, y) in [(52.0, 327.0), (282.0, 327.0), (166.0, 8.0)] {
            let (px, py) = (b.x + x, b.y + y);
            if !self.free(px, py, 12.0) {
                continue;
            }
            let t = at(px, py, 2.0);
            for s in [-9.0, 9.0] {
                m.b(&t, s, 0.0, 0.0, 1.8, 1.8, 24.0, c(0xf0ece2));
            }
            m.b(&t, 0.0, 0.0, 12.0, 24.0, 2.4, 13.0, c(0xf6f2e8));
            if let Some(wl) = Wall::facing(m, &v, &t, 24.0, 1.2) {
                wl.q(m, 0.0, 13.0, 21.0, 11.0, 0.2, c(0xd02c28), false);
                wl.text(m, &v, "SOLD", 0.0, 15.2, 1.3, 0.5, WHITE, false);
            }
        }
        for (x0, x1) in [(70.0, 150.0), (184.0, 264.0)] {
            if self.free(b.x + (x0 + x1) / 2.0, b.y + 328.0, 40.0) {
                fence(m, b.x + x0, b.y + 328.0, b.x + x1, b.y + 328.0, 9.0, FAC[0].c);
            }
        }
    }

    /// The old houses are gone: a level yard waiting for new buildings.
    fn cleared(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        let col = match biome() {
            1 => c(0x7c6a50),
            2 => c(0x8896a4),
            3 => c(0x4c5852),
            _ => c(0x5a5f64),
        };
        self.floor(m, b.x, b.y, W, frost(col, 0.4), true);
        // outlines of what stood here, tire marks, patches
        for k in 0..5u32 {
            let (x, y) = (b.x + 40.0 + b.h(k) * 200.0, b.y + 40.0 + b.h(10 + k) * 200.0);
            m.ground(x, y, 40.0 + b.h(20 + k) * 40.0, 30.0 + b.h(30 + k) * 40.0, 2.12 + k as f32 * 0.03, darken(col, 0.12 + 0.03 * k as f32), false, 60.0);
        }
        let ink = Color::new(0.02, 0.02, 0.03, 0.42);
        for k in 0..2u32 {
            let a0 = b.h(40 + k) * TAU;
            for w in [0.0, 13.0] {
                m.arc(b.x + 100.0 + b.h(42 + k) * 130.0, b.y + 100.0 + b.h(44 + k) * 130.0, 60.0 + w, 3.4, 2.4, ink, a0, 0.3, false);
            }
        }
        // hoardings round the edge, open at the gates
        let n = 8;
        let len = (W - 16.0) / n as f32;
        for side in 0..4 {
            for i in 0..n {
                if i == 3 || i == 4 && side % 2 == 0 {
                    continue;
                }
                let u = 8.0 + (i as f32 + 0.5) * len;
                let (x, y, a) = match side {
                    0 => (u, 6.0, 0.0),
                    1 => (W - 6.0, u, FRAC_PI_2),
                    2 => (u, W - 6.0, 0.0),
                    _ => (6.0, u, FRAC_PI_2),
                };
                if !self.free(b.x + x, b.y + y, 22.0) {
                    continue;
                }
                let t = yaw(&at(b.x + x, b.y + y, 2.0), a);
                m.b(&t, 0.0, 0.0, 0.0, 4.0, 7.0, 2.0, c(0x3a4048));
                if side == 2 {
                    // low barriers in front, so the yard stays in view
                    m.b(&t, 0.0, 0.0, 2.0, len - 2.0, 2.0, 7.0, if i % 2 == 0 { c(0xff7a28) } else { c(0xf4f4f0) });
                } else {
                    m.b(&t, 0.0, 0.0, 1.0, len - 1.0, 1.6, 15.0, if i % 2 == 0 { c(0x3a6a9a) } else { c(0x457aad) });
                    m.b(&t, 0.0, 0.0, 16.0, len, 2.4, 1.4, c(0xd8dce0));
                }
            }
        }
        for (i, (x, y)) in [(24.0, 26.0), (W - 24.0, 26.0)].into_iter().enumerate() {
            self.flood(m, b, 30 + i as i32, b.x + x, b.y + y, 58.0);
        }
        for k in 0..5u32 {
            let u = 40.0 + b.h(50 + k) * 250.0;
            let (x, y) = if k % 2 == 0 { (b.x + u, b.y + 24.0) } else { (b.x + if k == 1 { 24.0 } else { W - 24.0 }, b.y + u) };
            if !self.free(x, y, 16.0) {
                continue;
            }
            let t = at(x, y, 2.0);
            match k {
                0 => {
                    crate_box(m, &t, 0.0, 0.0, 0.0, 11.0, c(0xa8804c));
                    crate_box(m, &t, 12.0, 0.0, 0.0, 10.0, c(0x98744a));
                    crate_box(m, &t, 5.0, 0.0, 11.0, 9.0, c(0xb08a54));
                }
                1 => m.cone(&t, 0.0, 0.0, 0.0, 15.0, 3.0, 9.0, c(0xa89878), Mat::Plain),
                2 => {
                    for j in 0..3 {
                        m.b(&t, 0.0, j as f32 * 5.0 - 5.0, 0.0, 36.0, 4.4, 4.0, c(0xc85a30));
                    }
                }
                3 => barrels(m, x - 10.0, y, 3, b.seed()),
                _ => {
                    m.b(&t, 0.0, 0.0, 0.0, 14.0, 14.0, 20.0, c(0x3a7ac0));
                    m.b(&t, 0.0, 7.2, 1.0, 9.0, 0.6, 16.0, c(0xe8ecf0));
                }
            }
        }
        if v.lod > 0 {
            for k in 0..4 {
                let (x, y) = (b.x + 146.0 + (k % 2) as f32 * 42.0, b.y + if k < 2 { 10.0 } else { W - 10.0 });
                if self.free(x, y, 5.0) {
                    cone_mark(m, x, y);
                }
            }
        }
    }

    // ---------- the riverside ----------

    fn riverside(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        let (bx, by) = (b.bx, b.by);
        let r = bank(bx, by);
        let a = areas::area(bx, by).kind;
        let pave = frost(match a {
            AK::Old | AK::Villas => c(0xb09c78),
            AK::Neon => c(0x6a5a8a),
            AK::Iron | AK::Docks => c(0x6a7074),
            _ => c(0x8a8e92),
        }, 0.6);
        r.dry.fill(m, 2.3, pave, true, STEPS[self.lod as usize]);
        let stone = frost(c(0xc4b89e), 0.6);
        let wall = c(0x8a8070);
        for &(p, q, n) in &r.dry.edge {
            // coping, wall, and a lower quay to walk along by the water
            let o = |p: (f32, f32), d: f32| (p.0 + n.0 * d, p.1 + n.1 * d);
            let t = yaw(&at((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0, 0.0), (q.1 - p.1).atan2(q.0 - p.0));
            let len = (q.0 - p.0).hypot(q.1 - p.1);
            m.b(&t, 0.0, 0.0, 1.0, len + 1.0, 5.0, 2.4, stone);
            curtain(m, v.eye, o(p, 2.5), o(q, 2.5), -0.4, 1.0, n, wall);
            patch(m, [o(p, 2.0), o(q, 2.0), o(q, 13.0), o(p, 13.0)], -0.3, frost(c(0x9a907c), 0.6), false);
            curtain(m, v.eye, o(p, 13.0), o(q, 13.0), -9.0, -0.3, n, darken(wall, 0.25));
        }
        // bridges: parapets where the streets cross the water
        for &(p, q, n) in &r.rail {
            let t = yaw(&at((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0, 2.0), (q.1 - p.1).atan2(q.0 - p.0));
            let len = (q.0 - p.0).hypot(q.1 - p.1);
            m.b(&t, 0.0, 0.0, 0.0, len, 3.0, 2.0, stone);
            m.b(&t, 0.0, 0.0, 8.0, len, 2.0, 1.6, stone);
            let k = (len / 10.0).max(1.0) as i32;
            for j in 0..=k {
                let big = j == 0 || j == k;
                let px = -len / 2.0 + j as f32 * len / k as f32;
                m.b(&t, px, 0.0, 2.0, if big { 4.4 } else { 1.6 }, if big { 4.4 } else { 1.6 }, if big { 10.0 } else { 6.0 }, stone);
                if big && m.night > 0.05 {
                    m.e(&t, px, 0.0, 12.0, 3.4, 3.4, 3.4, c(0xffe2a4));
                }
            }
            curtain(m, v.eye, p, q, -9.0, 2.0, n, darken(stone, 0.2));
        }
        // along the promenade: lamps, trees, benches, anglers
        for (i, &(x, y, nx, ny)) in r.spots.iter().enumerate() {
            let i = i as i32;
            let o = |d: f32| (x - nx * d, y - ny * d);
            let (lx, ly) = o(12.0);
            let turn = (-nx).atan2(ny);
            if i % 3 == 0 {
                self.lamp_lot(m, lx, ly);
            } else if self.free(lx, ly, 10.0) && v.lod > 0 {
                bench(m, &yaw(&at(lx, ly, 2.0), turn), 0.0, 0.0);
                if hsh(b.seed(), i, 71) < 0.4 {
                    self.sitter(m, lx, ly, b.seed() + i, turn + FRAC_PI_2);
                }
            }
            let (tx, ty) = o(34.0);
            if r.inside(tx, ty, 14.0) {
                self.blossom(m, b, 40 + i, tx, ty, 11.0 + hsh(b.seed(), i, 72) * 3.0, pick(&[0x4a9a4c, 0x5aa850, 0xf0a0c0, 0x4a9a4c], hsh(b.seed(), i, 73)));
            }
            // somebody fishing off the lower quay
            if v.lod > 0 && hsh(b.seed(), i, 74) < 0.35 {
                let (fx, fy) = (x + nx * 8.0, y + ny * 8.0);
                let t = scl(&yaw(&at(fx, fy, -0.3), ny.atan2(nx)), 0.56);
                mini(m, &v, &t, b.seed() + i * 7, 0.0, 1.2);
                m.bar(&t, (10.0, 9.0, 20.0), (44.0, 9.0, 40.0), 1.0, c(0x6a4a2a), Mat::Plain);
                m.bar(&t, (44.0, 9.0, 40.0), (50.0, 9.0, -4.0), 0.4, c(0xe8e8e8), Mat::Plain);
            }
            // houseboats tied up here and there
            if i % 4 == 1 && areas::water(x + nx * 34.0, y + ny * 34.0) > 20.0 && r.inside(x + nx * 26.0, y + ny * 26.0, 34.0) {
                let (hx, hy) = (x + nx * 27.0, y + ny * 27.0);
                let bob = (v.t * 0.8 + i as f32).sin() * 0.4;
                houseboat(m, &v, &yaw(&at(hx, hy, -3.4 + bob), turn), b.seed() + i);
            }
        }
        // further back: lawns with winding edges, and life on the paving round them
        r.green.fill(m, 2.42, lawn(m), true, STEPS[self.lod as usize]);
        if v.lod > 0 {
            for &(p, q, _) in &r.green.edge {
                let t = yaw(&at((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0, 2.0), (q.1 - p.1).atan2(q.0 - p.0));
                m.b(&t, 0.0, 0.0, 0.0, (q.0 - p.0).hypot(q.1 - p.1) + 1.0, 3.0, 2.0, stone);
            }
        }
        let (hx, hy, big) = r.heart;
        let big = big > 34.0 && self.free(hx, hy, 30.0);
        if big {
            match (b.h(299) * 4.0) as i32 {
                0 => {
                    // tea pavilion
                    if let Some(t) = self.seat(m, b, 58, hx, hy, 50.0, 50.0, 44.0) {
                        m.cyl(&t, 0.0, 0.0, 0.0, 27.0, 4.0, stone);
                        for (x, y, _) in round(6, 21.0) {
                            m.b(&t, x, y, 4.0, 2.6, 2.6, 20.0, WHITE);
                        }
                        let col = [c(0x3a8a7a), c(0xc8504a), c(0x4a6ab0)][b.seed().rem_euclid(3) as usize];
                        m.cone(&t, 0.0, 0.0, 24.0, 28.0, 3.0, 13.0, snowy(col), Mat::Plain);
                        m.ball(&t, 0.0, 0.0, 39.0, 3.0, c(0xe8c050), Mat::Plain);
                    }
                }
                1 => statue(m, &v, hx, hy, 1.4, pick(&[0x6aa08a, 0x8a7a5a, 0xc8ccd0], b.h(298))),
                2 => fountain(m, &v, hx, hy, 0.8),
                _ => {
                    // a very large friendly duck
                    let t = scl(&yaw(&at(hx, hy, 2.0), 0.7), 2.2);
                    let col = c(0xf8d040);
                    m.s(&t, 0.0, 0.0, 0.0, 20.0, 13.0, 9.0, col);
                    m.s(&t, -9.0, 0.0, 6.0, 5.0, 8.0, 5.0, col);
                    m.s(&t, 6.0, 0.0, 9.0, 10.0, 10.0, 9.0, col);
                    m.b(&t, 12.4, 0.0, 11.0, 4.0, 5.0, 2.0, c(0xf08030));
                    for s in [-1.0, 1.0] {
                        m.b(&t, 9.4, s * 4.0, 14.0, 2.0, 2.4, 2.4, c(0x1a1c20));
                        m.s(&t, -1.0, s * 7.0, 3.0, 11.0, 2.0, 5.0, darken(col, 0.1));
                    }
                }
            }
        }
        for i in 0..26u32 {
            let (x, y) = (r.x + 18.0 + b.h(300 + i) * (EDGE - 36.0), r.y + 18.0 + b.h(330 + i) * (EDGE - 36.0));
            let (g, w) = (green_f(b.bx, b.by, x, y), areas::water(x, y));
            if big && (x - hx).hypot(y - hy) < 48.0 || w > -58.0 {
                continue;
            }
            if g > 6.0 {
                match i % 8 {
                    7 if v.lod > 0 && self.free(x, y, 12.0) => {
                        m.b(&yaw(&at(x, y, 2.42), b.h(i)), 0.0, 0.0, 0.0, 24.0, 17.0, 0.7, party(i as i32));
                        self.sitter(m, x - 6.0, y, b.seed() + i as i32, 0.4);
                    }
                    6 => {
                        for (px, py, q) in round(5, 6.0) {
                            m.b(&at(x + px, y + py, 2.4), 0.0, 0.0, 0.0, 5.0, 5.0, 4.0, snowy(party((q * 3.0) as i32 + i as i32)));
                        }
                    }
                    _ => {
                        let r = 11.0 + b.h(360 + i) * 4.0;
                        match a {
                            AK::Neon if i % 2 == 0 => {
                                if self.stand((bx, by, 60 + i as i32), x, y, 16.0, 14.0, r * 3.4).is_some_and(|s| s > 0.6) {
                                    palm(m, x, y, r, i as f32);
                                }
                            }
                            _ => self.blossom(m, b, 60 + i as i32, x, y, r, pick(&[0x4a9a4c, 0x3c8a44, 0x5aa850, 0xe09a40], b.h(390 + i))),
                        }
                    }
                }
            } else if g < -26.0 && i % 2 == 0 && w < -74.0 && self.free(x, y, 28.0) {
                match (b.h(420 + i) * 4.0) as i32 {
                    0 | 1 => self.cafe(m, b, x, y, i as i32 % 4),
                    2 => stall(m, &at(x, y, 2.0), b.seed() + i as i32, v.t, v.lod),
                    _ if v.lod > 0 => {
                        for q in 0..3 {
                            bike(m, &yaw(&at(x - 14.0 + q as f32 * 13.0, y, 2.0), 1.4), party(q + i as i32));
                        }
                    }
                    _ => {}
                }
            }
        }        // small boats going up and down between the bridges
        if biome() != 2 {
            for (i, run) in r.runs.iter().enumerate() {
                let span = run.len() as f32 - 1.0;
                let p = v.t * 9.0 / 12.0 / span + hsh(b.seed(), i as i32, 75);
                let (u, back) = (p.fract() * 2.0, p.fract() > 0.5);
                let u = if back { 2.0 - u } else { u } * span;
                let k = (u as usize).min(run.len() - 2);
                let (p0, p1) = (run[k], run[k + 1]);
                let f = u - k as f32;
                let (x, y) = (p0.0 + (p1.0 - p0.0) * f, p0.1 + (p1.1 - p0.1) * f);
                let a = (p1.1 - p0.1).atan2(p1.0 - p0.0) + if back { PI } else { 0.0 };
                let t = yaw(&at(x, y, -3.4 + (v.t * 1.4).sin() * 0.4), a);
                rowboat(m, &t, party(b.seed() + i as i32), v.lod);
                if v.lod > 0 {
                    let q = scl(&mv(&t, -4.0, 0.0, -2.0), 0.56);
                    mini(m, &v, &q, b.seed() + i as i32 * 3, 0.0, 1.0 + (v.t * 2.0).sin() * 0.5);
                    for s in [-1.0, 1.0] {
                        let q = yaw(&mv(&t, 0.0, s * 6.0, 5.0), s * (0.3 + (v.t * 2.0).sin() * 0.5));
                        m.bar(&q, (0.0, 0.0, 0.0), (0.0, s * 13.0, -3.6), 1.2, c(0xc8a070), Mat::Plain);
                    }
                }
            }
        }
        if (bx, by) == HANG {
            self.hanging_bridge(m, b);
        }
    }

    /// The big suspension bridge that carries the main street over the river.
    fn hanging_bridge(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        let y = b.by as f32 * ROAD;
        let Some(cx) = (0..80).map(|i| b.bx as f32 * ROAD + i as f32 * 5.0).max_by(|p, q| areas::water(*p, y).total_cmp(&areas::water(*q, y))) else { return };
        let red = c(0xd84a30);
        let (half, top) = (66.0, 88.0);
        for (i, s) in [-1.0, 1.0].into_iter().enumerate() {
            let x = cx + s * half;
            if let Some(t) = self.seat(m, b, 80 + i as i32, x, y, 12.0, 82.0, top) {
                for e in [-37.0, 37.0] {
                    m.b(&t, 0.0, e, -8.0, 10.0, 7.0, top + 8.0, red);
                    m.b(&t, 0.0, e, top, 12.0, 9.0, 4.0, lighten(red, 0.15));
                    m.e(&t, 0.0, e, top + 4.0, 3.0, 3.0, 3.0, if blink(v.t, 0.6, 0.0) { c(0xff4030) } else { c(0x601818) });
                }
                for z in [48.0, 74.0] {
                    m.b(&t, 0.0, 0.0, z, 7.0, 68.0, 7.0, red);
                }
                if i == 0 && self.sink.get(&(b.bx, b.by, 80)).is_none_or(|k| *k > 0.8) {
                    // cables and hangers
                    let n = 12;
                    let z = |u: f32| 12.0 + (top - 12.0) * (u * u);
                    for e in [-37.0, 37.0] {
                        let o = at(cx, y, 2.0);
                        for j in 0..n {
                            let (p, q) = (j as f32 / n as f32 * 2.0 - 1.0, (j + 1) as f32 / n as f32 * 2.0 - 1.0);
                            m.bar(&o, (p * half, e, z(p)), (q * half, e, z(q)), 2.2, red, Mat::Plain);
                            if j > 0 {
                                m.b(&o, p * half, e, 0.0, 0.9, 0.9, z(p), c(0xe8a090));
                            }
                        }
                        for s in [-1.0, 1.0] {
                            m.bar(&o, (s * half, e, top), (s * (half + 74.0), e, 1.0), 2.2, red, Mat::Plain);
                        }
                    }
                }
            }
        }
    }

    // ---------- places bigger than a block ----------

    /// Does this spot fall in the block being drawn? Big places are drawn piece by piece that way.
    fn mine(&self, b: &Bk, x: f32, y: f32) -> bool {
        areas::block_at(x, y) == (b.bx, b.by)
    }
    /// Ground over the block, running on across the edges it shares with the rest of the place.
    fn wide_floor(&self, m: &mut M, b: &Bk, col: Color, studs: bool) {
        let r = reach(b);
        m.ground(r.x, r.y, r.w, r.h, 2.0, col, studs, STEPS[self.lod as usize]);
    }

    fn central_park(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.wide_floor(m, b, lawn(m), true);
        let (x0, y0) = (6800.0, 5200.0);
        let lake = lake_of(b);
        let (wc, _) = pool_col(m);
        let wc = if biome() == 2 { wc } else { mix(wc, c(0x2a6a9a), 0.55) };
        for r in &lake.full {
            patch(m, [(r.x, r.y), (r.x + r.w, r.y), (r.x + r.w, r.y + r.h), (r.x, r.y + r.h)], 2.4, wc, false);
        }
        for p in &lake.part {
            patch(m, *p, 2.4, wc, false);
        }
        for (i, &(p, q, _)) in lake.edge.iter().enumerate() {
            let t = yaw(&at((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0, 2.0), (q.1 - p.1).atan2(q.0 - p.0));
            m.b(&t, 0.0, 0.0, 0.0, (q.0 - p.0).hypot(q.1 - p.1) + 2.0, 6.0, 1.2 + (i % 3) as f32 * 0.8, frost(c(0xa8a08c), 0.6));
        }
        // the path: a long winding loop, and two ways across
        let sand = frost(c(0xc4ae84), 0.5);
        let n = 72;
        for i in 0..n {
            let (p, q) = (loop_at(i as f32 / n as f32), loop_at((i + 1) as f32 / n as f32));
            if self.mine(b, (p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0) {
                path(m, p, q, 17.0, 2.25 + (i % 2) as f32 * 0.04, sand);
            }
        }
        for (p, q) in [((6834.0, 5234.0), loop_at(0.625)), ((7966.0, 5234.0), loop_at(0.875)), ((6834.0, 5966.0), loop_at(0.375)), ((7966.0, 5966.0), loop_at(0.125)), ((7400.0, 5234.0), loop_at(0.75)), ((7300.0, 5966.0), loop_at(0.27))] {
            let k = 6;
            for i in 0..k {
                let f = |u: f32| (p.0 + (q.0 - p.0) * u + (u * PI * 2.0).sin() * 10.0, p.1 + (q.1 - p.1) * u);
                let (a, e) = (f(i as f32 / k as f32), f((i + 1) as f32 / k as f32));
                if self.mine(b, (a.0 + e.0) / 2.0, (a.1 + e.1) / 2.0) {
                    path(m, a, e, 15.0, 2.17 + (i % 2) as f32 * 0.04, sand);
                }
            }
        }
        // bandstand
        let (px, py) = (x0 + 250.0, y0 + 300.0);
        if self.mine(b, px, py) {
            if let Some(t) = self.seat(m, b, 100, px, py, 90.0, 84.0, 52.0) {
                m.cyl(&t, 0.0, 0.0, 0.0, 44.0, 6.0, c(0xe8e0d0));
                for (x, y, _) in round(8, 36.0) {
                    m.b(&t, x, y, 6.0, 3.0, 3.0, 26.0, WHITE);
                }
                m.cone(&t, 0.0, 0.0, 32.0, 45.0, 9.0, 14.0, snowy(c(0xc8443a)), Mat::Plain);
                m.cone(&t, 0.0, 0.0, 46.0, 11.0, 2.0, 9.0, c(0xe8c050), Mat::Plain);
                for (x, y, a) in round(12, 43.0) {
                    m.e(&t, x, y, 30.0, 2.4, 2.4, 2.4, if ((a * 6.0 + v.t * 2.0) as i32) % 2 == 0 { c(0xffe890) } else { c(0xff9a50) });
                }
            }
            for i in 0..6 {
                let a = 0.3 + i as f32 * 0.5;
                self.person_at(m, px + a.cos() * 66.0, py + a.sin() * 66.0, i * 3 + 9, a + PI);
            }
        }
        // rider on a horse, in bronze
        let (px, py) = (7842.0, 5700.0);
        if self.mine(b, px, py) && self.free(px, py, 24.0) {
            statue(m, &v, px, py, 2.0, c(0x5a9a84));
            for (x, y, a) in round(14, 44.0) {
                m.b(&at(px + x, py + y, 2.0), 0.0, 0.0, 0.0, 12.0, 12.0, 4.0, snowy(party((a * 5.0) as i32)));
            }
        }
        // red bridge over the narrow part of the lake
        let (px, py) = (7600.0, 5560.0);
        if self.mine(b, px + 1.0, py + 1.0) && self.free(px, py, 40.0) {
            let t = yaw(&at(px, py, 2.0), 1.25);
            for j in 0..15 {
                let u = (j as f32 + 0.5) / 15.0;
                let z = (u * PI).sin() * 15.0;
                m.b(&t, (u - 0.5) * 220.0, 0.0, z, 15.4, 20.0, 2.6, c(0xb8885a));
                for s in [-10.0, 10.0] {
                    m.b(&t, (u - 0.5) * 220.0, s, z + 2.6, 1.8, 1.8, 7.0, c(0xf0ece0));
                    m.b(&t, (u - 0.5) * 220.0, s, z + 8.6, 15.4, 1.4, 1.4, c(0xf0ece0));
                }
            }
        }
        // rowing boats and ducks
        for i in 0..5 {
            let a = v.t * 0.06 + i as f32 * 1.3;
            let (px, py) = (7330.0 + a.cos() * (55.0 + i as f32 * 22.0), 5600.0 + a.sin() * (28.0 + i as f32 * 12.0));
            if self.mine(b, px, py) && biome() != 2 {
                let t = yaw(&at(px, py, 2.0), (a.cos() * 0.5).atan2(-a.sin()));
                if i < 3 {
                    rowboat(m, &t, party(i), v.lod);
                    if v.lod > 0 {
                        mini(m, &v, &scl(&mv(&t, -4.0, 0.0, -2.0), 0.56), i * 7, 0.0, 1.1);
                    }
                } else if v.lod > 0 {
                    for j in 0..4 {
                        let q = mv(&t, -(j as f32) * 8.0, (j % 2) as f32 * 3.0, 0.4);
                        let k = if j == 0 { 1.0 } else { 0.6 };
                        m.b(&q, 0.0, 0.0, 0.0, 6.0 * k, 4.0 * k, 3.0 * k, if j == 0 { c(0x8a6a4a) } else { c(0xe8d060) });
                        m.b(&q, 3.0 * k, 0.0, 2.4 * k, 2.6 * k, 2.6 * k, 2.8 * k, if j == 0 { c(0x2a7a4a) } else { c(0xe8d060) });
                    }
                }
            }
        }
        // the parade: a marching band round the loop
        if v.lod > 0 {
            for i in 0..14 {
                let u = (v.t * 0.0045 + 0.05 - (i / 2) as f32 * 0.0088).rem_euclid(1.0);
                let (p, q) = (loop_at(u), loop_at((u + 0.004).fract()));
                let a = (q.1 - p.1).atan2(q.0 - p.0);
                let s = if i % 2 == 0 { 5.0 } else { -5.0 };
                let (px, py) = (p.0 - a.sin() * s, p.1 + a.cos() * s);
                if self.mine(b, px, py) && self.free(px, py, 6.0) {
                    let t = scl(&yaw(&at(px, py, 2.3), a), 0.58);
                    doll(m, &v, &t, c(0xc82a30), c(0xf0f0ea), c(SKINS[i as usize % 4]), c(0xc82a30), (v.t * 7.0).sin() * 0.7, 1.1);
                    m.b(&t, 0.0, 0.0, 36.0, 7.0, 7.0, 7.0, c(0xc82a30));
                    m.b(&t, 3.4, 0.0, 41.0, 1.6, 1.6, 7.0, c(0xffe070));
                    match i % 3 {
                        0 => m.cyl(&t, 9.0, 0.0, 14.0, 6.0, 8.0, c(0xf0f0f0)),
                        1 => m.bar(&t, (8.0, 6.0, 24.0), (20.0, 6.0, 26.0), 3.4, c(0xf0c040), Mat::Plain),
                        _ => {}
                    }
                }
            }
        }
        // trees, benches, picnics
        for i in 0..if v.lod == 0 { 26 } else { 32 } {
            let (px, py) = (b.bx as f32 * ROAD + 14.0 + b.h(400 + i) * 372.0, b.by as f32 * ROAD + 14.0 + b.h(440 + i) * 372.0);
            if !reach(b).contains(vec2(px - 8.0, py - 8.0)) || !reach(b).contains(vec2(px + 8.0, py + 8.0)) || lake_f(px, py) > -20.0 || (px - 7050.0).hypot(py - 5500.0) < 84.0 || (px - 7842.0).hypot(py - 5700.0) < 62.0 {
                continue;
            }
            let near = (0..n).any(|j| { let p = loop_at(j as f32 / n as f32); (p.0 - px).hypot(p.1 - py) < 21.0 });
            if near {
                continue;
            }
            if i % 9 == 8 {
                if v.lod > 0 && self.free(px, py, 14.0) {
                    m.b(&yaw(&at(px, py, 2.0), b.h(i)), 0.0, 0.0, 0.0, 26.0, 18.0, 0.7, party(i as i32));
                    m.b(&at(px, py, 2.7), 0.0, 0.0, 0.0, 7.0, 5.0, 4.0, c(0xa8783c));
                    self.sitter(m, px - 9.0, py, b.seed() + i as i32, 0.4);
                    self.sitter(m, px + 9.0, py + 3.0, b.seed() + i as i32 + 50, 2.8);
                }
                continue;
            }
            let col = pick(&[0x4a9a4c, 0x3c8a44, 0xe08a38, 0xf0a0c0, 0x5aa850, 0xd86a38], b.h(480 + i));
            self.blossom(m, b, 200 + i as i32, px, py, 11.0 + b.h(520 + i) * 5.0, col);
        }
        for i in 0..10 {
            let p = loop_at(i as f32 / 10.0 + 0.03);
            let q = loop_at(i as f32 / 10.0 + 0.04);
            let a = (q.1 - p.1).atan2(q.0 - p.0);
            let (px, py) = (p.0 + a.sin() * 18.0, p.1 - a.cos() * 18.0);
            if self.mine(b, px, py) {
                if i % 2 == 0 { self.lamp_lot(m, px, py) } else if self.free(px, py, 10.0) { bench(m, &yaw(&at(px, py, 2.0), a), 0.0, 0.0) }
            }
        }
        // ice cream van at the south gate
        if self.mine(b, 7300.0, 5930.0) && self.free(7352.0, 5930.0, 26.0) {
            let t = at(7352.0, 5930.0, 2.0);
            truck(m, &t, c(0xf8d8e0));
            m.cone(&t, -8.0, 0.0, 26.0, 1.0, 5.0, 10.0, c(0xd8a050), Mat::Plain);
            m.ball(&t, -8.0, 0.0, 39.0, 6.0, c(0xfff0f0), Mat::Plain);
            for i in 0..3 {
                self.person_at(m, 7340.0 - i as f32 * 14.0, 5948.0, i * 5 + 70, 0.0);
            }
        }
    }

    fn stadium(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.wide_floor(m, b, frost(c(0x6c7278), 0.45), true);
        let (cx, cy) = (4400.0, 7200.0);
        let grass = if biome() == 2 { c(0xb8d0c0) } else { c(0x3f9a4c) };
        // mown stripes, cut at the block edges
        let r = reach(b);
        for i in 0..12 {
            let (a, e) = ((cx - 150.0 + i as f32 * 25.0).max(r.x), (cx - 125.0 + i as f32 * 25.0).min(r.x + r.w));
            let (p, q) = ((cy - 100.0f32).max(r.y), (cy + 100.0f32).min(r.y + r.h));
            if e > a && q > p {
                m.ground(a, p, e - a, q - p, 2.3, if i % 2 == 0 { grass } else { lighten(grass, 0.08) }, false, 60.0);
            }
        }
        if (b.bx, b.by) == (10, 17) {
            let ln = Color::new(1.0, 1.0, 1.0, 0.85 - m.night * 0.3);
            m.frame(cx - 138.0, cy - 88.0, 276.0, 176.0, 2.0, 2.6, ln);
            m.line((cx, cy - 88.0), (cx, cy + 88.0), 2.0, 2.6, ln);
            m.ring(cx, cy, 30.0, 2.0, 2.6, ln);
            for s in [-1.0, 1.0] {
                m.frame(cx + s * 116.0 - 22.0, cy - 42.0, 44.0, 84.0, 2.0, 2.6, ln);
            }
        }
        for s in [-1.0, 1.0] {
            let (px, py) = (cx + s * 140.0, cy - 1.0);
            if self.mine(b, px, py) {
                let t = at(px, cy, 2.0);
                for d in [-14.0, 14.0] {
                    m.b(&t, 0.0, d, 0.0, 2.0, 2.0, 15.0, WHITE);
                }
                m.b(&t, 0.0, 0.0, 14.0, 2.0, 30.0, 2.0, WHITE);
                m.b(&t, s * 7.0, 0.0, 0.0, 0.6, 29.0, 13.0, Color::new(1.0, 1.0, 1.0, 0.3));
            }
        }
        // the bowl: sections round a rounded rectangle, low on the camera side
        let n = 36;
        let home = c(0xd83a3a);
        let away = c(0x3a6ad0);
        for i in 0..n {
            let a = (i as f32 + 0.5) / n as f32 * TAU;
            let (ca, sa) = (a.cos(), a.sin());
            let p = 0.55f32;
            let f = |h: f32, k: f32| (h * ca.signum() * ca.abs().powf(p) + k * ca, h * 0.62 * sa.signum() * sa.abs().powf(p) + k * sa);
            let (ix, iy) = f(168.0, 0.0);
            let nx = ix / (168.0f32 * 168.0);
            let ny = iy / (108.0f32 * 108.0);
            let ang = ny.atan2(nx);
            let (x, y) = (cx + ix * 1.02, cy + iy * 1.08);
            if !self.mine(b, x, y) {
                continue;
            }
            let south = sa > 0.45;
            let rows = if south { 3 } else { 6 };
            let step = if south { 5.0 } else { 9.0 };
            let Some(t) = self.seat(m, b, 100 + i, x + ang.cos() * 34.0, y + ang.sin() * 34.0, 60.0, 60.0, rows as f32 * step + if south { 4.0 } else { 26.0 }) else { continue };
            let t = yaw(&mv(&t, -ang.cos() * 34.0, -ang.sin() * 34.0, 0.0), ang);
            let w = 44.0;
            let col = if ca < 0.0 { home } else { away };
            for r in 0..rows {
                let d = 12.0;
                let ww = w + r as f32 * 5.0;
                m.b(&t, 6.0 + r as f32 * d, 0.0, 0.0, d, ww, (r + 1) as f32 * step, if r % 2 == 0 { col } else { lighten(col, 0.16) });
                if v.lod > 0 {
                    // the crowd, jumping in waves
                    let wave = ((v.t * 1.6 - i as f32 * 0.35).sin() - 0.6).max(0.0) * 8.0;
                    for q in 0..5 {
                        if hsh(i * 7 + r, q, 6) < 0.75 {
                            m.b(&t, 7.0 + r as f32 * d, (q as f32 - 2.0) * ww / 5.4, (r + 1) as f32 * step + wave + (i % 2) as f32 * 0.3, 4.4, 5.4, 6.4, party((hsh(i + r, q, 7) * 6.0) as i32));
                        }
                    }
                }
            }
            if !south {
                // back wall and a roof reaching over the seats
                let (bx, h) = (6.0 + rows as f32 * 12.0, rows as f32 * step + 22.0);
                m.b(&t, bx, 0.0, 0.0, 7.0, w + 36.0, h, c(0xd8dce0));
                m.b(&t, bx - 18.0, 0.0, h + (i % 6) as f32 * 0.3, 44.0, w + 32.0, 3.0, snowy(if i % 2 == 0 { c(0xa8b0b8) } else { mix(c(0xa8b0b8), col, 0.55) }));
                m.e(&t, bx - 40.0, 0.0, h - 0.6, 1.6, w + 20.0, 2.0, c(0xfff8dc));
            }
        }
        for (i, (sx, sy)) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)].into_iter().enumerate() {
            let (x, y) = (cx + sx * 292.0, cy + sy * 206.0);
            if self.mine(b, x, y) {
                self.flood(m, b, 150 + i as i32, x, y, 128.0);
            }
        }
        // scoreboard
        if self.mine(b, cx - 1.0, cy - 236.0) {
            if let Some(t) = self.seat(m, b, 160, cx, cy - 236.0, 130.0, 14.0, 128.0) {
                for s in [-46.0, 46.0] {
                    m.b(&t, s, 0.0, 0.0, 6.0, 6.0, 86.0, c(0x5a626c));
                }
                m.b(&t, 0.0, 0.0, 84.0, 128.0, 8.0, 42.0, c(0x14181e));
                if let Some(wl) = Wall::facing(m, &v, &t, 128.0, 4.2) {
                    let s = format!("HOME {}-{} AWAY", 1 + (v.t / 60.0) as i32 % 3, (v.t / 95.0) as i32 % 3);
                    wl.text(m, &v, &s, 0.0, 110.0, 2.0, 0.4, c(0xffd84a), true);
                    wl.text(m, &v, one(&["GOAL!", "GO REDS", "GO BLUES", "NOISE!"], (v.t * 0.1).fract()), 0.0, 90.0, 3.0, 0.4, c(0x7affb0), true);
                }
            }
        }
        // the match
        if v.lod > 0 {
            let ball = (cx + (v.t * 0.31).sin() * 110.0, cy + (v.t * 0.47).cos() * 64.0);
            for k in 0..14 {
                let (hx, hy) = (((k % 7) as f32 - 3.0) * 40.0 + if k < 7 { -14.0 } else { 14.0 }, (hsh(k, 3, 9) - 0.5) * 150.0);
                let u = 0.45 * hsh(k, 4, 9) + 0.15;
                let wob = (v.t * 0.7 + k as f32).sin() * 12.0;
                let (x, y) = (cx + hx + (ball.0 - cx - hx) * u + wob, cy + hy + (ball.1 - cy - hy) * u);
                if self.mine(b, x, y) {
                    let a = (ball.1 - y).atan2(ball.0 - x);
                    doll(m, &v, &scl(&yaw(&at(x, y, 2.3), a), 0.56), if k < 7 { home } else { away }, WHITE, c(SKINS[k as usize % 4]), c(0x2a1c14), (v.t * 9.0 + k as f32).sin() * 0.9, 0.4);
                }
            }
            if self.mine(b, ball.0, ball.1) {
                m.ball(&at(ball.0, ball.1, 2.3), 0.0, 0.0, 3.0 + (v.t * 4.0).sin().abs() * 5.0, 2.8, WHITE, Mat::Plain);
            }
        }
        // coloured carpets of paving from the four corners, and full car parks along the top
        for (i, (sx, sy)) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)].into_iter().enumerate() {
            let col = frost(mix(c(0x6c7278), if i % 2 == 0 { home } else { away }, 0.5), 0.5);
            for j in 0..9 {
                let f = |k: f32| (cx + sx * (352.0 - k * 15.0), cy + sy * (300.0 - k * 13.0));
                let (p, q) = (f(j as f32), f(j as f32 + 1.0));
                if self.mine(b, (p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0) {
                    path(m, p, q, 42.0, 2.25, if j % 2 == 0 { col } else { lighten(col, 0.1) });
                }
            }
        }
        for i in 0..24 {
            let (x, y) = (cx - 300.0 + (i % 12) as f32 * 26.0 + if i % 12 > 5 { 314.0 } else { 0.0 }, 6884.0 + (i / 12) as f32 * 46.0);
            if self.mine(b, x, y) {
                m.ground(x - 13.0, y - 19.0, 1.6, 38.0, 2.4, c(0xc8ccc8), false, 500.0);
                if hsh(i, 5, 52) < 0.8 && self.free(x, y, 17.0) {
                    car(m, x, y, 2.4, FRAC_PI_2, pick(&[0xcc3333, 0x3366cc, 0xdddddd, 0xdd9933, 0x22aa66, 0x444a52], hsh(i, 6, 52)), false);
                }
            }
        }
        for i in 0..22 {
            // fans on their way in
            let (x, y) = (cx + (hsh(i, 7, 52) - 0.5) * 620.0, 7440.0 + hsh(i, 8, 52) * 62.0);
            if v.lod > 0 && self.mine(b, x, y) && self.free(x, y, 6.0) {
                let q = scl(&yaw(&at(x, y, 2.0), (cy - y).atan2(cx - x) + hsh(i, 9, 52) - 0.5), 0.56);
                let shirt = if x < cx { home } else { away };
                doll(m, &v, &q, shirt, c(0x2a2e3a), c(SKINS[i as usize % 4]), c(0x2a1c14), 0.0, if i % 3 == 0 { 2.6 } else { 0.0 });
                m.b(&q, 0.0, 0.0, 24.0, 7.4, 9.0, 3.4, WHITE);
            }
        }
        // outside: buses, ticket huts, flags, trees, fans queueing
        for i in 0..6 {
            let (x, y) = (cx - 260.0 + i as f32 * 104.0, 7530.0);
            if self.mine(b, x, y) && self.free(x, y, 38.0) {
                match i {
                    1 | 4 => bus(m, &at(x, y, 2.0), if i == 1 { home } else { away }, WHITE),
                    2 | 3 => {
                        let t = at(x, y - 20.0, 2.0);
                        m.b(&t, 0.0, 0.0, 0.0, 34.0, 20.0, 20.0, c(0xf0ece2));
                        m.e(&t, 0.0, 10.4, 8.0, 24.0, 0.8, 8.0, c(0xffe2a4));
                        m.b(&t, 0.0, 0.0, 20.0, 40.0, 26.0, 2.4, home);
                        if let Some(wl) = Wall::facing(m, &v, &t, 40.0, 13.2) {
                            wl.text(m, &v, "TICKETS", 0.0, 21.0, 1.1, 0.5, WHITE, true);
                        }
                        for k in 0..4 {
                            self.person_at(m, x - 6.0 + k as f32 * 3.0, y + 4.0 + k as f32 * 9.0, i * 9 + k, -FRAC_PI_2);
                        }
                    }
                    _ => stall(m, &at(x, y, 2.0), i, v.t, v.lod),
                }
            }
        }
        for i in 0..8 {
            let (x, y) = (cx + if i % 2 == 0 { -346.0 } else { 346.0 }, 6880.0 + (i / 2) as f32 * 190.0);
            if self.mine(b, x, y) {
                if i % 4 < 2 {
                    self.tre(m, b, 40 + i, x, y, 13.0);
                } else if self.free(x, y, 14.0) {
                    flag(m, &at(x, y, 2.0), 0.0, 0.0, 0.0, 56.0, if i % 2 == 0 { home } else { away }, v.t);
                }
            }
        }
        for i in 0..12 {
            let (x, y) = (cx - 330.0 + i as f32 * 60.0, 6852.0);
            if self.mine(b, x, y) {
                self.tre(m, b, 60 + i, x, y, 11.0);
            }
        }
    }

    fn university(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.wide_floor(m, b, lawn(m), true);
        let (cx, cy) = (7600.0, 4000.0);
        let r = reach(b);
        let way = frost(c(0xc8b890), 0.5);
        let strip = |m: &mut M, x: f32, y: f32, w: f32, d: f32, h: f32| {
            let (a, e, p, q) = (x.max(r.x), (x + w).min(r.x + r.w), y.max(r.y), (y + d).min(r.y + r.h));
            if e > a && q > p {
                m.ground(a, p, e - a, q - p, h, way, true, 60.0);
            }
        };
        strip(m, cx - 14.0, 3850.0, 28.0, 516.0, 2.3);
        strip(m, 7234.0, cy + 40.0, 732.0, 24.0, 2.32);
        for (p, q) in [((7390.0, 3880.0), (7810.0, 4300.0)), ((7810.0, 3880.0), (7390.0, 4300.0))] {
            for i in 0..14 {
                let f = |u: f32| (p.0 + (q.0 - p.0) * u, p.1 + (q.1 - p.1) * u);
                let (a, e) = (f(i as f32 / 14.0), f((i + 1) as f32 / 14.0));
                if self.mine(b, (a.0 + e.0) / 2.0, (a.1 + e.1) / 2.0) {
                    path(m, a, e, 14.0, if p.0 < 7500.0 { 2.2 } else { 2.25 }, way);
                }
            }
        }
        let brick = c(0xa04c38);
        let stone = c(0xe8dec8);
        let slate = snowy(c(0x4a5868));
        // the great hall, in two halves so either block can draw its own
        for s in [-1.0, 1.0] {
            let x = cx + s * 92.0;
            if self.mine(b, x, 3744.0) {
                if let Some(t) = self.seat(m, b, 100, x, 3744.0, 180.0, 130.0, 86.0) {
                    m.b(&t, 0.0, 0.0, 0.0, 183.0, 120.0, 52.0, brick);
                    m.b(&t, 0.0, 0.0, 0.0, 184.0, 123.0, 6.0, stone);
                    m.b(&t, 0.0, 0.0, 49.0, 184.0, 123.0, 4.0, stone);
                    windows(m, &v, &mv(&t, s * 26.0, 0.0, 0.0), 130.0, 120.0, 10.0, 48.0, 19.0, 16.0, 31, Sty::Punch, c(0xffe2a4));
                    gab(m, &t, 0.0, 0.0, 53.0, 183.0, 128.0, 22.0, slate, brick);
                }
            }
        }
        if self.mine(b, cx + 1.0, 3760.0) {
            if let Some(t) = self.seat(m, b, 101, cx, 3760.0, 130.0, 120.0, 150.0) {
                m.b(&t, 0.0, 0.0, 0.0, 124.0, 116.0, 62.0, stone);
                m.cyl(&t, 0.0, 0.0, 62.0, 46.0, 24.0, stone);
                for (x, y, _) in round(12, 46.0) {
                    m.b(&t, x, y, 62.0, 5.0, 5.0, 24.0, WHITE);
                }
                m.cyl(&t, 0.0, 0.0, 86.0, 50.0, 4.0, stone);
                let green = snowy(c(0x5aa08c));
                for j in 0..5 {
                    let (a, e) = (j as f32 / 5.0 * FRAC_PI_2, (j + 1) as f32 / 5.0 * FRAC_PI_2);
                    m.cone(&t, 0.0, 0.0, 90.0 + a.sin() * 42.0, a.cos() * 46.0, e.cos() * 46.0 + 0.02, (e.sin() - a.sin()) * 42.0, green, Mat::Plain);
                }
                m.cyl(&t, 0.0, 0.0, 131.0, 7.0, 9.0, stone);
                m.cone(&t, 0.0, 0.0, 140.0, 8.0, 0.6, 12.0, c(0xe8c050), Mat::Plain);
                for j in 0..5 {
                    m.b(&t, 0.0, 66.0 + j as f32 * 6.0, 0.0, 110.0 + j as f32 * 5.0, 8.0, 10.0 - j as f32 * 2.0, stone);
                }
                for j in 0..6 {
                    m.cyl(&t, -45.0 + j as f32 * 18.0, 66.0, 10.0, 4.4, 40.0, WHITE);
                }
                m.b(&t, 0.0, 60.0, 50.0, 112.0, 24.0, 8.0, stone);
                gab(m, &yaw(&mv(&t, 0.0, 60.0, 58.0), FRAC_PI_2), 0.0, 0.0, 0.0, 24.0, 116.0, 18.0, stone, stone);
                for j in 0..5 {
                    m.e(&t, -36.0 + j as f32 * 18.0, 58.4, 12.0, 9.0, 0.6, 28.0, c(0xffe0a0));
                }
                if let Some(wl) = Wall::facing(m, &v, &t, 112.0, 72.2) {
                    wl.text(m, &v, "UNIVERSITY", 0.0, 51.4, 1.1, 0.5, c(0x4a5868), false);
                }
            }
        }
        for (i, (x, y, w, d)) in [(7276.0, 3900.0, 72.0, 170.0), (7924.0, 3900.0, 72.0, 170.0), (7276.0, 4170.0, 72.0, 180.0), (7924.0, 4170.0, 72.0, 180.0), (7290.0, 3700.0, 96.0, 110.0), (7910.0, 3700.0, 96.0, 110.0)].into_iter().enumerate() {
            if self.mine(b, x, y) {
                self.unit(m, b, AK::Campus, 110 + i as i32, x, y, w, d);
            }
        }
        // the founder, with a traffic cone on his head
        if self.mine(b, cx + 1.0, 4052.0) && self.free(cx, 4052.0, 20.0) {
            m.cyl(&at(cx, 4052.0, 2.0), 0.0, 0.0, 0.0, 34.0, 0.6, way);
            statue(m, &v, cx, 4052.0, 1.5, c(0x6aa08a));
            let t = at(cx, 4052.0, 2.0);
            m.cone(&t, 0.0, 0.0, 87.0, 6.0, 1.4, 12.0, c(0xff7a28), Mat::Plain);
        }
        // front gate
        if self.mine(b, cx + 1.0, 4350.0) {
            if let Some(t) = self.seat(m, b, 120, cx, 4352.0, 110.0, 12.0, 44.0) {
                for s in [-1.0, 1.0] {
                    m.b(&t, s * 46.0, 0.0, 0.0, 14.0, 12.0, 34.0, brick);
                    m.b(&t, s * 46.0, 0.0, 34.0, 17.0, 15.0, 4.0, stone);
                    m.ball(&t, s * 46.0, 0.0, 42.0, 5.0, stone, Mat::Plain);
                }
                m.b(&t, 0.0, 0.0, 30.0, 80.0, 3.0, 9.0, c(0x24282e));
                if let Some(wl) = Wall::facing(m, &v, &t, 80.0, 1.8) {
                    wl.text(m, &v, "CAMPUS", 0.0, 31.6, 1.3, 0.4, c(0xe8c050), true);
                }
            }
        }
        for i in 0..20u32 {
            let (x, y) = (7340.0 + hsh(i as i32, 1, 50) * 520.0, 3890.0 + hsh(i as i32, 2, 50) * 440.0);
            let clear = (x - cx).abs() < 34.0 || (y - 4052.0).abs() < 28.0 || ((x - 7600.0).abs() - (y - 4090.0).abs()).abs() < 26.0;
            if clear || !self.mine(b, x, y) {
                continue;
            }
            if i % 4 == 3 {
                if v.lod > 0 && self.free(x, y, 12.0) {
                    m.b(&at(x, y, 2.0), 0.0, 0.0, 0.0, 22.0, 15.0, 0.6, party(i as i32));
                    self.sitter(m, x - 5.0, y, i as i32 * 3, 0.6);
                    self.sitter(m, x + 8.0, y + 2.0, i as i32 * 3 + 1, 2.6);
                }
            } else {
                self.blossom(m, b, 40 + i as i32, x, y, 13.0, pick(&[0x4a9a4c, 0xe0a040, 0xd06a38, 0x5aa850], hsh(i as i32, 3, 50)));
            }
        }
        // throwing a disc across the lawn
        if v.lod > 0 {
            let (p, q) = ((7470.0, 4210.0), (7560.0, 4270.0));
            let u = (v.t * 0.5).sin() * 0.5 + 0.5;
            if self.mine(b, p.0, p.1) && self.free(p.0, p.1, 6.0) {
                self.person_at(m, p.0, p.1, 91, 0.6);
                self.person_at(m, q.0, q.1, 92, 3.7);
                m.cyl(&at(p.0 + (q.0 - p.0) * u, p.1 + (q.1 - p.1) * u, 2.0), 0.0, 0.0, 14.0 + (u * PI).sin() * 6.0, 3.6, 1.0, c(0xff5a4a));
            }
        }
        for s in [-1.0, 1.0] {
            for y in [3890.0, 4110.0, 4290.0] {
                if self.mine(b, cx + s * 24.0, y) {
                    self.lamp_lot(m, cx + s * 24.0, y);
                }
            }
        }
    }

    fn station(&mut self, m: &mut M, b: &Bk) {
        let v = self.cx();
        self.wide_floor(m, b, frost(c(0x9a9184), 0.45), true);
        let (cx, top) = (7200.0, 4400.0);
        let r = reach(b);
        // the arched train hall, bay by bay
        let bays = 12;
        let bw = 46.0;
        let (hy, rad) = (top + 150.0, 66.0);
        let stone = c(0xd8b88c);
        for i in 0..bays {
            let x = cx + (i as f32 - bays as f32 / 2.0 + 0.5) * bw;
            if !self.mine(b, x, hy) {
                continue;
            }
            let Some(t) = self.seat(m, b, 100 + i, x, hy, bw, 150.0, 104.0) else { continue };
            m.b(&t, 0.0, 0.0, 0.0, bw, 138.0, 34.0, stone);
            m.b(&t, 0.0, 0.0, 34.0, bw, 144.0, 4.0, lighten(stone, 0.2));
            if let Some(wl) = Wall::facing(m, &v, &t, bw, 69.0) {
                wl.q(m, 0.0, 1.0, 26.0, 24.0, 0.6, c(0xffe4a8), true);
                wl.q(m, 0.0, 1.0, 2.0, 24.0, 0.9, c(0x5a4a38), false);
                wl.q(m, bw / 2.0, 0.0, 8.0, 34.0, 1.0, lighten(stone, 0.12), false);
            }
            for j in 0..9 {
                let a = (j as f32 - 4.0) * 0.349;
                let q = roll(&mv(&t, 0.0, a.sin() * rad, 36.0 + a.cos() * rad * 0.9), a);
                let glass = (3..6).contains(&j);
                m.part(&q, 0.0, 0.0, -1.0, bw - 1.0, 24.4, 2.0, if glass { c(0x74aec8) } else { snowy(c(0x4a7a80)) }, if glass && m.night > 0.3 { Mat::Glow } else { Mat::Plain });
                m.b(&q, bw / 2.0, 0.0, 0.0, 2.6, 24.4, 3.0, c(0xe8e0d0));
            }
            if i == 0 || i == bays - 1 {
                // fan of glass at the ends
                let s = if i == 0 { -1.0 } else { 1.0 };
                for j in 0..7 {
                    let y = (j as f32 - 3.0) * 18.0;
                    let h = ((rad * rad - y * y).max(0.0)).sqrt() * 0.86;
                    m.part(&t, s * bw * 0.49, y, 38.0, 1.6, 16.0, h, c(0x9ad4ea), if m.night > 0.3 { Mat::Glow } else { Mat::Plain });
                }
            }
        }
        // clock pavilion in the middle
        if self.mine(b, cx + 1.0, hy) {
            if let Some(t) = self.seat(m, b, 130, cx, hy + 66.0, 104.0, 36.0, 120.0) {
                m.b(&t, 0.0, 0.0, 0.0, 100.0, 32.0, 76.0, lighten(stone, 0.1));
                gab(m, &yaw(&mv(&t, 0.0, 0.0, 76.0), FRAC_PI_2), 0.0, 0.0, 0.0, 34.0, 106.0, 24.0, snowy(c(0x4a7a80)), stone);
                if let Some(wl) = Wall::facing(m, &v, &t, 100.0, 16.0) {
                    wl.text(m, &v, "GRAND STATION", 0.0, 40.0, 1.8, 0.8, c(0x5a3a20), false);
                    wl.q(m, 0.0, 1.0, 60.0, 30.0, 0.7, c(0xffe4a8), true);
                    for j in 0..5 {
                        wl.q(m, -30.0 + j as f32 * 15.0, 1.0, 3.0, 30.0, 1.0, c(0x5a4a38), false);
                    }
                    wl.q(m, 0.0, 54.0, 22.0, 22.0, 0.9, c(0xfff6dc), true);
                    let a = v.t * 0.05;
                    if v.lod > 0 {
                        for (a, l) in [(a, 5.0), (a * 12.0, 9.0)] {
                            for k in 0..5 {
                                let u = k as f32 / 4.0 * l;
                                wl.q(m, a.sin() * u, 64.0 + a.cos() * u, 2.0, 2.0, 1.2, c(0x2a2420), false);
                            }
                        }
                    }
                }
            }
        }
        // platforms and a waiting train, above the through line
        let (py, ty) = (top + 262.0, top + 304.0);
        m.ground(r.x, ty - 13.0, r.w, 26.0, 2.2, c(0x4a4238), false, 60.0);
        for k in 0..if v.lod == 0 { 10 } else { 26 } {
            let step = r.w / if v.lod == 0 { 10.0 } else { 26.0 };
            m.b(&at(r.x + (k as f32 + 0.5) * step, ty, 2.0), 0.0, 0.0, 0.0, 5.0, 24.0, 1.2, c(0x7a5a3a));
        }
        for s in [-6.5, 6.5] {
            m.b(&at(r.x + r.w / 2.0, ty + s, 2.0), 0.0, 0.0, 1.0, r.w, 1.8, 1.8, c(0xb4bcc4));
        }
        for i in 0..7 {
            let x = cx - 210.0 + i as f32 * 68.0;
            if self.mine(b, x, ty) && self.free(x, ty, 30.0) {
                train_car(m, x, ty, if i == 0 { c(0xe0a020) } else { c(0x3a7a5a) }, i == 6);
            }
        }
        for (k, y) in [py + 4.0, ty + 36.0].into_iter().enumerate() {
            m.ground(r.x, y - 16.0, r.w, 32.0, 2.4, frost(c(0xb8ac98), 0.5), true, 60.0);
            m.ground(r.x, y + if k == 0 { 12.0 } else { -16.0 }, r.w, 4.0, 2.55, c(0xf0c830), false, 200.0);
            for i in 0..4 {
                let x = b.bx as f32 * ROAD + 50.0 + i as f32 * 100.0;
                if self.free(x, y, 14.0) {
                    let t = at(x, y, 2.4);
                    m.b(&t, 0.0, 0.0, 0.0, 3.0, 3.0, 28.0, c(0x3a6a5c));
                    if k == 0 {
                        m.b(&t, 0.0, -4.0, 28.0, 84.0, 20.0, 2.0, snowy(c(0x3a7a6a)));
                        m.e(&t, 0.0, 0.0, 26.6, 30.0, 2.0, 1.2, c(0xfff0c8));
                    }
                    if v.lod > 0 {
                        bench(m, &t, 22.0, -4.0);
                        self.person_at(m, x + 34.0, y + 2.0, b.seed() + i * 3 + k as i32, if k == 0 { 1.5 } else { -1.5 });
                        if i % 2 == 0 {
                            self.person_at(m, x - 28.0, y - 2.0, b.seed() + i * 5 + 40 + k as i32, 0.4);
                            m.b(&at(x - 20.0, y - 2.0, 2.4), 0.0, 0.0, 0.0, 6.0, 4.0, 8.0, party(i));
                        }
                    }
                }
            }
        }
        // taxis out front (the north side), trees at the ends
        for i in 0..10 {
            let x = cx - 300.0 + i as f32 * 66.0;
            if self.mine(b, x, top + 50.0) {
                if (2..8).contains(&i) {
                    if self.free(x, top + 52.0, 18.0) {
                        car_t(m, &at(x, top + 52.0, 2.2), c(0xf4c020));
                        m.e(&at(x, top + 52.0, 2.2), -2.0, 0.0, 14.4, 5.0, 8.0, 2.4, c(0xfff6d0));
                    }
                } else {
                    self.tre(m, b, 40 + i, x, top + 60.0, 12.0);
                }
            }
        }
        for s in [-1.0, 1.0] {
            for y in [120.0, 180.0] {
                let x = cx + s * 332.0;
                if self.mine(b, x, top + y) {
                    self.tre(m, b, 60 + y as i32, x, top + y, 13.0);
                }
            }
        }
    }
}

/// The block of the suspension bridge (over its top edge).
const HANG: (i32, i32) = (14, 16);

/// Block ground inside the sidewalks, stretched over the sides that have no street.
pub fn reach(b: &Bk) -> Rect {
    let s = sides(b.bx, b.by);
    let (x, y) = (b.bx as f32 * ROAD, b.by as f32 * ROAD);
    let e = |on: bool| if on { 34.0 } else { 0.0 };
    Rect::new(x + e(s[3]), y + e(s[0]), ROAD - e(s[3]) - e(s[1]), ROAD - e(s[0]) - e(s[2]))
}

/// The walk round Central Park, u from 0 to 1.
fn loop_at(u: f32) -> (f32, f32) {
    let a = u * TAU;
    let k = 1.0 + 0.055 * (a * 5.0).sin();
    let sq = |v: f32| v.signum() * v.abs().powf(0.72);
    (7400.0 + sq(a.cos()) * 500.0 * k, 5600.0 + sq(a.sin()) * 306.0 * k)
}
/// Above 0 in the park's lake.
fn lake_f(x: f32, y: f32) -> f32 {
    let e = |cx: f32, cy: f32, a: f32, b: f32| (1.0 - ((x - cx) / a).hypot((y - cy) / b)) * a.min(b);
    let w = 6.0 * (x * 0.03).sin() + 5.0 * (y * 0.041 + 1.0).cos();
    e(7340.0, 5600.0, 200.0, 126.0).max(e(7560.0, 5570.0, 150.0, 62.0)).max(e(7690.0, 5520.0, 84.0, 90.0)) + w
}
fn lake_of(b: &Bk) -> &'static Shape {
    static T: OnceLock<HashMap<(i32, i32), Shape>> = OnceLock::new();
    &T.get_or_init(|| (0..6).map(|i| (17 + i % 3, 13 + i / 3)).map(|k: (i32, i32)| (k, trace(k.0 as f32 * ROAD, k.1 as f32 * ROAD, ROAD, 16, lake_f))).collect())[&(b.bx, b.by)]
}

/// Everything worked out once about a stretch of riverside.
struct Bank {
    dry: Shape,
    /// lawns, and the spot deepest inside them
    green: Shape,
    heart: (f32, f32, f32),
    /// parapets where a street crosses the water: from, to, and the side facing the river
    rail: Vec<((f32, f32), (f32, f32), (f32, f32))>,
    /// spots along the edge, with the way to the water
    spots: Vec<(f32, f32, f32, f32)>,
    /// the middle of the river between two bridges, a point every 12 units
    runs: Vec<Vec<(f32, f32)>>,
    x: f32,
    y: f32,
}
impl Bank {
    fn inside(&self, x: f32, y: f32, r: f32) -> bool {
        x - r > self.x && y - r > self.y && x + r < self.x + EDGE && y + r < self.y + EDGE
    }
}
/// Riverside sidewalks are wider, so walkers stay on the bridge.
pub const DECK: f32 = 41.0;
const EDGE: f32 = ROAD - DECK * 2.0;
/// Where the upper promenade ends, in units from the water.
const LIP: f32 = -7.0;

/// Above 0 on the lawns of a river block: away from the water and the streets, with a winding edge.
fn green_f(bx: i32, by: i32, x: f32, y: f32) -> f32 {
    let (u, v) = (x - bx as f32 * ROAD, y - by as f32 * ROAD);
    let rim = u.min(v).min(ROAD - u).min(ROAD - v) - DECK - 20.0;
    let (p, q) = (hsh(bx, by, 81) * 6.0, hsh(bx, by, 82) * 6.0);
    let wave = 22.0 + 44.0 * (u * 0.021 + p).sin() * (v * 0.019 + q).cos() + 10.0 * (u * 0.05 + v * 0.04).sin();
    (-60.0 - areas::water(x, y)).min(rim).min(wave)
}

fn bank(bx: i32, by: i32) -> &'static Bank {
    static T: OnceLock<HashMap<(i32, i32), Bank>> = OnceLock::new();
    &T.get_or_init(|| {
        let n = areas::LN as i32;
        // the middle line of the river, found by walking down the deepest water
        let mut mid: Vec<(f32, f32)> = vec![];
        let mut p = (0..200).map(|i| (4400.0 + i as f32 * 8.0, 7.9 * ROAD)).max_by(|a, b| areas::water(a.0, a.1).total_cmp(&areas::water(b.0, b.1))).unwrap();
        let mut dir = (0.0f32, 1.0f32);
        for _ in 0..700 {
            let q = (p.0 + dir.0 * 12.0, p.1 + dir.1 * 12.0);
            let best = (-10..=10).map(|i| (q.0 - dir.1 * i as f32, q.1 + dir.0 * i as f32)).max_by(|a, b| areas::water(a.0, a.1).total_cmp(&areas::water(b.0, b.1))).unwrap();
            let l = (best.0 - p.0).hypot(best.1 - p.1).max(0.1);
            let d = ((best.0 - p.0) / l, (best.1 - p.1) / l);
            dir = (dir.0 * 0.6 + d.0 * 0.4, dir.1 * 0.6 + d.1 * 0.4);
            p = best;
            mid.push(p);
            if p.1 > 24.5 * ROAD || p.0 > 24.4 * ROAD {
                break;
            }
        }
        (0..n * n)
            .map(|i| (i % n, i / n))
            .filter(|k| areas::river_block(k.0, k.1))
            .map(|k| {
                let (x, y) = (k.0 as f32 * ROAD + DECK, k.1 as f32 * ROAD + DECK);
                let dry = trace(x, y, EDGE, 16, |a, b| LIP - areas::water(a, b));
                let mut rail = vec![];
                for (a, d, nn) in [((x, y), (1.0, 0.0), (0.0, 1.0)), ((x, y + EDGE), (1.0, 0.0), (0.0, -1.0)), ((x, y), (0.0, 1.0), (1.0, 0.0)), ((x + EDGE, y), (0.0, 1.0), (-1.0, 0.0))] {
                    let mut from: Option<f32> = None;
                    for i in 0..=80 {
                        let u = i as f32 / 80.0 * EDGE;
                        let wet = i < 80 && areas::water(a.0 + d.0 * u, a.1 + d.1 * u) > LIP - 2.0;
                        if wet {
                            from.get_or_insert(u);
                        } else if let Some(f) = from.take() {
                            if u - f > 6.0 {
                                rail.push(((a.0 + d.0 * f, a.1 + d.1 * f), (a.0 + d.0 * u, a.1 + d.1 * u), nn));
                            }
                        }
                    }
                }
                let mut spots: Vec<(f32, f32, f32, f32)> = vec![];
                for &(p, q, e) in &dry.edge {
                    let c = ((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0);
                    if spots.iter().all(|s| (s.0 - c.0).hypot(s.1 - c.1) > 44.0) && c.0 > x + 16.0 && c.1 > y + 16.0 && c.0 < x + EDGE - 16.0 && c.1 < y + EDGE - 16.0 {
                        spots.push((c.0, c.1, e.0, e.1));
                    }
                }
                let mut runs: Vec<Vec<(f32, f32)>> = vec![vec![]];
                for &p in &mid {
                    if p.0 > x + 16.0 && p.1 > y + 16.0 && p.0 < x + EDGE - 16.0 && p.1 < y + EDGE - 16.0 {
                        runs.last_mut().unwrap().push(p);
                    } else if !runs.last().unwrap().is_empty() {
                        runs.push(vec![]);
                    }
                }
                runs.retain(|r| r.len() > 5);
                let green = trace(x, y, EDGE, 16, |a, b| green_f(k.0, k.1, a, b));
                let heart = (0..400).map(|i| (x + (i % 20) as f32 * EDGE / 20.0, y + (i / 20) as f32 * EDGE / 20.0)).map(|p| (p.0, p.1, green_f(k.0, k.1, p.0, p.1))).max_by(|a, b| a.2.total_cmp(&b.2)).unwrap();
                (k, Bank { dry, green, heart, rail, spots, runs, x, y })
            })
            .collect()
    })[&(bx, by)]
}

/// A little house on a barge, lying along the local x axis.
fn houseboat(m: &mut M, v: &Cx, t: &T, seed: i32) {
    let r = |k: u32| hsh(seed, 5, k);
    let hull = pick(&[0x3a5a8a, 0xa83a34, 0x2f6a4a, 0x5a4a3a], r(1));
    m.b(t, 0.0, 0.0, 0.0, 58.0, 19.0, 6.0, hull);
    m.b(t, 31.0, 0.0, 1.0, 6.0, 13.0, 5.0, hull);
    m.b(t, 0.0, 0.0, 6.0, 60.0, 20.0, 1.2, c(0xd8c8a8));
    let wall = pick(&[0xe8dcc0, 0xc87a4a, 0x7ab0b8, 0xe0b050], r(2));
    m.b(t, -5.0, 0.0, 7.0, 34.0, 14.0, 12.0, wall);
    m.b(t, -5.0, 0.0, 19.0, 38.0, 17.0, 1.8, snowy(pick(&[0x5a3a30, 0x3a4a5a], r(3))));
    for s in [0, 2] {
        if let Some(wl) = Wall::new(m, v, &mv(t, -5.0, 0.0, 0.0), s, 34.0, 14.0) {
            for j in 0..3 {
                let on = lit(m, seed + j, s as i32, 4);
                wl.q(m, -11.0 + j as f32 * 11.0, 10.0, 6.0, 6.0, 0.5, if on { c(0xffe0a0) } else { c(0x3a5060) }, on);
            }
        }
    }
    if v.lod > 0 {
        for j in 0..3 {
            m.b(t, 17.0 + j as f32 * 4.6, 6.0, 7.0, 4.0, 4.0, 3.0, c(0x9a5a3a));
            m.b(t, 17.0 + j as f32 * 4.6, 6.0, 10.0, 3.6, 3.6, 3.0, party(j + seed));
        }
        m.cyl(t, -16.0, 0.0, 20.0, 1.8, 7.0, c(0x2a2e34));
        smoke(m, t, -16.0, 0.0, 27.0, 2.0, 24.0, 3, Color::new(0.8, 0.82, 0.85, 0.3), v.t + r(4) * 9.0);
    }
}
