//! The native methods of android/java/org/ssasr/racing/Game.java.
use jni::objects::{JByteArray, JClass, JFloatArray, JObject};
use jni::sys::{jboolean, jbyteArray, jfloat, jint, JNIEnv as RawEnv};
use jni::JNIEnv;
use ssasr_j2me::front::{default_options, picture_place, Front, PICTURE};
use ssasr_j2me::input::Touch;
use ssasr_j2me::mixer::{mixer, Mixer, Speaker};
use ssasr_j2me::rt::host;
use ssasr_j2me::scale::Scaler;
use std::cell::UnsafeCell;
use std::ffi::{c_char, c_int, c_void};
use std::sync::Mutex;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

struct App {
    begin: Instant,
    front: Front,
    speaker: Speaker,
    scaler: Scaler,
    vibration: i32,
}

/// Only the game's thread uses it.
struct Global(UnsafeCell<Option<App>>);
unsafe impl Sync for Global {}
static APP: Global = Global(UnsafeCell::new(None));
/// Belongs to the sound thread; filled once.
static MIXER: Mutex<Option<Mixer>> = Mutex::new(None);

#[allow(clippy::mut_from_ref)]
fn app() -> &'static mut App {
    unsafe { (*APP.0.get()).as_mut().expect("game not started") }
}
impl App {
    fn now(&self) -> f64 {
        self.begin.elapsed().as_secs_f64() * 1000.0
    }
    fn play(&mut self) {
        while let Some(id) = self.speaker.ended() {
            host().sound_ended(id);
        }
        self.vibration = self.vibration.max(self.speaker.play(self.front.sounds()));
    }
}

#[repr(C)]
struct Buffer {
    width: i32,
    height: i32,
    stride: i32,
    format: i32,
    bits: *mut u32,
    reserved: [u32; 6],
}
#[link(name = "android")]
extern "C" {
    fn ANativeWindow_fromSurface(env: *mut RawEnv, surface: jni::sys::jobject) -> *mut c_void;
    fn ANativeWindow_release(window: *mut c_void);
    fn ANativeWindow_setBuffersGeometry(window: *mut c_void, width: i32, height: i32, format: i32) -> i32;
    fn ANativeWindow_lock(window: *mut c_void, buffer: *mut Buffer, dirty: *mut c_void) -> i32;
    fn ANativeWindow_unlockAndPost(window: *mut c_void) -> i32;
}
#[link(name = "log")]
extern "C" {
    fn __android_log_write(level: c_int, tag: *const c_char, text: *const c_char) -> c_int;
}
const RGBX_8888: i32 = 2;
const ERROR: c_int = 6;

fn bytes(env: &JNIEnv, a: &JByteArray) -> Option<Vec<u8>> {
    if a.is_null() {
        None
    } else {
        env.convert_byte_array(a).ok()
    }
}

#[no_mangle]
extern "system" fn Java_dev_ssasr_play_j2me_Game_start<'a>(
    env: JNIEnv<'a>,
    _: JClass<'a>,
    data: JByteArray<'a>,
    saves: JByteArray<'a>,
    options: JByteArray<'a>,
    w: jfloat,
    h: jfloat,
    rate: jint,
) -> jboolean {
    ssasr_j2me::rt::on_crash(|report| {
        if let Ok(text) = std::ffi::CString::new(report) {
            unsafe { __android_log_write(ERROR, c"ssasr".as_ptr(), text.as_ptr()) };
        }
    });
    let Some(Ok((files, font))) = bytes(&env, &data).map(|d| ssasr_j2me::unpack(&d)) else { return 0 };
    ssasr_j2me::load_files(&files);
    if let Some(saves) = bytes(&env, &saves) {
        ssasr_j2me::load_records(&saves);
    }
    let mut chosen = default_options(true);
    for (o, b) in chosen.iter_mut().zip(bytes(&env, &options).unwrap_or_default()) {
        *o = b as i32;
    }
    let Ok((speaker, m)) = mixer(&font, rate as f64) else { return 0 };
    *MIXER.lock().unwrap() = Some(m);
    let date = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64);
    let front = Front::start(w as f64, h as f64, chosen, date, 0.0);
    speaker.set_volume(front.volume());
    unsafe { *APP.0.get() = Some(App { begin: Instant::now(), front, speaker, scaler: Scaler::default(), vibration: 0 }) };
    1
}
#[no_mangle]
extern "system" fn Java_dev_ssasr_play_j2me_Game_resize(_: JNIEnv, _: JClass, w: jfloat, h: jfloat) {
    app().front.resize(w as f64, h as f64);
}
#[no_mangle]
extern "system" fn Java_dev_ssasr_play_j2me_Game_advance(_: JNIEnv, _: JClass) -> jint {
    let a = app();
    let begin = a.begin;
    let u = a.front.advance(a.now(), || begin.elapsed().as_secs_f64() * 1000.0);
    a.play();
    if u.options {
        a.speaker.set_volume(a.front.volume());
    }
    let full = u.full_screen.map_or(0, |on| if on { 8 } else { 4 });
    u.drawn as i32 | (u.options as i32) << 1 | full | (u.quit as i32) << 4
}
#[no_mangle]
extern "system" fn Java_dev_ssasr_play_j2me_Game_waitTime(_: JNIEnv, _: JClass) -> jint {
    app().front.wait(app().now()).ceil() as jint
}
#[no_mangle]
extern "system" fn Java_dev_ssasr_play_j2me_Game_draw<'a>(
    env: JNIEnv<'a>,
    _: JClass<'a>,
    surface: JObject<'a>,
    w: jint,
    h: jint,
    left: jint,
    top: jint,
    right: jint,
    bottom: jint,
) {
    let a = app();
    unsafe {
        let window = ANativeWindow_fromSurface(env.get_raw(), surface.as_raw());
        if window.is_null() {
            return;
        }
        ANativeWindow_setBuffersGeometry(window, w, h, RGBX_8888);
        let mut b: Buffer = std::mem::zeroed();
        if ANativeWindow_lock(window, &mut b, std::ptr::null_mut()) == 0 {
            let stride = b.stride as usize;
            let out = std::slice::from_raw_parts_mut(b.bits, stride * b.height as usize);
            let (x, y, pw, ph) = picture_place((b.width - left - right).max(1) as u32, (b.height - top - bottom).max(1) as u32);
            if (pw as i32, ph as i32) != (b.width, b.height) {
                out.fill(0xFF000000);
            }
            let start = (y as usize + top as usize) * stride + x as usize + left as usize;
            let smooth = a.front.options()[PICTURE] == 1;
            let (picture, w, h) = a.front.picture();
            a.scaler.draw(picture, (w as usize, h as usize), &mut out[start..], stride, (pw as usize, ph as usize), smooth);
            ANativeWindow_unlockAndPost(window);
        }
        ANativeWindow_release(window);
    }
}
#[no_mangle]
extern "system" fn Java_dev_ssasr_play_j2me_Game_options(env: JNIEnv, _: JClass) -> jbyteArray {
    let bytes = app().front.options().map(|v| v as u8);
    env.byte_array_from_slice(&bytes).map_or(std::ptr::null_mut(), |a| a.into_raw())
}
#[no_mangle]
extern "system" fn Java_dev_ssasr_play_j2me_Game_saves(env: JNIEnv, _: JClass) -> jbyteArray {
    let saves = app().front.records().and_then(|r| env.byte_array_from_slice(&r).ok());
    saves.map_or(std::ptr::null_mut(), |a| a.into_raw())
}
#[no_mangle]
extern "system" fn Java_dev_ssasr_play_j2me_Game_vibration(_: JNIEnv, _: JClass) -> jint {
    std::mem::take(&mut app().vibration)
}
#[no_mangle]
extern "system" fn Java_dev_ssasr_play_j2me_Game_finger(
    _: JNIEnv,
    _: JClass,
    id: jint,
    x: jfloat,
    y: jfloat,
    kind: jint,
    mouse: jboolean,
) {
    let kind = [Touch::Down, Touch::Up, Touch::Move][kind as usize];
    app().front.finger(id, x, y, kind, mouse != 0);
}
#[no_mangle]
extern "system" fn Java_dev_ssasr_play_j2me_Game_key(_: JNIEnv, _: JClass, code: jint, down: jboolean, repeated: jboolean) {
    // Android's numbers of the keys that src/input.rs knows by their names on the web.
    let name = match code {
        4 => "BrowserBack",
        19 => "ArrowUp",
        20 => "ArrowDown",
        21 => "ArrowLeft",
        22 => "ArrowRight",
        29 => "KeyA",
        31 => "KeyC",
        32 => "KeyD",
        33 => "KeyE",
        44 => "KeyP",
        47 => "KeyS",
        51 => "KeyW",
        52 => "KeyX",
        54 => "KeyZ",
        59 => "ShiftLeft",
        60 => "ShiftRight",
        62 => "Space",
        66 => "Enter",
        67 => "Backspace",
        111 => "Escape",
        160 => "NumpadEnter",
        _ => return,
    };
    app().front.key(name, down != 0, repeated != 0);
}
#[no_mangle]
extern "system" fn Java_dev_ssasr_play_j2me_Game_pad(_: JNIEnv, _: JClass, id: jint, buttons: jint, x: jfloat, y: jfloat) {
    app().front.pad(id, buttons as u32, x, y);
}
#[no_mangle]
extern "system" fn Java_dev_ssasr_play_j2me_Game_pause(_: JNIEnv, _: JClass) {
    app().front.pause();
    app().play();
}
#[no_mangle]
extern "system" fn Java_dev_ssasr_play_j2me_Game_resume(_: JNIEnv, _: JClass) {
    let now = app().now();
    app().front.resume(now);
}
#[no_mangle]
extern "system" fn Java_dev_ssasr_play_j2me_Game_render<'a>(env: JNIEnv<'a>, _: JClass<'a>, out: JFloatArray<'a>) {
    let mut samples = vec![0.0; env.get_array_length(&out).unwrap_or(0) as usize];
    if let Some(m) = &mut *MIXER.lock().unwrap() {
        m.render(&mut samples);
    }
    let _ = env.set_float_array_region(&out, 0, &samples);
}
