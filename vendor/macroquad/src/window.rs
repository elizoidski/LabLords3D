//! Window and associated to window rendering context related functions.

use crate::{get_context, get_quad_context};

use crate::color::Color;

// miniquad is re-exported for the use in combination with `get_internal_gl`
pub use miniquad;

pub use miniquad::conf::Conf;

/// Block execution until the next frame.
#[must_use = "use `next_frame().await` to advance to the next frame"]
pub fn next_frame() -> crate::exec::FrameFuture {
    crate::thread_assert::same_thread();
    crate::exec::FrameFuture::default()
}

/// Fill window background with solid color.
/// Note: even when "clear_background" is not called explicitly,
/// the screen will be cleared at the beginning of the frame.
pub fn clear_background(color: Color) {
    let context = get_context();

    context.gl.clear(get_quad_context(), color);
}

#[doc(hidden)]
pub fn gl_set_drawcall_buffer_capacity(max_vertices: usize, max_indices: usize) {
    let context = get_context();
    context
        .gl
        .update_drawcall_capacity(get_quad_context(), max_vertices, max_indices);
}

pub struct InternalGlContext<'a> {
    pub quad_context: &'a mut dyn miniquad::RenderingBackend,
    pub quad_gl: &'a mut crate::quad_gl::QuadGl,
}

impl<'a> InternalGlContext<'a> {
    /// Draw all the batched stuff and reset the internal state cache.
    /// May be helpful for combining macroquad's drawing with raw miniquad/opengl calls.
    pub fn flush(&mut self) {
        get_context().perform_render_passes();
    }
}

pub unsafe fn get_internal_gl<'a>() -> InternalGlContext<'a> {
    let context = get_context();

    InternalGlContext {
        quad_context: get_quad_context(),
        quad_gl: &mut context.gl,
    }
}

pub fn screen_width() -> f32 {
    match &get_context().picture.layer {
        Some(l) => l.w,
        None => screen_size().0 / screen_dpi_scale(),
    }
}

pub fn screen_height() -> f32 {
    match &get_context().picture.layer {
        Some(l) => l.h,
        None => screen_size().1 / screen_dpi_scale(),
    }
}

/// How many real pixels one unit is.
///
/// Lab Lords 3D: in a window smaller than 1280 x 720 everything is laid out as if it were that big and then drawn
/// smaller, so the panels never run into each other. On a
/// screen bigger than 1920 x 1080 it all grows instead, so the text stays readable. `set_menu_scale` makes it bigger or
/// smaller still, as far as the panels allow. Steps of 1/20 keep the number of font sizes down.
pub fn screen_dpi_scale() -> f32 {
    unit_scale() * get_context().picture.layer.as_ref().map_or(1.0, |l| l.k)
}
/// The same without the layer that is on.
pub fn unit_scale() -> f32 {
    if let Some(k) = get_context().picture.unit {
        return k;
    }
    let (w, h) = screen_size();
    let room = (w / 1280.0).min(h / 720.0);
    let small = room.clamp(0.6, 1.0);
    let fit = small.max((w / 1920.0).min(h / 1080.0).min(2.5));
    let fit = (fit * get_context().picture.menu).clamp(0.6, room.max(0.6));
    miniquad::window::dpi_scale() * (fit * 20.0 + 0.001).floor() / 20.0
}

// ---------- Lab Lords 3D: a picture with a size of its own ----------
// Everything that would go to the window goes into an off-screen picture instead, and that is put on the window at the
// end of the frame. With no size set, or the size of the window, nothing is different from stock macroquad.

pub(crate) struct Picture {
    want: Option<(u32, u32)>,
    stretch: bool,
    menu: f32,
    unit: Option<f32>,
    layer: Option<Layer>,
    pub(crate) target: Option<crate::texture::RenderTarget>,
    copy: Option<crate::material::Material>,
}
impl Default for Picture {
    fn default() -> Picture {
        Picture { want: None, stretch: false, menu: 1.0, unit: None, layer: None, target: None, copy: None }
    }
}

/// Draw the picture at this size from the next frame on (None: the size of the window). `stretch` fills the window even
/// if the shape is different; otherwise there are black bars.
pub fn set_picture_size(size: Option<(u32, u32)>, stretch: bool) {
    let p = &mut get_context().picture;
    (p.want, p.stretch) = (size, stretch);
}

/// Make everything laid out in units bigger or smaller. 1 is normal.
pub fn set_menu_scale(k: f32) {
    get_context().picture.menu = k;
}

/// Set how many real pixels one unit is (a phone knows better how big things have to be), or go back to the rule above.
pub fn set_unit_scale(k: Option<f32>) {
    get_context().picture.unit = k;
}

/// A screen within the screen: what is drawn while it is on believes that the screen is `w` x `h` units. It appears with
/// its corner at (x, y), `k` times the normal size, and text stays sharp at any size.
#[derive(Clone, Copy, Debug)]
pub struct Layer {
    pub x: f32,
    pub y: f32,
    pub k: f32,
    pub w: f32,
    pub h: f32,
}
/// Turn a layer on (None: off again). They do not nest.
pub fn set_layer(layer: Option<Layer>) {
    let c = get_context();
    if c.picture.layer.take().is_some() {
        c.gl.pop_model_matrix();
    }
    if let Some(l) = layer {
        let m = glam::Mat4::from_translation(glam::vec3(l.x, l.y, 0.0)) * glam::Mat4::from_scale(glam::vec3(l.k, l.k, 1.0));
        c.gl.push_model_matrix(m);
    }
    c.picture.layer = layer;
}
pub fn layer() -> Option<Layer> {
    get_context().picture.layer
}

/// The size of the picture in real pixels.
pub fn screen_size() -> (f32, f32) {
    match &get_context().picture.target {
        Some(t) => (t.texture.width(), t.texture.height()),
        None => miniquad::window::screen_size(),
    }
}

/// Where the picture is on the window, in pixels: left, top, width, height.
fn picture_place(w: f32, h: f32) -> (f32, f32, f32, f32) {
    let (sw, sh) = miniquad::window::screen_size();
    if get_context().picture.stretch {
        return (0.0, 0.0, sw, sh);
    }
    let k = (sw / w).min(sh / h);
    let (dw, dh) = ((w * k).round(), (h * k).round());
    (((sw - dw) / 2.0).floor(), ((sh - dh) / 2.0).floor(), dw, dh)
}

/// From a place on the window to one on the picture.
pub(crate) fn to_picture(x: f32, y: f32) -> (f32, f32) {
    let Some(t) = &get_context().picture.target else { return (x, y) };
    let (w, h) = (t.texture.width(), t.texture.height());
    let (dx, dy, dw, dh) = picture_place(w, h);
    ((x - dx) / dw * w, (y - dy) / dh * h)
}

/// Begin drawing to the window, or to the picture that stands in for it.
pub fn begin_screen_pass(ctx: &mut dyn miniquad::RenderingBackend, action: miniquad::PassAction) {
    match &get_context().picture.target {
        Some(t) => ctx.begin_pass(Some(t.render_pass.raw_miniquad_id()), action),
        None => ctx.begin_default_pass(action),
    }
}

pub(crate) fn picture_begin(color: Color) {
    let (sw, sh) = miniquad::window::screen_size();
    let p = &mut get_context().picture;
    let want = p.want.filter(|(w, h)| *w > 0 && *h > 0 && (*w as f32, *h as f32) != (sw, sh));
    let have = p.target.as_ref().map(|t| (t.texture.width() as u32, t.texture.height() as u32));
    if want != have {
        p.target = want.map(|(w, h)| {
            let t = crate::texture::render_target_ex(w, h, crate::texture::RenderTargetParams { sample_count: 1, depth: true });
            t.texture.set_filter(miniquad::FilterMode::Linear);
            t
        });
    }
    if get_context().picture.target.is_some() {
        let ctx = get_quad_context();
        begin_screen_pass(ctx, miniquad::PassAction::clear_color(color.r, color.g, color.b, 1.0));
        ctx.end_render_pass();
    }
}

pub(crate) fn picture_end() {
    // (with the target taken out, everything goes to the window again)
    let Some(t) = get_context().picture.target.take() else { return };
    let (sw, sh) = miniquad::window::screen_size();
    let (x, y, w, h) = picture_place(t.texture.width(), t.texture.height());
    // its own material, so that nothing see-through in the picture lets the black behind it show
    let copy = get_context().picture.copy.get_or_insert_with(|| {
        let source = miniquad::ShaderSource::Glsl { vertex: COPY_VERTEX, fragment: COPY_FRAGMENT };
        crate::material::load_material(source, Default::default()).expect("picture shader")
    });
    let gl = &mut get_context().gl;
    let ctx = get_quad_context();
    gl.reset();
    gl.render_pass(None);
    gl.viewport(None);
    gl.depth_test(false);
    ctx.begin_default_pass(miniquad::PassAction::clear_color(0.0, 0.0, 0.0, 1.0));
    ctx.end_render_pass();
    crate::material::gl_use_material(copy);
    crate::texture::draw_texture_ex(&t.texture, x, y, crate::color::WHITE, crate::texture::DrawTextureParams { dest_size: Some(crate::math::vec2(w, h)), flip_y: true, ..Default::default() });
    crate::material::gl_use_default_material();
    get_context().gl.draw(ctx, glam::Mat4::orthographic_rh_gl(0.0, sw, sh, 0.0, -1.0, 1.0));
    get_context().picture.target = Some(t);
}

const COPY_VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying highp vec2 uv;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    uv = texcoord;
}"#;
const COPY_FRAGMENT: &str = r#"#version 100
precision highp float;
varying highp vec2 uv;
uniform sampler2D Texture;
void main() {
    gl_FragColor = vec4(texture2D(Texture, uv).rgb, 1.0);
}"#;

/// Request the window size to be the given value. This takes DPI into account.
///
/// Note that the OS might decide to give a different size. Additionally, the size in macroquad won't be updated until the next `next_frame().await`.
pub fn request_new_screen_size(width: f32, height: f32) {
    miniquad::window::set_window_size(
        (width * miniquad::window::dpi_scale()) as u32,
        (height * miniquad::window::dpi_scale()) as u32,
    );
    // We do not set the context.screen_width and context.screen_height here.
    // After `set_window_size` is called, EventHandlerFree::resize will be invoked, setting the size correctly.
    // Because the OS might decide to give a different screen dimension, setting the context.screen_* here would be confusing.
}

/// Toggle whether the window is fullscreen.
pub fn set_fullscreen(fullscreen: bool) {
    miniquad::window::set_fullscreen(fullscreen);
}

/// With `set_panic_handler` set to a handler code, macroquad will use
/// `std::panic::catch_unwind` on user code to catch some panics.
///
/// Sometimes it is nice to let player send a bug report with a screenshot of an
/// error. It is way easier to ask for a screenshot than ask to connect to a phone
/// with adb and post a log.
///
/// For this very case "set_panic_handler" exists.
/// ```ignore
/// set_panic_handler(|msg, backtrace| async move {
///     loop {
///         clear_background(RED);
///         ui::root_ui().label(None, &msg);
///         for line in backtrace.split('\n') {
///             root_ui().label(None, line);
///         }
///         next_frame().await;
///      }
/// });
/// ```
///
/// `set_panic_handler` acts as a second app entry-point, that will be used
/// after a panic in user code will happen. Macroquad will also try to catch some OS
/// panics, but not all of them - some compatibility bugs may end up crashing the app.
///
/// Without `set_panic_handler` macroquad will not use `catch_unwind` at all,
/// therefore `panic_handler` is completely optional.
/// NOTE: only with "backtrace" macroquad feature `backtrace` string will contain an
/// actual backtrace. Otherwise only panic location and message will be available.
/// NOTE: on android, even with "backtrace" nice backtrace is available only if the game is compiled with sdk >= 21.
/// To use sdk >= 21 add "min_sdk_version = 21" to Cargo.toml
pub fn set_panic_handler<T, F>(future: F)
where
    T: std::future::Future<Output = ()> + 'static,
    F: Fn(String, String) -> T + Send + Sync + 'static,
{
    std::panic::set_hook(Box::new(move |info| {
        let message = format!("{info:?}");
        #[cfg(feature = "backtrace")]
        let backtrace_string = format!("{:?}", backtrace::Backtrace::new());
        #[cfg(not(feature = "backtrace"))]
        let backtrace_string = format!("Macroquad compiled without \"backtrace\" feature");
        crate::logging::error!("{}", message);
        crate::logging::error!("{}", backtrace_string);

        crate::get_context().recovery_future = Some(Box::pin(future(message, backtrace_string)));
    }));

    crate::get_context().unwind = true;
}
