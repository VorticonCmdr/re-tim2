"""Check TIM2 against the 15 Feb 1994 Borland C++ 4.0 disks. No installation needed."""
import argparse
import os
from pathlib import Path
import re
import subprocess
import tempfile

from runtime import library_matches, startup, word

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
GAME = (ROOT / 'game/TIM2.EXE').read_bytes()
DISKS = ROOT / 'Borland C++ 4.0'


def archive(number, name):
    """Read one root file from these standard 1.44 MB FAT12 floppies."""
    disk = (DISKS / f'Disk{number:02}.img').read_bytes()
    assert len(disk) == 1474560 and word(disk, 11) == 512 and disk[13] == 1
    for i in range(19 * 512, 33 * 512, 32):
        if disk[i:i+11] != f'{name:<8}PAK'.encode():
            continue
        size = int.from_bytes(disk[i+28:i+32], 'little')
        cluster = word(disk, i + 26)
        data = bytearray()
        while len(data) < size:
            assert 2 <= cluster < 2849
            start = (31 + cluster) * 512
            data.extend(disk[start:start+512])
            pair = word(disk, 512 + 3 * cluster // 2)
            cluster = (pair >> (4 * (cluster % 2))) & 0xfff
        return data[:size]
    raise ValueError(f'{name}.PAK missing on disk {number}')


def extract(work, number, name, files):
    pak = archive(number, name)
    for filename in files.split():
        result = subprocess.run(['bsdtar', '-xOf', '-', filename], input=pak,
                                stdout=subprocess.PIPE, check=True)
        (work / filename).write_bytes(result.stdout)


def compile_probes(work, emulator):
    extract(work, 15, 'CMD16', 'BCC.EXE TLINK.EXE')
    extract(work, 19, 'DPMI', 'RTM.EXE DPMI16BI.OVL')
    for name in ['BUILD.BAT', 'DRIVER.C', 'MATCH.C']:
        text = (HERE / name).read_text().replace('\n', '\r\n')
        (work / name).write_bytes(text.encode('ascii'))
    env = dict(os.environ, SDL_VIDEODRIVER='dummy', SDL_AUDIODRIVER='dummy')
    subprocess.run([emulator, '-silent', '-nogui', '-nomenu', '-fastlaunch',
                    '-defaultconf', '-set', 'cpu cycles=40000', '-set', 'mixer nosound=true',
                    '-c', 'mount c .', '-c', 'c:', '-c', 'build.bat', '-c', 'exit'],
                   cwd=work, env=env, check=True, timeout=60, stderr=subprocess.PIPE)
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
