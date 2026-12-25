"""The texts of the game. texts/EN.json has those of the HD build as lists of strings, with the credits changed for this port.

python3 data/texts.py <jar> <output.json>       writes such a file from a JAR"""
import json
import struct
import sys


def read_table(entry):
    """A list of strings: u8 type, u32 count, count u32 ends, UTF-8 data."""
    if len(entry) < 5:
        return []
    count, = struct.unpack_from('<I', entry, 1)
    ends = (0,) + struct.unpack_from('<%dI' % count, entry, 5)
    data = entry[5 + 4 * count:]
    return [data[a:b].decode() for a, b in zip(ends, ends[1:])]


def write_table(strings, original):
    if not strings:
        return original
    data = [s.encode() for s in strings]
    ends = [sum(map(len, data[:i + 1])) for i in range(len(data))]
    return original[:1] + struct.pack('<%dI' % (len(ends) + 1), len(ends), *ends) + b''.join(data)


def main():
    from bundle import files_of, read_pack
    tables = [read_table(e) for e in read_pack(files_of(sys.argv[1]), 'EN')]
    with open(sys.argv[2], 'w', encoding='utf-8') as f:
        json.dump(dict(enumerate(tables)), f, indent=1, ensure_ascii=False)


if __name__ == '__main__':
    main()
