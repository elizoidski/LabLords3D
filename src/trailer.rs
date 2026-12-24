//! Trailer capture: plays scripted shots of the real game and pipes the frames to ffmpeg.
//! Run with LL_TEST=1 LL_TRAILER=/path/out.mp4 under xvfb.
use super::*;
use std::io::Write as _;
use std::process::{Command, Stdio};

const FPS: f32 = 30.0;

struct Cap {
    ff: std::process::Child,
    frames: u32,
}

impl Cap {
    fn frame(&mut self) {
        let img = get_screen_data();
        let (w, h) = (img.width as usize, img.height as usize);
        // the framebuffer comes back bottom-up
        let mut flipped = Vec::with_capacity(img.bytes.len());
        for row in (0..h).rev() {
            flipped.extend_from_slice(&img.bytes[row * w * 4..(row + 1) * w * 4]);
        }
        self.ff.stdin.as_mut().unwrap().write_all(&flipped).unwrap();
        self.frames += 1;
    }
}

fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

impl App {
    fn letterbox(&self, k: f32) {
        let (sw, sh) = (screen_width(), screen_height());
        let bh = 70.0 * k;
        draw_rectangle(0.0, 0.0, sw, bh, BLACK);
        draw_rectangle(0.0, sh - bh, sw, bh, BLACK);
    }
    fn caption(&self, big: &str, small: &str, a: f32) {
        let (sw, sh) = (screen_width(), screen_height());
        let a = a.clamp(0.0, 1.0);
        let w = self.ui.measure_title(big, 54);
        let y = sh - 140.0;
        self.ui.title(big, (sw - w) / 2.0 + 3.0, y + 3.0, 54, rgba(BLACK, 0.7 * a));
        self.ui.title(big, (sw - w) / 2.0, y, 54, rgba(ACID, a));
        if !small.is_empty() {
            let w2 = self.ui.measure(small, 24);
            self.ui.text(small, (sw - w2) / 2.0 + 2.0, y + 38.0, 24, rgba(BLACK, 0.7 * a));
            self.ui.text(small, (sw - w2) / 2.0, y + 36.0, 24, rgba(WHITE, a));
        }
    }
    fn fade(&self, a: f32) {
        if a > 0.0 {
            draw_rectangle(0.0, 0.0, screen_width(), screen_height(), rgba(BLACK, a.clamp(0.0, 1.0)));
        }
    }

    /// One shot: `secs` long, the camera follows `cam(k)` (k 0..1), the sim runs, and a caption shows.
    async fn shot(&mut self, cap: &mut Cap, secs: f32, hud: bool, big: &str, small: &str, cam: &dyn Fn(f32) -> (f32, f32, f32), panel: Option<usize>) {
        let n = (secs * FPS) as i32;
        for i in 0..n {
            let k = i as f32 / n as f32;
            let (x, y, z) = cam(k);
            self.cx = x;
            self.cy = y;
            self.z = z;
            self.t += 1.0 / FPS;
            if let Some(g) = self.g.as_mut() {
                g.step(1.0 / FPS);
                g.toasts.clear();
                g.vis.iter_mut().for_each(|e| *e = 1);
            }
            self.panel = panel;
            clear_background(BLACK);
            self.draw_world();
            if hud {
                self.draw_hud();
            }
            if !hud {
                self.letterbox(1.0);
            }
            let t = k * secs;
            let ca = ((t - 0.3) / 0.5).min((secs - t - 0.2) / 0.4);
            if !big.is_empty() {
                self.caption(big, small, ca);
            }
            // quick dip to black between shots
            self.fade(1.0 - (t / 0.25).min((secs - t) / 0.25));
            cap.frame();
            next_frame().await;
        }
    }

    async fn card(&mut self, cap: &mut Cap, secs: f32, lines: &[(&str, u16, Color)]) {
        let n = (secs * FPS) as i32;
        let (sw, sh) = (screen_width(), screen_height());
        for i in 0..n {
            let t = i as f32 / FPS;
            let a = (t / 0.6).min((secs - t) / 0.6).clamp(0.0, 1.0);
            clear_background(c(0x050608));
            // drifting acid haze behind the text
            for k in 0..14 {
                let ph = k as f32 * 0.7 + t * 0.25;
                let x = sw * (0.5 + 0.42 * (ph * 1.3).sin());
                let y = sh * (0.5 + 0.35 * (ph * 0.9).cos());
                draw_circle(x, y, 160.0 + 60.0 * (ph * 2.0).sin(), rgba(if k % 3 == 0 { c(0xff5ad1) } else { ACID }, 0.025 * a));
            }
            let total: f32 = lines.iter().map(|l| l.1 as f32 * 1.3).sum();
            let mut y = (sh - total) / 2.0 + lines.first().map(|l| l.1 as f32).unwrap_or(0.0);
            for (s, size, col) in lines {
                let big = *size >= 40;
                let w = if big { self.ui.measure_title(s, *size) } else { self.ui.measure(s, *size) };
                let x = (sw - w) / 2.0;
                if big {
                    self.ui.title(s, x + 4.0, y + 4.0, *size, rgba(BLACK, a));
                    self.ui.title(s, x, y, *size, rgba(*col, a));
                } else {
                    self.ui.text(s, x, y, *size, rgba(*col, a));
                }
                y += *size as f32 * 1.3;
            }
            cap.frame();
            next_frame().await;
        }
    }
}

pub async fn run(app: &mut App, out: &str) {
    // the soundtrack stems, mixed later by ffmpeg
    std::fs::write("/tmp/ll_base.wav", audio::music_base()).unwrap();
    std::fs::write("/tmp/ll_heat.wav", audio::music_heat()).unwrap();
    std::fs::write("/tmp/ll_calm.wav", audio::music_calm()).unwrap();
    std::fs::write("/tmp/ll_tense.wav", audio::music_tense()).unwrap();
    std::fs::write("/tmp/ll_police.wav", audio::music_police()).unwrap();
    let (w, h) = (screen_width() as u32, screen_height() as u32);
    let ff = Command::new("ffmpeg")
        .args(["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgba", "-s", &format!("{}x{}", w, h), "-r", "30", "-i", "-", "-c:v", "libx264", "-preset", "medium", "-crf", "20", "-pix_fmt", "yuv420p", "/tmp/ll_video.mp4"])
        .stdin(Stdio::piped())
        .spawn()
        .expect("ffmpeg");
    let mut cap = Cap { ff, frames: 0 };

    // ---- set up a lived-in empire ----
    app.start_game(Diff::Normal);
    let (hx, hy) = HOMES[0];
    {
        let g = app.g.as_mut().unwrap();
        g.add_xp(9000.0);
        let hq = g.ents.iter().find(|e| e.f == 0 && e.is(BT::Hq)).unwrap().id;
        for _ in 0..4 {
            g.level_up(hq);
        }
        let base = [
            (BT::Lab(0), 260.0, -60.0), (BT::Lab(9), -220.0, 150.0), (BT::Lab(20), -320.0, -60.0), (BT::Lab(28), 300.0, 160.0),
            (BT::Lab(33), -120.0, -300.0), (BT::Lab(38), 120.0, 330.0), (BT::Crew, 180.0, -230.0), (BT::Clinic, -300.0, 330.0),
            (BT::Rnd, 460.0, 20.0), (BT::Mixer, -480.0, 120.0), (BT::Server, -480.0, -150.0), (BT::Airstrip, 560.0, 380.0),
            (BT::Sentry, 160.0, -480.0), (BT::Flamer, 300.0, -480.0), (BT::Shock, 440.0, -470.0), (BT::Rocket, 20.0, -500.0), (BT::Cannon, -160.0, -520.0),
            (BT::Tower, -330.0, -330.0), (BT::Bunker, 520.0, -300.0), (BT::Launcher, -520.0, -330.0),
        ];
        for (k, dx, dy) in base {
            let id = g.add_b(k, 0, hx + dx, hy + dy, true);
            let n = if matches!(k, BT::Wall) { 0 } else { 2 + (dx.abs() as i32 % 3) };
            for _ in 0..n {
                g.level_up(id);
            }
        }
        g.place_line(BT::Wall, hx - 420.0, hy - 640.0, hx + 520.0, hy - 640.0);
        for e in g.ents.iter_mut().filter(|e| e.f == 0 && e.is_b()) {
            e.done = true;
            e.prog = 1.0;
        }
        for i in 0..18 {
            let k = [UT::Shooter, UT::Enforcer, UT::Biker, UT::Sniper, UT::Firebug, UT::Medic][i % 6];
            g.add_u(k, 0, hx - 150.0 + (i % 6) as f32 * 40.0, hy + 120.0 + (i / 6) as f32 * 40.0);
        }
        g.cash[0] = 250000.0;
        g.explored.iter_mut().for_each(|e| *e = 1);
        g.reindex();
        // let the AI gangs grow a little first
        for _ in 0..(150.0 * FPS) as i32 {
            g.step(1.0 / FPS);
        }
        g.t = 441.0; // dusk
        g.calm_until = 99999.0;
    }
    app.state = State::Play;

    // 1. cold open
    app.card(&mut cap, 3.5, &[("Six gangs. One city.", 34, INK), ("No rules.", 34, c(0xff5ad1))]).await;
    // 2. night skyline
    let (cxm, cym) = (WW * 0.5, WH * 0.55);
    app.shot(&mut cap, 6.0, false, "", "", &|k| (cxm - 1600.0 + 3200.0 * ease(k), cym - 500.0 * k, 0.55), None).await;
    // 3. the empire, day
    app.g.as_mut().unwrap().t = 680.0;
    app.shot(&mut cap, 6.0, false, "COOK", "38 labs across five tiers", &|k| (hx + 40.0, hy - 40.0, 0.9 + 1.0 * ease(k)), None).await;
    // 4. a raid hits the defense line
    {
        let g = app.g.as_mut().unwrap();
        for i in 0..22 {
            let k = [UT::Thug, UT::Biker, UT::Enforcer, UT::Shooter][i % 4];
            let id = g.add_u(k, 1, hx + 60.0 + (i % 6) as f32 * 45.0, hy - 860.0 - (i / 6) as f32 * 40.0);
            let u = g.get_mut(id).unwrap();
            u.role = Role::Raid;
            u.order = Order::AMove(hx + 100.0, hy - 200.0);
        }
        g.reindex();
    }
    app.shot(&mut cap, 7.0, false, "DEFEND", "five tiers of defenses", &|k| (hx + 160.0, hy - 600.0 - 120.0 * k, 1.15), None).await;
    // 5. police raid
    {
        let g = app.g.as_mut().unwrap();
        g.heat = 85.0;
        g.bribe_t = 0.0;
        for i in 0..14 {
            let k = if i % 3 == 0 { UT::Swat } else { UT::Cop };
            let id = g.add_u(k, POL, hx + 900.0 + (i % 5) as f32 * 36.0, hy - 120.0 + (i / 5) as f32 * 40.0);
            let u = g.get_mut(id).unwrap();
            u.role = Role::Raid;
            u.order = Order::AMove(hx + 300.0, hy);
        }
        g.reindex();
    }
    app.shot(&mut cap, 6.0, false, "OUTRUN THE LAW", "bribe them or burn the precinct", &|k| (hx + 640.0 - 200.0 * ease(k), hy - 40.0, 1.05), None).await;
    // 6. our crew storms a rival compound
    let (rx, ry) = HOMES[2];
    {
        let g = app.g.as_mut().unwrap();
        for i in 0..30 {
            let k = [UT::Enforcer, UT::Shooter, UT::Biker, UT::Firebug, UT::Sniper, UT::Medic][i % 6];
            let id = g.add_u(k, 0, rx + 900.0 + (i % 6) as f32 * 36.0, ry + 700.0 + (i / 6) as f32 * 36.0);
            let u = g.get_mut(id).unwrap();
            u.order = Order::AMove(rx, ry);
        }
        g.reindex();
    }
    app.shot(&mut cap, 7.0, false, "TAKE THEIR TURF", "plan attacks with your allies", &|k| (rx + 700.0 - 520.0 * ease(k), ry + 560.0 - 420.0 * ease(k), 0.95), None).await;
    // 7. the business side, with the real UI
    app.go_home();
    let (gx, gy) = (app.cx, app.cy);
    app.shot(&mut cap, 2.6, true, "", "", &|_| (gx, gy, 1.0), Some(0)).await;
    app.shot(&mut cap, 2.6, true, "", "", &|_| (gx, gy, 1.0), Some(2)).await;
    app.shot(&mut cap, 2.6, true, "", "", &|_| (gx, gy, 1.0), Some(7)).await;
    app.panel = None;
    app.card(&mut cap, 3.0, &[("DEAL.  LAUNDER.  SHIP WORLDWIDE.", 44, ACID), ("research blends, run fronts, sell on the dark web", 26, INK)]).await;
    // 8. a maxed-out compound
    app.shot(&mut cap, 5.0, false, "BUILD IT BIGGER", "every upgrade changes the look", &|k| (hx + 30.0 * (k * 3.0).sin(), hy - 20.0, 2.6 - 0.6 * ease(k)), None).await;
    // 9. pull back over the city at night
    app.g.as_mut().unwrap().t = 801.0;
    app.shot(&mut cap, 6.0, false, "", "", &|k| (hx + (WW * 0.5 - hx) * ease(k), hy + (WH * 0.5 - hy) * ease(k), 1.4 - 1.25 * ease(k)), None).await;
    // 10. title
    app.card(&mut cap, 6.0, &[("LAB LORDS", 96, ACID), ("a real-time crime empire strategy game", 28, INK), ("starring Dr. Hollis Crane", 22, HERO_ORANGE)]).await;

    let frames = cap.frames;
    drop(cap.ff.stdin.take());
    cap.ff.wait().unwrap();
    let secs = frames as f32 / FPS;
    eprintln!("trailer frames {} ({:.1}s)", frames, secs);
    // mix the music to follow the shots: calm open, heat in the fights, sirens for the police
    let filter = format!(
        "[0:a]volume=0.8[b];\
         [1:a]volume='if(between(t,15.5,35.5),0.9,0)':eval=frame[h];\
         [2:a]volume='if(lt(t,15.5)+gt(t,51.3),0.9,0)':eval=frame[c];\
         [3:a]volume='if(between(t,35.5,51.3),0.7,0)':eval=frame[n];\
         [4:a]volume='if(between(t,22.5,28.5),0.9,0)':eval=frame[p];\
         [b][h][c][n][p]amix=inputs=5:normalize=0,atrim=0:{s},afade=t=in:d=1.5,afade=t=out:st={fo}:d=3[a]",
        s = secs,
        fo = secs - 3.0
    );
    let st = Command::new("ffmpeg")
        .args(["-y", "-loglevel", "error", "-stream_loop", "-1", "-i", "/tmp/ll_base.wav", "-stream_loop", "-1", "-i", "/tmp/ll_heat.wav", "-stream_loop", "-1", "-i", "/tmp/ll_calm.wav", "-stream_loop", "-1", "-i", "/tmp/ll_tense.wav", "-stream_loop", "-1", "-i", "/tmp/ll_police.wav", "-i", "/tmp/ll_video.mp4", "-filter_complex", &filter, "-map", "5:v", "-map", "[a]", "-c:v", "copy", "-c:a", "aac", "-b:a", "192k", "-shortest", "-movflags", "+faststart", out])
        .status()
        .expect("ffmpeg mux");
    eprintln!("mux: {}", st);
}
