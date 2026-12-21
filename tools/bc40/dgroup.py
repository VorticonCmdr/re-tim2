"""Link the medium-model runtime's data while its code is still incomplete."""
from .runtime import extract_members, record_spans, segments

# Library order and start of each member's _TEXT contribution. Local pointers
# in _DATA, _INIT_, _EXIT_, _CVTSEG and _SCNSEG refer back to these segments.
CM_DATA = [
    ('_abort.c', 0x13f1), ('atexit.c', 0x144e), ('exit.c', 0x1760),
    ('files.c', None), ('files2.c', None), ('fmode.c', None), ('heaplen.c', None),
    ('ioerror.cas', 0x1b4b), ('mkname.c', 0x1c97), ('new.cpp', 0x1d27),
    ('setupio.c', 0x20a2), ('sigdata.c', None), ('ctype.c', None),
    ('vprinter.cas', 0x2244), ('wscroll.c', None), ('xxv.cpp', 0x2807),
    ('cputype.asm', 0x2b4f), ('fbrk.c', 0x2fcc), ('nearheap.asm', 0x3157),
    ('signal.c', 0x33d2), ('_timecvt.c', 0x3841), ('_srchpth.c', 0x3b5a),
    ('getc.cas', 0x4764), ('perror.c', 0x4cc1), ('putc.c', 0x4d52),
    ('srchenv.c', 0x5189), ('srchstr.c', 0x51b3), ('setvbuf.c', 0x52a4),
    ('tzset.cas', 0x554f), ('xx.cpp', 0x5ebb), ('crtinit.cas', 0x90fe),
    ('cvtfak.asm', 0x92b3), ('kbhit.cas', 0x97cd), ('setargv.asm', 0x9c9c),
    ('setenvp.asm', 0x9dd5),
]


def data_only(path):
    """Retain the original data records, their fixups and all segment sizes."""
    blocks = list(segments(path))
    if blocks[0][:2] != ('_TEXT', 'CODE'):
        raise ValueError(f'Expected _TEXT as segment 1 in {path.name}')
    data = path.read_bytes()
    out = bytearray()
    keep_data = False
    for start, end in record_spans(data):
        tag = data[start]
        raw = data[start+3:end-1]
        if tag in (0x80, 0x96, 0x98, 0x9a, 0x8a):  # module, names, segments, groups
            keep = True
        elif tag == 0x90:  # PUBDEF
            keep = raw[1] > 1
        elif tag in (0xa0, 0xa2):  # LEDATA, LIDATA
            keep = keep_data = raw[0] != 1
        else:
            keep = tag == 0x9c and keep_data  # FIXUPP
        if keep:
            out.extend(data[start:end])
    path.write_bytes(out)
    return len(blocks[0][2])


def runtime_data(work):
    names = {name: f'CM{i}' for i, (name, _) in enumerate(CM_DATA)}
    names['cvtfak.asm'] = 'CVTFAK'
    extract_members(work / 'CM.LIB', names)
    for name, address in CM_DATA:
        obj = names[name]
        path = work / (obj + '.OBJ')
        if obj == 'CVTFAK':
            # Keep the print/scan fallback code. _CVTSEG contains one near
            # offset to the start of this member's _TEXT (OMF segment 1).
            blocks = list(segments(path))
            size = len(blocks[0][2])
            # All three scan vectors use the second entry, five bytes later.
            if blocks[0][:2] != ('_TEXT', 'CODE'):
                raise ValueError('Expected CVTFAK _TEXT as segment 1')
            for segment, initial in [('_CVTSEG', bytes(2)), ('_SCNSEG', b'\x05\0' * 3)]:
                (data, refs), = [(d, r) for n, cls, d, _, r in blocks
                                 if (n, cls) == (segment, 'DATA')]
                if data != initial or refs != [(off, 1, 0x54, 1) for off in range(0, len(initial), 2)]:
                    raise ValueError(f'Unexpected CVTFAK {segment} initializer or offset fixups')
        else:
            size = data_only(path)
        if bool(size) != (address is not None):
            raise ValueError(f'Unexpected code contribution from {name}')
        yield obj, address, size
