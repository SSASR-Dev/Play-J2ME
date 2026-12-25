//! Turns keyboard, controllers and fingers into what the phone game understands.
//!
//! The game was made for touchscreens: races also accept keys, but most menus only react to touch. In menus, directions
//! therefore move a focus between the touch targets the game reports, and OK taps the chosen one. A finger that comes down
//! on the target and leaves it again makes the game highlight it.

use crate::rt::host;
use crate::Game;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Left,
    Right,
    Up,
    Down,
    /// Jump in races.
    Ok,
    Item,
    Boost,
    /// Goes back in menus.
    Brake,
    /// Pauses races.
    Back,
}
use Action::*;

impl Action {
    /// What a key does, by the name of its place on the keyboard: KeyboardEvent.code in browsers, KeyCode in winit.
    pub fn of_key(code: &str) -> Option<Action> {
        Some(match code {
            "ArrowLeft" | "KeyA" => Left,
            "ArrowRight" | "KeyD" => Right,
            "ArrowUp" | "KeyW" => Up,
            "ArrowDown" | "KeyS" => Down,
            "Space" => Ok,
            "Enter" | "NumpadEnter" | "KeyX" | "KeyE" => Item,
            "ShiftLeft" | "ShiftRight" | "KeyC" => Boost,
            "KeyZ" => Brake,
            "Escape" | "Backspace" | "KeyP" | "BrowserBack" => Back,
            _ => return None,
        })
    }

    fn is_direction(self) -> bool {
        matches!(self, Left | Right | Up | Down)
    }

    /// The keys that do the same in a race.
    fn race_keys(self) -> &'static [i32] {
        match self {
            Left => &[KEY_LEFT],
            Right => &[KEY_RIGHT],
            Up | Boost => &[KEY_UP],
            Down => &[KEY_BRAKE, KEY_DOWN],
            Ok => &[KEY_JUMP],
            Item => &[KEY_FIRE],
            Brake => &[KEY_BRAKE],
            Back => &[KEY_PAUSE],
        }
    }
}

/// The buttons of a controller, in the order of the web's standard gamepad.
const BUTTONS: [Option<Action>; 16] = [
    Some(Ok),
    Some(Brake),
    Some(Item),
    Some(Boost),
    Some(Item),
    Some(Item),
    Some(Brake),
    Some(Boost),
    None,
    Some(Back),
    None,
    None,
    Some(Up),
    Some(Down),
    Some(Left),
    Some(Right),
];
const START: usize = 9;
const PAD_UP: usize = 12;

const KEY_UP: i32 = -1;
const KEY_DOWN: i32 = -2;
const KEY_LEFT: i32 = -3;
const KEY_RIGHT: i32 = -4;
const KEY_FIRE: i32 = -5;
const KEY_PAUSE: i32 = -6;
const KEY_BACK: i32 = -7;
const KEY_JUMP: i32 = 48;
const KEY_BRAKE: i32 = 42;

// States of the game.
const LOGOS: i32 = 2;
const SOUND_QUESTION: i32 = 3;
const TRACKS: i32 = 12;
const DRIVERS: i32 = 14;
const CUPS: i32 = 16;
const RACE: i32 = 42;
/// Help and about, which have only a button to go back.
const PAGES: [i32; 3] = [31, 32, 35];

/// What the player used last; the texts of the game name these controls.
#[derive(Clone, Copy, PartialEq)]
pub enum Controls {
    Touch,
    /// or mouse
    Keyboard,
    Controller,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Touch {
    Down,
    Up,
    Move,
}

#[derive(Clone, Copy)]
enum Event {
    Key(i32, bool),
    Pointer(i32, i32, Touch),
    /// The finger slides off the screen.
    Away,
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Source {
    Key(String),
    Button(i32, usize),
}

/// The game follows one finger. Further fingers become the key for the control they touch.
struct Finger {
    main: bool,
    key: i32,
}

#[derive(Default)]
struct Pad {
    buttons: u32,
    x: f32,
    y: f32,
    /// Buttons that were down in the last frame, with the stick as directions.
    before: u32,
}

type Rect = [i32; 4];

#[derive(Default)]
pub struct Input {
    now: f64,
    /// Waiting for the next frame.
    queue: VecDeque<Event>,
    /// How many controls hold a key.
    held: BTreeMap<i32, i32>,
    /// The keys that a control pressed.
    actions: BTreeMap<Source, &'static [i32]>,
    fingers: BTreeMap<i32, Finger>,
    pads: BTreeMap<i32, Pad>,
    /// Button and time of the next repetition.
    repeat: Option<(i32, usize, f64)>,

    /// Everything the game tests for touch, and the part that can have the focus.
    all: Vec<Rect>,
    targets: Vec<Rect>,
    focus: Option<Rect>,
    /// Keys or a controller were used last, so show the focus.
    keys: bool,
    /// The player moved the focus away from where it started.
    moved: bool,
    /// OK was pressed, so another menu may follow in the same state.
    chose: bool,
    /// Frames since the targets changed.
    still: u32,
    /// The focus one frame ago, and the one that the game highlights.
    seen: Option<(i32, Rect)>,
    shown: Option<(i32, Rect)>,
    waiting: VecDeque<Action>,
    waiting_since: f64,
    state: i32,
    since: f64,
}

fn center(r: &Rect) -> (i32, i32) {
    (r[0] + (r[2] >> 1), r[1] + (r[3] >> 1))
}

/// The touch targets of the last frame, without the hidden place in the upper left corner where the original has its cheats.
fn targets() -> Vec<Rect> {
    let (x, y) = host().origin;
    host().targets.iter().copied().filter(|t| (t[0], t[1]) != (x, y)).collect()
}

impl Input {
    pub fn set_time(&mut self, now: f64) {
        self.now = now;
    }

    pub fn use_controls(&mut self, c: Controls) {
        host().controls = c as usize;
    }

    /// A key of the keyboard; `repeated` if the system sends it again because it is held.
    pub fn key(&mut self, game: &Game, code: &str, down: bool, repeated: bool) -> bool {
        let Some(action) = Action::of_key(code) else { return false };
        if down {
            self.use_controls(Controls::Keyboard);
        }
        if !repeated || (down && game.racing() == 0 && action.is_direction()) {
            self.action(game, Source::Key(code.to_string()), action, down);
        }
        true
    }

    /// The state of a controller: a bit for each button of the web's standard gamepad, and the left stick from -1 to 1.
    pub fn pad(&mut self, id: i32, buttons: u32, x: f32, y: f32) {
        let p = self.pads.entry(id).or_default();
        (p.buttons, p.x, p.y) = (buttons, x, y);
    }

    fn action(&mut self, game: &Game, source: Source, action: Action, down: bool) {
        if !down {
            for &k in self.actions.remove(&source).unwrap_or(&[]) {
                self.hold(k, false);
            }
            return;
        }
        if self.actions.contains_key(&source) {
            return;
        }
        let mode = game.racing();
        if mode == 0 {
            return self.menu(game, action);
        }
        // During the countdown every action button charges the start boost.
        let keys = if mode == 1 && !matches!(action, Left | Right | Back) { &[KEY_FIRE] } else { action.race_keys() };
        self.actions.insert(source, keys);
        for &k in keys {
            self.hold(k, true);
        }
    }

    fn hold(&mut self, key: i32, down: bool) {
        let n = self.held.entry(key).or_default();
        let old = *n;
        *n = (old + if down { 1 } else { -1 }).max(0);
        if old == if down { 0 } else { 1 } {
            self.queue.push_back(Event::Key(key, down));
        }
    }

    fn press(&mut self, key: i32) {
        self.queue.extend([Event::Key(key, true), Event::Key(key, false)]);
    }

    fn tap(&mut self, (x, y): (i32, i32)) {
        self.queue.extend([Event::Pointer(x, y, Touch::Down), Event::Pointer(x, y, Touch::Up)]);
    }

    /// Shows the player where the focus is, once the menu stands still.
    fn highlight(&mut self) {
        let at = self.focus.filter(|_| self.keys && !self.targets.is_empty()).map(|f| (self.state, f));
        let still = at == self.seen;
        self.seen = at;
        if at.is_none() || !still || at == self.shown || !self.queue.is_empty() || self.fingers.values().any(|f| f.main) {
            return;
        }
        self.shown = at;
        let focus = at.unwrap().1;
        if self.targets.contains(&focus) {
            let (x, y) = center(&focus);
            self.queue.extend([Event::Pointer(x, y, Touch::Down), Event::Away, Event::Pointer(-9999, -9999, Touch::Up)]);
        }
    }

    /// Whoever hurries through the logos should not answer the question about sound by accident.
    fn hurry(&mut self) -> bool {
        if self.state == LOGOS {
            self.press(KEY_BRAKE); // means nothing there
        }
        self.state == LOGOS || (self.state == SOUND_QUESTION && self.now - self.since < 600.0)
    }

    /// Menus slide in entry by entry. Keys wait until they stand still, or they would choose the wrong one.
    fn menu(&mut self, game: &Game, action: Action) {
        if !self.waiting.is_empty() || (!self.targets.is_empty() && self.still < 3) {
            if self.waiting.is_empty() {
                self.waiting_since = self.now;
            }
            if self.waiting.len() < 3 {
                self.waiting.push_back(action);
            }
        } else {
            self.menu_now(game, action);
        }
    }

    fn menu_now(&mut self, game: &Game, action: Action) {
        let hidden = !self.keys;
        self.keys = true;
        if self.hurry() {
            return;
        }
        let back = matches!(action, Back | Brake);
        // The first key after touch or mouse only shows where the focus is.
        if hidden && self.focus.is_some() && !self.targets.is_empty() && !back {
            return;
        }
        let (w, h) = game.size();
        if back {
            match self.all.iter().copied().find(|t| is_back(t, w, h)) {
                Some(button) => self.tap(center(&button)),
                None => self.press(KEY_BACK),
            }
        } else if self.state == TRACKS || self.state == CUPS {
            self.turn(action, w, h);
        } else if action.is_direction() {
            self.step(action, w, h);
        } else if let Some(focus) = self.focus.filter(|_| !self.targets.is_empty()) {
            let (x, y) = center(&focus);
            self.tap((x, y.min(h - 1)));
            self.chose = true;
        } else if self.state == RACE {
            self.press(KEY_FIRE); // a message during a race
        } else {
            self.tap((w >> 1, h >> 1)); // "touch the screen to continue"
        }
    }

    /// Tracks and cups pass by one at a time: arrows at both sides, below them those for the laps, and the choice between.
    fn turn(&mut self, action: Action, w: i32, h: i32) {
        let mut arrows: Vec<Rect> = self.all.iter().copied().filter(|t| !is_back(t, w, h) && t[3] < 480).collect();
        arrows.sort_by_key(|t| t[1]);
        let mut pair: Vec<Rect> = arrows.into_iter().skip(if matches!(action, Left | Right) { 0 } else { 2 }).take(2).collect();
        pair.sort_by_key(|t| t[0]);
        let target = match action {
            Left | Down => pair.first(),
            Right | Up => pair.get(1),
            _ => self.all.iter().find(|t| t[3] == 480),
        };
        if let Some(t) = target.copied() {
            self.tap(center(&t));
        }
    }

    fn step(&mut self, action: Action, _: i32, h: i32) {
        let Some(focus) = self.focus else { return };
        let mid = |t: &Rect| (t[0] * 2 + t[2], t[1] * 2 + t[3]);
        let (fx, fy) = mid(&focus);
        let best = (self.targets.iter().copied())
            .filter_map(|t| {
                let (x, y) = mid(&t);
                let (dx, dy) = (x - fx, y - fy);
                let (ahead, aside) = match action {
                    Up => (-dy, dx),
                    Down => (dy, dx),
                    Left => (-dx, dy),
                    _ => (dx, dy),
                };
                (ahead > 8).then_some((ahead + aside.abs() * 2, t))
            })
            .min_by_key(|&(score, _)| score);
        match best {
            Some((_, t)) if is_scroll_arrow(&t, h) => {
                let (top, bottom) = (t[1].max(0), (t[1] + t[3]).min(h));
                self.tap((t[0] + (t[2] >> 1), (top + bottom) >> 1));
            }
            Some((_, t)) => {
                self.focus = Some(t);
                self.moved = true;
            }
            None => {}
        }
    }

    /// The menu entry [x, y, w, h] that keys or a controller chose, if a frame should show it.
    pub fn focus(&self, (w, h): (i32, i32)) -> Option<Rect> {
        if !self.keys || self.targets.is_empty() {
            return None;
        }
        let mut f = self.focus?;
        if self.state == DRIVERS && f[2] == f[3] {
            // The pictures of the drivers are smaller than their targets, and the chosen one grows to 100 pixels.
            f = [f[0] - 14, f[1] - 14, 101, 101];
        }
        let (left, top) = (f[0].max(0), f[1].max(0));
        Some([left, top, (f[0] + f[2]).min(w) - left, (f[1] + f[3]).min(h) - top])
    }

    /// A finger or the mouse, with its place in the picture from 0 to 1.
    pub fn finger(&mut self, game: &Game, id: i32, x: f32, y: f32, kind: Touch, mouse: bool) {
        if kind == Touch::Down {
            if self.hurry() {
                return;
            }
            self.shown = None;
            self.keys = false;
            self.use_controls(if mouse { Controls::Keyboard } else { Controls::Touch });
            let main = !self.fingers.values().any(|f| f.main);
            if !main && game.racing() != 2 {
                return;
            }
            self.fingers.insert(id, Finger { main, key: 0 });
        }
        let Some(finger) = self.fingers.get_mut(&id) else { return };
        let (w, h) = game.size();
        let at = |v: f32, n: i32| ((v * n as f32).floor() as i32).clamp(0, n - 1);
        let (x, y) = (at(x, w), at(y, h));
        if finger.main {
            if kind == Touch::Move && matches!(self.queue.back(), Some(Event::Pointer(_, _, Touch::Move))) {
                self.queue.pop_back();
            }
            self.queue.push_back(Event::Pointer(x, y, kind));
        } else {
            let key = if kind == Touch::Up { 0 } else { game.touch_key(x, y) };
            let old = std::mem::replace(&mut finger.key, key);
            if key != old {
                if old != 0 {
                    self.hold(old, false);
                }
                if key != 0 {
                    self.hold(key, true);
                }
            }
        }
        if kind == Touch::Up {
            self.fingers.remove(&id);
        }
    }

    fn controllers(&mut self, game: &Game) {
        let menu = game.racing() == 0;
        for id in self.pads.keys().copied().collect::<Vec<_>>() {
            let p = self.pads.get_mut(&id).unwrap();
            let mut now = p.buttons;
            now |= ((p.x < -0.4) as u32) << 14 | ((p.x > 0.4) as u32) << 15;
            // Pushing the stick must not boost or brake during a race.
            if menu {
                now |= ((p.y < -0.5) as u32) << 12 | ((p.y > 0.5) as u32) << 13;
            }
            let before = std::mem::replace(&mut p.before, now);
            for (i, action) in BUTTONS.iter().enumerate() {
                let Some(mut action) = *action else { continue };
                let (down, was) = (now >> i & 1 != 0, before >> i & 1 != 0);
                if was && !down {
                    self.action(game, Source::Button(id, i), action, false);
                }
                if !down {
                    continue;
                }
                // Start pauses a race but confirms in menus.
                if i == START && game.racing() == 0 {
                    action = Ok;
                }
                if !was {
                    self.use_controls(Controls::Controller);
                    self.action(game, Source::Button(id, i), action, true);
                    if i >= PAD_UP {
                        self.repeat = Some((id, i, self.now + 400.0));
                    }
                } else if let Some((_, _, at)) = self.repeat.filter(|r| (r.0, r.1) == (id, i) && self.now > r.2 && menu) {
                    self.menu(game, action);
                    self.repeat = Some((id, i, at + 140.0));
                }
            }
        }
    }

    pub fn release_all(&mut self) {
        for (_, keys) in std::mem::take(&mut self.actions) {
            for &k in keys {
                self.hold(k, false);
            }
        }
    }

    /// Sends waiting input to the game. A press and its release never share a frame, or the game would miss it.
    pub fn before_frame(&mut self, game: &mut Game) {
        self.controllers(game);
        const POINTER: i32 = 0;
        let mut pressed = BTreeSet::new();
        while let Some(&e) = self.queue.front() {
            let (id, release) = match e {
                Event::Key(k, down) => (k, !down),
                Event::Pointer(_, _, kind) => (POINTER, kind == Touch::Up),
                Event::Away => (POINTER, true),
            };
            if release && pressed.contains(&id) {
                break;
            }
            pressed.insert(id);
            self.queue.pop_front();
            match e {
                Event::Key(k, down) => game.key(k, down),
                Event::Pointer(x, y, kind) => game.pointer(x, y, kind as i32),
                Event::Away => {
                    game.pointer(-9999, -9999, Touch::Move as i32);
                    break;
                }
            }
        }
    }

    /// Updates the menu targets after a frame.
    pub fn after_frame(&mut self, game: &Game) {
        let (w, h) = game.size();
        let state = game.state();
        self.all = if game.racing() != 0 || state == RACE { Vec::new() } else { targets() };
        let list: Vec<Rect> = if state == TRACKS || state == CUPS {
            Vec::new()
        } else {
            let fits = |t: &&Rect| t[2] >= 40 && t[3] >= 24 && t[2] * t[3] * 2 < w * h && t[0] < w && t[1] < h;
            self.all.iter().filter(fits).copied().collect()
        };
        if state != self.state {
            self.focus = None;
            self.moved = false;
            self.chose = false;
            self.waiting.clear();
            self.shown = None;
            self.since = self.now;
            self.state = state;
        }
        self.still = if list == self.targets { self.still + 1 } else { 0 };
        self.targets = list;

        let entries: Vec<Rect> = self.targets.iter().copied().filter(|t| !is_back(t, w, h) && !is_scroll_arrow(t, h)).collect();
        if self.chose && entries.is_empty() {
            self.moved = false;
            self.chose = false;
        }
        // Lists have no targets for a moment while they scroll; keep the focus until they are back.
        if !self.moved || (self.still > 15 && self.targets.is_empty()) {
            self.moved = false;
            let first = if state == SOUND_QUESTION { entries.last() } else { entries.first() };
            let page = if PAGES.contains(&state) { self.targets.first() } else { None };
            self.focus = first.or(page).copied();
        } else if let Some(f) = self.focus.filter(|f| !entries.is_empty() && self.still >= 3 && !self.targets.contains(f)) {
            // Follow the entry that is nearest to the old one.
            let list = if is_back(&f, w, h) { &self.targets } else { &entries };
            self.focus = list.iter().copied().min_by_key(|t| (t[0] - f[0]).abs() + 4 * (t[1] - f[1]).abs());
        }
        if !self.waiting.is_empty() && (self.still >= 3 || self.now - self.waiting_since > 700.0) {
            let action = self.waiting.pop_front().unwrap();
            self.menu_now(game, action);
            self.waiting_since = self.now;
        }
        self.highlight();
    }
}

/// The button in the lower right corner.
fn is_back(t: &Rect, w: i32, h: i32) -> bool {
    t[0] * 10 > w * 6 && t[1] * 10 > h * 8
}

/// Lists longer than the screen have large areas above and below that reach over its edge.
fn is_scroll_arrow(t: &Rect, h: i32) -> bool {
    t[3] * 10 > h * 4 && (t[1] < 0 || t[1] + t[3] > h)
}
