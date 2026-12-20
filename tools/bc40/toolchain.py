"""Extract Borland DOS tools from the supplied disks and run an isolated batch build."""
import os
from pathlib import Path
import subprocess

if __package__:
    from .runtime import word
else:
    from runtime import word

DISKS = Path(__file__).resolve().parents[2] / 'Borland C++ 4.0'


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


def install_compiler(work):
    extract(work, 15, 'CMD16', 'BCC.EXE TLINK.EXE')
    extract(work, 19, 'DPMI', 'RTM.EXE DPMI16BI.OVL')


def run_batch(work, emulator):
    env = dict(os.environ, SDL_VIDEODRIVER='dummy', SDL_AUDIODRIVER='dummy')
    result = subprocess.run([emulator, '-silent', '-nogui', '-nomenu', '-fastlaunch',
                    '-defaultconf', '-set', 'cpu cycles=40000', '-set', 'mixer nosound=true',
                    '-c', 'mount c .', '-c', 'c:', '-c', 'build.bat', '-c', 'exit'],
                   cwd=work, env=env, timeout=180, stderr=subprocess.PIPE)
    if result.returncode:
        raise RuntimeError(result.stderr.decode(errors='replace')[-1600:])
