"""Build TIM2.EXE from source, optionally verifying an exact match to the original."""
import argparse
import os
from pathlib import Path
import shutil
import tempfile

from bc40.medium import CM_OBJECTS, CM_STRINGS, extract_runtime
from bc40.runtime import extract_members, segments
from bc40.toolchain import extract, install_compiler, run_batch
from layout import (CM_CODE, FAR_DATA_SEGMENTS, OVERLAY_MEMBERS, OVERLAYS, SOURCES,
                    UNITS, check_layout, generate, overlay_objects, segment_name)
from overlays import order_overlay_object, order_video_object
from tim2 import (DGROUP_PARTS, GROUP_PARTS, Image, OVRINFO_PARTS, ROOT, SHA256, TARGET,
                  fbov_directory, word, relocation_records, relocations)
import trigtab


def dos_text(path, text):
    path.write_bytes(text.replace('\n', '\r\n').encode('ascii'))


def prepare(work, tasm):
    extract(work, 18, 'MLIB', 'CM.LIB')
    extract(work, 21, 'START16', 'C0.ASM RULES.ASI')
    extract_runtime(work)
    extract(work, 20, 'XLIB16', 'OVERLAY.LIB')
    extract_members(work / 'OVERLAY.LIB', {name: name for name in OVERLAY_MEMBERS})
    install_compiler(work)
    shutil.copyfile(tasm, work / 'TASM.EXE')
    objects = generate(work)
    dos_text(work / 'LINK.RSP', '+\n'.join(objects) + ',tim,tim2\n')
    for header in (ROOT / 'src').glob('*.h'):
        dos_text(work / header.name.upper(), header.read_text())
    for file in ('gfxdata.asm', 'inputdat.asm', 'video/video.inc'):
        source = ROOT / 'src' / file
        dos_text(work / source.name.upper(), source.read_text())
    # Disk 21's startup source has the 1993 copyright string used in TIM2.
    commands = ['@echo off', 'tasm /m /mx /q /d__MEDIUM__ c0,c0m > c0.log',
                'if errorlevel 1 goto done', 'tasm /m2 gfxdata.asm > gfxdata.log',
                'if errorlevel 1 goto done', 'tasm /m2 inputdat.asm > inputdat.log',
                'if errorlevel 1 goto done']
    for name in OVERLAYS.values():
        # -Y directs function pointers through the resident overlay stub.
        flags = '-c -mm -2 -O -G -Z -Y'
        if name in ('PARTBIN', 'DOSREQ', 'MUSICBOX', 'HINTBOX', 'PROGRESS', 'LEVEL', 'SIGNIN'):
            # These modules access packed records or unaligned words.
            flags += ' -a1'
        for obj in overlay_objects(name):
            source = ROOT / 'src' / f'{obj.lower()}.c'
            if obj != name:
                # Give each contribution to a shared overlay the same CS.
                dos_text(work / f'{obj}.SRC', source.read_text())
                commands.append(f'copy {obj}.src {name}.c > nul')
                command = f'bcc {flags} -o{obj}.obj {name}.c'
            elif source.is_file():
                dos_text(work / f'{obj}.C', source.read_text())
                command = f'bcc {flags} {obj}.c'
            else:
                dos_text(work / f'{obj}.ASM', source.with_suffix('.asm').read_text())
                command = f'tasm /m3 {obj}.asm'
            commands.extend([f'{command} > {obj}.log', 'if errorlevel 1 goto done'])
    for obj in ('RESDATA', 'RUNSTATE', 'GAMEVARS', 'PARTDEFS', 'DLGDATA', 'TIPDATA'):
        dos_text(work / f'{obj}.C', (ROOT / 'src' / f'{obj.lower()}.c').read_text())
        commands.extend([f'bcc -c -mm -2 -O -G -Z -zC_TEXT {obj}.c > {obj}.log',
                         'if errorlevel 1 goto done'])
    # BCC derives the shared CODE segment name from the input filename.
    for index, (name, units) in UNITS.items():
        for obj, _, _ in units:
            if obj == 'c0m' or obj.upper() in OVERLAY_MEMBERS or obj.upper() in CM_STRINGS.values():
                continue
            directory = ROOT / 'src' / 'video' if index == 4 else ROOT / 'src'
            assembly = directory / (obj + '.asm')
            if assembly.is_file():
                dos_text(work / (obj.upper() + '.ASM'), assembly.read_text())
                commands.extend([f'tasm /m2 {obj}.asm > {obj}.log',
                                 'if errorlevel 1 goto done'])
                continue
            flags = '-c -mm -2 -O -G -Z'
            if index == 0:
                flags += ' -a2 -zC_TEXT'
            if name in ('FRAMES', 'DRIVER'):
                # Both libraries use 8086 C code. TASM preserves the VQT
                # fixup order and the short OR immediate in driver_play.
                flags = '-c -mm -2- -Od -G -Z'
                if obj in ('vqt', 'vqtleaf', 'vqtdraw', 'drvplay'):
                    flags += ' -B'
            filename = name
            if obj == 'trigtab':
                # Merge the empty code section into _TEXT to avoid adding
                # a directory entry. Only the arrays belong in TRIG_TEXT.
                source = trigtab.source()
                filename = obj
                flags += ' -zC_TEXT -zRTRIG_TEXT -zTCODE -zS'
            elif name == 'BEHAVE':
                source = (ROOT / 'src' / 'behavior' / (obj + '.c')).read_text()
            else:
                source = '\n'.join((ROOT / 'src' / (part + '.c')).read_text()
                                   for part in SOURCES.get(obj, (obj,)))
            if index in FAR_DATA_SEGMENTS:
                # Keep each far state block in its own load segment outside DGROUP.
                filename = 'fardata'
                flags += f' -zC_TEXT -zR{segment_name(index)} -zTFAR_DATA -zS -a1'
            if obj == 'trig':
                # Only functions referencing named arguments need a BP frame.
                flags += ' -k-'
            dos_text(work / (obj.upper()+'.SRC'), source)
            commands.extend([f'copy {obj}.src {filename}.c > nul',
                             f'bcc {flags} -o{obj}.obj {filename}.c > {obj}.log',
                             'if errorlevel 1 goto done'])
    commands.extend(['echo ok > ready.txt', ':done', 'exit'])
    dos_text(work / 'BUILD.BAT', '\n'.join(commands)+'\n')


def link(work, emulator):
    for obj in OVERLAYS.values():
        assembly = work / f'{obj}.ASM'
        if assembly.exists():
            order_overlay_object(work / f'{obj}.OBJ', assembly.read_text())
    # Compiler-generated parts of the graphics library use BCC fixup
    # order. Leave native assembly (including interrupt vectors) alone.
    for obj in ('packio', 'lzw', 'packfile', 'lzh', 'palette', 'tileplan',
                'bankio', 'fontfile', 'vidload', 'framebuf', 'scrfile', 'bmpfile'):
        order_video_object(work / (obj.upper() + '.OBJ'))
    # TLINK embeds the output name and the DOS date in _EXEINFO_.
    # Set only the temporary guest clock, then restore the installed filename.
    commands = ['@echo off', 'date 11/08/1994 > date.log', 'tlink /m @link.rsp > link.log',
                'if errorlevel 1 goto done', 'ren tim.exe tim2.exe', ':done', 'exit']
    dos_text(work / 'BUILD.BAT', '\n'.join(commands)+'\n')
    run_batch(work, emulator)


def compare(image, linked, ranges):
    """Compare load-relative addresses, accounting for different MZ header sizes."""
    base = word(linked, 8) * 16
    relocs = list(relocations(linked))
    if len(set(relocs)) != len(relocs):
        raise ValueError('Duplicate MZ relocation')
    changed = image.relocs.symmetric_difference(relocs)
    errors = []
    previous_end = image.header
    for name, first, last in sorted(ranges, key=lambda row: row[1]):
        if not previous_end <= first < last <= image.fbov:
            raise ValueError(f'Invalid or overlapping region for {name}')
        previous_end = last
        start, end = first - image.header, last - image.header
        actual = linked[base+start:base+end]
        expected = image.data[first:last]
        bad = sorted(r for r in changed if start <= r < end)
        if actual != expected:
            i = next((i for i, (a, b) in enumerate(zip(actual, expected)) if a != b),
                     len(actual))
            errors.append(f'{name} at {first+i:#x}: got {actual[i:i+8].hex()}, '
                          f'expected {expected[i:i+8].hex()}')
        if bad:
            errors.append(f'{name}: relocation differs at {bad[0]+image.header:#x}')
    if errors:
        raise ValueError('\n'.join(errors))
    return len(relocs)


def check_relocation_order(image, linked):
    """Check TLINK's ordering across segments after verifying the site set."""
    sites = set(relocations(linked))
    expected = [(off, para) for off, para in relocation_records(image.data)
                if para * 16 + off in sites]
    if list(relocation_records(linked)) != expected:
        raise ValueError('MZ relocation encoding or order differs across segments')


def check_ordered_range(image, linked, name, first, last):
    """Compare a file range and its relocation records in linker order."""
    compare(image, linked, [(name, first, last)])

    def entries(data):
        return [(off, para) for off, para in relocation_records(data)
                if first <= image.header + para * 16 + off < last]

    expected = entries(image.data)
    if entries(linked) != expected:
        raise ValueError(f'{name}: MZ relocation encoding or order differs')
    return last - first, len(expected)


def check_segment(image, linked, index):
    """Check a complete segment independently of the object boundaries."""
    seg = image.segments[index]
    end = seg.end
    if seg.flags == 4:
        if index not in GROUP_PARTS:
            raise ValueError(f'Unknown group member size for FBOV entry {index}')
        end = seg.start + GROUP_PARTS[index][1]
    if index in (42, 93) or index in GROUP_PARTS:
        # TLINK points into 44D7 from outside the MZ image.
        _, table, count = fbov_directory(linked)
        relative = table - word(linked, 8) * 16
        if relative != image.table - image.header or count != len(image.segments):
            raise ValueError('44D7: FBOV directory offset or count differs')
        # _EXEINFO_ contains its own row. The other members have their
        # directory row and relocation outside their data.
        if index == 47:
            if relative != seg.base or 8 * count + 16 != end:
                raise ValueError('44F1: FBOV directory does not fit _EXEINFO_')
        elif seg.flags == 4 or index == 93:
            row = image.table + 8 * index
            check_ordered_range(image, linked, f'{seg.paragraph:04X} FBOV row', row, row + 8)
    if index == 93 and linked[14:18] != image.data[14:18]:
        raise ValueError('4EDC: MZ initial SS:SP differs')
    if seg.flags == 4 and end == seg.start:
        # Empty group markers have a directory entry but no payload.
        return 0, 0
    base = image.header + seg.base
    return check_ordered_range(image, linked, f'{seg.paragraph:04X}',
                               base + seg.start, base + end)


def check_overlay(image, linked, index):
    """Compare the resident stub and the separately located FBOV payload."""
    check_segment(image, linked, index)
    overlay = image.overlays[index]
    stub = word(linked, 8) * 16 + image.segments[index].base
    end, _, _ = fbov_directory(linked)
    start = end + 16 + int.from_bytes(linked[stub+4:stub+8], 'little')
    if start - end != overlay.offset - image.fbov:
        raise ValueError(f'Overlay {index}: payload offset differs')
    if len(linked) - end != len(image.data) - image.fbov:
        raise ValueError('FBOV payload length differs')
    # Include TLINK padding up to the following overlay.
    next_start = min((o.offset for o in image.overlays.values() if o.offset > overlay.offset),
                     default=len(image.data))
    fixbytes = 2 * len(overlay.fixups)
    padding = next_start - overlay.offset - overlay.size - fixbytes
    pos = overlay.offset
    for region, size in [('code', overlay.size), ('fixups', fixbytes), ('padding', padding)]:
        expected = image.data[pos:pos+size]
        actual = linked[start:start+size]
        if actual != expected:
            i = next((i for i, (a, b) in enumerate(zip(actual, expected)) if a != b), len(actual))
            raise ValueError(f'Overlay {index} {region} differs at {pos+i:#x}')
        pos += size
        start += size
    return overlay.size, len(overlay.fixups), padding


def check(work, image):
    linked = (work / 'TIM2.EXE').read_bytes()
    ranges = []
    total = 0
    # TLINK supplies the INT 3Fh instruction in _STUB_ and leaves the
    # extended and expanded memory records zeroed as in OVERLAY.LIB.
    ovrdat = list(segments(work / 'OVRDAT.OBJ'))
    for index, member in [(43, 'OVRDATA'), (44, 'OVRDAT'), (45, 'OVRDAT')]:
        name, size = OVRINFO_PARTS[index]
        blocks = ovrdat if member == 'OVRDAT' else segments(work / 'OVRDATA.OBJ')
        data, = [d for n, cls, d, _, _ in blocks if (n, cls) == (name, 'OVRINFO')]
        if data != bytes(size):
            raise ValueError(f'Unexpected {member} {name} size or initializer')
    # _VDISKSEG_ ends with a CS-relative jump. Its offset fixup stays
    # local to the member. TLINK pads the member up to _EXEINFO_.
    name, size = OVRINFO_PARTS[46]
    (data, refs), = [(d, r) for n, cls, d, _, r in ovrdat if (n, cls) == (name, 'OVRINFO')]
    if len(data) != 0x44 or refs != [(0x42, 1, 0x54, 9)]:
        raise ValueError('Unexpected OVRDAT _VDISKSEG_ length or offset fixup')
    start = word(linked, 8) * 16 + image.segments[46].base
    if linked[start:start+size] != data.ljust(size, b'\0'):
        raise ValueError('44EC: OVRDAT initializer or alignment differs')
    runtime_size = sum(len(d) for obj in CM_OBJECTS
                       for name, _, d, _, _ in segments(work / (obj + '.OBJ')) if name == '_TEXT')
    if runtime_size != CM_CODE[2] - CM_CODE[1]:
        raise ValueError(f'Unexpected CM.LIB _TEXT size: {runtime_size}')
    total += runtime_size
    ranges.append(CM_CODE)
    for index, (_, units) in UNITS.items():
        for obj, first, last in units:
            blocks = list(segments(work / (obj.upper() + '.OBJ')))
            code, = [d for name, _, d, _, _ in blocks if name == segment_name(index)]
            if len(code) != last-first:
                raise ValueError(f'{obj} generated {len(code)} bytes, expected {last-first}')
            if image.segments[index].flags == 1:
                total += len(code)
            ranges.append((obj, first, last))
    ranges.extend([
        ('ovr state', 0x4a170, 0x4a610),
        ('motion stub', 0x4a610, 0x4a69e),
        ('dialog stub', 0x4a6a0, 0x4a71a),
        ('tooltip stub', 0x4a720, 0x4a75e),
        ('menu stub', 0x4a760, 0x4a799),
        ('parts bin stub', 0x4a7a0, 0x4a801),
        ('control panel stub', 0x4a810, 0x4a853),
        ('file dialog stub', 0x4a860, 0x4a8d5),
        ('music box stub', 0x4a8e0, 0x4a919),
        ('puzzle solved stub', 0x4a920, 0x4a94a),
        ('gravity stub', 0x4a950, 0x4a984),
        ('part info stub', 0x4a990, 0x4a9c4),
        ('help stub', 0x4a9d0, 0x4aa2c),
        ('programmable part stub', 0x4aa30, 0x4aa73),
        ('hint and lock stub', 0x4aa80, 0x4aaaa),
        ('professor stub', 0x4aab0, 0x4aafd),
        ('solution editor stub', 0x4ab00, 0x4ab8e),
        ('hint editor stub', 0x4ab90, 0x4ac05),
        ('screen capture stub', 0x4ac10, 0x4ac35),
        ('progress stub', 0x4ac40, 0x4ace2),
        ('part loader stub', 0x4acf0, 0x4ad1f),
        ('level stub', 0x4ad20, 0x4ad6d),
        ('tools stub', 0x4ad70, 0x4adfe),
        ('intro stub', 0x4ae00, 0x4ae2a),
        ('backdrop stub', 0x4ae30, 0x4ae5f),
        ('sign-in stub', 0x4ae60, 0x4ae9e),
        ('load/save stub', 0x4aea0, 0x4aeca),
        ('tour stub', 0x4aed0, 0x4af04),
        ('preferences stub', 0x4af10, 0x4af3f),
        ('system strings stub', 0x4af40, 0x4af65),
        ('credits stub', 0x4af70, 0x4afa9),
        ('bin completion stub', 0x4afb0, 0x4afda),
        ('puzzle title stub', 0x4afe0, 0x4b00f),
        ('split screen stub', 0x4b010, 0x4b035),
        ('device stub', 0x4b040, 0x4b146),
        ('DGROUP', 0x4b150, 0x541bc),
        ('stack pad', 0x541bc, 0x541c0),
        ('stack', 0x541c0, 0x54240),
    ])
    count = compare(image, linked, ranges)
    # Every MZ relocation must fall in a checked region.
    checked = sum(any(first <= image.header + r < last for _, first, last in ranges)
                  for r in image.relocs)
    if count != checked or count != len(image.relocs):
        raise ValueError('MZ relocation coverage differs')
    check_relocation_order(image, linked)
    for name, first, last in ranges:
        print(f'{name:10} {first:05x}..{last-1:05x}  {last-first:4} bytes exact')
    for index in (*UNITS, 42, *OVRINFO_PARTS, 83, *DGROUP_PARTS, 93):
        size, records = check_segment(image, linked, index)
        paragraph = image.segments[index].paragraph
        name = f' {GROUP_PARTS[index][0]}' if index in GROUP_PARTS else ''
        print(f'Segment {paragraph:04X}{name}: {size} bytes and {records} ordered relocation records exact')
    for index, overlay in OVERLAYS.items():
        size, fixups, padding = check_overlay(image, linked, index)
        generated = 0
        for obj in overlay_objects(overlay):
            code, = [d for name, _, d, _, _ in segments(work / f'{obj}.OBJ')
                     if name == f'{overlay}_TEXT']
            generated += len(code)
        if generated != size:
            raise ValueError(f'{overlay} generated {generated} bytes, expected {size}')
        paragraph = image.segments[index].paragraph
        print(f'Overlay {paragraph:04X}: {size} bytes, {fixups} ordered fixups and {padding} padding bytes exact')
        total += size
    print(f'{total} code segment bytes, {count} ordered MZ relocation records verified')
    # Also cover the MZ header, FBOV header and all inter-segment padding.
    if linked != image.data:
        offset = next((i for i, (a, b) in enumerate(zip(linked, image.data)) if a != b),
                      min(len(linked), len(image.data)))
        raise ValueError(f'TIM2.EXE differs at file offset {offset:#x}')
    print(f'TIM2.EXE matches all {len(linked):,} bytes of the installed executable')


def verify_build(work, reference=None):
    if reference is None:
        # Modified builds can change segment sizes and overlay offsets.
        fbov_directory((work / 'TIM2.EXE').read_bytes())
        return
    image = Image(reference)
    check_layout(image)
    check(work, image)
    print(f'TIM2.EXE verified SHA-256 {SHA256}')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--dosbox', default=os.getenv('DOSBOX_X', 'dosbox-x'),
                        help='DOSBox-X executable (default: DOSBOX_X or dosbox-x on PATH)')
    parser.add_argument('--tasm', type=Path, default=os.getenv('TASM', ROOT / 'build' / 'TASM.EXE'),
                        help='DOS Turbo Assembler (default: TASM or build/TASM.EXE)')
    parser.add_argument('--verify', nargs='?', type=Path, const=TARGET, metavar='EXE',
                        help='require a byte-identical match to the original (default: game/TIM2.EXE)')
    args = parser.parse_args()
    if args.verify is not None and not args.verify.is_file():
        parser.error(f'Missing reference {args.verify}. Omit --verify to build without it.')
    emulator = shutil.which(args.dosbox)
    if not emulator:
        parser.error('Set DOSBOX_X or supply --dosbox /path/to/dosbox-x')
    if not args.tasm.is_file():
        parser.error('Set TASM or supply --tasm /path/to/TASM.EXE for the assembly modules')
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        prepare(work, args.tasm)
        emulator = str(Path(emulator).resolve())
        run_batch(work, emulator)
        if (work / 'READY.TXT').exists():
            link(work, emulator)
        for log in sorted(work.glob('*.LOG')):
            text = log.read_text(encoding='cp437').strip()
            if log.stem in ('MAIN', 'LINK') or 'Warning' in text or 'Error' in text:
                print(text)
        if not (work / 'TIM2.EXE').exists():
            raise SystemExit('Compile or link failed')
        try:
            verify_build(work, args.verify)
        except ValueError as error:
            raise SystemExit(f'Build check failed: {error}') from error
        output = ROOT / 'build'
        output.mkdir(exist_ok=True)
        for name in ['TIM2.EXE', 'TIM2.MAP']:
            shutil.copyfile(work / name, output / name)
        print('Built build/TIM2.EXE and build/TIM2.MAP')


if __name__ == '__main__':
    main()
