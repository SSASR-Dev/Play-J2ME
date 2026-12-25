//! Runs an input script and writes "frame state loop hash" lines, for tests/check.sh.
//! Usage: replay script log < build/original.bin   (or < build/game.data with EXTRAS=1)
//! SIZE=1040x480 and EXTRAS=1 run the game as the port does; SHOTS=dir saves the pictures named by "shot" as PPM.
//! SOUND=file saves what is heard as 32-bit samples (44100 Hz, stereo; needs game.data).
//! Commands: "frames n", "dt ms", "key/down/up/hold code [frames]", "tap/press/drag/release x y" and "shot name", and only here:
//! "pick n" taps the nth touch target of the last frame, "targets" lists them, "size w h" resizes, "set n v" changes a setting and
//! "controls n" the way the game is played (see rt/host.rs), "mtap x y" taps in the 800x480 coordinates of the menus, "until state
//! max" waits for a state.

use ssasr_j2me::{rt::host, Game};
use std::io::{Read, Write};

/// Touch targets as the page uses them for keys and controllers, from top to bottom.
fn targets(g: &Game) -> Vec<[i32; 4]> {
    let (w, h) = (g.screen().get_width(), g.screen().get_height());
    let mut t: Vec<[i32; 4]> = host()
        .targets
        .iter()
        .copied()
        .filter(|&[x, y, tw, th]| tw >= 40 && th >= 24 && tw * th * 2 < w * h && x < w && y < h && (x, y) != (0, 0))
        .collect();
    t.sort_by_key(|r| (r[1], r[0]));
    t
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut blob = Vec::new();
    std::io::stdin().read_to_end(&mut blob).unwrap();
    let mut sound = None;
    if blob.starts_with(&[0x1F, 0x8B]) {
        let (files, font) = ssasr_j2me::unpack(&blob).unwrap();
        blob = files;
        sound = std::env::var("SOUND")
            .ok()
            .map(|to| (ssasr_j2me::mixer::mixer(&font, 44100.0).unwrap(), std::fs::File::create(to).unwrap()));
    }
    ssasr_j2me::load_files(&blob);
    let size: Vec<i32> = std::env::var("SIZE").unwrap_or("800x480".into()).split('x').map(|v| v.parse().unwrap()).collect();
    let mut g = Game::start(size[0], size[1], std::env::var("EXTRAS").is_ok());
    let (mut n, mut dt, mut log) = (0, 83, std::io::LineWriter::new(std::fs::File::create(&a[2]).unwrap()));
    let mut slowest = std::time::Duration::ZERO;
    let begin = std::time::Instant::now();
    let holes = std::env::var("HOLES").is_ok();
    let mut run = |g: &mut Game, dt: i64, count: i32, log: &mut dyn Write| {
        for _ in 0..count {
            if g.loop_state() < 0 {
                break;
            }
            let t = std::time::Instant::now();
            // HOLES=1 finds pixels that a race frame leaves as they were.
            let holes = holes && g.racing() == 2;
            if holes {
                g.screen().px().fill(0xFF00FE);
            }
            g.frame(dt);
            let left = if holes { g.screen().px().iter().filter(|&&p| p & 0xFFFFFF == 0xFF00FE).count() } else { 0 };
            if left > 0 {
                println!("{left} pixels not drawn in frame {}", n + 1);
            }
            slowest = slowest.max(t.elapsed());
            n += 1;
            writeln!(log, "{n} {} {} {:x}", g.state(), g.loop_state(), g.hash()).unwrap();
            let events = std::mem::take(&mut host().sounds);
            if let Some(((speaker, mixer), to)) = &mut sound {
                speaker.play(events);
                let mut out = vec![0.0; 2 * 44100 * dt as usize / 1000];
                mixer.render(&mut out);
                to.write_all(&out.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
                while let Some(id) = speaker.ended() {
                    host().sound_ended(id);
                }
            }
        }
        n
    };
    let mut total = 0;
    for line in std::fs::read_to_string(&a[1]).unwrap().lines() {
        let s: Vec<&str> = line.split('#').next().unwrap().split_whitespace().collect();
        let v: Vec<i32> = s.iter().map(|x| x.parse().unwrap_or(0)).collect();
        match s.first().copied() {
            None => {}
            Some("shot") => {
                if let Ok(dir) = std::env::var("SHOTS") {
                    let (w, h) = (g.screen().get_width(), g.screen().get_height());
                    let mut out = format!("P6 {w} {h} 255\n").into_bytes();
                    out.extend(g.screen().px().iter().flat_map(|&p| [(p >> 16) as u8, (p >> 8) as u8, p as u8]));
                    std::fs::write(format!("{dir}/{}.ppm", s[1]), out).unwrap();
                }
            }
            Some("targets") => println!("state {}: {:?}", g.state(), targets(&g)),
            Some("pick") => {
                let t = targets(&g);
                match t.get(v[1] as usize) {
                    Some(r) => {
                        let (x, y) = (r[0] + r[2] / 2, r[1] + r[3] / 2);
                        g.pointer(x, y, 0);
                        run(&mut g, dt, 1, &mut log);
                        g.pointer(x, y, 1);
                        total = run(&mut g, dt, 1, &mut log);
                    }
                    None => println!("no target {} in state {}: {t:?}", v[1], g.state()),
                }
            }
            Some("set") => host().settings[v[1] as usize] = v[2],
            Some("controls") => host().controls = v[1] as usize,
            Some("size") => g.resize(v[1], v[2]),
            Some("until") => {
                let mut left = v[2];
                while g.state() != v[1] && left > 0 {
                    total = run(&mut g, dt, 1, &mut log);
                    left -= 1;
                }
                if left == 0 {
                    println!("still in state {}, not {}", g.state(), v[1]);
                }
            }
            Some("dt") => dt = v[1] as i64,
            Some("frames") => total = run(&mut g, dt, v[1], &mut log),
            Some("down") => g.key(v[1], true),
            Some("up") => g.key(v[1], false),
            Some("key") | Some("hold") => {
                g.key(v[1], true);
                total = run(&mut g, dt, if s[0] == "key" { 1 } else { v[2] }, &mut log);
                g.key(v[1], false);
                if s[0] == "key" {
                    total = run(&mut g, dt, 1, &mut log);
                }
            }
            Some("tap") | Some("mtap") => {
                let o = if s[0] == "mtap" { host().origin } else { (0, 0) };
                g.pointer(v[1] + o.0, v[2] + o.1, 0);
                run(&mut g, dt, 1, &mut log);
                g.pointer(v[1] + o.0, v[2] + o.1, 1);
                total = run(&mut g, dt, 1, &mut log);
            }
            Some("press") => g.pointer(v[1], v[2], 0),
            Some("drag") => g.pointer(v[1], v[2], 2),
            Some("release") => g.pointer(v[1], v[2], 1),
            Some(x) => panic!("unknown command {x}"),
        }
    }
    println!(
        "{total} frames, state {}, loop {}, avg {:?}, max {slowest:?}",
        g.state(),
        g.loop_state(),
        begin.elapsed() / total.max(1) as u32
    );
}
