"""Finds the picture numbers in a track file and changes them."""
import struct


def renumber(data, sprites, backgrounds, menu_sprites, overlay):
    """`sprites`, `backgrounds` and `menu_sprites` map the numbers of one build to those of another."""
    out, at = bytearray(data), 0

    def take(code='B'):
        nonlocal at
        value = struct.unpack_from('<' + code, data, at)[0]
        at += struct.calcsize('<' + code)
        return value

    def skip(count):
        nonlocal at
        at += count

    def put(position, value):
        out[position] = value

    at = 144 + 7 * 3 + 2                                # outline, colours, distance of the haze
    for _ in range(take()):
        put(at, backgrounds[take()])
    at += 6 + 4 + 1 + 4 * 3
    skip(take() * 4)
    at += 5
    put(at, overlay)
    at += 1
    for _ in range(take('H')):                          # scenery
        skip(take() * 4)
        color = None
        for _ in range(take()):
            kind = take()
            if kind == 0:
                color = at + 2                          # a colour, or the number of a pattern
                at += 3
            elif kind in (1, 3):
                at += 14
            elif kind == 2:
                at += 20
                if take('H') & 0x1000 and out[color] == data[color]:
                    put(color, sprites[data[color]])
            elif kind == 6:
                put(at, sprites[take('H')])
                at += 20
            else:
                raise ValueError(kind)
    skip(take('H') * 9)                                 # road surfaces
    skip(take() * 18)
    skip(take('H') * 3)
    segments, slots = take('H'), take()
    at += 3 + 3
    at += segments * 3
    at += 11
    skip((take('H') & 0x7FFF) * 2)
    skip(take('H') * 4)
    skip(take('H') * 8)
    at += segments * 2
    at += 2 + segments
    skip(segments if take('H') == segments else 0)
    skip(take('H'))
    at += segments * 2
    at += segments * slots * 2
    at += segments * 2
    for _ in range(take()):
        skip(take() * 8)
    skip(take('H') * 4)
    put(at, menu_sprites[take()])
    return bytes(out)
