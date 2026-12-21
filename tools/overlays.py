"""Arrange TASM object records for the Borland linker."""
from struct import pack

from bc40.runtime import fixup_spans, records, segments
from tim2 import word
from layout import record


def order_overlay_object(path, source):
    """Keep instructions and fixup targets intact while reproducing BCC's order."""
    # TLINK assigns stub slots in reverse PUBDEF order. TASM emits hash
    # order, so use the explicit entry list in the assembly source.
    module = path.stem.upper()
    entries = [line.split()[1].upper().encode('ascii') for line in source.splitlines()
               if line.startswith('public ')]
    boundaries = (0x1b4, 0xfa3, 0x1c6b, 0x24a1) if module == 'MOTION' else ()
    _order_object(path, module + '_TEXT', boundaries, entries)


def order_video_object(path):
    """Use BCC fixup order for a resident module with TASM public symbols."""
    _order_object(path, 'VIDEO_TEXT', (), None)


def _order_object(path, segment, boundaries, entries):
    module = path.stem.upper()
    (name, cls, code, _, refs), = segments(path)
    widths = {1: 2, 2: 2, 3: 4}  # offset, segment, far pointer
    if (name, cls) != (segment, 'CODE') or any(kind not in widths for _, kind, _, _ in refs):
        raise ValueError(f'Unexpected {module} segment or fixup')
    obj = bytearray()
    publics = {}
    encoded = {}
    for tag, raw in records(path):
        if tag == 0x90 and entries is not None:
            publics[raw[3:3+raw[2]]] = raw
        elif tag == 0x8a:
            trailer = record(tag, raw)
        elif tag == 0xa0:
            base = word(raw, 1)
        elif tag == 0x9c:
            # Preserve the addressing mode, frame and target verbatim.
            # Near calls between VIDEO objects use self-relative FIXUPP.
            for first, last, _ in fixup_spans(raw):
                loc = int.from_bytes(raw[first:first+2], 'big')
                encoded[base + (loc & 1023)] = loc & 0xfc00, raw[first+2:last]
        else:
            obj += record(tag, raw)
    if entries is not None:
        if len(entries) != len(publics) or set(entries) != publics.keys():
            raise ValueError(f'{module} public list differs from the assembled definitions')
        for public in reversed(entries):
            obj += record(0x90, publics[public])

    # BCC emits fixups backwards within each 1 KiB LEDATA block.
    if len(encoded) != len(refs):
        raise ValueError(f'Overlapping {module} fixups')
    refs.sort()
    start = 0
    for end in (*boundaries, len(code)):
        if not start < end <= len(code):
            raise ValueError(f'Unexpected {module} module bounds')
        while start < end:
            stop = min(start + 1024, end)
            for pos, kind, _, _ in refs:
                if pos < stop < pos + widths[kind]:
                    stop = pos
            if stop <= start:
                raise ValueError(f'{module} fixup straddles a module boundary')
            obj += record(0xa0, pack('<BH', 1, start) + code[start:stop])
            fixups = bytearray()
            for pos, _, _, _ in reversed(refs):
                if start <= pos < stop:
                    flags, target = encoded[pos]
                    fixups += pack('>H', flags | (pos - start)) + target
            if fixups:
                obj += record(0x9c, fixups)
            start = stop
    path.write_bytes(obj + trailer)
    (_, _, assembled, _, ordered), = segments(path)
    if assembled != code or sorted(ordered) != refs:
        raise ValueError(f'{module} record ordering changed code or fixup sites')
