//! Plays the game's MIDI music with a SoundFont. The page runs this in the audio thread, in a module instance of its own.
//!
//! It works like "Gervill", the software synthesiser of OpenJDK (com.sun.media.sound), with its default settings, because
//! that is what plays the music in FreeJ2ME-Plus. Left out is what the game's music does not use, such as portamento.

use std::f64::consts::PI;
use std::sync::Arc;

const CONTROL_RATE: f64 = 147.0;
const VOICES: usize = 64;

// ---- SoundFont ------------------------------------------------------------------------------------------------------

struct Sample {
    start: usize,
    end: usize,
    loop_start: usize,
    loop_end: usize,
    rate: f64,
    root: i32,
    correction: i32,
}

/// What sounds for a range of keys and velocities.
struct Region {
    keys: (u8, u8),
    velocities: (u8, u8),
    exclusive: i32,
    sample: usize,
    /// SoundFont generators, instrument plus preset.
    gens: [i32; 60],
}

struct Preset {
    bank: i32,
    program: i32,
    regions: Vec<Arc<Region>>,
}

pub struct Font {
    data: Vec<f32>,
    samples: Vec<Sample>,
    presets: Vec<Preset>,
}

mod gen {
    pub const MOD_LFO_TO_PITCH: usize = 5;
    pub const VIB_LFO_TO_PITCH: usize = 6;
    pub const MOD_ENV_TO_PITCH: usize = 7;
    pub const FILTER_CUTOFF: usize = 8;
    pub const FILTER_Q: usize = 9;
    pub const MOD_LFO_TO_FILTER: usize = 10;
    pub const MOD_ENV_TO_FILTER: usize = 11;
    pub const MOD_LFO_TO_VOLUME: usize = 13;
    pub const CHORUS: usize = 15;
    pub const REVERB: usize = 16;
    pub const PAN: usize = 17;
    pub const DELAY_MOD_LFO: usize = 21;
    pub const FREQ_MOD_LFO: usize = 22;
    pub const DELAY_VIB_LFO: usize = 23;
    pub const FREQ_VIB_LFO: usize = 24;
    /// Delay, attack, hold, decay, sustain, release, key to hold, key to decay.
    pub const MOD_ENV: usize = 25;
    pub const VOL_ENV: usize = 33;
    pub const INSTRUMENT: usize = 41;
    pub const KEYS: usize = 43;
    pub const VELOCITIES: usize = 44;
    pub const ATTENUATION: usize = 48;
    pub const COARSE_TUNE: usize = 51;
    pub const FINE_TUNE: usize = 52;
    pub const SAMPLE: usize = 53;
    pub const SAMPLE_MODE: usize = 54;
    pub const SCALE_TUNING: usize = 56;
    pub const EXCLUSIVE: usize = 57;
    pub const ROOT: usize = 58;

    pub fn defaults() -> [i32; 60] {
        let mut d = [0; 60];
        d[FILTER_CUTOFF] = 13500;
        for i in [DELAY_MOD_LFO, DELAY_VIB_LFO] {
            d[i] = -12000;
        }
        for env in [MOD_ENV, VOL_ENV] {
            for i in [0, 1, 2, 3, 5] {
                d[env + i] = -12000;
            }
        }
        d[SCALE_TUNING] = 100;
        d[ROOT] = -1;
        d
    }
}

fn u16_at(b: &[u8], p: usize) -> usize {
    b[p] as usize | (b[p + 1] as usize) << 8
}
fn u32_at(b: &[u8], p: usize) -> usize {
    u16_at(b, p) | u16_at(b, p + 2) << 16
}

type Zone = Vec<(usize, i32)>;

impl Font {
    pub fn new(b: &[u8]) -> Result<Font, String> {
        let chunk = |name: &[u8]| -> Result<&[u8], String> {
            // Lists of chunks follow the 12 bytes of the RIFF header; "sdta" and "pdta" lie one level deeper.
            let mut p = 12;
            while p + 12 <= b.len() {
                let end = p + 8 + u32_at(b, p + 4);
                let mut q = p + 12;
                while q + 8 <= end.min(b.len()) {
                    let n = u32_at(b, q + 4);
                    if &b[q..q + 4] == name {
                        return b.get(q + 8..q + 8 + n).ok_or("The SoundFont is cut off.".into());
                    }
                    q += 8 + n + (n & 1);
                }
                p = end + (end & 1);
            }
            Err("This is not a SoundFont.".into())
        };
        let data = chunk(b"smpl")?.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0).collect();
        let samples = chunk(b"shdr")?
            .chunks_exact(46)
            .map(|h| {
                let start = u32_at(h, 20);
                Sample {
                    start,
                    end: u32_at(h, 24),
                    loop_start: u32_at(h, 28).saturating_sub(start),
                    loop_end: u32_at(h, 32).saturating_sub(start),
                    rate: u32_at(h, 36) as f64,
                    root: h[40] as i32,
                    correction: h[41] as i8 as i32,
                }
            })
            .collect();

        // Presets and instruments are lists of zones; a first zone without a link has values for the others.
        let zones = |bags: &[u8], gens: &[u8], from: usize, to: usize, link: usize| -> (Zone, Vec<Zone>) {
            let mut all: Vec<Zone> = (from..to)
                .map(|i| {
                    (u16_at(bags, 4 * i)..u16_at(bags, 4 * i + 4))
                        .map(|g| {
                            let value = u16_at(gens, 4 * g + 2) as u16;
                            (
                                u16_at(gens, 4 * g),
                                if [gen::KEYS, gen::VELOCITIES, link].contains(&u16_at(gens, 4 * g)) {
                                    value as i32
                                } else {
                                    value as i16 as i32
                                },
                            )
                        })
                        .collect()
                })
                .collect();
            let global = if all.first().is_some_and(|z| !z.iter().any(|g| g.0 == link)) { all.remove(0) } else { Zone::new() };
            all.retain(|z| z.iter().any(|g| g.0 == link));
            (global, all)
        };
        let find = |z: &Zone, g: usize| z.iter().rev().find(|e| e.0 == g).map(|e| e.1);
        let range = |a: &Zone, b: &Zone, g: usize| {
            let r = |z| find(z, g).map_or((0, 127), |v| (v as u8, (v >> 8) as u8));
            (r(a).0.max(r(b).0), r(a).1.min(r(b).1))
        };
        let (phdr, pbag, pgen) = (chunk(b"phdr")?, chunk(b"pbag")?, chunk(b"pgen")?);
        let (inst, ibag, igen) = (chunk(b"inst")?, chunk(b"ibag")?, chunk(b"igen")?);
        let mut presets = Vec::new();
        for p in 0..phdr.len() / 38 - 1 {
            let h = &phdr[38 * p..];
            let mut regions = Vec::new();
            let (preset_global, preset_zones) = zones(pbag, pgen, u16_at(h, 24), u16_at(h, 62), gen::INSTRUMENT);
            for pz in &preset_zones {
                let i = 22 * find(pz, gen::INSTRUMENT).unwrap() as usize;
                let (global, layer) = zones(ibag, igen, u16_at(inst, i + 20), u16_at(inst, i + 42), gen::SAMPLE);
                for z in &layer {
                    let mut gens = gen::defaults();
                    for &(g, v) in global.iter().chain(z).filter(|e| e.0 < 60) {
                        gens[g] = v;
                    }
                    let mut added = [0; 60];
                    for &(g, v) in pz.iter().chain(&preset_global).filter(|e| e.0 < 60) {
                        added[g] = v;
                    }
                    (0..60).for_each(|g| gens[g] += added[g]);
                    regions.push(Arc::new(Region {
                        keys: range(z, pz, gen::KEYS),
                        velocities: range(z, pz, gen::VELOCITIES),
                        exclusive: find(z, gen::EXCLUSIVE).unwrap_or(0),
                        sample: find(z, gen::SAMPLE).unwrap() as usize,
                        gens,
                    }));
                }
            }
            presets.push(Preset { program: u16_at(h, 20) as i32, bank: u16_at(h, 22) as i32, regions });
        }
        Ok(Font { data, samples, presets })
    }

    fn preset(&self, channel: usize, program: i32) -> Option<&Preset> {
        let bank = if channel == 9 { 128 } else { 0 };
        let find = |n| self.presets.iter().find(|p| p.bank == bank && p.program == n);
        find(program).or_else(|| find(0))
    }
}

// ---- parts of a voice -----------------------------------------------------------------------------------------------

fn seconds(timecents: f64) -> f64 {
    2f64.powf(timecents / 1200.0)
}
fn timecents(v: i32) -> f64 {
    if v == -12000 {
        f64::NEG_INFINITY
    } else {
        v as f64
    }
}
fn hertz(cents: f64) -> f64 {
    440.0 * ((cents - 6900.0) * (2f64.ln() / 1200.0)).exp()
}
/// The loudness of a velocity or controller value in tenths of a decibel.
fn loudness(value: f64) -> f64 {
    (400.0 * value.log10()).clamp(-960.0, 0.0)
}

#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Off,
    Delay,
    Attack,
    Hold,
    Decay,
    Sustain,
    Release,
    Shutdown,
    End,
}

#[derive(Clone, Copy, PartialEq)]
enum Gate {
    On,
    Released,
    /// Another note of the same group, such as a closing hi-hat, cuts this one off.
    Cut,
}

struct Envelope {
    delay: f64,
    attack: f64,
    hold: f64,
    decay: f64,
    sustain: f64,
    release: f64,
    stage: Stage,
    at: i32,
    count: i32,
    from: f64,
    out: f64,
}

impl Envelope {
    fn new(g: &[i32], key: i32) -> Envelope {
        let by_key = |v: i32, k: i32| {
            if v == -12000 {
                f64::NEG_INFINITY
            } else {
                (v + k * (60 - key)) as f64
            }
        };
        Envelope {
            delay: timecents(g[0]),
            attack: timecents(g[1]),
            hold: by_key(g[2], g[6]),
            decay: by_key(g[3], g[7]),
            sustain: (1000 - g[4]).clamp(0, 1000) as f64 / 1000.0,
            release: timecents(g[5]),
            stage: Stage::Off,
            at: 0,
            count: 0,
            from: 0.0,
            out: 0.0,
        }
    }
    fn enter(&mut self, stage: Stage, time: f64) {
        self.stage = stage;
        self.count = (time * CONTROL_RATE) as i32;
        self.at = 0;
    }
    fn end(&mut self) {
        self.out = 0.0;
        self.stage = Stage::End;
    }

    fn step(&mut self, gate: Gate) {
        use Stage::*;
        if matches!(self.stage, Delay | Attack | Hold | Decay | Sustain) {
            if gate == Gate::Cut {
                self.from = self.out;
                self.enter(Shutdown, 0.015);
            } else if gate == Gate::Released {
                if self.release == f64::NEG_INFINITY {
                    return self.end();
                }
                self.enter(Release, seconds(self.release));
                self.at = (self.count as f64 * (1.0 - self.out)) as i32;
            }
        }
        if self.stage == Off {
            self.enter(Delay, 0.0);
            self.at = (seconds(self.delay) * CONTROL_RATE) as i32;
        }
        self.at += if self.stage == Delay { -1 } else { 1 };
        let done = self.at >= self.count;
        let part = self.at as f64 / self.count as f64;
        match self.stage {
            Delay => {
                if self.at < 0 {
                    if self.attack == f64::NEG_INFINITY {
                        self.out = 1.0;
                        self.enter(Hold, seconds(self.hold));
                    } else {
                        self.enter(Attack, seconds(self.attack));
                    }
                }
            }
            Attack => {
                self.out = if done { 1.0 } else { (1.0 + 40.0 / 96.0 * part.log10()).clamp(0.0, 1.0) };
                if done {
                    // The original goes on with the numbers of the attack, so it holds the peak for one step.
                    self.stage = Hold;
                }
            }
            Hold => {
                if done {
                    self.enter(Decay, seconds(self.decay));
                }
            }
            Decay => {
                self.out = if done { self.sustain } else { 1.0 - part + self.sustain * part };
                if done {
                    self.stage = Sustain;
                    if self.sustain < 0.001 {
                        self.end();
                    }
                }
            }
            Release if done => self.end(),
            Release => {
                self.out = 1.0 - part;
                if gate == Gate::Cut {
                    self.from = self.out;
                    self.enter(Shutdown, 0.015);
                }
            }
            Shutdown if done => self.end(),
            Shutdown => self.out = (1.0 - part) * self.from,
            Off | Sustain | End => {}
        }
    }
}

struct Lfo {
    wait: i32,
    phase: f64,
    step: f64,
    /// -1 to 1.
    out: f64,
}

impl Lfo {
    fn new(delay: i32, freq: i32) -> Lfo {
        Lfo {
            wait: (seconds(timecents(delay)) * CONTROL_RATE) as i32,
            phase: 0.0,
            step: hertz(freq as f64) * 2.0 * PI / CONTROL_RATE,
            out: 0.0,
        }
    }
    fn step(&mut self) {
        if self.wait > 0 {
            self.wait -= 1;
            return;
        }
        self.phase = (self.phase + self.step) % (2.0 * PI);
        self.out = self.phase.sin();
    }
}

#[derive(Clone, Copy, Default)]
struct FilterValues {
    a0: f32,
    q: f32,
    gain: f32,
    wet: f32,
}

#[derive(Default)]
struct Filter {
    last: Option<FilterValues>,
    wet: bool,
    y1: f32,
    y2: f32,
}

impl Filter {
    fn process(&mut self, b: &mut [f32], cutoff: f64, resonance: f64, rate: f64) {
        let c = (7.0 / 6.0 * PI * 2.0 * cutoff.max(120.0) / rate).min(1.0);
        let resonance = resonance.clamp(0.0, 20.0);
        self.wet |= resonance > 0.00001 || c < 0.9999999;
        let new = FilterValues {
            a0: ((1.0 - c.cos()).sqrt() * (0.5 * PI).sqrt()) as f32,
            q: (0.5f64.sqrt() * 10f64.powf(-resonance / 20.0)) as f32,
            gain: 10f64.powf(-resonance / 40.0) as f32,
            wet: self.wet as i32 as f32,
        };
        let old = self.last.replace(new).unwrap_or(new);
        if new.wet == 0.0 && old.wet == 0.0 {
            return;
        }
        let mut v = old;
        let step = |new: f32, old: f32| (new - old) / b.len() as f32;
        let d = FilterValues {
            a0: step(new.a0, old.a0),
            q: step(new.q, old.q),
            gain: step(new.gain, old.gain),
            wet: step(new.wet, old.wet),
        };
        for x in b {
            v = FilterValues { a0: v.a0 + d.a0, q: v.q + d.q, gain: v.gain + d.gain, wet: v.wet + d.wet };
            let keep = 1.0 - v.q * v.a0;
            self.y1 = keep * self.y1 + v.a0 * (*x - self.y2);
            self.y2 = keep * self.y2 + v.a0 * self.y1;
            *x = self.y2 * v.gain * v.wet + *x * (1.0 - v.wet);
        }
        for y in [&mut self.y1, &mut self.y2] {
            if y.abs() < 1e-8 {
                *y = 0.0;
            }
        }
    }
}

// ---- voices and channels --------------------------------------------------------------------------------------------

#[derive(Clone)]
struct Channel {
    program: i32,
    volume: f64,
    expression: f64,
    pan: f64,
    reverb: f64,
    chorus: f64,
    modulation: f64,
    /// -1 to 1, and its range in cents.
    bend: f64,
    bend_range: f64,
    parameter: (i32, i32),
    sustain: bool,
}

impl Channel {
    fn new() -> Channel {
        Channel {
            program: 0,
            volume: 100.0 / 128.0,
            expression: 127.0 / 128.0,
            pan: 0.5,
            reverb: 40.0 / 128.0,
            chorus: 0.0,
            modulation: 0.0,
            bend: 0.0,
            bend_range: 200.0,
            parameter: (127, 127),
            sustain: false,
        }
    }
}

struct Voice {
    region: Arc<Region>,
    channel: usize,
    key: i32,
    velocity: f64,
    /// Samples until it starts, within the step.
    delay: usize,
    on: bool,
    /// The key is up, but the pedal is down.
    held: bool,
    gate: Gate,
    volume: Envelope,
    modulation: Envelope,
    vibrato: Lfo,
    wobble: Lfo,
    filter: Filter,
    /// Position in the sample and how far it moves per output sample.
    at: f64,
    pitch: Option<f64>,
    looping: bool,
    /// Left, right, reverb and chorus.
    gains: Option<[f32; 4]>,
}

impl Voice {
    fn new(region: &Arc<Region>, channel: usize, key: i32, velocity: i32, delay: usize) -> Voice {
        let g = &region.gens;
        let mut v = Voice {
            region: region.clone(),
            channel,
            key,
            velocity: velocity as f64 / 128.0,
            delay,
            on: true,
            held: false,
            gate: Gate::On,
            volume: Envelope::new(&g[gen::VOL_ENV..], key),
            modulation: Envelope::new(&g[gen::MOD_ENV..], key),
            vibrato: Lfo::new(g[gen::DELAY_VIB_LFO], g[gen::FREQ_VIB_LFO]),
            wobble: Lfo::new(g[gen::DELAY_MOD_LFO], g[gen::FREQ_MOD_LFO]),
            filter: Filter::default(),
            at: -2.0,
            pitch: None,
            looping: matches!(g[gen::SAMPLE_MODE] & 3, 1 | 3),
            gains: None,
        };
        // The original also does this once more than there are steps.
        v.step();
        v
    }

    fn step(&mut self) {
        self.volume.step(self.gate);
        self.modulation.step(self.gate);
        self.vibrato.step();
        self.wobble.step();
    }

    fn release(&mut self, sustain: bool) {
        if self.on {
            self.on = false;
            self.held = sustain;
            if !sustain {
                self.gate = Gate::Released;
            }
        }
    }

    /// Plays one step into left, right, reverb and chorus. Returns false when the voice is over.
    fn render(&mut self, font: &Font, c: &Channel, rate: f64, scratch: &mut [f32], out: &mut [Vec<f32>; 4]) -> bool {
        self.step();
        let g = &self.region.gens;
        let value = |i: usize| g[i] as f64;
        let s = &font.samples[self.region.sample];
        let root = if g[gen::ROOT] < 0 { s.root } else { g[gen::ROOT] };

        let tuning = g[gen::SCALE_TUNING];
        let cents = (root * (100 - tuning) + self.key * tuning + 100 * g[gen::COARSE_TUNE] + g[gen::FINE_TUNE] - root * 100
            + s.correction) as f64
            + c.bend * c.bend_range
            + self.vibrato.out * (value(gen::VIB_LFO_TO_PITCH) + 50.0 * c.modulation)
            + self.wobble.out * value(gen::MOD_LFO_TO_PITCH)
            + self.modulation.out * value(gen::MOD_ENV_TO_PITCH);
        let target = s.rate / rate * seconds(cents);

        let start = value(gen::FILTER_CUTOFF).min(13500.0);
        let cutoff = start - 2400.0 * (1.0 - self.velocity * 2.0).max(0.0)
            + self.wobble.out * value(gen::MOD_LFO_TO_FILTER)
            + self.modulation.out * value(gen::MOD_ENV_TO_FILTER);
        let cutoff = if cutoff == 13500.0 { 19912.126958213175 } else { hertz(cutoff) };
        let resonance = if start < 13500.0 { value(gen::FILTER_Q) / 10.0 } else { 0.0 };

        let level = -960.0 * (1.0 - self.volume.out) + loudness(self.velocity) + loudness(c.volume) + loudness(c.expression)
            - 0.376287 * value(gen::ATTENUATION)
            + self.wobble.out * value(gen::MOD_LFO_TO_VOLUME);
        let gain = if level <= -960.0 { 0.0 } else { (level * (10f64.ln() / 200.0)).exp() };
        let pan = (c.pan + value(gen::PAN) / 1000.0).clamp(0.0, 1.0) * PI * 0.5;
        let gains = [pan.cos(), pan.sin(), c.reverb + value(gen::REVERB) / 1000.0, c.chorus + value(gen::CHORUS) / 1000.0]
            .map(|v| (v * gain) as f32);

        // The sample, with straight lines between its points.
        if self.gate != Gate::On && g[gen::SAMPLE_MODE] & 3 == 3 {
            self.looping = false;
        }
        let n = scratch.len();
        let length = (s.end - s.start) as i64;
        let loop_length = s.loop_end as f64 - s.loop_start as f64;
        let point = |i: i64| {
            if (0..length).contains(&i) {
                font.data[s.start + i as usize]
            } else {
                0.0
            }
        };
        let mut pitch = self.pitch.unwrap_or(target);
        let bend = (target - pitch) / n as f64;
        self.pitch = Some(target);
        for x in scratch.iter_mut() {
            if self.looping && loop_length > 0.0 {
                while self.at >= s.loop_end as f64 {
                    self.at -= loop_length;
                }
            }
            let i = self.at.floor();
            let (a, b) = (point(i as i64), point(i as i64 + 1));
            *x = a + (b - a) * (self.at - i) as f32;
            self.at += pitch;
            pitch += bend;
        }
        self.filter.process(scratch, cutoff, resonance, rate);

        let old = self.gains.replace(gains).unwrap_or(gains);
        for ((out, new), old) in out.iter_mut().zip(gains).zip(old) {
            if new == 0.0 && old == 0.0 {
                continue;
            }
            let step = (new - old) / n as f32;
            let mut gain = old;
            for (o, x) in out[self.delay..].iter_mut().zip(scratch.iter()) {
                gain += step;
                *o += x * gain;
            }
        }
        self.volume.stage != Stage::End && self.at < length as f64
    }
}

// ---- effects --------------------------------------------------------------------------------------------------------

struct Line {
    data: Vec<f32>,
    at: usize,
    low: f32,
}

impl Line {
    fn new(size: usize) -> Line {
        Line { data: vec![0.0; size.max(1)], at: 0, low: 0.0 }
    }
    fn swap(&mut self, f: impl FnOnce(f32, &mut f32) -> f32) -> f32 {
        let old = self.data[self.at];
        self.data[self.at] = f(old, &mut self.low);
        self.at = if self.at + 1 == self.data.len() { 0 } else { self.at + 1 };
        old
    }
}

/// A large hall, in the version of Gervill's "light mode".
struct Reverb {
    delay: Line,
    all_pass: [Line; 4],
    /// The numbers 1 to 7 of the left side, then 6 and 7 of the right one.
    combs: [Line; 9],
    feedback: f32,
    damp: f32,
}

impl Reverb {
    fn new(rate: f64) -> Reverb {
        let line = |n: i32| Line::new((rate / 44100.0 * n as f64) as usize);
        let cx = 2.0 - (24000.0 / rate * 2.0 * PI).cos();
        Reverb {
            delay: Line::new((0.03 * rate) as usize),
            all_pass: [556, 441, 341, 225].map(line),
            combs: [1188, 1277, 1356, 1422, 1491, 1557, 1617, 1557 + 23, 1617 + 23].map(line),
            feedback: 1.0 - 0.17 / 1.8,
            damp: (cx - (cx * cx - 1.0).sqrt()).clamp(0.0, 1.0) as f32,
        }
    }
    fn process(&mut self, input: &[f32], left: &mut [f32], right: &mut [f32]) {
        let (keep, pass) = (self.damp, (1.0 - self.damp) * self.feedback);
        for ((x, l), r) in input.iter().zip(left).zip(right) {
            let mut x = x * (1.5 * 0.018 / 2.0) + 1e-20;
            x = self.delay.swap(|_, _| x);
            for a in &mut self.all_pass {
                x = a.swap(|old, _| x + old * 0.5) - x;
            }
            let c = self.combs.each_mut().map(|c| {
                c.swap(|old, low| {
                    *low = old * pass + *low * keep;
                    x + *low
                })
            });
            let side = c[1] + c[3] - c[2] - c[4];
            *l += c[0] + side + c[5] + c[6];
            *r += c[0] - side + c[7] + c[8];
        }
    }
}

/// One side of the chorus.
struct Chorus {
    data: Vec<f32>,
    at: usize,
    phase: f64,
    depth: f64,
    last: f32,
}

impl Chorus {
    fn new(rate: f64, phase: f64) -> Chorus {
        let depth = 20.0 / 3200.0 * rate;
        Chorus { data: vec![0.0; ((depth + 10.0) * 2.0) as usize], at: 0, phase, depth, last: 0.0 }
    }
    fn process(&mut self, input: &[f32], out: &mut [f32]) {
        self.phase = (self.phase + 2.0 * PI * 3.0 * 0.122 / CONTROL_RATE) % (2.0 * PI);
        let delay = (self.depth * 0.5 * (self.phase.cos() + 2.0)) as f32;
        let step = (delay - self.last) / input.len() as f32;
        let n = self.data.len();
        for (x, o) in input.iter().zip(out) {
            let r = self.at as f32 - (self.last + 2.0) + n as f32;
            let (i, s) = (r as usize, r.fract());
            let v = self.data[i % n] * (1.0 - s) + self.data[(i + 1) % n] * s;
            *o += v;
            self.data[self.at] = x + v * (8.0 * 0.00763);
            self.at = (self.at + 1) % n;
            self.last += step;
        }
        self.last = delay;
    }
}

/// Turns the volume down shortly before it gets too loud, for which it holds the sound back by one step.
struct Limiter {
    held: [Vec<f32>; 2],
    last_peak: f32,
    gain: f32,
}

impl Limiter {
    fn process(&mut self, both: [&mut [f32]; 2]) {
        let peak = both.iter().flat_map(|b| b.iter()).fold(0f32, |m, v| m.max(v.abs()));
        let max = peak.max(std::mem::replace(&mut self.last_peak, peak));
        let mut new = if max > 0.99 { 0.99 / max } else { 1.0 };
        if new > self.gain {
            new = (new + self.gain * 9.0) / 10.0;
        }
        let old = std::mem::replace(&mut self.gain, new);
        for (b, held) in both.into_iter().zip(&mut self.held) {
            b.swap_with_slice(held);
            let step = (new - old) / b.len() as f32;
            let mut gain = old;
            for v in b {
                gain += step;
                *v *= gain;
            }
        }
    }
}

// ---- MIDI files -----------------------------------------------------------------------------------------------------

struct Midi {
    /// Time in seconds and message.
    events: Vec<(f64, [u8; 3])>,
    end: f64,
}

impl Midi {
    fn new(b: &[u8]) -> Result<Midi, String> {
        let bad = || String::from("This is not a MIDI file.");
        if b.len() < 14 || &b[..4] != b"MThd" {
            return Err(bad());
        }
        let be = |p: usize, n: usize| b.get(p..p + n).map(|s| s.iter().fold(0, |v, &c| v << 8 | c as usize));
        let division = be(12, 2).unwrap() as f64;
        const TEMPO: u8 = 0x51;
        let mut all: Vec<(usize, u8, [u8; 3])> = Vec::new(); // tick, TEMPO or 0, bytes
        let (mut p, mut last) = (8 + be(4, 4).unwrap(), 0);
        while let Some(n) = be(p + 4, 4) {
            let t = b.get(p + 8..(p + 8 + n).min(b.len())).ok_or_else(bad)?;
            p += 8 + n;
            let (mut q, mut tick, mut status) = (0, 0, 0u8);
            let number = |q: &mut usize| {
                let mut v = 0;
                while let Some(&c) = t.get(*q) {
                    *q += 1;
                    v = v << 7 | (c & 127) as usize;
                    if c < 128 {
                        break;
                    }
                }
                v
            };
            while q < t.len() {
                tick += number(&mut q);
                last = last.max(tick);
                let Some(&c) = t.get(q) else { break };
                if c >= 128 {
                    status = c;
                    q += 1;
                }
                let at = |i: usize| t.get(i).copied().unwrap_or(0);
                if status >= 0xF0 {
                    let kind = if status == 0xFF {
                        q += 1;
                        at(q - 1)
                    } else {
                        0
                    };
                    let n = number(&mut q);
                    if kind == TEMPO {
                        all.push((tick, TEMPO, [at(q), at(q + 1), at(q + 2)]));
                    }
                    q += n;
                } else {
                    let one = matches!(status >> 4, 12 | 13);
                    all.push((tick, 0, [status, at(q), if one { 0 } else { at(q + 1) }]));
                    q += if one { 1 } else { 2 };
                }
            }
        }
        all.sort_by_key(|e| e.0);
        let (mut time, mut tick, mut tempo) = (0.0, 0, 0.5);
        let mut events = Vec::new();
        for (t, kind, m) in all.into_iter().chain([(last, 1, [0; 3])]) {
            time += (t - tick) as f64 * tempo / division;
            tick = t;
            match kind {
                0 => events.push((time, m)),
                TEMPO => tempo = ((m[0] as u32) << 16 | (m[1] as u32) << 8 | m[2] as u32) as f64 / 1e6,
                _ => {}
            }
        }
        Ok(Midi { events, end: time })
    }
}

// ---- a synthesiser that plays one file ------------------------------------------------------------------------------

struct Player {
    midi: Arc<Midi>,
    /// Next event, when the file (or its repetition) started in seconds, and the samples computed so far.
    next: usize,
    begin: f64,
    samples: u64,
    rate: f64,
    channels: Vec<Channel>,
    voices: Vec<Voice>,
    reverb: Reverb,
    chorus: [Chorus; 2],
    limiter: Limiter,
    /// Left, right, reverb and chorus: this step and what already belongs to the next one.
    mix: [Vec<f32>; 4],
    scratch: Vec<f32>,
    /// Samples of this step that were handed out.
    used: usize,
}

impl Player {
    fn new(midi: &Arc<Midi>, rate: f64) -> Player {
        let n = (rate / CONTROL_RATE) as usize;
        Player {
            midi: midi.clone(),
            next: 0,
            begin: 0.0,
            samples: 0,
            rate,
            channels: vec![Channel::new(); 16],
            voices: Vec::new(),
            reverb: Reverb::new(rate),
            chorus: [Chorus::new(rate, 0.5 * PI), Chorus::new(rate, 0.0)],
            limiter: Limiter { held: [vec![0.0; n], vec![0.0; n]], last_peak: 0.0, gain: 1.0 },
            mix: [(); 4].map(|_| vec![0.0; 2 * n]),
            scratch: vec![0.0; n],
            used: n,
        }
    }

    fn message(&mut self, font: &Font, [status, one, two]: [u8; 3], delay: usize) {
        let i = (status & 15) as usize;
        let c = &mut self.channels[i];
        let value = two as f64 / 128.0;
        match status >> 4 {
            9 if two > 0 => {
                let Some(preset) = font.preset(i, c.program) else { return };
                let mut first = true;
                for r in &preset.regions {
                    if !(r.keys.0..=r.keys.1).contains(&one) || !(r.velocities.0..=r.velocities.1).contains(&two) {
                        continue;
                    }
                    if std::mem::take(&mut first) && r.exclusive != 0 {
                        for v in self.voices.iter_mut().filter(|v| v.channel == i && v.region.exclusive == r.exclusive) {
                            v.on = false;
                            v.gate = Gate::Cut;
                        }
                    }
                    if self.voices.len() == VOICES {
                        let old = self.voices.iter().position(|v| !v.on).unwrap_or(0);
                        self.voices.remove(old);
                    }
                    self.voices.push(Voice::new(r, i, one as i32, two as i32, delay));
                }
            }
            8 | 9 => {
                let sustain = c.sustain;
                self.voices.iter_mut().filter(|v| v.channel == i && v.key == one as i32).for_each(|v| v.release(sustain));
            }
            11 => match one {
                1 => c.modulation = value,
                6 if c.parameter == (0, 0) => c.bend_range = two as f64 * 100.0 + c.bend_range % 100.0,
                38 if c.parameter == (0, 0) => c.bend_range = (c.bend_range / 100.0).floor() * 100.0 + two as f64,
                7 => c.volume = value,
                10 => c.pan = value,
                11 => c.expression = value,
                64 => {
                    c.sustain = two >= 64;
                    if !c.sustain {
                        for v in self.voices.iter_mut().filter(|v| v.channel == i && v.held) {
                            v.held = false;
                            v.gate = Gate::Released;
                        }
                    }
                }
                91 => c.reverb = value,
                93 => c.chorus = value,
                98 | 99 => c.parameter = (127, 127),
                100 => c.parameter.1 = two as i32,
                101 => c.parameter.0 = two as i32,
                _ => {}
            },
            12 => c.program = one as i32,
            14 => c.bend = (one as i32 | (two as i32) << 7) as f64 / 8192.0 - 1.0,
            _ => {}
        }
    }

    /// Computes the next step.
    fn step(&mut self, font: &Font, rate: f64) {
        let n = self.scratch.len();
        for m in &mut self.mix {
            m.copy_within(n.., 0);
            m[n..].fill(0.0);
        }
        // The original counts in whole microseconds.
        let now = self.micros();
        let end = now + (n as f64 * 1e6 / rate) as i64;
        let midi = self.midi.clone();
        while let Some(&(at, message)) = midi.events.get(self.next) {
            let at = ((self.begin + at) * 1e6) as i64;
            if at >= end {
                break;
            }
            self.next += 1;
            let delay = (at - now) as f64 * (rate / 1e6) + 0.5;
            self.message(font, message, (delay.max(0.0) as usize).min(n));
        }
        self.samples += n as u64;
        let (channels, scratch, mix) = (&self.channels, &mut self.scratch, &mut self.mix);
        self.voices.retain_mut(|v| v.render(font, &channels[v.channel], rate, scratch, mix));
        let [left, right, reverb, chorus] = &mut self.mix;
        self.chorus[0].process(&chorus[..n], &mut left[..n]);
        self.chorus[1].process(&chorus[..n], &mut right[..n]);
        self.reverb.process(&reverb[..n], &mut left[..n], &mut right[..n]);
        self.limiter.process([&mut left[..n], &mut right[..n]]);
        self.used = 0;
    }

    fn micros(&self) -> i64 {
        (self.samples as f64 * (1e6 / self.rate)) as i64
    }
    fn over(&self) -> bool {
        self.micros() as f64 / 1e6 >= self.begin + self.midi.end
    }
    fn again(&mut self) {
        self.begin += self.midi.end;
        self.next = 0;
    }
}

// ---- the music of the game ------------------------------------------------------------------------------------------

struct Music {
    id: i32,
    midi: Arc<Midi>,
    /// None until the music starts.
    player: Option<Player>,
    loops: i32,
    /// Seconds left to play after the last note.
    echo: f64,
}

pub struct Synth {
    font: Font,
    rate: f64,
    music: Vec<Music>,
    ended: Vec<i32>,
}

impl Synth {
    pub fn new(font: &[u8], rate: f64) -> Result<Synth, String> {
        Ok(Synth { font: Font::new(font)?, rate, music: Vec::new(), ended: Vec::new() })
    }

    pub fn create(&mut self, id: i32, midi: &[u8]) -> Result<(), String> {
        self.music.push(Music { id, midi: Arc::new(Midi::new(midi)?), player: None, loops: 0, echo: 0.0 });
        Ok(())
    }

    /// Plays from the beginning; `loops` is the number of repetitions, -1 for endless.
    pub fn start(&mut self, id: i32, loops: i32) {
        for m in self.music.iter_mut().filter(|m| m.id == id) {
            m.player = Some(Player::new(&m.midi, self.rate));
            m.loops = loops;
            m.echo = 1.5;
        }
    }

    pub fn stop(&mut self, id: i32) {
        self.music.iter_mut().filter(|m| m.id == id).for_each(|m| m.player = None);
    }

    pub fn close(&mut self, id: i32) {
        self.music.retain(|m| m.id != id);
    }

    /// A piece that ended since the last call.
    pub fn ended(&mut self) -> Option<i32> {
        self.ended.pop()
    }

    /// Adds the next samples of everything that plays to the outputs.
    pub fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        for m in &mut self.music {
            let Some(p) = &mut m.player else { continue };
            let mut done = 0;
            while done < left.len() {
                let step = p.scratch.len();
                if p.used == step {
                    if p.over() && m.loops != 0 {
                        if m.loops != 1 {
                            p.again();
                        } else {
                            // The game may go on when the last note is over, while its echo still sounds.
                            self.ended.push(m.id);
                        }
                        m.loops -= (m.loops > 0) as i32;
                    }
                    if m.loops == 0 {
                        m.echo -= step as f64 / self.rate;
                    }
                    p.step(&self.font, self.rate);
                }
                let n = (step - p.used).min(left.len() - done);
                for (out, mix) in [(&mut *left, &p.mix[0]), (&mut *right, &p.mix[1])] {
                    out[done..done + n].iter_mut().zip(&mix[p.used..]).for_each(|(o, s)| *o += s);
                }
                p.used += n;
                done += n;
            }
            if m.echo < 0.0 {
                m.player = None;
            }
        }
    }
}
