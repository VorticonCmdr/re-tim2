"""Arrange TASM object records for the Borland overlay linker."""
from struct import pack

from bc40.runtime import records, segments
from layout import record


def order_overlay_object(path, source):
    """Keep instructions and fixup targets intact while reproducing BCC's order."""
    # TLINK assigns stub slots in reverse PUBDEF order. TASM emits hash
    # order, so use the explicit entry list in the assembly source.
    module = path.stem.upper()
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
        raise ValueError(f'{module} public list differs from the assembled definitions')
    for name in reversed(entries):
        obj += record(0x90, publics[name])

    # BCC emits fixups backwards within each 1 KiB LEDATA block.
    # Only MOTION shows additional compilation unit boundaries.
    (name, cls, code, _, refs), = segments(path)
    widths = {1: 2, 2: 2, 3: 4}  # offset, segment, far pointer
    if (name, cls) != (module + '_TEXT', 'CODE') or any(
            kind not in widths or method not in (0x54, 0x56) or target >= 128
            for _, kind, method, target in refs):
        raise ValueError(f'Unexpected {module} segment or fixup')
    refs.sort()
    start = 0
    boundaries = (0x1b4, 0xfa3, 0x1c6b, 0x24a1) if module == 'MOTION' else ()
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
            for pos, kind, method, target in reversed(refs):
                if start <= pos < stop:
                    location = 0xc000 | (kind << 10) | (pos - start)
                    fixups += pack('>HBB', location, method, target)
            if fixups:
                obj += record(0x9c, fixups)
            start = stop
    path.write_bytes(obj + trailer)
    (_, _, assembled, _, ordered), = segments(path)
    if assembled != code or sorted(ordered) != refs:
        raise ValueError(f'{module} record ordering changed code or fixup sites')
