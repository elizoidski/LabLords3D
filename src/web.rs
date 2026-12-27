//! The browser version's own parts: the saved game, the voices and what the page knows about the pointer.
//! The other half is web/lablords.js. Nothing in here is built into the Windows game.

#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn ll_shown();
    fn ll_save(slot: u32, p: *const u8, n: usize) -> bool;
    fn ll_saved_len(slot: u32) -> i32;
    fn ll_saved_get(p: *mut u8);
    fn ll_saved_when(slot: u32) -> f64;
    fn ll_voice_play(p: *const u8, n: usize, vol: f32);
    fn ll_voice_stop();
    fn ll_voice_waiting() -> bool;
    fn ll_pointer_in() -> bool;
    fn ll_full_screen() -> bool;
    fn ll_playing(on: bool);
    fn ll_graphics() -> i32;
    fn ll_keep_graphics(n: i32);
    fn ll_display_len() -> i32;
    fn ll_display_get(p: *mut u8);
    fn ll_keep_display(p: *const u8, n: usize);
}

/// The game has drawn something, so the page's loading screen can go.
pub fn shown() {
    unsafe { ll_shown() }
}
/// Keep a saved game in this browser (slot 0 is the player's own, 1 the autosave). False when the browser will not (private window, no room).
pub fn save(slot: u32, b: &[u8]) -> bool {
    unsafe { ll_save(slot, b.as_ptr(), b.len()) }
}
pub fn saved(slot: u32) -> Option<Vec<u8>> {
    let n = usize::try_from(unsafe { ll_saved_len(slot) }).ok()?;
    let mut b = vec![0; n];
    unsafe { ll_saved_get(b.as_mut_ptr()) };
    Some(b)
}
/// When that was, in seconds. 0 when nobody knows.
pub fn saved_when(slot: u32) -> f64 {
    unsafe { ll_saved_when(slot) }
}
/// Play a recording by its file name, instead of the one before it.
pub fn voice(file: &str, vol: f32) {
    unsafe { ll_voice_play(file.as_ptr(), file.len(), vol) }
}
pub fn voice_stop() {
    unsafe { ll_voice_stop() }
}
/// Is the recording still on its way here?
pub fn voice_waiting() -> bool {
    unsafe { ll_voice_waiting() }
}
/// Is the pointer over the page, and the page the active one?
pub fn pointer_in() -> bool {
    unsafe { ll_pointer_in() }
}
pub fn full_screen() -> bool {
    unsafe { ll_full_screen() }
}
/// The graphics level chosen in this browser before.
pub fn graphics() -> Option<u8> {
    u8::try_from(unsafe { ll_graphics() }).ok()
}
pub fn keep_graphics(n: u8) {
    unsafe { ll_keep_graphics(n as i32) }
}
/// The display settings kept in this browser.
pub fn display() -> Option<String> {
    let n = usize::try_from(unsafe { ll_display_len() }).ok()?;
    let mut b = vec![0; n];
    unsafe { ll_display_get(b.as_mut_ptr()) };
    String::from_utf8(b).ok()
}
pub fn keep_display(s: &str) {
    unsafe { ll_keep_display(s.as_ptr(), s.len()) }
}
/// Tell the page if a game is going on, so that it asks before it is closed.
pub fn playing(on: bool) {
    unsafe { ll_playing(on) }
}
