//! The shaders of the neon city. All of them share one block of numbers, `U`, filled in `mod.rs` (`Frame::block`).
//! Edge samples can land a hair outside a shape, and a real graphics card turns pow() of a negative number into black
//! dots: always use pw().

pub const COMMON: &str = r#"
precision highp float;
precision highp int;
uniform mat4 VP;
uniform mat4 M2;
uniform vec4 U[24];
#define uCam U[0].xyz
#define uTime U[0].w
#define uRight U[1].xyz
#define uPulse U[1].w
#define uUp U[2].xyz
#define uStars U[2].w
#define uRain U[3].x
#define uSnow U[3].y
#define uFlash U[3].z
#define uFog U[3].w
#define uFlashCol U[4].xyz
#define uVol U[4].w
#define uSkyTop U[5].xyz
#define uSkyMid U[6].xyz
#define uSkyLow U[7].xyz
#define uSkyHor U[8].xyz
#define uDiscA U[9].xyz
#define uDiscB U[10].xyz
#define uDisc U[11]
#define uAmbSky U[12].xyz
#define uAmbLow U[13].xyz
#define uRimL U[14].xyz
#define uRimR U[15].xyz
#define uKey U[16].xyz
#define uAccent U[17].xyz
#define uLdr U[22].x
#define uExp U[22].y
#define uPop U[22].z
#define uAsp U[22].w
#define uPx U[23].xy
#define uWet U[23].z
#define uReflOn U[23].w
float pw(float a, float b){ return pow(max(a, 0.), b); }
vec3 pw(vec3 a, vec3 b){ return pow(max(a, vec3(0.)), b); }
vec3 sane(vec3 c){ return vec3(c.r >= 0. && c.r < 60. ? c.r : 0., c.g >= 0. && c.g < 60. ? c.g : 0., c.b >= 0. && c.b < 60. ? c.b : 0.); }
"#;

/// From light to what the screen shows: bright colours keep their hue instead of washing out to white.
pub const GRADE: &str = r#"
vec3 look(vec3 c){
  c *= uExp; float m = max(c.r, max(c.g, c.b)); vec3 a = 1. - exp(-c * 1.25); float k = (1. - exp(-m * 1.25)) / max(m, 1e-4);
  return pw(mix(c * k, a, .2), vec3(1. / 2.2));
}
vec3 finish(vec3 c, vec2 uv){
  float l = dot(c, vec3(.299, .587, .114)), sat = max(c.r, max(c.g, c.b)) - min(c.r, min(c.g, c.b));
  c = clamp(mix(vec3(l), c, 1. + uPop * (1.05 - .6 * sat)), 0., 1.);
  c = mix(c, c * c * (3. - 2. * c), .3 + .5 * uPop);
  vec2 q = (uv - .5) * vec2(min(uAsp, 1.9) / 1.6, 1.); return c * (1. - .34 * smoothstep(.36, .95, length(q)));
}
// (without a picture that can hold bright light, or on top of a finished one, the finish is done right here)
vec4 done(vec3 c){ return vec4(uLdr > .5 ? finish(look(c), gl_FragCoord.xy * uPx) : c, 1.); }
"#;

/// The sky, the light volume (its slices lie next to each other in one flat picture) and little helpers.
pub const AIR: &str = r#"
uniform sampler2D uVolume;
const vec3 VMIN = vec3(-430., 0., -480.), VSIZE = vec3(860., 340., 680.);
float h11(float p){ p = fract(p * .1031); p *= p + 33.33; p *= p + p; return fract(p); }
float h21(vec2 p){ vec3 q = fract(vec3(p.xyx) * .1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
float vnoise(vec2 p){ vec2 i = floor(p), f = fract(p); f = f*f*(3.-2.*f);
  return mix(mix(h21(i), h21(i+vec2(1,0)), f.x), mix(h21(i+vec2(0,1)), h21(i+vec2(1,1)), f.x), f.y); }
vec3 skyBase(float y){
  y = max(y, 0.);
  vec3 c = mix(uSkyHor, uSkyLow, smoothstep(0., .13, y));
  c = mix(c, uSkyMid, smoothstep(.08, .34, y));
  return mix(c, uSkyTop, smoothstep(.26, .72, y));
}
vec3 fogCol(vec3 d){ return mix(skyBase(abs(d.y) / max(length(d.xz), .001) + .05), uSkyLow, .25) * .8 + uFlashCol * uFlash * .1; }
vec4 slice(vec2 q, float s){ return texture(uVolume, (vec2(mod(s, 10.), floor(s / 10.)) + q) / vec2(10., 8.)); }
vec4 vol(vec3 p){
  vec3 q = (p - VMIN) / VSIZE;
  vec3 e = smoothstep(vec3(0.), vec3(.06), q) * smoothstep(vec3(0.), vec3(.06), 1. - q);
  vec2 xy = clamp(q.xy, vec2(.5 / 96., .5 / 40.), vec2(95.5 / 96., 39.5 / 40.));
  float z = clamp(q.z * 76. - .5, 0., 75.), s = min(floor(z), 74.);
  vec4 v = mix(slice(xy, s), slice(xy, s + 1.), z - s);
  return vec4(v.rgb * v.rgb * 6. * e.x * e.z * step(q.y, 1.2), v.a * e.x * e.z);
}
"#;

/// Everything made of bricks. vF: place on the face and its size. vM: kind of surface, glow or seed, two more numbers.
pub const BRICK_FRAG: &str = r#"
uniform sampler2D uScreen;
in vec3 vP; in vec3 vN; in vec3 vC; in vec4 vF; flat in vec4 vM;
out vec4 outColor;
float bandAt(float i){ int k = int(mod(i, 16.)); return U[18 + k / 4][k - k / 4 * 4]; }
vec3 lampCol(float h, float s){
  return h < .52 ? vec3(1., .5, .08) : h < .74 ? vec3(1., .7, .2) : h < .88 ? vec3(.25, .85, 1.) : (s < .5 ? vec3(1., .25, .75) : vec3(.62, .35, 1.));
}
void courses(inout vec3 alb, inout float gloss, vec2 fw){
  vec2 br = vec2(vF.x / 12., vF.y / 6.); br.x += .5 * mod(floor(br.y), 2.);
  vec2 f = fract(br), bf = abs(f - .5), bw = fw / vec2(12., 6.); float near = clamp(1.15 - max(bw.x, bw.y) * 2.4, 0., 1.);
  float line = max(smoothstep(.5 - .035 - bw.x, .5 - .01, bf.x), smoothstep(.5 - .07 - bw.y, .5 - .02, bf.y)) * near;
  float lip = (smoothstep(.76 - bw.y, .84, f.y) * (1. - line) - .8 * (1. - smoothstep(.1, .2 + bw.y, f.y)) * (1. - line)) * near;
  float tone = h21(floor(br) + floor(vM.y * 91.));
  alb *= (1. - .5 * line) * (1. + .3 * lip) * mix(1., .8 + .4 * tone, near * .8 + .2);
  alb *= mix(.62, 1., smoothstep(0., 46., vF.y)); gloss *= .7 + .6 * tone;
}
void main(){
  vec3 N = normalize(vN), V = normalize(vP - uCam);
  vec3 alb = vC, em = vec3(0.), G = N;
  float kind = floor(vM.x + .5), gloss = 1.;
  vec2 fw = max(fwidth(vF.xy), vec2(1e-4));
  vec3 px = dFdx(vP), py = dFdy(vP); vec2 ux = dFdx(vF.xy), uy = dFdy(vF.xy); float det = ux.x * uy.y - ux.y * uy.x;
  if (kind == 1.) {                          // glowing brick
    float k = vM.y;
    if (vM.w > 3.5) k *= .45 + 1.1 * uPulse;
    else if (vM.w > 2.5) k *= step(.5, fract(uTime * .9 + vM.z)) * .94 + .06;
    else if (vM.w > 1.5) k *= step(.34, fract(vM.z / 3. - uTime * 1.1)) * .82 + .18;
    else if (vM.w > .5) { float f = h11(floor(uTime * 14.) + vM.z * 91.); k *= (fract(uTime * .043 + vM.z) > .965 && f > .45) ? .25 : 1.; }
    vec2 e = min(vF.xy, vF.zw - vF.xy); float bw = min(1.1, min(vF.z, vF.w) * .075);
    float ed = (1. - smoothstep(bw, bw + max(fw.x, fw.y), min(e.x, e.y))) * step(9., min(vF.z, vF.w));
    bool light = e.y < e.x ? vF.y > vF.w * .5 : vF.x < vF.z * .5;
    k *= 1. + ed * (light ? .55 : -.42);
    k *= mix(1., .62 + .38 * abs(N.z), step(9., min(vF.z, vF.w)) * step(vM.w, .5));
    em = alb * k; alb *= .5;
  } else if (kind >= 2. && kind <= 4.) {     // a wall with windows
    float g0 = 1.; courses(alb, g0, fw);
    vec2 cell = vec2(vM.z, vM.w);
    vec2 n = max(floor((vF.zw - vec2(5., 7.)) / cell + .001), 1.);
    vec2 m = (vF.zw - n * cell) * .5;
    vec2 g = (vF.xy - m) / cell, id = floor(g), f = fract(g);
    float in1 = step(0., g.x) * step(0., g.y) * step(g.x, n.x) * step(g.y, n.y);
    vec2 aw = fw / cell;
    vec2 lo = kind == 2. ? vec2(.2, .2) : vec2(.07, .16), hi = kind == 2. ? vec2(.8, .8) : vec2(.93, .92);
    if (kind == 4.) { lo = vec2(.12, .16); hi = vec2(.88, .84); }
    vec2 w2 = smoothstep(lo - aw, lo + aw, f) * (1. - smoothstep(hi - aw, hi + aw, f));
    float win = w2.x * w2.y * in1;
    float far = clamp(max(aw.x, aw.y) * 1.6 - .35, 0., 1.);
    vec2 wu = clamp((f - lo) / (hi - lo), 0., 1.), wa = aw / (hi - lo);
    vec2 fr2 = smoothstep(lo - .05 - aw, lo - .05 + aw, f) * (1. - smoothstep(hi + .05 - aw, hi + .05 + aw, f));
    float frame = fr2.x * fr2.y * in1 * (1. - far) * step(kind, 3.5);
    float sill = step(kind, 2.5) * in1 * (1. - far) * smoothstep(lo.x - .1 - aw.x, lo.x - .1 + aw.x, f.x) * (1. - smoothstep(hi.x + .1 - aw.x, hi.x + .1 + aw.x, f.x));
    float ledge = sill * smoothstep(lo.y - .11 - aw.y, lo.y - .11 + aw.y, f.y) * (1. - smoothstep(lo.y - .04 - aw.y, lo.y - .04 + aw.y, f.y));
    float under = sill * smoothstep(lo.y - .2, lo.y - .11, f.y) * (1. - smoothstep(lo.y - .11 - aw.y, lo.y - .11 + aw.y, f.y));
    win = mix(win, in1 * (hi.x - lo.x) * (hi.y - lo.y), far);
    if (kind == 4.) {                        // a tower that dances like the bars of a music player
      float lev = bandAt(id.x + floor(vM.y * 16.)) * n.y * 1.02;
      float on = smoothstep(id.y, id.y + 1., lev);
      float y = id.y / n.y;
      vec3 ec = mix(mix(uAccent * 1.05, vec3(1., .75, .08), smoothstep(.25, .55, y)), vec3(1., .1, .55), smoothstep(.55, .85, y));
      alb = mix(alb, vec3(.02, .02, .06), win);
      em = ec * win * (on * 2.1 + .07);
    } else {
      float h = h21(id + vM.y * 57.3), hs = h21(id.yx + vM.y * 13.7 + 4.);
      float turn = floor(uTime / 23. + hs * 9.);
      float lit = step(h21(id + turn * 3.1 + vM.y * 7.), kind == 2. ? .56 : .42);
      vec3 lc = lampCol(kind == 2. ? hs * .93 : fract(hs * .5 + .5), h);
      float h2 = h21(id * 1.7 + vM.y * 31.), det2 = 1. - far;
      float shade = mix(.95, .58 + .75 * exp(-2.2 * length((wu - vec2(.5, .92)) * vec2(.8, 1.))), det2);
      if (h2 < .34) { float cx = abs(wu.x - .5) * 2., ed2 = .62 + .16 * (1. - wu.y); shade *= 1. - det2 * smoothstep(ed2 - wa.x * 2., ed2 + wa.x * 2., cx) * (.42 + .16 * sin(wu.x * 60.)); }
      else if (h2 < .56) { float bl = step(.3 + .5 * hs, wu.y); shade *= 1. - det2 * bl * (.3 + .22 * smoothstep(.3, .7, abs(fract(wu.y * 9.) - .5) * 2.)); }
      else if (h2 < .68) { vec2 q = (wu - vec2(.3 + .4 * hs + .04 * sin(uTime * .5 + hs * 40.), 0.)) * vec2(1., (hi.y - lo.y) * cell.y / ((hi.x - lo.x) * cell.x)); float who = max(step(max(abs(q.x), abs(q.y - .52)), .13), step(abs(q.x), .2) * step(q.y, .36)); shade *= 1. - .72 * who * det2; }
      else if (h2 < .8) { float pl = step(abs(wu.x - .72), .12) * step(wu.y, .18) + step(length((wu - vec2(.72, .34)) * vec2(1., .9)), .17); shade *= 1. - .6 * min(pl, 1.) * det2; }
      float mull = 1. - .62 * det2 * (kind == 2. ? max(1. - smoothstep(.03, .03 + aw.x * 1.5, abs(f.x - .5)), 1. - smoothstep(.02, .02 + aw.y * 1.5, abs(wu.y - .62))) : 1. - smoothstep(.012, .012 + aw.x * 1.5, abs(abs(f.x - .5) - .15)));
      vec3 R = reflect(V, N);
      vec3 pane = skyBase(abs(R.y) + (kind == 2. ? .5 : .34)) * (kind == 2. ? .3 : .5) + vec3(.004, .008, .03); pane *= 1. + det2 * 1.3 * (1. - smoothstep(.1, .16, abs(fract(wu.x * .6 + wu.y * .45 + hs) - .5))); pane *= mix(1., mull, .8);
      em = mix(em, mix(pane, lc * shade * mull * (kind == 2. ? 1.3 : 1.05), lit), win);
      alb *= 1. - win;
    }
    alb = mix(alb, alb * 1.5 + .035, max(frame * (1. - win) * .75, 0.)); alb = mix(alb, alb * 1.9 + .07, ledge); alb *= 1. - .5 * under;
    gloss = .5;
  } else if (kind == 7.) {                   // a plain brick wall
    gloss = .5; courses(alb, gloss, fw);
  } else if (kind == 5.) {                   // shop window
    vec2 u = vF.xy / vF.zw; float n = max(floor(vF.z / 13.), 1.);
    float f = fract(u.x * n), a = fwidth(u.x * n);
    float bar = smoothstep(.04, .04 + a, f) * (1. - smoothstep(.96 - a, .96, f));
    vec2 sh = vec2(u.x * vF.z / 4.6, u.y * 3.), si = floor(sh), q = fract(sh) - .5; float sa = max(fwidth(sh.x), fwidth(sh.y)), near = clamp(1.3 - sa * 1.6, 0., 1.);
    float id = h21(si + floor(vM.y * 37.)); vec3 goods = .5 + .5 * cos(6.283 * (id * 5. + vec3(0., .33, .67))); goods = goods * goods * 1.5;
    float body = id < .55 ? length((q - vec2(0., -.14)) * vec2(1., 1.15)) - .27 : max(abs(q.x) - .24, abs(q.y + .1) - .3), neck = max(abs(q.x) - .085, abs(q.y - .12) - .24);
    float it = (1. - smoothstep(-sa * .5, sa * .5, min(body, neck))) * step(.12, id); float board = 1. - smoothstep(-.44 - sa, -.44 + sa, q.y);
    vec3 back = vec3(1., .62, .24) * (.62 + .55 * exp(-3. * abs(q.y - .5)));
    em = mix(back, goods * (1. + .5 * q.y), it * near * .92); em *= 1. - .6 * board * near; em = mix(em, vec3(1., .66, .34) * .8, (1. - near) * .6);
    em *= (.85 + .35 * u.y) * mix(.16, 1., bar); alb *= .3;
  } else if (kind == 6.) {                   // an LED board; vM.y picks the half of the picture
    vec2 u = vF.xy / vF.zw, lp = vec2(192., 48.);
    vec2 g = fract(u * lp) - .5; float a = max(fwidth(u.x * lp.x), fwidth(u.y * lp.y));
    float dotm = mix(1. - smoothstep(.34, .5, length(g)), .62, clamp(a * 1.4 - .3, 0., 1.));
    vec2 sn = a > .7 ? u : (floor(u * lp) + .5) / lp; sn.y = (1. - sn.y + vM.y) * .5;
    em = pw(texture(uScreen, sn).rgb, vec3(2.2)) * dotm * 3.1 + vec3(.012, .008, .03); alb = vec3(.01);
  } else {                                   // plain plastic: bright bevels along the edges
    vec2 e = min(vF.xy, vF.zw - vF.xy);
    float bw = min(.55, min(vF.z, vF.w) * .1);
    float ed = 1. - smoothstep(bw, bw + max(fw.x, fw.y) * 1.2, min(e.x, e.y));
    ed *= clamp(1.4 - max(fw.x, fw.y) * 1.1, 0., 1.);
    bool light = e.y < e.x ? vF.y > vF.w * .5 : vF.x < vF.z * .5;
    alb *= light ? 1. + .3 * ed : 1. - .22 * ed;
    if (vM.y > 0.) em = alb * vM.y;
    float rb = min(1.3, min(vF.z, vF.w) * .16), see = clamp(1.5 - max(fw.x, fw.y) / rb * 1.2, 0., 1.);
    if (vF.z < 900. && see > 0. && abs(det) > 1e-12) {   // round the edges off, so they catch the light like moulded plastic
      vec2 t = (1. - smoothstep(0., rb, e)) * vec2(vF.x > vF.z * .5 ? 1. : -1., vF.y > vF.w * .5 ? 1. : -1.) * see * .75;
      G = normalize(N + normalize((px * uy.y - py * ux.y) / det) * t.x + normalize((py * ux.x - px * uy.x) / det) * t.y);
    }
  }
  vec4 v = vol(vP + N * 9.);
  float ao = 1. - clamp(v.a * 1.35, 0., .78);
  vec3 L = mix(uAmbLow, uAmbSky, N.y * .5 + .5) * ao;
  L += uRimL * pw(max(dot(G, normalize(vec3(-1., .25, .12))), 0.), 1.2) * mix(ao, 1., .5);
  L += uRimR * pw(max(dot(G, normalize(vec3(1., .25, .12))), 0.), 1.2) * mix(ao, 1., .5);
  L += uKey * max(dot(G, normalize(vec3(.22, .55, .8))), 0.) * mix(ao, 1., .4);
  L += uSkyLow * max(dot(G, normalize(vec3(0., .75, -.65))), 0.) * .45;
  L += v.rgb * uVol;
  L += uFlashCol * uFlash * (.35 + .65 * max(N.y, 0.));
  vec3 col = alb * L;
  // toy plastic picks up a little sky
  vec3 R = reflect(V, G); float fr = pw(1. - max(dot(-V, G), 0.), 4.);
  col += skyBase(abs(R.y)) * (.012 + .26 * fr) * gloss * ao;
  col += vol(vP + N * 10. + R * 42.).rgb * uVol * (.05 + .4 * fr) * gloss;
  vec3 sp = uKey * pw(max(dot(R, normalize(vec3(.22, .55, .8))), 0.), 38.) * .55 + uRimL * pw(max(dot(R, normalize(vec3(-.8, .5, .35))), 0.), 26.) * .7 + uRimR * pw(max(dot(R, normalize(vec3(.8, .5, .35))), 0.), 26.) * .7;
  col += sp * gloss * mix(ao, 1., .4) * (1. - step(.5, kind) * step(kind, 1.5));
  if (uSnow > 0. && N.y > .7) col = mix(col, vec3(.62, .72, 1.) * L * 1.1, uSnow * .82 * step(kind, .5) * step(vM.y, 0.));
  col += em;
  float d = length(vP - uCam);
  float fg = 1. - exp(-pw(max(d - 260., 0.) * uFog, 1.35));
  fg *= 1. - .75 * smoothstep(120., 380., vP.y);
  col = sane(mix(col, fogCol(V), fg * (length(em) > .4 ? .72 : 1.)));
  outColor = done(col);
}"#;

/// What stands still. M2 moves it (only the blimp's board uses that); on the light version it is drawn over a finished
/// picture of itself, a hair closer.
pub const STILL_VERT: &str = r#"
in vec3 aPos; in vec3 aNor; in vec3 aCol; in vec4 aFace; in vec4 aMat;
out vec3 vP; out vec3 vN; out vec3 vC; out vec4 vF; flat out vec4 vM;
void main(){
  vec4 w = M2 * vec4(aPos, 1.);
  vP = w.xyz; vN = aNor; vC = aCol; vF = aFace; vM = aMat;
  gl_Position = VP * w; gl_Position.z -= uLdr * .00004 * gl_Position.w;
}"#;

/// Moving parts: a unit box or tube for each. aPos.w is 1 on a tube. iMat: glow, taper.
pub const LIVE_VERT: &str = r#"
in vec4 aPos; in vec3 aNor;
in vec3 iX; in vec3 iY; in vec3 iZ; in vec3 iO; in vec3 iCol; in vec2 iMat;
out vec3 vP; out vec3 vN; out vec3 vC; out vec4 vF; flat out vec4 vM;
void main(){
  vec3 s = max(vec3(length(iX), length(iY), length(iZ)), 1e-5), p = aPos.xyz;
  bool tube = aPos.w > .5; if (tube) p.xz *= mix(1., iMat.y, p.y + .5);
  vP = iX * p.x + iY * p.y + iZ * p.z + iO;
  vN = iX / s.x * aNor.x + iY / s.y * aNor.y + iZ / s.z * aNor.z; vC = iCol;
  vec3 a = abs(aNor), q = aPos.xyz + .5;
  vec4 f = a.x > .5 ? vec4(aNor.x > 0. ? 1. - q.z : q.z, q.y, s.z, s.y) : a.y > .5 ? vec4(q.x, 1. - q.z, s.x, s.z) : vec4(aNor.z > 0. ? q.x : 1. - q.x, q.y, s.x, s.y);
  f.xy *= f.zw; vF = tube ? vec4(500., 500., 1000., 1000.) : f;
  vM = iMat.x > .75 ? vec4(1., iMat.x, 0., 0.) : vec4(0., iMat.x, 0., 0.);
  gl_Position = VP * vec4(vP, 1.);
}"#;

/// The whole picture as one big triangle.
pub const FULL_VERT: &str = r#"
in vec2 aPos; out vec2 vU;
void main(){ vU = aPos * .5 + .5; gl_Position = vec4(aPos, 1., 1.); }"#;

/// M2 turns a place on the screen into a place far away.
pub const SKY_FRAG: &str = r#"
in vec2 vU; out vec4 outColor;
void main(){
  vec4 far = M2 * vec4(vU * 2. - 1., 1., 1.);
  vec3 d = normalize(far.xyz / far.w - uCam); float y = d.y / max(length(d.xz), .001);
  vec3 c = skyBase(y);
  if (d.z < 0. && y > -.02) {
    vec2 p = d.xy / -d.z, q = p - uDisc.xy; float r = length(q);
    vec2 sg = p * 75., si = floor(sg); float sh = h21(si);
    vec2 so = fract(sg) - .5 - (vec2(h21(si + 7.), h21(si + 19.)) - .5) * .6;
    float tw = .6 + .4 * sin(uTime * (1. + 3. * h21(si + 3.)) + sh * 60.);
    c += vec3(.8, .9, 1.) * step(.86, sh) * (1. - smoothstep(.02, .11, max(abs(so.x), abs(so.y)))) * tw * uStars * smoothstep(.2, .55, y) * (.4 + 2. * fract(sh * 57.));
    // the glow and the big brick sun or moon
    c += uDiscB * (.75 * exp(-max(r - uDisc.z, 0.) * 7.) + .12 * exp(-r * 1.6)) * uDisc.w;
    float cs = uDisc.z / 11.5; vec2 k = floor(q / cs + .5), kf = fract(q / cs + .5);
    float in1 = step(length(k) * cs, uDisc.z);
    vec2 e = min(kf, 1. - kf), a = fwidth(q / cs);
    float ed = in1 * (1. - smoothstep(.05, .05 + max(a.x, a.y), min(e.x, e.y)));
    float vv = clamp(k.y / 23. + .5, 0., 1.);
    vec3 disc = mix(uDiscB, uDiscA, smoothstep(.05, .8, vv)) * (.96 + .1 * h21(k + 3.));
    disc *= mix(1., 1. - .16 * step(.72, vnoise(k * .33 + 9.)), min(uStars, 1.));
    disc *= 1. - .1 * ed;
    float st = length(kf - .5); disc *= 1. + .07 * (1. - smoothstep(.27, .3, st)) - .05 * smoothstep(.24, .29, st) * (1. - smoothstep(.29, .34, st));
    c = mix(c, disc * 1.25, in1);
  }
  outColor = done(c + uFlashCol * uFlash * .16);
}"#;

pub const GROUND_VERT: &str = r#"
in vec2 aPos; out vec3 vP; out vec4 vR;
void main(){ vP = vec3(aPos.x * 3000., 0., aPos.y * 1500. - 1000.); gl_Position = VP * vec4(vP, 1.); vR = gl_Position; }"#;
/// The mirrored city is drawn from the same eye, so a spot on the ground finds its reflection at its own place.
pub const GROUND_FRAG: &str = r#"
uniform sampler2D uRefl;
in vec3 vP; in vec4 vR; out vec4 outColor;
float box(vec2 p, vec2 a, vec2 b, vec2 w){ vec2 q = smoothstep(a - w, a + w, p) * (1. - smoothstep(b - w, b + w, p)); return q.x * q.y; }
void main(){
  vec2 p = vP.xz; vec2 w = max(fwidth(p) * .7, .02);
  // roads: the street behind the crew, the boulevard, the far street
  float cross1 = 1. - smoothstep(45. - w.y, 45. + w.y, abs(p.y));
  float ave = (1. - smoothstep(45. - w.x, 45. + w.x, abs(p.x))) * step(p.y, 0.) * step(-330., p.y);
  float far1 = 1. - smoothstep(24. - w.y, 24. + w.y, abs(p.y + 294.));
  float road = max(max(cross1, ave), far1);
  float fine = clamp(1.2 - max(w.x, w.y) * 1.3, 0., 1.);
  vec3 alb = vec3(.030, .031, .052) * (.85 + .3 * vnoise(p * .12));
  float grit = vnoise(p * 1.9) * .6 + vnoise(p * 4.3) * .4; alb *= mix(1., .55 + .95 * grit, fine); alb += vec3(.09, .09, .13) * smoothstep(.78, .92, h21(floor(p * 1.6))) * fine * .5;
  float crack = 1. - smoothstep(0., .03 + w.x * .02, abs(vnoise(p * .055 + 11.) - .5)); alb *= 1. - .45 * crack * fine;
  // paint
  float inX = step(abs(p.x), 62.), paint = 0., gold = 0.;
  gold += (1. - smoothstep(1.1 - w.y, 1.1 + w.y, abs(p.y))) * box(vec2(fract(p.x / 34.) * 34., 0.), vec2(8., -1.), vec2(26., 1.), w) * (1. - inX) * cross1;
  gold += (1. - smoothstep(1.1 - w.x, 1.1 + w.x, abs(p.x))) * box(vec2(fract(p.y / 34.) * 34., 0.), vec2(8., -1.), vec2(26., 1.), w.yx) * step(p.y, -76.) * step(-262., p.y);
  float zx = smoothstep(.22, .22 + w.x / 11., abs(fract(p.x / 11.) - .5)), zy = smoothstep(.22, .22 + w.y / 11., abs(fract(p.y / 11.) - .5));
  paint += box(p, vec2(-42., -72.), vec2(42., -52.), w) * zx;
  paint += box(vec2(abs(p.x), p.y), vec2(52., -42.), vec2(72., 42.), w) * zy;
  paint += box(vec2(p.x, abs(p.y)), vec2(-900., 42.), vec2(900., 43.4), w) * .5 * (1. - inX);
  float worn = mix(1., .72 + .28 * smoothstep(.2, .55, vnoise(p * .8) * .6 + vnoise(p * 2.6) * .4), fine);
  alb = mix(alb, vec3(.72, .74, .92), clamp(paint, 0., 1.) * .86 * worn);
  alb = mix(alb, vec3(1., .52, .05), clamp(gold, 0., 1.) * .95 * worn);
  // pavement: studded plates
  float s = 1. - road;
  vec2 g = p / 9., gf = fract(g) - .5; float sa = max(w.x, w.y) / 9.;
  float r = length(gf), k = clamp(1.25 - sa * 2.6, 0., 1.);
  float top = 1. - smoothstep(.29 - sa, .29 + sa, r);
  float sh = (1. - smoothstep(.31, .43, length(gf - vec2(.05, .07)))) * (1. - top);
  float rim = smoothstep(.2, .27, r) * top;
  vec2 pl = abs(fract(p / 72.) - .5); float joint = smoothstep(.5 - .009 - sa * .12, .5 - .003, max(pl.x, pl.y));
  float pid = h21(floor(p / 72.));
  vec3 pav = mix(vec3(.115, .105, .23), vec3(.16, .125, .27), pid);
  if (p.y > 45.) pav = mix(vec3(.095, .085, .2), vec3(.13, .10, .245), pid);
  if (p.y < -318.) pav = vec3(.12, .09, .22);
  pav *= 1. + k * (.16 * top + .38 * rim * (gf.y < 0. ? 1. : -.55) - .5 * sh); pav *= 1. - .5 * joint; pav *= mix(1., .82 + .36 * vnoise(p * .7), fine);
  float curb = max(max(box(vec2(p.x, abs(p.y)), vec2(-2000., 45.), vec2(2000., 49.), w) * (p.y < 0. ? step(45., abs(p.x)) : 1.), box(vec2(abs(p.x), p.y), vec2(45., -270.), vec2(49., -45.), w)), 0.);
  pav = mix(pav, vec3(.42, .38, .62), curb);
  alb = mix(alb, pav, s);
  if (uSnow > 0.) alb = mix(alb, vec3(.5, .56, .85), uSnow * (s * .85 + road * .28) * (.75 + .25 * vnoise(p * .1)));
  vec4 v = vol(vP + vec3(0., 9., 0.));
  float ao = 1. - clamp(v.a * 1.25, 0., .75);
  vec3 L = uAmbSky * ao + uKey * .5 * ao + uSkyLow * .25 * ao + v.rgb * uVol * 1.15 + uFlashCol * uFlash * .8;
  vec3 col = alb * L * 1.25;
  // wet shine: the mirrored city, smeared towards you
  vec3 V = normalize(vP - uCam);
  float pud = smoothstep(.36, .66, vnoise(p * vec2(.021, .03) + 3.) * .7 + vnoise(p * .09) * .3);
  float fr = pw(1. - abs(V.y), 3.);
  float wet = mix(mix(.42, 1., pud), mix(.2, .6, pud) * (1. - .55 * k * sh) * (p.y > 45. ? 1.06 : 1.), s) * uWet;
  if (uReflOn > .5) {
    vec2 uv = vR.xy / vR.w * .5 + .5;
    vec2 n = vec2(vnoise(p * vec2(.5, .22) + uTime * .15) - .5, vnoise(p * vec2(.45, .2) + 40. - uTime * .12) - .5) * mix(.9, .3, pud);
    if (uRain > 0.) {                        // drops
      vec2 rg = p / 13., ri = floor(rg); float rt = uTime * 1.5 + h21(ri) * 9.; vec2 ro = fract(rg) - .5 - (vec2(h21(ri + floor(rt)), h21(ri + 5. + floor(rt))) - .5) * .5;
      float rr = length(ro), ph = fract(rt); n += normalize(ro + 1e-4) * sin((rr - ph * .42) * 55.) * (1. - smoothstep(0., .08, abs(rr - ph * .42))) * (1. - ph) * 3. * uRain;
    }
    n += (gf * top + (gf * .6) * rim) * k * s * 1.2;
    float dst = length(vP - uCam), sm = mix(.075, .026, pud) * clamp(260. / dst, .3, 1.);
    vec3 rc = vec3(0.); float tw = 0.;
    for (int i = 0; i < 9; i++) {
      float f = (float(i) - 3.) / 5.; float wt = exp(-f * f * 1.2);
      vec2 u = uv + n * vec2(.010, .016) * (1. + abs(f)) + vec2((h21(vec2(float(i), 7.)) - .5) * sm * .35, f * sm);
      rc += min(texture(uRefl, clamp(u, .002, .998)).rgb, vec3(5.)) * wt; tw += wt;
    }
    rc /= tw;
    col = mix(col, rc * mix(.9, 1.15, pud), clamp(wet * mix(.3, .92, fr), 0., .92));
  } else col += skyBase(abs(V.y)) * wet * .35 * fr;
  float d = length(vP - uCam);
  col = mix(col, fogCol(V), 1. - exp(-pw(max(d - 260., 0.) * uFog, 1.35)));
  outColor = done(sane(col));
}"#;

/// Flat pieces on the ground (shadows, light pools, headlight beams) and soft ones facing the camera.
pub const SPR_VERT: &str = r#"
in vec4 aPos; in vec4 iA; in vec4 iB; in vec4 iC;
out vec2 vU; out vec4 vCol; out vec2 vK;
void main(){
  vec2 q = aPos.xy; vU = q * 2.; float c = cos(iB.z), s = sin(iB.z);
  vec2 o = q * iB.xy; o = vec2(o.x * c - o.y * s, o.x * s + o.y * c);
  vec3 w = iA.xyz + (iA.w < 1.5 ? vec3(o.x, 0., o.y) : uRight * o.x + uUp * o.y);
  vCol = vec4(iC.rgb, iB.w); vK = vec2(iA.w, iC.w);
  gl_Position = VP * vec4(w, 1.);
}"#;
pub const SPR_FRAG: &str = r#"
in vec2 vU; in vec4 vCol; in vec2 vK; out vec4 outColor;
void main(){
  float a;
  if (vK.x > .5 && vK.x < 1.5) { float x = clamp(vU.x * .5 + .5, 0., 1.); float w = mix(.22, 1., x); a = (1. - smoothstep(.2, 1., abs(vU.y) / w)) * pw(1. - x, 1.6) * smoothstep(0., .04, x); }
  else if (vK.x > 2.5) a = 1. - smoothstep(.75, 1., max(abs(vU.x), abs(vU.y)));
  else { float r = length(vU); a = r > 1. ? 0. : pw(1. - r, mix(.6, 2.4, vK.y)); }
  // strength above 0 darkens or covers, below 0 only adds light
  if (uLdr > .5) {
    if (vCol.a >= 0.) { float k = 1. - pw(1. - a * vCol.a, .55); outColor = vec4(finish(look(vCol.rgb), vec2(.5)) * k, k); }
    else outColor = vec4(pw(1. - exp(-vCol.rgb * a * -vCol.a * 1.25), vec3(.72)) * .85, 0.);
  } else if (vCol.a >= 0.) outColor = vec4(vCol.rgb * a * vCol.a, a * vCol.a);
  else outColor = vec4(vCol.rgb * a * -vCol.a, 0.);
}"#;

/// Search lights. aCol.w is half the width there.
pub const BEAM_VERT: &str = r#"
in vec3 aPos; in vec2 aUV; in vec4 aCol; out vec3 vU; out vec3 vC;
void main(){ vU = vec3(aUV.x * aCol.w, aUV.y, aCol.w); vC = aCol.rgb; gl_Position = VP * vec4(aPos, 1.); }"#;
pub const BEAM_FRAG: &str = r#"
in vec3 vU; in vec3 vC; out vec4 outColor;
void main(){
  float x = min(abs(vU.x / vU.z - .5) * 2., 1.); vec3 c = vC * pw(1. - x, 1.8) * pw(1. - vU.y, 1.7) * smoothstep(0., .03, vU.y);
  outColor = vec4(uLdr > .5 ? pw(1. - exp(-c * 1.25), vec3(.8)) * .8 : c, 0.);
}"#;

/// Rain and snow in a box in front of the camera.
pub const FALL_VERT: &str = r#"
in vec4 aPos; in vec4 iS; out float vA; out vec2 vU;
void main(){
  bool snow = uSnow > uRain; float sp = snow ? 26. + iS.w * 18. : 360. + iS.w * 160.;
  vec3 box = vec3(520., 300., 560.);
  vec3 p = vec3(iS.x, iS.y - uTime * sp / box.y, iS.z);
  p.x += snow ? sin(uTime * .7 + iS.w * 40.) * .03 : 0.;
  p = (fract(p) - vec3(.5, 0., 1.)) * box + vec3(uCam.x, 0., uCam.z - 20.);
  float d = uCam.z - p.z; vec2 q = aPos.xy; vU = q * 2.;
  if (snow) p += uRight * q.x * 2.6 + vec3(0., q.y * 2.6, 0.); else p += uRight * q.x * .5 + vec3(.05, 1., 0.) * q.y * 21.;
  vA = smoothstep(50., 150., d) * (1. - smoothstep(300., 540., d)) * max(uRain, uSnow);
  gl_Position = VP * vec4(p, 1.);
}"#;
pub const FALL_FRAG: &str = r#"
in float vA; in vec2 vU; out vec4 outColor;
void main(){
  bool snow = uSnow > uRain;
  float a = (snow ? (1. - smoothstep(.5, 1., max(abs(vU.x), abs(vU.y)))) * .8 : max(1. - abs(vU.x), 0.) * max(1. - vU.y * vU.y, 0.) * .3) * vA;
  outColor = vec4(vec3(.6, .75, 1.) * a, snow ? a : 0.);
}"#;

// ---------- finishing: the glow and the colours ----------
/// M2[0]: one pixel of the source, then 1 on the first step (only the bright parts go on).
pub const DOWN_FRAG: &str = r#"
in vec2 vU; uniform sampler2D tA; out vec4 outColor;
vec3 t(vec2 o){ vec3 c = sane(texture(tA, vU + o * M2[0].xy).rgb); if (M2[0].z > .5) { c = min(c, vec3(9.)); float l = max(c.r, max(c.g, c.b)); float s = l - min(c.r, min(c.g, c.b)); c *= smoothstep(.8, 2.1, l + s * .3); c /= 1. + max(l - 4., 0.) * .3; } return c; }
void main(){ vec3 c = t(vec2(0.)) * .25; c += (t(vec2(-1.,-1.)) + t(vec2(1.,-1.)) + t(vec2(-1.,1.)) + t(vec2(1.,1.))) * .125; c += (t(vec2(-2.,0.)) + t(vec2(2.,0.)) + t(vec2(0.,-2.)) + t(vec2(0.,2.))) * .0625; outColor = vec4(c, 1.); }"#;
/// M2[0]: one pixel of the smaller picture, then how much of it, then how much of the bigger one.
pub const UP_FRAG: &str = r#"
in vec2 vU; uniform sampler2D tA; uniform sampler2D tB; out vec4 outColor;
void main(){ vec3 c = texture(tA, vU).rgb * 4.; for (int x = -1; x <= 1; x++) for (int y = -1; y <= 1; y++) if (x != 0 || y != 0) c += texture(tA, vU + vec2(float(x), float(y)) * M2[0].xy).rgb * (x * y == 0 ? 2. : 1.);
  outColor = vec4(texture(tB, vU).rgb * M2[0].w + c / 16. * M2[0].z, 1.); }"#;
/// M2[0]: one pixel, the strength of the glow, sharpness.
pub const FINAL_FRAG: &str = r#"
in vec2 vU; uniform sampler2D tA; uniform sampler2D tB; out vec4 outColor;
float h(vec2 p){ vec3 q = fract(vec3(p.xyx) * .1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
vec3 bl;
vec3 tap(vec2 o){ return look(sane(texture(tA, vU + o * M2[0].xy).rgb) + bl); }
void main(){
  bl = texture(tB, vU).rgb * M2[0].z;
  vec3 c = (tap(vec2(-.25)) + tap(vec2(.25)) + tap(vec2(-.25, .25)) + tap(vec2(.25, -.25))) * .25;
  vec3 n1 = tap(vec2(0., 1.)), n2 = tap(vec2(0., -1.)), n3 = tap(vec2(1., 0.)), n4 = tap(vec2(-1., 0.));
  vec3 lo = min(c, min(min(n1, n2), min(n3, n4))), hi = max(c, max(max(n1, n2), max(n3, n4)));
  c = clamp(c + (c - (n1 + n2 + n3 + n4) * .25) * M2[0].w, lo - .03, hi + .03);
  c = finish(max(c, 0.), vU) + (h(gl_FragCoord.xy + fract(uTime) * 61.) - .5) / 170.;
  outColor = vec4(c, 1.);
}"#;
pub const COPY_FRAG: &str = r#"
in vec2 vU; uniform sampler2D tA; out vec4 outColor;
void main(){ outColor = vec4(texture(tA, vU).rgb, 1.); }"#;
