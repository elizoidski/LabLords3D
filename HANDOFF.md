# v3 notes (23 December 2026): read this before the older notes below

Where this section and the older notes disagree, this section is right.

| File | What it does |
|---|---|
| `areas.rs` | The plan of the world: areas, river, hills, ponds, roads, where you can build. `areas::check` runs with `LL_TOUR` |
| `land.rs`, `animals.rs` | Draws the countryside and its wildlife |
| `town.rs`, `city.rs`, `kit.rs`, `landmarks.rs`, `more.rs` | The city. `town::kind` is the single plan of what stands on a block |
| `folk.rs`, `folkui.rs` | The people, their deals, the talk card and the Clients tab |
| `weather.rs` | The weather. `life.rs` has the traffic, which follows the real roads |
| `theme.rs`, `hud.rs` | The look of the interface and the main screen |

- `Game::gen_offer` (folk.rs) decides who asks for a deal: mostly clients, sometimes a gang boss (`Game::boss_of`). The boss haggle
  lines are recorded, so keep bosses on the board: `LL_VOICES=1` checks the recordings and `LL_FOLK=1` checks that bosses turn up.
  People you meet in the street have text only, no recordings.
- `App::covered` says when a window hides dialogue boxes. Add any new full-screen window to it.
- Saving (`save.rs`): two slots next to the exe, `LabLords3D.save` (F5) and `LabLords3D.auto.save` (`App::autosave`, every `AUTO_EVERY` seconds of play,
  written on a thread; skipped while the Compound is below 40% health). Neither writes over the other. The `save_struct!` / `save_enum!` lists at the end of each file must name every
  field (it does not compile otherwise). Raise `VERSION` in `save.rs` when a saved struct or enum changes. `LL_SAVETEST=1` checks that
  a loaded game plays on exactly like the saved one in all four worlds.
- New tests: `LL_TOUR="map"` or `"bx,by,zoom,tilt,name;..."` (with `LL_TEST=1`, `LL_SHOT`, and `LL_TOD`, `LL_WX`, `LL_BIOME`), `LL_FOLK=1`,
  `LL_UI=1` (with `LL_TEST=1 LL_BIZ=1`), `LL_W` / `LL_H` for the window size.
- 24 December fixes: taking over an allied gang no longer ends the game (`Game::merge` removes their Compound before the rest changes
  hands, because `deaths()` treats any dead Compound of faction 0 as a loss), the menu no longer crashes after five minutes, and the
  game over screen has "Load my last save".
- Tests for those: `LL_TAKEOVER=1` gets rid of every gang in every way (add `LL_SAVE=<file>` to start from a copy of a saved game), and
  `LL_IDLE=1` with `LL_SAVE=<file>` checks the menu and the load button.
- `release.ps1` builds the exe for sharing, without folder names from the PC it was built on.
- Publishing: the owner asked on 24 December that every finished update also goes to GitHub, https://github.com/elizoidski/LabLords3D
  (public, called "Lab Lords 3D", with no "v3" in the name). Once an update is built and tested:
  1. Build with `release.ps1`.
  2. Copy the changed files from `src` and `assets`, and this file, into the `github-upload` folder (the git checkout, beside the v3
     folder). Do not copy the whole folder: its README, `.gitignore`, font license and `vendor` differ on purpose.
  3. Search the files to be pushed and the exe for saves, keys, private notes, personal email addresses, the Windows username and
     folder paths. Stop if anything turns up.
  4. Look at the live repository and latest release first, since the owner also edits them on the website. Commit with the GitHub
     noreply address and push. Never force-push.
  5. Make a new release with the next version number and the exe attached as `LabLords3D.exe`. Leave the older releases up.
- Known: the police shakedown convoy cannot reach 19 far blocks on the map's edge, so no convoy comes there. A few walkers can stand in
  shallow water. Some trees stand in crop fields.
- **Browser version** (24 December): https://elizoidski.github.io/LabLords3D/, the same source built for `wasm32-unknown-unknown`. `web/build.ps1`
  writes the whole site to `target\web`. `src/web.rs` and `web/lablords.js` are the two halves of what only the browser needs: the save (the
  browser's local storage, same format as the file), the voices (fetched one at a time from `voices/`, not built in), pointer and keys.
  `web/gl.js` and `web/audio.js` come from miniquad and quad-snd: replace them when those crates change version.
  - `WEB` (main.rs) is true there. No threads, files, environment variables or `Instant` in game code that runs there: it has none of them.
  - In `voices.rs`, `CLIPS[i].3` is the recording on Windows, but only its size and path in the browser (see the macro in main.rs).
  - To try it, serve `target\web` from any local web server (opening index.html as a file does not work).
  - The site is the `gh-pages` branch, which holds only the built files. After every update, with `main` pushed, from the git checkout:
    `web\build.ps1`, then `git worktree add target\pages gh-pages` (once), `robocopy target\web target\pages /MIR /XF .git`, scan it as in step 3
    of Publishing, commit in `target\pages` and `git push origin gh-pages`. GitHub shows it a minute or two later.
- **Discord** (25 December, `src/presence.rs`, Windows only): shows the city, the act, the leader and the time played on the player's Discord
  profile, through Discord's local pipe, with no extra crate. `APP_ID` at the top of that file is the one setting: the Application ID
  from https://discord.com/developers/applications. While it is empty nothing starts. The test modes never use it. With an ID set, closing
  the window goes through the main loop (`prevent_quit`), so the presence is cleared first.
- **Display settings** (26 December, `src/display.rs`): `Display` is what the player chose, kept in `LabLords3D.display` next to the exe (local storage in
  the browser). With a resolution of its own, the *whole* frame is drawn into an off-screen picture of that size and then shown in the window
  (`set_picture_size` in the engine's `window.rs`), so the monitor never changes mode. `screen_width`, the mouse, the touch points and
  `get_screen_data` all speak in that picture's size. Draw to "the screen" with `begin_screen_pass`, never with miniquad's `begin_default_pass`, or it
  misses the picture. The sharpness of the 3D scene (`scene_size`) and its smoothing (`samples`) are separate.
  - `mod win` is the full screen for Windows: a borderless window on the monitor the game is on. "Compatible full screen" makes it one line taller than the
    monitor, which keeps graphics drivers from switching to exclusive full screen. The process is now aware of display scaling per monitor.
  - The reported artifacts in full screen were never seen here. These are the likely causes that were found and removed: the scaled-up
    picture on displays with scaling, 16-bit depth without smoothing, the screen texture blended with what was under it, and a text atlas that was
    deleted while the frame still used it.
  - `LL_RES=1` (with `LL_TEST=1 LL_SHOT`) goes through a list of settings and compares pictures; `LL_DISPLAY="resolution=1280x720;smooth=0"` starts with settings.
- **Movement** (26 December, `blocky.rs`): `figure` takes a `Pose` with a `Step` (where in the stride) and returns the hands and the upper body; `act` holds the
  pastimes. `LL_MOVES=1` writes every movement as a sheet of steps. `game::FALLEN` (who just went down) is looks only and not saved.
- **Extras** (26 December, `quirks.rs`): the cat, the fireworks and the visitor. `LL_QUIRKS=1` takes their pictures in the real world.
- **Phones and tablets** (27 December, `src/touch.rs`, `src/phone.rs`, and the phone parts of `web/lablords.js`): `touch::on()` says if the game is played with
  fingers. It is on when the device's main pointer is a finger, or by the player's choice (Display and touch). The computer's layout does not change with it off.
  - `touch.rs` turns fingers into what the interface already knows (`ui.mouse`, `ui.pressed`) and handles the map: `tap_world`, `long_press`, `handle_touch`.
    `App::sheet` and `strip` draw something as if it had a screen of its own (`window::Layer` in the vendored macroquad), scaled and scrolling under a finger.
    `roomy` does that for a whole window that is too big for a phone.
  - Everything that a finger can press has to lie under a `tch.covers(rect)` in the same frame, or the tap goes to the map.
  - `phone.rs` has the layouts: `draw_phone` instead of the computer's bars, and `phone_menu`, `phone_pause`, `phone_map`, `phone_empire`, `phone_help`,
    `phone_display`. A new key or button on the computer needs a place there too: the list in `phone_more` is the easy one.
  - `touch::words` rewrites texts for someone without a keyboard (key names go away, clicks become taps). Add odd ones to `SAY`.
  - Sizes: a screen of about 740 x 350 units at least, `touch::safe()` for the notch. `measure_screen` picks the size of a unit.
  - The page turns the canvas by CSS when a phone is held upright (`lay` in lablords.js), draws at no more than 2 pixels per point, asks for full screen, keeps
    the screen awake, and gives the game one last frame when it goes out of sight, in which it saves (`web::leaving`).
  - `display::ease` makes the 3D picture smaller when a phone is slow, and takes Ultra Low in the end if the player never picked a level.
  - Tests: `LL_TOUCH=1` plays with fingers on a computer (the mouse is the finger), with `LL_DPR=2` for the pixels per point and `LL_NOTCH=47` for a notch. With
    `LL_UI=1` it takes the pictures of the phone's screens too. `LL_THUMB=3000` taps and drags all over the game (`LL_SEED` for other taps). Also try the page
    itself in a browser's phone view, at 844 x 390, 667 x 375, upright, and as a tablet.
- **Neon city** (27 December, `src/neon/`): the city behind the loading screens, the title and the menu. It replaces the played city that used to run there.
  - `city.rs` builds it once from boxes with the light baked in, `cast.rs` has who and what moves, `shaders.rs` the light, the wet street and the glow, `kit.rs` the
    tools, `sign.bin` the letters of the sign. `mod.rs` puts it together: `draw(dt, a)` each frame (`a` below 1 lets the game show through), `sleep` when a
    game runs, `firework`, `tell` (what the signs say), `logo`, `frost` (the smeared picture behind the glass panels).
  - Medium and High draw it whole every frame, with a mirrored picture for the street. If that is too slow it does less, step by step, and in the end paints
    it once. Low and Ultra Low paint it once and draw only what moves over it. Without working shaders there is a plain skyline (`hud::city_or_skyline`).
  - `theme::neon(true)` gives the interface the city's colours and glass, for the menu only; the game itself keeps its own look. Colours that belong to
    one of the two go through `lit()`, `tone()` or `tube()`.
  - It draws through miniquad directly. `depth_write: false` there also turns the depth test off, so its pipelines all write depth and `mask(false)` holds
    that back. In the shaders use `pw()` instead of `pow()`: a negative number gives black dots on real graphics cards, though not in software drawing.
  - Starting a game shows the city for `hud::CURTAIN` seconds and melts into the first street. `draw_loading` is the loading screen of the program: on Windows
    the sounds are made on a second thread meanwhile. In the browser `web/index.html` shows `web/city.webp`, a picture of the same moment, until the game's first
    frame calls `gameShown`; both draw the same strip, so change them together.
  - `LL_CITY=46` (with `LL_TEST=1 LL_SHOT`, and `LL_GFX`, `LL_TOUCH`) takes pictures of the city at that second in all four worlds and of every screen in front of it.
    `LL_NEON=live`, `still` or `off` picks the way it is drawn.
- After changing keys or the main loop, start the game and use it by hand (`xdotool` will do): the tests above call the drawing directly and would not notice
  that no key works.

# Handoff notes (19 December 2026)

Lab Lords v9 is the original 2D game. This folder is a copy of it with the drawing replaced by a 3D brick city. It is
playable from start to finish with every v9 system still in place.

## What was asked for
- The same game, still in Rust, in a blocky toy style like Roblox, but not made in Roblox.
- The same mood as the original (dark city, neon, rain), with much more map detail because it is 3D.
- Careful work with good graphics, as few visual bugs as possible, and characters that move freely.
- Freedom to add ideas that make the game better.

## Build
- Install Rust (edition 2024; last built with rustc 1.100, x86_64-pc-windows-msvc). That target also needs the Visual
  Studio C++ build tools.
- `cargo run --release`, or `cargo build --release` for `target/release/lablords.exe`. The exe needs no other files: the
  fonts are built in and all sound is synthesized when it starts.
- Only `macroquad` is in `vendor/` (patched, see README). Cargo downloads the other crates on the first build, so that
  one needs internet.
- `.cargo/config.toml` raises the main thread's stack to 16 MB for the windows-gnu target only. The msvc build has run
  without it. If a deep call ever overflows there, add the matching msvc setting (`/STACK:16777216`).

## What changed from v9
Files that are the same as v9: `audio.rs` (apart from `city()` at the end), `defs.rs`, `empire.rs`, `v7.rs`, `v8.rs`, `v9.rs`,
`trailer.rs`.

| File | What it does now |
|---|---|
| `blocky.rs` (new) | The brick engine: `M` collects boxes, cylinders, balls and decals every frame with light and fog per corner. Also crew figures, trees and cars |
| `builds.rs` (new) | 3D models for every building, front and defense, with level dressing |
| `city.rs` (new) | Roads, sidewalks, houses, towers, parks, yards, pedestrians |
| `more.rs` (new) | Fairground, night market, church, motel, wet streets, blimp, birds, lightning, helicopter |
| `faces.rs` (new) | 3D leader line-up and the takedown scene |
| `world3d.rs` (new) | Draws the running game: lights, city, units, effects, then the flat bars and labels. Also `pick` (what is under the mouse) |
| `nav.rs` (new) | Route finding for everyone on foot |
| `life.rs` (new) | Traffic, and the eased positions crew are drawn at. Looks only |
| `game.rs` | **Rule change:** crew use `nav.rs` to walk, stand 3 units further apart, and step out of their own buildings when idle. The old `steer` is the fallback when no route is ready |
| `render.rs` | `View` is now a real 3D camera with adjustable tilt. Much of the old 2D drawing is still here, and not all of it is used |
| `main.rs` | Brick-style buttons and icons, new keys, city sounds, test modes. The map no longer scrolls after the mouse leaves the window |
| `ui7.rs`, `ui8.rs`, `ui9.rs` | Drawing only |
| `grind.rs` | Extra test modes |

New keys: PageUp / PageDown tilt, End resets it, F2 photo mode.

## Things to know before editing
- A block's kind comes from its grid position, in `City::interior`. `more::block_lights`, `more::fair_near` and the
  `LL_BLOCKS` test repeat those conditions, so change them together.
- Anything tall must go through `City::stand`. That is what lowers it when it would hide crew, and what tells the route
  finder it is there. Smaller scenery is found by scanning the geometry in `city::footprints`.
- Detail level depends on zoom: 0 below 0.72, 1 below 1.5, otherwise 2.
- Crew are drawn at eased positions (`life::Poses`), a few units from where the rules say they are.
- `M::shadow` and other see-through parts draw after the solid ones and do not write depth.
- Screenshots saved by the test modes have an alpha channel. Ignore alpha when viewing them, or shadows look white.

## Tests
Set these as environment variables. `LL_TEST`, `LL_VIS`, `LL_FILM`, `LL_BLOCKS`, `LL_MODELS`, `LL_PICK` and `LL_PERF` open a
window and need both `LL_TEST=20` and `LL_SHOT=<folder\prefix>` for the pictures.

| Variable | Does |
|---|---|
| `LL_TEST=20` | Self-test with screenshots; ends with "self-test ok" |
| `LL_FUZZ=20` | Plays 20 random minutes without a window; add `LL_BIOME=0` to `3` for the city |
| `LL_MOVE=6` | Sends crowds across the map and counts anyone stuck or inside a building |
| `LL_CARS=10` | Traffic alone: cars inside each other, people inside cars |
| `LL_VIS=12` | Draws each view twice, a hair apart, and lists patches that flicker |
| `LL_FILM=1` | 40 frames of a crew crossing town |
| `LL_MOVES=1`, `LL_QUIRKS=1` | Sheets of every movement, and the cat, fireworks and visitor in the city |
| `LL_CITY=46` | The neon city in all worlds, with the title, menu and loading screens |
| `LL_RES=1` | Goes through the display settings and compares pictures |
| `LL_BLOCKS=1`, `LL_MODELS=1` | Pictures of each new block and of every model |
| `LL_THUMB=3000` | Random taps and drags with touch controls; add `LL_TOUCH=1 LL_W=506 LL_H=234 LL_DPR=0.6` |
| `LL_DELETE=1` | Sells every building at once and plays on for two minutes |
| `LL_PICK=1` | Simulated clicks on 3D buildings and crew |
| `LL_PERF=1` | Frame time at several zooms |
| `LL_CLIP=1` | Finds surfaces of different colours that lie in the same plane and flicker. Needs a build with `--features clip` (`src/clip.rs`) |
| `LL_GAPS=1` | Low and Medium never make their tiles, to look at the bare ground that fills in for them |
| `LL_SOUNDS=<folder>` | Writes the city sounds as WAV files |

PowerShell example: `$env:LL_FUZZ='20'; .\target\release\lablords.exe | Out-Host; Remove-Item Env:LL_FUZZ`

Last results: stuck 0.28% of two-second walks (1.86% with v9's steering), nobody inside a rival building, traffic
overlap 0.06%, 20-minute fuzz runs in all four cities without a crash, slowest measured view about 10 ms a frame
on an RTX 5070.

## Guesses nobody has confirmed
- The default camera angle (`render::PITCH`).
- Tall buildings shrinking to a low slab when they block the view.
- How the six leaders look in 3D.
- Which city sounds play and how loud. They were checked by their levels, never by ear.

## Known issues and gaps
- The last build (route finding, traffic, city sounds) was tested by simulation and screenshots, not played by hand.
  Building, land, training, the bomb, the flask and fighting were played with real clicks in the build before it.
- The v9 feature list was not walked through item by item. Double-click select and a completed upgrade were not tried.
- The balance run (`LL_GRIND`) was not repeated. Better walking helps every gang, so raids may arrive sooner.
- Crew still make sharp turns in crowded yards and can brush past small scenery. Nobody on foot avoids moving cars; the
  cars stop, and the drawing nudges people aside.
- `LL_VIS` still lists some patches. The ones looked at closely were thin edges shimmering, not surfaces fighting.
- Pedestrians walk fixed laps and ignore fights.

## Next ideas
1. Play a full game by hand, listen to the new sounds, and fix what feels off.
2. Pedestrians that run from gunfire, and drivers that turn round.
3. (Done in 3D v2: rubble and scorch marks, see src/game.rs SCARS and world3d.rs.)
4. More block types, such as a harbour front, a stadium or a train station by the tracks.
5. (Done, see "Graphics levels".) A quality setting for slower PCs, and cached geometry for blocks that do not move.
6. Gameplay additions, agreed with the owner first.

## 3D v2 (this copy)
- src/post.rs: the scene renders into a 4x MSAA target, then a bright pass and blur at quarter size, a colour grade
  (night uniform) and additive bloom. On for Medium and High (low.rs). LL_NOPOST=1 starts with it
  off, LL_BLOOMONLY=1 draws only the bloom (debug). The bright pass flips Y once; the blur passes must not.
- Perf note: under the container's software GL the glow costs far more than on a real GPU; LL_PERF numbers with
  the glow on include a GPU flush, so compare with LL_NOPOST=1 only as a rough guide.
- **Asked for by the owner:** there is no fog of war. `compute_fog` marks everything seen, so the gray drawing in blocky.rs is unused.
  The Camera post did nothing else and left the build tab (old saves may still hold one); the Spy satellite keeps its effect on covert ops.
  Night, fog, sand and snow are kept light so the ground stays readable (`M::world`, `draw_weather`).
- **Rule change, asked for by the owner:** all crew of all gangs phase through buildings, walls and scenery. It is one
  switch, `nav::PHASE`; false brings back route finding. With it on, `LL_MOVE` is expected to find crew inside buildings.
- SCARS (game.rs) is a visual list filled when a building dies; world3d.rs draws scorch, embers and rubble.
- Minimap (main.rs draw_minimap) draws land blocks by owner. Self-test adds a `_rubble` shot.
- The self-test's buy-and-build step now looks for a block your territory reaches; at the 20 s test point none
  qualify, so it prints nothing. Buy-and-build itself was not changed.
- **Painted portraits:** `src/portraits.rs` shows them (dialogue, haggling, menu, raid card, takedown, Rivals tab, side
  panel, end screen). The art is code: `art/rig.js` is the style, `art/cast.js` the 15 characters, `art/index.html` a
  preview. After changing it run `art/export.ps1` (uses Edge) to redraw `assets/faces`, then build. The mouth and eye
  patch areas in `export.ps1` and `portraits.rs` must match. `LL_FACES=1` with `LL_TEST` saves a sheet of all of them.

- **Voices:** `assets/voices/lines.txt` lists every spoken line. `src/voices.rs` plays them: dialogue boxes find their clip by the
  words on screen, and short lines (leaders, the captain) are asked for with `lead_say` / `cop_say` and shown as a subtitle. If
  you change a character's words, change them in `lines.txt` too, delete that clip and run `record.ps1` then `record.ps1 -Index`
  (in `LABlords3D\voice-work\voxcpm2`), which writes `src/voice_clips.rs`. `LL_VOICES=1` checks that every line has a clip.
  Haggling is recorded without the product, amount and price, which change every time. Alliance messages in the corner are not voiced.

## Graphics levels (Ultra Low, Low, Medium, High)

- `src/low.rs`. New players start on Low. F3, the main menu and the pause menu change it. The choice is kept beside the
  game in `LabLords3D.graphics` (in the browser: localStorage key `LabLords3D.graphics`, 0 low, 1 medium, 2 high, 3 ultra low), not in the saved game.
- On Low and Ultra Low (`low::low()` is true for both) buildings, flags and coins stand still: they get the time `STILL`
  and labs make no smoke. Finished buildings that never shoot, and lots nobody bought, are part of the tiles
  (`Plan::houses`, `Tile::has`), so they cost nothing per frame. Turrets, building sites, crew, shots and explosions are
  always live: the owner wants the shooting to stay.
- Ultra Low (`low::ultra()`) also draws the city at 0.6 of the size (`Post::target`), leaves out small bricks (`M::rough`),
  traffic, animals, trains, the sky and weather, and works out the rules 20 times a second (`App::owed`).
- High draws everything live, as before. Low and Medium keep the land and the city in tiles of 2 x 2 blocks on the
  graphics card (`Low::update`, `make`, `scenery`), each corner in a day and a night colour that the shader blends. A tile
  is made anew when its fingerprint changes: a building or turf near it, ruins, the hour, snow, the tilt. Something new
  that stands still in the world must be added to `scenery`, and to `low_plan` in `world3d.rs` if it can change.
- Moving things (crew, cars, gang buildings, effects) are still drawn live on every level. Crew behind a tower shine
  through it on Low and Medium; on High the tower is lowered.
- Medium also has the glow (`post.rs`), smooth edges, all the rain and snow, and small bricks from further away. Smooth
  edges on the menus only change after a restart.
- After a jump across the map the tiles take a few frames to make. Until then `land::stand_in` and the streets fill the
  hole (`Low::gaps`), which used to be black.
- Far things are drawn with fewer bricks, never hidden: the owner wants the whole world in sight.
- Tests: `LL_GFX=0` to `3` picks the level (without it a test runs on the saved level, or Low), `LL_TILES=1` times
  every tile. `LL_PERF` on a fast desktop, whole city in view: High 14 ms, Medium 1.6 ms, Low 1.6 ms.
  `LL_BENCH=1` with `LL_SAVE=<copy of a save>` times the rules, the city and the readouts on every level.

## How hard the game gets

- Tiers: `defs::hq_up_mine` (your Compound prices), `hq_rep` (reputation needed) and `tier_price` (labs by tier). Rivals use
  the old `hq_up`. `Game::climb` raises late prices with time.
- Rivals: `Game::might` in `v7.rs` is how much tougher and harder hitting their crew are (up to 5), `raids_at_once` how many
  gangs come together. `DiffDef::grow` and `climb` set both per difficulty.
- `LL_GRIND` plays whole games and prints a "war:" line with both sides' strength; `LL_DIFF=0` to `2` picks the difficulty.
  On Normal the simulated player gets Tier 4 after 17 to 25 minutes and Tier 5 after about 40.

## Deleting many buildings at once

- `Mode::Delete` in `main.rs`, opened with the trash button or Delete with nothing sellable selected. `marks` holds the
  marked buildings; `draw_delete` is the side panel. Deleting needs a second press (`confirm_twice`).
- `Game::sell_value` is the one place that says what can be sold and for how much, `Game::sell_many` sells a set.
  The Compound, crew and other gangs' buildings are never sold. `LL_DELETE=1` checks it.

## Graphics fixes (December 2026)

- **Flicker:** two faces of different colours in the same plane fight over every pixel. About 60 such places were moved a
  little apart. Keep at least 0.15 between faces when adding models, and look for new ones with `LL_CLIP`.
- **Depth:** Medium and High draw into their own picture, whose depth buffer had only 16 bits. The vendored macroquad now
  asks for 24 (`render_target_ex` in `texture.rs`).
- **Roads:** far ground is a coarse mesh that could cover a road on a slope. Squares with a road in them stay fine
  (`rough` in `land.rs`). Bends have a full corner, and railings leave the way open where another road joins.
- **Menu size:** `screen_dpi_scale` in the vendored `window.rs` picks the size of the menus from the window: smaller below
  1280 x 720, larger above 1920 x 1080. All layout code works in these units. `post.rs` uses real pixels.
