//! Post-processing for the 3D city: the scene renders into an off-screen target, then gets a colour grade and a
//! bloom pass (neon, windows, muzzle flashes and fire glow). Not on Low graphics (low.rs).
use macroquad::prelude::*;
use miniquad::{BlendFactor, BlendState, BlendValue, Equation, PipelineParams};

const VERT: &str = r#"#version 100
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

/// Keeps only the bright parts, averaged over a few taps so the downsample doesn't sparkle.
const BRIGHT: &str = r#"#version 100
precision mediump float;
varying highp vec2 uv;
uniform sampler2D Texture;
uniform vec2 Texel;
uniform float Threshold;
vec3 tap(vec2 o) { return texture2D(Texture, uv + o * Texel).rgb; }
void main() {
    vec3 c = (tap(vec2(-1.0, -1.0)) + tap(vec2(1.0, -1.0)) + tap(vec2(-1.0, 1.0)) + tap(vec2(1.0, 1.0))) * 0.25;
    float l = max(c.r, max(c.g, c.b));
    float k = clamp((l - Threshold) / (1.0 - Threshold), 0.0, 1.0);
    // saturated colours (neon) count a little more than white
    float sat = l - min(c.r, min(c.g, c.b));
    gl_FragColor = vec4(c * k * k * (1.0 + sat), 1.0);
}"#;

const BLUR: &str = r#"#version 100
precision mediump float;
varying highp vec2 uv;
uniform sampler2D Texture;
uniform vec2 Dir;
void main() {
    vec3 s = texture2D(Texture, uv).rgb * 0.2270;
    s += texture2D(Texture, uv + Dir * 1.3846).rgb * 0.3162;
    s += texture2D(Texture, uv - Dir * 1.3846).rgb * 0.3162;
    s += texture2D(Texture, uv + Dir * 3.2308).rgb * 0.0703;
    s += texture2D(Texture, uv - Dir * 3.2308).rgb * 0.0703;
    gl_FragColor = vec4(s, 1.0);
}"#;

/// Colour grade: a touch more contrast and colour, cool shadows, warm highlights, then the mood of the weather and
/// the hour. In a heat wave the air shimmers.
const GRADE: &str = r#"#version 100
precision mediump float;
varying highp vec2 uv;
uniform sampler2D Texture;
uniform float Night;
uniform vec3 Mul;
uniform vec4 Mood;
void main() {
    // Mood: colour, contrast, shimmer strength, shimmer phase
    vec2 q = uv;
    if (Mood.z > 0.01) {
        q.x += Mood.z * 0.0011 * sin(uv.y * 95.0 + Mood.w) * sin(uv.x * 23.0 + Mood.w * 2.0);
        q.y += Mood.z * 0.0007 * sin(uv.y * 61.0 - Mood.w * 2.0 + uv.x * 31.0);
    }
    vec3 c = texture2D(Texture, q).rgb;
    float l = dot(c, vec3(0.299, 0.587, 0.114));
    c = mix(vec3(l), c, 1.14 * Mood.x);
    c = (c - 0.5) * 1.07 * Mood.y + 0.5;
    vec3 shadow = vec3(0.92, 0.97, 1.10);
    vec3 light = vec3(1.05, 1.0, 0.94);
    c *= mix(shadow, light, smoothstep(0.1, 0.7, l));
    c *= Mul;
    // lift the very darkest tones a little at night so the streets don't go to mud
    c += vec3(0.010, 0.014, 0.026) * Night * (1.0 - smoothstep(0.0, 0.25, l));
    gl_FragColor = vec4(clamp(c, 0.0, 1.0), 1.0);
}"#;

/// Only the picture as it is, for Low.
const PLAIN: &str = r#"#version 100
precision mediump float;
varying highp vec2 uv;
uniform sampler2D Texture;
void main() {
    gl_FragColor = vec4(texture2D(Texture, uv).rgb, 1.0);
}"#;

const ADD: &str = r#"#version 100
precision mediump float;
varying highp vec2 uv;
uniform sampler2D Texture;
uniform float Strength;
void main() {
    gl_FragColor = vec4(texture2D(Texture, uv).rgb * Strength, 1.0);
}"#;

pub struct Post {
    pub on: bool,
    /// seconds in a row the game ran slower than 30 fps
    pub slow: f32,
    /// the hint about lighter graphics was given already
    pub auto_off: bool,
    size: (u32, u32),
    scene: Option<RenderTarget>,
    a: Option<RenderTarget>,
    b: Option<RenderTarget>,
    m_bright: Material,
    m_blur: Material,
    m_blur_v: Material,
    m_grade: Material,
    m_add: Material,
    m_plain: Material,
    samples: i32,
}

fn mat(frag: &str, uniforms: Vec<UniformDesc>, additive: bool) -> Material {
    let pipeline_params = if additive {
        PipelineParams { color_blend: Some(BlendState::new(Equation::Add, BlendFactor::One, BlendFactor::One)), ..Default::default() }
    } else {
        PipelineParams { color_blend: Some(BlendState::new(Equation::Add, BlendFactor::Value(BlendValue::SourceAlpha), BlendFactor::OneMinusValue(BlendValue::SourceAlpha))), ..Default::default() }
    };
    load_material(ShaderSource::Glsl { vertex: VERT, fragment: frag }, MaterialParams { pipeline_params, uniforms, textures: vec![] }).expect("post shader")
}

impl Post {
    pub fn new() -> Post {
        Post {
            on: !crate::low::low() && std::env::var("LL_NOPOST").is_err(),
            slow: 0.0,
            auto_off: false,
            size: (0, 0),
            scene: None,
            a: None,
            b: None,
            m_bright: mat(BRIGHT, vec![UniformDesc::new("Texel", UniformType::Float2), UniformDesc::new("Threshold", UniformType::Float1)], false),
            m_blur: mat(BLUR, vec![UniformDesc::new("Dir", UniformType::Float2)], false),
            m_blur_v: mat(BLUR, vec![UniformDesc::new("Dir", UniformType::Float2)], false),
            m_grade: mat(GRADE, vec![UniformDesc::new("Night", UniformType::Float1), UniformDesc::new("Mul", UniformType::Float3), UniformDesc::new("Mood", UniformType::Float4)], false),
            m_plain: load_material(ShaderSource::Glsl { vertex: VERT, fragment: PLAIN }, Default::default()).expect("plain shader"),
            samples: 0,
            m_add: mat(ADD, vec![UniformDesc::new("Strength", UniformType::Float1)], true),
        }
    }

    /// The target the 3D camera should draw into this frame (None = straight to the screen).
    pub fn target(&mut self) -> Option<RenderTarget> {
        let d = screen_dpi_scale();
        let (fw, fh) = ((screen_width() * d).round(), (screen_height() * d).round());
        let (w, h) = crate::display::scene_size(fw, fh);
        let n = crate::display::samples();
        // Low draws straight to the screen, unless the display settings ask for another size or smooth edges
        if !self.on && n == 1 && (w, h) == (fw as u32, fh as u32) {
            (self.scene, self.a, self.b) = (None, None, None);
            return None;
        }
        if self.size != (w, h) || self.samples != n || self.scene.is_none() {
            self.samples = n;
            let s = render_target_ex(w, h, RenderTargetParams { sample_count: n, depth: true });
            s.texture.set_filter(FilterMode::Linear);
            let (qw, qh) = ((w / 4).max(4), (h / 4).max(4));
            let a = render_target(qw, qh);
            a.texture.set_filter(FilterMode::Linear);
            let b = render_target(qw, qh);
            b.texture.set_filter(FilterMode::Linear);
            self.scene = Some(s);
            self.a = Some(a);
            self.b = Some(b);
            self.size = (w, h);
        }
        self.scene.clone()
    }

    fn pass(rt: &RenderTarget, src: &Texture2D, m: &Material, flip: bool) {
        let (w, h) = (rt.texture.width(), rt.texture.height());
        let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, w, h));
        cam.render_target = Some(rt.clone());
        set_camera(&cam);
        clear_background(BLACK);
        gl_use_material(m);
        draw_texture_ex(src, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), flip_y: flip, ..Default::default() });
        gl_use_default_material();
        unsafe {
            get_internal_gl().flush();
        }
    }

    /// Put the finished frame on the screen: graded scene, then the glow on top. `night` 0..1, `glow` strength,
    /// `mood` the colours of the weather and the hour, `t` seconds.
    pub fn finish(&mut self, night: f32, glow: f32, mood: crate::weather::Grade, t: f32) {
        let (Some(scene), Some(a), Some(b)) = (self.scene.clone(), self.a.clone(), self.b.clone()) else { return };
        let (sw, sh) = (screen_width(), screen_height());
        if !self.on {
            set_default_camera();
            gl_use_material(&self.m_plain);
            draw_texture_ex(&scene.texture, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(sw, sh)), flip_y: true, ..Default::default() });
            gl_use_default_material();
            return;
        }
        let (qw, qh) = (a.texture.width(), a.texture.height());
        // bright pass into a, blur a -> b -> a
        self.m_bright.set_uniform("Texel", vec2(1.0 / scene.texture.width(), 1.0 / scene.texture.height()));
        self.m_bright.set_uniform("Threshold", 0.62 - 0.12 * night);
        let fl = true;
        Self::pass(&a, &scene.texture, &self.m_bright, fl);
        self.m_blur.set_uniform("Dir", vec2(1.0 / qw, 0.0));
        self.m_blur_v.set_uniform("Dir", vec2(0.0, 1.0 / qh));
        for _ in 0..2 {
            Self::pass(&b, &a.texture, &self.m_blur, false);
            Self::pass(&a, &b.texture, &self.m_blur_v, false);
        }
        set_default_camera();
        self.m_grade.set_uniform("Night", night);
        self.m_grade.set_uniform("Mul", mood.mul);
        self.m_grade.set_uniform("Mood", vec4(mood.sat, mood.con, mood.shimmer, (t * 2.2) % std::f32::consts::TAU));
        gl_use_material(&self.m_grade);
        let dbg = std::env::var("LL_BLOOMONLY").is_ok();
        if !dbg { draw_texture_ex(&scene.texture, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(sw, sh)), flip_y: true, ..Default::default() }); } else { clear_background(BLACK); }
        self.m_add.set_uniform("Strength", if dbg { 4.0 } else { glow });
        gl_use_material(&self.m_add);
        draw_texture_ex(&a.texture, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(sw, sh)), flip_y: true, ..Default::default() });
        gl_use_default_material();
    }
}
