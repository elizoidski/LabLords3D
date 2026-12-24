//! Static game data: buildings, units, factions, turf spots and difficulty.
use macroquad::prelude::*;

pub const NF: usize = 8; // player + 6 rival gangs + the police
/// player + gangs; the police (POL) come after them
pub const NG: usize = 7;
pub const POL: usize = 7;
pub const PRECINCT: (f32, f32) = (7200.0, 7500.0);
pub const WW: f32 = 12800.0;
pub const WH: f32 = 12800.0;
pub const CELL: f32 = 120.0;
pub const GN: usize = 107; // fog grid is GN x GN cells
pub const ROAD: f32 = 400.0;
pub const RAIL_Y: f32 = 4800.0; // the road at this y is a rail line

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum BT {
    Hq,
    /// A drug lab; the number indexes LABS.
    Lab(u8),
    Safe,
    Crew,
    Armory,
    Clinic,
    Pawn,
    Stash,
    Outpost,
    Tower,
    Bunker,
    Nest,
    Launcher,
    Wall,
    /// A storefront in the city bought to launder money; the number indexes FRONTS.
    Front(u8),
    Airstrip,
    Port,
    Gym,
    ChopShop,
    Depot,
    Camera,
    Mortar,
    Spikes,
    Phone,
    Rnd,
    Mixer,
    Sentry,
    Flamer,
    Shock,
    Rocket,
    Cannon,
    Server,
    Precinct,
    /// two defenses merged into one; the number indexes COMBOS
    Combo(u8),
    /// v7: trains specialists
    Academy,
    /// v7: a selling outpost inside an ally's base
    Market,
    /// v7: prestige purchases shown at your Compound; the number indexes LUXURY
    Lux(u8),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum UT {
    Thug,
    Biker,
    Shooter,
    Enforcer,
    Sniper,
    Firebug,
    Medic,
    Chem,
    Cop,
    Swat,
    /// v7 specialists
    Spy,
    Courier,
    Engineer,
}

pub struct BDef {
    pub name: &'static str,
    pub s: f32,
    pub hp: f32,
    pub cost: i32,
    pub inc: f32,
    pub cap: i32,
    pub ter: f32,
    pub sight: f32,
    pub smoke: Option<Color>,
    pub req: u8,
    pub desc: &'static str,
    pub product: &'static str,
    pub train: &'static [UT],
    /// (damage, range, seconds between shots) for defensive buildings
    pub atk: Option<(f32, f32, f32)>,
    /// lab art style (0 greenhouse, 1 farm beds, 2 pill press, 3 vats/still, 4 chem lab, 5 refinery, 6 canisters)
    pub style: u8,
}

pub struct UDef {
    pub name: &'static str,
    pub hp: f32,
    pub dmg: f32,
    pub range: f32,
    pub rate: f32,
    pub spd: f32,
    pub cost: i32,
    pub pop: i32,
    pub t: f32,
    pub r: f32,
    pub desc: &'static str,
}

pub const TABS: [&str; 9] = ["Tier 1", "Tier 2", "Tier 3", "Tier 4", "Tier 5", "Arms", "Base", "Biz", "Defense"];
pub fn tab_items(tab: usize) -> Vec<BT> {
    match tab {
        0..=4 => (0..ARMS0 as u8).filter(|&i| LABS[i as usize].req == tab as u8 + 1).map(BT::Lab).collect(),
        5 => (ARMS0 as u8..LABS.len() as u8).map(BT::Lab).collect(),
        6 => vec![BT::Safe, BT::Crew, BT::Armory, BT::Clinic, BT::Gym, BT::ChopShop, BT::Outpost, BT::Academy],
        7 => vec![BT::Stash, BT::Depot, BT::Pawn, BT::Phone, BT::Rnd, BT::Mixer, BT::Server, BT::Airstrip, BT::Port],
        _ => vec![BT::Tower, BT::Bunker, BT::Sentry, BT::Wall, BT::Spikes, BT::Nest, BT::Launcher, BT::Flamer, BT::Mortar, BT::Shock, BT::Rocket, BT::Cannon],
    }
}

const fn hex(h: u32) -> Color {
    Color::new(((h >> 16) & 255) as f32 / 255.0, ((h >> 8) & 255) as f32 / 255.0, (h & 255) as f32 / 255.0, 1.0)
}

macro_rules! b {
    ($n:expr, $s:expr, $hp:expr, $cost:expr, $inc:expr, $cap:expr, $ter:expr, $sight:expr, $smoke:expr, $req:expr, $prod:expr, $train:expr, $atk:expr, $d:expr) => {
        BDef { name: $n, s: $s, hp: $hp, cost: $cost, inc: $inc, cap: $cap, ter: $ter, sight: $sight, smoke: $smoke, req: $req, product: $prod, train: $train, atk: $atk, desc: $d, style: 0 }
    };
}

pub static LABS: [BDef; 42] = [
    BDef { name: "Weed grow house", s: 64.0, hp: 472.0, cost: 80, inc: 2.0, cap: 0, ter: 0.0, sight: 240.0, smoke: Some(hex(0x39ff6a)), req: 1, product: "Weed", train: &[], atk: None, desc: "", style: 0 },
    BDef { name: "Crystal lab", s: 64.0, hp: 535.0, cost: 150, inc: 4.0, cap: 0, ter: 0.0, sight: 240.0, smoke: Some(hex(0xff9de6)), req: 1, product: "Crystal", train: &[], atk: None, desc: "", style: 5 },
    BDef { name: "Mushroom farm", s: 64.0, hp: 580.0, cost: 200, inc: 5.0, cap: 0, ter: 0.0, sight: 240.0, smoke: Some(hex(0xc58bff)), req: 1, product: "Shrooms", train: &[], atk: None, desc: "", style: 1 },
    BDef { name: "Kratom plantation", s: 64.0, hp: 508.0, cost: 120, inc: 3.0, cap: 0, ter: 0.0, sight: 240.0, smoke: Some(hex(0x8bbf5a)), req: 1, product: "Kratom", train: &[], atk: None, desc: "", style: 1 },
    BDef { name: "Whiskey still", s: 64.0, hp: 544.0, cost: 160, inc: 4.0, cap: 0, ter: 0.0, sight: 240.0, smoke: Some(hex(0xe0a32a)), req: 1, product: "Whiskey", train: &[], atk: None, desc: "", style: 3 },
    BDef { name: "Whippet depot", s: 64.0, hp: 499.0, cost: 110, inc: 3.0, cap: 0, ter: 0.0, sight: 240.0, smoke: Some(hex(0xc9d6e6)), req: 1, product: "Whippets", train: &[], atk: None, desc: "", style: 6 },
    BDef { name: "Poppers bottler", s: 64.0, hp: 526.0, cost: 140, inc: 3.5, cap: 0, ter: 0.0, sight: 240.0, smoke: Some(hex(0xff3b3b)), req: 1, product: "Poppers", train: &[], atk: None, desc: "", style: 6 },
    BDef { name: "Kava hut", s: 64.0, hp: 490.0, cost: 100, inc: 2.5, cap: 0, ter: 0.0, sight: 240.0, smoke: Some(hex(0xc9a86a)), req: 1, product: "Kava", train: &[], atk: None, desc: "", style: 1 },
    BDef { name: "Nutmeg mill", s: 64.0, hp: 454.0, cost: 60, inc: 1.5, cap: 0, ter: 0.0, sight: 240.0, smoke: Some(hex(0xa0522d)), req: 1, product: "Nutmeg", train: &[], atk: None, desc: "", style: 1 },
    BDef { name: "Acid lab", s: 72.0, hp: 805.0, cost: 450, inc: 12.0, cap: 0, ter: 0.0, sight: 240.0, smoke: Some(hex(0xff5ad1)), req: 2, product: "Acid", train: &[], atk: None, desc: "", style: 4 },
    BDef { name: "Molly press", s: 72.0, hp: 742.0, cost: 380, inc: 10.0, cap: 0, ter: 0.0, sight: 240.0, smoke: Some(hex(0xff7ab8)), req: 2, product: "Molly", train: &[], atk: None, desc: "", style: 2 },
    BDef { name: "Adderall press", s: 72.0, hp: 688.0, cost: 320, inc: 8.5, cap: 0, ter: 0.0, sight: 240.0, smoke: Some(hex(0xff8c1a)), req: 2, product: "Adderall", train: &[], atk: None, desc: "", style: 2 },
    BDef { name: "Xanax press", s: 72.0, hp: 706.0, cost: 340, inc: 9.0, cap: 0, ter: 0.0, sight: 240.0, smoke: Some(hex(0xf3e7b8)), req: 2, product: "Xanax", train: &[], atk: None, desc: "", style: 2 },
    BDef { name: "Lean kitchen", s: 72.0, hp: 760.0, cost: 400, inc: 10.5, cap: 0, ter: 0.0, sight: 240.0, smoke: Some(hex(0xb04dff)), req: 2, product: "Lean", train: &[], atk: None, desc: "", style: 3 },
    BDef { name: "Peyote garden", s: 72.0, hp: 670.0, cost: 300, inc: 8.0, cap: 0, ter: 0.0, sight: 240.0, smoke: Some(hex(0xffa24d)), req: 2, product: "Peyote", train: &[], atk: None, desc: "", style: 1 },
    BDef { name: "Absinthe distillery", s: 72.0, hp: 724.0, cost: 360, inc: 9.5, cap: 0, ter: 0.0, sight: 240.0, smoke: Some(hex(0x7dff4d)), req: 2, product: "Absinthe", train: &[], atk: None, desc: "", style: 3 },
    BDef { name: "Dab extraction lab", s: 72.0, hp: 778.0, cost: 420, inc: 11.0, cap: 0, ter: 0.0, sight: 240.0, smoke: Some(hex(0xffcf33)), req: 2, product: "Dabs", train: &[], atk: None, desc: "", style: 6 },
    BDef { name: "Cart filling station", s: 72.0, hp: 670.0, cost: 300, inc: 8.0, cap: 0, ter: 0.0, sight: 240.0, smoke: Some(hex(0xffd34d)), req: 2, product: "Carts", train: &[], atk: None, desc: "", style: 6 },
    BDef { name: "Salvia greenhouse", s: 72.0, hp: 652.0, cost: 280, inc: 7.5, cap: 0, ter: 0.0, sight: 240.0, smoke: Some(hex(0x3fd99a)), req: 2, product: "Salvia", train: &[], atk: None, desc: "", style: 0 },
    BDef { name: "2C-B lab", s: 72.0, hp: 796.0, cost: 440, inc: 11.5, cap: 0, ter: 0.0, sight: 240.0, smoke: Some(hex(0xff9de2)), req: 2, product: "2C-B", train: &[], atk: None, desc: "", style: 4 },
    BDef { name: "Coke refinery", s: 80.0, hp: 1210.0, cost: 900, inc: 24.0, cap: 0, ter: 0.0, sight: 240.0, smoke: Some(hex(0xeef3ff)), req: 3, product: "Coke", train: &[], atk: None, desc: "", style: 5 },
    BDef { name: "Ketamine lab", s: 80.0, hp: 1030.0, cost: 700, inc: 18.0, cap: 0, ter: 0.0, sight: 240.0, smoke: Some(hex(0x8fd3ff)), req: 3, product: "Ketamine", train: &[], atk: None, desc: "", style: 4 },
    BDef { name: "DMT lab", s: 80.0, hp: 1120.0, cost: 800, inc: 21.0, cap: 0, ter: 0.0, sight: 240.0, smoke: Some(hex(0xa678ff)), req: 3, product: "DMT", train: &[], atk: None, desc: "", style: 4 },
    BDef { name: "Bath salts plant", s: 80.0, hp: 940.0, cost: 600, inc: 15.0, cap: 0, ter: 0.0, sight: 240.0, smoke: Some(hex(0xff6a00)), req: 3, product: "Bath Salts", train: &[], atk: None, desc: "", style: 5 },
    BDef { name: "Spice lab", s: 80.0, hp: 895.0, cost: 550, inc: 14.0, cap: 0, ter: 0.0, sight: 240.0, smoke: Some(hex(0x9be15d)), req: 3, product: "Spice (K2)", train: &[], atk: None, desc: "", style: 4 },
    BDef { name: "Ayahuasca lodge", s: 80.0, hp: 985.0, cost: 650, inc: 16.5, cap: 0, ter: 0.0, sight: 240.0, smoke: Some(hex(0x4caf50)), req: 3, product: "Ayahuasca", train: &[], atk: None, desc: "", style: 3 },
    BDef { name: "Toad farm", s: 80.0, hp: 1075.0, cost: 750, inc: 19.0, cap: 0, ter: 0.0, sight: 240.0, smoke: Some(hex(0xf4f1e6)), req: 3, product: "Toad (5-MeO)", train: &[], atk: None, desc: "", style: 1 },
    BDef { name: "Robo bottling plant", s: 80.0, hp: 868.0, cost: 520, inc: 13.0, cap: 0, ter: 0.0, sight: 240.0, smoke: Some(hex(0xff4d6d)), req: 3, product: "DXM", train: &[], atk: None, desc: "", style: 3 },
    // tier 4 and 5: street variants and premium grades of the big drugs
    BDef { name: "Crack house", s: 86.0, hp: 1500.0, cost: 1400, inc: 34.0, cap: 0, ter: 0.0, sight: 260.0, smoke: Some(hex(0x4dc3ff)), req: 4, product: "Crack", train: &[], atk: None, desc: "", style: 8 },
    BDef { name: "Ice lab", s: 86.0, hp: 1420.0, cost: 1250, inc: 31.0, cap: 0, ter: 0.0, sight: 260.0, smoke: Some(hex(0xd94d8f)), req: 4, product: "Ice", train: &[], atk: None, desc: "", style: 5 },
    BDef { name: "Pill mill", s: 86.0, hp: 1380.0, cost: 1150, inc: 29.0, cap: 0, ter: 0.0, sight: 260.0, smoke: Some(hex(0xc8b6ff)), req: 4, product: "Oxy", train: &[], atk: None, desc: "", style: 3 },
    BDef { name: "Heroin lab", s: 86.0, hp: 1460.0, cost: 1300, inc: 32.0, cap: 0, ter: 0.0, sight: 260.0, smoke: Some(hex(0xbff7e0)), req: 4, product: "Heroin", train: &[], atk: None, desc: "", style: 0 },
    BDef { name: "Tar kitchen", s: 86.0, hp: 1550.0, cost: 1500, inc: 36.0, cap: 0, ter: 0.0, sight: 260.0, smoke: Some(hex(0xff6a3d)), req: 4, product: "Black Tar", train: &[], atk: None, desc: "", style: 8 },
    BDef { name: "Fishscale refinery", s: 92.0, hp: 2100.0, cost: 2600, inc: 58.0, cap: 0, ter: 0.0, sight: 280.0, smoke: Some(hex(0xfff35a)), req: 5, product: "Fishscale", train: &[], atk: None, desc: "", style: 8 },
    BDef { name: "China White lab", s: 92.0, hp: 1980.0, cost: 2400, inc: 54.0, cap: 0, ter: 0.0, sight: 280.0, smoke: Some(hex(0xf2f6ff)), req: 5, product: "China White", train: &[], atk: None, desc: "", style: 4 },
    BDef { name: "Tusi lab", s: 92.0, hp: 2200.0, cost: 2800, inc: 62.0, cap: 0, ter: 0.0, sight: 280.0, smoke: Some(hex(0x7affea)), req: 5, product: "Pink Tusi", train: &[], atk: None, desc: "", style: 8 },
    BDef { name: "Blue Ice lab", s: 92.0, hp: 2300.0, cost: 3000, inc: 66.0, cap: 0, ter: 0.0, sight: 280.0, smoke: Some(hex(0x9a5aff)), req: 5, product: "Blue Ice", train: &[], atk: None, desc: "", style: 5 },
    BDef { name: "Moon rock kiln", s: 92.0, hp: 2050.0, cost: 2500, inc: 56.0, cap: 0, ter: 0.0, sight: 280.0, smoke: Some(hex(0x5aff8a)), req: 5, product: "Moon Rocks", train: &[], atk: None, desc: "", style: 0 },
    // weapon factories (abstract crates, nothing real)
    BDef { name: "Gun workshop", s: 70.0, hp: 900.0, cost: 900, inc: 7.0, cap: 0, ter: 0.0, sight: 240.0, smoke: Some(hex(0xb0b8c0)), req: 1, product: "Pistol crates", train: &[], atk: None, desc: "", style: 7 },
    BDef { name: "Armor stitchery", s: 70.0, hp: 1000.0, cost: 1400, inc: 11.0, cap: 0, ter: 0.0, sight: 240.0, smoke: Some(hex(0x8a9a6a)), req: 2, product: "Armor vests", train: &[], atk: None, desc: "", style: 7 },
    BDef { name: "Rifle works", s: 78.0, hp: 1300.0, cost: 2600, inc: 22.0, cap: 0, ter: 0.0, sight: 250.0, smoke: Some(hex(0xd0a060)), req: 3, product: "Rifle crates", train: &[], atk: None, desc: "", style: 7 },
    BDef { name: "Heavy arms forge", s: 86.0, hp: 1800.0, cost: 4800, inc: 40.0, cap: 0, ter: 0.0, sight: 260.0, smoke: Some(hex(0xff8a3a)), req: 4, product: "Heavy crates", train: &[], atk: None, desc: "", style: 7 },
];
/// index of the first weapon factory in LABS
pub const ARMS0: usize = 38;
pub fn is_arms(i: usize) -> bool {
    (ARMS0..LABS.len()).contains(&i)
}

static BDEFS: [BDef; 33] = [
    b!("Compound", 120.0, 3000.0, 0, 4.0, 8, 520.0, 620.0, None, 0, "", &[UT::Thug, UT::Biker], None,
        "Your headquarters. Upgrade it to unlock the next tier of drug labs. Lose it and the empire falls."),
    b!("Safehouse", 54.0, 600.0, 120, 0.0, 6, 0.0, 240.0, None, 1, "", &[], None,
        "Beds for 6 more crew per level."),
    b!("Crew house", 78.0, 900.0, 200, 0.0, 0, 0.0, 260.0, None, 1, "", &[UT::Thug, UT::Biker, UT::Shooter, UT::Enforcer], None,
        "Trains thugs, bikers, shooters and (level 2) enforcers."),
    b!("Armory", 74.0, 1000.0, 400, 0.0, 0, 0.0, 260.0, None, 2, "", &[UT::Sniper, UT::Firebug], None,
        "Trains snipers and firebugs. Each level gives your whole crew +10% damage. Needs Compound level 2."),
    b!("Back-alley clinic", 62.0, 700.0, 250, 0.0, 0, 0.0, 260.0, None, 1, "", &[UT::Medic], None,
        "Patches up your crew nearby and trains medics."),
    b!("Pawn shop", 56.0, 600.0, 350, 1.0, 0, 0.0, 240.0, None, 1, "", &[], None,
        "A front business that cleans your money: +8% to all income per level."),
    b!("Stash house", 52.0, 700.0, 200, 0.0, 0, 0.0, 240.0, None, 1, "", &[], None,
        "Labs within its ring earn +20% more per stash level."),
    b!("Corner outpost", 50.0, 600.0, 300, 1.0, 0, 340.0, 400.0, None, 1, "", &[], None,
        "Pushes your turf out so you can build further away."),
    b!("Lookout tower", 42.0, 900.0, 250, 0.0, 0, 0.0, 340.0, None, 1, "", &[], Some((20.0, 270.0, 0.7)),
        "Rooftop gunner with a searchlight. Medium range."),
    b!("Shotgun bunker", 48.0, 1500.0, 300, 0.0, 0, 0.0, 260.0, None, 1, "", &[], Some((44.0, 150.0, 1.2)),
        "Sandbagged bunker. Short range, huge damage, very tough."),
    b!("Sniper nest", 40.0, 600.0, 400, 0.0, 0, 0.0, 480.0, None, 2, "", &[], Some((70.0, 440.0, 2.6)),
        "Long-range rifle on stilts. Needs Compound level 2."),
    b!("Laced launcher", 52.0, 900.0, 450, 0.0, 0, 0.0, 420.0, None, 2, "", &[], Some((55.0, 400.0, 3.5)),
        "Lobs laced packages that splash every enemy in the blast. Also extends your laced bomb (E). Needs Compound level 2."),
    b!("Barricade", 30.0, 900.0, 30, 0.0, 0, 0.0, 150.0, None, 1, "", &[], None,
        "Cheap concrete block that soaks damage and slows raids."),
    b!("Private airstrip", 130.0, 1800.0, 2500, 0.0, 0, 200.0, 360.0, None, 2, "", &[], None,
        "Flies product abroad: unlocks overseas deals by air (fast, mid-size, big margins). Each level adds a slot and lowers the customs risk. Needs Compound level 2."),
    b!("Shipping port", 140.0, 2400.0, 4000, 0.0, 0, 200.0, 360.0, None, 3, "", &[], None,
        "Container terminal: unlocks huge overseas deals by sea (slow, massive loads, the best margins). Each level adds a slot and lowers the customs risk. Needs Compound level 3."),
    b!("Boxing gym", 70.0, 1000.0, 450, 0.0, 0, 0.0, 260.0, None, 1, "", &[UT::Enforcer], None,
        "New crew get +8% health per gym level (up to +40%). Also trains enforcers."),
    b!("Chop shop", 72.0, 900.0, 380, 3.0, 0, 0.0, 260.0, None, 1, "", &[UT::Biker], None,
        "Strips stolen cars for cash (+$3/s per level) and trains bikers."),
    b!("Supply depot", 60.0, 800.0, 300, 0.0, 0, 0.0, 240.0, None, 1, "", &[], None,
        "Labs inside its ring fill your drug stock 30% faster per level."),
    b!("Camera post", 34.0, 400.0, 120, 0.0, 0, 0.0, 760.0, None, 1, "", &[], None,
        "An old pole camera. Everything is in sight without it these days."),
    b!("Mortar pit", 56.0, 1200.0, 700, 0.0, 0, 0.0, 700.0, None, 3, "", &[], Some((75.0, 650.0, 5.0)),
        "Very long range splash shells. Slow to reload. Needs Compound level 3."),
    b!("Spike strip", 40.0, 500.0, 60, 0.0, 0, 0.0, 120.0, None, 1, "", &[], None,
        "Enemies crossing it are slowed by half and get cut up. Drag to lay a line."),
    b!("Burner phone shop", 50.0, 600.0, 650, 0.0, 0, 0.0, 240.0, None, 1, "", &[], None,
        "Untraceable phones: +1 street deal slot."),
    b!("R&D lab", 76.0, 1000.0, 600, 0.0, 0, 0.0, 260.0, None, 1, "", &[], None,
        "Unlocks research (Empire > R&D): upgrades and new drug blends. More R&D labs and levels research faster."),
    b!("Mixing lab", 72.0, 900.0, 500, 0.0, 0, 0.0, 260.0, None, 1, "", &[], None,
        "Mixes two drugs from your stock into a researched blend worth far more. Pick the blend on the building."),
    b!("Sentry gun", 38.0, 800.0, 220, 0.0, 0, 0.0, 300.0, None, 1, "", &[], Some((7.0, 230.0, 0.22)),
        "Automatic twin gun on a swivel. Weak shots, very fast. Tier 1 defense."),
    b!("Flame turret", 46.0, 1300.0, 520, 0.0, 0, 0.0, 240.0, None, 2, "", &[], Some((10.0, 170.0, 0.9)),
        "Sprays fire that keeps burning on the ground. Shreds groups up close. Tier 2 defense."),
    b!("Shock coil", 46.0, 1200.0, 900, 0.0, 0, 0.0, 320.0, None, 3, "", &[], Some((34.0, 260.0, 1.6)),
        "Arcs lightning that jumps to 3 more enemies. Tier 3 defense."),
    b!("Rocket pod", 52.0, 1500.0, 1500, 0.0, 0, 0.0, 600.0, None, 4, "", &[], Some((60.0, 540.0, 2.4)),
        "Fires a pair of fast rockets that blast an area. Tier 4 defense."),
    b!("Fortress cannon", 70.0, 3200.0, 2800, 0.0, 0, 0.0, 820.0, None, 5, "", &[], Some((180.0, 760.0, 4.5)),
        "Huge armoured gun. Long range, massive blast. Tier 5 defense."),
    b!("Server room", 60.0, 800.0, 900, 0.0, 0, 0.0, 240.0, None, 2, "", &[], None,
        "Runs your dark web store (Empire > Dark Web): ship drugs and weapon crates to buyers around the world, or import product. Each level adds a slot and cuts the interception risk. Needs Compound level 2."),
    b!("Police precinct", 110.0, 5000.0, 0, 0.0, 0, 300.0, 520.0, None, 0, "", &[UT::Cop, UT::Swat], Some((26.0, 320.0, 0.8)),
        "City police headquarters. Raids anyone who draws too much heat."),
    b!("Crew academy", 80.0, 1400.0, 1200, 0.0, 0, 0.0, 260.0, None, 2, "", &[UT::Spy, UT::Courier, UT::Engineer], None,
        "Trains specialists: spies for covert ops, couriers for deals and outposts, engineers who repair and build. Also where you buy crew upgrades (Empire > Crew). Needs Compound level 2."),
    b!("Selling outpost", 58.0, 1200.0, 8000, 0.0, 0, 0.0, 300.0, None, 1, "", &[], None,
        "Your stall inside an ally's base. Sells your drug stock to their customers for clean cash, and is the base for sabotage plans (Empire > Outposts)."),
];

static UDEFS: [UDef; 13] = [
    UDef { name: "Thug", hp: 130.0, dmg: 11.0, range: 20.0, rate: 0.8, spd: 88.0, cost: 50, pop: 1, t: 4.0, r: 10.0, desc: "Cheap brawler with a bat." },
    UDef { name: "Biker", hp: 110.0, dmg: 9.0, range: 20.0, rate: 0.6, spd: 150.0, cost: 70, pop: 1, t: 4.0, r: 11.0, desc: "Fast raider on a dirt bike with a chain. Great for grabbing turf." },
    UDef { name: "Shooter", hp: 85.0, dmg: 13.0, range: 170.0, rate: 1.0, spd: 82.0, cost: 90, pop: 1, t: 5.0, r: 9.0, desc: "Pistol at range." },
    UDef { name: "Enforcer", hp: 460.0, dmg: 30.0, range: 22.0, rate: 1.1, spd: 64.0, cost: 240, pop: 2, t: 8.0, r: 14.0, desc: "Armored heavy with a sledgehammer. Soaks hits." },
    UDef { name: "Sniper", hp: 70.0, dmg: 42.0, range: 320.0, rate: 2.2, spd: 72.0, cost: 160, pop: 1, t: 6.0, r: 9.0, desc: "Out-ranges towers. Fragile up close." },
    UDef { name: "Firebug", hp: 95.0, dmg: 14.0, range: 150.0, rate: 2.0, spd: 80.0, cost: 140, pop: 1, t: 6.0, r: 10.0, desc: "Throws fire bottles that burn everything in a small area." },
    UDef { name: "Medic", hp: 90.0, dmg: 0.0, range: 110.0, rate: 1.0, spd: 86.0, cost: 120, pop: 1, t: 5.0, r: 9.0, desc: "Heals the most hurt crew nearby. Doesn't fight." },
    UDef { name: "Dr. Hollis Crane", hp: 650.0, dmg: 26.0, range: 150.0, rate: 0.9, spd: 96.0, cost: 0, pop: 0, t: 0.0, r: 14.0, desc: "" },
    UDef { name: "Patrol cop", hp: 120.0, dmg: 12.0, range: 170.0, rate: 1.0, spd: 92.0, cost: 0, pop: 0, t: 5.0, r: 10.0, desc: "City cop with a sidearm." },
    UDef { name: "SWAT officer", hp: 340.0, dmg: 20.0, range: 200.0, rate: 0.7, spd: 80.0, cost: 0, pop: 0, t: 8.0, r: 12.0, desc: "Armored tactical officer with a riot shield." },
    UDef { name: "Spy", hp: 80.0, dmg: 6.0, range: 120.0, rate: 1.2, spd: 120.0, cost: 400, pop: 1, t: 8.0, r: 9.0, desc: "Covert ops specialist. Each spy on an op cuts the odds of being spotted and doubles the loot." },
    UDef { name: "Courier", hp: 100.0, dmg: 0.0, range: 20.0, rate: 1.0, spd: 170.0, cost: 300, pop: 1, t: 6.0, r: 10.0, desc: "Moves product. Each courier makes deals pay +4% and outposts sell 10% faster (up to 10)." },
    UDef { name: "Engineer", hp: 140.0, dmg: 0.0, range: 90.0, rate: 1.0, spd: 90.0, cost: 350, pop: 1, t: 7.0, r: 10.0, desc: "Repairs your damaged buildings nearby for free and speeds up construction." },
];

// ---------- combined defenses ----------
pub struct Combo {
    pub a: BT,
    pub b: BT,
    pub d: BDef,
    /// how it shoots: 0 bullets, 1 chain lightning, 2 napalm rockets, 3 rail slug, 4 laced shells, 5 fire + shock
    pub kind: u8,
    pub col: Color,
}
macro_rules! cb {
    ($a:expr, $b:expr, $n:expr, $s:expr, $hp:expr, $cost:expr, $sight:expr, $atk:expr, $kind:expr, $col:expr, $d:expr) => {
        Combo { a: $a, b: $b, d: BDef { name: $n, s: $s, hp: $hp, cost: $cost, inc: 0.0, cap: 0, ter: 0.0, sight: $sight, smoke: None, req: 1, product: "", train: &[], atk: Some($atk), desc: $d, style: 0 }, kind: $kind, col: hex($col) }
    };
}
pub static COMBOS: [Combo; 8] = [
    cb!(BT::Sentry, BT::Shock, "Tesla gatling", 52.0, 2200.0, 600, 340.0, (16.0, 280.0, 0.45), 1, 0x7fd8ff, "Sentry + Shock coil: rapid lightning that jumps between enemies."),
    cb!(BT::Flamer, BT::Rocket, "Napalm pod", 60.0, 2800.0, 900, 600.0, (70.0, 560.0, 2.2), 2, 0xff7a2a, "Flame turret + Rocket pod: rockets that leave burning ground."),
    cb!(BT::Bunker, BT::Sentry, "Pillbox MG", 54.0, 3600.0, 400, 320.0, (14.0, 260.0, 0.2), 0, 0xd8b040, "Shotgun bunker + Sentry gun: a tough bunker with a fast twin gun."),
    cb!(BT::Nest, BT::Cannon, "Rail cannon", 70.0, 3800.0, 1600, 1000.0, (320.0, 950.0, 4.0), 3, 0x9a7aff, "Sniper nest + Fortress cannon: a slug that crosses the whole screen."),
    cb!(BT::Launcher, BT::Mortar, "Laced artillery", 62.0, 2600.0, 800, 800.0, (110.0, 760.0, 3.6), 4, 0xff5ad1, "Laced launcher + Mortar pit: long-range shells with a laced cloud."),
    cb!(BT::Tower, BT::Shock, "Storm spire", 50.0, 2400.0, 700, 420.0, (40.0, 360.0, 1.1), 1, 0xbfe6ff, "Lookout tower + Shock coil: tall coil with long lightning reach."),
    cb!(BT::Flamer, BT::Shock, "Plasma torch", 54.0, 2500.0, 800, 300.0, (26.0, 230.0, 0.7), 5, 0xff9df0, "Flame turret + Shock coil: burning, arcing plasma."),
    cb!(BT::Tower, BT::Sentry, "Watchtower MG", 46.0, 2000.0, 300, 420.0, (12.0, 330.0, 0.25), 0, 0xfff0a0, "Lookout tower + Sentry gun: long-range rapid fire."),
];
pub fn combo_of(a: BT, b: BT) -> Option<u8> {
    COMBOS.iter().position(|c| (c.a == a && c.b == b) || (c.a == b && c.b == a)).map(|i| i as u8)
}

// ---------- lab boosts ----------
pub struct Boost {
    pub name: &'static str,
    pub desc: &'static str,
    /// cost as a multiple of the lab's price
    pub mult: f32,
}
/// v8: three big boosts instead of six small ones. Pricier, and you can put one on every lab at once.
pub const BOOSTS: [Boost; 3] = [
    Boost { name: "Pro equipment", desc: "+40% income", mult: 3.0 },
    Boost { name: "Night shift", desc: "+60% stock output", mult: 2.4 },
    Boost { name: "Lockdown kit", desc: "+60% health and no police heat", mult: 2.6 },
];

pub const NUKE_COST: f32 = 10_000_000.0;

// ---------- biomes and gang types ----------
pub struct GType {
    pub name: &'static str,
    pub desc: &'static str,
    /// training weights for Thug, Biker, Shooter, Enforcer, Sniper, Firebug, Medic
    pub mix: [f32; 7],
    /// extra defenses and walls
    pub fort: f32,
    /// extra labs
    pub labs: f32,
}
pub const GTYPES: [GType; 5] = [
    GType { name: "Street crew", desc: "lots of cheap brawlers", mix: [1.6, 1.0, 1.0, 0.7, 0.6, 0.8, 0.8], fort: 0.8, labs: 1.0 },
    GType { name: "Biker club", desc: "fast raids on bikes", mix: [0.8, 2.4, 0.8, 1.0, 0.5, 0.8, 0.7], fort: 0.8, labs: 0.9 },
    GType { name: "Cartel", desc: "rich, shooters and snipers", mix: [0.6, 0.7, 1.6, 1.0, 1.6, 0.7, 1.0], fort: 1.2, labs: 1.4 },
    GType { name: "Syndicate", desc: "heavies behind thick walls", mix: [0.7, 0.6, 1.0, 2.0, 0.9, 0.6, 1.2], fort: 1.8, labs: 1.0 },
    GType { name: "Smugglers", desc: "firebugs and hit-and-run", mix: [0.8, 1.4, 1.0, 0.7, 0.8, 2.0, 0.8], fort: 1.0, labs: 1.2 },
];
pub struct Biome {
    pub name: &'static str,
    pub desc: &'static str,
    pub tint: Color,
    pub gangs: [&'static str; 6],
    pub types: [usize; 6],
}
pub const BIOMES: [Biome; 4] = [
    Biome { name: "Harbor City", desc: "Rainy port town. Docks, smugglers and old money.", tint: Color::new(0.1, 0.3, 0.4, 0.12),
        gangs: ["Red Fang Syndicate", "Violet Kings", "Gold Hand Cartel", "Blue Tide Crew", "Ashen Saints", "Coral Snakes"], types: [3, 0, 2, 4, 3, 4] },
    Biome { name: "Dust Valley", desc: "Desert border town. Bikers and cartels.", tint: Color::new(0.75, 0.55, 0.25, 0.22),
        gangs: ["Red Mesa Riders", "Violet Scorpions", "Gold Dust Cartel", "Blue Coyotes", "Bone Saints", "Rust Vipers"], types: [1, 0, 2, 1, 2, 4] },
    Biome { name: "Frostline", desc: "Snowed-in northern city. Tough syndicates.", tint: Color::new(0.85, 0.92, 1.0, 0.18),
        gangs: ["Red Wolves", "Violet Frost", "Gold Furs", "Blue Ice Crew", "White Saints", "Copper Bears"], types: [3, 0, 3, 1, 2, 3] },
    Biome { name: "Jungle Port", desc: "Hot, wet river port. Smugglers everywhere.", tint: Color::new(0.2, 0.55, 0.2, 0.1),
        gangs: ["Red Macaws", "Violet Orchids", "Gold Jaguars", "Blue River Crew", "Ash Monkeys", "Coral Pythons"], types: [4, 0, 2, 4, 1, 0] },
];
static BIOME_ID: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub fn biome() -> usize {
    BIOME_ID.load(std::sync::atomic::Ordering::Relaxed)
}
pub fn set_biome(b: usize) {
    BIOME_ID.store(b.min(BIOMES.len() - 1), std::sync::atomic::Ordering::Relaxed);
}
/// A gang's display name in the current city.
pub fn fname(f: usize) -> &'static str {
    if (1..NG).contains(&f) { BIOMES[biome()].gangs[f - 1] } else { FAC[f].name }
}
pub fn gtype(f: usize) -> &'static GType {
    if (1..NG).contains(&f) { &GTYPES[BIOMES[biome()].types[f - 1]] } else { &GTYPES[0] }
}

pub const FLASK_RANGE: f32 = 450.0;
pub const FLASK_R: f32 = 95.0;
pub const AURA: f32 = 260.0;
pub const STASH_R: f32 = 240.0;
pub const CLINIC_R: f32 = 230.0;
pub const FIRE_R: f32 = 55.0;
pub const RANKS: [i32; 3] = [3, 7, 12];
pub const BOMB_CD: f32 = 18.0;
pub const BOMB_R: f32 = 120.0;
pub const BOMB_HQ_RANGE: f32 = 750.0;
pub const BOMB_LAUNCHER_RANGE: f32 = 550.0;
pub const LOB_R: f32 = 70.0;
pub const CRYSTAL: BT = BT::Lab(1);

impl BT {
    pub fn d(self) -> &'static BDef {
        match self {
            BT::Lab(i) => &LABS[i as usize],
            BT::Hq => &BDEFS[0],
            BT::Safe => &BDEFS[1],
            BT::Crew => &BDEFS[2],
            BT::Armory => &BDEFS[3],
            BT::Clinic => &BDEFS[4],
            BT::Pawn => &BDEFS[5],
            BT::Stash => &BDEFS[6],
            BT::Outpost => &BDEFS[7],
            BT::Tower => &BDEFS[8],
            BT::Bunker => &BDEFS[9],
            BT::Nest => &BDEFS[10],
            BT::Launcher => &BDEFS[11],
            BT::Wall => &BDEFS[12],
            BT::Front(i) => &FRONTS[i as usize],
            BT::Airstrip => &BDEFS[13],
            BT::Port => &BDEFS[14],
            BT::Gym => &BDEFS[15],
            BT::ChopShop => &BDEFS[16],
            BT::Depot => &BDEFS[17],
            BT::Camera => &BDEFS[18],
            BT::Mortar => &BDEFS[19],
            BT::Spikes => &BDEFS[20],
            BT::Phone => &BDEFS[21],
            BT::Rnd => &BDEFS[22],
            BT::Mixer => &BDEFS[23],
            BT::Sentry => &BDEFS[24],
            BT::Flamer => &BDEFS[25],
            BT::Shock => &BDEFS[26],
            BT::Rocket => &BDEFS[27],
            BT::Cannon => &BDEFS[28],
            BT::Server => &BDEFS[29],
            BT::Precinct => &BDEFS[30],
            BT::Combo(i) => &COMBOS[i as usize].d,
            BT::Academy => &BDEFS[31],
            BT::Market => &BDEFS[32],
            BT::Lux(i) => &LUXURY[i as usize].d,
        }
    }
    pub fn is_lab(self) -> bool {
        !self.d().product.is_empty()
    }
}
impl UT {
    pub fn d(self) -> &'static UDef {
        if self == UT::Chem {
            return &LEADERS[leader()].u;
        }
        &UDEFS[self as usize]
    }
}

// ---------- v8: playable leaders (all original characters) ----------
pub struct Leader {
    /// short name used in toasts
    pub short: &'static str,
    pub kind: &'static str,
    pub u: UDef,
    pub col: Color,
    /// what their special (Q) is called
    pub ability: &'static str,
    pub blurb: &'static str,
    pub perks: &'static str,
    pub lab_inc: f32,
    pub hp: f32,
    pub dmg: f32,
    pub deal_pay: f32,
    pub train: f32,
    pub wash: f32,
    pub land: f32,
    pub heat: f32,
    pub bomb_cd: f32,
    /// how they finish a rival boss: 0 gun, 1 thrown flask, 2 melee swing, 3 taser arc
    pub kill: u8,
}
macro_rules! ud {
    ($n:expr, $hp:expr, $dmg:expr, $range:expr, $rate:expr, $spd:expr, $r:expr) => {
        UDef { name: $n, hp: $hp, dmg: $dmg, range: $range, rate: $rate, spd: $spd, cost: 0, pop: 0, t: 0.0, r: $r, desc: "" }
    };
}
pub static LEADERS: [Leader; 6] = [
    Leader { short: "Dr. Crane", kind: "The Scientist", u: ud!("Dr. Hollis Crane", 650.0, 26.0, 150.0, 0.9, 96.0, 14.0), col: hex(0xff8a1f), ability: "acid flask",
        blurb: "Bald chemist in an orange hazmat suit. Throws acid flasks.", perks: "Labs earn +15%. Lab boosts cost 20% less.",
        lab_inc: 1.15, hp: 1.0, dmg: 1.0, deal_pay: 1.0, train: 1.0, wash: 1.0, land: 1.0, heat: 1.0, bomb_cd: 1.0, kill: 1 },
    Leader { short: "Sgt. Kessler", kind: "The Soldier", u: ud!("Sgt. Rhea Kessler", 820.0, 30.0, 240.0, 0.75, 92.0, 14.0), col: hex(0x9bb45a), ability: "frag grenade",
        blurb: "Ex-army sergeant in olive fatigues and a beret. Long-range rifle.", perks: "Crew deal +15% damage and have +10% health. Grenade recharges 20% faster.",
        lab_inc: 1.0, hp: 1.10, dmg: 1.15, deal_pay: 1.0, train: 1.0, wash: 1.0, land: 1.0, heat: 1.0, bomb_cd: 0.8, kill: 0 },
    Leader { short: "Two-Tone", kind: "The Gangster", u: ud!("Tommy \"Two-Tone\" Vasquez", 600.0, 18.0, 175.0, 0.45, 104.0, 13.0), col: hex(0xd8c070), ability: "molotov",
        blurb: "Old-school street boss in a pinstripe suit and fedora. Twin pistols.", perks: "Deals pay +20%. Training crew costs 20% less.",
        lab_inc: 1.0, hp: 1.0, dmg: 1.0, deal_pay: 1.20, train: 0.8, wash: 1.0, land: 1.0, heat: 1.0, bomb_cd: 1.0, kill: 0 },
    Leader { short: "Quill", kind: "The Hacker", u: ud!("Mara Quill", 520.0, 34.0, 210.0, 1.3, 110.0, 12.0), col: hex(0x5be0ff), ability: "EMP charge",
        blurb: "Hooded hacker with a neon visor. Fires a taser arc.", perks: "Laundering +30%. Police heat builds 30% slower.",
        lab_inc: 1.0, hp: 1.0, dmg: 1.0, deal_pay: 1.0, train: 1.0, wash: 1.30, land: 1.0, heat: 0.7, bomb_cd: 1.0, kill: 3 },
    Leader { short: "Big Otis", kind: "The Bruiser", u: ud!("\"Big\" Otis Brandt", 1500.0, 60.0, 28.0, 1.0, 88.0, 17.0), col: hex(0xc0503a), ability: "keg bomb",
        blurb: "Huge biker in a leather vest. Fights up close with a sledgehammer.", perks: "Crew have +20% health. Huge health and melee hits.",
        lab_inc: 1.0, hp: 1.20, dmg: 1.0, deal_pay: 1.0, train: 1.0, wash: 1.0, land: 1.0, heat: 1.0, bomb_cd: 1.0, kill: 2 },
    Leader { short: "Ms. Hale", kind: "The Tycoon", u: ud!("Vivienne Hale", 480.0, 22.0, 165.0, 0.8, 100.0, 13.0), col: hex(0xf0f0f0), ability: "car bomb",
        blurb: "Corporate shark in a white suit. Gold-plated pistol.", perks: "Land costs 25% less. Labs +10%, deals +10%, laundering +15%.",
        lab_inc: 1.10, hp: 1.0, dmg: 1.0, deal_pay: 1.10, train: 1.0, wash: 1.15, land: 0.75, heat: 1.0, bomb_cd: 1.0, kill: 0 },
];
static LEADER_ID: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub fn leader() -> usize {
    LEADER_ID.load(std::sync::atomic::Ordering::Relaxed)
}
pub fn set_leader(i: usize) {
    LEADER_ID.store(i.min(LEADERS.len() - 1), std::sync::atomic::Ordering::Relaxed);
}
pub fn ldr() -> &'static Leader {
    &LEADERS[leader()]
}

pub struct Fac {
    pub name: &'static str,
    pub c: Color,
    pub d: Color,
}
pub static FAC: [Fac; NF] = [
    Fac { name: "Your outfit", c: hex(0x8dff5a), d: hex(0x2c5e16) },
    Fac { name: "Red Fang Syndicate", c: hex(0xff4d5e), d: hex(0x6e1520) },
    Fac { name: "Violet Kings", c: hex(0xb36bff), d: hex(0x43206e) },
    Fac { name: "Gold Hand Cartel", c: hex(0xffc63d), d: hex(0x6e5010) },
    Fac { name: "Blue Tide Crew", c: hex(0x46b8ff), d: hex(0x123e66) },
    Fac { name: "Ashen Saints", c: hex(0xd8d8d8), d: hex(0x4a4a4a) },
    Fac { name: "Coral Snakes", c: hex(0xff8a3d), d: hex(0x6e3210) },
    Fac { name: "City Police", c: hex(0x4f8cff), d: hex(0x16234a) },
];
pub const HOMES: [(f32, f32); NG] = [
    (2000.0, 10800.0),
    (10800.0, 10800.0),
    (2000.0, 2000.0),
    (10800.0, 2000.0),
    (6400.0, 1800.0),
    (11000.0, 6400.0),
    (1800.0, 6400.0),
];
pub const TURFS: [(&str, f32, f32); 24] = [
    ("Motel strip", 4200.0, 8600.0),
    ("Scrapyard", 8600.0, 8600.0),
    ("Overpass", 4200.0, 4200.0),
    ("Night market", 8600.0, 4200.0),
    ("Rail yard", 6400.0, 11400.0),
    ("Cinema row", 6400.0, 3800.0),
    ("Bus depot", 3600.0, 6400.0),
    ("Dock 9", 9200.0, 6400.0),
    ("Grand Plaza", 6400.0, 6400.0),
    ("Strip club", 6400.0, 8800.0),
    ("Car lot", 6400.0, 5000.0),
    ("Junction", 5000.0, 6400.0),
    ("Bowling alley", 7800.0, 6400.0),
    ("Roadhouse", 2600.0, 8400.0),
    ("Truck stop", 10200.0, 8400.0),
    ("Water tower", 4000.0, 2400.0),
    ("Sawmill", 8800.0, 2400.0),
    ("Drive-in", 4400.0, 11400.0),
    ("Marina", 8400.0, 11400.0),
    ("Mining camp", 1200.0, 4200.0),
    ("Fish market", 11600.0, 4200.0),
    ("Power plant", 11800.0, 11800.0),
    ("Trailer park", 1000.0, 1000.0),
    ("Racetrack", 11600.0, 9000.0),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Diff {
    Easy,
    Normal,
    Hard,
}
pub struct DiffDef {
    pub name: &'static str,
    /// health and damage multiplier for rival crews
    pub bot: f32,
    /// guaranteed quiet seconds after a raid on you ends
    pub rest: f32,
    pub inc: f32,
    pub first: f32,
    pub bld: f32,
    pub gap: f32,
}
impl Diff {
    pub fn d(self) -> DiffDef {
        match self {
            Diff::Easy => DiffDef { name: "Easy", bot: 0.62, rest: 150.0, inc: 0.7, first: 260.0, bld: 0.7, gap: 150.0 },
            Diff::Normal => DiffDef { name: "Normal", bot: 0.78, rest: 100.0, inc: 0.9, first: 180.0, bld: 1.0, gap: 120.0 },
            Diff::Hard => DiffDef { name: "Hard", bot: 0.92, rest: 65.0, inc: 1.35, first: 120.0, bld: 1.35, gap: 90.0 },
        }
    }
}

pub const ACID: Color = hex(0x8dff5a);
pub const HERO_ORANGE: Color = hex(0xff8a1f);
pub const INK: Color = hex(0xeef3e8);
pub const MUTED: Color = hex(0x9aa59a);
pub const BAD: Color = hex(0xff4d5e);
pub const fn c(h: u32) -> Color {
    hex(h)
}

// ---------- storefronts (money laundering) ----------
macro_rules! fr {
    ($n:expr, $cost:expr, $hp:expr, $inc:expr, $st:expr, $d:expr) => {
        BDef { name: $n, s: 76.0, hp: $hp, cost: $cost, inc: $inc, cap: 0, ter: 230.0, sight: 300.0, smoke: None, req: 1, product: "", train: &[], atk: None, desc: $d, style: $st }
    };
}
pub static FRONTS: [BDef; 10] = [
    fr!("Laundromat", 900, 900.0, 1.0, 0, "Washes dirty deal money. Also claims turf around it."),
    fr!("Taco truck lot", 800, 800.0, 1.0, 1, "Cash business. Washes a little dirty money."),
    fr!("Nail salon", 1100, 900.0, 1.5, 2, "Washes dirty deal money. Also claims turf around it."),
    fr!("Car wash", 1400, 1100.0, 2.0, 3, "The classic. Washes dirty deal money fast."),
    fr!("Pizzeria", 1800, 1100.0, 2.5, 4, "Washes dirty deal money. Also claims turf around it."),
    fr!("Tanning salon", 2000, 1000.0, 2.5, 5, "Washes dirty deal money. Also claims turf around it."),
    fr!("Arcade", 2400, 1300.0, 3.0, 6, "Coin-op cash machine. Washes a lot of dirty money."),
    fr!("Nightclub", 4000, 1600.0, 5.0, 7, "Huge cash flow. Washes dirty money very fast."),
    fr!("Real estate office", 5500, 1500.0, 6.0, 8, "Washes huge sums through property deals."),
    fr!("Casino", 8000, 2200.0, 9.0, 9, "The big one. Washes a fortune every minute."),
];
/// Dirty dollars per second each front washes at level 1.
pub const FRONT_WASH: [f32; 10] = [7.0, 6.0, 8.0, 11.0, 13.0, 14.0, 17.0, 26.0, 33.0, 48.0];
/// Fraction a front skims off the dirty money it washes; the Compound alone takes a much bigger cut.
pub const FRONT_CUT: f32 = 0.1;
pub const HQ_WASH: f32 = 4.0;
pub const HQ_CUT: f32 = 0.45;

// ---------- drug deals ----------
/// Street value of one unit of a lab's product (deals pay a multiple of this).
pub fn unit_price(lab: usize) -> f32 {
    let d = &LABS[lab];
    d.inc * 2.0 + d.req as f32 * 2.0
}
pub const BUYERS: [&str; 10] = [
    "Dockside crew", "College kids", "Uptown club promoter", "Out-of-town wholesaler", "Biker chapter",
    "Port connect", "Rave organizer", "Suburban dealer", "Trucker network", "Overseas middleman",
];

// ---------- reputation (empire level) ----------
/// Total rep XP needed to reach level `l` (level 1 needs 0).
pub fn rep_need(l: u32) -> f32 {
    if l <= 1 { 0.0 } else { 160.0 * ((l - 1) as f32).powf(2.0) }
}
pub const REP_MAX: u32 = 40;
pub const REP_TITLES: [&str; 40] = [
    "Corner boy", "Hustler", "Runner", "Cook", "Supplier", "Shot caller", "Plug", "Lieutenant", "Captain", "Boss",
    "Underboss", "Distributor", "Importer", "Baron", "Overlord", "Don", "Godfather", "Lab Lord", "Legend", "Kingpin",
    "Shadow broker", "Cartel partner", "Port king", "Night mayor", "Untouchable", "Old money", "Power broker", "Puppet master", "Tycoon", "Magnate",
    "Crime lord", "Empire builder", "Myth", "Ghost", "Emperor", "Titan", "Dynasty", "Icon", "Immortal", "The Chemist's Heir",
];
/// Perk unlocked at each level (index = level).
pub const REP_PERKS: [&str; 41] = [
    "", "",
    "+10% lab income",
    "2nd deal slot. Compound level 2 can be bought",
    "+10% crew health",
    "Laced bomb recharges 25% faster",
    "Compound level 3 can be bought. Deals pay +15%",
    "+10% crew damage",
    "3rd deal slot",
    "+15% lab income",
    "Bigger deals (+40% size)",
    "Crew train 25% faster",
    "+10% crew health",
    "Deals pay +15%. Fronts wash 25% faster",
    "+10% crew damage",
    "4th deal slot",
    "+15% lab income",
    "Laced bomb recharges 25% faster",
    "Bigger deals (+40% size). Fronts wash 25% faster",
    "+10% crew health and damage",
    "Kingpin: +25% to all income",
    "+15% lab income",
    "Deals pay +20%",
    "+15% crew health",
    "5th deal slot",
    "Land costs 25% less",
    "+20% lab income",
    "Fronts wash 50% faster",
    "+15% crew damage",
    "Bigger deals (+50% size)",
    "+20% to all income",
    "Crew train 25% faster",
    "Deals pay +25%",
    "+20% lab income",
    "6th deal slot",
    "+15% crew health and damage",
    "Land costs 25% less",
    "+25% lab income",
    "Deals pay +25%. Bigger deals (+50% size)",
    "+20% crew health and damage",
    "The Chemist's Heir: +50% to all income",
];
/// Rep level needed to buy each Compound level.
/// highest level a building can reach (the Compound caps everything else)
pub const MAX_LVL: u8 = 20;
/// Rep needed to buy Compound level `l + 1` (from level `l`).
pub fn hq_rep(l: u8) -> u32 {
    if l < 5 { [0, 3, 6, 10, 14][l as usize] } else { (14.0 + (l as f32 - 4.0) * 1.75).round() as u32 }
}
/// Price of Compound level `l + 1`.
pub fn hq_up(l: u8) -> i32 {
    if l < 5 { [0, 700, 1600, 3200, 6000][l as usize] } else { (6000.0 * 1.62f32.powi(l as i32 - 4)).round() as i32 }
}

#[derive(Clone, Copy, Default)]
pub struct RepMods {
    pub land: f32,
    pub lab_inc: f32,
    pub hp: f32,
    pub dmg: f32,
    pub deal_pay: f32,
    pub deal_size: f32,
    pub slots: usize,
    pub bomb_cd: f32,
    pub train: f32,
    pub wash: f32,
    pub all_inc: f32,
}
pub fn rep_mods(l: u32) -> RepMods {
    let mut m = RepMods { land: 1.0, lab_inc: 1.0, hp: 1.0, dmg: 1.0, deal_pay: 1.0, deal_size: 1.0, slots: 1, bomb_cd: 1.0, train: 1.0, wash: 1.0, all_inc: 1.0 };
    for k in 2..=l.min(REP_MAX) {
        match k {
            2 => m.lab_inc += 0.10,
            3 => m.slots += 1,
            4 | 12 => m.hp += 0.10,
            5 | 17 => m.bomb_cd *= 0.75,
            6 => m.deal_pay += 0.15,
            7 | 14 => m.dmg += 0.10,
            8 | 15 => m.slots += 1,
            9 | 16 => m.lab_inc += 0.15,
            10 => m.deal_size += 0.4,
            11 => m.train *= 0.75,
            13 => { m.deal_pay += 0.15; m.wash += 0.25 }
            18 => { m.deal_size += 0.4; m.wash += 0.25 }
            19 => { m.hp += 0.10; m.dmg += 0.10 }
            20 => m.all_inc += 0.25,
            21 | 33 => m.lab_inc += if k == 21 { 0.15 } else { 0.2 },
            22 => m.deal_pay += 0.2,
            23 => m.hp += 0.15,
            24 | 34 => m.slots += 1,
            25 | 36 => m.land *= 0.75,
            26 => m.lab_inc += 0.2,
            27 => m.wash += 0.5,
            28 => m.dmg += 0.15,
            29 => m.deal_size += 0.5,
            30 => m.all_inc += 0.2,
            31 => m.train *= 0.75,
            32 => m.deal_pay += 0.25,
            35 => { m.hp += 0.15; m.dmg += 0.15 }
            37 => m.lab_inc += 0.25,
            38 => { m.deal_pay += 0.25; m.deal_size += 0.5 }
            39 => { m.hp += 0.2; m.dmg += 0.2 }
            40 => m.all_inc += 0.5,
            _ => {}
        }
    }
    m
}

// ---------- overseas shipping ----------
pub const COUNTRIES: [&str; 10] = ["Canada", "Mexico", "the Netherlands", "Japan", "Australia", "Brazil", "the UK", "Germany", "Thailand", "South Africa"];

// ---------- hits on rival leadership ----------
pub struct Hitman {
    pub name: &'static str,
    pub cost: f32,
    pub odds: f32,
    pub time: f32,
    pub desc: &'static str,
}
pub const HITMEN: [Hitman; 3] = [
    Hitman { name: "Street hitter", cost: 6000.0, odds: 0.55, time: 35.0, desc: "Cheap and sloppy." },
    Hitman { name: "Mafia button man", cost: 15000.0, odds: 0.75, time: 45.0, desc: "Old-school family pro." },
    Hitman { name: "The Cleaner", cost: 35000.0, odds: 0.92, time: 55.0, desc: "Never misses. Never seen." },
];
pub struct HitTarget {
    pub name: &'static str,
    pub cost_mult: f32,
    pub odds_pen: f32,
    pub desc: &'static str,
}
pub const HIT_TARGETS: [HitTarget; 3] = [
    HitTarget { name: "Lieutenant", cost_mult: 1.0, odds_pen: 0.0, desc: "Their income drops 60% for 2.5 min and they lose a quarter of their cash." },
    HitTarget { name: "Head cook", cost_mult: 1.3, odds_pen: 0.05, desc: "Their labs go dark for 2.5 min. Shortage pushes up prices for their drugs, so your deals pay more." },
    HitTarget { name: "The Boss", cost_mult: 3.0, odds_pen: 0.15, desc: "The gang is leaderless for 2 min (no building, training or raids) and loses its cash, then a new boss takes over." },
];

pub const GYM_R: f32 = 0.0;
pub const DEPOT_R: f32 = 260.0;
pub const SPIKE_R: f32 = 34.0;

// ---------- research ----------
pub struct Tech {
    pub name: &'static str,
    pub desc: &'static str,
    pub cost: f32,
    pub time: f32,
    /// index of a tech that must be researched first
    pub needs: Option<usize>,
}
pub const TECHS: [Tech; 14] = [
    Tech { name: "Grow lights", desc: "Tier 1 labs produce 20% more cash and stock.", cost: 600.0, time: 40.0, needs: None },
    Tech { name: "Industrial presses", desc: "Tier 2 labs produce 20% more.", cost: 1600.0, time: 60.0, needs: Some(0) },
    Tech { name: "Clean room", desc: "Tier 3 labs produce 20% more.", cost: 3500.0, time: 80.0, needs: Some(1) },
    Tech { name: "Street purity", desc: "Street and overseas deals pay 12% more.", cost: 1200.0, time: 50.0, needs: None },
    Tech { name: "Hidden compartments", desc: "Customs seizures 40% less likely.", cost: 2200.0, time: 60.0, needs: Some(3) },
    Tech { name: "Shell companies", desc: "Fronts wash money 30% faster.", cost: 1800.0, time: 55.0, needs: None },
    Tech { name: "Lawyer on retainer", desc: "Police raids on fronts 45% less likely.", cost: 2000.0, time: 55.0, needs: Some(5) },
    Tech { name: "Kevlar vests", desc: "New crew get +12% health.", cost: 1400.0, time: 50.0, needs: None },
    Tech { name: "Better hardware", desc: "Crew deal 12% more damage.", cost: 1800.0, time: 55.0, needs: Some(7) },
    Tech { name: "Recruiters", desc: "Crew train 25% faster.", cost: 1000.0, time: 45.0, needs: None },
    Tech { name: "Encrypted phones", desc: "+1 street deal slot.", cost: 2500.0, time: 60.0, needs: Some(3) },
    Tech { name: "Bulk mixing", desc: "Mixing labs work twice as fast.", cost: 2400.0, time: 60.0, needs: None },
    Tech { name: "Reinforced walls", desc: "All your buildings get +25% health when built or upgraded.", cost: 1500.0, time: 50.0, needs: None },
    Tech { name: "Cartel connections", desc: "Overseas offers are 40% bigger and pay 15% more.", cost: 5000.0, time: 90.0, needs: Some(4) },
];
pub mod tech {
    pub const T1: usize = 0;
    pub const T2: usize = 1;
    pub const T3: usize = 2;
    pub const PURITY: usize = 3;
    pub const HIDDEN: usize = 4;
    pub const SHELL: usize = 5;
    pub const LAWYER: usize = 6;
    pub const KEVLAR: usize = 7;
    pub const GUNS: usize = 8;
    pub const RECRUIT: usize = 9;
    pub const PHONES: usize = 10;
    pub const MIXING: usize = 11;
    pub const WALLS: usize = 12;
    pub const CARTEL: usize = 13;
}

/// A made-up house blend: two products from your stock mixed into one branded product.
pub struct Blend {
    pub name: &'static str,
    pub a: usize,
    pub b: usize,
    pub mult: f32,
    pub color: Color,
}
pub const BLENDS: [Blend; 12] = [
    Blend { name: "Purple Static", a: 0, b: 13, mult: 2.2, color: hex(0xb05aff) },
    Blend { name: "Neon Haze", a: 1, b: 10, mult: 2.3, color: hex(0xff6ae0) },
    Blend { name: "Moonbeam", a: 2, b: 9, mult: 2.4, color: hex(0xc8d8ff) },
    Blend { name: "Lazy River", a: 7, b: 12, mult: 2.2, color: hex(0x5ac8ff) },
    Blend { name: "Gold Rush", a: 4, b: 20, mult: 2.6, color: hex(0xffd84a) },
    Blend { name: "Cloud Nine", a: 5, b: 21, mult: 2.5, color: hex(0xe8f4ff) },
    Blend { name: "Jungle Juice", a: 3, b: 25, mult: 2.5, color: hex(0x3fbf5a) },
    Blend { name: "Static Shock", a: 11, b: 23, mult: 2.4, color: hex(0xffa020) },
    Blend { name: "Desert Bloom", a: 14, b: 26, mult: 2.8, color: hex(0xffb27a) },
    Blend { name: "Green Fairy Dust", a: 15, b: 22, mult: 2.8, color: hex(0x9dff6a) },
    Blend { name: "Honey Drip", a: 16, b: 17, mult: 2.3, color: hex(0xffc83d) },
    Blend { name: "Red Line", a: 6, b: 27, mult: 2.3, color: hex(0xff3b5a) },
];
/// Products: 0..LABS are lab drugs, then the blends, then v8 custom variants you invent.
pub const NBASE: usize = 42 + 12;
pub const NCUST: usize = 8;
pub const NPROD: usize = NBASE + NCUST;
pub fn prod_name(i: usize) -> &'static str {
    if i < LABS.len() {
        LABS[i].product
    } else if i < NBASE {
        BLENDS[i - LABS.len()].name
    } else {
        custom(i - NBASE).map(|c| c.name).unwrap_or("(empty)")
    }
}
pub fn prod_color(i: usize) -> Color {
    if i < LABS.len() {
        LABS[i].smoke.unwrap_or(WHITE)
    } else if i < NBASE {
        BLENDS[i - LABS.len()].color
    } else {
        custom(i - NBASE).map(|c| c.color).unwrap_or(WHITE)
    }
}
pub fn prod_price(i: usize) -> f32 {
    if i < LABS.len() {
        unit_price(i)
    } else if i < NBASE {
        let b = &BLENDS[i - LABS.len()];
        (unit_price(b.a) + unit_price(b.b)) * b.mult
    } else {
        custom(i - NBASE).map(|c| (prod_price(c.a) + prod_price(c.b)) * c.mult).unwrap_or(0.0)
    }
}

// ---------- v8: custom variants (game-abstract: two products, a cut and a finish) ----------
#[derive(Clone, Copy)]
pub struct Custom {
    pub name: &'static str,
    pub a: usize,
    pub b: usize,
    pub cut: u8,
    pub fin: u8,
    pub mult: f32,
    pub speed: f32,
    pub color: Color,
}
/// (name, price x, mixing speed x, note)
pub const CUTS: [(&str, f32, f32, &str); 4] = [
    ("Balanced", 1.0, 1.0, "No trade-offs."),
    ("Pure", 1.35, 0.65, "Top shelf: sells high, mixes slow."),
    ("Stretched", 0.8, 1.7, "Cheap and fast: floods the street."),
    ("Designer", 1.2, 0.9, "Flashy and pricey, but sales draw heat."),
];
/// (name, price x, speed x, invention cost x, word used in names)
pub const FINISHES: [(&str, f32, f32, f32, &str); 4] = [
    ("Pressed tabs", 1.1, 1.0, 1.0, "Tabs"),
    ("Shards", 1.15, 0.95, 1.1, "Shards"),
    ("Drops", 1.05, 1.2, 1.0, "Drops"),
    ("Branded bricks", 1.25, 0.9, 1.5, "Bricks"),
];
pub const MIX_WORDS: [&str; 24] = [
    "Velvet", "Comet", "Midnight", "Voltage", "Halo", "Riptide", "Ember", "Static", "Nova", "Cobalt", "Phantom", "Saffron",
    "Glacier", "Thunder", "Orchid", "Neon", "Onyx", "Mirage", "Solar", "Venom", "Aurora", "Blitz", "Cherry", "Zero",
];
static CUSTOMS: std::sync::RwLock<[Option<Custom>; NCUST]> = std::sync::RwLock::new([None; NCUST]);
pub fn custom(k: usize) -> Option<Custom> {
    CUSTOMS.read().ok().and_then(|v| v.get(k).copied().flatten())
}
pub fn set_custom(k: usize, c: Option<Custom>) {
    if let Ok(mut v) = CUSTOMS.write() {
        if k < NCUST {
            v[k] = c;
        }
    }
}
pub fn blend_tier(i: usize) -> u8 {
    LABS[BLENDS[i].a].req.max(LABS[BLENDS[i].b].req)
}
pub fn blend_cost(i: usize) -> f32 {
    ((unit_price(BLENDS[i].a) + unit_price(BLENDS[i].b)) * 70.0 / 50.0).round() * 50.0
}


// ---------- v7: land, luxury, events, crew upgrades ----------
/// Land is sold by city block (ROAD x ROAD).
pub const LN: usize = (WW / ROAD) as usize;
/// How rich a block of the city is, 0.6..1.6: richer toward the middle and the waterfront, with some noise.
pub fn richness(bx: usize, by: usize) -> f32 {
    let (cx, cy) = (bx as f32 + 0.5 - LN as f32 / 2.0, by as f32 + 0.5 - LN as f32 / 2.0);
    let center = 1.0 - (cx.hypot(cy) / (LN as f32 * 0.7)).min(1.0);
    let mut h = (bx as u32).wrapping_mul(73856093) ^ (by as u32).wrapping_mul(19349663) ^ 0x5bd1e995;
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1e995);
    h ^= h >> 15;
    let n = (h % 1000) as f32 / 1000.0;
    0.6 + center * 0.7 + n * 0.3
}
pub fn land_word(r: f32) -> &'static str {
    if r > 1.3 { "prime" } else if r > 1.05 { "rich" } else if r > 0.85 { "average" } else { "poor" }
}

pub struct Lux {
    pub d: BDef,
    pub cost: f32,
    pub effect: &'static str,
}
macro_rules! lx {
    ($n:expr, $cost:expr, $e:expr) => {
        Lux { d: BDef { name: $n, s: 70.0, hp: 3000.0, cost: 0, inc: 0.0, cap: 0, ter: 0.0, sight: 300.0, smoke: None, req: 1, product: "", train: &[], atk: None, desc: $e, style: 0 }, cost: $cost, effect: $e }
    };
}
/// Very expensive things to buy once you're rich. Each is bought once.
pub static LUXURY: [Lux; 10] = [
    lx!("Penthouse suite", 250_000.0, "+5% to all income. Your name starts to mean something."),
    lx!("Superyacht", 750_000.0, "Overseas shipments are never seized at sea and pay +25%."),
    lx!("Private jet fleet", 2_000_000.0, "Deals and air shipments finish twice as fast."),
    lx!("Casino resort", 5_000_000.0, "Launders $4,000/s of dirty money and pays $1,500/s clean."),
    lx!("Bought senator", 8_000_000.0, "Heat builds 75% slower and police raids are half as big."),
    lx!("Private army", 12_000_000.0, "+50% health and damage for all your crew and defenses."),
    lx!("Offshore bank", 20_000_000.0, "Your cash earns 0.4% interest a minute (up to $50,000/s)."),
    lx!("Spy satellite", 25_000_000.0, "No covert op is ever spotted, and sabotage works more often."),
    lx!("Island fortress", 40_000_000.0, "+100% to all income. A private island no one can touch."),
    lx!("Golden statue", 75_000_000.0, "A 30-foot gold statue of your boss at your Compound. +200% rep and +50% all income. You won the city."),
];

/// Per-crew-type upgrades bought in Empire > Crew: health, damage, speed. Levels 0..10.
pub const CREW_UP_MAX: u8 = 10;
pub const CREW_UP_NAMES: [&str; 3] = ["Training (+12% health)", "Weapons (+12% damage)", "Conditioning (+5% speed)"];
pub fn crew_up_cost(ut: UT, kind: usize, lvl: u8) -> f32 {
    (ut.d().cost.max(60) as f32 * 12.0 * [1.0, 1.2, 0.8][kind] * 1.75f32.powi(lvl as i32)).round()
}
/// The crew types you can upgrade, in the order the Crew tab shows them.
pub const CREW_TYPES: [UT; 10] = [UT::Thug, UT::Biker, UT::Shooter, UT::Enforcer, UT::Sniper, UT::Firebug, UT::Medic, UT::Spy, UT::Courier, UT::Engineer];

// ---------- v8: arms ----------
/// Gear you issue to your whole crew from the crates your weapon factories make.
pub struct Grade {
    pub name: &'static str,
    /// which crate (ARMS0 + n) and how many
    pub crate_i: usize,
    pub crates: f32,
    pub cash: f32,
    pub dmg: f32,
    pub hp: f32,
    pub desc: &'static str,
}
pub const GRADES: [Grade; 4] = [
    Grade { name: "Street iron", crate_i: 0, crates: 60.0, cash: 25_000.0, dmg: 1.15, hp: 1.0, desc: "Every crew member carries. +15% damage." },
    Grade { name: "Body armor", crate_i: 1, crates: 60.0, cash: 60_000.0, dmg: 1.0, hp: 1.25, desc: "Vests for everyone. +25% health." },
    Grade { name: "Military rifles", crate_i: 2, crates: 80.0, cash: 250_000.0, dmg: 1.3, hp: 1.0, desc: "Real firepower. +30% damage." },
    Grade { name: "Heavy weapons", crate_i: 3, crates: 80.0, cash: 900_000.0, dmg: 1.5, hp: 1.1, desc: "Launchers and belt-fed guns. +50% damage, +10% health, buildings fall fast." },
];

// ---------- saving (see save.rs) ----------
save_enum!(BT { Hq = 0, Lab(a) = 1, Safe = 2, Crew = 3, Armory = 4, Clinic = 5, Pawn = 6, Stash = 7, Outpost = 8, Tower = 9, Bunker = 10, Nest = 11, Launcher = 12, Wall = 13, Front(a) = 14, Airstrip = 15, Port = 16, Gym = 17, ChopShop = 18, Depot = 19, Camera = 20, Mortar = 21, Spikes = 22, Phone = 23, Rnd = 24, Mixer = 25, Sentry = 26, Flamer = 27, Shock = 28, Rocket = 29, Cannon = 30, Server = 31, Precinct = 32, Combo(a) = 33, Academy = 34, Market = 35, Lux(a) = 36 });
save_enum!(UT { Thug = 0, Biker = 1, Shooter = 2, Enforcer = 3, Sniper = 4, Firebug = 5, Medic = 6, Chem = 7, Cop = 8, Swat = 9, Spy = 10, Courier = 11, Engineer = 12 });
save_enum!(Diff { Easy = 0, Normal = 1, Hard = 2 });
save_struct!(Custom { name, a, b, cut, fin, mult, speed, color });
