//! The game in a window of its own, for Windows and Linux.
#![windows_subsystem = "windows"]

mod pads;
#[cfg(target_os = "linux")]
mod shortcuts;
mod sound;
mod storage;

use pads::Pads;
use sound::Sound;
use ssasr_j2me::front::{default_options, picture_place, Front, PICTURE};
use ssasr_j2me::input::Touch;
use ssasr_j2me::scale::Scaler;
use std::num::NonZeroU32;
use std::rc::Rc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition};
use winit::event::{ElementState, MouseButton, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Fullscreen, Icon, Window, WindowId};

const DATA: &[u8] = include_bytes!("../../build/game.data");
const ICON: &[u8] = include_bytes!("../../build/icon-64.png");
const MOUSE: i32 = -1;

type Surface = softbuffer::Surface<Rc<Window>, Rc<Window>>;

struct App {
    begin: Instant,
    font: Vec<u8>,
    front: Option<Front>,
    window: Option<Rc<Window>>,
    surface: Option<Surface>,
    scaler: Scaler,
    sound: Option<Sound>,
    pads: Pads,
    mouse: PhysicalPosition<f64>,
    pressed: bool,
    alt: bool,
    /// Another window is in front, and the game waits.
    away: bool,
}

impl App {
    fn now(&self) -> f64 {
        self.begin.elapsed().as_secs_f64() * 1000.0
    }

    fn fill_screen(&mut self, on: bool) {
        let Some(w) = &self.window else { return };
        w.set_fullscreen(on.then_some(Fullscreen::Borderless(None)));
        w.set_cursor_visible(!on);
        if let Some(f) = &mut self.front {
            f.set_full_screen(Some(on));
        }
    }

    /// Hands a finger or the mouse to the game, with its place in the picture from 0 to 1.
    fn finger(&mut self, id: i32, at: PhysicalPosition<f64>, kind: Touch) {
        let (Some(w), Some(front)) = (&self.window, &mut self.front) else { return };
        let size = w.inner_size();
        let (x, y, pw, ph) = picture_place(size.width, size.height);
        let place = |v: f64, from: u32, size: u32| ((v - from as f64) / size as f64) as f32;
        front.finger(id, place(at.x, x, pw), place(at.y, y, ph), kind, id == MOUSE);
    }

    fn draw(&mut self) {
        let (Some(w), Some(surface), Some(front)) = (&self.window, &mut self.surface, &mut self.front) else { return };
        let size = w.inner_size();
        let (Some(width), Some(height)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) else { return };
        if surface.resize(width, height).is_err() {
            return;
        }
        let Ok(mut buffer) = surface.buffer_mut() else { return };
        let (x, y, pw, ph) = picture_place(size.width, size.height);
        if (pw, ph) != (size.width, size.height) {
            buffer.fill(0);
        }
        let (stride, smooth) = (size.width as usize, front.options()[PICTURE] == 1);
        let (picture, w, h) = front.picture();
        let start = y as usize * stride + x as usize;
        self.scaler.draw(picture, (w as usize, h as usize), &mut buffer[start..], stride, (pw as usize, ph as usize), smooth);
        // The picture has red in the lowest byte, windows have blue there.
        for p in buffer.iter_mut() {
            *p = (*p & 0xFF) << 16 | *p & 0xFF00 | *p >> 16 & 0xFF;
        }
        let _ = buffer.present();
    }

    fn play(&mut self) {
        let Some(front) = &mut self.front else { return };
        let events = front.sounds();
        let vibrate = self.sound.as_mut().map_or(0, |s| s.play(events));
        if vibrate > 0 {
            self.pads.vibrate(vibrate as u32);
        }
    }

    fn tick(&mut self, events: &ActiveEventLoop) {
        if self.away {
            return events.set_control_flow(ControlFlow::Wait);
        }
        let now = self.now();
        let begin = self.begin;
        let Some(front) = &mut self.front else { return };
        self.pads.read(front);
        let todo = front.advance(now, || begin.elapsed().as_secs_f64() * 1000.0);
        if todo.options {
            storage::save("options", front.options().map(|v| v.to_string()).join(" ").as_bytes());
            if let Some(s) = &mut self.sound {
                s.set_volume(front.volume());
            }
        }
        if let Some(records) = front.records() {
            storage::save("saves", &records);
        }
        let wait = front.wait(now);
        events.set_control_flow(ControlFlow::WaitUntil(Instant::now() + Duration::from_secs_f64(wait.min(10.0) / 1000.0)));
        self.play();
        if let Some(on) = todo.full_screen {
            self.fill_screen(on);
        }
        if todo.drawn {
            if let Some(w) = &self.window {
                w.request_redraw();
            }
        }
        if todo.quit {
            events.exit();
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let icon = ssasr_j2me::rt::decode_png(ICON);
        let rgba = icon.px().iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8, (p >> 24) as u8]).collect();
        let icon = Icon::from_rgba(rgba, icon.get_width() as u32, icon.get_height() as u32).ok();
        let look = Window::default_attributes()
            .with_title("Sonic & SEGA All-Stars Racing (J2ME Port)")
            .with_inner_size(LogicalSize::new(1120.0, 630.0))
            .with_min_inner_size(LogicalSize::new(240.0, 240.0))
            .with_window_icon(icon);
        // The name by which Linux desktops find the entry of the program, and with it the icon.
        #[cfg(target_os = "linux")]
        let look = winit::platform::wayland::WindowAttributesExtWayland::with_name(look, shortcuts::ID, shortcuts::ID);
        let window = Rc::new(events.create_window(look).expect("no window"));
        let context = softbuffer::Context::new(window.clone()).expect("no display");
        self.surface = Some(Surface::new(&context, window.clone()).expect("no picture in the window"));
        let size = window.inner_size();
        self.window = Some(window);

        let mut options = default_options(false);
        if let Some(text) = storage::load("options") {
            for (o, v) in options.iter_mut().zip(String::from_utf8_lossy(&text).split_whitespace()) {
                *o = v.parse().unwrap_or(*o);
            }
        }
        if let Some(saves) = storage::load("saves") {
            ssasr_j2me::load_records(&saves);
        }
        let date = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64);
        let front = Front::start(size.width as f64, size.height as f64, options, date, self.now());
        self.sound = Sound::start(&self.font, front.volume());
        self.front = Some(front);
        self.fill_screen(options[ssasr_j2me::front::FULL_SCREEN] == 1);
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let now = self.now();
        let Some(front) = &mut self.front else { return };
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::Resized(size) => {
                front.resize(size.width as f64, size.height as f64);
                if let Some(w) = &self.window {
                    w.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => self.draw(),
            WindowEvent::Focused(false) if !self.away => {
                front.pause();
                self.away = true;
                self.play();
            }
            WindowEvent::Focused(true) if self.away => {
                front.resume(now);
                self.away = false;
            }
            WindowEvent::ModifiersChanged(m) => self.alt = m.state().alt_key(),
            WindowEvent::KeyboardInput { event, is_synthetic: false, .. } => {
                let PhysicalKey::Code(code) = event.physical_key else { return };
                let down = event.state == ElementState::Pressed;
                if code == KeyCode::F11 || code == KeyCode::Enter && self.alt {
                    if down && !event.repeat {
                        let on = self.window.as_ref().is_some_and(|w| w.fullscreen().is_none());
                        self.fill_screen(on);
                    }
                } else {
                    // The names are those of the web.
                    front.key(&format!("{code:?}"), down, event.repeat);
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.mouse = position;
                if self.pressed {
                    self.finger(MOUSE, position, Touch::Move);
                }
            }
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => {
                self.pressed = state == ElementState::Pressed;
                self.finger(MOUSE, self.mouse, if self.pressed { Touch::Down } else { Touch::Up });
            }
            WindowEvent::Touch(t) => {
                let kind = match t.phase {
                    TouchPhase::Started => Touch::Down,
                    TouchPhase::Moved => Touch::Move,
                    TouchPhase::Ended | TouchPhase::Cancelled => Touch::Up,
                };
                self.finger(t.id as i32, t.location, kind);
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        self.tick(events);
    }
}

fn main() {
    ssasr_j2me::rt::on_crash(|report| {
        eprintln!("{report}");
        storage::save("crash.txt", report.as_bytes());
    });
    let (files, font) = ssasr_j2me::unpack(DATA).expect("game.data");
    ssasr_j2me::load_files(&files);
    #[cfg(target_os = "linux")]
    shortcuts::make();
    let events = EventLoop::new().expect("no display");
    let mut app = App {
        begin: Instant::now(),
        font,
        front: None,
        window: None,
        surface: None,
        scaler: Scaler::default(),
        sound: None,
        pads: Pads::new(),
        mouse: PhysicalPosition::default(),
        pressed: false,
        alt: false,
        away: false,
    };
    events.run_app(&mut app).expect("the window failed");
}
