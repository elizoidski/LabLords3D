//! Painted portraits. The art is drawn by art/rig.js and art/cast.js and exported by art/export.ps1.
use crate::defs::*;
use crate::render::*;
use crate::game::Who;
use macroquad::prelude::*;

/// Portraits are 480 x 600.
const PW: f32 = 480.0;
const PH: f32 = 600.0;
/// Where the open-mouth and shut-eyes patches go. art/export.ps1 cuts the same areas.
const TALK: Rect = Rect { x: 152.0, y: 320.0, w: 176.0, h: 132.0 };
const BLINK: Rect = Rect { x: 152.0, y: 220.0, w: 176.0, h: 88.0 };

/// Which painting to show.
#[derive(Clone, Copy, PartialEq)]
pub enum Face {
    Leader(usize),
    /// a rival gang's boss, or the police captain (7)
    Boss(usize),
    Skeeter,
    Rex,
}
impl From<Who> for Face {
    fn from(w: Who) -> Face {
        match w {
            Who::Guide => Face::Skeeter,
            Who::Ceo => Face::Rex,
            Who::Boss(f) => Face::Boss(f),
        }
    }
}
impl Face {
    fn id(self) -> usize {
        match self {
            Face::Leader(i) => i.min(5),
            Face::Boss(f) => 5 + f.clamp(1, 7),
            Face::Skeeter => 13,
            Face::Rex => 14,
        }
    }
    fn col(self) -> Color {
        match self {
            Face::Leader(i) => LEADERS[i.min(5)].col,
            Face::Boss(f) => FAC[f.min(NF - 1)].c,
            Face::Skeeter => c(0xe0a030),
            Face::Rex => c(0x5be0ff),
        }
    }
}
macro_rules! art {
    ($($n:literal),*) => {
        [$([
            include_bytes!(concat!("../assets/faces/", $n, ".png")) as &[u8],
            include_bytes!(concat!("../assets/faces/", $n, "_t.png")) as &[u8],
            include_bytes!(concat!("../assets/faces/", $n, "_b.png")) as &[u8],
        ]),*]
    };
}
/// Leaders in LEADERS order, rival bosses in BOSS_NAMES order (the police captain last), Skeeter, Rex.
static ART: [[&[u8]; 3]; 15] = art!("crane", "kessler", "vasquez", "quill", "otis", "hale", "rocco", "lupe", "duke", "silas", "nina", "tuna", "captain", "skeeter", "rex");
thread_local! {
    /// [character][whole, mouth, eyes][full, half, quarter size], so small ones stay smooth
    static PICS: std::cell::RefCell<Vec<[[Texture2D; 3]; 3]>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The same picture at half the size.
fn half(i: &Image) -> Image {
    let (iw, w, h) = (i.width as usize, i.width as usize / 2, i.height as usize / 2);
    let mut o = Image::gen_image_color(w as u16, h as u16, BLACK);
    for y in 0..h {
        for x in 0..w {
            for k in 0..4 {
                let p = |dx: usize, dy: usize| i.bytes[((y * 2 + dy) * iw + x * 2 + dx) * 4 + k] as u32;
                o.bytes[(y * w + x) * 4 + k] = ((p(0, 0) + p(1, 0) + p(0, 1) + p(1, 1) + 2) / 4) as u8;
            }
        }
    }
    o
}
/// Unpack the art. Call once, after the window opens.
pub fn load() {
    let tex = |i: &Image| {
        let t = Texture2D::from_image(i);
        t.set_filter(FilterMode::Linear);
        t
    };
    let all = ART
        .iter()
        .map(|set| {
            set.map(|png| {
                let a = Image::from_file_with_format(png, Some(ImageFormat::Png)).expect("portrait");
                let b = half(&a);
                let d = half(&b);
                [tex(&a), tex(&b), tex(&d)]
            })
        })
        .collect();
    PICS.with(|p| *p.borrow_mut() = all);
}

/// The part `src` of a portrait drawn into `dst`. `frame`: 0 the whole picture, 1 the open mouth, 2 the shut eyes.
fn paint(id: usize, src: Rect, dst: Rect, frame: usize, alpha: f32) {
    PICS.with(|p| {
        let p = p.borrow();
        let Some(set) = p.get(id) else { return };
        let k = dst.w * screen_dpi_scale() / src.w;
        let lv = if k > 0.55 { 0 } else if k > 0.28 { 1 } else { 2 };
        let area = [Rect::new(0.0, 0.0, PW, PH), TALK, BLINK][frame];
        let Some(cut) = area.intersect(src) else { return };
        let (sx, sy, d) = (dst.w / src.w, dst.h / src.h, (1 << lv) as f32);
        draw_texture_ex(&set[frame][lv], dst.x + (cut.x - src.x) * sx, dst.y + (cut.y - src.y) * sy, Color::new(1.0, 1.0, 1.0, alpha), DrawTextureParams {
            dest_size: Some(vec2(cut.w * sx, cut.h * sy)),
            source: Some(Rect::new((cut.x - area.x) / d, (cut.y - area.y) / d, cut.w / d, cut.h / d)),
            ..Default::default()
        });
    });
}
fn paint_alive(id: usize, src: Rect, dst: Rect, t: f32, talking: bool, alpha: f32) {
    paint(id, src, dst, 0, alpha);
    // syllables: the mouth opens and shuts at an uneven pace
    if talking && (t * 17.0).sin() + (t * 7.3).sin() * 0.7 > -0.1 {
        paint(id, src, dst, 1, alpha);
    }
    if (t + id as f32 * 1.7) % 3.7 < 0.13 {
        paint(id, src, dst, 2, alpha);
    }
}
/// A large portrait, `w` wide and 1.25 times as tall, with its top-left at (x, y).
pub fn portrait(who: Face, x: f32, y: f32, w: f32, t: f32, talking: bool, alpha: f32) {
    let h = w * PH / PW;
    let id = who.id();
    // breathing: a slow zoom, livelier while they talk
    let z = 1.03 + (t * 1.3 + id as f32).sin() * 0.008 + if talking { (t * 7.0).sin().abs() * 0.012 } else { 0.0 };
    let (sw, sh) = (PW / z, PH / z);
    let src = Rect::new((PW - sw) / 2.0 + (t * 0.6 + id as f32).sin() * 3.0, PH - sh, sw, sh);
    draw_rectangle(x + 5.0, y + 6.0, w, h, Color::new(0.0, 0.0, 0.0, 0.45 * alpha));
    paint_alive(id, src, Rect::new(x, y, w, h), t, talking, alpha);
    draw_rectangle_lines(x, y, w, h, 7.0, Color::new(0.03, 0.02, 0.05, alpha));
    draw_rectangle_lines(x + 1.0, y + 1.0, w - 2.0, h - 2.0, 4.0, rgba(who.col(), alpha));
}
/// Just the face, in an s x s square, for lists.
pub fn head(who: Face, x: f32, y: f32, s: f32, t: f32) {
    paint_alive(who.id(), Rect::new(80.0, 90.0, 320.0, 320.0), Rect::new(x, y, s, s), t, false, 1.0);
    draw_rectangle_lines(x, y, s, s, 3.0, who.col());
}
