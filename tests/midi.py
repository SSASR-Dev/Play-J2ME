"""Compares src/synth.rs with the synthesiser of OpenJDK, which plays the music in FreeJ2ME-Plus.

python3 tests/midi.py [soundfont]        (needs NumPy, Java 17 and `cargo build --release`)

Every tune is compared as a whole and by channel. The volumes should agree within 0.3 dB. What differs is mostly the phase:
Java moves messages of the same moment apart by a microsecond, which can shift a note by one sample, and with more than 64
notes at once the two may drop different ones."""
import os
import struct
import subprocess
import sys
import tempfile

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'data'))
from bundle import HD, SMALL, original, read_pack

RATE = 44100
STEP = RATE // 147                                      # the Java synthesiser holds everything back by one step


def number(b, p):
    v = 0
    while True:
        v = v << 7 | b[p] & 127
        p += 1
        if b[p - 1] < 128:
            return v, p


def channel_only(b, wanted):
    """The MIDI file without the notes of other channels. Notes that go become silent ones, so the length stays."""
    out, p, seen = bytearray(b), 14, False
    while p + 8 <= len(b):
        end = p + 8 + struct.unpack_from('>I', b, p + 4)[0]
        p, status = p + 8, 0
        while p < end:
            _, p = number(b, p)
            if b[p] & 128:
                status = b[p]
                p += 1
            if status >= 0xF0:
                n, p = number(b, p + (status == 0xFF))
                p += n
                continue
            if status >> 4 == 9 and b[p + 1]:
                if status & 15 == wanted:
                    seen = True
                else:
                    out[p + 1] = 0
            p += 1 if status >> 4 in (12, 13) else 2
        p = end
    return bytes(out) if seen else None


def main():
    font = sys.argv[1] if len(sys.argv) > 1 else f'{HERE}/../assets/soundbank-emg.sf2'
    java = os.path.join(os.environ.get('JAVA_HOME', '/usr/lib/jvm/java-17-openjdk-amd64'), 'bin', 'java')
    with tempfile.TemporaryDirectory() as d:
        names = []
        for build, jar in (('S8000', HD), ('KU990', SMALL)):
            for i, e in enumerate(read_pack(original(jar), '8')):
                if e[1:5] != b'MThd':
                    continue
                parts = [('', e[1:])] + [(f'-{c}', channel_only(e[1:], c)) for c in range(16)]
                for name, data in parts:
                    if data:
                        names.append(f'{build}-{i}{name}')
                        with open(f'{d}/{names[-1]}.mid', 'wb') as f:
                            f.write(data)
        subprocess.run([java, '--add-exports', 'java.desktop/com.sun.media.sound=ALL-UNNAMED', f'{HERE}/Midi.java', font]
                       + [f'{d}/{n}.mid' for n in names], check=True, stderr=subprocess.DEVNULL)
        for n in names:
            r = subprocess.run([f'{HERE}/../target/release/midi', font, f'{d}/{n}.mid', str(RATE)], check=True, capture_output=True)
            ours = np.frombuffer(r.stdout, '<f4').reshape(-1, 2)
            theirs = np.fromfile(f'{d}/{n}.s16', '<i2').reshape(-1, 2)[STEP:] / 32768
            m = min(len(ours), len(theirs))
            ours, theirs = ours[:m], theirs[:m]
            print('%-12s volume %+5.2f dB, difference %6.1f dB' % (
                n, 20 * np.log10(ours.std() / theirs.std()), 20 * np.log10((ours - theirs).std() / theirs.std())))


if __name__ == '__main__':
    main()
