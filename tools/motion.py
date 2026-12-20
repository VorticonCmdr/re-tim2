"""Arrange TASM's motion object records for the Borland overlay linker."""
from struct import pack

from bc40.runtime import records, segments
from layout import record


def order_motion_object(path, source):
    """Keep instructions and fixup targets intact while reproducing BCC's order."""
    # TLINK assigns stub slots in reverse PUBDEF order. TASM emits hash
    # order, so use the explicit entry list in motion.asm instead.
    entries = [line.split()[1].upper().encode('ascii') for line in source.splitlines()
               if line.startswith('public ')]
    obj = bytearray()
    publics = {}
    for tag, raw in records(path):
        if tag == 0x90:
            publics[raw[3:3+raw[2]]] = raw
        elif tag == 0x8a:
            trailer = record(tag, raw)
        elif tag not in (0xa0, 0x9c):
            obj += record(tag, raw)
    if len(entries) != len(publics) or set(entries) != publics.keys():
        raise ValueError('MOTION public list differs from the assembled definitions')
    for name in reversed(entries):
        obj += record(0x90, publics[name])

    # The inferred compilation units start at the run loop, forces,
    # contact geometry, simulation step and goal checks. BCC emits fixups
    # backwards within each 1 KiB LEDATA block. Never split a far operand.
    (name, cls, code, _, refs), = segments(path)
    if (name, cls) != ('MOTION_TEXT', 'CODE') or any(
            kind != 3 or method not in (0x54, 0x56) or target >= 128
            for _, kind, method, target in refs):
        raise ValueError('Unexpected MOTION segment or far pointer fixup')
    refs.sort()
    start = 0
    for end in (0x1b4, 0xfa3, 0x1c6b, 0x24a1, len(code)):
        if not start < end <= len(code):
            raise ValueError('Unexpected MOTION module bounds')
        while start < end:
            stop = min(start + 1024, end)
            for pos, _, _, _ in refs:
                if pos < stop < pos + 4:
                    stop = pos
            if stop <= start:
                raise ValueError('MOTION far pointer straddles a module boundary')
            obj += record(0xa0, pack('<BH', 1, start) + code[start:stop])
            fixups = bytearray()
            for pos, _, method, target in reversed(refs):
                if start <= pos < stop:
                    fixups += pack('>HBB', 0xcc00 | (pos-start), method, target)
            if fixups:
                obj += record(0x9c, fixups)
            start = stop
    path.write_bytes(obj + trailer)
    (_, _, assembled, _, ordered), = segments(path)
    if assembled != code or sorted(ordered) != refs:
        raise ValueError('MOTION record ordering changed code or fixup sites')
