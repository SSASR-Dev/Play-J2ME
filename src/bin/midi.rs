//! Renders a MIDI file as the port plays it: midi soundfont.sf2 file.mid rate > stereo.f32
//! tests/midi.py compares the result with what Java makes of the same files.
use ssasr_j2me::synth::Synth;
use std::io::Write;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut s = Synth::new(&std::fs::read(&a[1]).unwrap(), a[3].parse().unwrap()).unwrap();
    s.create(1, &std::fs::read(&a[2]).unwrap()).unwrap();
    s.start(1, 1);
    let mut out = Vec::new();
    let t = std::time::Instant::now();
    while s.ended().is_none() {
        let (mut l, mut r) = ([0f32; 128], [0f32; 128]);
        s.render(&mut l, &mut r);
        l.iter().zip(&r).for_each(|(l, r)| out.extend([l.to_le_bytes(), r.to_le_bytes()].concat()));
    }
    eprintln!("{} samples in {:?}", out.len() / 8, t.elapsed());
    std::io::stdout().write_all(&out).unwrap();
}
