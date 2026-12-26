//! Balance bot: LL_GRIND=<minutes> plays a greedy money game headless and logs how fast cash comes in.
use crate::defs::*;
use crate::game::*;
use macroquad::prelude::vec2;
use macroquad::rand::gen_range;

fn free_spot(g: &Game, k: BT) -> Option<(f32, f32)> {
    let hq = HOMES[0];
    let mut best: Option<(f32, f32, f32)> = None;
    for by in 0..LN {
        for bx in 0..LN {
            if g.land_owner(bx, by) != 0 {
                continue;
            }
            let (x0, y0) = (bx as f32 * ROAD, by as f32 * ROAD);
            let mut y = y0 + 50.0;
            while y < y0 + ROAD - 40.0 {
                let mut x = x0 + 50.0;
                while x < x0 + ROAD - 40.0 {
                    if g.can_place(k, 0, x, y) {
                        let d = (x - hq.0).hypot(y - hq.1);
                        if best.map(|b| d < b.2).unwrap_or(true) {
                            best = Some((x, y, d));
                        }
                    }
                    x += 30.0;
                }
                y += 30.0;
            }
        }
    }
    best.map(|b| (b.0, b.1))
}

fn cheapest_land(g: &Game) -> Option<(usize, usize, f32)> {
    let mut best: Option<(usize, usize, f32)> = None;
    for by in 0..LN {
        for bx in 0..LN {
            if g.land_owner(bx, by) == 0 {
                continue;
            }
            let adj = [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)].iter().any(|&(dx, dy)| {
                let (x, y) = (bx as i32 + dx, by as i32 + dy);
                x >= 0 && y >= 0 && (x as usize) < LN && (y as usize) < LN && g.land_owner(x as usize, y as usize) == 0
            });
            if !adj {
                continue;
            }
            // price ignoring cash; skip blocks a rival claims
            let p = g.land_price(bx, by) / richness(bx, by).powi(2);
            if g.can_buy_land(bx, by).map(|_| true).unwrap_or_else(|e| e.starts_with("Costs")) && best.map(|b| p < b.2).unwrap_or(true) {
                best = Some((bx, by, p));
            }
        }
    }
    best.map(|(x, y, _)| (x, y, g.land_price(x, y)))
}

/// The block you could buy that lies closest to the middle of the city.
fn land_to_city(g: &Game) -> Option<(usize, usize, f32)> {
    let mut best: Option<(usize, usize, f32)> = None;
    for by in 0..LN {
        for bx in 0..LN {
            if g.land_owner(bx, by) == 0 || !g.can_buy_land(bx, by).map(|_| true).unwrap_or_else(|e| e.starts_with("Costs")) {
                continue;
            }
            let d = (bx as f32 - 15.5).hypot(by as f32 - 15.5);
            if best.map(|b| d < b.2).unwrap_or(true) {
                best = Some((bx, by, d));
            }
        }
    }
    best.map(|(x, y, _)| (x, y, g.land_price(x, y)))
}

/// LL_SEED picks the dice, LL_LAND=1 makes the bot also buy its way toward the city.
pub fn run(minutes: f32) {
    macroquad::rand::srand(std::env::var("LL_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(0));
    let expand = std::env::var("LL_LAND").is_ok();
    let (mut land_t, mut talk_t) = (0.0, 0.0);
    let mut g = Game::new(Diff::Normal);
    let dt = 1.0 / 30.0;
    let mut spent_land = 0.0;
    let mut next_log = 60.0;
    let mut hit10 = None;
    let mut decisions = 0;
    let mut front_t = 0.0;
    while g.t < minutes * 60.0 {
        for _ in 0..30 {
            if g.decision.is_none() {
                g.step(dt);
            }
        }
        if std::env::var("LL_DBG").is_ok() {
            for t in &g.toasts {
                eprintln!("    t={:.0} {}", g.t, t.0);
            }
        }
        g.toasts.clear();
        if let Some(d) = &g.decision {
            let k = gen_range(0, d.opts.len());
            g.decide(k);
            if let Some((r, _)) = g.decision.as_ref().and_then(|d| d.result.clone()) {
                if decisions < 12 {
                    eprintln!("  [event t={:.0}] {} -> opt {}: {}", g.t, g.decision.as_ref().unwrap().title, k, r.replace('\n', " | "));
                }
            }
            decisions += 1;
            g.decision = None;
        }
        if g.over != 0 {
            eprintln!("GAME OVER {} at {:.0}", g.over, g.t);
            break;
        }
        // meet somebody new every so often and take them on
        if g.t > talk_t {
            talk_t = g.t + 10.0;
            let new = (0..g.folk.people.len()).find(|&i| g.can_meet(i) && !g.folk.people[i].client() && !g.folk.people[i].checked && g.folk.people[i].st != crate::folk::St::Burned);
            if let Some(i) = new {
                if g.talk_to(i) {
                    // half the time look into them first
                    g.decide(gen_range(0, 2) as usize);
                    g.decision = None;
                    if !g.folk.people[i].cop && !g.folk.people[i].client() && g.talk_to(i) {
                        g.decide(0);
                        g.decision = None;
                    }
                }
            }
        }
        // deals
        let mut i = 0;
        while i < g.offers.len() {
            if !g.accept_deal(i) {
                i += 1;
            }
        }
        let mut i = 0;
        while i < g.ov_offers.len() {
            if !g.accept_overseas(i) {
                i += 1;
            }
        }
        for i in 0..g.contract_offers.len() {
            if g.contract_offers[i].kind != 3 && g.sign_contract(i) {
                break;
            }
        }
        // compound
        if let Some(hq) = g.ents.iter().find(|e| e.f == 0 && e.is(BT::Hq)).cloned() {
            let c = g.up_cost(&hq) as f32;
            if g.hq_up_ok() && g.cash[0] >= c {
                g.cash[0] -= c;
                g.level_up(hq.id);
                g.add_xp(5.0 + 1.2 * c.sqrt());
            }
        }
        // luxury
        for i in 0..LUXURY.len() {
            if !g.lux[i] && g.cash[0] > LUXURY[i].cost * 1.3 {
                g.buy_lux(i);
            }
        }
        // fronts for the dirty pile
        if g.dirty > g.front_wash() * 120.0 + 3000.0 && g.t > front_t {
            front_t = g.t + 90.0;
            let lots: Vec<usize> = (0..g.lots.len()).filter(|&i| g.can_buy_lot(0, i).is_ok()).collect();
            if let Some(&i) = lots.first() {
                g.buy_lot(0, i);
            }
        }
        if expand && g.t > land_t {
            land_t = g.t + 15.0;
            if let Some((bx, by, p)) = land_to_city(&g) {
                if g.cash[0] > p * 2.5 && g.buy_land(bx, by) {
                    spent_land += p;
                }
            }
        }
        // best money move: new lab, lab upgrade, or a stash
        let hql = g.hq_lvl(0);
        let best_lab = (0..ARMS0).filter(|&i| LABS[i].req <= hql).max_by(|&a, &b| (LABS[a].inc / g.build_cost(BT::Lab(a as u8), 0)).partial_cmp(&(LABS[b].inc / g.build_cost(BT::Lab(b as u8), 0))).unwrap()).unwrap_or(0);
        let k = BT::Lab(best_lab as u8);
        let mut new_cost = g.build_cost(k, 0);
        let spot = free_spot(&g, k);
        let land = if spot.is_none() { cheapest_land(&g) } else { None };
        if let Some((_, _, p)) = land {
            new_cost += p;
        }
        let new_roi = LABS[best_lab].inc / new_cost;
        let up = g
            .ents
            .iter()
            .filter(|e| e.f == 0 && e.done && e.bt().map(|b| b.is_lab()).unwrap_or(false) && e.lvl < hql && e.lvl < MAX_LVL)
            .map(|e| {
                let d = e.bt().unwrap().d();
                let gain = d.inc * (lv(e.lvl + 1, 0.6) - lv(e.lvl, 0.6));
                (e.id, g.up_cost(e) as f32, gain / g.up_cost(e) as f32)
            })
            .max_by(|a, b| a.2.partial_cmp(&b.2).unwrap());
        // defense: one tower per 4 labs
        let labs = g.ents.iter().filter(|e| e.f == 0 && e.bt().map(|b| b.is_lab()).unwrap_or(false)).count();
        let towers = g.ents.iter().filter(|e| e.f == 0 && e.bt().map(|b| b.d().atk.is_some()).unwrap_or(false)).count();
        if towers * 4 < labs && g.cash[0] > g.build_cost(BT::Tower, 0) * 2.0 {
            if let Some((x, y)) = free_spot(&g, BT::Tower) {
                let c = g.build_cost(BT::Tower, 0);
                g.cash[0] -= c;
                g.add_b(BT::Tower, 0, x, y, false);
            }
        }
        if up.map(|u| u.2 > new_roi).unwrap_or(false) {
            let (id, c, _) = up.unwrap();
            if g.cash[0] >= c {
                g.cash[0] -= c;
                g.level_up(id);
                g.add_xp(5.0 + 1.2 * c.sqrt());
            }
        } else if g.cash[0] >= new_cost {
            if let Some((x, y)) = spot {
                let c = g.build_cost(k, 0);
                g.cash[0] -= c;
                g.add_b(k, 0, x, y, false);
            } else if let Some((bx, by, p)) = land {
                if g.buy_land(bx, by) {
                    spent_land += p;
                }
            }
        }
        if g.earned >= 10_000_000.0 && hit10.is_none() {
            hit10 = Some(g.t);
        }
        if g.t >= next_log {
            next_log += 60.0;
            let h = g.hero().map(|h| (h.x, h.y));
            let done = g.ents.iter().filter(|e| e.f == 0 && e.done && e.bt().map(|b| b.is_lab()).unwrap_or(false)).count();
            let raw: f32 = g.ents.iter().filter(|e| e.f == 0 && e.is_b()).map(|e| g.inc_of(e, h)).sum();
            eprintln!("    labs done {} raw inc {:.0} v7mult {:.2} inc_mult {:.2} heat {:.0} mods {:?}", done, raw, g.v7_inc_mult(), g.inc_mult[0], g.heat, g.mods.iter().map(|m| (m.why.clone(), m.mult)).collect::<Vec<_>>());
            let labs: Vec<u8> = g.ents.iter().filter(|e| e.f == 0 && e.bt().map(|b| b.is_lab()).unwrap_or(false)).map(|e| e.lvl).collect();
            eprintln!(
                "min {:>3.0}: earned ${:>11.0} cash ${:>10.0} dirty ${:>9.0} inc ${:>7.0}/s  hq {} rep {} labs {} (max lvl {}) land {} (${:.0}) clients {} busts {} deals {} events {} lux {} ai_hq {:?}",
                g.t / 60.0,
                g.earned,
                g.cash[0],
                g.dirty,
                g.income(0),
                g.hq_lvl(0),
                g.rep,
                labs.len(),
                labs.iter().max().unwrap_or(&0),
                g.land_count(),
                spent_land,
                g.n_clients(),
                g.folk.busts,
                g.deals_done,
                decisions,
                g.lux.iter().filter(|&&b| b).count(),
                (1..NG).map(|f| g.hq_lvl(f)).collect::<Vec<_>>()
            );
        }
    }
    eprintln!("GRIND done: $10M earned at {:?} min", hit10.map(|t| (t / 60.0 * 10.0).round() / 10.0));
}

/// Movement test: LL_MOVE=<minutes> lets the gangs build up, then keeps sending a big crew all over the
/// map and counts how often anyone gets stuck, spins on the spot or ends up inside a building.
pub fn movement(minutes: f32) {
    use std::collections::HashMap;
    macroquad::rand::srand(7);
    let mut g = Game::new(Diff::Normal);
    let dt = 1.0 / 60.0;
    while g.t < 420.0 {
        g.step(dt);
        g.over = 0;
    }
    for i in 0..40 {
        let k = [UT::Thug, UT::Biker, UT::Shooter, UT::Enforcer, UT::Medic][i % 5];
        g.add_u(k, 0, HOMES[0].0 + 120.0 + (i % 8) as f32 * 26.0, HOMES[0].1 + 170.0 + (i / 8) as f32 * 26.0);
    }
    // id -> (window start, x, y, last angle, flips in this window)
    let mut seen: HashMap<u32, (f32, f32, f32, f32, u32)> = HashMap::new();
    let (mut moving, mut stuck, mut spins, mut inside, mut own, mut samples) = (0u32, 0u32, 0u32, 0u32, 0u32, 0u32);
    let mut worst: HashMap<(usize, String), u32> = HashMap::new();
    let end = g.t + minutes * 60.0;
    let mut next = 0.0;
    let (mut arrived, mut sent) = (0u32, 0u32);
    let t0 = std::time::Instant::now();
    let mut steps = 0u32;
    let mut slow: Vec<f32> = vec![];
    while g.t < end {
        if g.t >= next {
            next = g.t + 45.0;
            for e in g.ents.iter_mut().filter(|e| e.f == 0 && !e.is_b()) {
                if let Order::Move(..) = e.order { } else if sent > 0 { arrived += 1; }
                sent += 1;
                e.hp = e.mhp;
                e.retreat = false;
                let h = HOMES[gen_range(0, NG as i32) as usize];
                let (x, y) = if gen_range(0.0, 1.0) < 0.6 { (h.0 + gen_range(-500.0, 500.0), h.1 + gen_range(-500.0, 500.0)) } else { (gen_range(300.0, WW - 300.0), gen_range(300.0, WH - 300.0)) };
                // stay close enough to walk there in time
                let (dx, dy) = (x - e.x, y - e.y);
                let k = (2400.0 / dx.hypot(dy).max(1.0)).min(1.0);
                e.order = Order::Move(e.x + dx * k, e.y + dy * k);
            }
        }
        for e in g.ents.iter_mut().filter(|e| e.f == 0) {
            e.hp = e.mhp;
        }
        let s0 = std::time::Instant::now();
        g.step(dt);
        slow.push(s0.elapsed().as_secs_f32() * 1000.0);
        g.over = 0;
        g.decision = None;
        steps += 1;
        let blds: Vec<(f32, f32, f32, usize, bool)> = g.ents.iter().filter(|e| e.is_b()).map(|e| (e.x, e.y, e.rad(), e.f, e.is(BT::Spikes))).collect();
        // (medics stop to heal, so standing still is their job)
        for e in g.ents.iter().filter(|e| !e.is_b() && e.ut() != Some(UT::Medic)) {
            let goal = match e.order {
                Order::Move(x, y) | Order::AMove(x, y) => Some((x, y, 40.0)),
                Order::Atk(id) => g.get(id).map(|t| (t.x, t.y, 60.0 + t.rad() + e.ut().unwrap().d().range)),
                _ => None,
            };
            // standing still to fight isn't being stuck
            let fighting = e.tg != 0 && g.get(e.tg).is_some_and(|t| (t.x - e.x).hypot(t.y - e.y) < t.rad() + e.ut().unwrap().d().range + 40.0);
            let Some((gx, gy, near)) = goal.filter(|p| (p.0 - e.x).hypot(p.1 - e.y) > p.2 && !fighting) else {
                seen.remove(&e.id);
                continue;
            };
            let _ = (gx, gy, near);
            let w = seen.entry(e.id).or_insert((g.t, e.x, e.y, e.ang, 0));
            let mut da = (e.ang - w.3).abs() % std::f32::consts::TAU;
            if da > std::f32::consts::PI { da = std::f32::consts::TAU - da; }
            if da > 0.7 { w.4 += 1; }
            w.3 = e.ang;
            if g.t - w.0 >= 2.0 {
                moving += 1;
                if (e.x - w.1).hypot(e.y - w.2) < 20.0 {
                    stuck += 1;
                    *worst.entry((e.f, format!("{:?}", e.order).chars().take(5).collect())).or_default() += 1;
                }
                if w.4 >= 4 {
                    spins += 1;
                }
                *w = (g.t, e.x, e.y, e.ang, 0);
            }
            if steps % 30 == 0 {
                samples += 1;
                for b in &blds {
                    let r = b.2 - 2.0;
                    if !b.4 && (e.x - b.0).abs() < r && (e.y - b.1).abs() < r {
                        if b.3 == e.f { own += 1 } else { inside += 1 }
                    }
                }
            }
        }
    }
    println!("move: {moving} two-second walks, {stuck} stuck ({:.2}%), {spins} twitching ({:.2}%)", stuck as f32 * 100.0 / moving.max(1) as f32, spins as f32 * 100.0 / moving.max(1) as f32);
    println!("inside another gang's building {:.2}%, inside their own {:.2}% of {samples} samples", inside as f32 * 100.0 / samples.max(1) as f32, own as f32 * 100.0 / samples.max(1) as f32);
    slow.sort_by(|a, b| a.total_cmp(b));
    println!("step time: 99th percentile {:.2} ms, worst {:.2} ms", slow[slow.len() * 99 / 100], slow[slow.len() - 1]);
    // straight through? one crew member of each gang crosses another gang's Compound, a lab and a wall
    let mut g = Game::new(Diff::Normal);
    let (mut through, mut tried, mut bend) = (0, 0, 0.0f32);
    for f in 0..NG {
        let foe = (f + 1) % NG;
        let (x, y) = (HOMES[foe].0, HOMES[foe].1);
        for (k, dy) in [(None, 0.0), (Some(BT::Lab(0)), 330.0), (Some(BT::Wall), -330.0)] {
            if let Some(k) = k {
                g.add_b(k, foe, x, y + dy, true);
            }
            let id = g.add_u(UT::Enforcer, f, x - 260.0, y + dy);
            if let Some(u) = g.get_mut(id) {
                u.order = Order::Move(x + 260.0, y + dy);
                u.role = Role::Raid; // guards get called home when their base is hit
            }
            tried += 1;
            let (mut inside, mut done, mut other, mut taken) = (false, false, None, 0);
            for _ in 0..1200 {
                // crew still bump each other, so keep everyone else out of the way: this is about buildings
                for e in g.ents.iter_mut().filter(|e| !e.is_b() && e.id != id) {
                    (e.x, e.y) = (WW / 2.0, 200.0);
                }
                if let Some(u) = g.get_mut(id) {
                    u.hp = u.mhp;
                    // the gang's own AI may want this one elsewhere: note it, then carry on
                    if u.order != Order::Move(x + 260.0, y + dy) {
                        other = other.or(Some((u.order, u.x - x, u.y - y - dy)));
                        taken += 1;
                        u.order = Order::Move(x + 260.0, y + dy);
                    }
                }
                g.step(dt);
                g.over = 0;
                g.decision = None;
                let Some(u) = g.get(id) else { break };
                inside |= (u.x - x).abs() < 12.0;
                bend = bend.max((u.y - y - dy).abs());
                if u.x > x + 240.0 {
                    through += inside as i32;
                    done = true;
                    break;
                }
            }
            if !done || other.is_some() {
                println!("  gang {f} at gang {foe} {k:?}: done {done}, ended {:?}, other orders {taken} times, first {other:?}", g.get(id).map(|u| (u.x - x, u.y - y - dy, u.order, u.hp)));
            }
        }
    }
    println!("phasing: {through} of {tried} walked through a rival building and out the far side, at most {bend:.0} units off a straight line");
    println!("orders finished {arrived} of {sent}; {:.2} ms per step with {} entities; stuck by gang/order {worst:?}", t0.elapsed().as_secs_f32() * 1000.0 / steps as f32, g.ents.len());
}

/// Traffic test: LL_CARS=<minutes> runs the street traffic alone and counts cars inside each other.
pub fn cars(minutes: f32) {
    let mut v = crate::life::fleet();
    let (mut hits, mut gone, mut still, mut n) = (0u32, 0u32, 0u32, 0u32);
    let dt = 1.0 / 60.0;
    let mut t = 0.0;
    let mut feet: Vec<(f32, f32)> = (0..60).map(|i| (400.0 * (1 + i % 30) as f32 + 9.0, 300.0 + i as f32 * 190.0)).collect();
    let mut run_over = 0u32;
    let (mut lost, mut jumps, mut turns, mut far) = (0u32, 0u32, 0u32, 0.0f32);
    let mut old: Vec<(f32, f32, f32)> = v.iter().map(|a| (a.x, a.y, a.ang())).collect();
    while t < minutes * 60.0 {
        t += dt;
        for (i, p) in feet.iter_mut().enumerate() {
            p.0 += (t * 0.2 + i as f32).sin().signum() * 60.0 * dt;
        }
        let train = (t * 160.0) % (WW + 1600.0) - 800.0;
        let before: Vec<f32> = v.iter().map(|a| a.show).collect();
        crate::life::drive(&mut v, dt, t, &feet, &[], (train - 530.0, train + 40.0));
        for (a, o) in v.iter().zip(old.iter_mut()) {
            // on a road at every moment, and never jumping or spinning round while it can be seen
            let off = crate::areas::road_dist(a.x, a.y);
            far = far.max(off);
            lost += (off > 30.0) as u32;
            let spin = (a.ang() - o.2 + 9.42478).rem_euclid(6.28318) - 3.14159;
            if a.show > 0.05 && ((a.x - o.0).hypot(a.y - o.1) > 6.0 || spin.abs() > 0.35) {
                jumps += 1;
            }
            turns += (o.2.cos().abs() > 0.7 && a.ang().cos().abs() <= 0.7) as u32;
            *o = (a.x, a.y, a.ang());
        }
        gone += v.iter().zip(&before).filter(|(a, b)| a.show == 0.0 && **b > 0.0).count() as u32;
        if (t / dt) as i32 % 30 == 0 && t > 30.0 {
            for (i, a) in v.iter().enumerate() {
                n += 1;
                still += (a.speed() < 2.0) as u32;
                hits += v.iter().skip(i + 1).any(|b| a.show > 0.5 && b.show > 0.5 && a.touches(b, 1.5)) as u32;
                run_over += feet.iter().any(|p| a.over(*p)) as u32;
            }
        }
    }
    println!("traffic: {} cars; overlapping {:.2}%, standing {:.1}%, person inside a car {:.2}%, vanished {gone} in {minutes} min", v.len(), hits as f32 * 100.0 / n as f32, still as f32 * 100.0 / n as f32, run_over as f32 * 100.0 / n as f32);
    let town = v.iter().filter(|a| crate::areas::is_city((a.x / ROAD) as i32, (a.y / ROAD) as i32)).count();
    println!("roads: at most {far:.1} units off the middle of a road, {turns} turns, {jumps} jumps, {town} cars in the city at the end");
    let bad = crate::weather::check();
    println!("weather check: {}", if bad.is_empty() { "ok".to_string() } else { format!("FAILED\n{}", bad.join("\n")) });
    let ok = lost == 0 && jumps == 0 && turns > 100 && hits as f32 / n as f32 <= 0.005 && run_over as f32 / n as f32 <= 0.01;
    println!("traffic check: {}", if ok { "ok" } else { "FAILED" });
}

/// LL_DELETE: selling many buildings at once pays what selling each one pays, takes only what may be sold, and the
/// game goes on.
pub fn delete_check() -> Result<(), String> {
    let mut g = Game::new(Diff::Normal);
    for i in 0..60 {
        let k = [BT::Lab(0), BT::Wall, BT::Tower, BT::Crew, BT::Front(0)][i % 5];
        g.add_b(k, 0, HOMES[0].0 + 200.0 + (i % 10) as f32 * 70.0, HOMES[0].1 + (i / 10) as f32 * 70.0, i % 4 != 0);
    }
    for _ in 0..60 {
        g.step(1.0 / 30.0);
    }
    let all: std::collections::HashSet<u32> = g.ents.iter().map(|e| e.id).collect();
    let mine = |g: &Game| g.ents.iter().filter(|e| e.f == 0 && e.is_b()).count();
    let theirs = |g: &Game| g.ents.iter().filter(|e| e.f != 0 || !e.is_b()).count();
    let want: f32 = g.ents.iter().filter_map(Game::sell_value).sum();
    let (cash, had, others) = (g.cash[0], mine(&g), theirs(&g));
    let (n, sum) = g.sell_many(&all);
    println!("sold {n} of {had} buildings for {sum}");
    if n < 60 || mine(&g) != had - n || theirs(&g) != others {
        return Err(format!("wrong buildings went: {n} sold, {} left, others {others} then {}", mine(&g), theirs(&g)));
    }
    if !g.ents.iter().any(|e| e.f == 0 && e.is(BT::Hq)) {
        return Err("the Compound was sold".into());
    }
    if (sum - want).abs() > 1.0 || (g.cash[0] - cash - sum).abs() > 1.0 {
        return Err(format!("paid {}, worth {want}", g.cash[0] - cash));
    }
    if g.sell_many(&all) != (0, 0.0) {
        return Err("sold twice".into());
    }
    for _ in 0..3600 {
        g.step(1.0 / 30.0);
        g.toasts.clear();
    }
    if g.over != 0 { Err("the game ended".into()) } else { Ok(()) }
}
