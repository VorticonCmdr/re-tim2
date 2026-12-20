# The Incredible Machine 2 — DOS reconstruction

The target is the installed `game/TIM2.EXE`, 457,168 bytes, SHA-256
`028237bc6cd24026b9ea61c08b451992fce30ee82e157ecf90be4ed02bf5a071`.
The copy on the local CD differs in 35 bytes at file offsets
`0x42F73..0x42F95`. Keep the installed version as the reference.

## Build and check

Use Python 3, bsdtar with LHa support, DOSBox-X and the February 15, 1994
Borland C++ 4.0 images in `Borland C++ 4.0/DiskNN.img`. The disks and game
stay local. Set `DOSBOX_X` to the emulator executable if `dosbox-x` is
outside PATH.

```sh
python3 -B tools/rebuild.py
python3 -B tools/test_rebuild.py
python3 -B tools/tim2.py --segments
python3 -B tools/tim2.py --calls
```

The build mounts a temporary directory, compiles with BCC 4.00
`-c -mm -2 -O -G -Z`, and links with TLINK 6.00. The verifier compares
the resulting code and data against the target at load-relative offsets,
accounting for MZ header size. It also checks object lengths and the
locations of DOS relocation words. A mismatch fails the build.

**Do not run build/PARTIAL.EXE.** This is a comparison artifact with empty
reservations for missing code and data. Its companion PARTIAL.MAP lists
both recovered symbols and unresolved routines represented by address
labels. The build reads the target for layout and comparison only. It
does not fill gaps with original code or patch the linked bytes.

## Verified regions

Offsets below are inclusive file offsets in the installed executable.

| Source | File range | Functions | Exact bytes |
| --- | --- | ---: | ---: |
| src/main.c | 19766–1980E | 1 | 169 |
| src/startup.c | 19BE5–1A00A | 7 | 1,062 |
| src/table.c | 1A4DA–1A538 | 4 | 95 |
| src/parts.c | 1A539–1AA21 | 11 | 1,257 |
| src/strings.c | 39B2A–39EB4 | 11 | 907 |
| **Game code** | | **34** | **3,490** |
| src/startup.c literals | 4B52C–4B5A4 | | 121 |
| Borland C0M.OBJ code | 05400–056A2 | | 675 |

All 70 relocation sites in the partial link match. The Borland startup
data still has a one-byte copyright year difference at 0x4B185. See the
[compiler probes](tools/bc40/README.md) for the separate runtime library
comparisons. Those masked matches are excluded from the totals above.

Names and types are inferred. For example, the part free list uses
186-byte records, and the table at DS:04BA indexes 72-byte descriptors.
The size checks in parts.c enforce both layouts. The code intentionally
preserves the original compiler's behavior, including legacy file handling
and a calibration loop that reads uninitialized stack bytes. This source
is for the 16-bit Borland target.

## Address map and next work

The resident image starts at 0x5400. C0M calls 1436:0006 at 0x5547.
The FBOV directory at 0x54240 points to 94 segment records at 0x4A310.
The mapper parses 34 overlays, 311 stub entries and 3,070 overlay fixups.
The calls listing shows candidates with a relocated far-call operand.
It omits near calls and indirect dispatch.

Segment 1436 has two remaining gaps, using exclusive ends here.

- 0x1980F–0x19BE5 contains initialization and cleanup.
- 0x1A00B–0x1A4DA contains the game loop and related routines.

To extend the partial link, add a C module to src/ and its file interval
to UNITS in tools/layout.py. Remove any superseded CODE labels. The
generator emits OMF reservations and public addresses for the remaining
gaps. Fragments sharing a code segment are compiled under a common DOS
source filename. Place any new initialized data in DGROUP order and add
its range to the verifier. Check the first differing byte before changing
compiler options or introducing a new reservation.
