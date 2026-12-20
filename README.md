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
| src/init.c | 1980F–19BE4 | 2 | 982 |
| src/startup.c | 19BE5–1A00A | 7 | 1,062 |
| src/loop.c | 1A00B–1A43D | 3 | 1,075 |
| src/table.c | 1A43E–1A538 | 5 | 251 |
| src/parts.c | 1A539–1AA21 | 11 | 1,257 |
| src/strings.c | 39B2A–39EB4 | 11 | 907 |
| **Game code** | | **40** | **5,703** |
| src/init.c and src/startup.c literals | 4B4A4–4B5A4 | | 257 |
| Borland C0M.OBJ code | 05400–056A2 | | 675 |

All 190 relocation sites in the partial link match. The Borland startup
data still has a one-byte copyright year difference at 0x4B185. See the
[compiler probes](tools/bc40/README.md) for the separate runtime library
comparisons. Those masked matches are excluded from the totals above.

Names and types are inferred. For example, the part free list uses
186-byte records, and the table at DS:04BA indexes 72-byte descriptors.
The size checks in parts.h enforce both layouts. The code intentionally
preserves the original compiler's behavior, including legacy file handling
and a calibration loop that reads uninitialized stack bytes. This source
is for the 16-bit Borland target.

## Address map and next work

The resident image starts at 0x5400. C0M calls 1436:0006 at 0x5547.
The FBOV directory at 0x54240 points to 94 segment records at 0x4A310.
The mapper parses 34 overlays, 311 stub entries and 3,070 overlay fixups.
The calls listing shows candidates with a relocated far-call operand.
It omits near calls and indirect dispatch.

### Segment 1436 is complete

The FBOV record at index 8 spans 1436:0006 through 1436:12C1 inclusive.
All 29 functions match across 4,796 consecutive bytes, with SHA-256
`1c5accea3dda5f8d44e86e952246b43724cdde0ea22ff12d9ab54eebdb595c40`.
The first six bytes of the paragraph belong to the preceding segment.

| Entry | Routine | File offset | Bytes |
| --- | --- | --- | ---: |
| 1436:00AF | init_game | 1980F | 811 |
| 1436:03DA | cleanup_game | 19B3A | 171 |
| 1436:08AB | setup_playfield | 1A00B | 206 |
| 1436:0979 | game_loop | 1A0D9 | 569 |
| 1436:0BB2 | update_turn | 1A312 | 300 |
| 1436:0CDE | reset_level | 1A43E | 156 |

The four object files MAIN, LOOP, TABLE and PARTS reproduce the original
ordering and encoding of all 182 MZ relocation entries for this segment.
SOURCES in tools/layout.py groups main.c, init.c and startup.c into MAIN.
Compiling those files separately produced identical instructions but
changed the relocation order. The chosen grouping is inferred.

Some external calls still use their overlay or routine offsets as names.
The original loop keeps the playfield transition flag in SI and does
not initialize it in the prologue. The C reconstruction preserves that
behavior. Its first read depends on the path through the event loop.

### Extending the build

To extend the partial link, add a C module to src/ and its file interval
to UNITS in tools/layout.py. Remove any superseded CODE labels. The
generator emits OMF reservations and public addresses for the remaining
gaps. Fragments sharing a code segment are compiled under a common DOS
source filename. Place any new initialized data in DGROUP order and add
its range to the verifier. Check the first differing byte before changing
compiler options or introducing a new reservation.
