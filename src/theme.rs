//! The look of the interface in one place: colours, panels, buttons, bars, pills, icons and small motions.
//! Shapes are plain meshes (no textures), so they batch with everything else and scale cleanly.
use super::*;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

// ---------- palette ----------
/// Panels run from this to `PANEL_LO`, top to bottom.
pub const PANEL_HI: Color = c(0x18212b);
pub const PANEL_LO: Color = c(0x0e141b);
/// Rows and cards lying on a panel.
pub const CARD: Color = c(0x1b2530);
/// Sunken places: tracks, charts, input fields.
pub const WELL: Color = c(0x090d12);
/// Quiet text. Replaces the greener grey of `defs` everywhere in the interface.
pub const MUTED: Color = c(0x94a3b3);
/// Even quieter: hints and switched-off things.
pub const DIM: Color = c(0x5f6d7c);
pub const GOLD: Color = c(0xffc63d);
pub const BLUE: Color = c(0x5bb8ff);
/// Corner radius of panels, cards and buttons.
pub const RAD: f32 = 10.0;
pub const RAD_S: f32 = 6.0;
/// Text on top of a filled accent.
pub const ON_ACCENT: Color = c(0x0b1a08);

// ---------- the neon look ----------
// In front of the neon city (title, menu and loading screens) the same panels and buttons turn into purple glass with
// tubes of light around them. Everything below asks `lit()`, so a window drawn there matches without knowing about it.
thread_local! {
    static NEON: Cell<bool> = const { Cell::new(false) };
    static GLASS: RefCell<Vec<Rect>> = const { RefCell::new(vec![]) };
}
pub const PINK: Color = c(0xff3fb4);
pub const CYAN: Color = c(0x35e8ff);
const VIOLET: Color = c(0x2d2076);
/// Use the neon look for what is drawn from now on, or not.
pub fn neon(on: bool) {
    NEON.set(on);
    GLASS.with_borrow_mut(Vec::clear);
}
/// Is there a panel of this frame at this spot?
pub fn on_glass(p: Vec2) -> bool {
    GLASS.with_borrow(|g| g.iter().any(|r| r.contains(p)))
}
pub fn lit() -> bool {
    NEON.get()
}
/// Quiet text is grey in the game and lilac in front of the neon city.
pub fn tone(col: Color) -> Color {
    if !lit() {
        return col;
    }
    let is = |k: Color| (col.r, col.g, col.b) == (k.r, k.g, k.b);
    if is(MUTED) { rgba(c(0xc3bbf2), col.a) } else if is(DIM) { rgba(c(0x9d94d6), col.a) } else { col }
}
/// The game's green marks things in the game; in the neon look tubes and headings are cyan.
fn tube(col: Color) -> Color {
    if lit() && (col.r, col.g, col.b) == (ACID.r, ACID.g, ACID.b) { rgba(CYAN, col.a) } else { col }
}
fn card_base() -> Color {
    if lit() { rgba(VIOLET, 0.74) } else { CARD }
}
fn well_base() -> Color {
    if lit() { c(0x0c0730) } else { WELL }
}

pub fn hair(a: f32) -> Color {
    if lit() { Color::new(0.80, 0.72, 1.0, a * 1.7) } else { Color::new(0.82, 0.92, 1.0, a) }
}
pub fn mix(a: Color, b: Color, k: f32) -> Color {
    Color::new(a.r + (b.r - a.r) * k, a.g + (b.g - a.g) * k, a.b + (b.b - a.b) * k, a.a + (b.a - a.a) * k)
}
fn fade_of(col: Color, k: f32) -> Color {
    Color::new(col.r, col.g, col.b, col.a * k)
}

// ---------- shapes ----------
const SEG: usize = 6;
const PTS: usize = 4 * (SEG + 1);
/// The outline of a rounded rectangle, clockwise from the top left.
fn outline(r: Rect, rad: f32) -> [(f32, f32); PTS] {
    let rad = rad.min(r.w / 2.0).min(r.h / 2.0).max(0.0);
    let mut p = [(0.0, 0.0); PTS];
    let h = std::f32::consts::FRAC_PI_2;
    for (k, (cx, cy)) in [(r.x + rad, r.y + rad), (r.x + r.w - rad, r.y + rad), (r.x + r.w - rad, r.y + r.h - rad), (r.x + rad, r.y + r.h - rad)].into_iter().enumerate() {
        for i in 0..=SEG {
            let a = h * (k as f32 + 2.0 + i as f32 / SEG as f32);
            p[k * (SEG + 1) + i] = (cx + a.cos() * rad, cy + a.sin() * rad);
        }
    }
    p
}
fn mesh(v: &[Vertex], i: &[u16]) {
    mesh_of(None, v, i);
}
fn mesh_of(tex: Option<&Texture2D>, v: &[Vertex], i: &[u16]) {
    let gl = unsafe { get_internal_gl().quad_gl };
    gl.texture(tex);
    gl.draw_mode(DrawMode::Triangles);
    gl.geometry(v, i);
}
/// A filled rounded rectangle, shaded from `top` to `bot`.
pub fn fill(r: Rect, rad: f32, top: Color, bot: Color) {
    if r.w <= 0.0 || r.h <= 0.0 || (top.a <= 0.0 && bot.a <= 0.0) {
        return;
    }
    let p = outline(r, rad);
    let mut v = [Vertex::new(r.x + r.w / 2.0, r.y + r.h / 2.0, 0.0, 0.0, 0.0, mix(top, bot, 0.5)); PTS + 1];
    let mut ix = [0u16; PTS * 3];
    for (i, &(x, y)) in p.iter().enumerate() {
        v[i + 1] = Vertex::new(x, y, 0.0, 0.0, 0.0, mix(top, bot, (y - r.y) / r.h));
        ix[i * 3 + 1] = i as u16 + 1;
        ix[i * 3 + 2] = ((i + 1) % PTS) as u16 + 1;
    }
    mesh(&v, &ix);
}
/// The blurred city seen through a rounded rectangle, tinted from `top` to `bot`. False when there is none.
fn frost(r: Rect, rad: f32, top: Color, bot: Color) -> bool {
    let Some(tex) = neon::frost() else { return false };
    let (sw, sh) = (screen_width(), screen_height());
    let p = outline(r, rad);
    let at = |x: f32, y: f32| Vertex::new(x, y, 0.0, x / sw, 1.0 - y / sh, mix(top, bot, (y - r.y) / r.h));
    let mut v = [at(r.x + r.w / 2.0, r.y + r.h / 2.0); PTS + 1];
    let mut ix = [0u16; PTS * 3];
    for (i, &(x, y)) in p.iter().enumerate() {
        v[i + 1] = at(x, y);
        ix[i * 3 + 1] = i as u16 + 1;
        ix[i * 3 + 2] = ((i + 1) % PTS) as u16 + 1;
    }
    mesh_of(Some(&tex), &v, &ix);
    true
}
/// A tube of light along the edge of `r`, pink at the top left and cyan at the bottom right, with its glow.
fn rim(r: Rect, rad: f32, th: f32, a: f32) {
    let (o, i, out, inn) = (outline(r, rad), outline(grow(r, -th), rad - th), outline(grow(r, 9.0), rad + 9.0), outline(grow(r, -th - 9.0), rad));
    let col = |x: f32, y: f32| mix(PINK, CYAN, smooth(((x - r.x) / r.w + (y - r.y) / r.h) * 0.8 - 0.3));
    for (from, to, k0, k1) in [(&o, &out, 0.34, 0.0), (&i, &inn, 0.2, 0.0), (&o, &i, 1.0, 1.0)] {
        let mut v = [Vertex::new(0.0, 0.0, 0.0, 0.0, 0.0, PINK); PTS * 2];
        let mut ix = [0u16; PTS * 6];
        for q in 0..PTS {
            let k = col(o[q].0, o[q].1);
            v[q * 2] = Vertex::new(from[q].0, from[q].1, 0.0, 0.0, 0.0, rgba(k, k0 * a));
            v[q * 2 + 1] = Vertex::new(to[q].0, to[q].1, 0.0, 0.0, 0.0, rgba(k, k1 * a));
            let (p, n) = ((q * 2) as u16, (((q + 1) % PTS) * 2) as u16);
            ix[q * 6..q * 6 + 6].copy_from_slice(&[p, p + 1, n, n, p + 1, n + 1]);
        }
        mesh(&v, &ix);
    }
}
/// The strip between two outlines, `a` coloured `ca` and `b` coloured `cb`.
fn strip(a: &[(f32, f32); PTS], b: &[(f32, f32); PTS], ca: Color, cb: Color) {
    let mut v = [Vertex::new(0.0, 0.0, 0.0, 0.0, 0.0, ca); PTS * 2];
    let mut ix = [0u16; PTS * 6];
    for i in 0..PTS {
        v[i * 2] = Vertex::new(a[i].0, a[i].1, 0.0, 0.0, 0.0, ca);
        v[i * 2 + 1] = Vertex::new(b[i].0, b[i].1, 0.0, 0.0, 0.0, cb);
        let (p, q) = ((i * 2) as u16, (((i + 1) % PTS) * 2) as u16);
        ix[i * 6..i * 6 + 6].copy_from_slice(&[p, p + 1, q, q, p + 1, q + 1]);
    }
    mesh(&v, &ix);
}
pub fn grow(r: Rect, k: f32) -> Rect {
    Rect::new(r.x - k, r.y - k, r.w + k * 2.0, r.h + k * 2.0)
}
/// A rounded border drawn just inside `r`.
pub fn edge(r: Rect, rad: f32, th: f32, col: Color) {
    if col.a > 0.0 && r.w > 1.0 && r.h > 1.0 {
        strip(&outline(r, rad), &outline(grow(r, -th), rad - th), col, col);
    }
}
/// A soft shadow (or glow) spreading `s` past the edge of `r`.
pub fn halo(r: Rect, rad: f32, s: f32, col: Color) {
    let (a, b, d) = (outline(grow(r, -2.0), rad), outline(grow(r, s * 0.4), rad + s * 0.4), outline(grow(r, s), rad + s));
    strip(&a, &b, col, fade_of(col, 0.34));
    strip(&b, &d, fade_of(col, 0.34), fade_of(col, 0.0));
}
pub fn shadow(r: Rect, rad: f32, s: f32, a: f32) {
    halo(Rect::new(r.x, r.y + s * 0.3, r.w, r.h), rad, s, Color::new(0.0, 0.0, 0.0, a));
}
/// A window: shadow, glass gradient, hairline border and a lit top edge.
pub fn panel(r: Rect) {
    if lit() {
        GLASS.with_borrow_mut(|g| g.push(r));
        shadow(r, RAD, 26.0, 0.45);
        let k = if frost(r, RAD, WHITE, WHITE) { [0.72, 0.86] } else { [0.96, 0.98] };
        fill(r, RAD, rgba(c(0x2a1874), k[0]), rgba(c(0x0f0836), k[1]));
        rim(r, RAD, 1.6, 1.0);
        return;
    }
    shadow(r, RAD, 22.0, 0.5);
    fill(r, RAD, rgba(PANEL_HI, 0.99), rgba(PANEL_LO, 0.99));
    edge(r, RAD, 1.0, hair(0.13));
    draw_rectangle(r.x + RAD, r.y + 1.0, r.w - RAD * 2.0, 1.0, hair(0.12));
}
/// The same for small things floating over the map: lighter and see-through.
pub fn glass(r: Rect, rad: f32, a: f32) {
    if lit() {
        shadow(r, rad, 14.0, 0.4 * a);
        let k = if frost(r, rad, rgba(WHITE, a), rgba(WHITE, a)) { [0.6, 0.76] } else { [0.9, 0.94] };
        fill(r, rad, rgba(c(0x2a1874), k[0] * a), rgba(c(0x0f0836), k[1] * a));
        rim(r, rad, 1.6, a);
        return;
    }
    shadow(r, rad, 10.0, 0.32 * a);
    fill(r, rad, rgba(PANEL_HI, 0.9 * a), rgba(PANEL_LO, 0.9 * a));
    edge(r, rad, 1.0, hair(0.12 * a));
}
/// A row or card on a panel, with a coloured mark on the left when `mark` is given.
pub fn card(r: Rect, mark: Option<Color>) {
    card_a(r, mark, 0.0);
}
/// `lit` 0..1 brightens it for hover or selection.
pub fn card_a(r: Rect, mark: Option<Color>, lit: f32) {
    let k = card_base();
    fill(r, RAD_S, lighten(k, 0.03 + 0.07 * lit), darken(k, 0.12 * (1.0 - lit)));
    edge(r, RAD_S, 1.0, hair(0.06 + 0.1 * lit));
    if let Some(m) = mark {
        fill(Rect::new(r.x + 4.0, r.y + 6.0, 3.0, r.h - 12.0), 1.5, m, darken(m, 0.25));
    }
}
/// A card tinted with a colour: picked, owned or urgent things.
pub fn card_hot(r: Rect, col: Color) {
    let k = card_base();
    if lit() {
        halo(r, RAD_S, 9.0, rgba(col, 0.3));
        fill(r, RAD_S, mix(k, col, 0.34), mix(k, col, 0.14));
        edge(r, RAD_S, 1.6, rgba(lighten(col, 0.15), 0.95));
        return;
    }
    fill(r, RAD_S, mix(k, col, 0.2), mix(k, col, 0.1));
    edge(r, RAD_S, 1.0, rgba(col, 0.55));
}
/// A sunken field.
pub fn well(r: Rect) {
    fill(r, 4.0, well_base(), lighten(well_base(), 0.03));
    edge(r, 4.0, 1.0, hair(0.05));
}
/// A progress bar: `p` 0..1.
pub fn meter(r: Rect, p: f32, col: Color) {
    let rad = r.h / 2.0;
    let col = tube(col);
    fill(r, rad, well_base(), well_base());
    edge(r, rad, 1.0, hair(0.07));
    let p = p.clamp(0.0, 1.0);
    if p > 0.004 {
        fill(Rect::new(r.x, r.y, (r.w * p).max(r.h), r.h), rad, lighten(col, 0.22), darken(col, 0.12));
    }
}
/// A tube that fills with light, pink to cyan: how far the loading is.
pub fn neon_bar(r: Rect, p: f32) {
    let rad = r.h / 2.0;
    fill(r, rad, rgba(well_base(), 0.9), rgba(well_base(), 0.9));
    edge(r, rad, 1.0, hair(0.16));
    let q = Rect::new(r.x, r.y, (r.w * p.clamp(0.0, 1.0)).max(r.h), r.h);
    halo(q, rad, 9.0, rgba(mix(PINK, CYAN, p * 0.6), 0.4));
    // (coloured along the whole tube, so the colours stay where they are while it fills)
    let o = outline(q, rad);
    let col = |x: f32| lighten(mix(PINK, CYAN, smooth((x - r.x) / r.w)), 0.12);
    let mut v = [Vertex::new(q.x + q.w / 2.0, q.y + rad, 0.0, 0.0, 0.0, col(q.x + q.w / 2.0)); PTS + 1];
    let mut ix = [0u16; PTS * 3];
    for (i, &(x, y)) in o.iter().enumerate() {
        v[i + 1] = Vertex::new(x, y, 0.0, 0.0, 0.0, col(x));
        ix[i * 3 + 1] = i as u16 + 1;
        ix[i * 3 + 2] = ((i + 1) % PTS) as u16 + 1;
    }
    mesh(&v, &ix);
    draw_rectangle(q.x + rad, q.y + r.h * 0.22, (q.w - rad * 2.0).max(0.0), 1.2, rgba(WHITE, 0.55));
}
/// A dark plate behind text that floats over the world.
pub fn plate(x: f32, y: f32, w: f32, h: f32, a: f32) {
    fill(Rect::new(x, y, w, h), (h / 2.0).min(7.0), Color::new(0.04, 0.06, 0.08, a), Color::new(0.02, 0.03, 0.045, a));
}
/// Darken the whole screen.
pub fn dim(a: f32) {
    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), if lit() { Color::new(0.035, 0.01, 0.11, a) } else { Color::new(0.012, 0.02, 0.03, a) });
}
/// A rectangle shaded from `a` on the left to `b` on the right.
pub fn hfade(x: f32, y: f32, w: f32, h: f32, a: Color, b: Color) {
    let v = [(x, y, a), (x + w, y, b), (x + w, y + h, b), (x, y + h, a)].map(|(x, y, k)| Vertex::new(x, y, 0.0, 0.0, 0.0, k));
    mesh(&v, &[0, 1, 2, 0, 2, 3]);
}
/// A rectangle shaded from `a` at the top to `b` at the bottom.
pub fn vfade(x: f32, y: f32, w: f32, h: f32, a: Color, b: Color) {
    let v = [(x, y, a), (x + w, y, a), (x + w, y + h, b), (x, y + h, b)].map(|(x, y, k)| Vertex::new(x, y, 0.0, 0.0, 0.0, k));
    mesh(&v, &[0, 1, 2, 0, 2, 3]);
}
pub fn dim_black(a: f32) {
    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.0, a));
}
/// Only draw inside `r` until `clip_off`.
pub fn clip_on(r: Rect) {
    let d = screen_dpi_scale();
    let mut q = ((r.x * d) as i32, (r.y * d) as i32, (r.w * d) as i32, (r.h * d) as i32);
    if let Some(l) = macroquad::window::layer() {
        let u = macroquad::window::unit_scale();
        (q.0, q.1) = (q.0 + (l.x * u) as i32, q.1 + (l.y * u) as i32);
    }
    // never past the edge of a list that this is part of
    if let Some(o) = touch::OUTER.get() {
        let (x, y) = (q.0.max(o.0), q.1.max(o.1));
        q = (x, y, ((q.0 + q.2).min(o.0 + o.2) - x).max(0), ((q.1 + q.3).min(o.1 + o.3) - y).max(0));
    }
    unsafe { get_internal_gl().quad_gl.scissor(Some(q)) };
}
pub fn clip_off() {
    unsafe { get_internal_gl().quad_gl.scissor(touch::OUTER.get()) };
}
/// Draw what follows a little smaller and lower, for a window that is opening (`k` 0..1). Pair with `pop`.
pub fn push_open(r: Rect, k: f32) {
    let s = 0.97 + 0.03 * k;
    let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
    let m = Mat4::from_translation(vec3(cx, cy + (1.0 - k) * 14.0, 0.0)) * Mat4::from_scale(vec3(s, s, 1.0)) * Mat4::from_translation(vec3(-cx, -cy, 0.0));
    unsafe { get_internal_gl().quad_gl.push_model_matrix(m) };
}
pub fn pop() {
    unsafe { get_internal_gl().quad_gl.pop_model_matrix() };
}
pub fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

// ---------- the text and widget kit ----------
/// Everything the widgets remember between frames.
#[derive(Default)]
pub struct Kit {
    /// eased values by name: hover glows, meters, windows opening
    anim: RefCell<HashMap<u64, f32>>,
    /// the tooltip asked for this frame, and how long the same one has been wanted
    tip: RefCell<Option<(String, Rect)>>,
    tip_t: Cell<f32>,
    /// it is on the screen
    pub tip_up: Cell<bool>,
    /// no motion: things are where they end up (for the picture tests)
    pub still: bool,
}
impl Kit {
    pub fn take_tip(&self) -> Option<(String, Rect)> {
        self.tip.borrow_mut().take()
    }
    pub fn put_tip(&self, t: Option<(String, Rect)>) {
        *self.tip.borrow_mut() = t;
    }
}
fn key(x: f32, y: f32, s: &str) -> u64 {
    let mut h = 0xcbf29ce484222325u64 ^ ((x as i32 as u64) << 32) ^ y as i32 as u64;
    for b in s.bytes() {
        h = (h ^ b as u64).wrapping_mul(0x100000001b3);
    }
    h
}

impl Ui {
    pub fn new(title: Font, body: Font, still: bool) -> Ui {
        Ui { title, body, mouse: vec2(0.0, 0.0), pressed: false, hit_t: 0.0, maxy: Cell::new(0.0), clip: None, finger: None, kit: Kit { still, ..Default::default() } }
    }
    fn toward(&self, k: u64, want: f32, speed: f32) -> f32 {
        let mut a = self.kit.anim.borrow_mut();
        if a.len() > 1500 {
            a.clear();
        }
        let v = a.entry(k).or_insert(if self.kit.still { want } else { 0.0 });
        if self.kit.still {
            *v = want;
        } else {
            *v += (want - *v) * (1.0 - (-speed * get_frame_time().min(0.05)).exp());
            if (want - *v).abs() < 0.002 {
                *v = want;
            }
        }
        *v
    }
    /// A named value that glides to `want`.
    pub fn glide(&self, name: &str, want: f32, speed: f32) -> f32 {
        self.toward(key(0.0, 0.0, name), want, speed)
    }
    /// Set a named value at once (0 before a window opens).
    pub fn snap(&self, name: &str, v: f32) {
        self.kit.anim.borrow_mut().insert(key(0.0, 0.0, name), v);
    }
    /// How lit something is because the mouse is on it, 0..1.
    fn glow(&self, r: Rect, id: &str, on: bool) -> f32 {
        self.toward(key(r.x, r.y, id), if on { 1.0 } else { 0.0 }, 18.0)
    }
    /// Is the mouse on it, and was it just clicked? A click is used up.
    pub fn click(&mut self, r: Rect) -> (bool, bool) {
        touch::hot(r);
        let hov = self.hover(r);
        let hit = hov && self.pressed;
        if hit && touch::on() {
            touch::buzz(6);
        }
        if hit {
            self.pressed = false;
            self.hit_t = get_time();
        }
        (hov, hit)
    }
    /// The biggest title size up to `size` that fits in `w`.
    pub fn fit_title(&self, s: &str, w: f32, size: u16) -> u16 {
        let mut k = size;
        while k > 12 && self.measure_title(s, k) > w {
            k -= 1;
        }
        k
    }
    pub fn fit(&self, s: &str, w: f32, size: u16, least: u16) -> u16 {
        let mut k = size;
        while k > least && self.measure(s, k) > w {
            k -= 1;
        }
        k
    }
    pub fn text_r(&self, s: &str, right: f32, y: f32, size: u16, col: Color) -> f32 {
        let w = self.measure(s, size);
        self.text(s, right - w, y, size, col);
        w
    }
    pub fn text_c(&self, s: &str, mid: f32, y: f32, size: u16, col: Color) {
        self.text(s, mid - self.measure(s, size) / 2.0, y, size, col);
    }
    pub fn title_c(&self, s: &str, mid: f32, y: f32, size: u16, col: Color) {
        self.title(s, mid - self.measure_title(s, size) / 2.0, y, size, col);
    }
    /// How many lines `wrap` will use.
    pub fn lines(&self, s: &str, w: f32, size: u16) -> usize {
        let s = &*touch::words(s);
        let (mut n, mut line) = (1, String::new());
        for word in s.split(' ') {
            let trial = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if self.measure(&trial, size) > w && !line.is_empty() {
                n += 1;
                line = word.to_string();
            } else {
                line = trial;
            }
        }
        n
    }
    /// A small heading with a hairline running to the right edge and an optional note. Gives the y below it.
    pub fn head(&self, s: &str, note: &str, x: f32, y: f32, w: f32) -> f32 {
        let a = self.text(s, x, y + 13.0, 14, tube(ACID)) + 10.0;
        let b = if note.is_empty() { 0.0 } else { self.text(&ui9::clip(self, note, w - a - 4.0, 13), x + a, y + 13.0, 13, MUTED) + 10.0 };
        if a + b < w {
            draw_rectangle(x + a + b, y + 8.0, w - a - b, 1.0, hair(0.1));
        }
        y + 24.0
    }
    /// Ask for a tooltip while the mouse is on `r`.
    pub fn tip(&self, r: Rect, s: &str) {
        if self.hover(r) && !s.is_empty() {
            *self.kit.tip.borrow_mut() = Some((s.to_string(), r));
        }
    }
    /// Draw the tooltip asked for this frame, if any. Call last.
    pub fn draw_tip(&self) {
        let Some((s, r)) = self.kit.tip.borrow_mut().take() else {
            self.kit.tip_t.set(0.0);
            return;
        };
        let t = self.kit.tip_t.get() + get_frame_time();
        self.kit.tip_t.set(t);
        // (a finger that only taps does not see it)
        let wait = if touch::on() { 0.38 } else { 0.18 };
        let a = if self.kit.still { 1.0 } else { smooth((t - wait) / 0.12) };
        if a <= 0.0 {
            return;
        }
        self.kit.tip_up.set(true);
        let s = touch::words(&s);
        let (sw, sh) = (screen_width(), screen_height());
        // no wider than the minimap when it belongs to that, so nothing beside it is covered
        let most = if r.h > 150.0 { r.w - 26.0 } else { 300.0 };
        let w = s.split('\n').map(|l| self.measure(l, 14)).fold(0.0, f32::max).min(most);
        let n: usize = s.split('\n').map(|l| self.lines(l, w + 1.0, 14)).sum();
        let (bw, bh) = (w + 24.0, n as f32 * 17.5 + 17.0);
        let x = (r.x + r.w / 2.0 - bw / 2.0).clamp(6.0, sw - bw - 6.0);
        // (a finger would hide what is under it)
        let above = if touch::on() { r.y - bh > 6.0 } else { r.y + r.h + bh + 12.0 >= sh };
        let y = if above { r.y - bh - 7.0 } else { r.y + r.h + 7.0 };
        let b = Rect::new(x, y, bw, bh);
        shadow(b, 7.0, 12.0, 0.5 * a);
        let k = if lit() { [c(0x3b2b94), c(0x261a68)] } else { [c(0x273341), c(0x1b2530)] };
        fill(b, 7.0, rgba(k[0], a), rgba(k[1], a));
        edge(b, 7.0, 1.0, hair(0.2 * a));
        let mut ty = y + 21.0;
        for (i, l) in s.split('\n').enumerate() {
            ty = self.wrap(l, x + 12.0, ty, w + 1.0, 14, rgba(if i == 0 { INK } else { MUTED }, a));
        }
    }
    /// The standard button. `accent` tints it; a see-through accent makes it plain.
    pub fn button(&mut self, r: Rect, label: &str, enabled: bool, accent: Color) -> bool {
        let (hov, hit) = self.click(r);
        let k = self.glow(r, label, hov && enabled);
        let down = hov && enabled && (touch::on() || is_mouse_button_down(MouseButton::Left));
        let plain = accent.a < 0.6;
        let col = if !plain { rgba(tube(accent), 1.0) } else if !lit() { c(0x8fa2b5) } else if accent.r > accent.g { rgba(accent, 1.0) } else { c(0xa99cf0) };
        let r = if down { Rect::new(r.x, r.y + 1.0, r.w, r.h) } else { r };
        if enabled {
            let base = if lit() { rgba(c(0x3a2b92), 0.86) } else { c(0x24303c) };
            if lit() {
                halo(r, RAD_S, 9.0 + 3.0 * k, rgba(col, 0.08 + 0.3 * k));
            }
            let tint = if plain { 0.02 } else { 0.1 };
            fill(r, RAD_S, mix(lighten(base, 0.07), col, tint + 0.2 * k), mix(darken(base, 0.16), col, tint + 0.12 * k));
            edge(r, RAD_S, 1.0, rgba(col, if plain { 0.28 } else { 0.42 } + 0.5 * k));
            if !down {
                draw_rectangle(r.x + RAD_S, r.y + 1.0, r.w - RAD_S * 2.0, 1.0, hair(0.1 + 0.1 * k));
            }
        } else {
            let k = if lit() { [rgba(c(0x1d1552), 0.8), rgba(c(0x171042), 0.8)] } else { [c(0x151c24), c(0x131920)] };
            fill(r, RAD_S, k[0], k[1]);
            edge(r, RAD_S, 1.0, hair(0.055));
        }
        self.label(r, label, if enabled { INK } else { DIM });
        hit && enabled
    }
    fn label(&self, r: Rect, label: &str, col: Color) {
        let label = &*touch::words(label);
        let fs = self.fit(label, r.w - 12.0, if r.h < 28.0 { 15 } else { 16 }, 11);
        let s = ui9::clip(self, label, r.w - 6.0, fs);
        self.text(&s, r.x + (r.w - self.measure(&s, fs)) / 2.0, r.y + r.h / 2.0 + fs as f32 * 0.35, fs, col);
    }
    /// The one button a screen wants you to press: filled with the accent.
    pub fn primary(&mut self, r: Rect, label: &str, accent: Color) -> bool {
        let (hov, hit) = self.click(r);
        let k = self.glow(r, label, hov);
        let down = hov && (touch::on() || is_mouse_button_down(MouseButton::Left));
        let glow = if lit() { 0.2 } else { 0.0 };
        halo(r, RAD_S + 2.0, 10.0 + 8.0 * k + glow * 20.0, rgba(accent, 0.16 + 0.2 * k + glow));
        fill(r, RAD_S + 2.0, lighten(accent, if down { 0.0 } else { 0.2 + 0.15 * k }), darken(accent, if down { 0.2 } else { 0.1 }));
        draw_rectangle(r.x + 8.0, r.y + 1.0, r.w - 16.0, 1.0, rgba(WHITE, 0.5));
        let label = &*touch::words(label);
        let fs = self.fit_title(label, r.w - 24.0, if r.h > 44.0 { 22 } else { 16 });
        self.title_c(label, r.x + r.w / 2.0, r.y + r.h / 2.0 + fs as f32 * 0.35, fs, ON_ACCENT);
        hit
    }
    /// A square button with a picture. `on` lights it.
    pub fn icon_button(&mut self, r: Rect, ic: Ic, on: bool, col: Color, tip: &str) -> bool {
        let (hov, hit) = self.click(r);
        let k = self.glow(r, "ic", hov);
        let base = if lit() { [c(0x3a2b92), c(0x261a68)] } else { [c(0x24303c), c(0x1a232d)] };
        fill(r, RAD_S, rgba(mix(base[0], col, 0.1 * k + if on { 0.16 } else { 0.0 }), 0.55 + 0.45 * k.max(on as u8 as f32)), rgba(mix(base[1], col, 0.1 * k + if on { 0.1 } else { 0.0 }), 0.55 + 0.45 * k.max(on as u8 as f32)));
        edge(r, RAD_S, 1.0, if on { rgba(col, 0.75) } else { hair(0.1 + 0.2 * k) });
        icon(ic, r.x + r.w / 2.0, r.y + r.h / 2.0, r.h * 0.56, if on { col } else { mix(MUTED, INK, 0.35 + 0.65 * k) });
        self.tip(r, tip);
        hit
    }
    /// One of a set to choose from (tabs, sizes, difficulty).
    pub fn choice(&mut self, r: Rect, label: &str, on: bool, accent: Color) -> bool {
        let (hov, hit) = self.click(r);
        let k = self.glow(r, label, hov);
        let (accent, base) = (tube(accent), card_base());
        if on {
            fill(r, RAD_S, mix(base, accent, 0.3), mix(base, accent, 0.16));
            edge(r, RAD_S, 1.0, rgba(accent, 0.8));
        } else {
            fill(r, RAD_S, lighten(base, 0.02 + 0.08 * k), darken(base, 0.1));
            edge(r, RAD_S, 1.0, hair(0.07 + 0.14 * k));
        }
        self.label(r, label, if on { lighten(accent, 0.35) } else { mix(MUTED, INK, 0.5 + 0.5 * k) });
        hit
    }
    /// A numbered answer in a conversation.
    pub fn option(&mut self, r: Rect, n: usize, label: &str, ok: bool, accent: Color) -> bool {
        let (hov, hit) = self.click(r);
        let k = self.glow(r, label, hov);
        fill(r, RAD_S, mix(lighten(CARD, 0.05), accent, 0.05 + 0.2 * k), mix(CARD, accent, 0.03 + 0.12 * k));
        edge(r, RAD_S, 1.0, rgba(accent, 0.3 + 0.6 * k));
        let cy = r.y + r.h / 2.0;
        self.cap(&n.to_string(), r.x + 10.0, cy);
        let fs = self.fit(label, r.w - 58.0, 17, 13);
        self.text(&ui9::clip(self, label, r.w - 54.0, fs), r.x + 44.0, cy + fs as f32 * 0.34, fs, if ok { INK } else { MUTED });
        hit
    }
    /// An on/off switch with its name on the left.
    pub fn switch(&mut self, r: Rect, ic: Ic, label: &str, on: bool) -> bool {
        let (hov, hit) = self.click(r);
        let k = self.glow(r, label, hov);
        card_a(r, None, k);
        let cy = r.y + r.h / 2.0;
        icon(ic, r.x + 20.0, cy, 16.0, if on { tube(ACID) } else { tone(DIM) });
        let s = ui9::clip(self, &touch::words(label), r.w - 90.0, 15);
        self.text(&s, r.x + 38.0, cy + 5.0, 15, if on { INK } else { MUTED });
        let p = self.toward(key(r.x, r.y, "sw"), on as u8 as f32, 16.0);
        let t = Rect::new(r.x + r.w - 46.0, cy - 9.0, 34.0, 18.0);
        fill(t, 9.0, mix(well_base(), ACID, 0.75 * p), mix(well_base(), ACID, 0.6 * p));
        edge(t, 9.0, 1.0, hair(0.14));
        draw_circle(t.x + 9.0 + 16.0 * p, cy, 6.5, mix(MUTED, WHITE, p));
        hit
    }
    /// A slider 0..1; drag it with the mouse. Gives the new value while it is held.
    pub fn slider(&mut self, r: Rect, ic: Ic, label: &str, v: f32) -> Option<f32> {
        card(r, None);
        let cy = r.y + r.h / 2.0;
        icon(ic, r.x + 20.0, cy, 16.0, if v > 0.0 { tube(ACID) } else { tone(DIM) });
        self.text(label, r.x + 38.0, cy + 5.0, 15, INK);
        let t = Rect::new(r.x + r.w * 0.5, cy - 3.0, r.w * 0.5 - 20.0, 6.0);
        meter(t, v, ACID);
        draw_circle(t.x + t.w * v, cy, 8.0, INK);
        let grab = Rect::new(t.x - 10.0, r.y, t.w + 20.0, r.h);
        if touch::on() {
            // a tap on it, or a finger that slides along it
            let at = if self.click(grab).1 { Some(self.mouse.x) } else { self.finger.filter(|f| f.2 && grab.contains(f.0)).map(|f| f.1.x) };
            return at.map(|x| ((x - t.x) / t.w).clamp(0.0, 1.0));
        }
        if self.hover(grab) && is_mouse_button_down(MouseButton::Left) {
            self.pressed = false;
            return Some(((self.mouse.x - t.x) / t.w).clamp(0.0, 1.0));
        }
        None
    }
    /// A small rounded label; `x` is its left edge and `cy` its middle. Gives its width.
    pub fn pill(&self, s: &str, x: f32, cy: f32, size: u16, col: Color) -> f32 {
        let w = self.measure(s, size) + 16.0;
        let h = size as f32 + 7.0;
        let r = Rect::new(x, cy - h / 2.0, w, h);
        fill(r, h / 2.0, rgba(col, 0.2), rgba(col, 0.13));
        edge(r, h / 2.0, 1.0, rgba(col, 0.5));
        self.text(s, x + 8.0, cy + size as f32 * 0.35, size, lighten(col, 0.2));
        w
    }
    /// A key cap. Gives its width.
    pub fn cap(&self, s: &str, x: f32, cy: f32) -> f32 {
        let w = (self.measure(s, 13) + 12.0).max(22.0);
        let r = Rect::new(x, cy - 10.0, w, 20.0);
        let k = if lit() { [c(0x4a3aa8), c(0x2f2278)] } else { [c(0x33414f), c(0x222d38)] };
        fill(r, 5.0, k[0], k[1]);
        edge(r, 5.0, 1.0, hair(0.16));
        self.text_c(s, x + w / 2.0, cy + 4.5, 13, INK);
        w
    }
    /// The frame of a window with its name, and a cross to close it. True when closed.
    pub fn window(&mut self, r: Rect, ic: Ic, name: &str) -> bool {
        panel(r);
        icon(ic, r.x + 28.0, r.y + 27.0, 20.0, tube(ACID));
        self.title(name, r.x + 48.0, r.y + 34.0, 20, INK);
        draw_rectangle(r.x + 16.0, r.y + 52.0, r.w - 32.0, 1.0, hair(0.1));
        self.icon_button(Rect::new(r.x + r.w - 42.0, r.y + 12.0, 30.0, 30.0), Ic::Cross, false, BAD, "Close (Esc)")
    }
}

// ---------- icons ----------
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ic {
    Cash, Bag, Flame, Star, Crew, Flag, Land, Home, Bomb, Crown, Note, Voice, Pause, Play, Map, Tower, Tag, Plane, Globe, Shop,
    Gangs, Shield, Aim, Flask, Candles, Eye, Paper, Mast, Gem, Crate, Swords, Drops, Trophy, Chart, Chat, Gear, Cross, Lock,
    Up, Down, Sun, Moon, Cloud, Rain, Bolt, Fog, Wind, Snow, Dust, Help, Power, Full, Check, Warn, Pin, Wrench, Trash,
}
/// The picture for a kind of weather.
pub fn wx_icon(k: weather::WK, night: bool) -> (Ic, Color) {
    use weather::WK;
    match k {
        WK::Clear => if night { (Ic::Moon, c(0xc9d6ff)) } else { (Ic::Sun, c(0xffd45e)) },
        WK::Cloudy => (Ic::Cloud, c(0xc3ced9)),
        WK::Rain => (Ic::Rain, c(0x7cc4ff)),
        WK::Storm => (Ic::Bolt, c(0xb9a6ff)),
        WK::Fog => (Ic::Fog, c(0xb4c0cc)),
        WK::Wind => (Ic::Wind, c(0x9fe0d0)),
        WK::Snow => (Ic::Snow, c(0xe6f4ff)),
        WK::Dust => (Ic::Dust, c(0xe0a868)),
        WK::Heat => (Ic::Sun, c(0xff8a4a)),
    }
}
/// Draw a picture centred on (cx, cy), about `s` across.
pub fn icon(ic: Ic, cx: f32, cy: f32, s: f32, col: Color) {
    let u = s / 24.0;
    let p = |x: f32, y: f32| vec2(cx + (x - 12.0) * u, cy + (y - 12.0) * u);
    let cut = Color::new(0.06, 0.085, 0.11, col.a);
    let lo = Color::new(col.r * 0.68, col.g * 0.68, col.b * 0.68, col.a);
    let l = |x0: f32, y0: f32, x1: f32, y1: f32, w: f32, k: Color| {
        let (a, b) = (p(x0, y0), p(x1, y1));
        draw_line(a.x, a.y, b.x, b.y, (w * u).max(1.2), k);
    };
    let dot = |x: f32, y: f32, r: f32, k: Color| {
        let a = p(x, y);
        draw_circle(a.x, a.y, r * u, k);
    };
    let ring = |x: f32, y: f32, r: f32, w: f32, k: Color| {
        let a = p(x, y);
        draw_circle_lines(a.x, a.y, r * u, (w * u).max(1.2), k);
    };
    let bx = |x: f32, y: f32, w: f32, h: f32, r: f32, k: Color| {
        let a = p(x, y);
        fill(Rect::new(a.x, a.y, w * u, h * u), r * u, k, k);
    };
    let poly = |v: &[(f32, f32)], k: Color| {
        for i in 1..v.len() - 1 {
            draw_triangle(p(v[0].0, v[0].1), p(v[i].0, v[i].1), p(v[i + 1].0, v[i + 1].1), k);
        }
    };
    let path = |v: &[(f32, f32)], w: f32, k: Color| {
        for i in 1..v.len() {
            l(v[i - 1].0, v[i - 1].1, v[i].0, v[i].1, w, k);
            if i + 1 < v.len() {
                dot(v[i].0, v[i].1, w * 0.5, k);
            }
        }
    };
    let arc = |x: f32, y: f32, r: f32, a0: f32, a1: f32, w: f32, k: Color| {
        let v: Vec<(f32, f32)> = (0..=8).map(|i| { let a = a0 + (a1 - a0) * i as f32 / 8.0; (x + a.cos() * r, y + a.sin() * r) }).collect();
        path(&v, w, k);
    };
    let person = |x: f32, y: f32, k: Color| {
        dot(x, y - 5.0, 4.0, k);
        bx(x - 7.0, y + 1.0, 14.0, 9.0, 4.5, k);
    };
    let cloud = |y: f32, k: Color| {
        dot(7.5, y + 3.0, 4.6, k);
        dot(13.0, y, 6.0, k);
        dot(17.8, y + 3.4, 4.2, k);
        bx(7.0, y + 2.0, 11.0, 5.6, 0.5, k);
    };
    match ic {
        Ic::Cash => {
            dot(12.0, 12.0, 10.0, col);
            ring(12.0, 12.0, 7.6, 1.2, lo);
            path(&[(15.2, 9.4), (12.0, 7.6), (8.9, 9.4), (9.6, 11.6), (14.4, 12.6), (15.1, 14.8), (12.0, 16.4), (8.8, 14.6)], 1.8, cut);
            l(12.0, 5.8, 12.0, 18.2, 1.6, cut);
        }
        Ic::Bag => {
            dot(12.0, 15.0, 7.4, col);
            poly(&[(7.0, 3.0), (17.0, 3.0), (14.6, 9.0), (9.4, 9.0)], col);
            l(8.6, 8.8, 15.4, 8.8, 1.8, cut);
            l(12.0, 12.2, 12.0, 18.2, 1.6, cut);
            path(&[(14.2, 13.2), (10.0, 13.6), (14.0, 16.8), (9.8, 17.2)], 1.4, cut);
        }
        Ic::Flame => {
            dot(12.0, 15.0, 7.0, col);
            poly(&[(5.2, 13.4), (13.6, 1.6), (18.9, 13.6)], col);
            dot(12.0, 17.0, 3.3, cut);
            poly(&[(8.8, 16.4), (12.6, 10.2), (15.2, 16.4)], cut);
        }
        Ic::Star => {
            let v: Vec<(f32, f32)> = (0..10).map(|i| { let a = i as f32 * 0.6283 - 1.5708; let r = if i % 2 == 0 { 11.0 } else { 4.9 }; (12.0 + a.cos() * r, 12.6 + a.sin() * r) }).collect();
            for i in 0..10 {
                poly(&[(12.0, 12.6), v[i], v[(i + 1) % 10]], col);
            }
        }
        Ic::Crew => person(12.0, 11.5, col),
        Ic::Gangs => {
            person(17.0, 9.6, lo);
            person(9.0, 12.4, col);
        }
        Ic::Flag => {
            l(5.5, 2.5, 5.5, 21.5, 2.2, col);
            poly(&[(6.0, 3.5), (20.5, 8.5), (6.0, 13.5)], col);
        }
        Ic::Land => {
            poly(&[(12.0, 9.0), (22.5, 14.8), (12.0, 20.6), (1.5, 14.8)], lo);
            poly(&[(12.0, 3.6), (22.5, 9.4), (12.0, 15.2), (1.5, 9.4)], col);
        }
        Ic::Home => {
            poly(&[(12.0, 2.5), (22.5, 12.4), (1.5, 12.4)], col);
            bx(4.6, 11.8, 14.8, 9.4, 1.0, col);
            bx(9.7, 14.0, 4.6, 7.4, 0.8, cut);
        }
        Ic::Trash => {
            bx(9.0, 2.2, 6.0, 3.4, 1.2, col);
            bx(3.6, 4.6, 16.8, 3.0, 1.2, col);
            poly(&[(5.2, 9.2), (18.8, 9.2), (17.4, 21.8), (6.6, 21.8)], col);
            l(9.4, 11.8, 9.9, 19.2, 1.5, cut);
            l(14.6, 11.8, 14.1, 19.2, 1.5, cut);
        }
        Ic::Bomb => {
            dot(10.5, 14.2, 7.6, col);
            l(14.8, 8.8, 18.6, 5.2, 2.6, col);
            dot(20.0, 4.2, 2.2, GOLD);
            arc(10.5, 14.2, 4.6, 3.4, 4.6, 1.5, lighten(col, 0.7));
        }
        Ic::Crown => {
            poly(&[(3.0, 6.5), (9.5, 12.0), (6.0, 18.0)], col);
            poly(&[(21.0, 6.5), (14.5, 12.0), (18.0, 18.0)], col);
            poly(&[(12.0, 3.5), (17.0, 17.0), (7.0, 17.0)], col);
            bx(5.0, 15.4, 14.0, 5.0, 1.2, col);
        }
        Ic::Note => {
            dot(7.6, 18.0, 3.4, col);
            dot(17.0, 15.6, 3.4, col);
            l(10.0, 18.0, 10.0, 5.0, 2.0, col);
            l(19.4, 15.6, 19.4, 3.0, 2.0, col);
            poly(&[(9.0, 4.6), (20.4, 2.2), (20.4, 6.2), (9.0, 8.6)], col);
        }
        Ic::Voice => {
            bx(2.5, 8.6, 5.5, 6.8, 1.0, col);
            poly(&[(7.0, 9.0), (13.0, 4.0), (13.0, 20.0), (7.0, 15.0)], col);
            arc(13.0, 12.0, 4.2, -0.9, 0.9, 2.0, col);
            arc(13.0, 12.0, 8.2, -0.9, 0.9, 2.0, col);
        }
        Ic::Pause => {
            bx(5.5, 4.0, 4.8, 16.0, 1.2, col);
            bx(13.7, 4.0, 4.8, 16.0, 1.2, col);
        }
        Ic::Play => poly(&[(6.0, 3.5), (20.5, 12.0), (6.0, 20.5)], col),
        Ic::Map => {
            poly(&[(2.0, 6.0), (8.6, 3.2), (8.6, 18.2), (2.0, 21.0)], col);
            poly(&[(8.6, 3.2), (15.4, 6.0), (15.4, 21.0), (8.6, 18.2)], lo);
            poly(&[(15.4, 6.0), (22.0, 3.2), (22.0, 18.2), (15.4, 21.0)], col);
        }
        Ic::Tower => {
            bx(2.5, 10.0, 6.0, 11.5, 0.6, lo);
            bx(8.6, 2.5, 7.0, 19.0, 0.8, col);
            bx(16.0, 13.0, 5.6, 8.5, 0.6, lo);
            for y in [5.4, 9.4, 13.4] {
                bx(10.2, y, 1.5, 2.0, 0.0, cut);
                bx(12.8, y, 1.5, 2.0, 0.0, cut);
            }
        }
        Ic::Tag => {
            poly(&[(12.6, 2.6), (21.4, 2.6), (21.4, 11.4), (11.4, 21.6), (2.4, 12.6)], col);
            dot(17.2, 6.8, 2.0, cut);
        }
        Ic::Plane => {
            poly(&[(22.5, 2.0), (1.5, 11.2), (9.0, 14.4)], col);
            poly(&[(22.5, 2.0), (10.6, 15.4), (16.6, 21.2)], lo);
            poly(&[(9.0, 14.4), (9.6, 21.0), (12.6, 17.0)], col);
        }
        Ic::Globe => {
            ring(12.0, 12.0, 9.4, 1.9, col);
            l(3.0, 12.0, 21.0, 12.0, 1.6, col);
            let a = p(12.0, 12.0);
            draw_ellipse_lines(a.x, a.y, 4.4 * u, 9.4 * u, 0.0, (1.6 * u).max(1.2), col);
        }
        Ic::Shop => {
            bx(3.6, 9.6, 16.8, 11.8, 1.0, lo);
            for k in 0..4 {
                bx(2.4 + k as f32 * 4.8, 3.4, 4.9, 7.6, 2.0, if k % 2 == 0 { col } else { lighten(lo, 0.45) });
            }
            bx(13.4, 13.6, 4.6, 7.8, 0.6, cut);
            bx(6.0, 13.6, 5.2, 4.2, 0.6, cut);
        }
        Ic::Shield => {
            poly(&[(12.0, 2.0), (20.5, 5.2), (20.0, 12.6), (12.0, 22.0), (4.0, 12.6), (3.5, 5.2)], col);
            poly(&[(12.0, 4.8), (12.0, 18.8), (6.4, 11.8), (6.2, 7.0)], lo);
        }
        Ic::Aim => {
            ring(12.0, 12.0, 7.4, 2.0, col);
            for (a, b) in [((12.0, 1.0), (12.0, 7.4)), ((12.0, 16.6), (12.0, 23.0)), ((1.0, 12.0), (7.4, 12.0)), ((16.6, 12.0), (23.0, 12.0))] {
                l(a.0, a.1, b.0, b.1, 2.0, col);
            }
            dot(12.0, 12.0, 1.7, col);
        }
        Ic::Flask => {
            bx(8.0, 1.8, 8.0, 2.4, 1.0, col);
            bx(9.6, 3.0, 4.8, 7.0, 0.0, lo);
            poly(&[(9.6, 9.0), (14.4, 9.0), (21.0, 20.4), (19.6, 22.0), (4.4, 22.0), (3.0, 20.4)], lo);
            poly(&[(7.4, 13.4), (16.8, 13.4), (21.0, 20.4), (19.6, 22.0), (4.4, 22.0), (3.0, 20.4)], col);
            dot(10.0, 18.2, 1.4, cut);
            dot(14.4, 16.4, 1.0, cut);
        }
        Ic::Candles => {
            for (x, a, b, y0, y1, k) in [(5.5, 9.0, 17.0, 6.0, 20.5, lo), (12.0, 7.0, 13.0, 3.0, 16.0, col), (18.5, 5.0, 14.0, 2.0, 18.0, lo)] {
                l(x, y0, x, y1, 1.4, k);
                bx(x - 2.4, a, 4.8, b - a, 0.8, k);
            }
        }
        Ic::Eye => {
            poly(&[(1.5, 12.0), (7.0, 6.6), (12.0, 5.2), (17.0, 6.6), (22.5, 12.0), (17.0, 17.4), (12.0, 18.8), (7.0, 17.4)], col);
            dot(12.0, 12.0, 4.4, cut);
            dot(12.0, 12.0, 2.0, col);
        }
        Ic::Paper => {
            bx(4.4, 2.2, 15.2, 19.6, 2.0, col);
            for y in [7.0, 10.6, 14.2] {
                l(7.6, y, 16.4, y, 1.4, cut);
            }
            l(7.6, 17.8, 12.0, 17.8, 1.4, cut);
        }
        Ic::Mast => {
            l(12.0, 8.0, 6.6, 21.6, 2.0, col);
            l(12.0, 8.0, 17.4, 21.6, 2.0, col);
            l(8.8, 16.4, 15.2, 16.4, 1.8, col);
            dot(12.0, 7.0, 2.4, col);
            arc(12.0, 7.0, 5.4, -0.8, 0.8, 1.6, col);
            arc(12.0, 7.0, 5.4, 2.34, 3.94, 1.6, col);
            arc(12.0, 7.0, 9.0, -0.8, 0.8, 1.6, lo);
            arc(12.0, 7.0, 9.0, 2.34, 3.94, 1.6, lo);
        }
        Ic::Gem => {
            poly(&[(6.0, 3.6), (18.0, 3.6), (22.6, 9.6), (12.0, 21.6), (1.4, 9.6)], col);
            poly(&[(8.2, 9.6), (15.8, 9.6), (12.0, 21.6)], lighten(col, 0.4));
            poly(&[(6.0, 3.6), (8.2, 9.6), (1.4, 9.6)], lo);
            poly(&[(18.0, 3.6), (22.6, 9.6), (15.8, 9.6)], lo);
        }
        Ic::Crate => {
            bx(2.6, 4.6, 18.8, 15.0, 1.4, col);
            bx(4.8, 7.0, 14.4, 10.2, 0.4, lo);
            l(5.4, 16.6, 18.6, 7.6, 2.0, col);
            l(5.4, 7.6, 18.6, 16.6, 2.0, col);
        }
        Ic::Swords => {
            l(4.0, 3.6, 17.6, 17.2, 2.4, col);
            l(20.0, 3.6, 6.4, 17.2, 2.4, lo);
            l(14.2, 19.4, 19.8, 13.8, 2.0, col);
            l(9.8, 19.4, 4.2, 13.8, 2.0, lo);
            dot(19.4, 19.0, 1.8, col);
            dot(4.6, 19.0, 1.8, lo);
        }
        Ic::Drops => {
            for (x, y, r, k) in [(8.4, 15.0, 5.6, col), (16.8, 9.6, 4.4, lo)] {
                dot(x, y, r, k);
                poly(&[(x - r * 0.93, y - r * 0.36), (x, y - r * 2.1), (x + r * 0.93, y - r * 0.36)], k);
            }
        }
        Ic::Trophy => {
            ring(5.6, 6.8, 3.4, 1.8, lo);
            ring(18.4, 6.8, 3.4, 1.8, lo);
            poly(&[(5.8, 2.6), (18.2, 2.6), (16.6, 11.0), (12.0, 14.6), (7.4, 11.0)], col);
            l(12.0, 13.0, 12.0, 19.0, 2.6, col);
            bx(6.8, 18.6, 10.4, 3.2, 1.0, col);
        }
        Ic::Chart => {
            l(3.0, 3.0, 3.0, 21.0, 1.8, lo);
            l(3.0, 21.0, 21.6, 21.0, 1.8, lo);
            path(&[(5.4, 16.6), (10.0, 11.4), (13.6, 14.4), (20.4, 5.2)], 2.4, col);
            poly(&[(21.8, 3.2), (21.4, 9.0), (16.6, 5.4)], col);
        }
        Ic::Chat => {
            bx(2.0, 3.4, 20.0, 13.4, 4.0, col);
            poly(&[(6.6, 15.6), (13.0, 15.6), (6.6, 21.8)], col);
            for x in [7.4, 12.0, 16.6] {
                dot(x, 10.1, 1.5, cut);
            }
        }
        Ic::Gear => {
            for k in 0..8 {
                let a = k as f32 * 0.7854;
                l(12.0, 12.0, 12.0 + a.cos() * 10.6, 12.0 + a.sin() * 10.6, 4.2, col);
            }
            dot(12.0, 12.0, 7.6, col);
            dot(12.0, 12.0, 3.2, cut);
        }
        Ic::Cross => {
            l(5.5, 5.5, 18.5, 18.5, 2.6, col);
            l(18.5, 5.5, 5.5, 18.5, 2.6, col);
        }
        Ic::Lock => {
            arc(12.0, 9.4, 4.6, -3.1416, 0.0, 2.4, col);
            l(7.4, 9.0, 7.4, 12.0, 2.4, col);
            l(16.6, 9.0, 16.6, 12.0, 2.4, col);
            bx(4.6, 11.0, 14.8, 10.6, 2.0, col);
            bx(11.0, 14.2, 2.0, 4.2, 1.0, cut);
        }
        Ic::Up => path(&[(4.0, 16.0), (12.0, 7.6), (20.0, 16.0)], 3.0, col),
        Ic::Down => path(&[(4.0, 8.0), (12.0, 16.4), (20.0, 8.0)], 3.0, col),
        Ic::Sun => {
            dot(12.0, 12.0, 5.4, col);
            for k in 0..8 {
                let a = k as f32 * 0.7854;
                l(12.0 + a.cos() * 7.8, 12.0 + a.sin() * 7.8, 12.0 + a.cos() * 11.2, 12.0 + a.sin() * 11.2, 2.0, col);
            }
        }
        Ic::Moon => {
            let v: Vec<(f32, f32)> = (0..=10).map(|i| { let a = 0.35 + i as f32 * 0.42; (12.0 + a.cos() * 9.6, 12.0 + a.sin() * 9.6) }).collect();
            let w: Vec<(f32, f32)> = (0..=10).map(|i| { let a = 0.75 + i as f32 * 0.34; (15.0 + a.cos() * 7.6, 9.4 + a.sin() * 7.6) }).collect();
            for i in 0..10 {
                poly(&[v[i], v[i + 1], w[i + 1], w[i]], col);
            }
        }
        Ic::Cloud => cloud(11.0, col),
        Ic::Rain => {
            cloud(7.4, col);
            for x in [7.6, 12.6, 17.6] {
                l(x, 17.0, x - 2.0, 22.0, 1.8, c(0x7cc4ff));
            }
        }
        Ic::Bolt => {
            cloud(7.4, col);
            poly(&[(13.6, 12.0), (8.6, 18.4), (12.4, 18.0)], GOLD);
            poly(&[(11.2, 17.2), (15.4, 16.6), (10.4, 23.4)], GOLD);
        }
        Ic::Fog => {
            for (x0, x1, y) in [(5.0, 19.0, 5.5), (2.5, 16.0, 10.0), (6.5, 21.5, 14.5), (3.5, 17.0, 19.0)] {
                l(x0, y, x1, y, 2.0, col);
            }
        }
        Ic::Wind => {
            l(2.0, 9.0, 14.0, 9.0, 2.0, col);
            arc(14.0, 5.8, 3.2, 1.57, -1.9, 2.0, col);
            l(4.0, 14.0, 18.0, 14.0, 2.0, col);
            arc(18.0, 17.2, 3.2, -1.57, 1.9, 2.0, col);
        }
        Ic::Snow => {
            for k in 0..3 {
                let a = k as f32 * 1.0472 + 0.5236;
                let (x, y) = (a.cos() * 10.0, a.sin() * 10.0);
                l(12.0 - x, 12.0 - y, 12.0 + x, 12.0 + y, 1.8, col);
                for s in [-1.0f32, 1.0] {
                    for o in [-0.75f32, 0.75] {
                        let (qx, qy) = (12.0 + s * x * 0.62, 12.0 + s * y * 0.62);
                        let b = if s > 0.0 { a } else { a + 3.1416 } + o;
                        l(qx, qy, qx + b.cos() * 3.6, qy + b.sin() * 3.6, 1.6, col);
                    }
                }
            }
        }
        Ic::Dust => {
            for y in [6.0, 12.0, 18.0] {
                path(&[(2.0, y), (6.0, y - 2.0), (10.0, y), (14.0, y + 2.0), (18.0, y), (22.0, y - 2.0)], 2.0, if y == 12.0 { lo } else { col });
            }
        }
        Ic::Help => {
            ring(12.0, 12.0, 10.0, 1.8, col);
            arc(12.0, 9.4, 3.3, -3.0, 0.9, 2.0, col);
            l(13.8, 12.2, 12.0, 14.6, 2.0, col);
            dot(12.0, 17.6, 1.3, col);
        }
        Ic::Power => {
            arc(12.0, 13.0, 8.4, -0.95, 4.1, 2.4, col);
            l(12.0, 2.6, 12.0, 11.6, 2.4, col);
        }
        Ic::Full => {
            for (x, y, a, b) in [(3.0, 3.0, 1.0, 1.0), (21.0, 3.0, -1.0, 1.0), (3.0, 21.0, 1.0, -1.0), (21.0, 21.0, -1.0, -1.0)] {
                l(x, y, x + 6.4 * a, y, 2.4, col);
                l(x, y, x, y + 6.4 * b, 2.4, col);
            }
        }
        Ic::Check => path(&[(4.0, 12.6), (9.6, 18.2), (20.4, 6.2)], 3.0, col),
        Ic::Warn => {
            poly(&[(12.0, 2.4), (22.6, 21.2), (1.4, 21.2)], col);
            l(12.0, 9.0, 12.0, 14.8, 2.4, cut);
            dot(12.0, 17.8, 1.4, cut);
        }
        Ic::Pin => {
            dot(12.0, 8.8, 7.0, col);
            poly(&[(5.8, 12.0), (18.2, 12.0), (12.0, 22.6)], col);
            dot(12.0, 8.8, 2.7, cut);
        }
        Ic::Wrench => {
            l(6.0, 18.4, 15.0, 9.4, 4.0, col);
            dot(16.4, 7.8, 5.2, col);
            poly(&[(16.0, 8.4), (18.4, 0.6), (24.0, 6.0)], cut);
            dot(6.0, 18.4, 2.6, col);
        }
    }
}
