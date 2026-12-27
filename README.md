# Lab Lords 3D

A real-time, top-down base-building strategy game written in Rust (macroquad).
Pick one of six leaders, run one crime empire built on 38 drug labs across five tiers plus weapon factories,
invent your own street variants, cut deals, sell on the dark web, launder the money, keep the police off your
back, and take the whole city from six rival gangs, allies included. There is no story.

## v3.2: Pocket City
- **A neon city welcomes you.** The title, the menu and the loading screens now play in front of a living 3D neon city, and the menu wears its colours. Each
  of the four worlds has its own sky: sunset, desert red, a snowy night and green rain. The crew looks at your pointer, the big sign shows the money of your last
  save, the news talks about the leader you picked, and a click next to the menu sets off fireworks.
- **Lab Lords on phones and tablets.** The browser version now plays with fingers: open its page on the phone and tap. Every panel, every button and all
  21 Empire tabs are there, laid out anew for a small screen. Nothing was left out.
- One finger moves the city, two fingers zoom. Tap to pick, tap again to send, hold and drag for a box around crew, hold a button to read what it does.
  A building is dragged into place and then built with a button. More > Help lists every move.
- Held upright, the game lies down sideways by itself, also with turning locked. On Android the first tap goes to full screen. On an iPhone or iPad use
  Share, then Add to Home Screen, and start it from there: then nothing is in the way.
- The game saves itself when you leave the page or lock the phone, since phones close pages nobody looks at.
- Phones get a lighter 3D picture while the buttons and letters stay sharp. If it still runs slowly, it takes lighter graphics by itself.
- Touch controls can be turned on or off by hand, and the buttons made bigger or smaller: pause menu, Display and touch.
- Small things: tap a raid or police note to fly there, the phone buzzes for alarms and explosions (Android), Skeeter tells you what happened while you were
  gone, and a good shake of an Android phone makes the crew dance.

## v3.1: Everybody Moves
- **Display settings (F4, the menu or the pause menu).** Pick a resolution from a list or type your own (800 x 450 up to 7680 x 4320), and keep
  its shape with black bars or stretch it. The sharpness of the 3D picture, smooth edges, the size of the menus and V-sync are set on their own.
  Everything is remembered, in `LabLords3D.display` next to the game. Delete that file to go back to normal.
- Full screen on Windows is new: it uses the screen the game is on, puts the window back where it was, and draws at the screen's real size, also with
  Windows scaling on. If the picture still flickers or tears in full screen, turn on **Compatible full screen** (F4), try a lower resolution, or turn
  smooth edges off.
- Characters have knees, elbows and a waist. They walk, wind up and hit, take the kick of a gun, lean into a turn, look around, stretch, check their
  phone and wave when there is nothing to do, cheer when a rival falls, and go down when they lose. People in the street run from a fight with their
  hands up. Motorbikes roll and lean.
- New: Beaker the lab cat, who follows your leader. Press Y and your crew dances. Fireworks when a rival gang falls. F12 saves a picture (Windows).
  And every third night something flies over the city.

## v3: The Living World
- The map is now a natural world: a big dense city in the center, with mountains, forests, a canyon, farms, a swamp, a lake, a
  beach and a river around it. 31 named areas. You start on a large empty plot outside the city and buy land toward it.
- The city has ten districts with their own buildings and streets, plus Central Park, a stadium, a university and Grand Station.
- Deals come from people. 152 of them live on the map, each with a home, a daily routine, a mood and a reason for buying.
  Own land within two blocks of someone's home and you can talk to them, take them on as a client, chat, or pay to have them looked into.
  Some are undercover cops: selling to one ends in a bust. Gang bosses still call to buy too, and haggle in their own voices.
- Build on a city block and the people who lived there move out.
- The weather changes on its own: clear, cloudy, rain, storm, fog, wind, snow, dust or heat, depending on the world.
- New interface throughout, a full map (O), and a pause menu with volume sliders (P or Esc).
## Blocky 3D edition
This copy draws v9 as a 3D brick city. The economy, combat numbers and AI plans are the
original v9 code. The one rule change is how crew walk (below).
- PageUp / PageDown tilt the camera, End resets it. F2 hides the interface (photo mode), F2 or Esc brings it back.
- Tall scenery drops to a low cutaway when it would hide crew, buildings or the spot you're aiming at.
- New scenery: fairgrounds, night markets, churches, motels, a blimp, birds, fireworks, steam, headlights, wet-street
  reflections and lightning. A police helicopter circles your Compound when Heat is over 60%. It is only for show.
- The map no longer keeps scrolling after the mouse leaves the window.
- Crew walk in a straight line through every building, wall, house and fence, and step out of a building when idle.
  They keep a little space between each other. This applies to every gang, so walls no longer hold raiders back.
- Traffic keeps right, stops for people, queues and obeys the lights (src/life.rs). Looks only.
- Everyone talks: Skeeter, Rex, the six rival bosses, the police captain and all six leaders have recorded voices. N or the Voices button turns them off, and the music drops while someone speaks.
- City sounds: rain, thunder, fairground organ, helicopter and car horns.
- Tests: `LL_MOVE=6` (crew getting stuck), `LL_CARS=10` (traffic), and with LL_TEST and LL_SHOT set, `LL_VIS=12`
  (flicker) and `LL_FILM=1` (a crew crossing town).
- Every leader, rival boss, the police captain, Skeeter and Rex has a large painted portrait that blinks and talks.
- New source: src/blocky.rs (brick engine), builds.rs, city.rs, more.rs, faces.rs (models), world3d.rs (renderer).

### 3D v2
- Neon glow and a colour grade: signs, labs and headlights now bloom, and nights look deep blue instead of flat.
  (On Medium and High graphics.)
- Four graphics levels: Ultra Low, Low, Medium and High. The game starts on Low, which is made for Chromebooks and old
  laptops: the whole map still shows, with fewer small bricks and no glow, and labs and other buildings stand still.
  Shooting, explosions and crew still move. Ultra Low is for the very cheapest computers: a less sharp city with rougher
  shapes and no traffic, animals or weather, while the buttons and text stay sharp. Medium adds the glow, smooth edges and more detail;
  High is the full look for fast computers. Change it with F3, on the main menu or in the pause menu. It is remembered.
- Buildings that fall leave a scorch mark, glowing embers and rubble, which fade over four minutes. Looks only.
- The minimap shows the city blocks with the roads between them, and your land in your colour.
- The raid title card no longer squashes RAID and the gang name together, and long gang names shrink to fit.
- The whole world is in sight from the start: rival gangs, their buildings, land and turf, on the ground and on the map.
- Every gang's crew walks straight through buildings and walls. Other rules, prices and AI are unchanged.

## Play in the browser
**https://elizoidski.github.io/LabLords3D/** is the same game with nothing to download. It has the autosave too; Discord
presence is only in the Windows version. It works on computers, tablets and phones with a current Chrome, Edge, Firefox or Safari. F5 or the pause
menu saves, but the slot is kept by that browser on that computer: clearing the site's data deletes it, and it is separate from the Windows
version's saves. Alt+1..0 saves a crew group, because browsers keep Ctrl+number for their tabs.

## Play on Windows
Double-click `LabLords3D.exe` (Windows 10/11, no install). F11 toggles fullscreen, F4 opens the display settings (resolution and more). Save with F5 or from the pause menu, then press Continue in the main menu. Each save replaces the last. The game also saves by itself every three minutes of play, in a slot of its own, so it never replaces your save. Continue goes on with the newer of the two, and the other has its own button. The slots are the files `LabLords3D.save` and `LabLords3D.auto.save` next to the game.
If Windows shows "Windows protected your PC", click More info, then Run anyway.

With Discord open, the Windows version shows your city, act, leader and time played on your Discord profile (you can turn activity sharing off in Discord's settings). Without Discord nothing changes.

## Controls (press F1 in game for the full list)
- Left click: select. Drag: box-select. Shift: add to selection. Right click: move / attack / rally.
- WASD, arrows or screen edge: pan. Wheel or Z / X: zoom. F: center on selection. H: home.
- C all crew, . idle crew, Space your leader, Ctrl+1..0 save a group, Shift+1..0 select it, Backspace stop.
- Right click moves in formation (tough crew in front, shooters behind, medics at the back). Alt+right click
  moves without stopping to fight. T holds position, V retreats to a clinic. Double-click a unit to grab every
  one of that type on screen.
- Tab / Shift+Tab: build tabs. 1-0: build from the tab (or train units when a trainer is selected).
- Drag while placing Walls or Spike strips to lay a whole line.
- U upgrade, Shift+U upgrade all of that type, R repair, Delete sell (full refund if not finished).
- Delete many at once: the trash button at the top, or Delete with nothing picked. Drag a box over buildings or click them
  to mark them, double-click for every one of that type on screen, Shift+drag to unmark. Then press Delete (or Backspace)
  twice, or the red button twice. Esc leaves. Your Compound is never deleted.
- [ and ] change a Mixing lab's recipe. J sends crew to a planned joint attack.
- K fuses the selected defense with a matching one next to it.
- G Empire panel (1-0 switch tabs, 0 = Ops). E laced bomb, Q your leader's special. P pause, M music, N voices, F5 save, F4 display settings, F11 fullscreen, F12 picture, Y dance, Esc close.
- B build lock (on by default): buildings snap to a grid and line up edge to edge with yours.
- L land mode: click a city block next to yours to buy it. 1-4 pick an option when an event pops up, Space continues.

## The empire
- Labs earn cash and also fill your drug stock.
- Deals (Empire > Deals): buyers want a load of one drug. Hand it over, and after a timer they pay in dirty money.
- Overseas (Empire > Shipping): build a Private airstrip (Compound 2) or Shipping port (Compound 3) to ship huge loads
  abroad for big margins. Customs can seize a load; upgrading the hub lowers the risk.
- Fronts: buy storefronts around the city (laundromat up to casino) to wash dirty money into spendable cash.
  Police can raid a front and shut it down; buy security to lower the odds.
- Gangs (six rivals): send gifts, form alliances (they stop attacking, share vision and help you), or declare war.
- Hits: hire a hitter to take out a rival's lieutenant, head cook or boss. A miss starts a war.
- Rep: everything you do earns rep. 40 levels, each with a perk. Every Compound level needs more rep (rep 40 for level 20).
- Upgrades: buildings go to level 20 (never above your Compound). The look changes as they climb: steel trim,
  a rooftop annex and razor wire, armour plates and floodlights, gold corners and a neon rim, then gold roof
  stripes and a beacon (10), a spinning holo ring (15) and a diamond aura (20). A gold star marks every 5 levels.
- R&D (Empire > R&D): build an R&D lab, then research 14 upgrades (better income, deal pay, armour, damage,
  laundering, lower raid odds and more) and 12 fictional blends.
- Mixing: a Mixing lab combines two products you stock into a blend worth more than both. Blends show up in deals.
- New buildings: Gym, Chop shop, Depot, Burner phones, R&D lab, Mixing lab, Mortar, Spike strip.
- Alliances: plan joint attacks on a common enemy (meet at the marker, then everyone goes in), borrow crew,
  answer your allies' requests (loans, product orders, bounties), and take over a loyal ally's whole gang.
- Police: your Heat (top bar) rises with labs, deals, shipments and dirty money. Over 30% the City Police raid
  you from their precinct in the middle of the map. Bribe the captain (Empire > Police) or destroy the precinct
  to wipe your heat for 5 minutes. They raid the other gangs too.
- Tiers 4 and 5: ten top-end labs making stronger street forms (Crack, Ice, Oxy, Heroin, Black Tar, Fishscale,
  China White, Pink Tusi, Blue Ice, Moon Rocks), unlocked at Compound 4 and 5.
- Higher tiers take real work: Compounds 3, 4 and 5 cost far more and need more reputation, and higher tier labs cost more.
- Arms tab: four weapon factories that make crates you sell in deals and on the dark web. Each kind you run also
  gives your whole crew +5% damage.
- Dark web (Empire > Dark Web): build a Server room, then ship drugs and weapon crates to buyers around the
  world for clean crypto, or import product. Parcels can be intercepted.
- Defense tab has five tiers: Sentry gun (1), Flame turret (2), Shock coil (3), Rocket pod (4), Fortress
  cannon (5) on top of the old towers, bunkers, nests, launchers and mortars.
- Allies now give +6% income each, extra deal slots, faster research, cheaper bribes and a cut every 90 seconds.
- Music follows the game: calm at night, tense when heat is up, heavy in fights, sirens in police raids.
- Rest periods: after a raid on you ends there is a calm period before the next one (timer under the top bar).
- Destroy a rival Compound and you take over their remaining buildings and turf.
- Goal: own the whole city. Every rival gang has to go, including your allies (see Rivals below).

## New in v6
- Cities: pick Harbor City, Dust Valley, Frostline or Jungle Port on the menu. Each has its own look (sand
  and cacti, snow and pines, palms), weather (rain, dust storms, snow) and gangs. Gangs come in five types,
  Street crew, Biker club, Cartel, Syndicate and Smugglers, that train different crews and build differently.
- Crew path around buildings on their own instead of getting stuck on them.
- Covert ops (Empire > Ops): send 2-3 idle crew to steal mix plans (a blend recipe), cash (30% of the gang's
  money) or better weapons (+6% damage for all crew, stacks). They go on their own and you can't order them
  until they're back. Guns can't see them, but they can get spotted inside.
- Fused defenses: put two matching defenses next to each other and press "Fuse" (K) for a stronger combo:
  Tesla gatling, Napalm pod, Pillbox MG, Rail cannon, Laced artillery, Storm spire, Plasma torch, Watchtower MG.
- Lab boosts (reworked in v8, see below).
- Rival gangs grow much bigger, better-defended bases (up to Compound 4, 20+ labs, sentries, flamers, coils,
  rockets, walls facing you).
- Raids are bigger and planned: siege crew go for your guns first, big raids split into two groups from
  different sides, and you get a warning with the size and direction. Defenses hit 20% harder.
- Hits cost much more. Killing a boss leaves the gang leaderless for 2 minutes, then a new boss takes over.
- The $10,000,000 nuke (Empire > Ops, press twice to confirm) wipes out 75% of a gang's base and crew.
  Heat goes to max and every gang hates you for it.
- New soundtrack: funky 104 BPM slap bass, clav, synths and saxophone, still changing with the action.

## New in v7
- Land: you can only build on city blocks you own. You start with four around your Compound. Press L to see
  your land and buy blocks next to it. Each block costs a bit more than the last, and rich blocks near the city
  center cost more but make your labs there earn up to 60% more. Turf you capture and Compounds you take count
  as your land.
- Slower, longer climb: about twice the progression. Rep goes to 40, the Compound and every building go to
  level 20, and costs climb with each level. Building more of the same thing costs more each time.
  A steady grind makes about $10,000,000 in 30 minutes.
- Events that stop the game: a reporter digging, a cheap truck of supplies, a truce offer, a dock strike, a
  celebrity party, a cop who wants to flip, a storm, an investor, your head cook wanting a raise, a possible
  undercover in your crew, a crypto crash, an election, a street festival, a gang war brewing. You pick what to
  do without knowing how it turns out. Results swing your cash, income, deal prices, build costs, heat and
  how the gangs feel about you, sometimes for minutes at a time (shown as chips in the news bar).
- Haggling: every street deal has a Haggle button. Push for 25% or 60% more, and the buyer may walk.
- Trade (Empire > Trade): gangs offer contracts. Supply runs pay every minute if you deliver. Joint ventures
  pay back 1.6x-2.5x, unless they run off with it. Turf leases pay rent. Buyouts pay a lump sum now and cut
  your income for 5 minutes. Rival gangs also make pacts with each other that crash or spike drug prices.
- Selling outposts (Empire > Outposts): open one inside each ally's base. It sells your best stock for clean
  cash at 2.2x street price. From an outpost you can plan sabotage on any gang: burn their labs, poison their
  supply, crack their safe or turn their crew. It takes three stages and about 5.5 minutes (recruit an inside
  man, smuggle in gear with weapon crates or cash, station 3 crew at the outpost), then you give the word.
  If it fails, they go to war with you and the outpost burns.
- Crews (Empire > Crew): build a Crew academy (Base tab) to upgrade each crew type's health, damage and speed
  up to level 10, and to train three specialists: Spies (safer covert ops and sabotage), Couriers (deals and
  outposts pay more) and Engineers (walk to damaged or unfinished buildings and fix them on their own).
- Luxury (Empire > Luxury), for when you have too much money: Penthouse suite $250K, Superyacht $750K,
  Private jet fleet $2M, Casino resort $5M, Bought senator $8M, Private army $12M, Offshore bank $20M,
  Spy satellite $25M, Island fortress $40M and the Golden statue $75M. Each one shows up next to your
  Compound and gives a big lasting bonus.
- Rival gangs keep getting stronger: from about 8 minutes in, their crew get tougher and hit harder, they earn more, and
  later on two or three gangs can raid you at once. Hard makes this faster, Easy slower.
- Rival gangs level their Compounds up to 20 over time, faster when their part of the city is rich (Gangs tab
  shows each gang's level and area).
- Bigger, bolder interface: glowing framed panels, a news ticker with running effects, screen shake on big
  moments and dramatic event cards.
- Fixed the v6 crash: the game engine's text atlas could double in size over and over on a 2-pixel rounding
  bug until it overflowed and crashed. The engine copy in `vendor/macroquad` has the fix and a size cap, text
  sizes are snapped to a fixed set, and the exe reserves a bigger stack.

## New in v8
- Six playable leaders, all original, picked on the menu. Each has their own look, weapon, special (Q) and perks:
  Dr. Hollis Crane (scientist: labs +15%, boosts 20% cheaper), Sgt. Rhea Kessler (soldier: long rifle, crew
  +15% damage and +10% health), Tommy "Two-Tone" Vasquez (gangster: twin pistols, deals +20%, training 20%
  cheaper), Mara Quill (hacker: taser, laundering +30%, heat 30% slower), "Big" Otis Brandt (bruiser: huge,
  sledgehammer, crew +20% health) and Vivienne Hale (tycoon: land 25% cheaper, labs, deals and laundering up).
- The goal is the whole map. You win when every other gang is gone: burned down, bought out, forced to fold or
  betrayed. Allies no longer count as a win, so you have to turn on them. The goal shows under the top bar.
- Raid cinematic: when a gang starts a raid on you the camera flies to their crew, a riser builds, and a
  RAID title card slams in with the gang and crew size. The raid theme hits full volume on the title and keeps
  playing until the raid is over. Your lookouts now reveal the gathering point.
- Takedown cinematic: when you take a gang over (burn their Compound, merge them or force a surrender) your
  leader pays their boss a visit in a short scene before the gang is finished.
- Unlock cinematics: the $10,000,000 nuke, each new lab tier, Compound milestones, issuing new gear, the Mix
  Lab, every variant you invent, backstabs and the halfway point of the city.
- Rivals (Empire > Rivals): work each gang directly. Sit-down (trust and sometimes a gift or a tip), Shake
  down (protection money if you're stronger, a raid if not), Frame (tip the cops into raiding them), Poach crew,
  Backstab (allies only: wreck their base and turn 40% of their crew), Ultimatum (if you're 2.5x stronger
  they fold and you take everything). 45 s cooldown per gang, and a log of how it went.
- Mix Lab (Empire > Mix Lab, needs a Mixing lab): invent brand-new variants that never existed. Pick two
  products you make, a cut (Balanced, Pure, Stretched, Designer) and a finish (Pressed tabs, Shards, Drops,
  Branded bricks), roll a name, and invent it. Up to 8 of your own. Set a Mixing lab to it with [ and ].
  It's all game-abstract: no real recipes.
- Street prices move up and down with momentum, and busts, gluts and festivals spike or crash one now and
  then (news ticker). Labs earn more when their drug is up and deals pay the current price. Empire > Market
  shows every price with a chart.
- Real drug names, with stronger street forms at the top tiers (Crack, Ice, Fishscale, China White and more).
- Arms (Empire > Arms): weapon factories cost a lot more. Issue gear to your whole crew one grade at a time
  for permanent power (Street iron, Body armor, Military rifles, Heavy weapons, from $25K to $900K plus
  crates), or sell 40-crate shipments to gangs for big money; anyone you arm hits harder, you included.
- Lab boosts: three bigger, pricier boosts (Pro equipment +40% income, Night shift +60% stock, Lockdown kit
  +60% health and no heat), each with an "All" button that puts it on every lab at once.
- Your crew walks straight through your own buildings and walls.
- Misclick guards: selling, big upgrades, land, luxury buys, sabotage, gear, frames, backstabs and
  ultimatums ask for a second click. Clicks on buttons no longer fall through to the map.
- Music: the song is now 4 times longer with four sections (groove, wandering solos, a breakdown, a brass
  hook), and the layers drift in and out slowly, so it never loops the same way but stays the same song.

## New in v9
- Title screen: the game opens on a live city with rival gangs building and fighting behind the logo.
  Press any key for the menu (the city behind it changes when you pick another one).
- Tutorial with Skeeter, a wise old street guy who pops up at the bottom of the screen and walks you through the
  controls one step at a time (move the camera, command crew, build a lab, buy land, train crew, open the Empire).
  Each step waits until you actually do it. Turn him off on the menu, or press X to skip.
- Control tips in the top left pop up the first time something new comes up (picking a building, placing,
  a raid, land, the Empire, heat, walls, fusing, stocks and more).
- Land is easier: the "Land N (L)" counter in the top bar is a button, buyable blocks pulse yellow with their price,
  and placing a building on a block you don't own buys the block and builds in one click (it asks first if that
  costs more than 40% of your cash).
- Progression in six Acts (Corner Boy, Hustler, Shot Caller, Kingpin, Overlord, Legend). Each Act has four goals,
  pays a cash bonus and gives a permanent perk. Street jobs pop up between them with timers and payouts.
  See Empire > Goals.
- Stock market (late game): once you've earned $1.5M you get a phone call from Rex Voltaire, the leather-jacket
  CEO of Quantum Pineapple, who explains it. Eight made-up companies, live prices, news shocks, dividends every
  2 minutes, and insider tips from Rex (mostly right). Buy and sell with clean cash in Empire > Stocks.
- Haggling is face to face: the gang boss's portrait talks to you, you answer with your own lines, and they react.
  Bosses also talk to you on screen when they threaten, deal or make peace.
- Text no longer overlaps: the top bar shortens its labels on smaller screens, banners stay clear of the top-left
  box, button labels shrink to fit, train buttons go two per row on short screens, and every Empire tab scrolls
  inside the panel (mouse wheel) instead of running off the bottom.
- Bug hunting: a random-input fuzz bot played 25 game-minutes in every city with no crashes.

## Build from source
This repository includes the patched engine in `vendor/macroquad`. With Rust installed, run:
    cargo run --release
Cross-compile for Windows from Linux:
    rustup target add x86_64-pc-windows-gnu   # plus the mingw-w64 gcc package
    cargo build --release --target x86_64-pc-windows-gnu

The browser version (once: `rustup target add wasm32-unknown-unknown`), written to `target/web`:

    powershell -ExecutionPolicy Bypass -File web/build.ps1

Source: `src/defs.rs` (data), `src/game.rs` (simulation, AI, economy, diplomacy), `src/v7.rs` (land, events,
contracts, outposts, sabotage, crews, luxury), `src/ui7.rs` (v7 screens), `src/v8.rs` (market, arms, cinematics
queue, rivals, mix lab, goal), `src/ui8.rs` (v8 screens and cinematics), `src/v9.rs` (acts, jobs, stocks, dialogue),
`src/ui9.rs` (title, tutorial, tips, portraits), `src/empire.rs` (Empire panel),
`src/render.rs` (art, lighting, weather), `src/audio.rs` (music/SFX synth), `src/main.rs` (UI, input, loop),
`src/grind.rs` (balance bot: LL_GRIND=<minutes>), `vendor/macroquad` (engine with the text atlas fix).
Fonts: Bungee and Barlow Semi Condensed (SIL Open Font License).

## Credits
- Engine: macroquad by Fedor Logachev and contributors (MIT or Apache 2.0), patched copy in `vendor/macroquad`.
- Fonts: see `assets/FONTS-LICENSE.txt`.
- Voices: AI-generated with VoxCPM2 (Apache 2.0). They are not recordings of real people.
