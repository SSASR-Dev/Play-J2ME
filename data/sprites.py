"""Reads the game's sprite files, enlarges pictures and writes them back."""
import io
import struct

import numpy as np
from PIL import Image

LONG_STREAMS, SHORT_SIZES, SHORT_OFFSETS = 0x80, 0x10, 0x400
FILLED = 254


class Sprite:
    """One frame list with its modules. Pixels are palette indices, 0xFF0000 and the like are never used."""

    def __init__(self, data):
        self.data, self.at = data, 0
        assert self.take('H') == 0x5DF
        self.flags = self.take('I')
        self.modules = []
        for _ in range(self.take('H')):
            kind = self.take('B')
            assert kind in (0, FILLED), kind
            color = self.take('I') if kind else None
            size = (self.take('H'), self.take('H')) if self.flags & SHORT_SIZES else (self.take('B'), self.take('B'))
            self.modules.append([color, size, None])
        offset = 'h' if self.flags & SHORT_OFFSETS else 'b'
        self.parts = [(self.take('B'), self.take(offset), self.take(offset), self.take('B')) for _ in range(self.take('H'))]
        rects = bool(self.flags & 0x8000)
        if rects:
            assert self.take('H') == 0
        self.frames = []
        for _ in range(self.take('H')):
            self.frames.append((self.take('B'), self.take('H')))
            if rects:
                assert self.take('B') == 0
        assert self.take('H') == 0 and self.take('H') == 0, 'animations'
        assert self.take('H') == 0x5515
        count, colors = self.take('B'), self.take('B') or 256
        self.palettes = [[self.take('H') for _ in range(colors)] for _ in range(count)]
        encoding = self.take('H')
        for m in self.modules:
            length = self.take('I' if self.flags & LONG_STREAMS else 'H')
            stream, self.at = data[self.at:self.at + length], self.at + length
            if m[0] is None:
                m[2] = decode(encoding, colors, stream, m[1])
        assert self.at == len(data)

    def take(self, code):
        value = struct.unpack_from('<' + code, self.data, self.at)[0]
        self.at += struct.calcsize('<' + code)
        return value

    def write(self):
        long_streams = any(len(encode(m[2])) > 32767 for m in self.modules if m[0] is None)
        flags = self.flags | SHORT_SIZES | SHORT_OFFSETS | (LONG_STREAMS if long_streams else 0)
        rects = bool(flags & 0x8000)
        out = struct.pack('<HIH', 0x5DF, flags, len(self.modules))
        for color, size, _ in self.modules:
            out += (b'\0' if color is None else struct.pack('<BI', FILLED, color)) + struct.pack('<HH', *size)
        out += struct.pack('<H', len(self.parts)) + b''.join(struct.pack('<BhhB', *p) for p in self.parts)
        out += struct.pack('<H', 0) if rects else b''
        out += struct.pack('<H', len(self.frames))
        out += b''.join(struct.pack('<BH', *f) + (b'\0' if rects else b'') for f in self.frames)
        out += struct.pack('<HHHBB', 0, 0, 0x5515, len(self.palettes), len(self.palettes[0]))
        out += b''.join(struct.pack('<%dH' % len(p), *p) for p in self.palettes)
        out += struct.pack('<H', 10225)
        for color, _, pixels in self.modules:
            stream = b'' if color is not None else encode(pixels)
            out += struct.pack('<I' if long_streams else '<H', len(stream)) + stream
        return out

    def frame(self, number, palette=0):
        """The picture of a frame as RGBA, the position of its corner, and its large filled areas."""
        count, first = self.frames[number]
        placed, fills = [], []
        for module, x, y, turn in self.parts[first:first + count]:
            color, (w, h), pixels = self.modules[module]
            if color is not None and w * h > 4:
                fills.append((color, x, y, w, h))
                continue
            if color is not None:
                part = np.full((h, w), color | 0xFF000000, np.uint32)
            else:
                part = np.array([argb(c) for c in self.palettes[palette]], np.uint32)[pixels]
            assert turn in (0, 1)
            placed.append((x, y, part[:, ::-1] if turn else part))
        left, top = min(p[0] for p in placed), min(p[1] for p in placed)
        picture = np.zeros((max(p[1] + p[2].shape[0] for p in placed) - top,
                            max(p[0] + p[2].shape[1] for p in placed) - left), np.uint32)
        for x, y, part in placed:
            area = picture[y - top:y - top + part.shape[0], x - left:x - left + part.shape[1]]
            area[part >> 24 != 0] = part[part >> 24 != 0]
        return picture, (left, top), fills


def argb(color):
    return (0xFF000000 if color & 0x8000 else 0) | (color & 0x7C00) << 9 | (color & 0x3E0) << 6 | (color & 31) << 3


def decode(encoding, colors, stream, size):
    out, at, count = [], 0, size[0] * size[1]
    bits = (colors - 1).bit_length()
    while len(out) < count:
        b = stream[at]
        at += 1
        if encoding == 25840:
            out += [b & (1 << bits) - 1] * ((b >> bits) + 1)
        elif encoding == 10225:
            if b > 127:
                out += [stream[at]] * (b - 128)
                at += 1
            else:
                out.append(b)
        elif encoding == 22258:
            if b > 127:
                out += stream[at:at + b - 128]
                at += b - 128
            else:
                out += [stream[at]] * b
                at += 1
        else:
            raise ValueError(encoding)
    return np.array(out[:count], np.uint8).reshape(size[1], size[0])


def encode(pixels):
    """Pixel format 10225: one byte below 128 is a pixel, anything else repeats the next byte."""
    flat, out, at = pixels.ravel().tolist(), bytearray(), 0
    while at < len(flat):
        end = at + 1
        while end < len(flat) and flat[end] == flat[at] and end - at < 127:
            end += 1
        out += bytes([flat[at]] if end - at == 1 else [128 + end - at, flat[at]])
        at = end
    return bytes(out)


def scale2x(p, wrap=False):
    """Doubles a picture; edges between two colours stay sharp and lose their steps."""
    padded = np.pad(p, ((1, 1), (0, 0)), 'edge')
    padded = np.pad(padded, ((0, 0), (1, 1)), 'wrap' if wrap else 'edge')
    up, down, left, right = padded[:-2, 1:-1], padded[2:, 1:-1], padded[1:-1, :-2], padded[1:-1, 2:]
    out = np.repeat(np.repeat(p, 2, 0), 2, 1)
    free = (up != down) & (left != right)
    for dy, dx, a, b in ((0, 0, up, left), (0, 1, up, right), (1, 0, down, left), (1, 1, down, right)):
        out[dy::2, dx::2] = np.where(free & (a == b), a, p)
    return out


def enlarge(picture, factor, wrap=False):
    """Enlarges an ARGB picture by `factor`, which gives soft edges inside and hard ones around it."""
    size = (round(picture.shape[1] * factor), round(picture.shape[0] * factor))
    big = scale2x(scale2x(picture, wrap), wrap)
    alpha = (big >> 24 != 0).astype(np.float32)

    def shrink(channel):
        return np.asarray(Image.fromarray(channel, 'F').resize(size, Image.Resampling.BOX))
    cover = shrink(alpha)
    out = np.where(cover >= .5, np.uint32(0xFF000000), np.uint32(0))
    for shift in (0, 8, 16):
        value = shrink((big >> shift & 255).astype(np.float32) * alpha) / np.maximum(cover, 1e-6)
        out |= np.where(cover >= .5, np.clip(np.rint(value), 0, 255).astype(np.uint32) << shift, 0).astype(np.uint32)
    return out


def enlarge_indices(pixels, factor):
    """The same for palette indices, which cannot be mixed: the most frequent one wins."""
    big = scale2x(scale2x(pixels))
    h, w = round(pixels.shape[0] * factor), round(pixels.shape[1] * factor)
    ys, xs = np.arange(h + 1) * big.shape[0] // h, np.arange(w + 1) * big.shape[1] // w
    return np.array([[np.bincount(big[ys[y]:ys[y + 1], xs[x]:xs[x + 1]].ravel()).argmax() for x in range(w)]
                     for y in range(h)], np.uint8)


def reduce_colors(pictures, count):
    """Finds one palette of 15-bit colours for several pictures; index 0 is transparent."""
    def rgb(p):
        return np.stack([p >> 16 & 255, p >> 8 & 255, p & 255], -1).astype(np.uint8)
    opaque = np.concatenate([rgb(p)[p >> 24 != 0] for p in pictures])
    reduced = Image.fromarray(opaque[None]).quantize(count - 1, Image.Quantize.MEDIANCUT, kmeans=3, dither=Image.Dither.NONE)
    colors = np.array(reduced.getpalette()[:3 * (count - 1)], np.uint8).reshape(-1, 3)
    palette = [0x7C1F]
    for r, g, b in colors:
        color = 0x8000 | (int(r) >> 3) << 10 | (int(g) >> 3) << 5 | int(b) >> 3
        if color not in palette:
            palette.append(color)
    return palette, [match(p, palette) for p in pictures]


def match(picture, palette):
    """Palette indices of the nearest colours; index 0 is transparent."""
    table = np.array([[argb(c) >> s & 255 for s in (16, 8, 0)] for c in palette], np.int32)
    table[0] = -9999
    if argb(palette[0]) >> 24:
        table[0] = [argb(palette[0]) >> s & 255 for s in (16, 8, 0)]
    colors, where = np.unique(picture, return_inverse=True)
    nearest = [0 if not c >> 24 else int(((table - [int(c) >> s & 255 for s in (16, 8, 0)]) ** 2).sum(1).argmin()) for c in colors]
    return np.array(nearest, np.uint8)[where].reshape(picture.shape)


def enlarge_sprite(data, factor, wrap=False):
    """A sprite whose frames are single pictures, enlarged."""
    sprite = Sprite(data)
    out = Sprite(data)
    out.modules, out.parts, out.frames, out.flags = [], [], [], sprite.flags & ~0x8000
    if len(sprite.palettes) > 1:
        # Colours change in the game: work on palette indices.
        base = sprite.palettes
        sprite.palettes = [[0x8000 | i for i in range(len(base[0]))]]
        frames = [sprite.frame(i) for i in range(len(sprite.frames))]
        clear = next(i for i, c in enumerate(base[0]) if not c & 0x8000)
        pictures = [enlarge_indices(np.where(p >> 24 != 0, (p >> 3 & 31) | (p >> 11 & 31) << 5, clear).astype(np.uint8), factor)
                    for p, _, _ in frames]
    else:
        frames = [sprite.frame(i) for i in range(len(sprite.frames))]
        palette, pictures = reduce_colors([enlarge(p, factor, wrap) for p, _, _ in frames], 127)
        out.palettes = [palette]
    for pixels, (_, corner, fills) in zip(pictures, frames):
        first = len(out.parts)
        for color, x, y, w, h in fills:
            left, top = round(x * factor), round(y * factor)
            size = round((x + w) * factor) - left, round((y + h) * factor) - top
            if [color, size, None] not in out.modules:
                out.modules.append([color, size, None])
            out.parts.append((out.modules.index([color, size, None]), left, top, 0))
        out.parts.append((len(out.modules), round(corner[0] * factor), round(corner[1] * factor), 0))
        out.modules.append([None, (pixels.shape[1], pixels.shape[0]), pixels])
        out.frames.append((len(out.parts) - first, first))
    return out.write()


def insert_frames(data, pictures):
    """Adds pictures as frames with the given numbers to a sprite, with colours of their own as far as there is room."""
    sprite = Sprite(data)
    used = len(sprite.palettes[0])
    palette, _ = reduce_colors(list(pictures.values()), 128 - used)
    sprite.palettes[0] += palette[1:]
    for number, picture in sorted(pictures.items()):
        pixels = match(picture, sprite.palettes[0])
        sprite.frames.insert(number, (1, len(sprite.parts)))
        sprite.parts.append((len(sprite.modules), 0, 0, 0))
        sprite.modules.append([None, (pixels.shape[1], pixels.shape[0]), pixels])
    return sprite.write()


def enlarge_png(data, factor):
    picture = np.array(Image.open(io.BytesIO(data)).convert('RGBA')).astype(np.uint32)
    big = enlarge(picture[..., 0] << 16 | picture[..., 1] << 8 | picture[..., 2] | picture[..., 3] << 24, factor)
    rgb = np.stack([big >> 16 & 255, big >> 8 & 255, big & 255], -1).astype(np.uint8)
    out = io.BytesIO()
    Image.fromarray(rgb).quantize(256, dither=Image.Dither.NONE).save(out, 'PNG', optimize=True)
    return out.getvalue()
