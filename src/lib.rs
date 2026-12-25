//! Sonic & SEGA All-Stars Racing for phones, ported to Rust. See README.md.
#![allow(
    non_upper_case_globals,
    non_snake_case,
    non_camel_case_types,
    unused,
    arithmetic_overflow,
    unconditional_panic,
    clippy::all
)]

use std::rc::Rc;

pub mod front;
pub mod input;
pub mod mixer;
pub mod rt;
pub mod scale;
pub mod synth;
pub mod web;

/// The game of the Samsung GT-S8000 (800x480 pixels). Only hd.rs is new.
pub mod s8000;

use rt::{host, Graphics, Image, Object, Ref};
use s8000::*;

/// The running game. It keeps its state in statics, so there is one per process.
pub struct Game {
    app: Ref<racing_game::RacingGame>,
    screen: Image,
    extras: bool,
}

impl Game {
    /// `extras` turns on what the port adds (see s8000/hd.rs), which also makes the game fit any picture size. Without it, the
    /// game is exactly the original.
    pub fn start(width: i32, height: i32, extras: bool) -> Game {
        let screen = rt::image_create_image_2(width, height);
        hd::start(width, height, extras);
        init_statics();
        let app = racing_game::RacingGame::alloc();
        app.init(Object::NULL, Object::NULL);
        app.um_g_337();
        game_engine::LOOP_STATE.set(0);
        game_engine::k_z_a.set(false);
        app.um_b_241();
        Game { app, screen, extras }
    }

    /// Advances the clock and draws one frame.
    pub fn frame(&mut self, ms: i64) {
        host().now += ms;
        host().targets.clear();
        let g = Graphics::on(&self.screen);
        self.app.paint(g);
        // The rest of GameEngine.run's loop is timing, which the shell does.
        game_engine::HAS_JUST_RESUMED.set(false);
    }

    /// Key event with a Java ME key code: digits as ASCII, -1..-4 arrows, -5 fire, -6/-7 soft keys.
    pub fn key(&mut self, code: i32, down: bool) {
        if down {
            self.skip_logo();
        }
        if down {
            self.app.key_pressed(code)
        } else {
            self.app.key_released(code)
        }
    }

    /// Touch event: 0 press, 1 release, 2 drag.
    pub fn pointer(&mut self, x: i32, y: i32, kind: i32) {
        if kind == 0 {
            self.skip_logo();
        }
        let (x, y) = (x - host().origin.0, y - host().origin.1);
        match kind {
            0 => self.app.pointer_pressed(x, y),
            1 => self.app.pointer_released(x, y),
            _ => self.app.pointer_dragged(x, y),
        }
    }

    /// The logos at the start show for twelve seconds; a press goes on to the next one.
    fn skip_logo(&self) {
        if self.extras && self.state() == 2 {
            let shown = &racing_game::u_i_bc;
            shown.set([3501, 7000, 10000, 12001].into_iter().find(|&t| t > shown.get()).unwrap_or(12001));
        }
    }

    /// 0: a menu or message is open, 1: countdown, 2: racing.
    pub fn racing(&self) -> i32 {
        let message = racing_game::u_z_e.get();
        match self.state() {
            _ if message => 0,
            41 => 1,
            42 => 2,
            _ => 0,
        }
    }

    /// Which race control lies under a point, as the key that does the same, or 0. The phones only tracked one finger;
    /// this lets the shell turn further fingers into keys, using the game's own hit tests.
    pub fn touch_key(&self, x: i32, y: i32) -> i32 {
        if self.state() != 42 {
            return 0;
        }
        const LEFT: i32 = -3;
        const RIGHT: i32 = -4;
        const BOOST: i32 = -1;
        const ITEM: i32 = -5;
        const JUMP: i32 = 48;
        const BRAKE: i32 = 42;
        use racing_game::*;
        let old = (u_i_ek.get(), u_i_el.get());
        u_i_ek.set(x);
        u_i_el.set(y);
        um_au_237();
        let key = if um_a_64() {
            JUMP
        } else if um_b_275(u_ai_aF.get()) {
            ITEM
        } else if um_c_278() {
            BOOST
        } else if km_f_587() {
            BRAKE
        } else if km_b_408() {
            LEFT
        } else if km_e_570() {
            RIGHT
        } else {
            0
        };
        u_i_ek.set(old.0);
        u_i_el.set(old.1);
        key
    }

    pub fn pause(&mut self) {
        self.app.um_a_63();
    }

    pub fn resume(&mut self) {
        self.app.um_b_241();
    }

    pub fn state(&self) -> i32 {
        racing_game::GAME_STATE.get() as i32
    }

    /// Below zero when the player chose to quit.
    pub fn loop_state(&self) -> i32 {
        game_engine::LOOP_STATE.get()
    }

    /// Changes the size of the picture while the game runs.
    pub fn resize(&mut self, width: i32, height: i32) {
        if self.extras {
            hd::resize(width, height);
        }
    }

    /// The last frame. With `extras` its size can differ between menus and races.
    pub fn screen(&self) -> Image {
        if self.extras {
            ucls_t::u_image_a.get()
        } else {
            self.screen.clone()
        }
    }

    pub fn size(&self) -> (i32, i32) {
        let s = self.screen();
        (s.get_width(), s.get_height())
    }

    /// FNV-1a over the screen; tests/original computes the same.
    pub fn hash(&self) -> u32 {
        self.screen().px().iter().fold(0x811c9dc5, |h, &v| (h ^ v as u32).wrapping_mul(0x01000193))
    }
}

/// Entries of a buffer holding, for each, u16 name length, name, u32 size, data (little endian).
fn entries(mut b: &[u8]) -> Vec<(String, Vec<u8>)> {
    fn take<'a>(b: &mut &'a [u8], n: usize) -> &'a [u8] {
        let (a, rest) = b.split_at(n);
        *b = rest;
        a
    }
    let mut out = Vec::new();
    while !b.is_empty() {
        let n = u16::from_le_bytes(take(&mut b, 2).try_into().unwrap()) as usize;
        let name = String::from_utf8_lossy(take(&mut b, n)).into_owned();
        let size = u32::from_le_bytes(take(&mut b, 4).try_into().unwrap()) as usize;
        out.push((name, take(&mut b, size).to_vec()));
    }
    out
}

/// Provides its files to the game.
pub fn load_files(b: &[u8]) {
    for (name, data) in entries(b) {
        host().files.insert(format!("/{name}"), Rc::new(data));
    }
}

/// Restores saved games written by `Host::export_records`.
pub fn load_records(b: &[u8]) {
    for (name, data) in entries(b) {
        host().records.entry(name).or_default().push(data);
    }
}

/// Unpacks game.data into its files; the one named "soundfont" is not for `load_files`.
pub fn unpack(gzip: &[u8]) -> Result<(Vec<u8>, Vec<u8>), String> {
    // data/bundle.py writes a gzip header without optional parts.
    if gzip.len() < 18 || gzip[..4] != [0x1F, 0x8B, 8, 0] {
        return Err("game.data is damaged".into());
    }
    let mut data = miniz_oxide::inflate::decompress_to_vec(&gzip[10..gzip.len() - 8]).map_err(|e| e.to_string())?;
    let font = b"\x09\0soundfont";
    let at = data.windows(font.len()).rposition(|w| w == font).ok_or("game.data has no SoundFont")?;
    let tail = data.split_off(at);
    Ok((data, tail[font.len() + 4..].to_vec()))
}
