//! Spoken lines. Dialogue boxes find their recording by the text on screen; short barks (the leader, the
//! police captain) are asked for by id through `Game::barks` and shown as a subtitle.
//! The recordings are 24 kHz mono WAVs in assets/voices, listed in voice_clips.rs.
use super::*;
use crate::voice_clips::CLIPS;
#[cfg(not(target_arch = "wasm32"))]
use macroquad::audio::stop_sound;

/// How loud the voices are.
const VOLUME: f32 = 0.85;
/// Clip ids of the playable leaders, in LEADERS order.
pub const LEADER_IDS: [&str; 6] = ["crane", "kessler", "vasquez", "quill", "otis", "hale"];

struct Playing {
    snd: Snd,
    /// when it ends (get_time)
    end: f64,
    /// a dialogue box's line, not a bark
    talk: bool,
    clip: usize,
}

pub struct Voices {
    pub on: bool,
    now: Option<Playing>,
    /// barks waiting for the current line to end
    queue: Vec<usize>,
    /// the dialogue text last seen, how old it was, and when a dialogue box was last drawn
    line: String,
    age: f32,
    seen: f64,
    /// no leader small talk before this time
    quiet: f64,
    picks: usize,
    /// 1 = music at full volume, less while someone talks
    pub duck: f32,
}

/// Does `t` match `p`, where * in `p` stands for anything?
fn glob(p: &str, t: &str) -> bool {
    let mut parts = p.split('*');
    let first = parts.next().unwrap_or("");
    let Some(mut rest) = t.strip_prefix(first) else { return false };
    let parts: Vec<&str> = parts.collect();
    let Some((last, mid)) = parts.split_last() else { return rest.is_empty() };
    for m in mid {
        let Some(i) = rest.find(m) else { return false };
        rest = &rest[i + m.len()..];
    }
    rest.ends_with(last)
}
fn speaker(who: Who) -> &'static str {
    match who {
        Who::Guide => "skeeter",
        Who::Ceo => "rex",
        Who::Boss(f) => ["", "rocco", "lupe", "duke", "silas", "nina", "tuna", "captain"][f.min(7)],
    }
}
/// The recording for a line in a dialogue box.
fn find(who: Who, text: &str) -> Option<usize> {
    let s = speaker(who);
    CLIPS.iter().position(|c| c.1 != "-" && c.0.split('_').next() == Some(s) && glob(c.1, text))
}
fn by_id(id: &str) -> Option<usize> {
    CLIPS.iter().position(|c| c.0 == id)
}
/// Seconds of sound in a recording (24 kHz, 16-bit, mono, 44-byte header).
fn secs(i: usize) -> f64 {
    let b = CLIPS[i].3;
    let n = if WEB { u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize } else { b.len() };
    n.saturating_sub(44) as f64 / 48000.0
}
/// A recording that plays. In the browser the page plays it, one at a time.
#[cfg(not(target_arch = "wasm32"))]
type Snd = Sound;
#[cfg(target_arch = "wasm32")]
type Snd = ();
#[cfg(not(target_arch = "wasm32"))]
fn play(i: usize) -> Option<Snd> {
    let snd = load(i)?;
    play_sound(&snd, PlaySoundParams { looped: false, volume: VOLUME });
    Some(snd)
}
#[cfg(target_arch = "wasm32")]
fn play(i: usize) -> Option<Snd> {
    let file = std::str::from_utf8(&CLIPS[i].3[4..]).ok()?.rsplit('/').next()?;
    crate::web::voice(file, VOLUME);
    Some(())
}
#[cfg(not(target_arch = "wasm32"))]
fn hush(s: &Snd) {
    stop_sound(s);
}
#[cfg(target_arch = "wasm32")]
fn hush(_: &Snd) {
    crate::web::voice_stop();
}
/// The sound library stretches 24 kHz to 44.1 kHz by repeating samples, which sounds harsh, so do it properly here.
fn to_44k(wav: &[u8]) -> Vec<u8> {
    const L: usize = 147;
    const M: usize = 80;
    const T: isize = 12;
    let x: Vec<f32> = wav[44..].chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as f32).collect();
    // one set of windowed-sinc weights for each of the 147 positions between two samples
    let w: Vec<Vec<f32>> = (0..L)
        .map(|p| {
            let f = p as f32 / L as f32;
            let v: Vec<f32> = (1 - T..=T)
                .map(|k| {
                    let d = (k as f32 - f) * std::f32::consts::PI;
                    let s = if d.abs() < 1e-5 { 1.0 } else { d.sin() / d };
                    s * (0.5 + 0.5 * (d / (T as f32 + 0.5)).cos())
                })
                .collect();
            let sum: f32 = v.iter().sum();
            v.iter().map(|a| a / sum).collect()
        })
        .collect();
    let n = x.len() * L / M;
    let mut out = Vec::with_capacity(44 + n * 2);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + n as u32 * 2).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&44100u32.to_le_bytes());
    out.extend_from_slice(&88200u32.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&(n as u32 * 2).to_le_bytes());
    for i in 0..n {
        let (at, p) = (i * M / L, i * M % L);
        let mut s = 0.0;
        for (j, k) in (1 - T..=T).enumerate() {
            let q = at as isize + k;
            if q >= 0 && (q as usize) < x.len() {
                s += x[q as usize] * w[p][j];
            }
        }
        out.extend_from_slice(&(s.round().clamp(-32768.0, 32767.0) as i16).to_le_bytes());
    }
    out
}
/// Load a clip on the spot. (Off the web, loading never actually waits, so one poll finishes it.)
fn load(i: usize) -> Option<Sound> {
    let bytes = to_44k(CLIPS[i].3);
    let mut fut = std::pin::pin!(load_sound_from_bytes(&bytes));
    match fut.as_mut().poll(&mut std::task::Context::from_waker(std::task::Waker::noop())) {
        std::task::Poll::Ready(Ok(s)) => Some(s),
        _ => None,
    }
}

impl Voices {
    pub fn new(on: bool) -> Voices {
        Voices { on, now: None, queue: vec![], line: String::new(), age: 0.0, seen: 0.0, quiet: 0.0, picks: 0, duck: 1.0 }
    }
    pub fn stop(&mut self) {
        if let Some(p) = self.now.take() {
            hush(&p.snd);
        }
        self.queue.clear();
    }
    pub fn toggle(&mut self) {
        self.on = !self.on;
        if !self.on {
            self.stop();
        }
    }
    fn start(&mut self, clip: usize, talk: bool) {
        if let Some(p) = self.now.take() {
            hush(&p.snd);
        }
        if let Some(snd) = play(clip) {
            self.now = Some(Playing { snd, end: get_time() + secs(clip) + 0.15, talk, clip });
        }
    }
    /// A dialogue box is on screen showing `text`, which came up `age` seconds ago. Speaks it when it is new.
    pub fn dialogue(&mut self, who: Who, text: &str, age: f32) {
        self.seen = get_time();
        let new = text != self.line || age < self.age;
        self.age = age;
        if !new {
            return;
        }
        self.line = text.to_string();
        if !self.on {
            return;
        }
        match find(who, text) {
            Some(i) => self.start(i, true),
            None => {
                if let Some(p) = self.now.take_if(|p| p.talk) {
                    hush(&p.snd);
                }
            }
        }
    }
    /// Is the dialogue on screen still being spoken?
    pub fn talking(&self) -> bool {
        self.now.as_ref().is_some_and(|p| p.talk && get_time() < p.end)
    }
    /// Say a short line that has no dialogue box. Small talk gives way to everything; the rest waits its turn.
    pub fn bark(&mut self, id: &str) {
        let Some(i) = by_id(id).filter(|_| self.on) else { return };
        let small = id.contains("_sel");
        if small && (self.now.is_some() || get_time() < self.quiet) {
            return;
        }
        if small {
            self.quiet = get_time() + 8.0;
        }
        if self.now.is_none() {
            self.start(i, false);
        } else if self.queue.len() < 2 && !self.queue.contains(&i) {
            self.queue.push(i);
        }
    }
    /// The leader answers when you pick them.
    pub fn picked(&mut self) {
        self.picks += 1;
        self.bark(&format!("{}_sel{}", LEADER_IDS[leader()], self.picks % 2 + 1));
    }
    /// The menu: hear a leader introduce themselves, cutting off whoever was talking.
    pub fn introduce(&mut self) {
        self.stop();
        self.bark(&format!("{}_pick", LEADER_IDS[leader()]));
    }
    /// Once a frame. `hidden`: a panel or cinematic covers the dialogue box for now.
    pub fn tick(&mut self, dt: f32, hidden: bool) {
        let t = get_time();
        // a recording that is still on its way has not started its time
        #[cfg(target_arch = "wasm32")]
        if let Some(p) = self.now.as_mut().filter(|_| crate::web::voice_waiting()) {
            p.end += dt as f64;
        }
        if let Some(p) = self.now.take_if(|p| t >= p.end || (p.talk && !hidden && t - self.seen > 0.3)) {
            hush(&p.snd);
        }
        if self.now.is_none() && !self.queue.is_empty() {
            let i = self.queue.remove(0);
            self.start(i, false);
        }
        let want = if self.now.is_some() { 0.45 } else { 1.0 };
        self.duck += (want - self.duck) * (dt * 6.0).min(1.0);
    }
    /// The bark being said: (who, colour, words).
    pub fn subtitle(&self) -> Option<(String, Color, &'static str)> {
        let p = self.now.as_ref().filter(|p| !p.talk)?;
        let (id, _, say, _) = CLIPS[p.clip];
        let who = id.split('_').next().unwrap_or("");
        Some(match LEADER_IDS.iter().position(|l| *l == who) {
            Some(i) => (LEADERS[i].short.to_string(), LEADERS[i].col, say),
            None => ("Police captain".into(), FAC[POL].c, say),
        })
    }
}

/// LL_VOICES self-test: every line the game can show has a recording, and every recording loads. Returns what is wrong.
pub fn check() -> Vec<String> {
    let mut bad = vec![];
    let mut used = std::collections::BTreeSet::new();
    let mut need = |who: Who, text: &str, bad: &mut Vec<String>| match find(who, text) {
        Some(i) => {
            used.insert(i);
        }
        None => bad.push(format!("no recording for {:?}: {}", who, text)),
    };
    for s in &ui9::TUT {
        need(Who::Guide, s.text, &mut bad);
        if !s.done.is_empty() {
            need(Who::Guide, s.done, &mut bad);
        }
    }
    for l in ACT_LINES.iter().chain(QUIP_LINES.iter()) {
        need(Who::Guide, l, &mut bad);
    }
    for l in REX_INTRO {
        need(Who::Ceo, l, &mut bad);
    }
    for i in 0..NCO {
        need(Who::Ceo, &tip_line(i, true), &mut bad);
        need(Who::Ceo, &tip_line(i, false), &mut bad);
    }
    for l in SHAKE_LINES {
        need(Who::Boss(POL), l, &mut bad);
    }
    // every haggle the game can write, said by every boss
    let mut g = Game::new(Diff::Normal);
    g.stock.iter_mut().for_each(|s| *s = 1e6);
    // (people you meet in the street have no recordings, only the bosses do)
    for o in g.offers.iter_mut() {
        (o.npc, o.buyer) = (None, String::new());
    }
    for i in 0..g.offers.len() {
        for n in 0..4 {
            g.deals_done = n;
            g.decision = None;
            if !g.haggle(i) {
                bad.push(format!("could not haggle over offer {i}"));
                continue;
            }
            let d = g.decision.clone().unwrap();
            for f in 1..NG {
                need(Who::Boss(f), &d.body, &mut bad);
                for o in d.opts.iter().flat_map(|o| &o.outs) {
                    need(Who::Boss(f), &format!("{}  +$5", o.text), &mut bad);
                }
            }
        }
    }
    // the captain's card, and every line a boss says to your face
    for (pick, text) in [(0, "paid"), (2, "refused")] {
        let mut g = Game::new(Diff::Normal);
        (g.t, g.heat, g.cash[0]) = (100.0, 50.0, 50_000.0);
        g.start_convoy();
        for _ in 0..30 * 60 {
            if g.decision.as_ref().is_some_and(|d| d.tag == 10 + POL as u8) {
                break;
            }
            g.event_t = 99.0;
            g.step(1.0 / 30.0);
        }
        g.decide(pick);
        match g.decision.as_ref().and_then(|d| d.result.clone()) {
            Some((t, _)) => need(Who::Boss(POL), &t, &mut bad),
            None => bad.push(format!("the captain's {text} line never came up")),
        }
    }
    for f in 1..NG {
        for k in [0, 1, 2, 5] {
            for _ in 0..40 {
                let mut g = Game::new(Diff::Normal);
                g.cash[0] = 1e7;
                g.v9.talks.clear();
                if k == 5 {
                    for _ in 0..60 {
                        g.add_u(UT::Swat, 0, HOMES[0].0, HOMES[0].1);
                    }
                }
                g.rival_act(f, k);
                for t in &g.v9.talks {
                    need(t.who, &t.text, &mut bad);
                }
            }
        }
    }
    for l in LEADER_IDS {
        for k in ["pick", "start", "special", "raid", "win", "sel1", "sel2"] {
            match by_id(&format!("{l}_{k}")) {
                Some(i) => {
                    used.insert(i);
                }
                None => bad.push(format!("no {l}_{k}")),
            }
        }
    }
    for k in ["bribe", "beaten", "burn", "back", "heat", "rival", "front", "raid1", "raid2", "raid3", "raid4"] {
        match by_id(&format!("captain_{k}")) {
            Some(i) => {
                used.insert(i);
            }
            None => bad.push(format!("no captain_{k}")),
        }
    }
    // how lines start, wait and stop
    {
        let mut v = Voices::new(true);
        let mut want = |ok: bool, what: &str| {
            if !ok {
                bad.push(format!("playback: {what}"));
            }
        };
        v.bark("crane_sel1");
        want(v.subtitle().is_some(), "a bark did not start");
        v.dialogue(Who::Guide, ui9::TUT[0].text, 0.0);
        want(v.talking() && v.subtitle().is_none(), "dialogue did not cut off a bark");
        v.bark("crane_sel2");
        want(v.queue.is_empty(), "small talk waited behind dialogue");
        v.bark("captain_raid1");
        want(v.queue.len() == 1 && v.talking(), "the captain did not wait his turn");
        v.now.as_mut().unwrap().end = 0.0;
        v.tick(0.1, false);
        want(!v.talking() && v.subtitle().is_some(), "the captain did not speak next");
        v.dialogue(Who::Guide, ui9::TUT[0].text, 0.0);
        want(!v.talking(), "a line already on screen started again");
        v.dialogue(Who::Guide, ui9::TUT[1].text, 0.0);
        v.seen -= 1.0;
        v.tick(0.1, true);
        want(v.talking(), "opening a panel cut off dialogue");
        v.tick(0.1, false);
        want(!v.talking(), "dialogue went on after its box closed");
        v.toggle();
        v.bark("captain_raid1");
        v.dialogue(Who::Ceo, REX_INTRO[0], 0.0);
        want(v.now.is_none(), "voices off still spoke");
    }
    let mut slow = 0.0f64;
    for i in 0..CLIPS.len() {
        let t = std::time::Instant::now();
        let s = secs(i);
        if !(0.4..25.0).contains(&s) {
            bad.push(format!("{} is {:.1}s long", CLIPS[i].0, s));
        }
        if &CLIPS[i].3[36..40] != b"data" || CLIPS[i].3[24..28] != 24000u32.to_le_bytes() {
            bad.push(format!("{} is not a plain 24 kHz file", CLIPS[i].0));
        }
        if load(i).is_none() {
            bad.push(format!("{} does not load", CLIPS[i].0));
        }
        slow = slow.max(t.elapsed().as_secs_f64());
        if !used.contains(&i) {
            bad.push(format!("{} is never used", CLIPS[i].0));
        }
    }
    println!("voices: {} recordings, {} used, slowest load {:.0} ms", CLIPS.len(), used.len(), slow * 1000.0);
    bad.sort();
    bad.dedup();
    bad
}
