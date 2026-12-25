//! The phone around the game: clock, files in the JAR, record stores and media players.

use super::*;
use std::collections::BTreeMap;

pub enum SoundEvent {
    /// A player was created for these file bytes.
    Create(i32, Vec<u8>),
    /// Start playing; the count is the number of loops, -1 for endless.
    Start(i32, i32),
    Stop(i32),
    Close(i32),
    /// Vibrate for some milliseconds.
    Vibrate(i32),
}

pub struct Host {
    pub now: i64,
    pub files: BTreeMap<String, Rc<Vec<u8>>>,
    pub records: BTreeMap<String, Vec<Vec<u8>>>,
    /// Set when a record store changed and should be saved.
    pub records_changed: bool,
    pub sounds: Vec<SoundEvent>,
    players: Vec<Player>,
    /// Touch targets the game tested during the last frame: x, y, width, height.
    pub targets: Vec<[i32; 4]>,
    /// Where the game's coordinates begin in the picture.
    pub origin: (i32, i32),
    /// The options that hd/Hd.java adds: volume 0-3, phone speed, smooth pixels, full screen (-1: impossible).
    pub settings: [i32; 4],
    /// What the player uses: 0 touch, 1 keyboard, 2 controller.
    pub controls: usize,
}

struct Global(UnsafeCell<Host>);
unsafe impl Sync for Global {}
static HOST: Global = Global(UnsafeCell::new(Host {
    now: 1_000_000,
    files: BTreeMap::new(),
    records: BTreeMap::new(),
    records_changed: false,
    sounds: Vec::new(),
    players: Vec::new(),
    targets: Vec::new(),
    origin: (0, 0),
    settings: [3, 0, 0, 0],
    controls: 0,
}));

impl Host {
    /// Saved games as one buffer: for each record u16 store name length, name, u32 size, data (little endian).
    pub fn export_records(&self) -> Vec<u8> {
        let mut out = Vec::new();
        for (name, rows) in &self.records {
            for r in rows {
                out.extend((name.len() as u16).to_le_bytes());
                out.extend(name.as_bytes());
                out.extend((r.len() as u32).to_le_bytes());
                out.extend(r);
            }
        }
        out
    }
}

/// The only instance. Callers keep the reference for a single expression.
#[allow(clippy::mut_from_ref)]
pub fn host() -> &'static mut Host {
    unsafe { &mut *HOST.0.get() }
}

impl Host {
    /// The browser finished playing this sound.
    pub fn sound_ended(&mut self, id: i32) {
        if let Some(p) = self.players.iter().find(|p| p.id == id) {
            p.state.set(300);
        }
    }
}

pub fn host_now_0() -> i64 {
    host().now
}
pub fn host_hit_4(x: i32, y: i32, w: i32, h: i32) {
    let r = [x + host().origin.0, y + host().origin.1, w, h];
    if !host().targets.contains(&r) {
        host().targets.push(r);
    }
}
/// See `Graphics::set_stage`; also computes the values again that the game derives from the screen size.
pub fn host_set_stage_5(g: Graphics, x: i32, y: i32, w: i32, h: i32) {
    g.set_stage(x, y, w, h);
    host().origin = (x, y);
    crate::s8000::resize_statics();
}
pub fn host_extend_8(g: Graphics, x: i32, y: i32, w: i32, h: i32, left: i32, right: i32, below: i32) {
    g.extend(x, y, w, h, left, right, below);
}
pub fn host_backdrop_1(g: Graphics) {
    g.backdrop();
}
pub fn host_setting_1(i: i32) -> i32 {
    host().settings[i as usize]
}
pub fn host_set_2(i: i32, v: i32) {
    host().settings[i as usize] = v;
}

/// How the game's texts name the controls, and what to call them for a keyboard and for a controller.
/// The digits after backslashes change the colour.
const WORDING: [(&str, [&str; 2]); 23] = [
    ("TOUCH THE SCREEN", ["PRESS SPACE", "PRESS A"]),
    ("BY TOUCHING\\2 YOUR CAR ", ["BY HOLDING\\2 SPACE ", "BY HOLDING\\2 A "]),
    ("HOLD ITEM BOX:", ["HOLD ENTER:", "HOLD X:"]),
    ("TOUCH JUMP ICON:", ["SPACE:", "A:"]),
    ("TOUCH ITEM BOX:", ["ENTER:", "X:"]),
    ("TOUCH RING GAUGE:", ["SHIFT:", "Y:"]),
    ("TOUCH YOUR CAR:", ["DOWN ARROW:", "B:"]),
    ("THE\\2 JUMP ICON", ["\\2SPACE", "\\2A"]),
    ("THE JUMP ICON", ["SPACE", "A"]),
    ("THE\\2 ITEM ICON", ["\\2ENTER", "\\2X"]),
    ("THE ITEM ICON", ["ENTER", "X"]),
    ("HOLD THE\\2 ITEM BOX", ["HOLD\\2 ENTER", "HOLD\\2 X"]),
    ("HOLD THE \\2ITEM BOX", ["HOLD\\2 ENTER", "HOLD\\2 X"]),
    ("HOLD THE \\2 ITEM BOX", ["HOLD\\2 ENTER", "HOLD\\2 X"]),
    ("HOLD THE ITEM BOX", ["HOLD ENTER", "HOLD X"]),
    ("THE\\2 RING GAUGE", ["\\2SHIFT", "\\2Y"]),
    ("THE \\2 RING GAUGE", ["\\2SHIFT", "\\2Y"]),
    ("THE RING GAUGE", ["SHIFT", "Y"]),
    ("THE\\2 SKIP ICON", ["\\2ESC", "\\2START"]),
    ("THE \\2SKIP ICON", ["\\2ESC", "\\2START"]),
    ("YOUR CAR", ["DOWN ARROW", "B"]),
    ("VIRTUAL PAD", ["ARROW", "STICK"]),
    ("TOUCH", ["PRESS", "PRESS"]),
];

/// Names the controls of what the player uses instead of touch controls.
pub fn host_wording_1(text: JStr) -> JStr {
    let controls = host().controls;
    if controls == 0 || text.is_null() {
        return text;
    }
    let old = text.to_rust();
    if !old.contains("TOUCH") && !old.contains("VIRTUAL PAD") {
        return text;
    }
    let new = WORDING.iter().fold(old, |t, (a, b)| t.replace(a, b[controls - 1]));
    jstr(&new)
}
pub fn host_repaint() {}
pub fn host_set_full_screen_mode(_: bool) {}

// ---- streams --------------------------------------------------------------------------------------------------------

pub struct Bytes {
    data: Rc<Vec<u8>>,
    pos: J<i32>,
}
pub type InputStream = Ref<Bytes>;
pub type ByteArrayInputStream = InputStream;
pub type DataInputStream = InputStream;

/// Arguments of the stream constructors used by the game: bytes, or another stream to read from.
pub trait Source {
    fn open(self) -> InputStream;
}
impl Source for Arr<i8> {
    fn open(self) -> InputStream {
        stream(Rc::new(self.to_vec().iter().map(|&b| b as u8).collect()))
    }
}
impl Source for InputStream {
    fn open(self) -> InputStream {
        self
    }
}
fn stream(data: Rc<Vec<u8>>) -> InputStream {
    Ref::from(Bytes { data, pos: J::new(0) })
}

pub fn host_open_1(name: JStr) -> InputStream {
    host().files.get(&name.to_rust()).map_or(Ref::NULL, |b| stream(b.clone()))
}

impl InputStream {
    pub fn new_1(s: impl Source) -> Self {
        s.open()
    }
    pub fn read_0(&self) -> i32 {
        let p = self.pos.get();
        match self.data.get(p as usize) {
            Some(&b) => {
                self.pos.set(p + 1);
                b as i32
            }
            None => -1,
        }
    }
    pub fn read_3(&self, out: Arr<i8>, at: i32, n: i32) -> i32 {
        if out.is_null() || at < 0 || n < 0 || at + n > out.len() {
            panic!("IndexOutOfBoundsException");
        }
        let p = self.pos.get();
        let k = n.min(self.data.len() as i32 - p);
        if k <= 0 {
            return if n == 0 { 0 } else { -1 };
        }
        for i in 0..k {
            out.put(at + i, self.data[(p + i) as usize] as i8);
        }
        self.pos.set(p + k);
        k
    }
    pub fn read_byte(&self) -> i8 {
        match self.read_0() {
            -1 => panic!("EOFException"),
            b => b as i8,
        }
    }
    pub fn read_short(&self) -> i16 {
        let (a, b) = (self.read_0(), self.read_0());
        if b < 0 {
            panic!("EOFException");
        }
        (a << 8 | b) as i16
    }
    pub fn close(&self) {
        let _ = &**self;
    }
}

// ---- record stores --------------------------------------------------------------------------------------------------

pub struct Store(String);
pub type RecordStore = Ref<Store>;

pub fn record_store_open_record_store_2(name: JStr, create: bool) -> RecordStore {
    let n = name.to_rust();
    if !host().records.contains_key(&n) {
        if !create {
            panic!("RecordStoreNotFoundException");
        }
        host().records.insert(n.clone(), Vec::new());
    }
    Ref::from(Store(n))
}

impl RecordStore {
    fn rows(&self) -> &'static mut Vec<Vec<u8>> {
        host().records.get_mut(&(**self).0).expect("record store")
    }
    pub fn get_num_records(&self) -> i32 {
        self.rows().len() as i32
    }
    pub fn get_record(&self, i: i32) -> Arr<i8> {
        Arr::of(self.rows()[i as usize - 1].iter().map(|&b| b as i8).collect())
    }
    pub fn set_record(&self, i: i32, b: Arr<i8>, from: i32, n: i32) {
        self.rows()[i as usize - 1] = (from..from + n).map(|k| b.at(k) as u8).collect();
        host().records_changed = true;
    }
    pub fn add_record(&self, b: Arr<i8>, from: i32, n: i32) -> i32 {
        self.rows().push((from..from + n).map(|k| b.at(k) as u8).collect());
        host().records_changed = true;
        self.get_num_records()
    }
    pub fn close_record_store(&self) {
        let _ = &**self;
    }
}

// ---- sound ----------------------------------------------------------------------------------------------------------

pub struct PlayerData {
    id: i32,
    loops: J<i32>,
    state: J<i32>,
}
pub type Player = Ref<PlayerData>;

pub fn manager_create_player_2(s: InputStream, _mime: JStr) -> Player {
    static NEXT: J<i32> = J::new(0);
    let id = NEXT.pre_inc();
    let p = Ref::from(PlayerData { id, loops: J::new(1), state: J::new(100) });
    host().sounds.push(SoundEvent::Create(id, s.data.to_vec()));
    host().players.push(p.clone());
    p
}

impl Player {
    pub fn realize(&self) {
        self.state.set(200);
    }
    pub fn prefetch(&self) {
        self.state.set(300);
    }
    pub fn deallocate(&self) {
        let _ = &**self;
    }
    pub fn set_loop_count(&self, n: i32) {
        self.loops.set(n);
    }
    pub fn get_state(&self) -> i32 {
        self.state.get()
    }
    pub fn start(&self) {
        self.state.set(400);
        host().sounds.push(SoundEvent::Start(self.id, self.loops.get()));
    }
    pub fn stop(&self) {
        self.state.set(300);
        host().sounds.push(SoundEvent::Stop(self.id));
    }
    pub fn close(&self) {
        self.state.set(0);
        host().sounds.push(SoundEvent::Close(self.id));
        host().players.retain(|p| p.id != self.id);
    }
}

/// javax.microedition.midlet.MIDlet and Display only travel through the game as opaque references.
pub struct Opaque;
pub type MIDlet = Ref<Opaque>;
pub type Display = Ref<Opaque>;
impl Display {
    pub fn vibrate(&self, ms: i32) -> bool {
        host().sounds.push(SoundEvent::Vibrate(ms));
        true
    }
}
