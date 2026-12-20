"""Check TIM2 against the 15 Feb 1994 Borland C++ 4.0 disks. No installation needed."""
import argparse
from pathlib import Path
import re
import tempfile

if __package__:
    from .runtime import library_matches, startup, word
    from .toolchain import extract, install_compiler, run_batch
else:
    from runtime import library_matches, startup, word
    from toolchain import extract, install_compiler, run_batch

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
GAME = (ROOT / 'game/TIM2.EXE').read_bytes()


def compile_probes(work, emulator):
    install_compiler(work)
    for name in ['BUILD.BAT', 'DRIVER.C', 'MATCH.C']:
        text = (HERE / name).read_text().replace('\n', '\r\n')
        (work / name).write_bytes(text.encode('ascii'))
    run_batch(work, emulator)
    for log in sorted(work.glob('*.LOG')):
        print(log.read_text(encoding='cp437').strip())
    for name in ('CPROBE', 'CPPPROBE'):
        exe = (work / (name + '.EXE')).read_bytes()
        linkmap = (work / (name + '.MAP')).read_text(encoding='cp437')
        segment = re.search(r'([\dA-F]+)H\s+[\dA-F]+H\s+([\dA-F]+)H\s+MATCH_TEXT\s+CODE',
                            linkmap, re.I)
        if not segment:
            raise ValueError(linkmap[:1300])
        base = 16 * word(exe, 8) + int(segment[1], 16)
        size = int(segment[2], 16)
        print(name, 'MATCH_TEXT', size, 'bytes')
        assert size == 146
        for address, length in [(0x25c36, 63), (0x2dc9b, 24), (0x33ac7, 24), (0x2b49e, 35)]:
            actual = exe[base:base+length]
            expected = GAME[address:address+length]
            diff = [(i, a, b) for i, (a, b) in enumerate(zip(actual, expected)) if a != b]
            print(f'  {address:#07x}  {length} bytes', diff or 'exact')
            if actual != expected:
                raise ValueError('Probe failed to match')
            base += length


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--dosbox', help='path to DOSBox-X for live C and C++ checks')
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        extract(work, 18, 'MLIB', 'C0M.OBJ CM.LIB')
        extract(work, 20, 'XLIB16', 'OVERLAY.LIB')
        startup(work / 'C0M.OBJ', GAME)
        for lib, count in [('CM.LIB', 128), ('OVERLAY.LIB', 5)]:
            if library_matches(work / lib, GAME) != count:
                raise ValueError(f'Unexpected match count for {lib}')
        if args.dosbox:
            compile_probes(work, str(Path(args.dosbox).resolve()))


if __name__ == '__main__':
    main()
