"""Read a verified TIM2 MZ and its embedded Borland FBOV directory."""
import argparse
import hashlib
from pathlib import Path
from struct import unpack_from
from typing import NamedTuple

ROOT = Path(__file__).resolve().parents[1]
TARGET = ROOT / 'game' / 'TIM2.EXE'
SHA256 = '028237bc6cd24026b9ea61c08b451992fce30ee82e157ecf90be4ed02bf5a071'

# Flag-4 rows name members of a group. Their end word is start - 1
# modulo 65536. Use the OMF and linker map sizes for known members.
OVRINFO_PARTS = {
    43: ('_STUB_', 0x1e),
    44: ('_EXTSEG_', 0x10),
    45: ('_EMSSEG_', 0x10),
    46: ('_VDISKSEG_', 0x50),  # TLINK rounds OVRDAT's 0x44 bytes to paragraphs.
    47: ('_EXEINFO_', 0x300),  # TLINK emits 94 rows and the 16-byte name/date record.
}
DGROUP_PARTS = {
    84: ('_CVTSEG', 2),  # CM.LIB's CVTFAK supplies the near conversion vector.
    85: ('_SCNSEG', 6),
    86: ('_CONST', 0),
    87: ('_INIT_', 0x30),
    88: ('_INITEND_', 0),
    89: ('_EXIT_', 0x0c),
    90: ('_EXITEND_', 0),
    91: ('_BSS', 0x2e8a),
    92: ('_BSSEND', 0),
}
GROUP_PARTS = {**OVRINFO_PARTS, **DGROUP_PARTS}


def word(data, pos):
    return unpack_from('<H', data, pos)[0]


def relocation_records(data):
    """Keep the original MZ offset and paragraph in linker order."""
    table = word(data, 24)
    for i in range(word(data, 6)):
        yield unpack_from('<HH', data, table + i * 4)


def relocations(data):
    for off, seg in relocation_records(data):
        yield 16 * seg + off


def fbov_directory(data):
    """Return the trailer offset, absolute directory offset and row count."""
    end = (word(data, 4) - 1) * 512 + (word(data, 2) or 512)
    if not 0 <= end <= len(data) - 16:
        raise ValueError('Missing FBOV trailer')
    sig, size, table, count = unpack_from('<4sIII', data, end)
    if sig != b'FBOV' or end + 16 + size != len(data):
        raise ValueError('Bad FBOV envelope')
    if table < word(data, 8) * 16 or table + 8 * count > end:
        raise ValueError('FBOV directory outside MZ load image')
    return end, table, count


class Segment(NamedTuple):
    paragraph: int
    end: int
    flags: int
    start: int

    @property
    def base(self):
        return self.paragraph * 16


class Overlay(NamedTuple):
    offset: int
    size: int
    fixups: tuple
    entries: tuple


class Image:
    def __init__(self, path=TARGET):
        data = self.data = path.read_bytes()
        digest = hashlib.sha256(data).hexdigest()
        if digest != SHA256:
            raise ValueError(f'{path} has SHA-256 {digest}, expected {SHA256}')
        self.header = word(data, 8) * 16
        self.fbov, table, count = fbov_directory(data)
        self.table = table
        self.segments = [Segment(*unpack_from('<4H', data, table + 8*i)) for i in range(count)]
        self.relocs = set(relocations(data))
        self.overlays = {}
        payload = self.fbov + 16
        previous = payload
        for i, seg in enumerate(self.segments):
            if seg.flags != 3:
                continue
            stub = self.header + seg.base
            offset, length, fixbytes, n = unpack_from('<IHHH', data, stub + 4)
            start = payload + offset
            end = start + length
            if (start < previous or end + fixbytes > len(data) or fixbytes % 2
                    or seg.end != 32 + 5*n or data[stub:stub+2] != b'\xcd?'):
                raise ValueError(f'Bad overlay stub {i}')
            entries = []
            for j in range(stub + 32, stub + seg.end, 5):
                entry = word(data, j+2)
                if data[j:j+2] != b'\xcd?' or entry >= length:
                    raise ValueError(f'Bad entry at {j:#x}')
                entries.append(entry)
            fixes = unpack_from(f'<{fixbytes//2}H', data, end)
            for pos in fixes:
                # The word at each fixup indexes the 8-byte segment table.
                target = word(data, start + pos)
                if pos + 2 > length or target % 8 or target // 8 >= count:
                    raise ValueError(f'Bad overlay fixup in {i}')
            self.overlays[i] = Overlay(start, length, fixes, tuple(entries))
            previous = end + fixbytes

    def destination(self, paragraph, offset):
        for i, overlay in self.overlays.items():
            if self.segments[i].paragraph == paragraph:
                index, remainder = divmod(offset - 32, 5)
                if remainder or not 0 <= index < len(overlay.entries):
                    raise ValueError(f'Not an overlay entry: {paragraph:04x}:{offset:04x}')
                return overlay.offset + overlay.entries[index]
        return self.header + 16 * paragraph + offset

    def calls(self):
        # Only far calls with a relocation on their segment word are candidates.
        for pos in sorted(self.relocs):
            site = self.header + pos - 3
            if self.data[site] == 0x9a:
                off, seg = unpack_from('<HH', self.data, site+1)
                yield site, seg, off
        for ov in self.overlays.values():
            for pos in ov.fixups:
                site = ov.offset + pos - 3
                if pos >= 3 and self.data[site] == 0x9a:
                    off, index = unpack_from('<HH', self.data, site+1)
                    yield site, self.segments[index // 8].paragraph, off


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--calls', action='store_true', help='list relocated far call candidates')
    parser.add_argument('--segments', action='store_true', help='show the FBOV segment table')
    args = parser.parse_args()
    image = Image()
    overlays = image.overlays
    print(f'MZ image {image.header:#x}..{image.fbov:#x} (exclusive), {len(image.relocs)} relocations')
    print(f'{len(image.segments)} segment records, {len(overlays)} overlays, '
          f'{sum(len(o.entries) for o in overlays.values())} entries, '
          f'{sum(len(o.fixups) for o in overlays.values())} overlay fixups')
    if args.segments:
        print('id flags  seg:from-end   file   overlay file / bytes / entries')
        for i, s in enumerate(image.segments):
            row = f'{i:2}  {s.flags:2}   {s.paragraph:04x}:{s.start:04x}-{s.end:04x}  '
            if s.flags != 4:
                row += f'{image.header+s.base+s.start:05x}'
            elif i in GROUP_PARTS:
                name, size = GROUP_PARTS[i]
                group = image.segments[42 if i in OVRINFO_PARTS else 83]
                row += f'{image.header+s.base+s.start:05x}  {name} / {size} bytes in {group.paragraph:04x}'
            if i in overlays:
                o = overlays[i]
                row += f'  {o.offset:05x}  {o.size:5}  {len(o.entries):3}'
            print(row)
    if args.calls:
        for site, seg, off in image.calls():
            print(f'{site:05x}  {seg:04x}:{off:04x} -> {image.destination(seg, off):05x}')


if __name__ == '__main__':
    main()
