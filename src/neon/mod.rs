//! The neon city behind the title, the menu and the loading screens: the same city as in the Wallpaper Engine
//! wallpaper, rebuilt here so that it is part of the game.
//!
//! `kit.rs` has the bricks, `city.rs` all that stands still (and its light, worked out once), `cast.rs` all that moves,
//! `shaders.rs` the shaders. This file puts them on the graphics card and draws.
//!
//! There are two ways to draw it. On Medium and High everything is drawn anew for every frame, with mirrored streets
//! and glow. On Low and Ultra Low (and when the computer turns out to be too slow) the city is painted once into a
//! picture, and only what moves is drawn on top, hidden behind the buildings where it should be.
mod cast;
mod city;
mod kit;
mod shaders;

use crate::low::{self, Gfx};
use cast::{Cast, Look, Moment};
use city::City;
use kit::{clamp, *};
use macroquad::prelude::*;
use miniquad::{BlendFactor, BlendState, BufferId, BufferLayout, BufferSource, BufferType, BufferUsage, Comparison, CullFace, Equation, FilterMode as Filter, PassAction, Pipeline, PipelineParams, RenderPass as Pass, RenderingBackend, ShaderId, ShaderMeta, ShaderSource, TextureFormat, TextureId, TextureParams, TextureSource, UniformBlockLayout, UniformDesc, UniformType, UniformsSource, VertexAttribute, VertexFormat, VertexStep};
use std::cell::RefCell;

/// The LAB LORDS sign: four shapes (glow and face of each word), made from the wallpaper's lettering.
const SIGN: &[u8] = include_bytes!("sign.bin");
/// The two LED boards share one picture: the blimp's in the upper half, the roof's in the lower.
const BOARD: (usize, usize) = (192, 96);
/// A small beat, as fast as the game's music.
const BEAT: f32 = 104.0 / 60.0;

// ---------- the light of each world ----------
#[derive(Clone, Copy)]
struct Mood {
    /// top, middle, low, horizon, then the sun from top to bottom
    sky: [C3; 6],
    amb: [C3; 2],
    rim: [C3; 2],
    key: C3,
    cloud: C3,
    /// place and size of the sun, and its glow
    disc: V4,
    /// stars, fog, how strong the lamps are, how much the clouds glow, rain, snow
    n: [f32; 6],
}
/// Harbor City at sunset, Dust Valley under a red sun, Frostline at midnight in the snow, Jungle Port in warm rain.
fn mood(biome: usize) -> Mood {
    let m = |sky: [u32; 6], amb: [u32; 2], ak: f32, rim: [u32; 2], rk: f32, key: u32, kk: f32, cloud: u32, disc: V4, n: [f32; 6]| Mood { sky: sky.map(c), amb: amb.map(|h| mul(c(h), ak)), rim: rim.map(|h| mul(c(h), rk)), key: mul(c(key), kk), cloud: c(cloud), disc, n };
    match biome {
        1 => m([0x1c0a3c, 0x8a1450, 0xff4a1c, 0xffc040, 0xff3a2a, 0xffa82a], [0x9a5a90, 0x5a2038], 0.4, [0xff3a4a, 0x4a8aff], 0.46, 0xffb080, 0.72, 0xb8402a, [0.0, 0.205, 0.215, 0.3], [0.5, 0.0007, 0.88, 0.3, 0.0, 0.0]),
        2 => m([0x040828, 0x0a1a6a, 0x2a2ab8, 0x1a9ae8, 0xf4fbff, 0x8ad8ff], [0x3a5ad8, 0x20245a], 0.32, [0xb02eff, 0x18d0ff], 0.45, 0x8ab0ff, 0.45, 0x3a50d0, [0.0, 0.205, 0.2, 0.22], [1.0, 0.0006, 1.0, 0.16, 0.0, 1.0]),
        3 => m([0x04102c, 0x083e5c, 0x0ea07c, 0x9cf060, 0xfff6a8, 0x5cffa8], [0x4a90b8, 0x143c40], 0.36, [0xff2ea0, 0x20ffb0], 0.42, 0xb8ffd8, 0.5, 0x187a72, [0.0, 0.205, 0.205, 0.24], [0.5, 0.0007, 0.95, 0.22, 0.8, 0.0]),
        _ => m([0x0b0740, 0x2a14a8, 0xb01ca0, 0xff7a2a, 0xff2f9a, 0xff8a1f], [0x8088ff, 0x3a2480], 0.4, [0xff2ea0, 0x1fb4ff], 0.42, 0xffd0b8, 0.72, 0xb03ac0, [0.0, 0.205, 0.215, 0.26], [0.6, 0.00062, 0.85, 0.3, 0.0, 0.0]),
    }
}
impl Mood {
    fn toward(&mut self, to: &Mood, k: f32) {
        let m3 = |a: &mut C3, b: &C3| *a = mix(*a, *b, k);
        self.sky.iter_mut().zip(&to.sky).for_each(|(a, b)| m3(a, b));
        self.amb.iter_mut().zip(&to.amb).for_each(|(a, b)| m3(a, b));
        self.rim.iter_mut().zip(&to.rim).for_each(|(a, b)| m3(a, b));
        m3(&mut self.key, &to.key);
        m3(&mut self.cloud, &to.cloud);
        self.disc.iter_mut().zip(&to.disc).for_each(|(a, b)| *a = lerp(*a, *b, k));
        self.n.iter_mut().zip(&to.n).for_each(|(a, b)| *a = lerp(*a, *b, k));
    }
}

// ---------- the crowned flask, brick by brick, as in the game's badge ----------
const MAP: [&[u8; 13]; 13] = [b"...G..G..G...", b"...G..G..G...", b"...GGGGGGG...", b"...GbGrGbG...", b"....WWWWW....", b".....nnn.....", b".....nnn.....", b"....WnnnW....", b"...WnnnnnW...", b"..WlllllllW..", b".WlllllllllW.", b"WlllllllllllW", b".WlllllllllW."];
const CELL: f32 = 16.6;
struct Cell {
    x: i32,
    y: i32,
    z: i32,
    ch: u8,
    front: bool,
    /// has a stud on top
    top: bool,
}
struct Flask {
    cells: Vec<Cell>,
    /// column, height, speed
    bubbles: [(i32, f32, f32); 9],
    n: i32,
}
impl Flask {
    fn new() -> Flask {
        let mut cells = vec![];
        for (r, row) in MAP.iter().enumerate() {
            for (k, &ch) in row.iter().enumerate().filter(|q| *q.1 != b'.') {
                // the body is five bricks deep, the neck three
                let half = if r > 4 && r <= 6 { 1 } else { 2i32 };
                for d in -half..=half {
                    let spike = r < 2 && d.abs() != 2 && (d.abs() == 1 || (k != 3 && k != 9));
                    let inside = d.abs() != half && !b"GW".contains(&ch) && r > 3;
                    if !spike && !inside {
                        cells.push(Cell { x: k as i32 - 6, y: 12 - r as i32, z: d, ch, front: d.abs() == half, top: false });
                    }
                }
            }
        }
        let has: std::collections::HashSet<_> = cells.iter().map(|q| (q.x, q.y, q.z)).collect();
        cells.iter_mut().for_each(|q| q.top = !has.contains(&(q.x, q.y + 1, q.z)));
        Flask { cells, bubbles: [(0, 99.0, 0.0); 9], n: 0 }
    }
    fn luck(&mut self) -> f32 {
        self.n += 1;
        rnd(self.n, 5, 41)
    }
    fn draw(&mut self, l: &mut Live, t: f32, dt: f32, turn: f32, bands: &[f32; 16]) {
        let level = 5.0 + bands[0] * 1.7 + bands[1] * 1.3 + (t * 0.6).sin() * 0.3;
        for i in 0..self.bubbles.len() {
            self.bubbles[i].1 += self.bubbles[i].2 * dt;
            if self.bubbles[i].1 > level + 0.4 {
                let [a, b, k, m] = [0; 4].map(|_| self.luck());
                self.bubbles[i] = (if m < 0.4 { 5 + (k * 2.99) as i32 } else { 1 + (k * 10.99) as i32 }, -1.0 - a * 5.0, 1.4 + b * 2.2);
            }
        }
        let acc = c(0x7dff4a);
        let pale = mix(acc, [1.0, 1.0, 0.75], 0.72);
        let deep = [acc[0] * 0.1, acc[1] * 0.42, acc[2] * 0.3 + acc[1] * 0.06];
        let (s, co) = turn.sin_cos();
        let axes = |w: f32, h: f32| ([co * w, 0.0, -s * w], [0.0, h, 0.0], [s * w, 0.0, co * w]);
        let place = |q: &Cell, y: f32| {
            let (x, z) = (q.x as f32 * CELL, q.z as f32 * CELL);
            [x * co + z * s, 160.0 + y * CELL, -430.0 - x * s + z * co]
        };
        for q in &self.cells {
            let (k, y) = ((q.x + 6) as f32, q.y as f32);
            let (col, glow) = match q.ch {
                b'l' | b'n' => {
                    let top = if q.ch == b'n' { level } else { 4.0 + clamp((level - 4.0) * 3.0 + 0.8 + (t * 1.7 + k * 0.8).sin() * 0.3) };
                    let on = clamp(top - y + 0.15);
                    if on <= 0.0 {
                        (c(0x3a86c8), 0.34)
                    } else if q.front && self.bubbles.iter().any(|b| b.0 == k as i32 && b.1.round() == y) {
                        (pale, 1.9)
                    } else {
                        let h = y / 5.0;
                        let band = bands[(q.x.unsigned_abs() * 2) as usize];
                        let g = (1.0 + 0.6 * band + 0.12 * (t * 1.4 + k + y * 1.7).sin()) * on;
                        (mix(mix(deep, acc, clamp(0.08 + h * 1.05 + 0.16 * (t * 2.2 + k * 1.3 + y * 2.1).sin())), pale, clamp(h - 0.72) * 1.6), g.max(0.76))
                    }
                }
                b'W' => (c(0xd8f0ff), 0.34),
                b'G' => (c(0xffc21a), 0.62 + 0.5 * (1.0 - (fract(t * 0.11) * 40.0 - 6.0 - k - y * 0.7).abs() * 0.8).max(0.0)),
                ch => (c(if ch == b'b' { 0x22b8ff } else { 0xff1f4a }), 1.7 + 0.5 * (t * 3.0 + k).sin()),
            };
            let (x, up, z) = axes(CELL, CELL);
            l.b.push(Brick { x, y: up, z, o: place(q, y + 0.5), c: col, m: [glow, 1.0] });
            if q.top {
                let (x, up, z) = axes(CELL * 0.29, CELL * 0.22);
                let col = match q.ch {
                    b'n' => [0.2, 0.9, 0.12],
                    b'G' => c(0xffc21a),
                    _ => c(0xd8f0ff),
                };
                l.r.push(Brick { x, y: up, z, o: place(q, y + 1.11), c: col, m: [0.34, 1.0] });
            }
        }
    }
}

// ---------- the LED boards ----------
const NEWS: [&str; 13] = ["QUILL HACKED THIS SIGN", "BEAKER THE CAT MISSING? NO. HE IS NAPPING", "POLICE SAY EVERYTHING IS FINE", "NIGHT MARKET OPEN TILL LATE", "COW REPORTED OVER HARBOR CITY", "BIG OTIS BANNED FROM BUFFET", "WHO RUNS THIS CITY? YOU DO", "DR. CRANE DENIES GLOWING", "SKEETER OFFERS WISDOM FOR ONE SANDWICH", "RACCOON DENIES EVERYTHING", "LOST: ONE ORANGE BEANIE. ASK FOR SKEETER", "WALLPAPER PROMOTED TO MAIN MENU", "PRESS ANY KEY. ANY. KEY."];
struct Board {
    px: Vec<u8>,
    last: i32,
    cash: u64,
    /// who the news is about: the leader picked in the menu
    boss: String,
}
impl Board {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, col: u32) {
        for yy in y.max(0)..(y + h).min(BOARD.1 as i32) {
            for xx in x.max(0)..(x + w).min(BOARD.0 as i32) {
                let i = (yy as usize * BOARD.0 + xx as usize) * 4;
                self.px[i..i + 4].copy_from_slice(&[(col >> 16) as u8, (col >> 8) as u8, col as u8, 255]);
            }
        }
    }
    /// Letters `k` dots thick with their left edge at `x`; in the middle when there is no `x`.
    fn text(&mut self, s: &str, x: Option<i32>, y: i32, k: i32, col: u32) {
        let w = (s.chars().count() as i32 * 4 - 1) * k;
        let x = x.unwrap_or((BOARD.0 as i32 - w) / 2);
        for (cx, cy, n) in runs(s) {
            self.rect(x + cx as i32 * k, y + cy as i32 * k, n as i32 * k, k, col);
        }
    }
    /// True when the picture has changed.
    fn draw(&mut self, t: f32) -> bool {
        let f = (t * 15.0) as i32;
        if f == self.last {
            return false;
        }
        self.last = f;
        self.cash += (rnd(f, 3, 0) * 9.0) as u64;
        self.rect(0, 0, BOARD.0 as i32, BOARD.1 as i32, 0x05030c);
        let k = t % 34.0;
        if k > 24.5 {
            let n = (t / 34.0) as usize;
            // (every other time it is about you)
            let own = ["SEEN BUYING SUSPICIOUSLY MANY FLASKS", "DENIES OWNING THE CITY. YET.", "VOTED BEST DRESSED ON THE BLOCK", "SAYS THE CAT DID IT"][n / 2 % 4];
            let own = format!("{} {own}", self.boss);
            let s = if n % 2 == 0 && !self.boss.is_empty() { own.as_str() } else { NEWS[n % NEWS.len()] };
            self.rect(0, 48, 192, 14, 0xff1f3a);
            self.text("CITY NEWS", None, 50, 2, 0xffffff);
            let w = s.len() as f32 * 20.0;
            self.text(s, Some((192.0 - (k - 24.5) / 9.5 * (w + 192.0)) as i32), 67, 5, 0xffd84a);
        } else if k > 12.0 {
            let digits = self.cash.to_string();
            let s: String = digits.char_indices().flat_map(|(i, d)| [(i > 0 && (digits.len() - i) % 3 == 0).then_some(','), Some(d)]).flatten().collect();
            let k = (184 / (s.len() as i32 * 4 + 3)).clamp(2, 6);
            self.text("CASH", None, 51, 2, 0xffc63d);
            self.text(&format!("${s}"), None, 79 - k * 5 / 2, k, 0x6bff3a);
        } else {
            self.text("OWN THE", None, 51, 3, 0x35e8ff);
            self.text("CITY", None, 69, 5, 0xff4ae0);
        }
        if t % 16.0 < 9.6 {
            let h = t * 40.0 % 360.0 / 60.0;
            let [r, g, b] = [5.0, 3.0, 1.0].map(|n: f32| {
                let k = (n + h) % 6.0;
                (255.0 * (1.0 - 0.76 * clamp(k.min(4.0 - k)))) as u32
            });
            self.text("LAB LORDS", None, 12, 5, r << 16 | g << 8 | b);
        } else {
            self.text("OWN THE CITY", None, 14, 4, 0xffd23a);
        }
        true
    }
}

// ---------- on the graphics card ----------
#[repr(C)]
struct Uni {
    vp: [f32; 16],
    m2: [f32; 16],
    u: [V4; 24],
}
#[derive(Clone, Copy)]
struct Target {
    pass: Pass,
    tex: TextureId,
    w: u32,
    h: u32,
}
/// The pictures that hold bright light: the mirror, the city, and the steps of the glow.
struct Chain {
    /// the mirror, and the same made smoother
    refl: Option<[Target; 2]>,
    main: Target,
    down: Vec<Target>,
    up: Vec<Target>,
}
struct Pipes {
    still: [Pipeline; 2],
    hide: Pipeline,
    lively: Pipeline,
    live: [Pipeline; 2],
    sky: Pipeline,
    ground: Pipeline,
    spr: Pipeline,
    beam: Pipeline,
    fall: Pipeline,
    down: Pipeline,
    up: Pipeline,
    fin: Pipeline,
    copy: Pipeline,
    all: Vec<Pipeline>,
}
/// A buffer that is filled anew for every frame, and grows when it has to.
struct Stream {
    b: BufferId,
    room: usize,
    n: i32,
}
impl Stream {
    fn new<T>(ctx: &mut dyn RenderingBackend, room: usize) -> Stream {
        Stream { b: ctx.new_buffer(BufferType::VertexBuffer, BufferUsage::Stream, BufferSource::empty::<T>(room)), room, n: 0 }
    }
    fn fill<T>(&mut self, ctx: &mut dyn RenderingBackend, v: &[T]) {
        if v.len() > self.room {
            ctx.delete_buffer(self.b);
            *self = Stream::new::<T>(ctx, v.len() * 3 / 2);
        }
        if !v.is_empty() {
            ctx.buffer_update(self.b, BufferSource::slice(v));
        }
        self.n = v.len() as i32;
    }
}
struct Gpu {
    p: Pipes,
    /// all that stands still, then the blimp's board; numbers of corners
    vb: BufferId,
    ib: BufferId,
    still_n: i32,
    /// the parts of it that blink and shine
    lively: BufferId,
    lively_n: i32,
    /// one brick, one tube, one flat square and the triangle that fills the picture
    unit: BufferId,
    unit_ix: BufferId,
    cube: [i32; 2],
    tube: [i32; 2],
    full: BufferId,
    flat: BufferId,
    flat_ix: BufferId,
    bricks: Stream,
    tubes: Stream,
    low: Stream,
    air: Stream,
    beams: Stream,
    drops: BufferId,
    volume: TextureId,
    board: TextureId,
}

fn target(ctx: &mut dyn RenderingBackend, w: u32, h: u32, samples: i32, depth: bool) -> Target {
    use miniquad::gl::*;
    let (w, h) = (w.max(2), h.max(2));
    let params = |format, sample_count| TextureParams { width: w, height: h, format, sample_count, min_filter: Filter::Linear, mag_filter: Filter::Linear, ..Default::default() };
    let col = ctx.new_render_texture(params(TextureFormat::RGBA16F, samples));
    let deep = depth.then(|| {
        let d = ctx.new_render_texture(params(TextureFormat::Depth, samples));
        // (24 bits instead of 16, as in macroquad's render_target_ex)
        if samples > 1 {
            unsafe { glRenderbufferStorageMultisample(GL_RENDERBUFFER, samples, GL_DEPTH_COMPONENT24, w as _, h as _) };
        } else {
            #[allow(irrefutable_let_patterns)]
            let miniquad::RawId::OpenGl(id) = (unsafe { ctx.texture_raw_id(d) }) else { return d };
            unsafe {
                glBindTexture(GL_TEXTURE_2D, id);
                glTexImage2D(GL_TEXTURE_2D, 0, GL_DEPTH_COMPONENT24 as _, w as _, h as _, 0, GL_DEPTH_COMPONENT, GL_UNSIGNED_INT, std::ptr::null());
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_NEAREST as _);
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST as _);
                glBindTexture(GL_TEXTURE_2D, 0);
            }
        }
        d
    });
    if samples > 1 {
        let tex = ctx.new_render_texture(params(TextureFormat::RGBA16F, 1));
        Target { pass: ctx.new_render_pass_mrt(&[col], Some(&[tex]), deep), tex, w, h }
    } else {
        Target { pass: ctx.new_render_pass_mrt(&[col], None, deep), tex: col, w, h }
    }
}
fn mask(on: bool) {
    unsafe { miniquad::gl::glDepthMask(on as _) }
}
/// Can this graphics card draw into it?
fn works(ctx: &mut dyn RenderingBackend, t: &Target) -> bool {
    use miniquad::gl::*;
    ctx.begin_pass(Some(t.pass), PassAction::Nothing);
    let ok = unsafe { glCheckFramebufferStatus(GL_FRAMEBUFFER) } == GL_FRAMEBUFFER_COMPLETE;
    ctx.end_render_pass();
    ok
}
impl Chain {
    fn new(ctx: &mut dyn RenderingBackend, w: u32, h: u32, samples: i32, refl: f32) -> Option<Chain> {
        let part = |k: f32| ((w as f32 * k).round() as u32, (h as f32 * k).round() as u32);
        let main = target(ctx, w, h, samples, true);
        let (rw, rh) = part(refl);
        let mut s = Chain { refl: (refl > 0.0).then(|| [target(ctx, rw, rh, 1, true), target(ctx, rw / 2, rh / 2, 1, false)]), main, down: vec![], up: vec![] };
        for i in 0..6 {
            let (w, h) = part(0.5f32.powi(i + 1));
            s.down.push(target(ctx, w, h, 1, false));
            if i < 5 {
                s.up.push(target(ctx, w, h, 1, false));
            }
        }
        if works(ctx, &s.main) && works(ctx, &s.down[0]) {
            return Some(s);
        }
        s.free(ctx);
        None
    }
    fn free(self, ctx: &mut dyn RenderingBackend) {
        for t in self.refl.into_iter().flatten().chain([self.main]).chain(self.down).chain(self.up) {
            ctx.delete_render_pass(t.pass);
        }
    }
}

type Attr = (&'static str, VertexFormat, usize);
const CORNER: &[Attr] = &[("aPos", VertexFormat::Float3, 0), ("aNor", VertexFormat::Float3, 0), ("aCol", VertexFormat::Float3, 0), ("aFace", VertexFormat::Float4, 0), ("aMat", VertexFormat::Float4, 0)];
const BRICK: &[Attr] = &[("aPos", VertexFormat::Float4, 0), ("aNor", VertexFormat::Float3, 0), ("iX", VertexFormat::Float3, 1), ("iY", VertexFormat::Float3, 1), ("iZ", VertexFormat::Float3, 1), ("iO", VertexFormat::Float3, 1), ("iCol", VertexFormat::Float3, 1), ("iMat", VertexFormat::Float2, 1)];
const SPRITE: &[Attr] = &[("aPos", VertexFormat::Float4, 0), ("iA", VertexFormat::Float4, 1), ("iB", VertexFormat::Float4, 1), ("iC", VertexFormat::Float4, 1)];
const BEAM: &[Attr] = &[("aPos", VertexFormat::Float3, 0), ("aUV", VertexFormat::Float2, 0), ("aCol", VertexFormat::Float4, 0)];
const DROP: &[Attr] = &[("aPos", VertexFormat::Float4, 0), ("iS", VertexFormat::Float4, 1)];
const FULL: &[Attr] = &[("aPos", VertexFormat::Float2, 0)];

fn shader(ctx: &mut dyn RenderingBackend, vert: &str, frag: &[&str], images: &[&str]) -> Option<ShaderId> {
    const ES: &str = "#version 300 es\nprecision highp float;\nprecision highp sampler2D;\n";
    let heads: &[&str] = if cfg!(target_arch = "wasm32") { &[ES] } else { &["#version 330\n", "#version 150\n", "#version 130\n", ES] };
    let mut why = String::new();
    for head in heads {
        let v = [head, shaders::COMMON, vert].concat();
        let f = [&[head, shaders::COMMON], frag].concat().concat();
        let meta = ShaderMeta { images: images.iter().map(|s| s.to_string()).collect(), uniforms: UniformBlockLayout { uniforms: vec![UniformDesc::new("VP", UniformType::Mat4), UniformDesc::new("M2", UniformType::Mat4), UniformDesc::new("U", UniformType::Float4).array(24)] } };
        match ctx.new_shader(ShaderSource::Glsl { vertex: &v, fragment: &f }, meta) {
            Ok(s) => return Some(s),
            Err(e) => why = format!("{e:?}"),
        }
    }
    eprintln!("The neon city's shaders do not work here: {why}");
    None
}
fn pipe(ctx: &mut dyn RenderingBackend, s: ShaderId, attrs: &[Attr], params: PipelineParams) -> Pipeline {
    let mut bufs = vec![BufferLayout::default()];
    if attrs.iter().any(|a| a.2 == 1) {
        bufs.push(BufferLayout { step_func: VertexStep::PerInstance, ..Default::default() });
    }
    let attrs: Vec<_> = attrs.iter().map(|a| VertexAttribute::with_buffer(a.0, a.1, a.2)).collect();
    ctx.new_pipeline(&bufs, &attrs, s, params)
}
impl Pipes {
    fn new(ctx: &mut dyn RenderingBackend) -> Option<Pipes> {
        use shaders::*;
        let still = shader(ctx, STILL_VERT, &[GRADE, AIR, BRICK_FRAG], &["uVolume", "uScreen"])?;
        let live = shader(ctx, LIVE_VERT, &[GRADE, AIR, BRICK_FRAG], &["uVolume", "uScreen"])?;
        let sky = shader(ctx, FULL_VERT, &[GRADE, AIR, SKY_FRAG], &["uVolume"])?;
        let ground = shader(ctx, GROUND_VERT, &[GRADE, AIR, GROUND_FRAG], &["uVolume", "uRefl"])?;
        let spr = shader(ctx, SPR_VERT, &[GRADE, SPR_FRAG], &[])?;
        let beam = shader(ctx, BEAM_VERT, &[BEAM_FRAG], &[])?;
        let fall = shader(ctx, FALL_VERT, &[FALL_FRAG], &[])?;
        let down = shader(ctx, FULL_VERT, &[DOWN_FRAG], &["tA"])?;
        let up = shader(ctx, FULL_VERT, &[UP_FRAG], &["tA", "tB"])?;
        let fin = shader(ctx, FULL_VERT, &[GRADE, FINAL_FRAG], &["tA", "tB"])?;
        let copy = shader(ctx, FULL_VERT, &[COPY_FRAG], &["tA"])?;
        let solid = |cull| PipelineParams { cull_face: cull, depth_test: Comparison::LessOrEqual, depth_write: true, ..Default::default() };
        let clear = |to| PipelineParams { depth_test: Comparison::LessOrEqual, depth_write: true, color_blend: Some(BlendState::new(Equation::Add, BlendFactor::One, to)), ..Default::default() };
        let over = BlendFactor::OneMinusValue(miniquad::BlendValue::SourceAlpha);
        let flat = PipelineParams::default();
        // (seen in the mirror, the front of a brick turns the other way round)
        let mut s = Pipes {
            still: [CullFace::Back, CullFace::Front].map(|f| pipe(ctx, still, CORNER, solid(f))),
            hide: pipe(ctx, still, CORNER, PipelineParams { color_write: (false, false, false, false), ..solid(CullFace::Back) }),
            lively: pipe(ctx, still, CORNER, solid(CullFace::Back)),
            // (miniquad only looks at the depth when it may also write it; `mask` holds the writing back)
            live: [CullFace::Back, CullFace::Front].map(|f| pipe(ctx, live, BRICK, solid(f))),
            sky: pipe(ctx, sky, FULL, solid(CullFace::Nothing)),
            ground: pipe(ctx, ground, FULL, solid(CullFace::Nothing)),
            spr: pipe(ctx, spr, SPRITE, clear(over)),
            beam: pipe(ctx, beam, BEAM, clear(BlendFactor::One)),
            fall: pipe(ctx, fall, DROP, clear(over)),
            down: pipe(ctx, down, FULL, flat),
            up: pipe(ctx, up, FULL, flat),
            fin: pipe(ctx, fin, FULL, flat),
            copy: pipe(ctx, copy, FULL, flat),
            all: vec![],
        };
        s.all = [&s.still[..], &s.live[..], &[s.hide, s.lively, s.sky, s.ground, s.spr, s.beam, s.fall, s.down, s.up, s.fin, s.copy]].concat();
        Some(s)
    }
}

/// The sign's four shapes, in the colours of the wallpaper. Gives how many corners the first word has.
fn sign(s: &mut Still) -> usize {
    let mut words = [0; 2];
    let mut at = 0;
    let mut take = |n: usize| {
        at += n;
        &SIGN[at - n..at]
    };
    let int = |b: &[u8]| u16::from_le_bytes([b[0], b[1]]);
    for (scale, y0, wide, glow, [low, high], [k_out, k_in]) in [(0.66, 106.0, 215.0, 0x4aff1e, [0xd8ffb0, 0xffffff], [2.3, 1.9]), (0.6, 57.0, 357.1, 0xff1fa8, [0xffa020, 0xfff0b0], [2.3, 1.7])] {
        for inner in [false, true] {
            let (nv, ni) = (int(take(2)) as usize, int(take(2)) as usize);
            let first = s.v.len() as u32;
            for b in take(nv * 9).chunks(9) {
                let p = [0, 2, 4].map(|i| int(&b[i..]) as i16 as f32 / 64.0);
                let n = [6, 7, 8].map(|i| b[i] as i8 as f32 / 127.0);
                let face = n[2] > 0.5;
                let (col, k, z, anim) = if inner { (mix(c(low), c(high), clamp(p[1] / 72.0)), k_in, -361.0, 0.0) } else { (c(glow), k_out, -364.0, 4.0) };
                s.v.push(Corner { p: [p[0] * scale - wide * scale / 2.0, p[1] * scale + y0, p[2] + z], n, c: col, f: [500.0; 4], m: [1.0, if face { k } else { k * 0.4 }, 0.0, anim] });
            }
            s.ix.extend(take(ni * 2).chunks(2).map(|b| first + int(b) as u32));
            words[(scale < 0.63) as usize] += nv;
        }
    }
    words[0]
}

impl Gpu {
    fn new(ctx: &mut dyn RenderingBackend, city: &City) -> Option<Gpu> {
        let p = Pipes::new(ctx)?;
        let mut s = Still { v: city.s.v.clone(), ix: city.s.ix.clone(), solids: vec![] };
        sign(&mut s);
        let lively: Vec<u32> = s.ix.chunks(3).filter(|t| {
            let m = s.v[t[0] as usize].m;
            m[0] == 4.0 || m[0] == 6.0 || m[0] == 1.0 && m[3] > 0.0
        }).flatten().copied().collect();
        let still_n = s.ix.len() as i32;
        s.quad([[-49.0, 0.0, 0.0], [49.0, 0.0, 0.0], [49.0, 24.5, 0.0], [-49.0, 24.5, 0.0]], [0.0, 0.0, 1.0], [0.0; 3], 98.0, 24.5, [6.0, 0.0, 0.0, 0.0]);
        let fixed = |ctx: &mut dyn RenderingBackend, v: &[f32]| ctx.new_buffer(BufferType::VertexBuffer, BufferUsage::Immutable, BufferSource::slice(v));
        let index = |ctx: &mut dyn RenderingBackend, v: &[u32]| ctx.new_buffer(BufferType::IndexBuffer, BufferUsage::Immutable, BufferSource::slice(v));
        // one brick, then one tube
        let (mut v, mut ix): (Vec<f32>, Vec<u32>) = (vec![], vec![]);
        for (n, u, w) in [([1, 0, 0], [0, 0, -1], [0, 1, 0]), ([-1, 0, 0], [0, 0, 1], [0, 1, 0]), ([0, 1, 0], [1, 0, 0], [0, 0, -1]), ([0, -1, 0], [1, 0, 0], [0, 0, 1]), ([0, 0, 1], [1, 0, 0], [0, 1, 0]), ([0, 0, -1], [-1, 0, 0], [0, 1, 0])] {
            let k = v.len() as u32 / 7;
            for (a, b) in [(-1, -1), (1, -1), (1, 1), (-1, 1)] {
                v.extend([0, 1, 2].map(|i| (n[i] + u[i] * a + w[i] * b) as f32 * 0.5));
                v.push(0.0);
                v.extend(n.map(|x| x as f32));
            }
            ix.extend([0, 1, 2, 0, 2, 3].map(|i| k + i));
        }
        let cube = [0, ix.len() as i32];
        const SEG: usize = 14;
        for i in 0..SEG {
            let (a, b) = (i as f32 / SEG as f32 * std::f32::consts::TAU, (i + 1) as f32 / SEG as f32 * std::f32::consts::TAU);
            let k = v.len() as u32 / 7;
            for (q, y) in [(b, -0.5), (a, -0.5), (a, 0.5), (b, 0.5)] {
                v.extend([q.cos(), y, q.sin(), 1.0, q.cos(), 0.0, q.sin()]);
            }
            for (r, q, y) in [(0.0, a, 0.5), (1.0, b, 0.5), (1.0, a, 0.5), (0.0, a, -0.5), (1.0, a, -0.5), (1.0, b, -0.5)] {
                v.extend([q.cos() * r, y, q.sin() * r, 1.0, 0.0, y * 2.0, 0.0]);
            }
            ix.extend([0, 1, 2, 0, 2, 3, 4, 5, 6, 7, 8, 9].map(|i| k + i));
        }
        let tube = [cube[1], ix.len() as i32 - cube[1]];
        let drops: Vec<f32> = (0..2600 * 4).map(|i| rnd(i, 77, 0)).collect();
        let picture = |ctx: &mut dyn RenderingBackend, w: usize, h: usize, by: &[u8]| ctx.new_texture(miniquad::TextureAccess::Static, TextureSource::Bytes(by), TextureParams { width: w as u32, height: h as u32, min_filter: Filter::Linear, mag_filter: Filter::Linear, ..Default::default() });
        Some(Gpu {
            p,
            vb: ctx.new_buffer(BufferType::VertexBuffer, BufferUsage::Immutable, BufferSource::slice(&s.v)),
            ib: index(ctx, &s.ix),
            still_n,
            lively: index(ctx, &lively),
            lively_n: lively.len() as i32,
            unit: fixed(ctx, &v),
            unit_ix: index(ctx, &ix),
            cube,
            tube,
            full: fixed(ctx, &[-1.0, -1.0, 3.0, -1.0, -1.0, 3.0]),
            flat: fixed(ctx, &[-0.5, -0.5, 0.0, 0.0, 0.5, -0.5, 0.0, 0.0, 0.5, 0.5, 0.0, 0.0, -0.5, 0.5, 0.0, 0.0]),
            flat_ix: index(ctx, &(0..10).flat_map(|k| [0, 1, 2, 0, 2, 3].map(|i| k * 4 + i)).collect::<Vec<u32>>()),
            bricks: Stream::new::<Brick>(ctx, 4000),
            tubes: Stream::new::<Brick>(ctx, 1200),
            low: Stream::new::<Spr>(ctx, 200),
            air: Stream::new::<Spr>(ctx, 1600),
            beams: Stream::new::<[f32; 9]>(ctx, 20),
            drops: fixed(ctx, &drops),
            volume: picture(ctx, city::VN[0] * city::COLS, city::VN[1] * city::ROWS, &city::bake(city)),
            board: picture(ctx, BOARD.0, BOARD.1, &vec![0; BOARD.0 * BOARD.1 * 4]),
        })
    }
    fn free(self, ctx: &mut dyn RenderingBackend) {
        for b in [self.vb, self.ib, self.lively, self.unit, self.unit_ix, self.full, self.flat, self.flat_ix, self.bricks.b, self.tubes.b, self.low.b, self.air.b, self.beams.b, self.drops] {
            ctx.delete_buffer(b);
        }
        ctx.delete_texture(self.volume);
        ctx.delete_texture(self.board);
        for p in self.p.all {
            ctx.delete_pipeline(p);
        }
    }
    /// What stands still: all of it, only its shape, or the parts that shine.
    fn still(&self, ctx: &mut dyn RenderingBackend, pipe: &Pipeline, u: &Uni) {
        let (ib, n) = if *pipe == self.p.lively { (self.lively, self.lively_n) } else { (self.ib, self.still_n) };
        ctx.apply_pipeline(pipe);
        ctx.apply_bindings_from_slice(&[self.vb], ib, &[self.volume, self.board]);
        ctx.apply_uniforms(UniformsSource::table(u));
        ctx.draw(0, n, 1);
    }
    /// The blimp's board.
    fn blimp(&self, ctx: &mut dyn RenderingBackend, pipe: &Pipeline, u: &mut Uni, at: C3) {
        ctx.apply_pipeline(pipe);
        ctx.apply_bindings_from_slice(&[self.vb], self.ib, &[self.volume, self.board]);
        u.m2 = Mat4::from_translation(at.into()).to_cols_array();
        ctx.apply_uniforms(UniformsSource::table(u));
        ctx.draw(self.still_n, 6, 1);
        u.m2 = Mat4::IDENTITY.to_cols_array();
    }
    fn live(&self, ctx: &mut dyn RenderingBackend, pipe: &Pipeline, u: &Uni) {
        ctx.apply_pipeline(pipe);
        for (s, [a, n]) in [(&self.bricks, self.cube), (&self.tubes, self.tube)] {
            if s.n > 0 {
                ctx.apply_bindings_from_slice(&[self.unit, s.b], self.unit_ix, &[self.volume, self.board]);
                ctx.apply_uniforms(UniformsSource::table(u));
                ctx.draw(a, n, s.n);
            }
        }
    }
    fn full(&self, ctx: &mut dyn RenderingBackend, pipe: &Pipeline, tex: &[TextureId], u: &Uni) {
        ctx.apply_pipeline(pipe);
        ctx.apply_bindings_from_slice(&[self.full], self.flat_ix, tex);
        ctx.apply_uniforms(UniformsSource::table(u));
        ctx.draw(0, 3, 1);
    }
    fn many(&self, ctx: &mut dyn RenderingBackend, pipe: &Pipeline, b: BufferId, n: i32, u: &Uni) {
        if n > 0 {
            ctx.apply_pipeline(pipe);
            ctx.apply_bindings_from_slice(&[self.flat, b], self.flat_ix, &[]);
            ctx.apply_uniforms(UniformsSource::table(u));
            ctx.draw(0, 6, n);
        }
    }
    /// Soft lights, beams, rain and snow.
    fn haze(&self, ctx: &mut dyn RenderingBackend, u: &Uni, drops: i32) {
        self.many(ctx, &self.p.spr, self.low.b, self.low.n, u);
        self.many(ctx, &self.p.spr, self.air.b, self.air.n, u);
        self.rays(ctx, u);
        self.many(ctx, &self.p.fall, self.drops, drops, u);
    }
    fn rays(&self, ctx: &mut dyn RenderingBackend, u: &Uni) {
        if self.beams.n > 0 {
            ctx.apply_pipeline(&self.p.beam);
            ctx.apply_bindings_from_slice(&[self.beams.b], self.flat_ix, &[]);
            ctx.apply_uniforms(UniformsSource::table(u));
            ctx.draw(0, self.beams.n / 4 * 6, 1);
        }
    }
    /// One step of the finishing: from `tex` into `to`.
    fn step(&self, ctx: &mut dyn RenderingBackend, pipe: &Pipeline, to: Pass, tex: &[TextureId], u: &mut Uni, num: V4) {
        ctx.begin_pass(Some(to), PassAction::Nothing);
        u.m2[..4].copy_from_slice(&num);
        self.full(ctx, pipe, tex, u);
        ctx.end_render_pass();
    }
}

// ---------- the whole thing ----------
#[derive(Clone, Copy, PartialEq, Debug)]
struct Plan {
    /// everything anew for every frame, or a painted city with only the moving things drawn
    live: bool,
    w: u32,
    h: u32,
    refl: f32,
}
struct Neon {
    city: City,
    cast: Cast,
    flask: Flask,
    led: Board,
    gpu: Gpu,
    plan: Option<Plan>,
    /// can this computer draw bright light?
    bright: bool,
    chain: Option<Chain>,
    out: Option<RenderTarget>,
    painted: Option<RenderTarget>,
    /// the picture once more, small and blurred, for behind glass
    frost: Vec<RenderTarget>,
    t: f32,
    mood: Mood,
    of: usize,
    /// how dark it is while the painted city is changed for another
    dip: f32,
    bands: [f32; 16],
    /// the pointer, followed slowly
    eye: Vec2,
    mouse: (Vec2, f32),
    resize: f32,
    /// how many steps down from the best quality, and the frames measured since the last one
    worse: usize,
    clock: (f32, i32),
}
/// Where the camera is, and what it sees.
struct Eye {
    at: Vec3,
    view: Mat4,
    proj: Mat4,
}
fn eye(t: f32, look: Vec2, sway: f32, asp: f32) -> Eye {
    let half = if asp < 1.45 { (0.365 * (1.45 / asp).powf(0.82)).min(0.82) } else { 0.365 };
    let at = vec3((t * 0.083).sin() * 15.0 * sway + look.x * 20.0, 88.0 + (t * 0.061 + 1.0).sin() * 5.0 * sway + look.y * 9.0, 430.0 + (t * 0.047).sin() * 12.0 * sway);
    let up = if asp < 1.0 { 0.33 } else if asp < 1.45 { 0.22 } else { 0.205 } - (88.0 - at.y) * 0.0015 * (0.365 / half);
    let (n, f) = (8.0, 2600.0);
    let (r, top, bot) = (n * half * asp, n * half * (1.0 + up), n * half * (up - 1.0));
    let proj = Mat4::from_cols(vec4(n / r, 0.0, 0.0, 0.0), vec4(0.0, 2.0 * n / (top - bot), 0.0, 0.0), vec4(0.0, (top + bot) / (top - bot), -(f + n) / (f - n), -1.0), vec4(0.0, 0.0, -2.0 * f * n / (f - n), 0.0));
    let view = Mat4::from_rotation_y(-at.x * 0.00105) * Mat4::from_translation(-at);
    Eye { at, view, proj }
}

thread_local! {
    static CITY: RefCell<State> = const { RefCell::new(State::Asleep) };
}
enum State {
    Asleep,
    On(Box<Neon>),
    /// this computer cannot draw it
    Broken,
}

impl Neon {
    fn new() -> Option<Neon> {
        let city = City::build();
        let ctx = unsafe { get_internal_gl().quad_context };
        let gpu = Gpu::new(ctx, &city)?;
        let of = crate::defs::biome();
        Some(Neon { city, cast: Cast::new(), flask: Flask::new(), led: Board { px: vec![0; BOARD.0 * BOARD.1 * 4], last: -1, cash: 62403, boss: String::new() }, gpu, plan: None, bright: true, chain: None, out: None, painted: None, frost: vec![], t: 40.0, mood: mood(of), of, dip: 0.0, bands: [0.3; 16], eye: Vec2::ZERO, mouse: (Vec2::ZERO, 9.0), resize: 0.0, worse: 0, clock: (0.0, 0) })
    }
    /// What to draw and how big, for this size of window.
    fn plan(&self) -> Plan {
        // (the size of the game's 3D picture, so its settings count here too)
        let (w, h) = macroquad::window::screen_size();
        let (w, h) = crate::display::scene_size(w.max(16.0), h.max(16.0));
        let (w, h) = (w as f32, h as f32);
        let force = std::env::var("LL_NEON").unwrap_or_default();
        let live = self.bright && (force == "live" || force != "still" && !low::low() && self.worse < 3);
        let (k, most, refl) = match (live, low::gfx()) {
            (true, Gfx::High) => ([1.2, 1.0, 0.75][self.worse.min(2)], 8.3e6, 0.6),
            (true, _) => ([1.0, 0.8, 0.65][self.worse.min(2)], 3.8e6, 0.4),
            (_, Gfx::Ultra) => (0.75, 1.2e6, 0.0),
            _ => (1.0, 2.1e6, 0.0),
        };
        let k = f32::min(k, (most / (w * h)).sqrt());
        Plan { live, w: (w * k).round() as u32, h: (h * k).round() as u32, refl }
    }
    fn numbers(&self, e: &Eye, size: (u32, u32), pulse: f32, live: bool) -> [V4; 24] {
        let m = &self.mood;
        let v = |a: C3, w: f32| [a[0], a[1], a[2], w];
        let (right, up) = (e.view.row(0).truncate(), e.view.row(1).truncate());
        let [stars, fog, vol, _, rain, snow] = m.n;
        let flash = self.cast.flash.0 * 0.28;
        let mut u = [[0.0; 4]; 24];
        u[0] = v(e.at.into(), self.t);
        u[1] = v(right.into(), pulse);
        u[2] = v(up.into(), stars);
        u[3] = [rain, snow, flash, fog];
        u[4] = v(self.cast.flash.1, vol);
        for i in 0..6 {
            u[5 + i] = v(m.sky[i], 0.0);
        }
        u[11] = m.disc;
        u[12] = v(m.amb[0], 0.0);
        u[13] = v(m.amb[1], 0.0);
        u[14] = v(m.rim[0], 0.0);
        u[15] = v(m.rim[1], 0.0);
        u[16] = v(m.key, 0.0);
        u[17] = v(c(0x7dff4a), 0.0);
        for i in 0..16 {
            u[18 + i / 4][i % 4] = self.bands[i];
        }
        u[22] = [if live { 0.0 } else { 1.0 }, 1.12, 0.65, size.0 as f32 / size.1 as f32];
        u[23] = [1.0 / size.0 as f32, 1.0 / size.1 as f32, lerp(lerp(0.8, 1.0, rain), 0.35, snow), 0.0];
        u
    }
    /// The city with everything on the card just now, finished, into `to`.
    fn render(&self, ctx: &mut dyn RenderingBackend, e: &Eye, pulse: f32, blimp: Option<C3>, to: Pass, size: (u32, u32)) {
        let g = &self.gpu;
        let vp = e.proj * e.view;
        let one = Mat4::IDENTITY.to_cols_array();
        let black = || PassAction::clear_color(0.0, 0.0, 0.0, 1.0);
        let mut u = Uni { vp: vp.to_cols_array(), m2: one, u: self.numbers(e, size, pulse, self.chain.is_some()) };
        let drops = if blimp.is_none() || self.mood.n[4].max(self.mood.n[5]) < 0.01 { 0 } else if self.mood.n[5] > self.mood.n[4] { 1500 } else { 2600 };
        let refl = self.chain.as_ref().and_then(|c| c.refl);
        if let Some([r, soft]) = refl {
            // the mirror: the city upside down, seen from the same eye
            let vp = vp * Mat4::from_scale(vec3(1.0, -1.0, 1.0));
            u.vp = vp.to_cols_array();
            u.u[0][1] *= -1.0;
            ctx.begin_pass(Some(r.pass), black());
            g.still(ctx, &g.p.still[1], &u);
            g.live(ctx, &g.p.live[1], &u);
            if let Some(at) = blimp {
                g.blimp(ctx, &g.p.still[1], &mut u, at);
            }
            u.m2 = vp.inverse().to_cols_array();
            mask(false);
            g.full(ctx, &g.p.sky, &[g.volume], &u);
            u.m2 = one;
            g.many(ctx, &g.p.spr, g.air.b, g.air.n, &u);
            g.rays(ctx, &u);
            mask(true);
            ctx.end_render_pass();
            g.step(ctx, &g.p.down, soft.pass, &[r.tex], &mut u, [1.0 / r.w as f32, 1.0 / r.h as f32, 0.0, 0.0]);
            u.m2 = one;
            u.vp = (e.proj * e.view).to_cols_array();
            u.u[0][1] *= -1.0;
            u.u[23][3] = 1.0;
        }
        ctx.begin_pass(Some(self.chain.as_ref().map_or(to, |c| c.main.pass)), black());
        g.still(ctx, &g.p.still[0], &u);
        g.live(ctx, &g.p.live[0], &u);
        if let Some(at) = blimp {
            g.blimp(ctx, &g.p.still[0], &mut u, at);
        }
        ctx.apply_pipeline(&g.p.ground);
        ctx.apply_bindings_from_slice(&[g.full], g.flat_ix, &[g.volume, refl.map_or(g.board, |r| r[1].tex)]);
        ctx.apply_uniforms(UniformsSource::table(&u));
        ctx.draw(0, 3, 1);
        u.m2 = vp.inverse().to_cols_array();
        mask(false);
        g.full(ctx, &g.p.sky, &[g.volume], &u);
        u.m2 = one;
        g.haze(ctx, &u, drops);
        mask(true);
        ctx.end_render_pass();
        if let Some(c) = &self.chain {
            let mut from = c.main;
            for (i, d) in c.down.iter().enumerate() {
                g.step(ctx, &g.p.down, d.pass, &[from.tex], &mut u, [0.5 / d.w as f32, 0.5 / d.h as f32, if i == 0 { 1.0 } else { 0.0 }, 0.0]);
                from = *d;
            }
            for (d, s) in c.down.iter().zip(&c.up).rev() {
                g.step(ctx, &g.p.up, s.pass, &[from.tex, d.tex], &mut u, [1.0 / from.w as f32, 1.0 / from.h as f32, 0.92, 1.0]);
                from = *s;
            }
            g.step(ctx, &g.p.fin, to, &[c.main.tex, from.tex], &mut u, [1.0 / size.0 as f32, 1.0 / size.1 as f32, 0.165, 0.55]);
        }
    }
    /// Make the pictures this plan needs. The painted city is made here too.
    fn prepare(&mut self, plan: Plan) {
        let ctx = unsafe { get_internal_gl().quad_context };
        self.plan = Some(plan);
        if let Some(c) = self.chain.take() {
            c.free(ctx);
        }
        let size = (plan.w, plan.h);
        let picture = |depth| {
            let t = render_target_ex(plan.w, plan.h, RenderTargetParams { sample_count: 1, depth });
            t.texture.set_filter(FilterMode::Linear);
            t
        };
        if self.bright {
            let smooth = if plan.live { 4 } else if low::ultra() { 2 } else { 4 };
            self.chain = Chain::new(ctx, plan.w, plan.h, smooth, if plan.live { plan.refl } else { 0.5 });
            self.bright = self.chain.is_some();
        }
        if !self.bright && plan.live {
            let plan = self.plan();
            return self.prepare(plan);
        }
        self.out = Some(picture(!plan.live));
        self.frost = [4, 8, 16, 8, 4].iter().map(|k| {
            let t = render_target_ex((plan.w / k).max(2), (plan.h / k).max(2), RenderTargetParams::default());
            t.texture.set_filter(FilterMode::Linear);
            t
        }).collect();
        self.painted = None;
        if !plan.live {
            // only the city and its flask; the rest is drawn over it later
            self.cast.l.clear();
            self.flask.draw(&mut self.cast.l, self.t, 0.0, 0.0, &self.bands);
            self.gpu.bricks.fill(ctx, &self.cast.l.b);
            self.gpu.tubes.fill(ctx, &self.cast.l.r);
            [&mut self.gpu.low, &mut self.gpu.air, &mut self.gpu.beams].into_iter().for_each(|s| s.n = 0);
            let to = picture(!self.bright);
            let e = eye(0.0, Vec2::ZERO, 0.0, plan.w as f32 / plan.h as f32);
            self.render(ctx, &e, 0.42, None, to.render_pass.raw_miniquad_id(), size);
            if let Some(c) = self.chain.take() {
                c.free(ctx);
            }
            self.blur(ctx, &to);
            self.painted = Some(to);
        }
    }
    fn blur(&self, ctx: &mut dyn RenderingBackend, of: &RenderTarget) {
        let g = &self.gpu;
        let mut u = Uni { vp: [0.0; 16], m2: [0.0; 16], u: [[0.0; 4]; 24] };
        let mut from = of;
        for (i, t) in self.frost.iter().enumerate() {
            let (w, h) = (from.texture.width(), from.texture.height());
            let tex = from.texture.raw_miniquad_id();
            if i < 3 {
                g.step(ctx, &g.p.down, t.render_pass.raw_miniquad_id(), &[tex], &mut u, [1.0 / w, 1.0 / h, 0.0, 0.0]);
            } else {
                g.step(ctx, &g.p.up, t.render_pass.raw_miniquad_id(), &[tex, tex], &mut u, [1.0 / w, 1.0 / h, 1.0, 0.0]);
            }
            from = t;
        }
    }
    fn frame(&mut self, dt: f32) {
        self.t += dt;
        let (t, sw, sh) = (self.t, screen_width(), screen_height());
        unsafe { get_internal_gl().flush() };
        // ---- the size of the picture ----
        let want = self.plan();
        if self.plan != Some(want) {
            // (while a window is being pulled bigger, wait until it is done)
            self.resize += dt;
            if self.plan.is_none_or(|p| p.live != want.live) || self.resize > 0.15 {
                self.prepare(want);
                self.clock = (0.0, -12);
            }
        } else {
            self.resize = 0.0;
        }
        let Some(plan) = self.plan else { return };
        // ---- too slow? One step down ----
        if plan.live && std::env::var("LL_NEON").is_err() {
            self.clock.1 += 1;
            if self.clock.1 > 0 {
                self.clock.0 += get_frame_time();
            }
            if self.clock.1 == 45 {
                if self.clock.0 / 45.0 > 0.025 {
                    self.worse += 1;
                }
                self.clock = (0.0, 0);
            }
        }
        // ---- the light of the chosen world ----
        let of = crate::defs::biome();
        if plan.live {
            self.of = of;
            self.mood.toward(&mood(of), 1.0 - (-dt * 2.6).exp());
        } else if self.of != of {
            self.dip = (self.dip + dt * 7.0).min(1.0);
            if self.dip >= 1.0 {
                self.of = of;
                self.mood = mood(of);
                self.prepare(plan);
            }
        } else {
            self.dip = (self.dip - dt * 3.5).max(0.0);
        }
        // ---- the pointer ----
        let m = Vec2::from(mouse_position());
        let m = vec2(m.x / sw * 2.0 - 1.0, 1.0 - m.y / sh * 2.0);
        if m != self.mouse.0 {
            self.mouse = (m, if m.abs().max_element() > 1.0 { 9.0 } else { 0.0 });
        }
        self.mouse.1 += dt;
        let idle = if self.mouse.1 > 9.0 { 0.0 } else { 1.0 };
        self.eye += (m * idle - self.eye) * (1.0 - (-dt * 3.2).exp());
        // ---- a small tune for the towers and the sign ----
        for i in 0..16 {
            let q = i as f32;
            let v = 0.2 + 0.2 * (t * (0.7 + q * 0.13) + q * 1.9).sin() + 0.16 * (t * 1.9 - q * 0.7).sin() + if i < 5 { 0.16 * (-fract(t * BEAT) * 4.0).exp() } else { 0.0 };
            let b = &mut self.bands[i];
            let v = v.clamp(0.06, 0.8);
            *b += (v - *b) * (1.0 - (-dt * if v > *b { 26.0 } else { 7.0 }).exp());
        }
        let pulse = 0.42 + 0.12 * (t * 1.7).sin();
        let asp = plan.w as f32 / plan.h as f32;
        // ---- everything that moves ----
        let sky = self.mood.sky;
        let busy = if plan.live { 1.0 } else if low::ultra() { 0.35 } else { 0.7 };
        let k = idle * clamp(1.0 - (self.mouse.1 - 6.0) / 3.0);
        let now = Moment { t, dt, look: Look { x: self.eye.x, y: self.eye.y, k }, pulse, rain: self.mood.n[4], steam: mix(sky[2], [1.0; 3], 0.4), cloud: (self.mood.cloud, self.mood.n[3]), narrow: asp < 0.9, busy };
        let (blimp, [a, b]) = self.cast.play(&now, &self.city.bulbs);
        self.flask.draw(&mut self.cast.l, t, dt, (t * 0.23).sin() * 0.42, &self.bands);
        let mut rays: Vec<[f32; 9]> = vec![];
        let mut ray = |a: C3, b: C3, w0: f32, w1: f32, col: C3| {
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l = dx.hypot(dy).max(0.01);
            let (nx, ny) = (-dy / l, dx / l);
            for (p, s, w, v) in [(a, -1.0, w0, 0.0), (a, 1.0, w0, 0.0), (b, 1.0, w1, 1.0), (b, -1.0, w1, 1.0)] {
                rays.push([p[0] + nx * w * s, p[1] + ny * w * s, p[2], (s + 1.0) / 2.0, v, col[0], col[1], col[2], w]);
            }
        };
        for (x, col, p) in [(-210.0, 0xff3ab8, 0.0), (-120.0, 0x2ad0ff, 1.6), (120.0, 0x9a5aff, 3.1), (210.0, 0xffb03a, 4.4)] {
            let a = (t * 0.19 + p).sin() * 0.42 + x * 0.0011;
            ray([x, 40.0, -540.0], [x + a.sin() * 900.0, 40.0 + a.cos() * 900.0, -560.0], 9.0, 74.0 + pulse * 26.0, mul(c(col), 0.34));
        }
        ray(a, b, 4.0, 40.0, mul(c(0xc8e4ff), 0.3));
        // ---- to the card ----
        let ctx = unsafe { get_internal_gl().quad_context };
        let (low, air): (Vec<Spr>, Vec<Spr>) = self.cast.l.s.iter().partition(|s| s.a[3] < 1.5);
        let g = &mut self.gpu;
        g.bricks.fill(ctx, &self.cast.l.b);
        g.tubes.fill(ctx, &self.cast.l.r);
        g.low.fill(ctx, &low);
        g.air.fill(ctx, &air);
        g.beams.fill(ctx, &rays);
        if self.led.draw(t) {
            ctx.texture_update(g.board, &self.led.px);
        }
        // ---- draw ----
        let out = self.out.as_ref().unwrap();
        let to = out.render_pass.raw_miniquad_id();
        if let Some(p) = &self.painted {
            let e = eye(0.0, Vec2::ZERO, 0.0, asp);
            let g = &self.gpu;
            let mut u = Uni { vp: (e.proj * e.view).to_cols_array(), m2: Mat4::IDENTITY.to_cols_array(), u: self.numbers(&e, (plan.w, plan.h), pulse, false) };
            ctx.begin_pass(Some(to), PassAction::clear_color(0.0, 0.0, 0.0, 1.0));
            g.full(ctx, &g.p.copy, &[p.texture.raw_miniquad_id()], &u);
            g.still(ctx, &g.p.hide, &u);
            mask(false);
            g.still(ctx, &g.p.lively, &u);
            mask(true);
            g.live(ctx, &g.p.live[0], &u);
            g.blimp(ctx, &g.p.still[0], &mut u, blimp);
            mask(false);
            g.haze(ctx, &u, if self.mood.n[4].max(self.mood.n[5]) < 0.01 { 0 } else if low::ultra() { 300 } else { 1100 });
            mask(true);
            ctx.end_render_pass();
        } else {
            let e = eye(t, self.eye, 1.0, asp);
            self.render(ctx, &e, pulse, Some(blimp), to, (plan.w, plan.h));
            self.blur(ctx, out);
        }
    }
    fn free(self) {
        let ctx = unsafe { get_internal_gl().quad_context };
        if let Some(c) = self.chain {
            c.free(ctx);
        }
        self.gpu.free(ctx);
    }
}

// ---------- for the rest of the game ----------
/// Draw the city over the whole window, `a` 0..1 of it, and let `dt` seconds go by there. False when this computer cannot.
pub fn draw(dt: f32, a: f32) -> bool {
    if !wake() {
        return false;
    }
    CITY.with_borrow_mut(|s| {
        let State::On(n) = s else { return false };
        n.frame(dt);
        let (sw, sh) = (screen_width(), screen_height());
        let Some(out) = &n.out else { return false };
        draw_texture_ex(&out.texture, 0.0, 0.0, Color::new(1.0, 1.0, 1.0, a), DrawTextureParams { dest_size: Some(vec2(sw, sh)), flip_y: true, ..Default::default() });
        if n.dip > 0.0 {
            draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.03, 0.01, 0.08, smooth(n.dip)));
        }
        true
    })
}
/// Build the city if it is not there yet. False when this computer cannot draw it.
pub fn wake() -> bool {
    CITY.with_borrow_mut(|s| {
        if matches!(s, State::Asleep) {
            *s = match std::env::var("LL_NEON").as_deref() {
                Ok("off") => State::Broken,
                _ => Neon::new().map_or(State::Broken, |n| State::On(Box::new(n))),
            };
        }
        matches!(s, State::On(_))
    })
}
/// Give the graphics card its memory back; the game needs it now.
pub fn sleep() {
    CITY.with_borrow_mut(|s| {
        if let State::On(n) = std::mem::replace(s, State::Asleep) {
            n.free();
        } else if std::env::var("LL_NEON").as_deref() == Ok("off") {
            *s = State::Broken;
        }
    })
}
/// The blurred city, for behind glass. Its top is at the bottom of the picture.
pub fn frost() -> Option<Texture2D> {
    CITY.with_borrow(|s| match s {
        State::On(n) => n.frost.last().map(|t| t.texture.clone()),
        _ => None,
    })
}
/// The sign's words on one line as a picture with a glow, drawn once: edges stay smooth at every graphics level.
fn paint_logo() -> Image {
    let mut s = Still::default();
    let lab = sign(&mut s);
    // (each word goes back to its own size, side by side)
    const K: f32 = 1.5;
    const FINE: usize = 3;
    let (w, h) = (((LAB + SPACE + LORDS + PAD * 2.0) * K) as usize, ((72.0 + PAD * 2.0) * K) as usize);
    let (fw, fh) = (w * FINE, h * FINE);
    let mut shape = vec![[0.0f32; 4]; fw * fh];
    let mut glow = vec![[0.0f32; 4]; w * h];
    let show = |v: C3| v.map(|v| clamp(v).powf(1.0 / 2.2));
    for t in s.ix.chunks(3) {
        let lab = (t[0] as usize) < lab;
        let t = [0, 1, 2].map(|i| &s.v[t[i] as usize]);
        if t.iter().any(|v| v.n[2] < 0.5) {
            continue;
        }
        let p = t.map(|v| {
            let (k, x, y) = if lab { (0.66, LAB / 2.0, 106.0) } else { (0.6, LAB + SPACE + LORDS / 2.0, 57.0) };
            vec2(v.p[0] / k + x + PAD, 72.0 + PAD - (v.p[1] - y) / k) * K * FINE as f32
        });
        let (lo, hi) = (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]));
        let side = |a: Vec2, b: Vec2, q: Vec2| (b - a).perp_dot(q - a);
        let area = side(p[0], p[1], p[2]);
        for y in lo.y.floor().max(0.0) as usize..(hi.y.ceil() as usize).min(fh) {
            for x in lo.x.floor().max(0.0) as usize..(hi.x.ceil() as usize).min(fw) {
                let q = vec2(x as f32 + 0.5, y as f32 + 0.5);
                let e = [side(p[1], p[2], q), side(p[2], p[0], q), side(p[0], p[1], q)].map(|e| e / area);
                if e.iter().all(|e| *e >= -1e-4) {
                    let col = show([0, 1, 2].map(|i| (0..3).map(|k| t[k].c[i] * e[k]).sum()));
                    shape[y * fw + x] = [col[0], col[1], col[2], 1.0];
                }
            }
        }
    }
    let mut px = vec![[0.0f32; 4]; w * h];
    for (i, o) in px.iter_mut().enumerate() {
        for a in 0..FINE * FINE {
            let q = shape[(i / w * FINE + a / FINE) * fw + i % w * FINE + a % FINE];
            (0..4).for_each(|k| o[k] += q[k] / (FINE * FINE) as f32);
        }
        // the light around it has the colour of the tubes
        let col = show(c(if (i % w) as f32 / K < PAD + LAB + SPACE / 2.0 { 0x4aff1e } else { 0xff1fa8 }));
        glow[i] = [col[0] * o[3], col[1] * o[3], col[2] * o[3], o[3]];
    }
    for (st, len) in [(1, w), (w, h)].repeat(3) {
        const R: isize = 7;
        let was = glow.clone();
        for (i, o) in glow.iter_mut().enumerate() {
            let at = (i / st % len) as isize;
            *o = [0.0; 4];
            for d in -R..=R {
                if (0..len as isize).contains(&(at + d)) {
                    let q = was[(i as isize + d * st as isize) as usize];
                    (0..4).for_each(|k| o[k] += q[k] / (R * 2 + 1) as f32);
                }
            }
        }
    }
    let mut img = Image::gen_image_color(w as u16, h as u16, BLANK);
    for (i, (p, g)) in px.iter().zip(&glow).enumerate() {
        let k = 1.0 - p[3];
        let a = p[3] + g[3] * 0.85 * k;
        let v = |i: usize| ((p[i] + g[i] * 0.85 * k) / a.max(0.001)).min(1.0);
        img.set_pixel((i % w) as u32, (i / w) as u32, Color::new(v(0), v(1), v(2), a));
    }
    img
}
/// The width of the two words, the space between them and the room for the glow, in units of the lettering (72 high).
const LAB: f32 = 215.0;
const LORDS: f32 = 357.1;
const SPACE: f32 = 26.0;
const PAD: f32 = 26.0;
/// LAB LORDS in lights: `x` is its left edge, `y` where the letters stand, `h` their height. Gives the width.
pub fn logo(x: f32, y: f32, h: f32) -> f32 {
    thread_local! {
        static PIC: std::cell::OnceCell<Texture2D> = const { std::cell::OnceCell::new() };
    }
    let k = h / 72.0;
    let tex = PIC.with(|p| {
        p.get_or_init(|| {
            let t = Texture2D::from_image(&paint_logo());
            t.set_filter(FilterMode::Linear);
            t
        })
        .clone()
    });
    let size = vec2(LAB + SPACE + LORDS + PAD * 2.0, 72.0 + PAD * 2.0) * k;
    draw_texture_ex(&tex, x - PAD * k, y - (72.0 + PAD) * k, WHITE, DrawTextureParams { dest_size: Some(size), ..Default::default() });
    (LAB + SPACE + LORDS) * k
}
/// How high the letters can be to fit in `w`.
pub fn logo_fit(w: f32, most: f32) -> f32 {
    most.min(w / (LAB + SPACE + LORDS) * 72.0)
}
/// LL_CITY: pictures of the city alone, at `t` seconds, in every world.
pub async fn shots(shot: &str) {
    let t: f32 = std::env::var("LL_CITY").ok().and_then(|v| v.parse().ok()).unwrap_or(46.0);
    for b in 0..4 {
        crate::defs::set_biome(b);
        sleep();
        wake();
        CITY.with_borrow_mut(|s| if let State::On(n) = s { n.t = t - 2.0 });
        // (two seconds to get everybody going, then once more for the picture)
        for k in 0..60 {
            if k < 57 {
                CITY.with_borrow_mut(|s| if let State::On(n) = s { n.t += 1.0 / 30.0 });
                continue;
            }
            clear_background(BLACK);
            let t0 = miniquad::date::now();
            println!("city {b}: {} {:.0} ms", draw(1.0 / 30.0, 1.0), (miniquad::date::now() - t0) * 1000.0);
            if k == 59 {
                get_screen_data().export_png(&format!("{shot}_city{b}.png"));
            }
            next_frame().await;
        }
        if b == 0 {
            // how long a whole frame takes, with the card's part in it
            let t0 = miniquad::date::now();
            for _ in 0..20 {
                draw(1.0 / 30.0, 1.0);
                next_frame().await;
            }
            println!("a frame of the city takes {:.1} ms", (miniquad::date::now() - t0) * 50.0);
        }
    }
}
/// What the LED boards of the city tell: the leader picked in the menu, and the money in the newest saved game.
pub fn tell(boss: &str, cash: Option<f32>) {
    CITY.with_borrow_mut(|s| {
        let State::On(n) = s else { return };
        if n.led.boss != boss {
            n.led.boss = boss.to_string();
            if let Some(m) = cash {
                n.led.cash = m.max(0.0) as u64;
            }
        }
    })
}
/// Fireworks above this spot in the window, and the crew cheers.
pub fn firework(at: Vec2) {
    CITY.with_borrow_mut(|s| {
        let State::On(n) = s else { return };
        let (w, h) = (screen_width(), screen_height());
        let live = n.plan.is_some_and(|p| p.live);
        let e = if live { eye(n.t, n.eye, 1.0, w / h) } else { eye(0.0, Vec2::ZERO, 0.0, w / h) };
        let far = (e.proj * e.view).inverse().project_point3(vec3(at.x / w * 2.0 - 1.0, 1.0 - at.y / h * 2.0, 0.5));
        let d = far - e.at;
        if d.z < -0.01 {
            let p = e.at + d * ((-500.0 - e.at.z) / d.z);
            n.cast.launch(p.x, p.y.max(170.0), -500.0, n.t);
            n.cast.cheer(n.t);
        }
    })
}
