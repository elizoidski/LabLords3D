//! Saving and loading. There are two slots, files next to the game: the player's own (F5), and the one the game keeps by
//! itself every few minutes. Neither ever writes over the other.
//! Every piece of the game state writes itself with `Save`. The lists of fields (`save_struct!`) sit next to the
//! structs. Leaving a field out does not compile, so nothing is forgotten when a struct grows.
//! Raise `VERSION` whenever a saved struct or enum changes: older files are then turned down instead of misread.
use super::*;
use std::collections::HashMap;
use std::path::PathBuf;

const MAGIC: &[u8; 8] = b"LABLORDS";
const VERSION: u32 = 1;

pub struct R<'a> {
    b: &'a [u8],
}
impl R<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (a, rest) = self.b.split_first_chunk::<N>()?;
        self.b = rest;
        Some(*a)
    }
}
pub trait Save: Sized {
    fn put(&self, o: &mut Vec<u8>);
    fn get(r: &mut R) -> Option<Self>;
}

#[macro_export]
macro_rules! save_struct {
    ($t:ident { $($f:ident),* $(,)? }) => {
        impl $crate::save::Save for $t {
            fn put(&self, o: &mut Vec<u8>) {
                $( $crate::save::Save::put(&self.$f, o); )*
            }
            fn get(r: &mut $crate::save::R) -> Option<Self> {
                Some($t { $( $f: $crate::save::Save::get(r)? ),* })
            }
        }
    };
}
/// Each variant with its number, and names for what it holds: `Atk(id) = 3`.
#[macro_export]
macro_rules! save_enum {
    ($t:ident { $($v:ident $(($($p:ident),*))? = $n:literal),* $(,)? }) => {
        impl $crate::save::Save for $t {
            fn put(&self, o: &mut Vec<u8>) {
                match self {
                    $( $t::$v $(($($p),*))? => { o.push($n); $($( $crate::save::Save::put($p, o); )*)? } )*
                }
            }
            fn get(r: &mut $crate::save::R) -> Option<Self> {
                let n: u8 = $crate::save::Save::get(r)?;
                match n {
                    $( $n => { $($( let $p = $crate::save::Save::get(r)?; )*)? Some($t::$v $(($($p),*))?) } )*
                    _ => None,
                }
            }
        }
    };
}

macro_rules! numbers {
    ($($t:ty),*) => { $(
        impl Save for $t {
            fn put(&self, o: &mut Vec<u8>) { o.extend_from_slice(&self.to_le_bytes()); }
            fn get(r: &mut R) -> Option<Self> { r.take().map(<$t>::from_le_bytes) }
        }
    )* };
}
numbers!(u8, i8, u16, u32, i32, u64, f32);
impl Save for usize {
    fn put(&self, o: &mut Vec<u8>) {
        (*self as u64).put(o);
    }
    fn get(r: &mut R) -> Option<Self> {
        usize::try_from(u64::get(r)?).ok()
    }
}
impl Save for bool {
    fn put(&self, o: &mut Vec<u8>) {
        o.push(*self as u8);
    }
    fn get(r: &mut R) -> Option<Self> {
        match u8::get(r)? {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }
    }
}
impl Save for String {
    fn put(&self, o: &mut Vec<u8>) {
        (self.len() as u32).put(o);
        o.extend_from_slice(self.as_bytes());
    }
    fn get(r: &mut R) -> Option<Self> {
        let n = u32::get(r)? as usize;
        if n > r.b.len() {
            return None;
        }
        let (a, rest) = r.b.split_at(n);
        r.b = rest;
        String::from_utf8(a.to_vec()).ok()
    }
}
/// Names out of the game's own tables. Each one is kept once for as long as the game runs.
impl Save for &'static str {
    fn put(&self, o: &mut Vec<u8>) {
        self.to_string().put(o);
    }
    fn get(r: &mut R) -> Option<Self> {
        static KNOWN: std::sync::Mutex<Vec<&'static str>> = std::sync::Mutex::new(Vec::new());
        let s = String::get(r)?;
        let mut v = KNOWN.lock().ok()?;
        if let Some(k) = v.iter().find(|k| **k == s) {
            return Some(k);
        }
        let k: &'static str = Box::leak(s.into_boxed_str());
        v.push(k);
        Some(k)
    }
}
impl<T: Save> Save for Option<T> {
    fn put(&self, o: &mut Vec<u8>) {
        self.is_some().put(o);
        if let Some(v) = self {
            v.put(o);
        }
    }
    fn get(r: &mut R) -> Option<Self> {
        Some(if bool::get(r)? { Some(T::get(r)?) } else { None })
    }
}
impl<T: Save> Save for Vec<T> {
    fn put(&self, o: &mut Vec<u8>) {
        (self.len() as u32).put(o);
        self.iter().for_each(|v| v.put(o));
    }
    fn get(r: &mut R) -> Option<Self> {
        let n = u32::get(r)? as usize;
        // everything takes at least a byte, so a longer list than that is nonsense
        if n > r.b.len() {
            return None;
        }
        (0..n).map(|_| T::get(r)).collect()
    }
}
impl<T: Save, const N: usize> Save for [T; N] {
    fn put(&self, o: &mut Vec<u8>) {
        self.iter().for_each(|v| v.put(o));
    }
    fn get(r: &mut R) -> Option<Self> {
        let v: Option<Vec<T>> = (0..N).map(|_| T::get(r)).collect();
        v?.try_into().ok()
    }
}
macro_rules! tuples {
    ($(($($n:tt $t:ident),*))*) => { $(
        impl<$($t: Save),*> Save for ($($t,)*) {
            fn put(&self, o: &mut Vec<u8>) { $( self.$n.put(o); )* }
            fn get(r: &mut R) -> Option<Self> { Some(($($t::get(r)?,)*)) }
        }
    )* };
}
tuples! {
    (0 A, 1 B)
    (0 A, 1 B, 2 C)
    (0 A, 1 B, 2 C, 3 D)
    (0 A, 1 B, 2 C, 3 D, 4 E)
    (0 A, 1 B, 2 C, 3 D, 4 E, 5 F)
    (0 A, 1 B, 2 C, 3 D, 4 E, 5 F, 6 G)
}
impl Save for HashMap<u32, usize> {
    fn put(&self, o: &mut Vec<u8>) {
        let mut v: Vec<(u32, usize)> = self.iter().map(|(k, v)| (*k, *v)).collect();
        v.sort();
        v.put(o);
    }
    fn get(r: &mut R) -> Option<Self> {
        Some(Vec::<(u32, usize)>::get(r)?.into_iter().collect())
    }
}
save_struct!(Vec2 { x, y });
save_struct!(Rect { x, y, w, h });
save_struct!(Color { r, g, b, a });

/// What the menu says about the saved game.
#[derive(Clone)]
pub struct Meta {
    pub leader: usize,
    pub biome: usize,
    pub t: f32,
    pub cash: f32,
}
save_struct!(Meta { leader, biome, t, cash });

type TutBase = (f32, f32, f32, i32, i32, i32, u32);
/// Things outside `Game` that belong to a play-through.
struct Extra {
    cam: (f32, f32, f32),
    groups: Vec<Vec<u32>>,
    build_lock: bool,
    tut: Option<usize>,
    tut_base: TutBase,
    cmds: u32,
    tips_seen: Vec<&'static str>,
    customs: Vec<Option<Custom>>,
    scars: Vec<(f32, f32, f32, f32)>,
}
save_struct!(Extra { cam, groups, build_lock, tut, tut_base, cmds, tips_seen, customs, scars });

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Slot {
    /// F5 and the pause menu
    Own = 0,
    /// written by the game itself
    Auto = 1,
}
/// What a slot holds, for the menu.
pub type Kept = (Slot, Result<Meta, &'static str>);
/// Seconds of play between two autosaves.
pub const AUTO_EVERY: f32 = 180.0;

fn path(k: Slot) -> PathBuf {
    let own = match std::env::var("LL_SAVE") {
        Ok(p) => p.into(),
        Err(_) => std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_default().join("LabLords3D.save"),
    };
    if k == Slot::Auto { own.with_extension("auto.save") } else { own }
}
fn sum(b: &[u8]) -> u64 {
    b.iter().fold(0xcbf29ce484222325, |h, v| (h ^ *v as u64).wrapping_mul(0x100000001b3))
}
fn pack(m: &Meta, x: &Extra, g: &Game) -> Vec<u8> {
    let mut o = MAGIC.to_vec();
    VERSION.put(&mut o);
    m.put(&mut o);
    x.put(&mut o);
    g.put(&mut o);
    sum(&o).put(&mut o);
    o
}
/// The part of a file after its version, once it is known to be whole and ours.
fn open(b: &[u8]) -> Result<R<'_>, &'static str> {
    const BAD: &str = "The save file is damaged.";
    let (body, tail) = b.split_last_chunk::<8>().ok_or(BAD)?;
    if !body.starts_with(MAGIC) || sum(body) != u64::from_le_bytes(*tail) {
        return Err(BAD);
    }
    let mut r = R { b: &body[MAGIC.len()..] };
    if u32::get(&mut r) != Some(VERSION) {
        return Err("The saved game is from another version of the game.");
    }
    Ok(r)
}
fn unpack(b: &[u8]) -> Result<(Meta, Extra, Game), &'static str> {
    let mut r = open(b)?;
    let all = (|| Some((Meta::get(&mut r)?, Extra::get(&mut r)?, <Game as Save>::get(&mut r)?)))();
    all.filter(|_| r.b.is_empty()).ok_or("The save file is damaged.")
}
/// In the browser the slots are kept by the browser, for this page only.
#[cfg(target_arch = "wasm32")]
fn write(k: Slot, b: &[u8]) -> std::io::Result<()> {
    if web::save(k as u32, b) { Ok(()) } else { Err(std::io::Error::other("the browser would not keep it.")) }
}
#[cfg(target_arch = "wasm32")]
fn read(k: Slot) -> Option<Vec<u8>> {
    web::saved(k as u32)
}
/// When a slot was written, in seconds; only to tell which is newer.
#[cfg(target_arch = "wasm32")]
fn when(k: Slot) -> f64 {
    web::saved_when(k as u32)
}
#[cfg(not(target_arch = "wasm32"))]
fn when(k: Slot) -> f64 {
    let t = std::fs::metadata(path(k)).and_then(|m| m.modified()).ok();
    t.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0.0, |d| d.as_secs_f64())
}
#[cfg(not(target_arch = "wasm32"))]
fn read(k: Slot) -> Option<Vec<u8>> {
    std::fs::read(path(k)).ok()
}
/// Write beside the old file first, so a crash or a full disk can not ruin the slot.
#[cfg(not(target_arch = "wasm32"))]
fn write(k: Slot, b: &[u8]) -> std::io::Result<()> {
    write_to(&path(k), b)
}
#[cfg(not(target_arch = "wasm32"))]
fn write_to(p: &std::path::Path, b: &[u8]) -> std::io::Result<()> {
    let new = p.with_extension("save-new");
    {
        let mut f = std::fs::File::create(&new)?;
        std::io::Write::write_all(&mut f, b)?;
        f.sync_all()?;
    }
    std::fs::rename(&new, p)
}
/// The saved games for the menu, the newest first: what each is, or what is wrong with it.
pub fn peek_all() -> Vec<Kept> {
    let mut v: Vec<Kept> = [Slot::Own, Slot::Auto].into_iter().filter_map(|k| Some((k, peek(k)?))).collect();
    if v.len() == 2 && when(Slot::Auto) > when(Slot::Own) {
        v.swap(0, 1);
    }
    v
}
fn peek(k: Slot) -> Option<Result<Meta, &'static str>> {
    let b = read(k)?;
    Some(open(&b).and_then(|mut r| Meta::get(&mut r).ok_or("The save file is damaged.")))
}

/// An autosave on its way to the disk.
#[cfg(not(target_arch = "wasm32"))]
pub type Writing = std::thread::JoinHandle<std::io::Result<()>>;
/// (the browser has no threads, and keeps it at once)
#[cfg(target_arch = "wasm32")]
pub type Writing = std::io::Result<()>;

impl App {
    /// The game going on, as the bytes of a file.
    fn packed(&self) -> Option<Vec<u8>> {
        let g = self.g.as_ref().filter(|g| g.over == 0)?;
        let x = Extra {
            cam: (self.cx, self.cy, self.z),
            groups: self.groups.clone(),
            build_lock: self.build_lock,
            tut: self.tut,
            tut_base: self.tut_base,
            cmds: self.cmds,
            tips_seen: self.tips_seen.clone(),
            customs: (0..NCUST).map(custom).collect(),
            scars: SCARS.lock().map(|s| s.clone()).unwrap_or_default(),
        };
        let m = Meta { leader: leader(), biome: biome(), t: g.t, cash: g.cash[0] };
        Some(pack(&m, &x, g))
    }
    /// Save by itself now and then, in a slot of its own. Call it every frame in which the game runs.
    pub fn autosave(&mut self) {
        self.autosave_after(AUTO_EVERY);
    }
    /// The same, if the last one is at least this many seconds old.
    pub fn autosave_after(&mut self, every: f32) {
        self.autosave_done(false);
        let Some(g) = self.g.as_ref() else { return };
        if g.t - self.hud.auto_t < every || self.hud.auto_job.is_some() {
            return;
        }
        // not a game that is all but lost: the one kept before it is worth more
        if g.ents.iter().any(|e| e.f == 0 && e.is(BT::Hq) && e.hp < e.mhp * 0.4) {
            return;
        }
        let t = g.t;
        let Some(b) = self.packed() else { return };
        self.hud.auto_t = t;
        // (a slow disk must not hold up the game)
        #[cfg(not(target_arch = "wasm32"))]
        {
            let p = path(Slot::Auto);
            self.hud.auto_job = Some(std::thread::spawn(move || write_to(&p, &b)));
        }
        #[cfg(target_arch = "wasm32")]
        {
            self.hud.auto_job = Some(write(Slot::Auto, &b));
        }
    }
    /// Has the autosave been written? With `wait`, let it finish first.
    pub fn autosave_done(&mut self, wait: bool) {
        #[cfg(not(target_arch = "wasm32"))]
        if !wait && self.hud.auto_job.as_ref().is_some_and(|j| !j.is_finished()) {
            return;
        }
        let Some(j) = self.hud.auto_job.take() else { return };
        #[cfg(not(target_arch = "wasm32"))]
        let j = j.join().unwrap_or_else(|_| Err(std::io::Error::other("it stopped halfway.")));
        #[cfg(target_arch = "wasm32")]
        let _ = wait;
        self.hud.slots = None;
        if let Some(g) = &mut self.g {
            match j {
                Ok(()) => g.toast("Autosaved.", false),
                Err(e) => g.toast(&format!("Could not autosave: {e}"), true),
            }
        }
    }
    /// Save over the player's own slot.
    pub fn save_game(&mut self) {
        let Some(b) = self.packed() else { return };
        let done = write(Slot::Own, &b);
        let g = self.g.as_mut().unwrap();
        match done {
            Ok(()) => {
                self.hud.saved = Some(g.t);
                self.hud.slots = None;
                g.toast("Game saved. Continue it from the menu.", false);
                g.sfx(Sfx::Done);
            }
            Err(e) => {
                g.toast(&format!("Could not save: {e}"), true);
                g.sfx(Sfx::Err);
            }
        }
    }
    /// Go on with a saved game. One that can not be opened is marked so in the menu.
    pub fn load_slot(&mut self, k: Slot) {
        if let Err(e) = self.load_game(k)
            && let Some(s) = self.hud.slots.iter_mut().flatten().find(|s| s.0 == k)
        {
            s.1 = Err(e);
        }
    }
    pub fn load_game(&mut self, k: Slot) -> Result<(), &'static str> {
        self.autosave_done(true);
        let b = read(k).ok_or("The save file could not be opened.")?;
        let (m, x, mut g) = unpack(&b)?;
        set_leader(m.leader);
        set_biome(m.biome);
        self.start_game(g.diff);
        for (k, c) in x.customs.iter().enumerate() {
            set_custom(k, *c);
        }
        if let Ok(mut s) = SCARS.lock() {
            *s = x.scars;
        }
        self.voice.stop();
        // (games saved while there still was a fog of war)
        g.compute_fog();
        self.hud.saved = (k == Slot::Own).then_some(g.t);
        self.hud.auto_t = g.t;
        self.g = Some(g);
        (self.cx, self.cy, self.z) = x.cam;
        self.groups = x.groups;
        self.groups.resize(10, vec![]);
        self.build_lock = x.build_lock;
        self.tut = x.tut;
        self.tut_base = x.tut_base;
        self.tut_age = 0.0;
        self.tut_done_t = -1.0;
        self.cmds = x.cmds;
        self.tips_seen = x.tips_seen;
        self.scene.clear();
        // straight into a paused game would hide the city, so just say where we are
        self.g.as_mut().unwrap().toast("Welcome back, boss.", false);
        Ok(())
    }
    /// LL_SAVETEST: long games in every world survive a save, play on exactly as they would have, and broken files
    /// are turned down.
    pub fn save_check(&mut self) -> Result<(), String> {
        let file = std::env::temp_dir().join(format!("lablords-test-{}.save", std::process::id()));
        // (only the test runs now: no other thread reads the environment)
        unsafe { std::env::set_var("LL_SAVE", &file) };
        let bytes = |g: &Game| {
            let mut o = vec![];
            g.put(&mut o);
            o
        };
        for b in 0..BIOMES.len() {
            set_biome(b);
            set_leader(b + 1);
            self.hud.diff = b % 3;
            self.start_game([Diff::Easy, Diff::Normal, Diff::Hard][b % 3]);
            let g = self.g.as_mut().unwrap();
            g.cash[0] = 60_000.0;
            for k in 0..600 * 30 {
                g.step(1.0 / 30.0);
                if k % 8 == 0 && g.over == 0 {
                    g.fuzz_action();
                }
                g.toasts.clear();
                if g.over != 0 {
                    break;
                }
            }
            if g.over != 0 {
                return Err(format!("the test game in world {b} ended early"));
            }
            set_custom(3, Some(Custom { name: "Test Halo Tabs", a: 1, b: 2, cut: 1, fin: 2, mult: 1.5, speed: 0.7, color: GOLD }));
            (self.cx, self.cy, self.z) = (3210.0, 4321.0, 1.4);
            self.groups[4] = vec![5, 6, 7];
            self.tut = Some(3);
            self.save_game();
            if self.hud.saved.is_none() || !file.exists() {
                return Err("nothing was saved".into());
            }
            let mut old = self.g.take().unwrap();
            // (the note that it was saved came after)
            old.toasts.clear();
            old.sounds.clear();
            // spoil everything a load has to put back
            set_biome((b + 1) % BIOMES.len());
            set_leader(0);
            self.start_game(Diff::Hard);
            self.groups = vec![vec![]; 10];
            self.tut = None;
            // (from the game over screen, too)
            self.g.as_mut().unwrap().over = 2;
            self.state = State::End;
            self.load_game(Slot::Own)?;
            if self.state != State::Play || self.g.as_ref().unwrap().over != 0 {
                return Err("still on the game over screen".into());
            }
            let g = self.g.as_mut().unwrap();
            g.toasts.clear();
            g.sounds.clear();
            if biome() != b || leader() != b + 1 || (self.cx, self.cy, self.z) != (3210.0, 4321.0, 1.4) || self.groups[4] != [5, 6, 7] || self.tut != Some(3) || custom(3).is_none_or(|c| c.name != "Test Halo Tabs") {
                return Err(format!("world {b}: the leader, world, camera, groups, tutorial or variants did not come back"));
            }
            let n = bytes(g).len();
            if bytes(g) != bytes(&old) {
                return Err(format!("world {b}: the loaded game differs from the saved one"));
            }
            // both play on for two minutes with the same dice
            for g in [&mut old, g] {
                macroquad::rand::srand(77);
                for _ in 0..120 * 30 {
                    g.step(1.0 / 30.0);
                }
            }
            println!("world {b}: {} buildings and crew, {} people, {} KB, then t={:.0} cash {:.0} and {:.0}", old.ents.len(), old.folk.people.len(), n / 1024, g.t, old.cash[0], g.cash[0]);
            if bytes(g) != bytes(&old) {
                return Err(format!("world {b}: the loaded game played on differently"));
            }
        }
        // broken files
        let good = std::fs::read(&file).map_err(|e| e.to_string())?;
        let mut tried = 0;
        for k in 0..400 {
            let at = good.len() * k / 400;
            let mut flip = good.clone();
            flip[at] ^= 0x41;
            // a cut-off or altered file, and one whose checksum was made to fit
            let mut cut = good[..at].to_vec();
            let s = sum(&cut);
            if unpack(&good[..at]).is_ok() || unpack(&flip).is_ok() {
                return Err(format!("a broken file was accepted ({at})"));
            }
            s.put(&mut cut);
            if unpack(&cut).is_ok() {
                return Err(format!("half a file was accepted ({at})"));
            }
            tried += 3;
        }
        println!("{tried} broken files turned down");
        std::fs::write(&file, b"nonsense").map_err(|e| e.to_string())?;
        if !matches!(peek(Slot::Own), Some(Err(_))) || self.load_game(Slot::Own).is_ok() {
            return Err("nonsense was accepted".into());
        }
        std::fs::remove_file(&file).map_err(|e| e.to_string())?;
        if !peek_all().is_empty() {
            return Err("there should be no saved game now".into());
        }
        self.auto_check()
    }
    /// The autosave: comes on time, keeps to its own slot, loads as it was, and is offered in the right order.
    fn auto_check(&mut self) -> Result<(), String> {
        let (own, auto) = (path(Slot::Own), path(Slot::Auto));
        let get = |p: &PathBuf| std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()));
        let order = || peek_all().iter().map(|s| (s.0, s.1.is_ok())).collect::<Vec<_>>();
        self.start_game(Diff::Easy);
        let run = |app: &mut App, secs: f32| {
            for _ in 0..(secs * 30.0) as i32 {
                app.g.as_mut().unwrap().step(1.0 / 30.0);
                app.autosave();
            }
        };
        run(self, AUTO_EVERY - 5.0);
        self.autosave_done(true);
        if auto.exists() {
            return Err("the first autosave came too early".into());
        }
        self.save_game();
        let mine = get(&own)?;
        std::thread::sleep(std::time::Duration::from_millis(30));
        run(self, 10.0);
        self.autosave_done(true);
        let first = get(&auto)?;
        if get(&own)? != mine {
            return Err("the autosave changed the player's own save".into());
        }
        if order() != [(Slot::Auto, true), (Slot::Own, true)] {
            return Err(format!("the newer autosave should come first: {:?}", order()));
        }
        let (_, _, g) = unpack(&first)?;
        let at = g.t;
        if !(AUTO_EVERY..AUTO_EVERY + 1.0).contains(&at) {
            return Err(format!("the first autosave came at {at:.1} s"));
        }
        self.load_game(Slot::Auto)?;
        if self.g.as_ref().unwrap().t != at || self.hud.saved.is_some() {
            return Err("the autosave did not load as it was".into());
        }
        // a Compound about to fall is not kept, and neither is a lost game
        let hq = |app: &mut App, part: f32| {
            let h = app.g.as_mut().unwrap().ents.iter_mut().find(|e| e.f == 0 && e.is(BT::Hq)).unwrap();
            h.hp = h.mhp * part;
        };
        self.hud.auto_t = at - AUTO_EVERY;
        hq(self, 0.2);
        self.autosave();
        hq(self, 1.0);
        self.g.as_mut().unwrap().over = 2;
        self.autosave();
        self.autosave_done(true);
        if get(&auto)? != first {
            return Err("a lost game was autosaved".into());
        }
        self.g.as_mut().unwrap().over = 0;
        std::thread::sleep(std::time::Duration::from_millis(30));
        self.save_game();
        if get(&auto)? != first || order() != [(Slot::Own, true), (Slot::Auto, true)] {
            return Err("saving by hand touched the autosave, or is not offered first".into());
        }
        // one broken file leaves the other alone
        std::fs::write(&own, b"nonsense").map_err(|e| e.to_string())?;
        self.hud.slots = Some(peek_all());
        if order() != [(Slot::Own, false), (Slot::Auto, true)] || self.load_game(Slot::Auto).is_err() {
            return Err("a broken save got in the way of the autosave".into());
        }
        for p in [&own, &auto] {
            std::fs::remove_file(p).map_err(|e| e.to_string())?;
        }
        println!("autosave ok, the first at {at:.1} s");
        Ok(())
    }
}

/// LL_TAKEOVER: every way to get rid of a gang leaves you in the game, and the last one wins it.
/// With LL_SAVE set it plays on from that saved game instead of a new one.
pub fn takeover_check() -> Result<(), String> {
    let file = if std::env::var("LL_SAVE").is_ok() { Some(std::fs::read(path(Slot::Own)).map_err(|e| e.to_string())?) } else { None };
    for way in 0..4 {
        let mut g = match &file {
            Some(b) => {
                let (m, x, g) = unpack(b)?;
                set_leader(m.leader);
                set_biome(m.biome);
                for (k, c) in x.customs.iter().enumerate() {
                    set_custom(k, *c);
                }
                if way == 0 {
                    println!("saved game: leader {}, world {}, {:?}, t={:.0}, cash {:.0}, rep {}, Compound level {}, over {}", LEADERS[m.leader].kind, BIOMES[m.biome].name, g.diff, g.t, g.cash[0], g.rep, g.hq_lvl(0), g.over);
                    for f in 1..NG {
                        println!("  {}: alive {}, ally {}, attitude {:.0}, buildings {}, crew {}, takeover {:?}", fname(f), g.alive[f], g.ally[0][f], g.att[f], g.ents.iter().filter(|e| e.f == f && e.is_b()).count(), g.ents.iter().filter(|e| e.f == f && !e.is_b()).count(), g.merge_cost(f));
                    }
                    println!("  you: {} buildings, {} crew", g.ents.iter().filter(|e| e.f == 0 && e.is_b()).count(), g.ents.iter().filter(|e| e.f == 0 && !e.is_b()).count());
                }
                g
            }
            None => {
                let mut g = Game::new(Diff::Normal);
                for _ in 0..180 * 30 {
                    g.step(1.0 / 30.0);
                }
                g
            }
        };
        let gangs: Vec<usize> = (1..NG).filter(|&f| g.alive[f]).collect();
        for (i, &f) in gangs.iter().enumerate() {
            let own = |g: &Game| g.ents.iter().filter(|e| e.f == 0).count();
            let theirs = g.ents.iter().filter(|e| e.f == f).count();
            // (room for it: enough crew and money, and nobody else interfering)
            for _ in 0..30 {
                g.add_u(UT::Thug, 0, HOMES[0].0, HOMES[0].1 - 150.0);
            }
            g.cash[0] = 9.0e6;
            let before = own(&g);
            let kind = if way == 3 { i % 3 } else { way };
            match kind {
                0 => {
                    g.set_ally(0, f, true);
                    g.att[f] = 100.0;
                    if !g.merge(f) {
                        return Err(format!("{} would not be taken over", fname(f)));
                    }
                    if own(&g) != before + theirs {
                        return Err(format!("{}: {} of theirs joined, not {theirs}", fname(f), own(&g) - before));
                    }
                }
                1 => {
                    g.set_ally(0, f, false);
                    g.v8.rcd[f] = 0.0;
                    for _ in 0..200 {
                        g.add_u(UT::Enforcer, 0, HOMES[0].0, HOMES[0].1 - 150.0);
                    }
                    if !g.rival_act(f, 5) {
                        return Err(format!("{} got no ultimatum: {:?}", fname(f), g.rival_ok(f, 5)));
                    }
                }
                _ => {
                    g.set_ally(0, f, false);
                    if let Some(h) = g.ents.iter_mut().find(|e| e.f == f && e.is(BT::Hq)) {
                        h.hp = 0.0;
                        h.killer = Some(0);
                    }
                }
            }
            for _ in 0..5 * 30 {
                g.step(1.0 / 30.0);
            }
            let hqs = g.ents.iter().filter(|e| e.f == 0 && e.is(BT::Hq)).count();
            let last = i + 1 == gangs.len();
            if g.over == 2 || !g.alive[0] || hqs != 1 || g.alive[f] || g.ents.iter().any(|e| e.f == f) {
                return Err(format!("taking over {} (way {kind}) went wrong: over {}, Compounds {hqs}, they are alive: {}", fname(f), g.over, g.alive[f]));
            }
            g.v8.cines.clear();
            g.step(1.0 / 30.0);
            if (g.over == 1) != last {
                return Err(format!("after {} gangs the game says over = {}", i + 1, g.over));
            }
        }
        println!("way {way}: {} gangs gone, still standing, won at the end", gangs.len());
    }
    Ok(())
}
