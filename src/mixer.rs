//! Plays the game's sounds for systems that take samples: MIDI with synth.rs, and WAV files (PCM and IMA ADPCM).
//! The browser does this with its own means, see web/audio.js.

use crate::rt::SoundEvent;
use crate::synth::Synth;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

const IMA_INDEX: [i32; 8] = [-1, -1, -1, -1, 2, 4, 6, 8];
#[rustfmt::skip]
const IMA_STEP: [i32; 89] = [
    7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66, 73, 80, 88, 97, 107, 118, 130, 143,
    157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449, 494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411,
    1552, 1707, 1878, 2066, 2272, 2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493, 10442,
    11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767,
];

struct Wav {
    rate: f64,
    /// Left and right; the same for mono.
    samples: Vec<[f32; 2]>,
}

fn decode_wav(b: &[u8]) -> Wav {
    let u16_at = |p: usize| b.get(p..p + 2).map_or(0, |v| u16::from_le_bytes([v[0], v[1]]) as usize);
    let u32_at = |p: usize| b.get(p..p + 4).map_or(0, |v| u32::from_le_bytes([v[0], v[1], v[2], v[3]]) as usize);
    let (mut p, mut format, mut count, mut rate, mut block, mut bits, mut data) = (12, 1, 1, 8000, 1, 8, &b[..0]);
    while p + 8 <= b.len() {
        let n = u32_at(p + 4).min(b.len() - p - 8);
        match &b[p..p + 4] {
            b"fmt " => {
                (format, count, rate, block, bits) =
                    (u16_at(p + 8), u16_at(p + 10), u32_at(p + 12), u16_at(p + 20), u16_at(p + 22))
            }
            b"data" => data = &b[p + 8..p + 8 + n],
            _ => {}
        }
        p += 8 + n + (n & 1);
    }
    let count = count.clamp(1, 2);
    let i16_of = |p: usize| i16::from_le_bytes([data[p], data[p + 1]]) as i32;
    let mut out = vec![Vec::new(); count];
    if format == 0x11 {
        for part in 0..data.len().div_ceil(block.max(1)) {
            let (at, end) = (part * block, ((part + 1) * block).min(data.len()));
            if at + 4 * count > data.len() {
                break;
            }
            for (c, out) in out.iter_mut().enumerate() {
                let (mut value, mut index) = (i16_of(at + 4 * c), (data[at + 4 * c + 2] as i32).min(88));
                out.push(value as f32 / 32768.0);
                // Channels alternate in groups of four bytes.
                for q in (at + 4 * count + 4 * c..end).step_by(4 * count) {
                    for k in 0..8 {
                        let Some(&byte) = data[..end].get(q + k / 2) else { break };
                        let (code, step) = ((byte >> (4 * (k & 1)) & 15) as i32, IMA_STEP[index as usize]);
                        let part = |bit: i32, v: i32| if code & bit != 0 { v } else { 0 };
                        let diff = (step >> 3) + part(1, step >> 2) + part(2, step >> 1) + part(4, step);
                        value = (value + if code & 8 != 0 { -diff } else { diff }).clamp(-32768, 32767);
                        index = (index + IMA_INDEX[code as usize & 7]).clamp(0, 88);
                        out.push(value as f32 / 32768.0);
                    }
                }
            }
        }
    } else {
        let size = (bits / 8).clamp(1, 2);
        for frame in data.chunks_exact(size * count) {
            for (c, out) in out.iter_mut().enumerate() {
                out.push(if size == 1 {
                    (frame[c] as f32 - 128.0) / 128.0
                } else {
                    i16::from_le_bytes([frame[2 * c], frame[2 * c + 1]]) as f32 / 32768.0
                });
            }
        }
    }
    // The recordings are very quiet (peaks around 5 to 15 %); bring them up to the level of the music.
    let peak = out.iter().flatten().fold(0.01f32, |m, v| m.max(v.abs()));
    let gain = (0.8 / peak).min(6.0);
    let samples = out[0].iter().zip(&out[count - 1]).map(|(l, r)| [l * gain, r * gain]).collect();
    Wav { rate: rate.max(1) as f64, samples }
}

enum Command {
    Midi(i32, Vec<u8>),
    Wav(i32, Arc<Wav>),
    Start(i32, i32),
    Stop(i32),
    Close(i32),
    Volume(f32),
}

/// The game's end of the mixer.
pub struct Speaker {
    commands: Sender<Command>,
    ended: Receiver<i32>,
    playing: BTreeSet<i32>,
    /// The game creates a player for every sound it plays, so decoded files are kept.
    files: BTreeMap<Vec<u8>, Arc<Wav>>,
}

impl Speaker {
    /// Returns how many milliseconds the phone should vibrate, or 0.
    pub fn play(&mut self, events: Vec<SoundEvent>) -> i32 {
        let mut vibrate = 0;
        for e in events {
            // Sending fails when there is nothing to hear the sounds with, which is no problem.
            let _ = match e {
                SoundEvent::Create(id, data) if data.starts_with(b"MThd") => self.commands.send(Command::Midi(id, data)),
                SoundEvent::Create(id, data) => {
                    let wav = match self.files.get(&data) {
                        Some(w) => w.clone(),
                        None => {
                            let w = Arc::new(decode_wav(&data));
                            self.files.insert(data, w.clone());
                            w
                        }
                    };
                    self.commands.send(Command::Wav(id, wav))
                }
                SoundEvent::Start(id, loops) => {
                    self.playing.insert(id);
                    self.commands.send(Command::Start(id, loops))
                }
                SoundEvent::Stop(id) => {
                    self.playing.remove(&id);
                    self.commands.send(Command::Stop(id))
                }
                SoundEvent::Close(id) => {
                    self.playing.remove(&id);
                    self.commands.send(Command::Close(id))
                }
                SoundEvent::Vibrate(ms) => {
                    vibrate = ms;
                    Ok(())
                }
            };
        }
        vibrate
    }

    pub fn set_volume(&self, volume: f32) {
        let _ = self.commands.send(Command::Volume(volume));
    }

    /// The next sound that played to its end, for `Host::sound_ended`.
    pub fn ended(&mut self) -> Option<i32> {
        while let Ok(id) = self.ended.try_recv() {
            if self.playing.remove(&id) {
                return Some(id);
            }
        }
        None
    }
}

struct Voice {
    wav: Arc<Wav>,
    at: f64,
    /// How often to play it; 0 when it is silent, below for ever.
    left: i32,
}

/// The end of the mixer that belongs to the sound output, usually in a thread of its own.
pub struct Mixer {
    synth: Synth,
    rate: f64,
    volume: f32,
    voices: BTreeMap<i32, Voice>,
    commands: Receiver<Command>,
    ended: Sender<i32>,
    left: Vec<f32>,
    right: Vec<f32>,
}

/// A mixer for this many samples per second. `font` is the SoundFont for the music.
pub fn mixer(font: &[u8], rate: f64) -> Result<(Speaker, Mixer), String> {
    let (commands, receiver) = channel();
    let (sender, ended) = channel();
    let mixer = Mixer {
        synth: Synth::new(font, rate)?,
        rate,
        volume: 1.0,
        voices: BTreeMap::new(),
        commands: receiver,
        ended: sender,
        left: Vec::new(),
        right: Vec::new(),
    };
    Ok((Speaker { commands, ended, playing: BTreeSet::new(), files: BTreeMap::new() }, mixer))
}

impl Mixer {
    fn commands(&mut self) {
        while let Ok(c) = self.commands.try_recv() {
            match c {
                Command::Midi(id, data) => {
                    let _ = self.synth.create(id, &data);
                }
                Command::Wav(id, wav) => {
                    self.voices.insert(id, Voice { wav, at: 0.0, left: 0 });
                }
                Command::Start(id, loops) => match self.voices.get_mut(&id) {
                    Some(v) => (v.at, v.left) = (0.0, loops),
                    None => self.synth.start(id, loops),
                },
                Command::Stop(id) => match self.voices.get_mut(&id) {
                    Some(v) => v.left = 0,
                    None => self.synth.stop(id),
                },
                Command::Close(id) => {
                    if self.voices.remove(&id).is_none() {
                        self.synth.close(id);
                    }
                }
                Command::Volume(v) => self.volume = v,
            }
        }
    }

    /// The next samples, left and right in turn.
    pub fn render(&mut self, out: &mut [f32]) {
        self.commands();
        let n = out.len() / 2;
        for side in [&mut self.left, &mut self.right] {
            side.clear();
            side.resize(n, 0.0);
        }
        self.synth.render(&mut self.left, &mut self.right);
        while let Some(id) = self.synth.ended() {
            let _ = self.ended.send(id);
        }
        for (frame, (l, r)) in out.chunks_exact_mut(2).zip(self.left.iter().zip(&self.right)) {
            (frame[0], frame[1]) = (*l, *r);
        }
        for (&id, v) in self.voices.iter_mut().filter(|(_, v)| v.left != 0) {
            let (s, step) = (&v.wav.samples, v.wav.rate / self.rate);
            for frame in out.chunks_exact_mut(2) {
                if v.at >= s.len() as f64 {
                    v.at -= s.len() as f64;
                    v.left -= (v.left > 0) as i32;
                    if v.left == 0 || s.is_empty() {
                        v.left = 0;
                        let _ = self.ended.send(id);
                        break;
                    }
                }
                let (i, t) = (v.at as usize, v.at.fract() as f32);
                for (side, o) in frame.iter_mut().enumerate() {
                    // A curve through four samples (Catmull-Rom).
                    let p = |k: usize| s[(i + k).saturating_sub(1).min(s.len() - 1)][side];
                    let (a, b, c, d) = (p(0), p(1), p(2), p(3));
                    *o += b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)));
                }
                v.at += step;
            }
        }
        for o in out {
            *o = (*o * self.volume).clamp(-1.0, 1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plays_a_wav_twice() {
        let mut wav = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\x40\x1f\0\0\x40\x1f\0\0\x01\0\x08\0data\x64\0\0\0".to_vec();
        wav.extend([160; 100]);
        let font = include_bytes!("../assets/soundbank-emg.sf2");
        let (mut speaker, mut mixer) = mixer(font, 16000.0).unwrap();
        assert_eq!(speaker.play(vec![SoundEvent::Create(1, wav), SoundEvent::Start(1, 2), SoundEvent::Vibrate(70)]), 70);
        let mut out = [0.0; 2 * 390];
        mixer.render(&mut out);
        assert!(out.iter().all(|&v| (v - 0.8).abs() < 0.001));
        assert_eq!(speaker.ended(), None);
        mixer.render(&mut out);
        assert!(out[0] > 0.7 && out[2 * 20] == 0.0);
        assert_eq!(speaker.ended(), Some(1));
    }
}
