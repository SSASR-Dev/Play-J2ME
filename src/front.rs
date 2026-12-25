//! What all versions of the port share between the game and the system: when to draw a frame, how large the picture is, the
//! options in the game's menus, saved games. web.rs, desktop/ and android/ connect it to a screen, controls and speakers.

use crate::input::{Input, Touch};
use crate::rt::{host, SoundEvent};
use crate::Game;

/// The options that src/s8000/hd.rs adds to the game's menus.
pub const VOLUME: usize = 0;
pub const SPEED: usize = 1;
pub const PICTURE: usize = 2;
pub const FULL_SCREEN: usize = 3;
pub type Options = [i32; 4];

const LOADING: i32 = 4; // a state of the game

/// What the system has to do after `Front::advance`.
#[derive(Default)]
pub struct Update {
    /// There is a new picture.
    pub drawn: bool,
    /// The player changed an option; save `Front::options`.
    pub options: bool,
    /// Fill the screen, or show a window again.
    pub full_screen: Option<bool>,
    /// QUIT in the game's menu.
    pub quit: bool,
}

pub struct Front {
    game: Game,
    input: Input,
    options: Options,
    /// What the game believes; leaving the full screen with the system's own means is no wish for the next time.
    shown: Options,
    wanted: (i32, i32),
    size: (i32, i32),
    last: f64,
    due: f64,
    pixels: Vec<u32>,
}

/// The place of the picture in a window, and its size in pixels of the game: the smallest picture in the shape of the window
/// that has room for the 800x480 pixels of the menus. Returns (width, height) for both.
pub fn picture_size(w: f64, h: f64) -> ((f64, f64), (i32, i32)) {
    let (w, h) = (w.max(1.0), h.max(1.0));
    let shape = (w / h).clamp(1.0 / 3.0, 3.0);
    let size = if shape > 800.0 / 480.0 { ((480.0 * shape).round() as i32, 480) } else { (800, (800.0 / shape).round() as i32) };
    let width = w.min(h * shape);
    ((width, width / shape), size)
}

/// The place of the picture in a window, as x, y, width, height.
pub fn picture_place(w: u32, h: u32) -> (u32, u32, u32, u32) {
    let ((pw, ph), _) = picture_size(w as f64, h as f64);
    let (pw, ph) = ((pw.round() as u32).clamp(1, w.max(1)), (ph.round() as u32).clamp(1, h.max(1)));
    ((w.max(1) - pw) / 2, (h.max(1) - ph) / 2, pw, ph)
}

/// `touch`: the system is mainly used with fingers, so the game fills the screen unless the player does not want it.
pub fn default_options(touch: bool) -> Options {
    [3, 0, 0, touch as i32]
}

impl Front {
    /// Starts the game for a window. Needs `load_files` and `load_records` before. `date` in milliseconds since 1970 seeds
    /// the random numbers; `now` is the time that `advance` goes on with, from any clock in milliseconds.
    pub fn start(w: f64, h: f64, options: Options, date: f64, now: f64) -> Front {
        let (_, size) = picture_size(w, h);
        host().now = date as i64;
        let game = Game::start(size.0, size.1, true);
        host().settings = options;
        Front {
            game,
            input: Input::default(),
            options,
            shown: options,
            wanted: size,
            size,
            last: now,
            due: 0.0,
            pixels: Vec::new(),
        }
    }

    pub fn game(&mut self) -> &mut Game {
        &mut self.game
    }

    /// The window has another size.
    pub fn resize(&mut self, w: f64, h: f64) {
        self.wanted = picture_size(w, h).1;
    }

    pub fn options(&self) -> Options {
        self.options
    }

    /// Tells the game whether it fills the screen; `None` hides the option.
    pub fn set_full_screen(&mut self, on: Option<bool>) {
        let v = on.map_or(-1, |on| on as i32);
        self.shown[FULL_SCREEN] = v;
        host().settings[FULL_SCREEN] = v;
    }

    /// How loud everything should be, 0 to 1.
    pub fn volume(&self) -> f32 {
        let v = (self.options[VOLUME] + 1) as f32 / 4.0;
        v * v
    }

    fn read_options(&mut self, update: &mut Update) {
        for id in 0..self.options.len() {
            let v = host().settings[id];
            if v < 0 || v == self.shown[id] {
                continue;
            }
            self.shown[id] = v;
            self.options[id] = v;
            update.options = true;
            if id == FULL_SCREEN {
                update.full_screen = Some(v == 1);
            }
        }
    }

    /// Computes the frames that are due. `clock` gives the time in milliseconds.
    pub fn advance(&mut self, now: f64, clock: impl Fn() -> f64) -> Update {
        let step = if self.options[SPEED] == 0 { 40 } else { 83 };
        self.due = (self.due + now - self.last).clamp(0.0, step as f64 * 3.0);
        self.last = now;
        let mut update = Update::default();
        while self.due >= step as f64 {
            self.due -= step as f64;
            if self.size != self.wanted {
                self.size = self.wanted;
                self.game.resize(self.size.0, self.size.1);
            }
            self.input.set_time(now);
            self.input.before_frame(&mut self.game);
            self.game.frame(step);
            self.input.after_frame(&self.game);
            self.read_options(&mut update);
            update.drawn = true;
        }
        if update.drawn {
            // The game loads one piece per frame. Give it more frames, but hardly more time, so animations keep their speed.
            let begin = clock();
            while self.game.state() == LOADING && clock() - begin < 12.0 {
                self.game.frame(1);
            }
            update.quit = self.game.loop_state() < 0;
        }
        update
    }

    /// Milliseconds until `advance` has something to do.
    pub fn wait(&self, now: f64) -> f64 {
        let step = if self.options[SPEED] == 0 { 40.0 } else { 83.0 };
        (step - self.due - (now - self.last)).max(0.0)
    }

    /// The player went away.
    pub fn pause(&mut self) {
        self.input.release_all();
        self.game.pause();
    }

    pub fn resume(&mut self, now: f64) {
        self.game.resume();
        self.last = now;
        self.due = 0.0;
    }

    /// Returns whether the key does something in the game. See `Action::of_key` for the names.
    pub fn key(&mut self, code: &str, down: bool, repeated: bool) -> bool {
        self.input.key(&self.game, code, down, repeated)
    }
    pub fn finger(&mut self, id: i32, x: f32, y: f32, kind: Touch, mouse: bool) {
        self.input.finger(&self.game, id, x, y, kind, mouse);
    }
    pub fn pad(&mut self, id: i32, buttons: u32, x: f32, y: f32) {
        self.input.pad(id, buttons, x, y);
    }
    pub fn release_all(&mut self) {
        self.input.release_all();
    }

    /// What the game wants to be heard since the last call.
    pub fn sounds(&mut self) -> Vec<SoundEvent> {
        std::mem::take(&mut host().sounds)
    }

    /// Saved games if they changed since the last call.
    pub fn records(&mut self) -> Option<Vec<u8>> {
        std::mem::take(&mut host().records_changed).then(|| host().export_records())
    }

    /// The last picture with its size, as bytes R, G, B, A.
    pub fn picture(&mut self) -> (&[u32], i32, i32) {
        let (w, h) = self.game.size();
        let screen = self.game.screen();
        self.pixels.clear();
        self.pixels.extend(screen.px().iter().map(|&p| {
            let p = p as u32;
            0xFF000000 | (p & 0xFF) << 16 | p & 0xFF00 | p >> 16 & 0xFF
        }));
        if let Some([x, y, fw, fh]) = self.input.focus((w, h)) {
            for (margin, width, color) in [(0, 6, 0xFF000000), (1, 4, 0xFF4DD8FF)] {
                self.frame(w, [x + margin, y + margin, fw - 2 * margin, fh - 2 * margin], width, color);
            }
        }
        (&self.pixels, w, h)
    }

    /// A rectangle of lines with round corners.
    fn frame(&mut self, stride: i32, [x, y, w, h]: [i32; 4], width: i32, color: u32) {
        for j in 0..h {
            for i in 0..w {
                let (dx, dy) = (i.min(w - 1 - i), j.min(h - 1 - j));
                if (dx < width || dy < width) && dx + dy >= 3 {
                    if let Some(p) = self.pixels.get_mut(((y + j) * stride + x + i) as usize) {
                        *p = color;
                    }
                }
            }
        }
    }
}
