"""Makes the data of the port out of the two original phone versions in orig/: the HD version's files with the texts of
texts/EN.json, plus the two tracks that only the smaller versions have, with their pictures enlarged.

python3 data/bundle.py <output directory>        (needs Pillow and NumPy)
python3 data/bundle.py --original <output>       the files of the HD version as they are, for tests/check.sh

Writes game.data (the format of load_files in src/lib.rs, compressed with gzip) and the icons."""
import gzip
import hashlib
import io
import json
import os
import struct
import sys
import zipfile

from PIL import Image

import sprites
import texts
import tracks

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
HD = 'SonicRacing_Samsung_GT_S8000_EN_IGP_EU_TS_128.jar'
SMALL = 'SonicRacing_1M_LG_KU990_EN_IGP_EU_TS_117.jar'

TRACKS = (4, 7)                                         # the ones to add; they get their old places again
SCENERY = 1.5                                           # what the HD build's own pictures were enlarged by
RAW = b'\4'                                             # an entry that is stored as it is


def read_pack(files, name):
    """The entries of a pack with their type byte."""
    data = files[name]
    count, parts = struct.unpack_from('<HH', data)
    first = struct.unpack_from('<%dH' % parts, data, 4) + (count,)
    entries = []
    for part in range(parts):
        data = files[name if part == 0 else '%s.%d' % (name, part)]
        start = 4 + 2 * parts if part == 0 else 0
        n = first[part + 1] - first[part]
        offsets = struct.unpack_from('<%dI' % (n + 1), data, start)
        entries += [data[offsets[i]:offsets[i + 1]] for i in range(n)]
    return entries


def write_pack(files, name, entries):
    for part in [n for n in files if n.startswith(name + '.')]:
        del files[part]
    offsets = [6 + 4 * (len(entries) + 1)]
    for e in entries:
        offsets.append(offsets[-1] + len(e))
    files[name] = struct.pack('<HHH%dI' % len(offsets), len(entries), 1, 0, *offsets) + b''.join(entries)


def track_table(data):
    """Where pack 6 has its list of tracks."""
    cups = data[0]
    at, races = 1 + 2 * cups, 0
    for _ in range(cups):
        races += data[at]
        at += 1 + 11 * data[at]
    for _ in range(races):
        at += 1 + data[at]
    return at, at + 1 + 8 * data[at]


def add_tracks(hd, ku):
    packs = {n: read_pack(hd, n) for n in ('6', '8', '9', '10', '12', '13', '14')}
    small = {n: read_pack(ku, n) for n in packs}

    # Which pictures do the tracks use? A dictionary that notes every number does the bookkeeping.
    class Numbers(dict):
        def __init__(self, first):
            super().__init__()
            self.first = first

        def __missing__(self, key):
            self[key] = self.first + len(self)
            return self[key]
    scenery, backgrounds, menu = Numbers(len(packs['12'])), Numbers(len(packs['10'])), Numbers(len(packs['9']))
    overlay = 3
    for t in TRACKS:
        packs['13'].insert(t, RAW + tracks.renumber(small['13'][t][1:], scenery, backgrounds, menu, overlay))
        packs['14'].insert(t, small['14'][t])
    packs['12'] += [RAW + sprites.enlarge_sprite(small['12'][old][1:], SCENERY) for old in scenery]
    packs['10'] += [RAW + sprites.enlarge_png(small['10'][old][1:], SCENERY) for old in backgrounds]
    # The horizons go around the player and must be wide enough for the screen. Then come the sun and its rays.
    packs['9'] += [RAW + sprites.enlarge_sprite(small['9'][old][1:], 2, True) for old in menu]
    packs['9'] += [RAW + sprites.enlarge_sprite(small['9'][old][1:], 2) for old in (23, 24)]

    # The pictures in the menus: first the tracks, then the trophies.
    thumbs = sprites.Sprite(small['9'][9][1:])
    packs['9'][10] = RAW + sprites.insert_frames(
        packs['9'][10][1:], {t: sprites.enlarge(thumbs.frame(t)[0], SCENERY) for t in TRACKS})

    packs['8'] += [small['8'][t] for t in TRACKS]       # music
    # Pack 7 has the maps of all eight tracks already.
    (start, end), (first, last) = track_table(packs['6'][0][1:]), track_table(small['6'][0][1:])
    packs['6'][0] = packs['6'][0][:start + 1] + small['6'][0][first + 1:last + 1] + packs['6'][0][end + 1:]
    print('pictures: scenery %s, backgrounds %s, horizons %s' % (dict(scenery), dict(backgrounds), dict(menu)))
    for name, entries in packs.items():
        write_pack(hd, name, entries)


def files_of(jar):
    with zipfile.ZipFile(jar) as z:
        return {n: z.read(n) for n in z.namelist() if not n.endswith(('.class', '/'))}


def original(name):
    """The files of one of the original JARs. The port contains none of them."""
    path = os.path.join(ROOT, 'orig', name)
    with open(os.path.join(ROOT, 'orig.sha256')) as f:
        known = dict(reversed(line.split()) for line in f)
    if not os.path.exists(path):
        sys.exit('orig/%s is missing. Building needs the two original games:\n  %s' % (name, '\n  '.join(known)))
    with open(path, 'rb') as f:
        if hashlib.sha256(f.read()).hexdigest() != known[name]:
            sys.exit('orig/%s is another version of the game (its SHA-256 is not the one in orig.sha256).' % name)
    return files_of(path)


def replace_texts(files):
    with open(os.path.join(ROOT, 'texts', 'EN.json'), encoding='utf-8') as f:
        new = json.load(f)
    entries = read_pack(files, 'EN')
    letters = set(''.join(t for e in entries for t in texts.read_table(e)))
    for i, entry in enumerate(entries):
        old, table = texts.read_table(entry), new[str(i)]
        if len(old) != len(table):
            sys.exit('texts/EN.json: list %d must keep its %d texts, the game finds them by number' % (i, len(old)))
        strange = set(''.join(table)) - letters
        if strange:
            sys.exit('texts/EN.json: list %d has characters that the original texts do not use: %s' % (i, ' '.join(sorted(strange))))
        entries[i] = texts.write_table(table, entry)
    write_pack(files, 'EN', entries)


def write_icons(png, out):
    """Icons in the sizes of web pages and Android, from the small one of the phone."""
    icon = Image.open(io.BytesIO(png)).convert('RGBA')
    icon = icon.crop(icon.getbbox())
    for size in (64, 192, 512):
        k = size // max(icon.size)
        big = icon.resize((icon.width * k, icon.height * k), Image.NEAREST)
        square = Image.new('RGBA', (size, size))
        square.paste(big, ((size - big.width) // 2, (size - big.height) // 2))
        square.save(os.path.join(out, 'icon-%d.png' % size), optimize=True)
    # Windows wants one file with small sizes too, which are scaled down from the largest.
    square.save(os.path.join(out, 'icon.ico'), sizes=[(n, n) for n in (16, 24, 32, 48, 64, 128, 256)])


def pack(files):
    return b''.join(struct.pack('<H', len(n.encode())) + n.encode() + struct.pack('<I', len(d)) + d for n, d in files.items())


def main():
    if sys.argv[1] == '--original':
        with open(sys.argv[2], 'wb') as f:
            f.write(pack(original(HD)))
        return
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    hd = original(HD)
    add_tracks(hd, original(SMALL))
    replace_texts(hd)
    write_icons(hd['icon.png'], out)
    # The advertising is not in the port.
    for name in ('dataIGP', 'icon.png', 'META-INF/MANIFEST.MF'):
        hd.pop(name)
    with open(os.path.join(ROOT, 'assets', 'soundbank-emg.sf2'), 'rb') as f:
        hd['soundfont'] = f.read()
    data = pack(hd)
    with open(os.path.join(out, 'game.data'), 'wb') as f:
        f.write(gzip.compress(data, 9, mtime=0))
    print('game.data: %d files, %d bytes' % (len(hd), len(data)))


if __name__ == '__main__':
    main()
