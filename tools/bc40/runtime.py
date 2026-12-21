"""Read 16-bit Borland OMF objects and library members."""
import re
from struct import unpack_from, pack_into


def word(data, at):
    return unpack_from('<H', data, at)[0]


def record_spans(data):
    """Yield the raw bounds of each record, skipping library page padding."""
    if len(data) < 3:
        raise ValueError('Missing OMF header')
    library = data[0] == 0xf0
    page = word(data, 1) + 3 if library else 1
    pos = page if library else 0
    while pos < len(data) and data[pos] not in (0, 0xf1):
        tag = data[pos]
        if pos + 3 > len(data):
            raise ValueError(f'Truncated OMF record at {pos:#x}')
        end = pos + 3 + word(data, pos + 1)
        if end > len(data) or end < pos + 4:
            raise ValueError(f'Invalid OMF record at {pos:#x}')
        yield pos, end
        pos = end
        if tag == 0x8a:  # MODEND, next member begins on a library page
            pos = (pos + page - 1) // page * page


def records(path):
    data = path.read_bytes()
    for pos, end in record_spans(data):
        yield data[pos], data[pos+3:end-1]


def extract_members(path, members, *, occurrence=1):
    """Map THEADR names to DOS basenames, preserving all records through MODEND."""
    data = path.read_bytes()
    if not data or data[0] != 0xf0:
        raise ValueError(f'Expected OMF library: {path}')
    missing = set(members)
    seen = {}
    name = None
    for pos, end in record_spans(data):
        if data[pos] == 0x80:
            start = pos
            name = data[pos+4:pos+4+data[pos+3]].decode('ascii')
        elif data[pos] == 0x8a and name in missing:
            seen[name] = seen.get(name, 0) + 1
            if seen[name] != occurrence:
                continue
            (path.parent / (members[name] + '.OBJ')).write_bytes(data[start:end])
            missing.remove(name)
            name = None
    if missing:
        raise ValueError(f'Missing members in {path.name}: {sorted(missing)}')


def index(data, i):
    if data[i] < 128:
        return data[i], i + 1
    return ((data[i] & 127) << 8) | data[i+1], i + 2


def fixup_spans(data):
    """Include the original frame and target encoding when moving OMF fixups."""
    i = 0
    while i < len(data):
        start = i
        high, low, method = data[i:i+3]
        i += 3
        if not high & 128 or method & 0x88:
            raise ValueError('Unexpected threaded fixup')
        if method >> 4 < 3:
            _, i = index(data, i)
        target, i = index(data, i)
        if not method & 4:
            i += 2
        yield start, i, target


def fixups(data):
    for start, _, target in fixup_spans(data):
        high, low, method = data[start:start+3]
        yield ((high & 3) << 8) + low, (high >> 2) & 15, method, target


def segments(path):
    for tag, raw in records(path):
        if tag == 0x80:  # THEADR
            names, segs = [''], [None]
        elif tag == 0x96:  # LNAMES
            i = 0
            while i < len(raw):
                names.append(raw[i+1:i+1+raw[i]].decode('latin1'))
                i += 1 + raw[i]
        elif tag == 0x98:  # SEGDEF
            name, i = index(raw, 3 if raw[0] >> 5 else 6)
            cls, _ = index(raw, i)
            size = word(raw, 1)
            segs.append((names[name], names[cls], bytearray(size), bytearray(size), []))
        elif tag == 0xa0:  # LEDATA
            number, i = index(raw, 0)
            _, _, data, mask, refs = segs[number]
            start = word(raw, i)
            block = raw[i+2:]
            data[start:start+len(block)] = block
            mask[start:start+len(block)] = b'X' * len(block)
        elif tag == 0x9c:  # FIXUPP
            for off, kind, method, target in fixups(raw):
                pos = start + off
                refs.append((pos, kind, method, target))
                # BCC -Y uses kind 5 for 16-bit overlay entry offsets.
                width = {1: 2, 2: 2, 3: 4, 5: 2}[kind]
                mask[pos:pos+width] = bytes(width)
                if kind == 3 and off and data[pos-1] == 0x9a:
                    mask[pos-1] = 0  # TLINK may relax a far call
        elif tag == 0x8a:
            yield from segs[1:]


def library_matches(path, game):
    """Count distinct, uniquely located CODE contributions, ignoring linker operands."""
    hits = set()
    for _, cls, data, mask, refs in segments(path):
        if cls != 'CODE' or mask.count(88) < 16:
            continue
        spans = [m.span() for m in re.finditer(b'X+', mask)]
        a, b = max(spans, key=lambda span: span[1] - span[0])
        calls = [p-1 for p, k, _, _ in refs if k == 3 and p and data[p-1] == 0x9a]
        candidates = []
        cursor = 0
        while True:
            found = game.find(data[a:b], cursor)
            if found < 0:
                break
            cursor = found + 1
            base = found - a
            if base < 0 or base + len(data) > len(game):
                continue
            if not all(data[i:j] == game[base+i:base+j] for i, j in spans):
                continue
            if all(game[base+p] == 0x9a or game[base+p:base+p+3] == b'\x90\x0e\xe8'
                   for p in calls):
                candidates.append(base)
        if len(candidates) == 1:
            hits.add((candidates[0], len(data), mask.count(88)))
    print(f'{path.name}: {len(hits)} unique blocks, {sum(h[2] for h in hits)} fixed bytes')
    return len(hits)


def startup(path, game):
    # This game's layout, in C0M SEGDEF and EXTDEF order. These are inputs
    # to the comparison, not addresses predicted by the compiler.
    groups = {1: 0, 6: 0, 10: 0x61a6, 11: 0x61d6, 12: 0x61d6,
              13: 0x61e2, 14: 0x61e2, 15: 0x906c}
    # __stklen, __heaplen, __nfile
    variables = {8: 0x04a2, 10: 0x5bd2, 6: 0x5ba4}
    # _exit, __exit, __abort, ___ErrorMessage, __ExceptInit
    near = {2: 0x17bf, 3: 0x17d2, 4: 0x13f1, 5: 0x173e, 9: 0x2a3e}
    for name, _, data, _, refs in segments(path):
        if name not in ('_TEXT', '_DATA'):
            continue
        # The uninitialized/iterated areas of C0M are zero-filled.
        for pos, kind, method, target in refs:
            if kind == 3 and target == 1:  # far call to main
                pack_into('<HH', data, pos, 6, 0x1436)
            elif kind == 3:
                data[pos-1:pos+2] = b'\x90\x0e\xe8'
                pack_into('<H', data, pos+2, near[target] - (pos+4))
            else:
                if method == 0x55:
                    value = 0x45d5  # DGROUP
                elif method == 0x56:
                    value = variables[target]
                else:
                    value = groups[target]
                pack_into('<H', data, pos, word(data, pos) + value)
        base = 0x5400 if name == '_TEXT' else 0x4b150
        diff = [base+i for i, byte in enumerate(data) if byte != game[base+i]]
        print(f'{path.name} {name}: {len(data)-len(diff)}/{len(data)} bytes after linking',
              ', '.join(f'difference at {i:#x}' for i in diff))
        if diff != ([] if name == '_TEXT' else [0x4b185]):
            raise ValueError('Unexpected startup difference')
