//! Display settings: full screen, resolution, the detail of the 3D picture, smooth edges and the size of the menus (F4).
//!
//! In full screen the window always covers the whole screen and the monitor keeps its own mode. A lower (or higher)
//! resolution is a picture of that size, stretched onto the window (`set_picture_size` in the vendored macroquad's
//! window.rs). So no choice in here can leave anybody with a black screen, and Alt+Tab stays quick. In a window the
//! resolution is the size of the window. The choices are kept beside the game in `LabLords3D.display`, in the browser
//! under the same name in localStorage; they belong to the computer, not to a saved game.
use crate::defs::*;
use crate::theme::*;
use crate::theme::MUTED;
use crate::*;
use macroquad::window::{set_menu_scale, set_picture_size};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Display {
    pub fs: bool,
    /// None: whatever the screen or the window has
    pub res: Option<(u32, u32)>,
    /// fill the screen even if the shape is different, instead of black bars
    pub stretch: bool,
    /// size of the 3D picture beside the resolution, in percent
    pub detail: u32,
    /// smooth edges: samples for each pixel, 0 to go by the graphics level
    pub smooth: u32,
    /// size of the menus, in percent
    pub menu: u32,
    /// wait for the monitor (read when the game starts)
    pub vsync: bool,
    /// Windows: a full screen window that the graphics driver does not take over
    pub compat: bool,
}
pub const NORMAL: Display = Display { fs: false, res: None, stretch: false, detail: 100, smooth: 0, menu: 100, vsync: true, compat: false };
static NOW: Mutex<Display> = Mutex::new(NORMAL);

pub const LEAST: (u32, u32) = (800, 450);
pub const MOST: (u32, u32) = (7680, 4320);
const SIZES: [(Option<(u32, u32)>, &str); 12] = [
    (None, "Automatic"),
    (Some((1280, 720)), "1280 x 720"),
    (Some((1366, 768)), "1366 x 768"),
    (Some((1600, 900)), "1600 x 900"),
    (Some((1920, 1080)), "1920 x 1080"),
    (Some((1920, 1200)), "1920 x 1200"),
    (Some((2560, 1080)), "2560 x 1080"),
    (Some((2560, 1440)), "2560 x 1440"),
    (Some((2560, 1600)), "2560 x 1600"),
    (Some((3440, 1440)), "3440 x 1440"),
    (Some((3840, 2160)), "3840 x 2160"),
    (Some((5120, 1440)), "5120 x 1440"),
];
pub const SMOOTH: [(u32, &str); 4] = [(0, "Automatic"), (1, "Off"), (2, "2x"), (4, "4x")];
pub const MENUS: [u32; 6] = [80, 90, 100, 110, 125, 150];

pub fn get() -> Display {
    *NOW.lock().unwrap()
}
fn put(d: Display) {
    *NOW.lock().unwrap() = d;
}
fn fit(w: u32, h: u32) -> (u32, u32) {
    (w.clamp(LEAST.0, MOST.0), h.clamp(LEAST.1, MOST.1))
}

fn write(d: &Display) -> String {
    let b = |on| if on { "on" } else { "off" };
    let res = d.res.map_or("auto".to_string(), |(w, h)| format!("{w}x{h}"));
    format!("fullscreen={}\nresolution={res}\nstretch={}\ndetail={}\nsmooth={}\nmenu={}\nvsync={}\ncompatible={}\n", b(d.fs), b(d.stretch), d.detail, d.smooth, d.menu, b(d.vsync), b(d.compat))
}
/// Anything missing or odd in the file stays as normal.
fn read(s: &str) -> Display {
    let mut d = NORMAL;
    for (k, v) in s.split(['\n', ';']).filter_map(|l| l.split_once('=')) {
        let v = v.trim();
        let (on, n) = (v == "on", v.parse::<u32>().ok());
        match k.trim() {
            "fullscreen" => d.fs = on,
            "resolution" => d.res = v.split_once('x').and_then(|(w, h)| Some(fit(w.trim().parse().ok()?, h.trim().parse().ok()?))),
            "stretch" => d.stretch = on,
            "detail" => d.detail = n.unwrap_or(100).clamp(50, 200),
            "smooth" => d.smooth = n.filter(|n| SMOOTH.iter().any(|s| s.0 == *n)).unwrap_or(0),
            "menu" => d.menu = n.unwrap_or(100).clamp(MENUS[0], MENUS[5]),
            "vsync" => d.vsync = v != "off",
            "compatible" => d.compat = on,
            _ => {}
        }
    }
    d
}

#[cfg(not(target_arch = "wasm32"))]
fn file() -> std::path::PathBuf {
    std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_default().join("LabLords3D.display")
}
#[cfg(not(target_arch = "wasm32"))]
fn testing() -> bool {
    std::env::var("LL_TEST").is_ok() || std::env::var("LL_DISPLAY").is_ok()
}
/// Read the choices, before there is a window. LL_DISPLAY="resolution=1280x720;detail=50" is for tests, which neither
/// read nor write the file.
pub fn start() {
    #[cfg(target_arch = "wasm32")]
    let s = web::display();
    #[cfg(not(target_arch = "wasm32"))]
    let s = if testing() { std::env::var("LL_DISPLAY").ok() } else { std::fs::read_to_string(file()).ok() };
    put(read(&s.unwrap_or_default()));
    #[cfg(windows)]
    win::sharp();
}
fn keep() {
    #[cfg(target_arch = "wasm32")]
    web::keep_display(&write(&get()));
    #[cfg(not(target_arch = "wasm32"))]
    if !testing() {
        let _ = std::fs::write(file(), write(&get()));
    }
}

/// How big the window starts.
pub fn first_size() -> (i32, i32) {
    let (w, h) = (1440, 860);
    #[cfg(windows)]
    let (w, h) = win::first_size(w, h);
    // (a chosen resolution is set once the window is there, see `tick`)
    (w, h)
}

/// How far the 3D picture was made smaller to keep a phone smooth: 0 not at all, up to 2.
static EASE: AtomicU8 = AtomicU8::new(0);

/// How big the 3D picture is for a screen picture of this many pixels.
pub fn scene_size(w: f32, h: f32) -> (u32, u32) {
    let detail = get().detail;
    if touch::on() && detail == 100 && !std::env::var("LL_TEST").is_ok() {
        // phones have more pixels than anybody can see and a small battery: only the menus get all of them
        let k = (1_050_000.0 / (w * h)).sqrt().min(1.0) * [1.0, 0.8, 0.64][EASE.load(Relaxed).min(2) as usize];
        return ((w * k).round().max(16.0) as u32, (h * k).round().max(16.0) as u32);
    }
    let k = detail as f32 / 100.0;
    // no more than twice a 4K screen: beyond that graphics cards run out of memory. The full size always goes, though
    let k = k.min((16_600_000.0 / (w * h)).sqrt().max(1.0)).min((8192.0 / w.max(h)).max(1.0));
    ((w * k).round().max(16.0) as u32, (h * k).round().max(16.0) as u32)
}
/// Samples for each pixel of the 3D picture.
pub fn samples() -> i32 {
    match get().smooth {
        0 => if low::low() { 1 } else { 4 },
        n => n as i32,
    }
}

/// What the window was last told.
#[derive(Default)]
pub struct Told {
    fs: bool,
    compat: bool,
    res: Option<(u32, u32)>,
    dirty: bool,
}

impl App {
    /// Every frame: bring the window and the picture in line with the choices.
    pub fn display_tick(&mut self) {
        let d = get();
        let t = &mut self.hud.told;
        #[cfg(target_arch = "wasm32")]
        {
            // (Esc leaves full screen in a browser without asking us, and the page cannot be resized from in here)
            self.hud.fs = web::full_screen();
            set_picture_size(d.res, d.stretch);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let moved = d.fs != t.fs || (d.fs && d.compat != t.compat);
            #[cfg(windows)]
            let done = !moved || win::full(d.fs, d.compat);
            #[cfg(not(windows))]
            let done = {
                if moved {
                    set_fullscreen(d.fs);
                }
                true
            };
            if done {
                // a resolution picked for a window is the size of that window
                if !d.fs && d.res.is_some() && (moved || d.res != t.res) {
                    let (w, h) = d.res.unwrap();
                    #[cfg(windows)]
                    win::resize(w as i32, h as i32);
                    #[cfg(not(windows))]
                    macroquad::miniquad::window::set_window_size(w, h);
                }
                (t.fs, t.compat, t.res) = (d.fs, d.compat, d.res);
            }
            self.hud.fs = t.fs;
            set_picture_size(d.res.filter(|_| t.fs), d.stretch);
        }
        set_menu_scale(d.menu as f32 / 100.0);
        if touch::on() {
            // (what was picked for a monitor says nothing about a phone)
            set_picture_size(None, false);
        }
        if t.dirty && !is_mouse_button_down(MouseButton::Left) {
            t.dirty = false;
            keep();
        }
    }
    /// On phones: when it does not run smoothly, make the 3D picture smaller, and in the end take the lightest graphics
    /// unless the player picked a level.
    pub fn ease(&mut self) {
        let ft = get_frame_time();
        // (the first seconds of a game are spent building the city)
        if !touch::on() || self.state != State::Play || self.g.as_ref().is_none_or(|g| g.t < 8.0) || low::ultra() || std::env::var("LL_TEST").is_ok() {
            return;
        }
        // (a hiccup of half a second is something loading, not a slow phone)
        let slow = &mut self.post.slow;
        *slow = if ft > 1.0 / 38.0 && ft < 0.5 { *slow + ft } else { (*slow - ft * 0.7).max(0.0) };
        if *slow < 3.0 {
            return;
        }
        *slow = 0.0;
        let step = EASE.load(Relaxed);
        if step < 2 && get().detail == 100 {
            EASE.store(step + 1, Relaxed);
        } else if ft > 1.0 / 27.0 && !low::chosen() {
            self.set_graphics(low::Gfx::Ultra);
            self.g.as_mut().unwrap().toast("Lighter graphics now, to keep it smooth.", false);
        }
    }
    pub fn set_display(&mut self, d: Display) {
        if d != get() {
            put(d);
            self.hud.told.dirty = true;
        }
    }
    pub fn toggle_fs(&mut self) {
        let fs = !self.hud.fs;
        #[cfg(target_arch = "wasm32")]
        set_fullscreen(fs);
        self.set_display(Display { fs, ..get() });
    }
    pub fn open_display(&mut self) {
        // (what was typed before it opened)
        while get_char_pressed().is_some() {}
        let (w, h) = get().res.unwrap_or_else(|| {
            let (w, h) = macroquad::miniquad::window::screen_size();
            (w as u32, h as u32)
        });
        self.hud.display = Some(Page { size: [w.to_string(), h.to_string()], at: None });
    }

    /// The page itself. The game stands still behind it.
    pub fn draw_display(&mut self) {
        let Some(mut page) = self.hud.display.take() else { return };
        let was = get();
        let mut d = was;
        let (sw, sh) = (screen_width(), screen_height());
        let (w, h) = (640.0f32.min(sw - 24.0), 636.0f32.min(sh - 16.0));
        let r = Rect::new(((sw - w) / 2.0).round(), ((sh - h) / 2.0).round(), w, h);
        dim(0.5);
        let mut open = !self.ui.window(r, Ic::Full, "DISPLAY");
        let (x, iw) = (r.x + 20.0, r.w - 40.0);
        let mut y = r.y + 64.0;
        let rh = 32.0;
        let half = (iw - 8.0) / 2.0;

        if self.ui.switch(Rect::new(x, y, iw, rh), Ic::Full, "Full screen (F11)", self.hud.fs) {
            self.toggle_fs();
            d.fs = get().fs;
        }
        y += rh + 10.0;

        // ---- resolution ----
        let (pw, ph) = macroquad::window::screen_size();
        let (ww, wh) = macroquad::miniquad::window::screen_size();
        let note = if (pw, ph) == (ww, wh) { format!("now {pw:.0} x {ph:.0}") } else { format!("now {pw:.0} x {ph:.0}, shown at {ww:.0} x {wh:.0}") };
        y = self.ui.head("RESOLUTION", &note, x, y, iw);
        let cw = (iw - 18.0) / 4.0;
        for (i, (res, name)) in SIZES.into_iter().enumerate() {
            let b = Rect::new(x + (i % 4) as f32 * (cw + 6.0), y + (i / 4) as f32 * 36.0, cw, 30.0);
            if self.ui.choice(b, name, d.res == res, ACID) {
                d.res = res;
                if let Some((w, h)) = res {
                    page.size = [w.to_string(), h.to_string()];
                }
                page.at = None;
            }
        }
        y += 3.0 * 36.0 + 2.0;
        // any other size, typed in
        let own = d.res.is_some() && !SIZES.iter().any(|s| s.0 == d.res);
        self.ui.text("Your own size", x + 4.0, y + 21.0, 15, if own { ACID } else { INK });
        if self.ui.pressed {
            page.at = None;
        }
        for i in 0..2 {
            let b = Rect::new(x + 118.0 + i as f32 * 122.0, y, 96.0, 30.0);
            if self.ui.click(b).1 {
                page.at = Some(i);
                page.size[i].clear();
            }
            let on = page.at == Some(i);
            well(b);
            edge(b, 4.0, 1.0, if on { ACID } else { hair(0.2) });
            let s = format!("{}{}", page.size[i], if on && get_time() % 1.0 < 0.5 { "|" } else { "" });
            self.ui.text(&s, b.x + 12.0, b.y + 20.5, 16, INK);
        }
        self.ui.text("x", x + 223.0, y + 20.0, 16, MUTED);
        while let Some(ch) = get_char_pressed() {
            if let Some(s) = page.at.map(|i| &mut page.size[i]).filter(|s| ch.is_ascii_digit() && s.len() < 4) {
                s.push(ch);
            }
        }
        if let Some(i) = page.at {
            if is_key_pressed(KeyCode::Backspace) {
                page.size[i].pop();
            }
            if is_key_pressed(KeyCode::Tab) {
                page.at = Some(1 - i);
                page.size[1 - i].clear();
            }
        }
        let typed = page.size[0].parse().ok().zip(page.size[1].parse().ok());
        let ok = typed.is_some_and(|(w, h)| fit(w, h) == (w, h));
        let enter = page.at.is_some() && (is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter)) && !is_key_down(KeyCode::LeftAlt);
        if (self.ui.button(Rect::new(x + 352.0, y, 84.0, 30.0), "Use it", ok && d.res != typed, ACID) || enter) && ok {
            d.res = typed;
            page.at = None;
        }
        if !ok {
            self.ui.text(&format!("{} x {} up to {} x {}", LEAST.0, LEAST.1, MOST.0, MOST.1), x + 446.0, y + 20.0, 13, BAD);
        }
        y += 38.0;
        for (i, (on, name)) in [(false, "Keep the shape (black bars)"), (true, "Stretch to fill the screen")].into_iter().enumerate() {
            if self.ui.choice(Rect::new(x + i as f32 * (half + 8.0), y, half, 30.0), name, d.stretch == on, ACID) {
                d.stretch = on;
            }
        }
        y += 40.0;

        // ---- the 3D picture ----
        let (gw, gh) = scene_size(pw, ph);
        y = self.ui.head("3D PICTURE", &format!("drawn at {gw} x {gh}; lower is faster, higher is sharper"), x, y, iw);
        if let Some(v) = self.ui.slider(Rect::new(x, y, iw, rh), Ic::Eye, &format!("3D detail: {}%", d.detail), (d.detail as f32 - 50.0) / 150.0) {
            d.detail = 50 + (v * 30.0).round() as u32 * 5;
        }
        y += rh + 6.0;
        self.ui.text("Smooth edges", x + 4.0, y + 21.0, 15, INK);
        let bw = (iw - 118.0 - 18.0) / 4.0;
        for (i, (n, name)) in SMOOTH.into_iter().enumerate() {
            if self.ui.choice(Rect::new(x + 118.0 + i as f32 * (bw + 6.0), y, bw, 30.0), name, d.smooth == n, ACID) {
                d.smooth = n;
            }
        }
        y += 40.0;

        // ---- the menus ----
        y = self.ui.head("MENU SIZE", "as far as the resolution has room for it", x, y, iw);
        let bw = (iw - 30.0) / 6.0;
        for (i, n) in MENUS.into_iter().enumerate() {
            if self.ui.choice(Rect::new(x + i as f32 * (bw + 6.0), y, bw, 30.0), &format!("{n}%"), d.menu == n, ACID) {
                d.menu = n;
            }
        }
        y += 40.0;
        if !WEB {
            let vw = if cfg!(windows) { half } else { iw };
            let b = Rect::new(x, y, vw, rh);
            if self.ui.switch(b, Ic::Mast, "V-sync (after a restart)", d.vsync) {
                d.vsync = !d.vsync;
            }
            self.ui.tip(b, "On: no tearing. Off: may react a little faster.");
            if cfg!(windows) {
                let b = Rect::new(x + half + 8.0, y, half, rh);
                if self.ui.switch(b, Ic::Shield, "Compatible full screen", d.compat) {
                    d.compat = !d.compat;
                }
                self.ui.tip(b, "Try this if full screen flickers, tears or shows broken parts.");
            }
        }
        if WEB {
            // (a laptop with a touch screen counts as a computer until told otherwise)
            let b = Rect::new(x, y, iw, rh);
            if self.ui.switch(b, Ic::Aim, "Touch controls, as on a phone", touch::on()) {
                touch::choose(1);
            }
        }
        let by = r.y + r.h - 46.0;
        if self.ui.button(Rect::new(x, by, half, 34.0), "Back to normal", Display { fs: d.fs, ..NORMAL } != d, rgba(ACID, 0.3)) {
            d = Display { fs: d.fs, ..NORMAL };
        }
        if self.ui.primary(Rect::new(x + half + 8.0, by, half, 34.0), "DONE", ACID) || is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::F4) {
            open = false;
        }
        self.ui.draw_tip();
        if d != was {
            self.set_display(d);
        }
        if open {
            self.hud.display = Some(page);
        }
    }
}

/// LL_RES: the menu, the game and this page at many sizes. The first frame after a change has to look like the ones after it.
pub async fn check(app: &mut App, shot: &str) {
    let mut bad = 0;
    let draw = |app: &mut App, what: usize| {
        clear_background(BLACK);
        match what {
            0 => {
                app.draw_city(0.0);
                app.draw_menu();
            }
            1 => {
                app.draw_world();
                app.draw_hud();
            }
            _ => {
                app.open_display();
                app.draw_display();
            }
        }
    };
    for (n, s) in ["resolution=1280x720", "resolution=2560x1440", "resolution=1920x1080;detail=50", "resolution=3440x1440;menu=125", "resolution=1024x768;smooth=1", "resolution=800x450", "resolution=3840x2160", "resolution=1600x900;detail=150;smooth=4;stretch=on"].iter().enumerate() {
        put(read(s));
        let d = get();
        set_picture_size(d.res, d.stretch);
        set_menu_scale(d.menu as f32 / 100.0);
        next_frame().await;
        for what in 0..3 {
            draw(app, what);
            let first = get_screen_data();
            next_frame().await;
            draw(app, what);
            let then = get_screen_data();
            next_frame().await;
            let size = (first.width as u32, first.height as u32) == d.res.unwrap();
            let off = first.bytes.iter().zip(&then.bytes).filter(|(a, b)| a.abs_diff(**b) > 60).count() as f32 / first.bytes.len() as f32;
            // (the game moves a little between the two)
            let ok = size && off < if what == 1 { 0.01 } else { 0.0005 };
            bad += !ok as i32;
            println!("{} {s} page {what}: {} x {}, {:.3}% differs", if ok { "ok" } else { "FAILED" }, first.width, first.height, off * 100.0);
            first.export_png(&format!("{shot}_res{n}_{what}.png"));
        }
    }
    println!("resolution check: {}", if bad == 0 { "ok" } else { "FAILED" });
}

/// The open page: the size being typed, and in which of the two boxes.
pub struct Page {
    size: [String; 2],
    at: Option<usize>,
}

/// The window on Windows. miniquad can go full screen by itself, but always on the first monitor, and it forgets how big
/// the window was.
#[cfg(windows)]
mod win {
    use std::sync::Mutex;
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct Rc {
        l: i32,
        t: i32,
        r: i32,
        b: i32,
    }
    #[repr(C)]
    struct Monitor {
        size: u32,
        all: Rc,
        work: Rc,
        flags: u32,
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Placement {
        size: u32,
        flags: u32,
        show: u32,
        min: [i32; 2],
        max: [i32; 2],
        normal: Rc,
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetActiveWindow() -> isize;
        fn SetProcessDPIAware() -> i32;
        fn GetDC(h: isize) -> isize;
        fn ReleaseDC(h: isize, dc: isize) -> i32;
        fn GetSystemMetrics(i: i32) -> i32;
        fn MonitorFromWindow(h: isize, f: u32) -> isize;
        fn GetMonitorInfoW(m: isize, i: *mut Monitor) -> i32;
        fn GetWindowPlacement(h: isize, p: *mut Placement) -> i32;
        fn SetWindowPlacement(h: isize, p: *const Placement) -> i32;
        fn GetWindowRect(h: isize, r: *mut Rc) -> i32;
        fn GetClientRect(h: isize, r: *mut Rc) -> i32;
        fn SetWindowPos(h: isize, after: isize, x: i32, y: i32, w: i32, h: i32, f: u32) -> i32;
        fn GetWindowLongPtrW(h: isize, i: i32) -> isize;
        fn SetWindowLongPtrW(h: isize, i: i32, v: isize) -> isize;
        fn IsZoomed(h: isize) -> i32;
        fn ShowWindow(h: isize, n: i32) -> i32;
    }
    #[link(name = "gdi32")]
    unsafe extern "system" {
        fn GetDeviceCaps(dc: isize, i: i32) -> i32;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleA(n: *const u8) -> isize;
        fn GetProcAddress(m: isize, n: *const u8) -> *const std::ffi::c_void;
    }
    const STYLE: i32 = -16;
    const POPUP: isize = 0x8000_0000;
    /// caption, borders, and the boxes in the corner: everything a full screen window goes without
    const FRAME: isize = 0x00CF_0000;
    /// how things were before full screen
    static BEFORE: Mutex<Option<(isize, Placement)>> = Mutex::new(None);

    /// Tell Windows that we work in real pixels. Without this a scaled desktop (125%, 150%...) draws the game smaller and
    /// blows it up, which is blurry and makes every resolution a lie.
    pub fn sharp() {
        unsafe {
            let f = GetProcAddress(GetModuleHandleA(c"user32.dll".as_ptr() as _), c"SetProcessDpiAwarenessContext".as_ptr() as _);
            if !f.is_null() {
                let f: unsafe extern "system" fn(isize) -> i32 = std::mem::transmute(f);
                // (each monitor with its own scale, version 2; Windows 10 from 2017 on)
                if f(-4) != 0 {
                    return;
                }
            }
            SetProcessDPIAware();
        }
    }
    /// The first window looks as big as it did before `sharp`, and fits on the screen.
    pub fn first_size(w: i32, h: i32) -> (i32, i32) {
        unsafe {
            let dc = GetDC(0);
            let k = GetDeviceCaps(dc, 88).max(96) as f32 / 96.0;
            ReleaseDC(0, dc);
            let most = |v: i32, screen: i32, edge: f32| ((v as f32 * k) as i32).min(screen - (edge * k) as i32).max(640);
            (most(w, GetSystemMetrics(0), 40.0), most(h, GetSystemMetrics(1), 110.0))
        }
    }
    fn monitor(h: isize) -> Option<Monitor> {
        let mut m = Monitor { size: size_of::<Monitor>() as u32, all: Rc::default(), work: Rc::default(), flags: 0 };
        (unsafe { GetMonitorInfoW(MonitorFromWindow(h, 2), &mut m) } != 0).then_some(m)
    }
    /// Go to full screen on the monitor the window is on, or back to the window as it was. False when it has to be tried again.
    pub fn full(on: bool, compat: bool) -> bool {
        unsafe {
            let h = GetActiveWindow();
            if h == 0 {
                return false;
            }
            let mut before = BEFORE.lock().unwrap();
            if on {
                let Some(m) = monitor(h) else { return false };
                if before.is_none() {
                    let mut p: Placement = std::mem::zeroed();
                    p.size = size_of::<Placement>() as u32;
                    GetWindowPlacement(h, &mut p);
                    *before = Some((GetWindowLongPtrW(h, STYLE), p));
                }
                SetWindowLongPtrW(h, STYLE, (GetWindowLongPtrW(h, STYLE) & !FRAME) | POPUP);
                // Drivers take over a window that covers the monitor exactly, and some draw rubbish then or when something
                // else shows up on top. One line more, below the edge, and they leave it alone
                SetWindowPos(h, 0, m.all.l, m.all.t, m.all.r - m.all.l, m.all.b - m.all.t + compat as i32, 0x0020);
            } else if let Some((style, p)) = before.take() {
                SetWindowLongPtrW(h, STYLE, style);
                SetWindowPlacement(h, &p);
                // (frame changed; no move, no size, same order)
                SetWindowPos(h, 0, 0, 0, 0, 0, 0x0020 | 0x0001 | 0x0002 | 0x0004);
            }
            true
        }
    }
    /// Give the window this much room inside, and keep it on the screen.
    pub fn resize(w: i32, h: i32) {
        unsafe {
            let wnd = GetActiveWindow();
            let Some(m) = monitor(wnd).filter(|_| wnd != 0) else { return };
            if IsZoomed(wnd) != 0 {
                ShowWindow(wnd, 9);
            }
            let (mut o, mut i) = (Rc::default(), Rc::default());
            GetWindowRect(wnd, &mut o);
            GetClientRect(wnd, &mut i);
            let (w, h) = (w + (o.r - o.l) - i.r, h + (o.b - o.t) - i.b);
            let (x, y) = (o.l.min(m.work.r - w).max(m.work.l), o.t.min(m.work.b - h).max(m.work.t));
            SetWindowPos(wnd, 0, x, y, w, h, 0x0004);
        }
    }
}
