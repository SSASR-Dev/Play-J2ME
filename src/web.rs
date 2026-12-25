//! WebAssembly interface: plain numbers and pointers, called by web/core.js and web/music.js. One game per module instance.

use crate::front::{picture_size, Front};
use crate::input::Touch;
use crate::rt::{host, SoundEvent};
use crate::synth::Synth;
use crate::{load_files, load_records, Game};
use std::cell::UnsafeCell;

struct Shell {
    front: Option<Front>,
    /// Buffer shared with JavaScript in both directions.
    buf: Vec<u8>,
}
struct Global(UnsafeCell<Shell>);
unsafe impl Sync for Global {}
static SHELL: Global = Global(UnsafeCell::new(Shell { front: None, buf: Vec::new() }));

#[allow(clippy::mut_from_ref)]
fn shell() -> &'static mut Shell {
    unsafe { &mut *SHELL.0.get() }
}
fn front() -> &'static mut Front {
    shell().front.as_mut().expect("game not started")
}
fn take_buffer() -> Vec<u8> {
    std::mem::take(&mut shell().buf)
}
/// Milliseconds from any start.
fn clock() -> f64 {
    #[cfg(target_arch = "wasm32")]
    return unsafe { now() };
    #[cfg(not(target_arch = "wasm32"))]
    return 0.0;
}

/// Makes room for `n` bytes and returns where to write them.
#[no_mangle]
pub extern "C" fn buffer(n: usize) -> *mut u8 {
    let b = &mut shell().buf;
    b.clear();
    b.resize(n, 0);
    b.as_mut_ptr()
}
#[no_mangle]
pub extern "C" fn buffer_len() -> usize {
    shell().buf.len()
}
/// Reads the buffer as the game's files.
#[no_mangle]
pub extern "C" fn use_files() {
    load_files(&take_buffer());
}
/// Reads the buffer as game.data and leaves the SoundFont in it. Returns 0 if that is not possible.
#[no_mangle]
pub extern "C" fn use_data() -> i32 {
    let Ok((files, font)) = crate::unpack(&take_buffer()) else { return 0 };
    load_files(&files);
    shell().buf = font;
    1
}
/// Reads the buffer as saved games.
#[no_mangle]
pub extern "C" fn use_records() {
    load_records(&take_buffer());
}
/// Fills the buffer with the saved games if they changed since the last call; returns 0 if not.
#[no_mangle]
pub extern "C" fn changed_records() -> *const u8 {
    if !std::mem::take(&mut host().records_changed) {
        return std::ptr::null();
    }
    shell().buf = host().export_records();
    shell().buf.as_ptr()
}

/// Starts the game for a window of this size. The buffer has the options as four i32. `date`: milliseconds since 1970.
#[no_mangle]
pub extern "C" fn start(width: f64, height: f64, date: f64) {
    let mut options = [0; 4];
    for (o, b) in options.iter_mut().zip(take_buffer().chunks_exact(4)) {
        *o = i32::from_le_bytes(b.try_into().unwrap());
    }
    shell().front = Some(Front::start(width, height, options, date, clock()));
}
#[no_mangle]
pub extern "C" fn resize(width: f64, height: f64) {
    front().resize(width, height);
}
/// The width of the picture inside a window, or its height.
#[no_mangle]
pub extern "C" fn place(width: f64, height: f64, side: i32) -> f64 {
    let ((w, h), _) = picture_size(width, height);
    if side == 0 {
        w
    } else {
        h
    }
}
/// Computes the frames that are due. Bits of the result: 1 there is a new picture, 2 an option changed, 4 leave the full
/// screen, 8 fill the screen, 16 the player quit.
#[no_mangle]
pub extern "C" fn advance(now: f64) -> i32 {
    let u = front().advance(now, clock);
    let full = u.full_screen.map_or(0, |on| if on { 8 } else { 4 });
    u.drawn as i32 | (u.options as i32) << 1 | full | (u.quit as i32) << 4
}
#[no_mangle]
pub extern "C" fn option(id: usize) -> i32 {
    front().options()[id]
}
#[no_mangle]
pub extern "C" fn volume() -> f32 {
    front().volume()
}
/// 1 if the game fills the screen, 0 if not, -1 if it cannot.
#[no_mangle]
pub extern "C" fn set_full_screen(on: i32) {
    front().set_full_screen(if on < 0 { None } else { Some(on != 0) });
}
#[no_mangle]
pub extern "C" fn width() -> i32 {
    front().game().size().0
}
#[no_mangle]
pub extern "C" fn height() -> i32 {
    front().game().size().1
}
/// The picture as RGBA bytes.
#[no_mangle]
pub extern "C" fn picture() -> *const u32 {
    front().picture().0.as_ptr()
}
/// A key of the keyboard; the buffer has its KeyboardEvent.code. Returns 1 if the game uses it.
#[no_mangle]
pub extern "C" fn key(down: i32, repeated: i32) -> i32 {
    front().key(&String::from_utf8_lossy(&take_buffer()), down != 0, repeated != 0) as i32
}
/// kind: 0 down, 1 up, 2 move. x and y go from 0 to 1.
#[no_mangle]
pub extern "C" fn finger(id: i32, x: f32, y: f32, kind: i32, mouse: i32) {
    let kind = [Touch::Down, Touch::Up, Touch::Move][kind as usize];
    front().finger(id, x, y, kind, mouse != 0);
}
#[no_mangle]
pub extern "C" fn pad(id: i32, buttons: u32, x: f32, y: f32) {
    front().pad(id, buttons, x, y);
}
#[no_mangle]
pub extern "C" fn release_all() {
    front().release_all();
}
#[no_mangle]
pub extern "C" fn pause() {
    front().pause();
}
#[no_mangle]
pub extern "C" fn resume() {
    front().resume(clock());
}
/// Which screen the game shows, for tests.
#[no_mangle]
pub extern "C" fn state() -> i32 {
    front().game().state()
}

/// Touch targets of the last frame as x, y, width, height (i32) in the buffer, for tests; returns their number.
#[no_mangle]
pub extern "C" fn targets() -> usize {
    shell().buf = host().targets.iter().flatten().flat_map(|v| v.to_le_bytes()).collect();
    host().targets.len()
}

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
extern "C" {
    /// kind 0 create (the file is in the buffer), 1 start (arg: loops, -1 endless), 2 stop, 3 close, 4 vibrate (id: ms).
    fn sound_event(kind: i32, id: i32, arg: i32);
    fn now() -> f64;
}

/// Hands the sound events of the last frame to JavaScript.
#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn flush_sounds() {
    for e in std::mem::take(&mut host().sounds) {
        let (kind, id, arg) = match e {
            SoundEvent::Create(id, data) => {
                shell().buf = data;
                (0, id, 0)
            }
            SoundEvent::Start(id, loops) => (1, id, loops),
            SoundEvent::Stop(id) => (2, id, 0),
            SoundEvent::Close(id) => (3, id, 0),
            SoundEvent::Vibrate(ms) => (4, ms, 0),
        };
        unsafe { sound_event(kind, id, arg) }
    }
}
#[no_mangle]
pub extern "C" fn buffer_ptr() -> *const u8 {
    shell().buf.as_ptr()
}
#[no_mangle]
pub extern "C" fn sound_ended(id: i32) {
    host().sound_ended(id);
}

// ---- the original game, for tests/wasm.mjs ----------------------------------------------------------------------------

struct Original(UnsafeCell<Option<Game>>);
unsafe impl Sync for Original {}
static ORIGINAL: Original = Original(UnsafeCell::new(None));

fn original() -> &'static mut Game {
    unsafe { (*ORIGINAL.0.get()).as_mut().expect("game not started") }
}
#[no_mangle]
pub extern "C" fn original_start(date: f64) {
    host().now = date as i64;
    unsafe { *ORIGINAL.0.get() = Some(Game::start(800, 480, false)) };
}
#[no_mangle]
pub extern "C" fn original_frame(ms: i32) {
    original().frame(ms as i64);
    host().sounds.clear();
}
#[no_mangle]
pub extern "C" fn original_key(code: i32, down: i32) {
    original().key(code, down != 0);
}
#[no_mangle]
pub extern "C" fn original_pointer(x: i32, y: i32, kind: i32) {
    original().pointer(x, y, kind);
}
/// 0: state, 1: state of the main loop, 2: checksum of the picture.
#[no_mangle]
pub extern "C" fn original_value(which: i32) -> i32 {
    match which {
        0 => original().state(),
        1 => original().loop_state(),
        _ => original().hash() as i32,
    }
}

// ---- music, in an instance of its own ---------------------------------------------------------------------------------

struct Music {
    synth: Option<Synth>,
    out: [Vec<f32>; 2],
}
struct GlobalMusic(UnsafeCell<Music>);
unsafe impl Sync for GlobalMusic {}
static MUSIC: GlobalMusic = GlobalMusic(UnsafeCell::new(Music { synth: None, out: [Vec::new(), Vec::new()] }));

#[allow(clippy::mut_from_ref)]
fn music() -> &'static mut Music {
    unsafe { &mut *MUSIC.0.get() }
}
fn synth() -> &'static mut Synth {
    music().synth.as_mut().expect("no SoundFont")
}

/// Reads the buffer as a SoundFont.
#[no_mangle]
pub extern "C" fn music_init(rate: f64) {
    music().synth = Some(Synth::new(&take_buffer(), rate).unwrap());
}
/// Reads the buffer as a MIDI file; returns 0 if it is none.
#[no_mangle]
pub extern "C" fn music_create(id: i32) -> i32 {
    synth().create(id, &take_buffer()).is_ok() as i32
}
#[no_mangle]
pub extern "C" fn music_start(id: i32, loops: i32) {
    synth().start(id, loops);
}
#[no_mangle]
pub extern "C" fn music_stop(id: i32) {
    synth().stop(id);
}
#[no_mangle]
pub extern "C" fn music_close(id: i32) {
    synth().close(id);
}
/// A piece that ended, or -1.
#[no_mangle]
pub extern "C" fn music_ended() -> i32 {
    synth().ended().unwrap_or(-1)
}
/// The next `n` samples, of the left (0) or right (1) side; the left one computes both.
#[no_mangle]
pub extern "C" fn music_render(n: usize, side: usize) -> *const f32 {
    let out = &mut music().out;
    if side == 0 {
        for o in out.iter_mut() {
            o.clear();
            o.resize(n, 0.0);
        }
        let [left, right] = out;
        synth().render(left, right);
    }
    out[side].as_ptr()
}
