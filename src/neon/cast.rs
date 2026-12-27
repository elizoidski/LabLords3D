//! Everyone and everything that moves in the neon city: the six leaders, Skeeter and his raccoon, the cat, people,
//! cars, the big wheel, the blimp, the helicopter, fireworks. All of it is worked out from the time alone, except the
//! cars, which look out for each other.
use super::city::PARTY;
use super::kit::*;
use std::f32::consts::{FRAC_PI_2 as HPI, PI, TAU};

const ACID: u32 = 0x7dff4a;
const INK: u32 = 0x17130f;
const BLACK: u32 = 0x17181c;
const WHITE: u32 = 0xf6f4ff;

/// Where the pointer is, -1..1, and how much the crew cares (0..1).
#[derive(Clone, Copy, Default)]
pub struct Look {
    pub x: f32,
    pub y: f32,
    pub k: f32,
}
#[derive(Clone, Copy, PartialEq)]
enum Do {
    Nothing,
    Dance,
    Wave,
    Cheer,
    Stretch,
    Phone,
}
use Do::*;

// ---------- people ----------
#[derive(Clone, Copy)]
struct Body {
    shirt: C3,
    pants: C3,
    skin: C3,
    sleeve: C3,
}
/// How somebody holds themselves: where in the stride (`s`, `c`), arms, leaning, turning, and the head.
#[derive(Clone, Copy)]
struct Pose {
    s: f32,
    c: f32,
    right: f32,
    left: f32,
    lean: f32,
    twist: f32,
    hy: f32,
    hp: f32,
    blink: bool,
}
const REST: Pose = Pose { s: 0.0, c: 0.0, right: 0.0, left: 0.0, lean: 0.0, twist: 0.0, hy: 0.0, hp: 0.0, blink: false };
/// The frames of the right hand, the left hand, the upper body and the head.
type Parts = (Fr, Fr, Fr, Fr);

/// Bring the arms and body of `p` to a pastime, `e` 0..1 of the way. Gives how high the feet are.
fn act(p: &mut Pose, what: Do, e: f32, time: f32) -> f32 {
    if what == Nothing || e <= 0.0 {
        return 0.0;
    }
    let e = smooth(e);
    let (beat, side) = ((time * 7.0).sin(), (time * 3.5).sin());
    let a = match what {
        Stretch => [2.95, 2.95, -0.16, 0.12 * side, 0.0],
        Phone => [0.2, 1.35, 0.1, -0.15, 0.0],
        Dance => [1.5 + 0.9 * beat, 1.5 - 0.9 * beat, 0.06 * beat, 0.5 * side, 1.6 * beat.abs()],
        Wave => [0.1, 2.7 + 0.3 * beat, 0.0, 0.1, 0.0],
        _ => [2.7 + 0.3 * beat, 2.7 - 0.3 * beat, -0.08, 0.15 * side, 5.0 * beat.max(0.0)],
    };
    p.right = lerp(p.right, a[0], e);
    p.left = lerp(p.left, a[1], e);
    p.lean = lerp(p.lean, a[2], e);
    p.twist = lerp(p.twist, a[3], e);
    if what == Dance {
        p.s = 0.22 * side * e;
        p.c = 0.0;
    }
    a[4] * e
}

const LOOK: [[u32; 3]; 6] = [[0xff8a1f, 0xe87410, 0xe8bd94], [0x7a9a3a, 0x4d6a2a, 0xc99a74], [0x2f3350, 0x262a44, 0xd9a77c], [0x24264a, 0x2c3058, 0xf0c49a], [0xe8e0d4, 0x2b3050, 0xb87a50], [0xffffff, 0xf0ecf6, 0xf6d4b4]];
/// Who stands where along the kerb.
const CREW: [(usize, f32, f32); 6] = [(2, -122.0, 74.0), (1, -75.0, 84.0), (0, -26.0, 93.0), (5, 26.0, 93.0), (3, 75.0, 84.0), (4, 127.0, 74.0)];

const SHIRT: [u32; 9] = [0xff4d5e, 0x2f7aff, 0xffc63d, 0x2fd07a, 0xb04dff, 0xff7a2a, 0x22c8e8, 0xff6ac0, 0xf4f0ff];
const PANT: [u32; 4] = [0x2b3a70, 0x33345a, 0x5a4033, 0x1f2a4a];
const SKIN: [u32; 4] = [0xe8bd94, 0xc99a74, 0x8d5a3b, 0xf1d0b0];
const HAIR: [u32; 5] = [0x2a1a14, 0x6a3a1c, 0xe8b04a, 0x1a1a22, 0xc84a2a];

const PAINT: [u32; 9] = [0xffb800, 0xe8202e, 0x1f6aff, 0x8a2aff, 0x12b85a, 0xffb800, 0xff5a1f, 0x18b8d8, 0xff3aa0];
const FIRE: [u32; 6] = [0xff3a5a, 0x7dff4a, 0x35d8ff, 0xffc020, 0xff4ae0, 0xb06aff];

/// From `a` to `b`, 0..1 and eased.
fn ramp(k: f32, a: f32, b: f32) -> f32 {
    smooth((k - a) / (b - a))
}
/// A quarter circle in eight pieces.
fn bend(cx: f32, cz: f32, r: f32, a0: f32, a1: f32) -> Vec<[f32; 2]> {
    (0..9).map(|i| lerp(a0, a1, i as f32 / 8.0)).map(|a| [cx + a.cos() * r, cz + a.sin() * r]).collect()
}
/// A way through the city, with how far along each point is.
struct Way {
    p: Vec<[f32; 2]>,
    d: Vec<f32>,
    /// where cars stop for the light, and which light
    stop: f32,
    ph: i32,
}
impl Way {
    fn new(p: Vec<[f32; 2]>, stop: f32, ph: i32) -> Way {
        let mut d = vec![0.0];
        for w in p.windows(2) {
            d.push(d[d.len() - 1] + (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]));
        }
        Way { p, d, stop, ph }
    }
    fn len(&self) -> f32 {
        self.d[self.d.len() - 1]
    }
    /// The place `s` along it, and the two points it lies between.
    fn at(&self, s: f32) -> (f32, f32, [f32; 2], [f32; 2]) {
        let mut i = 1;
        while i < self.d.len() - 1 && self.d[i] < s {
            i += 1;
        }
        let k = ((s - self.d[i - 1]) / (self.d[i] - self.d[i - 1]).max(0.01)).min(1.0);
        let (a, b) = (self.p[i - 1], self.p[i]);
        (lerp(a[0], b[0], k), lerp(a[1], b[1], k), a, b)
    }
    fn place(&self, s: f32) -> [f32; 3] {
        let (x, z, a, b) = self.at(s);
        [x, z, (b[1] - a[1]).atan2(b[0] - a[0])]
    }
}

struct Car {
    r: usize,
    s: f32,
    v: f32,
    col: u32,
    cop: bool,
    bus: bool,
    sp: f32,
    x: f32,
    z: f32,
    w: f32,
    /// the way it points, eased; none when it has just come in
    a: Option<f32>,
}
impl Car {
    fn half(&self) -> f32 {
        if self.bus { 34.0 } else { 17.0 }
    }
}
/// Routes 1 and 2 share a lane until one of them turns off.
const LANE: [usize; 4] = [0, 1, 1, 2];
const FAR: f32 = 1100.0;
/// Clear road between two cars, seen as rows of circles.
fn gap_to(x: f32, z: f32, a: f32, la: f32, b: &Car) -> f32 {
    let row = |half: f32| {
        let n = if half > 20.0 { 4 } else { 2 };
        (0..=n).map(move |i| (half - 7.0) * (2.0 * i as f32 / n as f32 - 1.0))
    };
    let ((cz, cx), (ez, ex)) = (a.sin_cos(), b.w.sin_cos());
    let mut m = f32::MAX;
    for s in row(la) {
        for q in row(b.half()) {
            m = m.min((x + cx * s - b.x - ex * q).powi(2) + (z + cz * s - b.z - ez * q).powi(2));
        }
    }
    m.sqrt() - 14.0
}

struct Rocket {
    x: f32,
    y: f32,
    z: f32,
    t: f32,
    from: f32,
    r: f32,
    col: u32,
    col2: u32,
    kind: u32,
}

pub struct Cast {
    pub l: Live,
    ways: Vec<Way>,
    walk: Way,
    cars: Vec<Car>,
    shows: Vec<Rocket>,
    /// the light of a rocket going off
    pub flash: (f32, C3),
    next_fire: f32,
    cheer: f32,
    n: i32,
}

/// What the city needs to know for one moment.
pub struct Moment {
    pub t: f32,
    pub dt: f32,
    pub look: Look,
    pub pulse: f32,
    pub rain: f32,
    /// the steam and the clouds, in the colours of the sky
    pub steam: C3,
    pub cloud: (C3, f32),
    /// taller than wide: the crew stands closer
    pub narrow: bool,
    /// how many people and cars, 0..1
    pub busy: f32,
}

impl Cast {
    pub fn new() -> Cast {
        let far = FAR;
        let mut turn1 = vec![[far, -21.0]];
        turn1.extend(bend(45.0, -45.0, 24.0, HPI, PI));
        turn1.extend(bend(45.0, -255.0, 24.0, PI, HPI * 3.0));
        turn1.push([420.0, -279.0]);
        let mut turn2 = vec![[-420.0, -279.0]];
        turn2.extend(bend(-45.0, -255.0, 24.0, -HPI, 0.0));
        turn2.extend(bend(-45.0, -45.0, 24.0, 0.0, HPI));
        turn2.push([-far, -21.0]);
        let ways = vec![Way::new(vec![[-far, 21.0], [far, 21.0]], far - 82.0, 0), Way::new(vec![[far, -21.0], [-far, -21.0]], far - 82.0, 0), Way::new(turn1, far - 82.0, 0), Way::new(turn2, 547.0, 1)];
        // the walkers follow one path on each side of the boulevard, evenly spread, so nobody walks through anybody
        let mut p = vec![[-760.0, -62.5]];
        p.extend(bend(-81.0, -76.5, 14.0, HPI, 0.0));
        p.extend(bend(-81.0, -245.0, 14.0, 0.0, -HPI));
        p.push([-420.0, -259.0]);
        let mut s = Cast { l: Live::default(), ways, walk: Way::new(p, 0.0, 0), cars: vec![], shows: vec![], flash: (0.0, [1.0; 3]), next_fire: 4.0, cheer: -99.0, n: 0 };
        s.park();
        s
    }
    fn b(&mut self, t: Fr, x: f32, y: f32, h: f32, s: C3, col: u32) {
        self.l.b(t, x, y, h, s[0], s[1], s[2], c(col));
    }
    fn e(&mut self, t: Fr, x: f32, y: f32, h: f32, s: C3, col: u32, k: f32) {
        self.l.e(t, x, y, h, s[0], s[1], s[2], c(col), k);
    }
    fn cyl(&mut self, t: Fr, x: f32, y: f32, h: f32, r: f32, sh: f32, col: u32) {
        self.l.cyl(t, x, y, h, r, sh, c(col));
    }

    fn figure(&mut self, t: Fr, b: &Body, p: &Pose) -> Parts {
        let l = &mut self.l;
        let (ink, white, shoe) = (c(INK), c(WHITE), c(BLACK));
        let sw = p.s * 0.75;
        let hips = 13.0 * sw.cos();
        for (s, a, up) in [(1.0, sw, p.c), (-1.0, -sw, -p.c)] {
            let bend = f32::max(up, 0.0);
            let hip = t.mv(0.0, s * 3.1, hips).pitch(a + bend * 0.5);
            l.b(hip, 0.0, 0.0, -6.8, 5.8, 5.8, 6.8, b.pants);
            let knee = hip.mv(0.0, 0.0, -6.5).pitch(-bend);
            l.b(knee, 0.0, 0.0, -6.5, 5.6, 5.6, 6.7, b.pants);
            l.b(knee, 0.5, 0.0, -6.5, 7.2, 6.2, 2.4, shoe);
        }
        let t = t.mv(0.0, 0.0, hips).yaw(p.twist + p.s * 0.16).pitch(-p.lean).mv(0.0, 0.0, -13.0);
        l.b(t, 0.0, 0.0, 13.0, 6.2, 12.4, 13.0, b.shirt);
        let [right, left] = [(1.0, p.right), (-1.0, p.left)].map(|(s, a)| {
            let sh = t.mv(0.0, s * 9.0, 25.0).pitch(a);
            l.b(sh, 0.0, 0.0, -6.8, 5.4, 5.2, 7.8, b.sleeve);
            let bend = (0.12 + p.s.abs().max(p.c.abs()) * 0.75) * clamp(1.0 - a / 1.1);
            let el = sh.mv(0.0, 0.0, -6.4).pitch(bend);
            l.b(el, 0.0, 0.0, -5.6, 5.2, 5.0, 5.8, b.skin);
            el.mv(0.0, 0.0, -5.6)
        });
        let hd = t.mv(0.0, 0.0, 27.0).yaw(p.hy).pitch(p.hp).mv(0.0, 0.0, -27.0);
        l.b(t, 0.0, 0.0, 26.0, 4.0, 4.0, 1.4, mul(b.skin, 0.75));
        l.cone(hd, 0.0, 0.0, 27.0, 4.6, 4.9, 1.4, b.skin, 0.0);
        l.cyl(hd, 0.0, 0.0, 28.4, 4.9, 6.0, b.skin);
        l.cone(hd, 0.0, 0.0, 34.4, 4.9, 4.2, 1.2, b.skin, 0.0);
        for s in [-1.0, 1.0] {
            if p.blink {
                l.b(hd, 4.6, s * 1.8, 32.0, 1.0, 1.4, 0.5, ink);
            } else {
                l.b(hd, 4.6, s * 1.8, 31.2, 1.0, 1.2, 2.0, ink);
                l.b(hd, 4.8, s * 1.8 + 0.25, 32.4, 0.8, 0.45, 0.5, white);
            }
            l.b(hd, 4.5, s * 1.9, 28.9, 1.0, 1.4, 0.8, ink);
        }
        l.b(hd, 4.7, 0.0, 28.5, 1.0, 3.0, 0.8, ink);
        (right, left, t, hd)
    }

    fn leader(&mut self, t: Fr, who: usize, pose: &Pose, hop: f32, what: Do, time: f32) {
        let [a, pants, skin] = LOOK[who].map(c);
        let t = t.scl(if who == 4 { 1.5 } else { 1.34 });
        let body = Body { shirt: a, pants, skin, sleeve: if who == 4 { skin } else { mul(a, 0.86) } };
        let (r, l, u, h) = self.figure(t.mv(0.0, 0.0, hop), &body, pose);
        let phone = what == Phone;
        if phone {
            self.e(l, 1.2, 0.0, -3.0, [1.0, 2.8, 4.6], 0x7fe0ff, 2.0);
        }
        match who {
            1 => {
                // the soldier: vest, beret, radio
                self.b(u, 0.0, 0.0, 14.5, [7.6, 12.8, 10.5], 0x3f5426);
                for s in [-3.6, 0.0, 3.6] {
                    self.b(u, 4.2, s, 15.0, [1.6, 3.0, 4.0], 0x2a3a18);
                }
                self.b(u, 3.9, -3.4, 21.0, [0.8, 3.0, 2.0], 0xffc63d);
                self.cyl(h, -0.4, 0.0, 33.6, 5.4, 1.6, 0x9a1c24);
                self.cyl(h, -1.0, -1.2, 35.2, 6.4, 2.2, 0xd82a34);
                self.b(h, 5.0, -2.0, 34.6, [0.9, 2.0, 2.2], 0xffd040);
                self.b(h, -5.2, 0.0, 26.0, [1.6, 6.0, 7.0], 0x4a2818);
                if !phone {
                    self.b(r, 0.5, 0.0, -4.0, [3.0, 2.6, 6.5], 0x22262c);
                    self.b(r, -0.4, 0.7, 2.0, [0.7, 0.7, 6.0], 0x60666e);
                    self.e(r, 2.1, 0.0, 0.5, [0.4, 1.2, 1.2], 0xff3a3a, 2.4);
                }
            }
            2 => {
                // the gangster: pinstripes, red tie, fedora, a coin
                for s in [-4.8, -2.9, 2.9, 4.8] {
                    self.b(u, 0.0, s, 13.2, [6.5, 0.5, 12.6], 0x8a92c0);
                }
                self.b(u, 3.2, 0.0, 17.0, [0.6, 4.0, 9.0], WHITE);
                self.b(u, 3.6, 0.0, 15.0, [0.6, 1.8, 10.5], 0xf01830);
                self.cyl(h, 0.0, 0.0, 33.2, 8.2, 1.0, 0x4a3a5a);
                self.l.cone(h, 0.0, 0.0, 34.2, 5.4, 4.6, 5.0, c(0x4a3a5a), 0.0);
                self.cyl(h, 0.0, 0.0, 34.3, 5.6, 1.5, 0xffc63d);
                if what == Nothing {
                    let k = fract(time * 0.42);
                    let up = if k < 0.5 { (k * TAU).sin() * 17.0 } else { 0.0 };
                    if up > 0.5 {
                        self.e(u.mv(11.0, 9.0, 19.0 + up).pitch(time * 14.0), 0.0, 0.0, 0.0, [4.0, 4.0, 0.9], 0xffd040, 1.4);
                    } else {
                        self.e(r.mv(1.5, 0.0, 0.0), 0.0, 0.0, -1.0, [3.4, 3.4, 0.9], 0xffc020, 0.74);
                    }
                }
            }
            3 => {
                // the hacker: hood up, neon visor, backpack, a tablet
                self.b(h, -1.6, 0.0, 26.0, [8.6, 11.4, 10.6], 0x272a52);
                self.b(h, -1.6, 0.0, 36.6, [6.4, 9.0, 1.4], 0x272a52);
                self.l.b(h, 2.9, 0.0, 27.6, 1.0, 8.6, 6.6, skin);
                self.b(h, 3.6, 0.0, 28.6, [0.8, 3.0, 0.8], INK);
                self.e(h, 4.4, 0.0, 30.6, [1.6, 9.4, 3.0], 0x35d8ff, 2.6);
                self.e(u, 3.3, 0.0, 14.0, [0.6, 9.0, 0.9], 0x35d8ff, 2.4);
                self.e(u, 3.3, 0.0, 21.0, [0.6, 5.0, 0.9], 0xff4df0, 2.4);
                self.b(u, -4.4, 0.0, 14.0, [3.4, 9.0, 10.0], 0x34386a);
                self.e(u, -6.2, 0.0, 20.0, [0.6, 6.0, 1.2], 0xff4df0, 2.4);
                if !phone {
                    self.b(r, 1.4, 0.0, -4.0, [1.0, 7.0, 9.0], 0x1c1e30);
                    self.e(r, 2.0, 0.0, -3.4, [0.4, 6.0, 7.8], 0xff4df0, 1.5 + (time * 9.0).sin() * 0.3);
                }
            }
            4 => {
                // the bruiser: leather vest, beard, shades, bandana, sledgehammer
                for s in [-4.6, 4.6] {
                    self.b(u, 0.0, s, 13.0, [7.2, 3.8, 13.2], 0x6a3a20);
                }
                self.b(u, -3.3, 0.0, 13.0, [0.8, 12.6, 13.0], 0x6a3a20);
                self.b(h, 3.8, 0.0, 26.0, [3.4, 7.6, 4.0], 0x8a5028);
                self.b(h, 4.6, 0.0, 31.0, [1.4, 8.4, 2.4], 0x101014);
                self.cyl(h, 0.0, 0.0, 33.4, 5.3, 2.8, 0xf0402a);
                self.b(h, -5.6, 0.0, 26.0, [2.0, 3.0, 7.0], 0x8a5028);
                self.b(r, 8.0, 0.0, -1.5, [24.0, 2.0, 2.0], 0x8a5a2a);
                self.b(r, 20.0, 0.0, -5.0, [7.2, 7.2, 12.6], 0x9aa6b8);
                self.e(r, 20.0, 0.0, 7.6, [7.4, 7.4, 0.8], 0xffb03a, 1.0);
            }
            5 => {
                // the tycoon: white suit, dark hair, gold everything, a glass
                self.b(u, 3.2, 0.0, 16.0, [0.6, 4.6, 10.0], 0x231a38);
                self.b(u, 3.6, 0.0, 22.5, [0.6, 1.8, 2.6], 0xffc63d);
                self.b(u, 0.0, 0.0, 13.0, [6.6, 12.8, 1.8], 0xffc63d);
                self.b(h, -1.4, 0.0, 33.8, [9.0, 10.8, 2.8], 0x5a2a1c);
                self.b(h, -4.2, 0.0, 22.0, [3.4, 10.8, 12.6], 0x5a2a1c);
                for s in [-1.0, 1.0] {
                    self.b(h, -0.6, s * 5.0, 26.5, [5.0, 1.4, 8.0], 0x5a2a1c);
                    self.e(h, 1.0, s * 5.6, 27.0, [1.0, 0.8, 1.6], 0xffd040, 1.0);
                }
                if !phone {
                    let g = r.mv(1.5, 0.0, 0.0);
                    self.cyl(g, 0.0, 0.0, -1.0, 0.5, 4.0, WHITE);
                    self.l.cone(g, 0.0, 0.0, 3.0, 1.0, 2.8, 4.0, c(0xff9a3a), 1.1);
                }
            }
            _ => {
                // the scientist: hazmat suit, air tanks, goggles, the glowing flask
                self.b(u, 0.0, 0.0, 18.0, [6.7, 12.8, 1.8], 0xfff0c0);
                self.b(u, 3.3, 0.0, 13.0, [0.6, 1.4, 13.0], 0x9a4400);
                for s in [-2.6, 2.6] {
                    self.cyl(u, -5.2, s, 13.5, 2.4, 12.0, 0x4a5262);
                    self.cyl(u, -5.2, s, 25.5, 1.2, 1.4, 0xffc63d);
                }
                self.b(h, 3.8, 0.0, 30.6, [2.4, 10.2, 3.4], 0x16191c);
                for s in [-2.3, 2.3] {
                    self.e(h, 5.0, s, 31.0, [0.9, 3.0, 2.4], 0x35d8ff, 2.4);
                }
                let f = r.mv(1.0, 0.0, 0.0);
                self.l.cone(f, 0.0, 0.0, -10.0, 5.2, 1.9, 7.4, c(ACID), 1.15);
                self.cyl(f, 0.0, 0.0, -2.6, 1.7, 4.4, 0xe0fff0);
                self.cyl(f, 0.0, 0.0, 1.6, 2.5, 1.0, 0xffffff);
                let p = f.pos();
                self.l.spr(2, [p[0], p[1] - 6.0, p[2] + 6.0], 40.0, 40.0, c(ACID), -0.22, 0.0, 0.9);
            }
        }
    }

    /// The six leaders and Beaker the cat.
    fn crew(&mut self, m: &Moment) {
        let (t, look) = (m.t, m.look);
        let cheer = clamp((t - self.cheer).min(self.cheer + 2.6 - t) * 3.0);
        for (i, (who, x0, z0)) in CREW.into_iter().enumerate() {
            let n = rnd(who as i32, 5, 0);
            let (slot, k) = ((t / 7.5 + n * 9.0).floor(), fract(t / 7.5 + n * 9.0));
            let pick = rnd(slot as i32, who as i32, 3);
            let mut what = if pick < 0.2 { Wave } else if pick < 0.36 { Phone } else if pick < 0.48 { Stretch } else if pick < 0.6 { Dance } else { Nothing };
            let mut e = k.min(1.0 - k) * 7.0;
            if what == Phone && who == 0 {
                what = Wave;
            }
            if cheer > 0.0 {
                (what, e) = (Cheer, cheer);
            }
            let (x, z) = (x0 * if m.narrow { 0.62 } else { 1.0 }, if m.narrow && i % 2 == 1 { z0 - 44.0 } else { z0 });
            let tt = t + n * 1.7;
            let right = match who {
                0 | 5 => 1.05 + (tt * 1.3).sin() * 0.06,
                4 => 0.5,
                2 => 0.95,
                _ => 0.85,
            };
            let mut p = Pose { right, left: 0.06 + (tt * 1.6).sin() * 0.05, lean: (tt * 2.1).sin() * 0.018, twist: (tt * 0.8).sin() * 0.07, blink: fract(tt * 0.29) < 0.035, ..REST };
            let doing = if clamp(e) > 0.3 { what } else { Nothing };
            let turn = x.atan2(360.0) * 0.55;
            let face = HPI + turn + if who == 4 { 0.12 } else { 0.0 };
            let dir = (x - look.x * 330.0).atan2(330.0);
            p.hy = lerp((tt * 0.5).sin() * 0.3, (dir - turn).clamp(-0.9, 0.9), look.k);
            p.hp = lerp(0.02, (look.y * 0.3).clamp(-0.25, 0.35), look.k);
            if doing == Phone {
                (p.hy, p.hp) = (-0.3, -0.25);
            }
            let hop = act(&mut p, what, clamp(e), t);
            self.l.shadow(x, z, 17.0, 0.75);
            self.leader(at(x, z, 0.0).yaw(face), who, &p, hop, doing, t + n * 3.0);
        }
        let (x, z) = if m.narrow { (22.0, 126.0) } else { (0.0, 106.0) };
        self.cat(at(x, z, 0.0).yaw(HPI - 0.35 + (t * 0.13).sin() * 0.3), t, look);
    }
    fn cat(&mut self, q: Fr, t: f32, look: Look) {
        let (fur, dark, cream) = (0xff9a2c, 0xd8701a, 0xfff4e4);
        let p = q.pos();
        self.l.shadow(p[0], p[2], 9.0, 0.6);
        let q = q.scl(1.55);
        let wash = fract(t * 0.07) < 0.22;
        self.b(q, -1.8, 0.0, 0.0, [6.0, 5.0, 3.4], fur);
        let b = q.mv(-1.6, 0.0, 1.8).pitch(-0.35);
        self.b(b, 0.0, 0.0, 0.0, [4.0, 4.2, 6.6], fur);
        self.b(b, 0.0, 0.0, 2.0, [4.2, 4.4, 1.0], dark);
        self.b(b, 2.0, 0.0, 0.8, [0.5, 2.6, 5.0], cream);
        for s in [-1.0, 1.0] {
            if wash && s > 0.0 {
                self.b(q.mv(1.6, s * 1.3, 5.4).pitch(2.1 + (t * 9.0).sin() * 0.25), 0.0, 0.0, -4.4, [1.3, 1.3, 4.4], cream);
            } else {
                self.b(q, 1.9, s * 1.3, 0.0, [1.4, 1.4, 5.2], cream);
            }
        }
        let turn = if wash { 0.0 } else { lerp((t * 0.6).sin() * 0.5, (-look.x * 1.2).clamp(-0.9, 0.9), look.k) };
        let h = q.mv(1.4, 0.0, 7.6).yaw(turn).pitch(if wash { -0.3 } else { look.y * 0.2 * look.k });
        let shut = fract(t * 0.37) < 0.03;
        self.b(h, 0.0, 0.0, 0.0, [4.6, 5.2, 4.4], fur);
        self.b(h, 2.4, 0.0, 0.4, [1.0, 2.8, 1.7], cream);
        self.b(h, 2.95, 0.0, 1.5, [0.5, 0.9, 0.6], 0xff8a9a);
        for s in [-1.0, 1.0] {
            self.l.cone(h, -0.4, s * 1.7, 4.2, 1.3, 0.2, 2.2, c(dark), 0.0);
            self.b(h, 2.3, s * 1.45, if shut { 2.5 } else { 2.2 }, [0.5, 1.0, if shut { 0.3 } else { 1.2 }], INK);
            self.e(h, 1.7, s * 1.3, 3.9, [1.3, 1.9, 1.3], 0x35d8ff, 1.6);
        }
        self.b(h, 0.0, 0.0, 4.1, [4.9, 5.4, 0.7], 0x2a2d33);
        let mut j = q.mv(-4.4, 0.0, 0.8);
        for i in 0..4 {
            j = j.yaw((t * 1.6).sin() * 0.5).pitch(if i > 0 { -0.32 } else { 1.1 }).mv(0.0, 0.0, 2.4);
            self.b(j, 0.0, 0.0, -2.6, [1.3, 1.3, 2.8], if i == 3 { cream } else if i % 2 == 1 { dark } else { fur });
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn ped(&mut self, x: f32, z: f32, a: f32, i: usize, t: f32, sp: f32, wet: bool, thug: bool) {
        let fi = i as f32;
        let ph = t * sp * 0.22 + fi;
        let mut p = Pose { s: ph.sin(), c: ph.cos(), lean: 0.04, ..REST };
        if sp > 0.0 {
            p.right = if wet { 1.5 } else { -p.s * 0.7 };
            p.left = p.s * 0.7;
        } else {
            p = Pose { right: 0.5, left: 0.15, hy: (t * 0.4 + fi).sin() * 0.5, ..p };
            (p.s, p.c) = (0.0, 0.0);
            let e = if thug { 1.0 } else { clamp((t * 0.35 + fi * 2.0).sin() * 4.0 - 2.4) };
            act(&mut p, if thug { Dance } else { Wave }, e, t + fi);
        }
        let shirt = c(if thug { 0x2a7a2a } else { SHIRT[i % 9] });
        self.l.shadow(x, z, 12.0, 0.55);
        let (r, _, u, h) = self.figure(at(x, z, 0.0).yaw(a).scl(0.86), &Body { shirt, pants: c(PANT[i % 4]), skin: c(SKIN[i * 7 % 4]), sleeve: mul(shirt, 0.85) }, &p);
        if thug {
            self.b(u, 0.0, 0.0, 15.0, [6.6, 12.7, 2.4], ACID);
            self.cyl(h, 0.0, 0.0, 33.0, 5.5, 3.2, 0x5af02a);
            self.b(h, 5.0, 0.0, 33.0, [5.0, 7.6, 1.0], 0x5af02a);
            return;
        }
        match i % 5 {
            0 => [15.0, 19.0, 23.0].into_iter().for_each(|h0| self.b(u, 0.0, 0.0, h0, [6.5, 12.6, 1.6], WHITE)),
            1 => {
                self.b(u, 3.2, 0.0, 13.0, [0.6, 4.6, 13.0], WHITE);
                self.b(u, 3.4, 0.0, 14.0, [0.6, 1.2, 10.0], INK);
            }
            2 => self.b(u, -4.4, 0.0, 14.0, [3.6, 9.0, 10.0], PARTY[i % 6]),
            3 => self.b(u, 3.2, 0.0, 18.0, [0.6, 5.0, 5.0], PARTY[(i + 2) % 6]),
            _ => self.b(u, 0.0, 0.0, 13.0, [6.7, 12.8, 1.8], INK),
        }
        if i % 4 == 0 {
            self.cyl(h, 0.0, 0.0, 33.4, 5.4, 3.0, SHIRT[(i + 3) % 9]);
            self.b(h, 5.0, 0.0, 33.4, [5.0, 7.0, 1.0], SHIRT[(i + 3) % 9]);
        } else {
            self.b(h, -0.6, 0.0, 33.6, [10.0, 10.4, 2.8], HAIR[i % 5]);
            if i % 3 == 1 {
                self.b(h, -4.4, 0.0, 25.0, [2.6, 10.0, 9.0], HAIR[i % 5]);
            }
        }
        if wet && sp > 0.0 {
            let q = r.pos();
            let o = at(q[0], q[2], q[1]);
            self.b(o, 0.0, 0.0, 0.0, [0.8, 0.8, 20.0], 0xd0d4e0);
            self.l.cone(o, 0.0, 0.0, 17.0, 12.0, 1.0, 6.0, c(SHIRT[(i * 5 + 1) % 9]), 0.0);
        }
    }
    fn people(&mut self, m: &Moment) {
        const PACE: f32 = 13.0;
        let (t, len, wet) = (m.t, self.walk.len(), m.rain > 0.4);
        let n = (9.0 * m.busy).round() as usize;
        for side in [-1.0, 1.0] {
            for k in 0..n {
                let i = k * 2 + (side > 0.0) as usize;
                let each = len / n as f32;
                let mut s = (k as f32 * each + if side > 0.0 { each / 2.0 } else { 0.0 } + t * PACE + (t * 0.21 + i as f32 * 2.1).sin() * 7.0).rem_euclid(len);
                if side > 0.0 {
                    s = len - s;
                }
                let (x, z, a, b) = self.walk.at(s);
                let dir = -side;
                self.ped(x * -side, z, ((b[1] - a[1]) * dir).atan2((b[0] - a[0]) * dir * -side), i, t, PACE, wet, false);
            }
        }
        // three stall keepers, behind their tables
        for (k, (s, z, i)) in [(-1.0, -112.0, 4), (1.0, -150.0, 8), (-1.0, -196.0, 6)].into_iter().enumerate() {
            if m.busy * 3.0 > k as f32 {
                self.ped(s * 99.0, z, if s > 0.0 { PI } else { 0.0 }, i, t, 0.0, false, false);
            }
        }
        self.ped(182.0, 60.0, 1.7, 6, t, 0.0, false, true);
    }

    // ---------- Skeeter: forty years on these streets, and he still can't finish a sandwich ----------
    fn sandwich(&mut self, q: Fr, bites: f32) {
        let (w, bread) = (8.6 - bites * 1.5, 0xf0b860);
        let q = q.mv(0.0, bites * 0.7, 0.0);
        self.b(q, 0.0, 0.0, 0.0, [6.4, w, 1.7], bread);
        self.b(q, 0.0, 0.0, 1.7, [7.0, w + 0.8, 0.7], 0x5ae03a);
        self.b(q, 0.0, 0.0, 2.4, [6.6, w + 0.3, 0.9], 0xff5a5a);
        self.b(q, 0.0, 0.0, 3.3, [7.0, w + 0.5, 0.6], 0xffd030);
        self.b(q, 0.0, 0.0, 3.9, [6.4, w, 2.0], bread);
    }
    fn beanie(&mut self, q: Fr) {
        self.cyl(q, 0.0, 0.0, 0.0, 5.7, 2.7, 0xff9a34);
        self.l.cone(q, 0.0, 0.0, 2.7, 5.5, 3.4, 3.8, c(0xe8751c), 0.0);
        self.b(q, 0.0, 0.0, 6.3, [3.4, 3.4, 3.2], 0xffd060);
    }
    /// `food`: the bites taken out of the sandwich it holds, if it has one.
    fn raccoon(&mut self, q: Fr, t: f32, hat: bool, food: Option<f32>, look: f32) {
        let (grey, dark, pale) = (0x8a90a8, 0x23242e, 0xd8dce8);
        let q = q.scl(1.35);
        self.b(q, 0.0, 0.0, 0.0, [8.0, 10.0, 12.0], grey);
        self.b(q, 3.8, 0.0, 1.0, [1.0, 6.4, 10.0], pale);
        let h = q.mv(0.0, 0.0, 12.0).yaw(look);
        let chew = if food.is_some() { (t * 11.0).sin().abs() * 0.7 } else { 0.0 };
        self.b(h, 0.0, 0.0, 0.0, [8.4, 12.0, 8.4], grey);
        self.b(h, 4.0, 0.0, 3.4, [1.0, 12.2, 2.8], dark);
        self.b(h, 4.0, 0.0, 6.2, [0.9, 11.0, 1.0], WHITE);
        self.b(h, 5.0, 0.0, 0.8 - chew * 0.4, [3.0, 4.4, 2.8], pale);
        self.b(h, 6.6, 0.0, 2.6, [0.8, 1.6, 1.2], INK);
        for s in [-1.0, 1.0] {
            self.b(h, 4.5, s * 2.9, 3.9, [0.7, 1.7, 1.7], WHITE);
            self.b(h, 4.8, s * 2.7, 4.1, [0.6, 0.9, 1.1], INK);
            if !hat {
                self.b(h, -0.5, s * 4.4, 8.4, [2.4, 3.0, 2.8], grey);
                self.b(h, 0.8, s * 4.4, 8.4, [0.4, 1.6, 1.8], dark);
            }
            let (up, bend) = if food.is_some() { (9.0, 1.5) } else { (10.0, 2.1) };
            let a = q.mv(2.0, s * 4.4, up).pitch(bend);
            self.b(a, 0.0, 0.0, -7.0, [2.6, 2.6, 7.0], grey);
            self.b(a, 0.0, 0.0, -8.4, [2.8, 2.8, 1.8], dark);
        }
        if hat {
            self.beanie(h.mv(-0.4, 0.0, 8.2));
        }
        if let Some(bites) = food {
            self.sandwich(q.mv(10.4, 0.0, 8.4 + chew), bites);
        }
    }
    fn shout(&mut self, s: &str, x: f32, y: f32, z: f32, px: f32, col: u32) {
        let n = s.len() as f32;
        self.b(at(x, z - 2.0, y - px * 1.2), 0.0, 0.0, 0.0, [(n * 4.0 + 1.6) * px, 1.0, px * 7.4], 0x0c0820);
        for (cx, r, w) in runs(s) {
            self.e(at(x + (cx + w / 2.0 - n * 2.0 + 0.5) * px, z, y + (4.0 - r) * px), 0.0, 0.0, 0.0, [w * px, 1.4, px], col, 2.4);
        }
    }
    fn skeeter(&mut self, m: &Moment) {
        const X: f32 = -186.0;
        const Z: f32 = 72.0;
        let (t, look) = (m.t, m.look);
        let k = t.rem_euclid(42.0);
        let (green, deep, dark) = (0x2f9a5a, 0x1c6a40, 0x23242e);
        let lip = mix(c(green), c(WHITE), 0.2);
        let fight = clamp((k - 17.4).min(22.6 - k) * 3.0);
        // forward is towards the viewer, side is left on the screen
        let o = at(X, Z, 0.0).yaw(HPI - 0.1).mv(0.0, 0.0, fight * (t * 17.0).sin().abs() * 2.6).roll(fight * (t * 23.0).sin() * 0.035);
        self.l.shadow(X, Z, 36.0, 0.8);
        // the dumpster he calls home
        for x in [-9.0, 9.0] {
            for s in [-23.0, 23.0] {
                self.b(o, x, s, 0.0, [4.0, 4.0, 3.0], dark);
            }
        }
        self.b(o, 12.0, 0.0, 3.0, [2.0, 58.0, 23.0], green);
        self.b(o, -12.0, 0.0, 3.0, [2.0, 58.0, 27.0], deep);
        self.b(o, 0.0, 0.0, 3.0, [22.0, 54.0, 15.0], 0x101820);
        self.l.b(o, 12.0, 0.0, 24.0, 3.6, 60.0, 3.0, lip);
        for s in [-1.0, 1.0] {
            self.b(o, 0.0, s * 28.0, 3.0, [22.0, 2.0, 23.0], green);
            self.l.b(o, 0.0, s * 28.0, 24.0, 22.0, 3.6, 3.0, lip);
            self.b(o, 13.2, s * 26.0, 3.0, [1.0, 3.0, 21.0], deep);
            self.b(o, 2.0, s * 30.0, 13.0, [12.0, 2.4, 3.0], dark);
        }
        let lid = o.mv(-12.0, 0.0, 30.0).pitch(-0.32 - fight * 0.12 * (t * 31.0).sin());
        self.b(lid, -0.8, 0.0, 0.0, [1.6, 58.0, 22.0], 0x3a4458);
        for s in [-18.0, 0.0, 18.0] {
            self.b(lid, 0.3, s, 2.0, [0.8, 3.0, 18.0], 0x55627c);
        }
        self.b(o, 13.4, 0.0, 7.0, [0.8, 50.0, 12.0], 0xd8a868);
        let px = 1.18;
        for (cx, r, n) in runs("SWEET HOME") {
            self.b(o, 14.0, -(cx + n / 2.0 - 19.5) * px, 10.0 + (4.0 - r) * px, [0.5, n * px, px], 0x3a1c10);
        }
        self.b(o, -3.0, -21.0, 17.0, [11.0, 11.0, 8.0], 0x2a2c3a);
        self.b(o, -3.0, 20.0, 16.4, [11.0, 11.0, 8.0], 0x33364a);
        // the man himself
        let up = ramp(k, 0.2, 1.1) * (1.0 - ramp(k, 16.6, 17.3)) + ramp(k, 22.4, 23.1) * (1.0 - ramp(k, 40.0, 40.8));
        let before = k < 20.0;
        let stolen = k > 13.1 && before;
        let tt = t * 1.1;
        let bite = if before && !stolen { clamp(((k - 1.0) * 1.55).sin() * 5.0 - 3.6) } else if stolen && k < 14.4 { clamp((k - 13.3).min(14.4 - k) * 4.0) } else { 0.0 };
        let shock = if stolen { ramp(k, 14.5, 14.8) } else { 0.0 };
        let sulk = if before { 0.0 } else { 1.0 };
        if up > 0.01 {
            let mut p = Pose {
                lean: 0.02 + bite * 0.1 - shock * 0.1,
                twist: (tt * 0.7).sin() * 0.07,
                right: lerp(0.15, 1.62 + (tt * 1.3).sin() * 0.05, sulk) + shock * 2.6,
                left: lerp(1.55, 0.25, sulk) + bite * 0.32 + shock * 1.1,
                blink: shock == 0.0 && fract(tt * 0.23) < 0.05,
                ..REST
            };
            if before {
                let greet = clamp((k - 2.2).min(6.0 - k) * 2.0);
                p.right = lerp(p.right, 2.7 + 0.3 * (t * 8.0).sin(), smooth(greet));
            }
            let shrug = sulk * clamp((k - 29.0).min(32.0 - k) * 2.0);
            p.right += shrug * 0.5;
            p.left += shrug * 1.9;
            p.hy = if !before {
                -0.75 * ramp(k, 24.2, 24.8) * (1.0 - ramp(k, 28.6, 29.0)) - 0.6 * ramp(k, 34.0, 34.4)
            } else if k > 8.0 && k < 13.1 {
                0.55 * ramp(k, 8.0, 9.0)
            } else {
                (look.x * -0.8).clamp(-0.6, 0.6) * look.k
            };
            p.hp = -0.22 * bite + 0.06 + shock * 0.12 - if stolen && k > 14.3 && k < 14.6 { 0.2 } else { 0.0 };
            let f = o.mv(-1.0, 11.0, (1.0 - up) * -44.0 + shock * (t * 15.0).sin().abs() * 1.6).scl(1.34);
            let (r, l, u, h) = self.figure(f, &Body { shirt: c(0x6e7c48), pants: c(0x3a4058), skin: c(0xd0a07a), sleeve: c(0x5e6c3c) }, &p);
            self.b(u, 3.0, 0.0, 13.4, [0.7, 4.6, 12.6], 0xb8ac94);
            for s in [-1.0, 1.0] {
                self.b(u, 3.3, s * 3.0, 19.0, [0.8, 1.8, 7.0], 0x8a9a5c);
                self.b(u, 3.3, s * 4.4, 14.4, [0.7, 2.8, 3.0], 0x4a5630);
            }
            self.b(u, 3.5, 4.4, 20.4, [0.5, 2.2, 2.2], 0xe8d8a8);
            self.b(h, 4.1, 0.0, 27.1, [1.2, 7.4, 2.5], 0x8a6a4c);
            self.b(h, 4.7, 0.0, if shock > 0.0 { 27.6 } else { 28.3 }, [1.0, 4.0, if shock > 0.0 { 2.4 } else { 1.4 }], INK);
            if shock == 0.0 {
                // one tooth short
                self.b(h, 5.0, -1.0, 28.6, [0.7, 1.5, 0.8], WHITE);
                self.b(h, 5.0, 1.3, 28.6, [0.7, 0.9, 0.8], WHITE);
            }
            for s in [-1.0, 1.0] {
                self.b(h, 4.7, s * 1.9, 33.3 + shock * 0.7, [0.9, 2.1, 0.6], 0x5a4026);
            }
            if before {
                self.beanie(h.mv(-0.2, 0.0, 33.2 + shock * 1.4));
                if !stolen {
                    self.sandwich(l.mv(1.0, 0.0, -2.4), ((k - 2.0).max(0.0) / 4.05).floor().min(2.0));
                }
            } else {
                // hat hair
                self.b(h, -0.8, 0.0, 33.8, [9.4, 9.8, 1.8], 0x5a4026);
                for i in 0..4 {
                    let (odd, d) = ((i % 2) as f32, i as f32 - 1.5);
                    self.b(h.mv(-1.0 + odd * 2.0, d * 2.3, 35.0).roll(d * 0.35), 0.0, 0.0, 0.0, [1.5, 1.5, 2.6 + odd * 1.2], 0x5a4026);
                }
                // he got a fish bone out of it
                let b = r.mv(0.0, 0.0, -1.0).pitch(-1.5);
                self.b(b, 0.0, 0.0, 0.0, [0.9, 0.9, 11.0], WHITE);
                for i in 0..3 {
                    self.b(b, 0.0, 0.0, 2.4 + i as f32 * 2.6, [0.9, 5.6 - i as f32 * 1.2, 0.9], WHITE);
                }
                self.b(b, 0.0, 0.0, 10.4, [1.4, 4.0, 3.6], WHITE);
                self.b(b, 0.8, -0.6, 11.8, [0.3, 1.0, 1.0], INK);
                self.b(b, 0.0, 0.0, -1.0, [0.9, 4.4, 1.4], WHITE);
            }
        }
        // his flatmate
        let peek = ramp(k, 8.4, 9.2) * 0.42 + ramp(k, 11.2, 11.9) * 0.58 - ramp(k, 13.7, 14.2) + ramp(k, 23.4, 24.0) - ramp(k, 40.0, 40.6);
        let grab = clamp((k - 12.7).min(13.4 - k) * 4.0);
        if peek > 0.01 {
            let q = o.mv(1.0 + grab * 2.0, -15.0 + grab * 2.5, -21.0 + peek * 34.0 + if before { 0.0 } else { (t * 5.5).sin().abs() * 0.8 });
            let turn = if before { 0.5 * (1.0 - ramp(k, 13.1, 13.4)) } else { 0.0 };
            let food = if before { k > 13.1 } else { k < 38.6 };
            let gaze = if before { 0.2 } else { 0.75 * ramp(k, 26.0, 26.4) * (1.0 - ramp(k, 28.4, 28.8)) };
            self.raccoon(q.yaw(turn), t, !before, food.then_some(2.0), gaze);
        }
        if shock > 0.5 && k < 16.7 {
            self.shout("HEY!", X - 11.0, 72.0 + (t * 9.0).sin().abs() * 2.0, Z + 4.0, 2.5, 0xffd23a);
        }
        if fight > 0.0 {
            // bits fly, dust rises, somebody's hat goes up
            for i in 0..9 {
                let fi = i as f32;
                let (q, n) = (fract(t * 1.1 + fi / 9.0), (t * 1.1 + fi / 9.0).floor() as i32 * 9 + i);
                let vx = (rnd(n, 1, 0) - 0.5) * 54.0;
                let f = at(X + (rnd(n, 2, 0) - 0.5) * 26.0 + vx * q, Z + 2.0 + q * 5.0, 22.0 + q * 74.0 - q * q * 78.0).pitch(t * 9.0 + fi).yaw(fi);
                self.b(f, 0.0, 0.0, 0.0, [3.4, 3.4, 2.4], [0xf0b860, 0x5ae03a, WHITE, 0xff5a5a, 0xffd030][n.rem_euclid(5) as usize]);
            }
            for i in 0..6 {
                let q = fract(t * 0.9 + i as f32 / 6.0);
                let s = 16.0 + q * 26.0;
                self.l.spr(2, [X + (i as f32 - 2.5) * 11.0 + (i as f32 * 5.0).sin() * 5.0, 28.0 + q * 26.0, Z + 8.0], s, s, c(0xffe0f4), 0.34 * (1.0 - q) * fight, 0.0, 0.5);
            }
            let q = (k - 18.6) / 2.4;
            if q > 0.0 && q < 1.0 {
                self.beanie(at(X + 22.0 * q - 6.0, Z, 20.0 + (q * PI).sin() * 52.0).pitch(q * 14.0));
            }
            if (t * 3.0).floor() as i32 % 2 == 1 {
                self.shout(if (t * 1.5).floor() as i32 % 2 == 1 { "OUCH!" } else { "MINE!" }, X, 70.0, Z + 4.0, 2.3, 0x35e8ff);
            }
        }
    }

    // ---------- traffic ----------
    fn wheels(&mut self, t: Fr, xs: [f32; 2], side: f32, h: f32, r: f32) {
        for x in xs {
            for s in [-1.0, 1.0] {
                let w = t.mv(x, s * side, h).roll(HPI);
                self.cyl(w, 0.0, 0.0, -1.3, r, 2.6, 0x15171b);
                self.cyl(w, 0.0, 0.0, -1.55, r * 0.51, 3.1, 0xd8e0ec);
            }
        }
    }
    fn car(&mut self, t: Fr, paint: u32, cop: bool, time: f32) {
        let col = c(if cop { 0x18285a } else { paint });
        let roof = if cop { c(WHITE) } else { col };
        self.wheels(t, [-9.5, 9.5], 7.3, 3.2, 3.3);
        self.l.b(t, 0.0, 0.0, 2.6, 33.0, 15.0, 5.4, col);
        self.l.b(t, 11.0, 0.0, 8.0, 10.0, 13.6, 0.8, mix(col, c(WHITE), 0.12));
        self.b(t, -2.0, 0.0, 8.0, [17.0, 12.8, 5.2], 0x1a2c48);
        self.l.b(t, -2.0, 0.0, 13.2, 14.0, 12.0, 1.2, roof);
        for x in [16.7, -16.7] {
            self.b(t, x, 0.0, 2.8, [0.8, 13.0, 1.4], 0xc8d0dc);
        }
        for s in [-1.0, 1.0] {
            self.e(t, 16.6, s * 5.2, 4.6, [0.8, 3.0, 2.0], 0xfff0b0, 5.0);
            self.e(t, -16.6, s * 5.2, 4.6, [0.8, 3.4, 1.8], 0xff1c28, 3.6);
            self.l.b(t, 2.0, s * 7.4, 3.4, 0.5, 0.4, 4.0, mul(col, 0.45));
            self.b(t, -0.6, s * 7.5, 6.0, [1.8, 0.5, 0.7], 0xe8ecf4);
            self.l.b(t, -2.0, s * 6.2, 8.0, 1.2, 0.7, 5.2, roof);
            self.l.b(t, 7.6, s * 8.0, 8.0, 1.4, 1.8, 1.4, col);
        }
        self.b(t, 16.9, 0.0, 4.6, [0.6, 6.0, 1.6], 0x22242e);
        self.b(t, -17.0, 0.0, 4.4, [0.5, 4.4, 1.8], 0xf0e8b0);
        if cop {
            let on = (time * 5.0).floor() as i32 % 2 == 1;
            self.b(t, 0.0, 0.0, 4.0, [12.0, 15.4, 3.4], WHITE);
            self.e(t, -2.0, -3.4, 14.4, [3.0, 5.0, 2.4], 0xff1830, if on { 5.0 } else { 0.5 });
            self.e(t, -2.0, 3.4, 14.4, [3.0, 5.0, 2.4], 0x1f5aff, if on { 0.5 } else { 5.0 });
            let p = t.pos();
            self.l.spr(2, [p[0], 18.0, p[2]], 90.0, 70.0, c(if on { 0xff1830 } else { 0x1f5aff }), -0.55, 0.0, 0.8);
        } else if paint == PAINT[0] {
            self.e(t, -2.0, 0.0, 14.4, [4.0, 7.0, 2.6], 0xffe890, 2.2);
        }
    }
    fn bus(&mut self, t: Fr) {
        let col = 0xff3a4a;
        self.wheels(t, [-20.0, 20.0], 8.5, 4.0, 4.1);
        self.b(t, 0.0, 0.0, 3.4, [66.0, 18.0, 10.0], col);
        self.b(t, 0.0, 0.0, 13.0, [66.0, 18.0, 2.0], WHITE);
        self.e(t, 0.0, 0.0, 15.0, [62.0, 18.2, 8.0], 0xffd890, 1.05);
        for i in -3..=3 {
            self.b(t, i as f32 * 9.6, 0.0, 15.0, [1.8, 18.6, 8.0], col);
        }
        self.b(t, 0.0, 0.0, 23.0, [66.0, 18.0, 4.0], col);
        self.e(t, 33.0, 0.0, 23.0, [1.0, 12.0, 3.0], 0xffb020, 2.4);
        for s in [-6.4, 6.4] {
            self.e(t, 33.2, s, 5.0, [0.8, 3.4, 2.6], 0xfff0b0, 5.0);
            self.e(t, -33.2, s, 5.0, [0.8, 3.4, 2.6], 0xff1c28, 3.6);
        }
    }
    fn park(&mut self) {
        self.cars = (0..24usize).map(|i| Car { r: [0, 1, 0, 1, 3, 2][i % 6], s: 0.0, v: 60.0, col: PAINT[i % 9], cop: i == 7, bus: i == 12, sp: 62.0 + rnd(i as i32, 6, 0) * 22.0, x: 0.0, z: 0.0, w: 0.0, a: None }).collect();
        for l in 0..3 {
            let g: Vec<usize> = (0..24).filter(|&i| LANE[self.cars[i].r] == l).collect();
            let len = if l == 2 { self.ways[3].len() } else { 2.0 * FAR };
            let (mut one, mut two) = (0, 0);
            for (i, &k) in g.iter().enumerate() {
                self.cars[k].s = match self.cars[k].r {
                    2 => {
                        two += 1;
                        100.0 + (two - 1) as f32 * 230.0
                    }
                    1 => {
                        one += 1;
                        if one <= 4 { 215.0 + (one - 1) as f32 * 230.0 } else { 1130.0 + (one - 5) as f32 * 150.0 }
                    }
                    _ => (i as f32 + 0.2 + rnd(k as i32, 4, 0) * 0.4) * len / g.len() as f32,
                };
            }
        }
    }
    fn drive(&mut self, t: f32, dt: f32, n: usize) {
        let k = t.rem_euclid(27.0);
        let ph = if k < 15.0 { 0 } else if k < 17.5 { -1 } else if k < 24.5 { 1 } else { -1 };
        let put = |ways: &[Way], c: &mut Car| [c.x, c.z, c.w] = ways[c.r].place(c.s);
        for a in &mut self.cars[..n] {
            put(&self.ways, a);
        }
        for i in 0..n {
            let a = &self.cars[i];
            let r = &self.ways[a.r];
            let (sz, cx) = a.w.sin_cos();
            let long = a.half();
            let mut want = a.sp;
            let left = r.stop - long - a.s;
            if r.ph != ph && left > -4.0 && left < 80.0 {
                want = want.min((left * 1.3 - 2.0).max(0.0));
            }
            let others = || self.cars[..n].iter().enumerate().filter(move |(j, _)| *j != i).map(|(_, b)| b);
            for b in others() {
                let (dx, dz) = (b.x - a.x, b.z - a.z);
                let (f, s) = (dx * cx + dz * sz, (dz * cx - dx * sz).abs());
                let gap = f - long - b.half();
                if f > 0.0 && s < 13.0 && gap < 60.0 {
                    want = want.min(((gap - 10.0) * 1.6).max(0.0));
                }
            }
            let v = a.v + (want - a.v).clamp(-190.0 * dt, 46.0 * dt);
            let to = a.s + v * dt;
            let [nx, nz, nw] = r.place(to);
            // never into anybody, whoever is right
            let free = others().filter(|b| (b.x - nx).abs() < 80.0 && (b.z - nz).abs() < 80.0).all(|b| {
                let g = gap_to(nx, nz, nw, long, b);
                g >= 4.0 || g >= gap_to(a.x, a.z, a.w, long, b)
            });
            let first = others().filter(|b| LANE[b.r] == LANE[a.r]).fold(90.0, |m: f32, b| m.min(b.s));
            let len = r.len();
            let braking = want < v - 4.0 || v < 4.0;
            let a = &mut self.cars[i];
            a.v = if free { v } else { 0.0 };
            if free {
                (a.s, a.x, a.z, a.w) = (to, nx, nz, nw);
            }
            if a.s > len {
                (a.s, a.v, a.a) = ((first - 90.0).min(0.0), a.sp, None);
                put(&self.ways, a);
            }
            let old = a.a.unwrap_or(a.w);
            let da = a.w - old;
            let ang = old + (da - (da / TAU).round() * TAU) * (dt * 9.0).min(1.0);
            a.a = Some(ang);
            let (x, z, col, cop, bus) = (a.x, a.z, a.col, a.cop, a.bus);
            let (sn, co) = ang.sin_cos();
            self.l.spr(0, [x, 0.32, z], long * 2.5, 28.0, [0.0, 0.0, 0.004], 0.8, ang, 0.1);
            let o = at(x, z, 0.0).yaw(ang);
            if bus { self.bus(o) } else { self.car(o, col, cop, t) }
            let f = long + 48.0;
            self.l.spr(1, [x + co * f, 0.5, z + sn * f], 96.0, 62.0, c(0xffe2a0), -0.75, ang, 0.5);
            self.l.spr(0, [x - co * (long + 9.0), 0.45, z - sn * (long + 9.0)], 40.0, 34.0, c(0xff1c28), if braking { -0.9 } else { -0.4 }, ang, 0.6);
            for s in [-5.2, 5.2] {
                self.l.spr(2, [x + co * long - sn * s, 5.6, z + sn * long + co * s], 15.0, 15.0, c(0xffe2a0), -0.5 * clamp(0.35 + sn * 0.8), 0.0, 0.9);
            }
        }
        // the lights
        for (x, z, own) in [(52.0, -50.0, 0), (-52.0, -50.0, 1)] {
            let o = at(x, z, 0.0);
            self.b(o, 0.0, 0.0, 0.0, [2.4, 2.4, 44.0], 0x34344e);
            self.b(o, 0.0, 0.0, 42.0, [6.0, 6.0, 17.0], 0x1c1c2c);
            for (h, k, on) in [(54.0, 0xff2030, ph != own), (48.6, 0xffb020, ph == -1), (43.4, 0x2aff6a, ph == own)] {
                for (dx, dz) in [(3.2, 0.0), (-3.2, 0.0), (0.0, 3.2)] {
                    let s = if dx != 0.0 { [0.6, 3.6, 3.6] } else { [3.6, 0.6, 3.6] };
                    self.e(o, dx, dz, h, s, k, if on { 4.0 } else { 0.04 });
                }
            }
        }
    }

    // ---------- bigger things ----------
    fn wheel(&mut self, t: f32, pulse: f32) {
        let (x, z, hub, r, spin) = (372.0, -500.0, 262.0, 118.0, t * 0.16);
        let p = |a: f32, r: f32, d: f32| [x + a.cos() * r, hub + a.sin() * r, z + d];
        for s in [-1.0, 1.0] {
            for d in [-1.0, 1.0] {
                self.l.bar([x + s * 58.0, 0.0, z + d * 30.0], [x, hub, z + d * 20.0], 6.0, c(0xe8ecff), 0.0);
            }
        }
        self.e(at(x, z, 0.0), 0.0, 0.0, hub - 9.0, [18.0, 50.0, 18.0], 0xffc020, 1.2);
        for d in [-14.0, 14.0] {
            for i in 0..24 {
                let (a, b) = (i as f32 / 24.0 * TAU + spin, (i + 1) as f32 / 24.0 * TAU + spin);
                let on = (i + (t * 4.0).floor() as i32) % 4 < 2;
                self.l.bar(p(a, r, d), p(b, r, d), 4.6, c(if on { 0xff3ac0 } else { 0x2ad8ff }), 2.6 + pulse);
                if i % 2 == 0 {
                    self.l.bar(p(0.0, 0.0, d), p(a, r, d), 2.2, c(0xb8a8ff), 0.5);
                } else {
                    self.l.bar(p(a, r * 0.55, d), p(b + TAU / 24.0, r * 0.55, d), 2.4, c(0xffc63d), 2.0);
                }
            }
        }
        for i in 0..12 {
            let q = p(i as f32 / 12.0 * TAU + spin, r, 0.0);
            let (o, g) = (at(q[0], q[2], q[1]), PARTY[i % 6]);
            self.e(o, 0.0, 0.0, -22.0, [21.0, 19.0, 10.0], g, 0.5);
            self.b(o, 0.0, 0.0, -3.0, [23.0, 21.0, 3.4], g);
            for s in [-9.0, 9.0] {
                self.b(o, s, 0.0, -12.0, [1.6, 16.0, 10.0], WHITE);
            }
        }
    }
    /// Gives where its LED board is.
    fn blimp(&mut self, t: f32) -> C3 {
        let (x, y, z) = ((t * 13.0 + 520.0).rem_euclid(1500.0) - 750.0, 322.0 + (t * 0.5).sin() * 5.0, -560.0);
        let o = at(x, z, y);
        let lie = o.pitch(-HPI);
        let seg = [(-96.0, 10.0), (-74.0, 25.0), (-42.0, 34.0), (0.0, 37.0), (42.0, 34.0), (72.0, 24.0), (92.0, 9.0)];
        for (k, w) in seg.windows(2).enumerate() {
            let ((a, r0), (b, r1)) = (w[0], w[1]);
            let col = if !(-60.0..=60.0).contains(&a) { 0x5af02a } else if k % 2 == 1 { 0xe8e4ff } else { 0xc8c4f0 };
            self.l.cone(lie, 0.0, 0.0, a, r0, r1, b - a, c(col), 0.0);
        }
        self.b(o, -84.0, 0.0, -26.0, [26.0, 2.6, 52.0], 0x36c01a);
        self.b(o, -84.0, 0.0, -1.4, [26.0, 52.0, 2.8], 0x36c01a);
        self.b(o, 8.0, 0.0, -50.0, [42.0, 15.0, 14.0], 0x2c3460);
        self.e(o, 8.0, 7.8, -46.0, [34.0, 0.8, 6.0], 0xffd080, 2.0);
        self.b(o, 0.0, 35.0, -17.0, [104.0, 5.0, 32.0], 0x100c24);
        if fract(t * 0.9) < 0.25 {
            self.e(o, 0.0, 0.0, -54.0, [5.0, 5.0, 4.0], 0xff2030, 5.0);
            self.l.spr(2, [x, y - 52.0, z + 10.0], 60.0, 60.0, c(0xff2030), -0.6, 0.0, 0.9);
        }
        [x, y - 13.0, z + 38.0]
    }
    /// The police, only looking. Gives where it is and the spot its lamp shines on.
    fn chopper(&mut self, t: f32) -> [C3; 2] {
        let a = t * 0.21;
        let (x, z, y) = (-170.0 + a.cos() * 210.0, -330.0 + a.sin() * 90.0, 318.0 + (t * 1.1).sin() * 5.0);
        let o = at(x, z, y).yaw(a + HPI).roll(0.12).scl(1.15);
        let (navy, dk) = (0x24489a, 0x2a2c40);
        self.b(o, 0.0, 0.0, 0.0, [30.0, 14.0, 13.0], navy);
        self.b(o, 0.0, 0.0, 4.0, [30.4, 14.4, 4.0], WHITE);
        self.b(o, 13.0, 0.0, 3.0, [10.0, 12.0, 11.0], 0x7ae0ff);
        self.b(o, -28.0, 0.0, 5.0, [30.0, 4.0, 5.0], navy);
        self.b(o, -42.0, 0.0, 6.0, [5.0, 2.0, 12.0], WHITE);
        self.b(o.mv(-42.0, 2.6, 14.0).pitch(t * 26.0), 0.0, 0.0, -6.0, [1.6, 0.8, 12.0], dk);
        for s in [-7.0, 7.0] {
            self.b(o, 0.0, s, -6.0, [30.0, 1.6, 1.6], dk);
            for k in [-9.0, 9.0] {
                self.b(o, k, s, -5.0, [1.4, 1.4, 6.0], dk);
            }
        }
        self.b(o, 0.0, 0.0, 13.0, [3.0, 3.0, 5.0], dk);
        let r = o.mv(0.0, 0.0, 18.0).yaw(t * 19.0);
        for k in [0.0, HPI] {
            self.b(r.yaw(k), 0.0, 0.0, 0.0, [68.0, 2.6, 0.8], dk);
        }
        let col = if (t * 4.0).floor() as i32 % 2 == 1 { 0xff1830 } else { 0x1f5aff };
        self.e(o, -4.0, 0.0, -2.4, [4.0, 4.0, 2.4], col, 5.0);
        self.l.spr(2, [x, y - 2.0, z], 74.0, 74.0, c(col), -0.7, 0.0, 0.9);
        let (lx, lz) = (-100.0 + (t * 0.37).sin() * 150.0, -150.0 + (t * 0.29).cos() * 90.0);
        self.l.spr(0, [lx, 0.6, lz], 92.0, 80.0, c(0xd8ecff), -0.6, 0.0, 0.3);
        [[x, y - 6.0, z], [lx, 0.0, lz]]
    }
    /// Now and then something round comes for a cow.
    fn saucer(&mut self, t: f32) {
        let k = t.rem_euclid(210.0) - 96.0;
        if !(0.0..=34.0).contains(&k) {
            return;
        }
        let (x, z, y) = (lerp(-900.0, 900.0, k / 34.0), -470.0, 356.0 + (t * 1.3).sin() * 6.0);
        let q = at(x, z, y).roll((t * 0.9).sin() * 0.09);
        let st = c(0xaab4d8);
        self.l.cone(q, 0.0, 0.0, -6.0, 14.0, 42.0, 7.0, mul(st, 0.6), 0.0);
        self.l.cone(q, 0.0, 0.0, 1.0, 42.0, 16.0, 9.0, st, 0.0);
        self.l.cone(q, 0.0, 0.0, 10.0, 14.0, 6.0, 11.0, c(0x7affc0), 1.8);
        for i in 0..10 {
            let a = i as f32 / 10.0 * TAU + t * 1.6;
            self.e(q, a.cos() * 36.0, a.sin() * 36.0, 0.0, [5.0; 3], if ((t * 6.0).floor() as i32 + i) % 2 == 1 { 0xffd83a } else { 0xff3ad1 }, 4.0);
        }
        for i in 0..7 {
            let i = i as f32;
            self.l.spr(2, [x, y - 18.0 - i * 14.0, z + 20.0], 34.0 + i * 9.0, 34.0, c(0x6affa0), -0.3, 0.0, 0.4);
        }
        let w = at(x, z + 24.0, y - 78.0 + (t * 0.8).sin() * 16.0).yaw(t * 0.9).pitch((t * 1.1).sin() * 0.3).scl(1.5);
        let k2 = 0x2a2636;
        self.b(w, 0.0, 0.0, 6.0, [18.0, 9.0, 9.0], WHITE);
        self.b(w, 3.0, 0.0, 7.5, [5.0, 9.4, 6.0], k2);
        self.b(w, -5.5, 0.0, 9.0, [4.0, 9.4, 6.4], k2);
        self.b(w, 11.0, 0.0, 11.0, [6.0; 3], WHITE);
        self.b(w, 14.2, 0.0, 11.0, [1.6, 5.0, 3.0], 0xff9aa8);
        for (a, b) in [(-6.5, -3.0), (-6.5, 3.0), (6.5, -3.0), (6.5, 3.0)] {
            self.b(w.mv(a, b, 6.5).pitch((t * 7.0 + a + b).sin() * 0.6), 0.0, 0.0, -7.0, [2.6, 2.6, 7.0], WHITE);
        }
    }
    fn clouds(&mut self, t: f32, (col, glow): (C3, f32)) {
        for i in 0..9 {
            let (z, sp, w) = (-1050.0 - rnd(i, 1, 0) * 300.0, 2.5 + rnd(i, 2, 0) * 3.0, 2400.0);
            let o = at((rnd(i, 3, 0) * w + t * sp).rem_euclid(w) - w / 2.0, z, 330.0 + rnd(i, 4, 0) * 260.0);
            let k = 0.8 + rnd(i, 5, 0) * 0.9;
            for j in 0..6 {
                let h = (26.0 + rnd(i, j, 3) * 26.0) * k;
                let end = if j == 0 || j == 5 { 0.6 } else { 1.0 };
                self.l.e(o, (j as f32 - 2.5) * 34.0 * k + rnd(i, j, 1) * 10.0, 0.0, -h * 0.35, 44.0 * k, 40.0, h * end, col, glow);
            }
        }
    }
    /// Bulbs, flags, steam, and the money the labs make.
    fn trimmings(&mut self, t: f32, bulbs: &[[C3; 2]], steam: C3) {
        for (j, [a, b]) in bulbs.iter().enumerate() {
            let p = |k: f32| [lerp(a[0], b[0], k), lerp(a[1], b[1], k) - (k * PI).sin() * 9.0, lerp(a[2], b[2], k)];
            for i in 0..7 {
                let fi = i as f32;
                self.l.bar(p(fi / 7.0), p((fi + 1.0) / 7.0), 0.5, c(0x1c1830), 0.0);
                let q = p((fi + 0.5) / 7.0);
                let on = ((t * 3.0).floor() as usize + i) % 3 != 0;
                self.e(at(q[0], q[2], q[1] - 2.6), 0.0, 0.0, 0.0, [2.8; 3], PARTY[(i + j) % 6], if on { 3.4 } else { 0.9 });
            }
        }
        for s in [-1.0, 1.0] {
            for k in 0..6 {
                let fk = k as f32;
                let w = (t * 4.0 - fk * 0.9).sin() * (0.5 + fk * 0.5);
                self.e(at(s * 132.0 + 3.6 + fk * 5.6, -366.0 + w, 202.0), 0.0, 0.0, 0.0, [5.8, 1.4, 18.0], if k % 2 == 1 { 0x4ae01e } else { 0x6aff36 }, 0.7);
            }
        }
        for (i, (x, z)) in [(-20.0, -8.0), (160.0, -8.0), (-230.0, 24.0), (380.0, -30.0), (-420.0, 10.0)].into_iter().enumerate() {
            for k in 0..6 {
                let fk = k as f32;
                let q = fract(t * 0.22 + fk / 6.0 + rnd(i as i32, 9, 0));
                self.l.spr(2, [x + (t * 0.6 + fk * 2.0).sin() * 6.0 * q + q * 14.0, 4.0 + q * 46.0, z], 14.0 + q * 46.0, 14.0 + q * 40.0, steam, -0.24 * (1.0 - q) * smooth(q * 6.0), 0.0, 0.7);
            }
        }
        for (x, y, z, ev, id) in [(-232.0, 74.0, -350.0, 9.0, 0), (240.0, 108.0, -350.0, 11.0, 1)] {
            let u = t / ev + id as f32 * 0.37;
            let (n, k) = (u.floor() as i32, fract(u) * ev);
            if k > 3.2 {
                continue;
            }
            let s = format!("+${}", 53 + (rnd(n, id, 0) * 940.0) as i32);
            let (a, pop) = (clamp((3.2 - k) * 1.6), 1.0 + 0.4 * smooth(1.0 - k * 4.0));
            let px = 4.4 * pop;
            for (cx, r, w) in runs(&s) {
                self.e(at(x + (cx + w / 2.0 - s.len() as f32 * 2.0) * px, z, y + k * 22.0 + (4.0 - r) * px), 0.0, 0.0, 0.0, [w * px * a, 2.0, px * a], if k < 0.15 { WHITE } else { 0x6bff3a }, 2.6);
            }
        }
    }

    // ---------- fireworks and potion bubbles ----------
    fn luck(&mut self) -> f32 {
        self.n += 1;
        rnd(self.n, 91, 7)
    }
    /// Send one up, to go off at this place.
    pub fn launch(&mut self, x: f32, y: f32, z: f32, now: f32) {
        if self.shows.len() > 14 {
            self.shows.remove(0);
        }
        let [a, b, r, k, f] = [0; 5].map(|_| self.luck());
        self.shows.push(Rocket { x, y, z, t: now, from: x + (f - 0.5) * 80.0, r: 74.0 + r * 44.0, col: FIRE[(a * 5.99) as usize], col2: FIRE[(b * 5.99) as usize], kind: (k * 2.99) as u32 });
    }
    /// The crew throws up their arms.
    pub fn cheer(&mut self, now: f32) {
        self.cheer = now + 0.6;
    }
    fn fireworks(&mut self, t: f32, dt: f32) {
        self.flash.0 *= (-6.3 * dt).exp();
        self.shows.retain(|s| (0.0..=3.0).contains(&(t - s.t)) || s.t > t && s.t < t + 5.0);
        let white = c(WHITE);
        for s in &self.shows {
            let a = t - s.t;
            if a < 0.0 {
                continue;
            }
            if a < 0.6 {
                let k = 1.0 - (1.0 - a / 0.6).powi(2);
                for j in 0..9 {
                    let j = j as f32;
                    let q = (k - j * 0.022).max(0.0);
                    self.l.spr(2, [lerp(s.from, s.x, q), lerp(120.0, s.y, q), s.z], 11.0 - j, 11.0 - j, c(0xffd890), -(1.0 - j / 9.0), 0.0, 0.4);
                }
                continue;
            }
            let (col, col2) = (c(s.col), c(s.col2));
            let b = (a - 0.6) / 2.4;
            let reach = (1.0 - (1.0 - b).powi(4)) * s.r;
            if a < 0.7 {
                self.flash = (1.0, col);
            }
            if b < 0.22 {
                self.l.spr(2, [s.x, s.y, s.z], s.r * 3.4, s.r * 3.4, col, -(1.0 - b / 0.22) * 1.6, 0.0, 1.0);
            }
            for j in 0..92 {
                let fj = j as f32;
                let h = 1.0 - (fj + 0.5) / 92.0 * 2.0;
                let (r, w) = ((1.0 - h * h).sqrt(), fj * 2.39996);
                let inner = s.kind == 1 && j % 3 == 0;
                let ring = if inner { 0.5 } else if s.kind == 2 { if j % 4 == 0 { 1.15 } else { 0.8 } } else { 1.0 };
                let k = if inner { col2 } else if j % 7 == 0 { white } else { col };
                let tw = if b > 0.55 { 0.4 + 0.6 * (t * 24.0 + fj * 3.0).sin().abs() } else { 1.0 };
                for q in 0..4 {
                    let q = q as f32;
                    let (d, fall) = (reach * ring * (1.0 - q * 0.075), b * b * 46.0 * (1.0 - q * 0.1));
                    let z = (9.0 - q * 1.6) * (1.0 - b * b * 0.8);
                    self.l.spr(3, [s.x + w.cos() * r * d, s.y + h * d - fall, s.z + w.sin() * r * d * 0.4], z, z, k, -(1.0 - b) * (1.0 - q * 0.22) * 3.8 * tw, 0.0, 0.0);
                }
            }
        }
    }
    fn vapour(&mut self, t: f32, pulse: f32) {
        // potion bubbles rising out of the neck, past the crown
        let col = c(ACID);
        self.l.spr(2, [0.0, 250.0, -505.0], 620.0, 560.0, col, -0.2 - pulse * 0.1, 0.0, 0.9);
        for i in 0..26 {
            let k = fract(t * (0.1 + rnd(i, 2, 0) * 0.1) + rnd(i, 1, 0));
            let x = (rnd(i, 3, 0) - 0.5) * 230.0 * (0.5 + k * 0.9) + (t * 0.9 + i as f32).sin() * 9.0;
            let s = (3.0 + rnd(i, 5, 0) * 6.0) * (1.0 - k * 0.5);
            let o = at(x, -372.0 - rnd(i, 6, 0) * 60.0, 150.0 + k * 330.0).yaw(t * 0.5 + i as f32);
            self.l.e(o, 0.0, 0.0, 0.0, s, s, s, if i % 5 != 0 { col } else { c(0xfff0a0) }, (1.6 + pulse) * smooth((1.0 - k) * 4.0));
        }
    }

    /// Work out one moment. The city's own strings of bulbs hang where `bulbs` says. Gives the blimp's LED board and
    /// the beam of the helicopter's lamp.
    pub fn play(&mut self, m: &Moment, bulbs: &[[C3; 2]]) -> (C3, [C3; 2]) {
        let t = m.t;
        self.l.clear();
        if t > self.next_fire {
            for i in 0..1 + (self.luck() * 2.99) as i32 {
                let side = if self.luck() < 0.5 { -1.0 } else { 1.0 };
                let [a, b, d] = [0; 3].map(|_| self.luck());
                self.launch(side * (150.0 + a * 250.0), 330.0 + b * 120.0, -520.0 - d * 60.0, t + i as f32 * 0.35);
            }
            self.next_fire = t + 9.0 + self.luck() * 12.0;
            if self.luck() < 0.5 {
                self.cheer(t);
            }
        }
        self.skeeter(m);
        self.crew(m);
        self.people(m);
        self.drive(t, m.dt, (self.cars.len() as f32 * m.busy).round() as usize);
        self.wheel(t, m.pulse);
        let board = self.blimp(t);
        let lamp = self.chopper(t);
        self.saucer(t);
        self.clouds(t, m.cloud);
        self.trimmings(t, bulbs, m.steam);
        self.vapour(t, m.pulse);
        self.fireworks(t, m.dt);
        (board, lamp)
    }
}
