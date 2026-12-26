//! Discord Rich Presence (Windows only): shows the city, the act and how it is going on the player's Discord profile.
//!
//! It talks to the Discord program on this PC through its local pipe, so it needs no other crate and no SDK. All of that
//! happens on a thread of its own. Without an APP_ID nothing starts at all; without Discord the thread looks for it now
//! and then and says nothing.
use super::*;
use std::fs::File;
use std::io::{Error, ErrorKind, Read, Result, Write};
use std::os::windows::io::AsRawHandle;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// The game's Application ID (only digits) from https://discord.com/developers/applications. Discord shows the name that
/// application has there. Empty: no presence.
const APP_ID: &str = "1586204009226707008";

/// Discord takes 5 changes in 20 seconds.
const PAUSE: Duration = Duration::from_secs(4);
/// How often to look for Discord while it is not running.
const RETRY: Duration = Duration::from_secs(15);

// what a message on the pipe is
const HELLO: u32 = 0;
const FRAME: u32 = 1;
const CLOSE: u32 = 2;
const PING: u32 = 3;
const PONG: u32 = 4;

/// The two lines on the profile. The second may be empty.
#[derive(Clone, PartialEq)]
struct Lines(String, String);

enum Msg {
    Show(Lines),
    Quit,
}

pub struct Presence {
    tx: Sender<Msg>,
    gone: Receiver<()>,
    last: Option<Lines>,
    next: f32,
}

/// None without a usable APP_ID.
pub fn start() -> Option<Presence> {
    if APP_ID.is_empty() || !APP_ID.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let since = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
    let (tx, rx) = channel();
    let (bye, gone) = channel();
    std::thread::Builder::new()
        .name("discord".into())
        .spawn(move || {
            run(since, &rx);
            let _ = bye.send(());
        })
        .ok()?;
    Some(Presence { tx, gone, last: None, next: 0.0 })
}

impl Presence {
    /// Every frame. Looks at the game once a second and passes on what changed.
    pub fn tick(&mut self, app: &App) {
        if app.t < self.next {
            return;
        }
        self.next = app.t + 1.0;
        let now = lines(app);
        if self.last.as_ref() != Some(&now) {
            let _ = self.tx.send(Msg::Show(now.clone()));
            self.last = Some(now);
        }
    }
    /// Take it off the profile. Never holds the exit up for long: Discord also drops it when the game is gone.
    pub fn finish(self) {
        let _ = self.tx.send(Msg::Quit);
        let _ = self.gone.recv_timeout(Duration::from_millis(400));
    }
}

fn lines(app: &App) -> Lines {
    let Some(g) = app.g.as_ref().filter(|_| app.state != State::Menu) else {
        return Lines("In the menu".into(), String::new());
    };
    let act = g.v9.act.min(ACTS.len() - 1);
    let how = match g.over {
        1 => "Took the whole city".to_string(),
        0 if app.paused => "Paused".to_string(),
        0 => match g.raid_on_me() {
            Some(f) => format!("Raided by {}", fname(f)),
            None => format!("{}, Compound level {}", ldr().short, g.hq_lvl(0)),
        },
        _ => "Lost the Compound".to_string(),
    };
    Lines(format!("{}, Act {}: {}", BIOMES[biome()].name, act + 1, ACTS[act].name), how)
}

// ---------- the thread ----------
fn run(since: u64, rx: &Receiver<Msg>) {
    let mut pipe: Option<File> = None;
    let mut want: Option<Lines> = None;
    let mut shown = false;
    let mut nonce = 0;
    let (mut look, mut send) = (Instant::now(), Instant::now());
    loop {
        match rx.recv_timeout(Duration::from_millis(500)) {
            Ok(Msg::Show(l)) => (want, shown) = (Some(l), false),
            Err(RecvTimeoutError::Timeout) => {}
            Ok(Msg::Quit) | Err(RecvTimeoutError::Disconnected) => {
                if let Some(p) = &mut pipe {
                    let _ = clear(p, nonce + 1);
                }
                return;
            }
        }
        let now = Instant::now();
        if pipe.is_none() && now >= look {
            pipe = connect();
            shown = false;
            look = Instant::now() + RETRY;
        }
        let (Some(p), Some(l)) = (&mut pipe, &want) else { continue };
        let mut talk = || -> Result<()> {
            while hear(p)?.is_some() {}
            if !shown && now >= send {
                nonce += 1;
                say(p, FRAME, &activity(l, since, nonce))?;
                (shown, send) = (true, now + PAUSE);
            }
            Ok(())
        };
        if talk().is_err() {
            // Discord was closed, or did not want us
            pipe = None;
        }
    }
}

/// Discord listens on the first free one of ten pipes.
fn connect() -> Option<File> {
    for n in 0..10 {
        let Ok(mut p) = File::options().read(true).write(true).open(format!(r"\\.\pipe\discord-ipc-{n}")) else { continue };
        if say(&mut p, HELLO, &format!(r#"{{"v":1,"client_id":"{APP_ID}"}}"#)).is_ok() && answer(&mut p, 3000) {
            return Some(p);
        }
    }
    None
}

/// Wait for a reply, but not forever.
fn answer(p: &mut File, ms: u64) -> bool {
    let end = Instant::now() + Duration::from_millis(ms);
    while Instant::now() < end {
        match hear(p) {
            Ok(Some(FRAME)) => return true,
            Ok(Some(_)) => {}
            Ok(None) => std::thread::sleep(Duration::from_millis(20)),
            Err(_) => return false,
        }
    }
    false
}

fn clear(p: &mut File, nonce: u32) -> Result<()> {
    while hear(p)?.is_some() {}
    // (no activity in it means none on the profile)
    say(p, FRAME, &format!(r#"{{"cmd":"SET_ACTIVITY","args":{{"pid":{}}},"nonce":"{nonce}"}}"#, std::process::id()))?;
    answer(p, 200);
    Ok(())
}

fn activity(l: &Lines, since: u64, nonce: u32) -> String {
    let second = if l.1.is_empty() { String::new() } else { format!(r#""state":{},"#, quoted(&l.1)) };
    format!(r#"{{"cmd":"SET_ACTIVITY","args":{{"pid":{},"activity":{{"details":{},{second}"timestamps":{{"start":{since}}}}}}},"nonce":"{nonce}"}}"#, std::process::id(), quoted(&l.0))
}

/// Text as JSON.
fn quoted(s: &str) -> String {
    let mut o = String::from("\"");
    for ch in s.chars().filter(|c| !c.is_control()) {
        if ch == '"' || ch == '\\' {
            o.push('\\');
        }
        o.push(ch);
    }
    o + "\""
}

/// What it is and its length, then the JSON, in one write (Discord wants it whole).
fn say(p: &mut File, op: u32, json: &str) -> Result<()> {
    let mut b = op.to_le_bytes().to_vec();
    b.extend((json.len() as u32).to_le_bytes());
    b.extend(json.as_bytes());
    p.write_all(&b)
}

/// Take one message off the pipe if there is one, without waiting for it, and say what it was. Pings are answered here.
fn hear(p: &mut File) -> Result<Option<u32>> {
    if waiting(p)? < 8 {
        return Ok(None);
    }
    let mut head = [0; 8];
    p.read_exact(&mut head)?;
    let [a, b, c, d, e, f, g, h] = head;
    let (op, len) = (u32::from_le_bytes([a, b, c, d]), u32::from_le_bytes([e, f, g, h]));
    if op == CLOSE || len > 1 << 20 {
        return Err(Error::from(ErrorKind::ConnectionAborted));
    }
    let mut body = vec![0; len as usize];
    p.read_exact(&mut body)?;
    if op == PING {
        say(p, PONG, &String::from_utf8_lossy(&body))?;
    }
    Ok(Some(op))
}

/// Bytes ready to be read.
fn waiting(p: &File) -> Result<u32> {
    use std::ffi::c_void;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn PeekNamedPipe(h: *mut c_void, buf: *mut c_void, size: u32, read: *mut u32, avail: *mut u32, left: *mut u32) -> i32;
    }
    let mut n = 0;
    let null = std::ptr::null_mut();
    if unsafe { PeekNamedPipe(p.as_raw_handle(), std::ptr::null_mut(), 0, null, &mut n, null) } == 0 {
        return Err(Error::last_os_error());
    }
    Ok(n)
}
