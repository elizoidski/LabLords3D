//! Graphics levels, and the Low one: made for Chromebooks and old laptops, and what a new player starts on.
//!
//! On High every brick in view is worked out again for every frame. On Low and Medium the land and the city are worked
//! out once, in tiles of 2 x 2 blocks, kept on the graphics card and only made anew when something on them changes. Each
//! corner is kept in its daytime and its night colour and the card blends the two. Crew, cars and gang buildings are
//! still drawn live. Nothing far away is left out: it is only drawn with fewer bricks. Medium adds the glow (post.rs),
//! smooth edges, all the rain and snow, and shows the small bricks from further away.
use crate::areas;
use crate::blocky::*;
use crate::city::City;
use crate::defs::*;
use crate::render::*;
use macroquad::models::Vertex;
use macroquad::prelude::*;
use miniquad::{BlendFactor, BlendState, BlendValue, BufferId, BufferLayout, BufferSource, BufferType, BufferUsage, Comparison, Equation, PassAction, Pipeline, PipelineParams, ShaderMeta, TextureId, UniformBlockLayout, UniformsSource, VertexAttribute, VertexFormat};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering::Relaxed};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Gfx {
    Low = 0,
    Medium = 1,
    High = 2,
    /// for the very cheapest computers (its number came last, so that choices kept earlier still mean the same)
    Ultra = 3,
}
/// From lightest to heaviest.
pub const LEVELS: [(Gfx, &str); 4] = [(Gfx::Ultra, "Ultra Low"), (Gfx::Low, "Low"), (Gfx::Medium, "Medium"), (Gfx::High, "High")];
static LEVEL: AtomicU8 = AtomicU8::new(0);
static CHOSEN: AtomicBool = AtomicBool::new(false);

pub fn gfx() -> Gfx {
    match LEVEL.load(Relaxed) {
        1 => Gfx::Medium,
        2 => Gfx::High,
        3 => Gfx::Ultra,
        _ => Gfx::Low,
    }
}
pub fn name() -> &'static str {
    LEVELS.iter().find(|l| l.0 == gfx()).unwrap().1
}
/// The next level up, and from the top back to the lightest.
pub fn next() -> Gfx {
    let i = LEVELS.iter().position(|l| l.0 == gfx()).unwrap();
    LEVELS[(i + 1) % LEVELS.len()].0
}
/// Low or lighter: buildings, flags and signs stand still. What shoots still moves.
pub fn low() -> bool {
    matches!(gfx(), Gfx::Low | Gfx::Ultra)
}
/// The lightest level: a smaller picture, fewer bricks, no traffic, passers-by, animals or weather.
pub fn ultra() -> bool {
    gfx() == Gfx::Ultra
}
/// Is the scenery kept in tiles?
pub fn tiled() -> bool {
    gfx() != Gfx::High
}
/// Where the choice is kept (not in the saved game, since it belongs to the computer).
#[cfg(not(target_arch = "wasm32"))]
fn file() -> std::path::PathBuf {
    std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_default().join("LabLords3D.graphics")
}
/// Use the level chosen last time; Low the first time. LL_GFX=0..3 is for tests.
pub fn start() {
    #[cfg(target_arch = "wasm32")]
    let n = crate::web::graphics();
    #[cfg(not(target_arch = "wasm32"))]
    let n = std::env::var("LL_GFX").ok().or_else(|| std::fs::read_to_string(file()).ok()).and_then(|s| {
        let s = s.trim().to_lowercase();
        LEVELS.iter().find(|l| l.1.to_lowercase() == s).map(|l| l.0 as u8).or_else(|| s.parse().ok())
    });
    let n = n.filter(|n| *n < 4);
    CHOSEN.store(n.is_some(), Relaxed);
    LEVEL.store(n.unwrap_or(0), Relaxed);
}
/// Did the player ever pick a level?
pub fn chosen() -> bool {
    CHOSEN.load(Relaxed)
}
pub fn choose(g: Gfx) {
    CHOSEN.store(true, Relaxed);
    LEVEL.store(g as u8, Relaxed);
    #[cfg(target_arch = "wasm32")]
    crate::web::keep_graphics(g as u8);
    #[cfg(not(target_arch = "wasm32"))]
    if std::env::var("LL_TEST").is_err() {
        let _ = std::fs::write(file(), name());
    }
}

/// Tiles are this wide.
pub const TILE: f32 = ROAD * 2.0;
/// Most quads in one draw (the corners are numbered with 16 bits).
const QUADS: usize = 16_000;
/// The frozen moment that moving scenery is drawn at.
pub const STILL: f32 = 40.0;

/// One corner in a tile.
#[repr(C)]
#[derive(Clone, Copy)]
struct Corner {
    p: Vec3Raw,
    uv: [f32; 2],
    day: [u8; 4],
    night: [u8; 4],
}
type Vec3Raw = [f32; 3];

#[repr(C)]
struct Uniforms {
    proj: Mat4,
    /// how far into the night, how much lightning
    sky: [f32; 2],
    alpha: f32,
}

struct Tile {
    sig: u64,
    used: u64,
    /// buffer and number of quads: the solid ones, then the see-through ones
    solid: Vec<(BufferId, i32)>,
    clear: Vec<(BufferId, i32)>,
    /// the buildings that stand on it
    has: Vec<u32>,
}
/// A building that stands still, made part of its tile on Low.
pub struct House {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub what: What,
}
pub enum What {
    Built(crate::builds::Look),
    /// a storefront nobody bought yet
    Lot(u8),
}

/// What stands on the map and matters to the scenery around it.
#[derive(Default)]
pub struct Plan {
    pub solid: Vec<Rect>,
    pub hot: Vec<(f32, f32)>,
    pub lamps: Vec<(f32, f32, f32, Color, f32)>,
    /// place and fingerprint of each of these
    pub marks: Vec<(f32, f32, u64)>,
    pub houses: Vec<House>,
    /// place and fingerprint of what only changes the tile it is on
    pub own: Vec<(f32, f32, u64)>,
}

/// A tile: column, row and how close it is seen from (0 far, 1 near, 2 very near).
type Key = (i32, i32, u8);

/// What the tiles in view should look like now.
pub struct Now<'a> {
    pub taken: &'a [u8],
    pub decor: &'a [Decor],
    pub night: f32,
    pub snow: f32,
}

pub struct Low {
    tiles: HashMap<Key, Tile>,
    sigs: HashMap<(i32, i32), u64>,
    pub plan: Plan,
    pub plan_t: f64,
    look: (usize, u8),
    frame: u64,
    baked: [Pipeline; 2],
    live: Pipeline,
    /// draws only what is hidden behind something
    ghost: Pipeline,
    index: BufferId,
    /// buffers for what is drawn live, one set per frame in turn
    pool: [Vec<BufferId>; 3],
    next: usize,
    v: Vec<Vertex>,
    a: Vec<Vertex>,
    pub built: usize,
    /// tiles in view that nothing has been made for yet, as after a jump across the map
    pub gaps: Vec<(i32, i32)>,
    no_tiles: bool,
    /// quads in all tiles together
    held: usize,
}
impl Drop for Low {
    fn drop(&mut self) {
        self.clear();
        let c = ctx();
        for b in self.pool.iter().flatten().chain([&self.index]) {
            c.delete_buffer(*b);
        }
        for p in [self.baked[0], self.baked[1], self.live, self.ghost] {
            c.delete_pipeline(p);
        }
    }
}
impl Tile {
    fn quads(&self) -> usize {
        self.solid.iter().chain(&self.clear).map(|b| b.1 as usize).sum()
    }
}

const VERT: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 day;
attribute vec4 night;
varying vec2 uv;
varying lowp vec4 color;
uniform mat4 Projection;
uniform vec2 Sky;
uniform float Alpha;
void main() {
    gl_Position = Projection * vec4(position, 1.0);
    vec4 c = mix(day, night, Sky.x) / 255.0;
    color = vec4(min(c.rgb * (1.0 + Sky.y), 1.0), c.a * Alpha);
    uv = texcoord;
}"#;
const VERT_LIVE: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 day;
varying vec2 uv;
varying lowp vec4 color;
uniform mat4 Projection;
uniform vec2 Sky;
uniform float Alpha;
void main() {
    gl_Position = Projection * vec4(position, 1.0);
    color = vec4(day.rgb, day.a * Alpha) / 255.0;
    uv = texcoord;
}"#;
const FRAG: &str = r#"#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying vec2 uv;
varying lowp vec4 color;
uniform sampler2D Texture;
void main() {
    gl_FragColor = color * vec4(texture2D(Texture, uv).rgb, 1.0);
}"#;

fn mix64(h: u64, v: u64) -> u64 {
    let x = (h ^ v).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x ^ (x >> 29)
}
pub fn print(parts: &[u64]) -> u64 {
    parts.iter().fold(0x51_7c_c1, |h, v| mix64(h, *v))
}

fn ctx() -> &'static mut dyn miniquad::RenderingBackend {
    unsafe { get_internal_gl().quad_context }
}

/// How closely a zoom level is drawn: 0 far, 1 near, 2 very near.
pub fn near(z: f32) -> u8 {
    let s = steps();
    if z < s[1] { 0 } else if z < s[2] { 1 } else { 2 }
}
/// The closest zoom each of those is drawn at, and the furthest there is.
fn steps() -> [f32; 4] {
    if ultra() { [0.35, 1.7, 2.9, 3.0] } else if low() { [0.35, 1.25, 2.1, 3.0] } else { [0.35, 0.72, 1.5, 3.0] }
}

impl Low {
    pub fn new() -> Low {
        let c = ctx();
        let blend = BlendState::new(Equation::Add, BlendFactor::Value(BlendValue::SourceAlpha), BlendFactor::OneMinusValue(BlendValue::SourceAlpha));
        let mut pipe = |vert: &str, blend: Option<BlendState>, test: Comparison, baked: bool| {
            let meta = ShaderMeta {
                images: vec!["Texture".into()],
                uniforms: UniformBlockLayout {
                    uniforms: vec![miniquad::UniformDesc::new("Projection", miniquad::UniformType::Mat4), miniquad::UniformDesc::new("Sky", miniquad::UniformType::Float2), miniquad::UniformDesc::new("Alpha", miniquad::UniformType::Float1)],
                },
            };
            let sh = c.new_shader(miniquad::ShaderSource::Glsl { vertex: vert, fragment: FRAG }, meta).expect("low shader");
            let mut at = vec![VertexAttribute::new("position", VertexFormat::Float3), VertexAttribute::new("texcoord", VertexFormat::Float2), VertexAttribute::new("day", VertexFormat::Byte4)];
            if baked {
                at.push(VertexAttribute::new("night", VertexFormat::Byte4));
            }
            let stride = if baked { size_of::<Corner>() } else { size_of::<Vertex>() } as i32;
            // (miniquad only tests depth at all when depth_write is on; `mask` holds back the writing)
            c.new_pipeline(&[BufferLayout { stride, ..Default::default() }], &at, sh, PipelineParams { depth_test: test, depth_write: true, color_blend: blend, ..Default::default() })
        };
        let baked = [pipe(VERT, None, Comparison::LessOrEqual, true), pipe(VERT, Some(blend), Comparison::LessOrEqual, true)];
        let live = pipe(VERT_LIVE, Some(blend), Comparison::LessOrEqual, false);
        let ghost = pipe(VERT_LIVE, Some(blend), Comparison::Greater, false);
        let idx: Vec<u16> = (0..QUADS as u32).flat_map(|q| [0, 1, 2, 0, 2, 3].map(|k| (q * 4 + k) as u16)).collect();
        let index = c.new_buffer(BufferType::IndexBuffer, BufferUsage::Immutable, BufferSource::slice(&idx));
        Low {
            tiles: HashMap::new(),
            sigs: HashMap::new(),
            plan: Plan::default(),
            plan_t: -1.0,
            look: (9, 9),
            frame: 0,
            baked,
            live,
            ghost,
            index,
            pool: [vec![], vec![], vec![]],
            next: 0,
            v: vec![],
            a: vec![],
            built: 0,
            gaps: vec![],
            no_tiles: std::env::var("LL_GAPS").is_ok(),
            held: 0,
        }
    }
    /// Give every tile's memory back.
    pub fn clear(&mut self) {
        for (_, t) in self.tiles.drain() {
            free(&t);
        }
        self.plan_t = -1.0;
        self.held = 0;
    }

    /// Note what stands where, so that only the tiles it touches are made anew.
    pub fn set_plan(&mut self, plan: Plan, taken: &[u8]) {
        self.sigs.clear();
        for &(x, y, h) in &plan.marks {
            // a building clears, lights and lowers what is around it
            let lo = |v: f32, r: f32| ((v - r) / TILE).floor() as i32;
            for j in lo(y, 330.0)..=lo(y, -430.0) {
                for i in lo(x, 330.0)..=lo(x, -330.0) {
                    let s = self.sigs.entry((i, j)).or_default();
                    *s = s.wrapping_add(h);
                }
            }
        }
        for &(x, y, h) in &plan.own {
            let s = self.sigs.entry(((x / TILE).floor() as i32, (y / TILE).floor() as i32)).or_default();
            *s = s.wrapping_add(h);
        }
        for (i, t) in taken.iter().enumerate().filter(|t| *t.1 != 0) {
            let (bx, by) = ((i % areas::LN) as i32, (i / areas::LN) as i32);
            let s = self.sigs.entry((bx / 2, by / 2)).or_default();
            *s = s.wrapping_add(print(&[7, i as u64, *t as u64]));
        }
        self.plan = plan;
    }

    /// Bring the tiles in view up to date, a few at a time. Returns the ones to draw.
    pub fn update(&mut self, v: &View, now: &Now) -> Vec<Key> {
        self.frame += 1;
        if self.look != (biome(), gfx() as u8) {
            self.clear();
            self.look = (biome(), gfx() as u8);
        }
        let hour = if now.night < 0.1 { 0u8 } else if now.night < 0.5 { 1 } else { 2 };
        let snow = (now.snow * 3.0).round() as u64;
        let slope = (tilt() * 8.0).round() as u64;
        let near = near(v.z);
        let wr = v.world_rect();
        let mut seen: Vec<(i32, i32)> = vec![];
        let lo = |a: f32| (a / TILE).floor() as i32;
        // past the edge of the map the land goes on as far as the picture does
        for j in lo((wr.y - 60.0).max(-3900.0))..=lo((wr.y + wr.h + 260.0).min(WH + 3900.0)) {
            let (y0, y1) = (j as f32 * TILE, (j + 1) as f32 * TILE);
            let half = v.half_width(y0.clamp(wr.y, wr.y + wr.h)).max(v.half_width(y1.clamp(wr.y, wr.y + wr.h))) + 130.0;
            for i in lo(v.cx - half)..=lo(v.cx + half) {
                seen.push((i, j));
            }
        }
        seen.sort_by_key(|&(i, j)| (((i as f32 + 0.5) * TILE - v.cx).powi(2) + ((j as f32 + 0.5) * TILE - v.cy).powi(2)) as i64);
        let sig = |s: &Low, k: Key| print(&[s.sigs.get(&(k.0, k.1)).copied().unwrap_or(0), hour as u64, snow, slope]);
        let t0 = get_time();
        let first = self.tiles.is_empty();
        let mut out = vec![];
        self.built = 0;
        self.gaps.clear();
        for &(i, j) in &seen {
            let k = (i, j, near);
            let want = sig(self, k);
            let have = self.tiles.get(&k).map(|t| t.sig);
            if have != Some(want) {
                // another version of the same tile will do for a moment
                let other = have.is_some() || (0..3).any(|n| self.tiles.contains_key(&(i, j, n)));
                let spent = get_time() - t0;
                // LL_GAPS: the tiles are never made, to look at what fills in for them
                if self.no_tiles {
                } else if first || if other { spent < 0.004 && self.built < if ultra() { (self.frame % 2) as usize } else { 3 } } else { spent < 0.04 } {
                    self.make(k, want, hour, now, v);
                }
            }
            let pick = [near, 0, 1, 2].into_iter().map(|n| (i, j, n)).find(|k| self.tiles.contains_key(k));
            if let Some(k) = pick {
                self.tiles.get_mut(&k).unwrap().used = self.frame;
                out.push(k);
            } else {
                self.gaps.push((i, j));
            }
        }
        // when nothing was needed, get ready what zooming all the way out from here would show, nearest first
        if self.built == 0 && self.frame % if ultra() { 6 } else { 3 } == 0 && !self.no_tiles {
            let all = View { z: 0.35, ..*v };
            let far = all.world_rect();
            let span = lo(all.half_width(far.y)) + 1;
            let (ci, cj) = (lo(v.cx), lo(v.cy));
            let todo = (lo(far.y).max(0)..=lo(far.y + far.h).min(15))
                .flat_map(|j| ((ci - span).max(0)..=(ci + span).min(15)).map(move |i| (i, j, 0)))
                .filter(|&(i, j, _)| ((i as f32 + 0.5) * TILE - v.cx).abs() < all.half_width((j as f32 + 0.5) * TILE) + TILE)
                .filter(|k| self.tiles.get(k).map(|t| t.sig) != Some(sig(self, *k)))
                .min_by_key(|k| (k.0 - ci).pow(2) + (k.1 - cj).pow(2));
            if let Some(k) = todo {
                let want = sig(self, k);
                self.make(k, want, hour, now, v);
            }
        }
        // about 45 MB is enough for any view: what was seen longest ago goes first
        while self.held > if ultra() { 220_000 } else { 400_000 } {
            let Some(old) = self.tiles.iter().filter(|(_, t)| t.used < self.frame).min_by_key(|(_, t)| t.used).map(|(k, _)| *k) else { break };
            let t = self.tiles.remove(&old).unwrap();
            self.held -= t.quads();
            free(&t);
        }
        out
    }

    fn make(&mut self, k: Key, sig: u64, hour: u8, now: &Now, v: &View) {
        self.built += 1;
        let r = Rect::new(k.0 as f32 * TILE, k.1 as f32 * TILE, TILE, TILE);
        // a camera that looks at the middle of the tile, as low as it gets at this distance
        let (s, c) = tilt().sin_cos();
        let closest = steps()[k.2 as usize + 1];
        let high = v.dist() * v.z / closest * s;
        let eye = vec3(r.x + TILE / 2.0, high, r.y + TILE / 2.0 + high * c / s);
        let night = [0.0, 0.35, 0.9][hour as usize];
        bake_for(Some(tilt()));
        let mut day: [Vec<Vertex>; 2] = [vec![], vec![]];
        for dark in [false, true] {
            let mut m = M::tile(eye, night, dark, std::mem::take(&mut self.v), std::mem::take(&mut self.a));
            self.scenery(&mut m, r, k.2.min(1), eye, now);
            #[cfg(feature = "clip")]
            crate::clip::pause();
            if dark {
                (self.v, self.a) = (std::mem::take(&mut m.v), std::mem::take(&mut m.a));
            } else {
                day = [std::mem::take(&mut m.v), std::mem::take(&mut m.a)];
            }
        }
        bake_for(None);
        let ctx = ctx();
        let mut put = |day: &[Vertex], dark: &[Vertex]| -> Vec<(BufferId, i32)> {
            debug_assert_eq!(day.len(), dark.len());
            day.chunks(QUADS * 4)
                .zip(dark.chunks(QUADS * 4))
                .map(|(a, b)| {
                    let mut list: Vec<Corner> = Vec::with_capacity(a.len());
                    for (a, b) in a.chunks_exact(4).zip(b.chunks_exact(4)) {
                        // studs repeat, so the numbers can stay small (weak graphics chips lose track of big ones)
                        let o = a.iter().fold(vec2(f32::MAX, f32::MAX), |o, v| o.min(v.uv)).floor();
                        for (a, b) in a.iter().zip(b) {
                            list.push(Corner { p: a.position.to_array(), uv: (a.uv - o).to_array(), day: a.color, night: b.color });
                        }
                    }
                    (ctx.new_buffer(BufferType::VertexBuffer, BufferUsage::Immutable, BufferSource::slice(&list)), list.len() as i32 / 4)
                })
                .collect()
        };
        let t = Tile { sig, used: self.frame, solid: put(&day[0], &self.v), clear: put(&day[1], &self.a), has: self.plan.houses.iter().filter(|h| r.contains(vec2(h.x, h.y))).map(|h| h.id).collect() };
        let [mut a, mut b] = day;
        a.clear();
        b.clear();
        self.v.clear();
        self.a.clear();
        // (keep the bigger pair of lists for the next tile)
        if a.capacity() > self.v.capacity() {
            self.v = a;
        }
        if b.capacity() > self.a.capacity() {
            self.a = b;
        }
        self.held += t.quads();
        if let Some(old) = self.tiles.insert(k, t) {
            self.held -= old.quads();
            free(&old);
        }
    }

    /// Everything that stands still on one tile.
    fn scenery(&self, m: &mut M, r: Rect, lod: u8, eye: Vec3, now: &Now) {
        let (bx0, by0) = ((r.x / ROAD) as i32, (r.y / ROAD) as i32);
        let n = areas::LN as i32;
        let on = |bx: i32, by: i32| bx >= 0 && by >= 0 && bx < n && by < n;
        for by in by0 - 1..by0 + 3 {
            for bx in bx0 - 1..bx0 + 3 {
                if on(bx, by) {
                    crate::world3d::block_lamps(m, bx, by, lod, STILL);
                }
            }
        }
        for &(x, y, rad, col, k) in &self.plan.lamps {
            if x + rad > r.x && x - rad < r.x + r.w && y + rad > r.y && y - rad < r.y + r.h {
                m.light(x, y, rad, col, k);
            }
        }
        m.scenery = true;
        if ultra() {
            m.rough = if lod == 0 { 7.0 } else { 3.0 };
        }
        crate::land::tile(m, r, STILL, lod);
        let mut sink = HashMap::new();
        let mut city = City { scare: vec![], solid: vec![], hot: vec![], eye, sink: &mut sink, dt: 1000.0, t: STILL, lod, taken: now.taken, wet: 0.0, snow: (now.snow * 3.0).round() / 3.0, rec: None };
        for by in by0..by0 + 2 {
            for bx in bx0..bx0 + 2 {
                if !on(bx, by) {
                    continue;
                }
                let wide = Rect::new(bx as f32 * ROAD - 210.0, by as f32 * ROAD - 340.0, ROAD + 420.0, ROAD + 380.0);
                city.solid = self.plan.solid.iter().copied().filter(|r| r.overlaps(&wide)).collect();
                city.hot = self.plan.hot.iter().copied().filter(|p| wide.contains(vec2(p.0, p.1))).collect();
                city.streets(m, bx, by);
                crate::land::roads(m, bx, by, lod);
                if areas::is_city(bx, by) {
                    city.block(m, bx, by);
                } else {
                    crate::land::wild(&mut city, m, bx, by);
                }
            }
        }
        if lod > 0 {
            for d in now.decor.iter().filter(|d| r.contains(vec2(d.x, d.y))) {
                if !self.plan.solid.iter().any(|s| d.x + 14.0 > s.x && d.x - 14.0 < s.x + s.w && d.y + 14.0 > s.y && d.y - 14.0 < s.y + s.h) {
                    crate::life::draw_decor(m, d, lod);
                }
            }
        }
        crate::weather::snow_cover(m, r, city.snow);
        m.scenery = false;
        for h in self.plan.houses.iter().filter(|h| r.contains(vec2(h.x, h.y))) {
            match &h.what {
                What::Built(k) => crate::world3d::house(m, h.x, h.y, k),
                What::Lot(k) => crate::world3d::lot(m, h.x, h.y, *k, STILL),
            }
        }
    }

    /// Draw one frame: the tiles, then what moves. `crew` and `plan` mark the parts of the live lists (solid and
    /// see-through corners) that also have to show where something stands in front of them.
    pub fn draw(&mut self, tiles: &[Key], m: &mut M, crew: [std::ops::Range<usize>; 2], tex: &Texture2D, cam: &Camera3D, night: f32, flash: f32) {
        let tex = tex.raw_miniquad_id();
        let proj = cam.matrix();
        unsafe { get_internal_gl().flush() };
        let ctx = ctx();
        match &cam.render_target {
            Some(rt) => ctx.begin_pass(Some(rt.render_pass.raw_miniquad_id()), PassAction::Nothing),
            None => macroquad::window::begin_screen_pass(ctx, PassAction::Nothing),
        }
        self.next = (self.next + 1) % self.pool.len();
        let mut used = 0;
        let uni = |alpha: f32| Uniforms { proj, sky: [night, flash], alpha };
        mask(true);
        self.tiles_pass(ctx, tiles, false, tex, &uni(1.0));
        let [cv, ca] = crew;
        let whole = |r: std::ops::Range<usize>, n: usize| r.start.min(n)..r.end.min(n);
        let (cv, ca) = (whole(cv, m.v.len()), whole(ca, m.a.len()));
        self.live(ctx, &m.v[..cv.start], self.live, tex, &uni(1.0), &mut used);
        self.live(ctx, &m.v[cv.end..], self.live, tex, &uni(1.0), &mut used);
        mask(false);
        self.live(ctx, &m.v[cv.clone()], self.ghost, tex, &uni(0.45), &mut used);
        mask(true);
        self.live(ctx, &m.v[cv], self.live, tex, &uni(1.0), &mut used);
        mask(false);
        self.tiles_pass(ctx, tiles, true, tex, &uni(1.0));
        self.live(ctx, &m.a[ca], self.ghost, tex, &uni(0.45), &mut used);
        self.live(ctx, &m.a, self.live, tex, &uni(1.0), &mut used);
        mask(true);
        ctx.end_render_pass();
        m.v.clear();
        m.a.clear();
    }
    fn tiles_pass(&self, ctx: &mut dyn miniquad::RenderingBackend, tiles: &[Key], clear: bool, tex: TextureId, u: &Uniforms) {
        ctx.apply_pipeline(&self.baked[clear as usize]);
        ctx.apply_uniforms(UniformsSource::table(u));
        for t in tiles.iter().filter_map(|k| self.tiles.get(k)) {
            for &(b, n) in if clear { &t.clear } else { &t.solid } {
                ctx.apply_bindings_from_slice(&[b], self.index, &[tex]);
                ctx.draw(0, n * 6, 1);
            }
        }
    }
    fn live(&mut self, ctx: &mut dyn miniquad::RenderingBackend, list: &[Vertex], pipe: Pipeline, tex: TextureId, u: &Uniforms, used: &mut usize) {
        if list.is_empty() {
            return;
        }
        const PART: usize = 2048 * 4;
        ctx.apply_pipeline(&pipe);
        ctx.apply_uniforms(UniformsSource::table(u));
        for ch in list.chunks(PART) {
            let pool = &mut self.pool[self.next];
            if *used == pool.len() {
                pool.push(ctx.new_buffer(BufferType::VertexBuffer, BufferUsage::Stream, BufferSource::empty::<Vertex>(PART)));
            }
            let b = pool[*used];
            *used += 1;
            ctx.buffer_update(b, BufferSource::slice(ch));
            ctx.apply_bindings_from_slice(&[b], self.index, &[tex]);
            ctx.draw(0, (ch.len() / 4 * 6) as i32, 1);
        }
    }
    /// LL_TILES: how long every tile of the map takes to make, and how big it gets.
    pub fn measure(&mut self, v: &View, now: &Now) {
        #[cfg(feature = "clip")]
        if let Ok(gap) = std::env::var("LL_CLIP") {
            let gap = gap.parse().unwrap_or(0.03);
            for near in 0..2 {
                let mut sum = HashMap::new();
                for (i, j) in (0..256).map(|k| (k % 16, k / 16)) {
                    crate::clip::start();
                    self.make((i, j, near), 0, 2, now, v);
                    crate::clip::finish(&mut sum, gap);
                }
                let mut all: Vec<_> = sum.into_iter().collect();
                all.sort_by(|a, b| b.1.1.total_cmp(&a.1.1));
                for ((a, b), (n, area, p)) in all {
                    println!("CLIP{near} {area:>9.0} {n:>6}x  {a} | {b}  at {:.0},{:.0} h{:.1}", p.x, p.z, p.y);
                }
            }
            self.clear();
            return;
        }
        for near in 0..2 {
            let mut all: Vec<(f64, usize, i32, i32)> = vec![];
            for j in 0..16 {
                for i in 0..16 {
                    let t = get_time();
                    self.make((i, j, near), 0, 2, now, v);
                    all.push(((get_time() - t) * 1000.0, self.quads(&[(i, j, near)]), i, j));
                }
            }
            all.sort_by(|a, b| b.0.total_cmp(&a.0));
            let (ms, n) = all.iter().fold((0.0, 0), |s, a| (s.0 + a.0, s.1 + a.1));
            eprintln!("tiles seen {}: {:.2} ms each, slowest {:?}, {} quads in all", ["from afar", "close up"][near as usize], ms / all.len() as f64, &all[..4], n);
        }
        self.clear();
    }
    /// The buildings that are part of these tiles, so they are not drawn again.
    pub fn holds(&self, k: &[Key]) -> std::collections::HashSet<u32> {
        k.iter().filter_map(|k| self.tiles.get(k)).flat_map(|t| t.has.iter().copied()).collect()
    }
    pub fn quads(&self, k: &[Key]) -> usize {
        k.iter().filter_map(|k| self.tiles.get(k)).map(Tile::quads).sum()
    }
}

fn free(t: &Tile) {
    let c = ctx();
    for b in t.solid.iter().chain(&t.clear) {
        c.delete_buffer(b.0);
    }
}
fn mask(on: bool) {
    unsafe { miniquad::gl::glDepthMask(on as _) }
}
