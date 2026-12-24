//! The weather: what it is now, what comes next, what that does to the game, and how it looks.
use crate::areas::{self, AK};
use crate::blocky::*;
use crate::defs::*;
use crate::render::*;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum WK {
    #[default]
    Clear,
    Cloudy,
    Rain,
    Storm,
    Fog,
    Wind,
    /// snowfall
    Snow,
    /// sandstorm
    Dust,
    Heat,
}
pub const KINDS: [WK; 9] = [WK::Clear, WK::Cloudy, WK::Rain, WK::Storm, WK::Fog, WK::Wind, WK::Snow, WK::Dust, WK::Heat];

impl WK {
    pub fn name(self) -> &'static str {
        match self {
            WK::Clear => "Clear",
            WK::Cloudy => "Cloudy",
            WK::Rain => "Rain",
            WK::Storm if biome() == 2 => "Blizzard",
            WK::Storm => "Thunderstorm",
            WK::Fog => "Fog",
            WK::Wind => "Windy",
            WK::Snow => "Snow",
            WK::Dust => "Sandstorm",
            WK::Heat => "Heat wave",
        }
    }
    /// What this weather does to the game, in plain words.
    pub fn effect(self) -> &'static str {
        match self {
            WK::Clear => "Nothing special. A good day to work.",
            WK::Cloudy => "No effect yet. Rain or snow may follow.",
            WK::Rain => "Police stay in their cars: your heat rises 12% slower.",
            WK::Storm if biome() == 2 => "Everyone walks 12% slower. Buyers pay 10% more.",
            WK::Storm => "Everyone walks 8% slower. Heat rises 18% slower and buyers pay 5% more.",
            WK::Fog => "Hard to spot you in this: heat rises 20% slower.",
            WK::Wind => "The wind blows lab smoke away: heat rises 6% slower.",
            WK::Snow => "Everyone walks 7% slower. Cold buyers pay 6% more.",
            WK::Dust => "Everyone walks 5% slower. Heat rises 12% slower.",
            WK::Heat => "Thirsty buyers pay 10% more for every new deal.",
        }
    }
    /// Seconds it lasts, shortest and longest.
    fn lasts(self) -> (f32, f32) {
        match self {
            WK::Clear => (110.0, 190.0),
            WK::Cloudy => (45.0, 90.0),
            WK::Rain => (70.0, 130.0),
            WK::Storm => (50.0, 90.0),
            WK::Fog => (60.0, 100.0),
            WK::Wind => (55.0, 100.0),
            WK::Snow => (80.0, 140.0),
            WK::Dust => (45.0, 80.0),
            WK::Heat => (70.0, 120.0),
        }
    }
    /// Strengths it settles at: rain, snow, sand, thunder, fog, wind, cloud, heat.
    fn goal(self) -> [f32; 8] {
        match self {
            WK::Clear => [0.0, 0.0, 0.0, 0.0, 0.0, 0.12, 0.12, 0.0],
            WK::Cloudy => [0.0, 0.0, 0.0, 0.0, 0.0, 0.3, 0.75, 0.0],
            WK::Rain => [0.75, 0.0, 0.0, 0.0, 0.08, 0.35, 0.9, 0.0],
            WK::Storm if biome() == 2 => [0.0, 1.0, 0.0, 0.0, 0.25, 0.95, 1.0, 0.0],
            WK::Storm => [1.0, 0.0, 0.0, 1.0, 0.0, 0.8, 1.0, 0.0],
            WK::Fog => [0.0, 0.0, 0.0, 0.0, 1.0, 0.04, 0.5, 0.0],
            WK::Wind => [0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.4, 0.0],
            WK::Snow => [0.0, 0.75, 0.0, 0.0, 0.06, 0.2, 0.85, 0.0],
            WK::Dust => [0.0, 0.0, 1.0, 0.0, 0.0, 0.9, 0.3, 0.0],
            WK::Heat => [0.0, 0.0, 0.0, 0.0, 0.0, 0.03, 0.0, 1.0],
        }
    }
    /// How much this map likes this weather.
    fn local(self) -> f32 {
        let row: [f32; 9] = match biome() {
            1 => [1.6, 0.5, 0.18, 0.25, 0.05, 1.2, 0.0, 2.0, 2.0],
            2 => [1.0, 1.3, 0.0, 1.2, 0.6, 0.8, 2.6, 0.0, 0.0],
            3 => [1.0, 1.0, 2.0, 1.7, 0.7, 0.4, 0.0, 0.0, 1.4],
            _ => [1.3, 1.1, 1.5, 0.8, 1.3, 0.8, 0.0, 0.0, 0.35],
        };
        row[self as usize]
    }
    /// How easily `next` follows this: rain needs clouds first, thunder needs rain (or a snowfall).
    fn then(self, next: WK) -> f32 {
        let row: [f32; 9] = match self {
            WK::Clear => [0.0, 2.2, 0.0, 0.0, 0.6, 0.9, 0.0, 0.5, 0.9],
            WK::Cloudy => [0.7, 0.0, 2.4, 0.0, 0.5, 0.4, 2.6, 0.0, 0.0],
            WK::Rain => [0.6, 0.6, 0.0, 1.6, 0.6, 0.0, 0.0, 0.0, 0.0],
            WK::Storm => [1.4, 0.5, 0.7, 0.0, 0.0, 0.5, 0.6, 0.0, 0.0],
            WK::Fog => [1.6, 1.0, 0.0, 0.0, 0.0, 0.2, 0.0, 0.0, 0.0],
            WK::Wind => [1.0, 1.2, 0.0, 0.0, 0.0, 0.0, 0.3, 2.0, 0.0],
            WK::Snow => [0.9, 0.5, 0.0, 1.6, 0.4, 0.0, 0.0, 0.0, 0.0],
            WK::Dust => [1.4, 0.3, 0.0, 0.0, 0.0, 0.8, 0.0, 0.0, 0.5],
            WK::Heat => [1.0, 1.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.8, 0.0],
        };
        row[next as usize]
    }
    fn after(self) -> WK {
        let odds = KINDS.map(|k| self.then(k) * k.local());
        let mut r = gen_range(0.0, odds.iter().sum::<f32>().max(0.01));
        for (k, o) in KINDS.into_iter().zip(odds) {
            r -= o;
            if r < 0.0 {
                return k;
            }
        }
        WK::Clear
    }
}

/// Every strength is 0 to 1 and eased, so scenes can fade with them.
#[derive(Clone, Default, Debug)]
pub struct Weather {
    pub now: WK,
    pub next: WK,
    /// seconds until `next` takes over
    pub left: f32,
    /// falling rain, snow or sand, whichever it is (see `rain`, `snowing`, `sand`)
    pub fall: f32,
    /// thunder and lightning
    pub storm: f32,
    pub fog: f32,
    pub wind: f32,
    pub cloud: f32,
    /// wet ground: rises in rain, dries slowly
    pub wet: f32,
    /// snow on the ground
    pub snow: f32,
    pub rain: f32,
    pub snowing: f32,
    pub sand: f32,
    /// a heat wave
    pub heat: f32,
    /// shows for a while when rain gives way to clear sky
    pub rainbow: f32,
    /// time of day: 0 noon, 0.25 dusk, 0.5 midnight, 0.75 dawn. The renderer keeps it up to date.
    pub clock: f32,
    /// how far the clouds have blown, in world units
    pub drift: f32,
    begun: bool,
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}
/// 1 when the clock shows `at`, falling to 0 over `w` either side.
fn near(clock: f32, at: f32, w: f32) -> f32 {
    let d = (clock - at).abs();
    1.0 - smooth(0.0, w, d.min(1.0 - d))
}

impl Weather {
    pub fn step(&mut self, dt: f32) {
        if !self.begun {
            self.begun = true;
            // a gentle start: the first stretch is always clear
            if self.left <= 0.0 {
                self.now = WK::Clear;
                self.next = WK::Clear.after();
                self.left = gen_range(100.0, 150.0);
            }
            if biome() == 2 {
                self.snow = 0.4;
            }
        }
        self.left -= dt;
        if self.left <= 0.0 {
            self.now = self.next;
            self.next = self.now.after();
            let (a, b) = self.now.lasts();
            self.left = gen_range(a, b);
        }
        let k = 1.0 - (-0.22 * dt).exp();
        let was = self.rain;
        let goal = self.now.goal();
        for (v, w) in [&mut self.rain, &mut self.snowing, &mut self.sand, &mut self.storm, &mut self.fog, &mut self.wind, &mut self.cloud, &mut self.heat].into_iter().zip(goal) {
            *v += (w - *v) * k;
        }
        self.fall = self.rain.max(self.snowing).max(self.sand);
        // soaked within half a minute, dry again in two (faster in the heat and the wind)
        self.wet = (self.wet + if self.rain > 0.15 { self.rain * dt / 28.0 } else { -dt / 120.0 * (1.0 + 2.0 * self.heat + self.wind) }).clamp(0.0, 1.0);
        // snow settles, then thaws; in the frozen north it never quite goes
        let floor: f32 = if biome() == 2 { 0.4 } else { 0.0 };
        self.snow = if self.snowing > 0.1 { (self.snow + self.snowing * dt / 45.0).min(1.0) } else { (self.snow - dt * (1.0 + 2.0 * self.heat + 3.0 * self.rain) / 130.0).max(floor.min(self.snow)) };
        if was > 0.35 && self.rain <= 0.35 && matches!(self.now, WK::Clear | WK::Cloudy | WK::Wind) {
            self.rainbow = 1.0;
        }
        self.rainbow = (self.rainbow - dt / 50.0).max(0.0);
        self.drift = (self.drift + dt * (10.0 + 55.0 * self.wind)) % 1.0e6;
    }
    /// How fast people walk: a little slower in a storm or in snow, never faster. The same for every gang.
    pub fn speed(&self) -> f32 {
        1.0 - 0.09 * self.snowing - 0.08 * self.storm - 0.05 * self.sand - 0.03 * self.snowing * self.wind
    }
    /// How far your people see.
    pub fn sight(&self) -> f32 {
        1.0 - (0.2 * self.fog).max(0.2 * self.sand).max(0.12 * self.snowing * self.wind)
    }
    /// How fast police attention builds up.
    pub fn heat_mult(&self) -> f32 {
        1.0 - (0.16 * self.rain + 0.02 * self.storm).max(0.2 * self.fog).max(0.12 * self.sand).max(0.06 * smooth(0.5, 1.0, self.wind))
    }
    /// What buyers pay for new deals.
    pub fn deal_mult(&self) -> f32 {
        1.0 + (0.1 * self.heat).max(0.08 * self.snowing + 0.02 * self.snowing * self.wind).max(0.05 * self.storm)
    }
    /// How hard the wind blows, for turbines, flags and smoke: 0.3 in a calm, 1.6 in a gale.
    #[allow(dead_code)]
    pub fn power(&self) -> f32 {
        0.3 + 1.3 * self.wind
    }
    /// Darkness that heavy cloud brings by day, on the scale of `darkness()`: street lamps come on.
    pub fn gloom(&self) -> f32 {
        0.17 * self.storm + 0.05 * self.rain + 0.05 * self.sand + 0.04 * self.snowing
    }
    /// 1 around sunset, 0 the rest of the day.
    fn dusk(&self) -> f32 {
        near(self.clock, 0.215, 0.075)
    }
    /// 1 around sunrise.
    fn dawn(&self) -> f32 {
        near(self.clock, 0.785, 0.085)
    }
}

/// Colour grade for the finished picture: see `post.rs`.
#[derive(Clone, Copy)]
pub struct Grade {
    pub mul: Vec3,
    pub sat: f32,
    pub con: f32,
    /// how much the air shimmers
    pub shimmer: f32,
}
pub fn grade(wx: &Weather, dark: f32) -> Grade {
    let mut g = Grade { mul: Vec3::ONE, sat: 1.0, con: 1.0, shimmer: wx.heat * (1.0 - dark / 0.6).clamp(0.0, 1.0) };
    let mut mix = |k: f32, mul: (f32, f32, f32), sat: f32, con: f32| {
        g.mul *= Vec3::ONE.lerp(vec3(mul.0, mul.1, mul.2), k);
        g.sat *= 1.0 + (sat - 1.0) * k;
        g.con *= 1.0 + (con - 1.0) * k;
    };
    // low sun can't get through thick cloud
    let sun = 1.0 - 0.75 * wx.cloud.max(wx.fog);
    mix(wx.dusk() * sun, (1.11, 0.98, 0.82), 1.04, 1.0);
    mix(wx.dawn() * sun, (1.09, 0.98, 0.9), 1.04, 1.0);
    mix((dark / 0.6).min(1.0), (0.93, 0.98, 1.1), 1.0, 1.0);
    mix(wx.rain, (0.92, 0.96, 1.02), 0.84, 1.0);
    mix(wx.storm, (0.92, 0.96, 1.02), 0.86, 1.05);
    mix(wx.fog, (0.98, 1.0, 1.02), 0.76, 0.9);
    mix(wx.sand, (1.08, 0.97, 0.78), 0.86, 0.94);
    mix(wx.heat, (1.07, 1.0, 0.88), 1.05, 1.0);
    mix(wx.snowing, (0.98, 1.0, 1.05), 0.88, 0.97);
    g
}

// ---------- in the world ----------

/// Height of the ground or the water here, on the drawing scale.
fn ground(x: f32, y: f32) -> f32 {
    2.0 + areas::hill(x, y).max(areas::WATER)
}
/// See-through quad with a colour per corner. `p` is x, y, height.
pub(crate) fn veil(m: &mut M, p: [(f32, f32, f32); 4], col: [Color; 4]) {
    for (p, c) in p.into_iter().zip(col) {
        m.a.push(Vertex { position: vec3(p.0, p.2, p.1), uv: vec2(0.02, 0.02), color: c.into(), normal: Vec4::ZERO });
    }
}
/// A sheet over everything in view, coloured point by point. `f` gives the height and colour of a spot.
fn sheet(m: &mut M, wr: Rect, step: f32, f: impl Fn(f32, f32) -> (f32, Color)) {
    let lo = |a: f32| (a.max(-1400.0) / step).floor() as i32;
    let hi = |a: f32| (a.min(WW + 1400.0) / step).ceil() as i32;
    let (x0, y0, x1, y1) = (lo(wr.x), lo(wr.y), hi(wr.x + wr.w), hi(wr.y + wr.h + 60.0));
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let row = |j: i32| -> Vec<((f32, f32, f32), Color)> {
        (x0..=x1)
            .map(|i| {
                let (x, y) = (i as f32 * step, j as f32 * step);
                let (h, c) = f(x, y);
                ((x, y, h), c)
            })
            .collect()
    };
    let mut a = row(y0);
    for j in y0 + 1..=y1 {
        let b = row(j);
        for i in 0..a.len() - 1 {
            let q = [a[i], a[i + 1], b[i + 1], b[i]];
            if q.iter().any(|p| p.1.a > 0.004) {
                veil(m, q.map(|p| p.0), q.map(|p| p.1));
            }
        }
        a = b;
    }
}
/// Fresh snow on one tile of the scenery (low.rs).
pub fn snow_cover(m: &mut M, r: Rect, snow: f32) {
    if snow <= 0.03 || biome() == 2 {
        return;
    }
    let (k, step, n) = (0.95 - 0.5 * m.lamp(), 100.0, areas::noise);
    // (just inside the tile, so that no row is laid twice)
    sheet(m, Rect::new(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 62.0), step, |x, y| {
        let c = n(x / 260.0, y / 230.0, 64) * 0.7 + n(x / 220.0, y / 220.0, 65) * 0.3;
        let road = smooth(16.0, 40.0, areas::road_dist(x, y)) * 0.7 + 0.3;
        let g = ground(x, y);
        let a = if areas::hill(x, y) < 0.0 { 0.0 } else { 0.68 * road * smooth(0.88 - snow * 1.1, 1.24 - snow * 1.1, c) };
        (g + 0.45 + ((g - 6.0) * 0.12).clamp(0.0, 16.0), Color::new(k, k * 1.02, (k * 1.06).min(1.0), a))
    });
}
/// Repeat a spread-out point so that it always falls in the stretch that starts at `lo`. Points stay put in the
/// world while the camera moves over them.
fn wrap(a: f32, lo: f32, len: f32) -> f32 {
    lo + (a - lo).rem_euclid(len)
}
/// Side of the square that loose things repeat in: a power of two that covers the view.
fn tile(w: f32) -> f32 {
    2f32.powf(w.max(64.0).log2().ceil())
}
/// Damp hollows that hold a little mist in the evening and at night: middle and reach in blocks, strength.
const MISTY: [(f32, f32, f32, f32); 5] = [(3.0, 30.4, 3.0, 0.75), (25.4, 24.8, 2.6, 0.5), (21.5, 30.0, 2.2, 0.4), (4.2, 16.0, 1.8, 0.4), (2.5, 23.6, 1.8, 0.3)];

/// Everything the weather and the hour do on and just above the ground. Call it before the ground markings,
/// so rings and borders stay clear on top.
pub fn sky_marks(m: &mut M, wx: &Weather, wr: Rect, t: f32) {
    let step = if wr.w > 5200.0 { 160.0 } else if wr.w > 2000.0 { 80.0 } else { 40.0 };
    let night = m.night;
    let day = 1.0 - night;
    let n = areas::noise;
    let keep = m.scenery;
    m.scenery = true;

    // cloud shadows sliding over the land, and dark wet earth outside the city
    let shade = (0.10 + 0.24 * wx.cloud.min(0.75)) * (0.3 + 0.7 * day) * (1.0 - 0.7 * wx.fog);
    let cover = 0.66 - 0.26 * wx.cloud;
    let dr = wx.drift;
    let lie = |x: f32, y: f32| {
        let g = ground(x, y);
        // on slopes the coarse sheet needs a little more room above the rock
        g + 0.4 + if step > 40.0 { ((g - 6.0) * 0.12).clamp(0.0, 16.0) } else { ((g - 6.0) * 0.06).clamp(0.0, 8.0) }
    };
    sheet(m, wr, step, |x, y| {
        let (u, v) = ((x - dr) / 760.0, (y - dr * 0.28) / 620.0);
        let c = n(u, v, 61) * 0.68 + n(u * 2.7, v * 2.7, 62) * 0.32;
        let a = shade * smooth(cover - 0.09, cover + 0.1, c);
        let damp = if wx.wet > 0.02 && !areas::is_city((x / ROAD).floor() as i32, (y / ROAD).floor() as i32) { 0.13 * wx.wet * (0.6 + 0.8 * n(x / 130.0, y / 110.0, 63)) } else { 0.0 };
        (lie(x, y), Color::new(0.02, 0.04, 0.10, a + damp - a * damp))
    });
    // fresh snow, in patches at first (when the scenery is in tiles, `snow_cover` already laid it)
    if !crate::low::tiled() && wx.snow > 0.03 && biome() != 2 {
        let k = 0.95 - 0.5 * night;
        // no finer than the sheet can show
        let fine = (step * 2.2).max(70.0);
        sheet(m, wr, step, |x, y| {
            let c = n(x / 260.0, y / 230.0, 64) * 0.7 + n(x / fine, y / fine, 65) * 0.3;
            let road = smooth(16.0, 40.0, areas::road_dist(x, y)) * 0.7 + 0.3;
            let dry = if areas::hill(x, y) < 0.0 { 0.0 } else { 1.0 };
            (lie(x, y) + 0.05, Color::new(k, k * 1.02, (k * 1.06).min(1.0), 0.68 * road * dry * smooth(0.88 - wx.snow * 1.1, 1.24 - wx.snow * 1.1, c)))
        });
    }

    // fog in thin sheets, so houses and hills stand out of it
    let evening = smooth(0.17, 0.3, wx.clock) * smooth(0.9, 0.75, wx.clock) * (1.0 - wx.wind) * (1.0 - wx.rain);
    let mist = |x: f32, y: f32| {
        let mut k = wx.fog;
        if evening > 0.0 && biome() != 1 {
            for (cx, cy, r, s) in MISTY {
                k = k.max(s * evening * smooth(r, r * 0.4, (x / ROAD - cx).hypot(y / ROAD - cy)));
            }
        }
        k
    };
    let middle = (wr.x + wr.w / 2.0, wr.y + wr.h / 2.0);
    let hollow = evening > 0.0 && MISTY.iter().any(|h| (middle.0 / ROAD - h.0).hypot(middle.1 / ROAD - h.1) < h.2 + wr.w / ROAD);
    if wx.fog > 0.02 || hollow {
        let g = 0.9 - 0.55 * night;
        for (i, (h, a)) in [(9.0, 0.16), (24.0, 0.11), (44.0, 0.08), (70.0, 0.06)].into_iter().enumerate() {
            let s = i as f32;
            let (dx, dy) = (t * (9.0 + 4.0 * s), t * (2.0 - 2.5 * s));
            sheet(m, wr, step, |x, y| {
                let k = mist(x, y);
                if k <= 0.01 {
                    return (h, Color::new(g, g, g, 0.0));
                }
                let c = n((x - dx) / 430.0, (y - dy) / 260.0, 70 + i as i32) * 0.65 + n((x - dx * 1.6) / 150.0, (y - dy) / 110.0, 75 + i as i32) * 0.35;
                (ground(x, y) + h, Color::new(g * 0.97, g, g * 1.03, a * k * smooth(0.72 - 0.5 * k, 0.95 - 0.32 * k, c + 0.14)))
            });
        }
    }
    // sand racing along in streaks
    if wx.sand > 0.02 {
        let g = 1.0 - 0.6 * night;
        for (i, (h, a)) in [(5.0, 0.20), (20.0, 0.11), (46.0, 0.08)].into_iter().enumerate() {
            let sp = 210.0 + 90.0 * i as f32;
            sheet(m, wr, step, |x, y| {
                let c = n((x - t * sp) / 520.0, (y + x * 0.12) / 85.0, 80 + i as i32) * 0.6 + n((x - t * sp * 1.3) / 230.0, (y + x * 0.12) / 46.0, 84 + i as i32) * 0.4;
                (ground(x, y) + h, Color::new(0.83 * g, 0.63 * g, 0.38 * g, a * wx.sand * (0.35 + smooth(0.35, 0.75, c))))
            });
        }
    }

    // small things, spread over the view
    let len = tile(wr.w.max(wr.h));
    let part = (wr.w * wr.h / (len * len)).max(0.05);
    let spot = |i: i32, k: u32| (wrap(hsh(i, 3, k) * len, wr.x, len), wrap(hsh(i, 5, k) * len, wr.y, len));
    let seen = |x: f32, y: f32| y < wr.y + wr.h && x < wr.x + wr.w && x > 0.0 && y > 0.0 && x < WW && y < WH;
    // rings where drops land on fields and water (the city streets have their own)
    if wx.rain > 0.05 && wr.w < 2600.0 {
        for i in 0..(110.0 * wx.rain / part) as i32 {
            let ph = t * 1.7 + hsh(i, 1, 90);
            let (k, s) = (ph.fract(), ph.floor() as i32 % 997);
            let (x, y) = (wrap(hsh(i, s, 91) * len, wr.x, len), wrap(hsh(i, s, 92) * len, wr.y, len));
            if !seen(x, y) || areas::is_city((x / ROAD) as i32, (y / ROAD) as i32) {
                continue;
            }
            let (r, h) = (1.5 + k * 6.5, ground(x, y) + 0.7);
            let col = Color::new(0.78, 0.88, 1.0, (if areas::hill(x, y) < 0.0 { 0.5 } else { 0.3 }) * (1.0 - k));
            for q in 0..7 {
                let (a, b) = (q as f32 / 7.0 * TAU, (q + 1) as f32 / 7.0 * TAU);
                let p = |a: f32, r: f32| (x + a.cos() * r, y + a.sin() * r, h);
                veil(m, [p(a, r), p(b, r), p(b, r + 0.8), p(a, r + 0.8)], [col; 4]);
            }
        }
    }
    // the sun or the stars glinting on the water
    let glint = if night > 0.5 { (night - 0.5) * 2.0 * (1.0 - wx.cloud) } else { 0.6 * day * (1.0 - wx.cloud) } * (1.0 - wx.fog);
    if glint > 0.05 && wr.w < 4200.0 {
        for i in 0..(150.0 / part) as i32 {
            let (x, y) = spot(i, 95);
            if !seen(x, y) || areas::water(x, y) < 5.0 || areas::bridge(x, y) {
                continue;
            }
            let k = (t * (0.5 + hsh(i, 6, 95)) + hsh(i, 7, 95) * 9.0).sin().max(0.0).powi(4);
            let (w, h) = ((3.0 + 5.0 * hsh(i, 8, 95)) * (0.5 + 0.5 * k), ground(x, y) + 0.8);
            let col = if night > 0.5 { Color::new(0.85, 0.92, 1.0, 0.85 * k * glint) } else { Color::new(1.0, 1.0, 0.92, 0.8 * k * glint) };
            veil(m, [(x - w, y, h), (x, y - 0.8, h), (x + w, y, h), (x, y + 0.8, h)], [col; 4]);
        }
    }
    if night > 0.55 && !matches!(biome(), 1 | 2) && wx.rain < 0.3 && wx.wind < 0.7 && wr.w < 2600.0 {
        for i in 0..(90.0 / part) as i32 {
            let (x, y) = spot(i, 97);
            let (bx, by) = areas::block_at(x, y);
            if !seen(x, y) || areas::hill(x, y) > 40.0 || !matches!(areas::area(bx, by).kind, AK::Meadow | AK::Farm | AK::Forest | AK::Swamp | AK::Orchard | AK::Lavender | AK::Amber | AK::Delta | AK::Lake) {
                continue;
            }
            let s = i as f32;
            let k = (t * (0.7 + 0.6 * hsh(i, 9, 97)) + s).sin().max(0.0);
            if k > 0.05 {
                let (x, y) = (x + (t * 0.5 + s).sin() * 22.0, y + (t * 0.37 + s * 2.0).cos() * 16.0);
                let q = at(x, y, ground(x, y) + 9.0 + 8.0 * (t * 0.6 + s * 1.7).sin());
                m.e(&q, 0.0, 0.0, 0.0, 1.9, 1.9, 1.9, Color::new(0.85, 1.0, 0.35, k));
                m.disc(x, y, 9.0, ground(x, y) + 0.7, Color::new(0.8, 1.0, 0.3, 0.12 * k), true);
            }
        }
    }
    crate::more::bolts(m, wr, t, wx.storm);
    m.scenery = keep;
}

// ---------- in front of the camera ----------

/// Flat shapes collected into one draw call.
#[derive(Default)]
struct Ink(Vec<Vertex>);
impl Ink {
    fn quad(&mut self, p: [(f32, f32); 4], c: [Color; 4]) {
        for (p, c) in p.into_iter().zip(c) {
            self.0.push(Vertex { position: vec3(p.0, p.1, 0.0), uv: vec2(0.5, 0.5), color: c.into(), normal: Vec4::ZERO });
        }
    }
    /// A line that fades from one end to the other.
    fn streak(&mut self, a: (f32, f32), b: (f32, f32), w: f32, ca: Color, cb: Color) {
        let d = vec2(b.0 - a.0, b.1 - a.1).normalize_or_zero().perp() * w / 2.0;
        self.quad([(a.0 - d.x, a.1 - d.y), (b.0 - d.x, b.1 - d.y), (b.0 + d.x, b.1 + d.y), (a.0 + d.x, a.1 + d.y)], [ca, cb, cb, ca]);
    }
    /// A small square turned by `a`.
    fn bit(&mut self, x: f32, y: f32, w: f32, h: f32, a: f32, c: Color) {
        let (s, k) = a.sin_cos();
        let p = |u: f32, v: f32| (x + u * w * k - v * h * s, y + u * w * s + v * h * k);
        self.quad([p(-0.5, -0.5), p(0.5, -0.5), p(0.5, 0.5), p(-0.5, 0.5)], [c; 4]);
    }
    /// A wash over the whole screen, from the top colour to the bottom one.
    fn wash(&mut self, v: &View, top: Color, low: Color) {
        self.quad([(0.0, 0.0), (v.sw, 0.0), (v.sw, v.sh), (0.0, v.sh)], [top, top, low, low]);
    }
    fn draw(self) {
        for ch in self.0.chunks(3200) {
            let mut idx: Vec<u16> = Vec::with_capacity(ch.len() / 4 * 6);
            for q in 0..(ch.len() / 4) as u16 {
                let o = q * 4;
                idx.extend_from_slice(&[o, o + 1, o + 2, o, o + 2, o + 3]);
            }
            draw_mesh(&Mesh { vertices: ch.to_vec(), indices: idx, texture: None });
        }
    }
}

/// Falling and flying weather and the light in the air, over the finished picture and under the interface.
/// Every drop and flake has its own place in the world, so it slides past with the ground when the camera moves.
pub fn draw_weather(v: &View, t: f32, wx: &Weather, dark: f32) {
    let mut ink = Ink::default();
    let night = (dark / 0.6).clamp(0.0, 1.0);
    let day = 1.0 - night;
    let wr = v.world_rect();
    let px = (v.sh / 720.0).max(0.6);
    let len = tile(wr.w.max(wr.h));
    let part = (wr.w * wr.h / (len * len)).max(0.05);
    // (a third as much of it on Low graphics)
    let (thin, most) = if crate::low::low() { (0.34, 420.0) } else { (1.0, 2600.0) };
    let count = |n: f32, k: f32| (n * k * thin / part).min(most) as i32;
    // the slice of air the drops fall through
    let tall = v.dist() * 0.32;
    let on = |p: (f32, f32), r: f32| p.0 > -r && p.1 > -r && p.0 < v.sw + r && p.1 < v.sh + r;
    let place = |i: i32, k: u32, dx: f32, dy: f32| (wrap(hsh(i, 1, k) * len + dx, wr.x, len), wrap(hsh(i, 2, k) * len + dy, wr.y - tall * 0.2, len));

    // the light in the air
    if wx.fog > 0.01 {
        let g = 0.88 - 0.6 * night;
        ink.wash(v, Color::new(g, g * 1.02, g * 1.05, 0.15 * wx.fog), Color::new(g, g * 1.02, g * 1.05, 0.05 * wx.fog));
    }
    if wx.sand > 0.01 {
        let g = 1.0 - 0.65 * night;
        ink.wash(v, Color::new(0.80 * g, 0.58 * g, 0.32 * g, 0.15 * wx.sand), Color::new(0.80 * g, 0.58 * g, 0.32 * g, 0.07 * wx.sand));
    }
    if wx.rain > 0.01 {
        ink.wash(v, Color::new(0.42, 0.50, 0.60, 0.20 * wx.rain * (1.0 - 0.5 * night)), Color::new(0.2, 0.28, 0.4, 0.05 * wx.rain));
    }
    if wx.snowing > 0.01 {
        let g = 0.9 - 0.5 * night;
        ink.wash(v, Color::new(g * 0.96, g * 0.99, g * 1.05, 0.15 * wx.snowing), Color::new(g, g, g * 1.05, 0.04 * wx.snowing));
    }
    if wx.heat > 0.01 {
        ink.wash(v, Color::new(1.0, 0.80, 0.45, 0.15 * wx.heat * day), Color::new(1.0, 0.85, 0.5, 0.03 * wx.heat * day));
    }
    // long low sunbeams in the morning, and through the gaps after rain
    let sun = (wx.dawn().max(0.55 * wx.dusk()) * (1.0 - wx.cloud)).max(0.6 * smooth(0.0, 0.4, wx.rainbow) * day * (1.0 - wx.rain)) * (1.0 - wx.sand) * (1.0 - wx.fog * 0.4);
    if sun > 0.02 {
        for i in 0..6 {
            let s = i as f32;
            let w = v.sw * (0.05 + 0.09 * hsh(i, 1, 40));
            let x = wrap(hsh(i, 2, 40) * v.sw * 1.6 - v.cx * v.z * 0.15, -v.sw * 0.45, v.sw * 1.6);
            let a = 0.17 * sun * (0.7 + 0.3 * (t * 0.23 + s * 1.7).sin());
            let c = |a: f32| Color::new(1.0, 0.90, 0.64, a);
            let (dx, h) = (v.sh * 0.62, v.sh * 0.95);
            // two halves, so the edges are soft
            ink.quad([(x, -4.0), (x + w, -4.0), (x + w * 1.5 + dx, h), (x + dx, h)], [c(0.0), c(a), c(0.0), c(0.0)]);
            ink.quad([(x + w, -4.0), (x + w * 2.0, -4.0), (x + w * 3.0 + dx, h), (x + w * 1.5 + dx, h)], [c(a), c(0.0), c(0.0), c(0.0)]);
        }
    }
    if wx.rainbow > 0.0 && day > 0.4 {
        let a = 0.15 * smooth(0.0, 0.3, wx.rainbow) * smooth(1.0, 0.85, wx.rainbow) * day * (1.0 - wx.rain);
        let bands = [c(0xff5a4a), c(0xff9c3a), c(0xffe04a), c(0x6aea5a), c(0x4ac8ff), c(0x5a78ff), c(0xb068ff)];
        let (cx, cy, r0, bw) = (v.sw * 0.52, v.sh * 1.22, v.sh * 1.12, v.sh * 0.016);
        for (b, col) in bands.into_iter().enumerate() {
            let r = r0 - b as f32 * bw;
            for q in 0..40 {
                let ang = |q: i32| PI * (1.12 + 0.76 * q as f32 / 40.0);
                let al = |q: i32| rgba(col, a * (q as f32 / 40.0 * PI).sin().powf(0.6));
                let p = |q: i32, r: f32| (cx + ang(q).cos() * r, cy + ang(q).sin() * r);
                ink.quad([p(q, r), p(q + 1, r), p(q + 1, r - bw * 1.15), p(q, r - bw * 1.15)], [al(q), al(q + 1), al(q + 1), al(q)]);
            }
        }
    }
    // northern lights over the frozen north
    let clear = (1.0 - wx.cloud * 1.1).max(0.0) * (1.0 - wx.fog);
    let north = biome() == 2 || matches!(areas::area_at(v.cx, v.cy).kind, AK::Frost | AK::Timber | AK::Mountain);
    if north && night > 0.5 && clear > 0.05 {
        let k = (night - 0.5) * 2.0 * clear;
        for r in 0..3 {
            let s = r as f32;
            let at = |q: i32| {
                let u = q as f32 / 56.0;
                let y = v.sh * (0.17 + 0.10 * s) + v.sh * 0.05 * ((u * 5.0 + t * 0.11 + s * 2.0).sin() + 0.6 * (u * 11.0 - t * 0.17 + s).sin());
                let a = 0.62 * k * areas::noise(u * 9.0 + t * 0.10, t * 0.06 + s * 5.0, 44).powf(1.4) * (u * PI).sin().sqrt().max(0.0);
                (u * v.sw, y, a)
            };
            let tall = v.sh * (0.20 - 0.03 * s);
            let (low, high) = (Color::new(0.25, 1.0, 0.62, 1.0), if r == 1 { Color::new(0.75, 0.35, 1.0, 1.0) } else { Color::new(0.20, 0.55, 1.0, 1.0) });
            for q in 0..56 {
                let (a, b) = (at(q), at(q + 1));
                ink.quad([(a.0, a.1 - tall), (b.0, b.1 - tall), (b.0, b.1), (a.0, a.1)], [rgba(high, 0.0), rgba(high, 0.0), rgba(low, b.2), rgba(low, a.2)]);
                ink.quad([(a.0, a.1), (b.0, b.1), (b.0, b.1 + tall * 0.14), (a.0, a.1 + tall * 0.14)], [rgba(low, a.2), rgba(low, b.2), rgba(low, 0.0), rgba(low, 0.0)]);
            }
        }
    }
    // now and then a shooting star
    if night > 0.7 && clear > 0.4 {
        let q = (t / 21.0).floor();
        let k = (t - q * 21.0) / 0.9;
        let i = q as i32 % 9973;
        if k < 1.0 && hsh(i, 1, 48) < 0.7 {
            let (x, y) = (v.sw * (0.15 + 0.6 * hsh(i, 2, 48)), v.sh * (0.04 + 0.16 * hsh(i, 3, 48)));
            let (hx, hy) = (x + k * v.sw * 0.30, y + k * v.sh * 0.17);
            let col = Color::new(0.92, 0.97, 1.0, 0.9 * (k * PI).sin());
            ink.streak((hx - v.sw * 0.09, hy - v.sh * 0.051), (hx, hy), 2.4 * px, rgba(col, 0.0), col);
        }
    }

    // rain: a deep curtain of streaks, the near ones longer and brighter
    let lean = 0.10 + 0.34 * wx.wind;
    if wx.rain > 0.01 {
        let long = 30.0 / v.z.powf(0.55);
        for i in 0..count(520.0, wx.rain) {
            let sp = 1.5 + 0.7 * hsh(i, 3, 50);
            let p = (hsh(i, 4, 50) + t * sp).fract();
            let h = (1.0 - p) * tall;
            let (x, y) = place(i, 50, 0.0, 0.0);
            let x = x - lean * h;
            let l = long * (0.7 + 0.6 * hsh(i, 5, 50));
            let (a, b) = (v.proj(x - lean * l, y, h + l), v.proj(x, y, h));
            if !on((b.0, b.1), 40.0) {
                continue;
            }
            let al = (0.20 + 0.26 * (h / tall)) * (p * 12.0).min(1.0) * (0.75 + 0.25 * wx.rain);
            ink.streak((a.0, a.1), (b.0, b.1), (1.0 + 0.8 * h / tall) * px, Color::new(0.80, 0.88, 1.0, 0.0), Color::new(0.84, 0.91, 1.0, al));
        }
    }
    if wx.snowing > 0.01 {
        let gale = smooth(0.4, 0.9, wx.wind);
        for i in 0..count(460.0 + 260.0 * gale, wx.snowing) {
            // half of them ride a faster stream that only a blizzard brings
            let fast = i % 2 == 0;
            let sp = if fast { 0.42 } else { 0.17 } * (0.8 + 0.5 * hsh(i, 3, 52));
            let p = (hsh(i, 4, 52) + t * sp).fract();
            let h = (1.0 - p) * tall;
            let s = i as f32;
            let (x, y) = place(i, 52, (t * 0.9 + s).sin() * 9.0 + t * if fast { 60.0 } else { 14.0 }, (t * 0.7 + s * 1.3).cos() * 6.0);
            let (sx, sy, k) = v.proj(x - (0.15 + 1.5 * gale) * h, y, h);
            if !on((sx, sy), 8.0) {
                continue;
            }
            let w = ((1.5 + 2.6 * hsh(i, 6, 52)) * k).clamp(1.6 * px, 6.5 * px);
            let al = 0.85 * (p * 9.0).min(1.0) * ((1.0 - p) * 9.0).min(1.0) * (0.6 + 0.4 * hsh(i, 7, 52));
            let g = 1.0 - 0.18 * night;
            if gale > 0.3 && fast {
                ink.streak((sx - w * 3.0 * gale, sy - w * 1.1), (sx, sy), w * 0.8, Color::new(g, g, 1.0, 0.0), Color::new(g, g, 1.0, al));
            } else {
                ink.bit(sx, sy, w, w, t * 1.3 + s, Color::new(g, g, 1.0, al));
            }
        }
    }
    if wx.sand > 0.01 {
        for i in 0..count(260.0, wx.sand) {
            let sp = 420.0 + 360.0 * hsh(i, 3, 54);
            let h = 4.0 + hsh(i, 4, 54) * tall * 0.4;
            let (x, y) = place(i, 54, t * sp, (t * 2.0 + i as f32).sin() * 10.0);
            let (a, b) = (v.proj(x - 26.0 / v.z.sqrt(), y - 2.0, h), v.proj(x, y, h));
            if on((b.0, b.1), 40.0) {
                let al = 0.20 + 0.3 * hsh(i, 5, 54);
                ink.streak((a.0, a.1), (b.0, b.1), 1.5 * px, Color::new(0.92, 0.74, 0.48, 0.0), Color::new(0.96, 0.80, 0.55, al * (1.0 - 0.5 * night)));
            }
        }
    }
    // a windy day: leaves tumbling along, and pale gusts
    let gale = smooth(0.5, 1.0, wx.wind) * (1.0 - wx.sand) * (1.0 - 0.6 * wx.rain) * (1.0 - wx.snowing);
    if gale > 0.02 {
        let cols: [Color; 4] = match biome() {
            1 => [c(0xc8a468), c(0xa8844c), c(0x8a7a48), c(0xd8bc88)],
            2 => [c(0xeef4fa), c(0xdce8f4), c(0x4a7a5a), c(0xeef4fa)],
            3 => [c(0x4ab04a), c(0x7ac84a), c(0xff8ab0), c(0x3a9050)],
            _ => [c(0x7ab04a), c(0xd8a030), c(0xc06a2c), c(0x5a9040)],
        };
        for i in 0..count(80.0, gale) {
            let s = i as f32;
            let sp = 150.0 + 130.0 * hsh(i, 3, 56);
            let (x, y) = place(i, 56, t * sp, t * sp * 0.22 + (t * 1.4 + s).sin() * 26.0);
            let h = 12.0 + (hsh(i, 4, 56) + 0.35 * (t * 1.1 + s * 2.0).sin()).abs() * 90.0;
            let (sx, sy, k) = v.proj(x, y, h);
            if on((sx, sy), 10.0) {
                let w = (4.6 * k).clamp(2.2 * px, 9.0 * px);
                let turn = (t * 7.0 + s * 1.9).sin();
                ink.bit(sx, sy, w, w * (0.25 + 0.5 * turn.abs()), t * 3.0 + s, darken(cols[i as usize % 4], 0.45 * night));
            }
        }
        for i in 0..10 {
            let life = t * 0.32 + hsh(i, 3, 57) * 7.0;
            let (k, q) = (life.fract(), life.floor() as i32 % 997);
            let (x0, y0) = (wrap(hsh(i, q, 58) * len, wr.x, len), wrap(hsh(i, q, 59) * len, wr.y, len));
            let run = 420.0 / v.z.sqrt();
            let at = |u: f32| v.proj(x0 + u * run, y0 + u * run * 0.2 + (u * 7.0 + i as f32).sin() * 14.0, 40.0);
            for e in 0..14 {
                let u = k * 1.6 - 0.6 + e as f32 / 14.0 * 0.6;
                let (a, b) = (at(u), at(u + 0.6 / 14.0));
                let al = 0.20 * gale * (e as f32 / 14.0 * PI).sin() * (k * PI).sin();
                ink.streak((a.0, a.1), (b.0, b.1), 1.8 * px, Color::new(1.0, 1.0, 1.0, al), Color::new(1.0, 1.0, 1.0, al));
            }
        }
    }
    ink.draw();
}

/// Self-test: every map gets sensible weather, in a sensible order, and its effects stay mild.
pub fn check() -> Vec<String> {
    let mut bad = vec![];
    let keep = biome();
    for b in 0..4 {
        set_biome(b);
        let mut wx = Weather::default();
        let mut time = [0.0f32; 9];
        let mut was = WK::Clear;
        for i in 0..4 * 3600 * 5 {
            wx.step(0.2);
            time[wx.now as usize] += 0.2;
            if i < 450 && wx.now != WK::Clear {
                bad.push(format!("map {b}: did not start clear"));
                break;
            }
            if wx.now != was {
                if wx.now == WK::Rain && !matches!(was, WK::Cloudy | WK::Storm) || wx.now == WK::Storm && !matches!(was, WK::Rain | WK::Snow) {
                    bad.push(format!("map {b}: {:?} after {was:?}", wx.now));
                }
                was = wx.now;
            }
            for k in [wx.speed(), wx.sight(), wx.heat_mult(), wx.deal_mult()] {
                if !(0.799..=1.201).contains(&k) {
                    bad.push(format!("map {b}: effect {k}"));
                }
            }
            if [wx.fall, wx.storm, wx.fog, wx.wind, wx.cloud, wx.wet, wx.snow].iter().any(|v| !(0.0..=1.0).contains(v)) || wx.speed() > 1.0 {
                bad.push(format!("map {b}: strength out of range {wx:?}"));
            }
            if bad.len() > 5 {
                break;
            }
        }
        let all: f32 = time.iter().sum();
        println!("weather on map {b}: {}", KINDS.iter().filter(|k| time[**k as usize] > 0.0).map(|k| format!("{} {:.0}%", k.name(), time[*k as usize] / all * 100.0)).collect::<Vec<_>>().join(", "));
    }
    set_biome(keep);
    bad
}

// ---------- saving (see save.rs) ----------
save_enum!(WK { Clear = 0, Cloudy = 1, Rain = 2, Storm = 3, Fog = 4, Wind = 5, Snow = 6, Dust = 7, Heat = 8 });
save_struct!(Weather { now, next, left, fall, storm, fog, wind, cloud, wet, snow, rain, snowing, sand, heat, rainbow, clock, drift, begun });
