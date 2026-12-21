# The Incredible Machine 2 — DOS reconstruction

The unmodified Borland C++ 4.0 rebuild matches all 457,168 bytes of the installed
`game/TIM2.EXE`. Both files have SHA-256
`028237bc6cd24026b9ea61c08b451992fce30ee82e157ecf90be4ed02bf5a071`.
The copy on the local CD differs in 35 bytes at file offsets
`0x42F73..0x42F95`. Keep the installed version as the reference.

## Asset viewer

Run `npm ci`, `rustup target add wasm32-unknown-unknown`, and `cargo fetch --locked`
once. Install the version of `wasm-bindgen-cli` in `Cargo.lock` (currently
`cargo install wasm-bindgen-cli --version 0.2.130 --locked`) if it is not
already on PATH or in the wasm-pack cache. Run `npm run dev` and open
[viewer.html](http://localhost:5173/viewer.html) on the port Vite prints.
The development server builds the viewer module automatically. For a production
build use `npm run build` followed by `npm run preview`.

Keep the original `RESOURCE.MAP`, `RESOURCE.001`, language DAT files,
`TIM2.EXE`, and `TIM2.SX` in `game/`. The CD browser reads sectors from
`game/cd/tim2.bin` using `game/cd/tim2.cue` and HTTP range requests.
No extraction step is needed. The installed archives work without the CD.
Select **Base archive** to inspect resources before the language overrides.

- Search with **/**, navigate with the arrow keys, and press **?** for shortcuts.
  The selected asset has a linkable URL. Favorites stay in the local browser.
- Open **Source** to see byte offsets and download records, PNGs or WAVs.
  The graphics inspector supports palettes, animation tags and individual frames.
- Click a piece in a puzzle to open its part record. **Simulation** runs the
  current Rust port, whose behavior can still differ from the DOS executable.
  **Mechanics** shows part properties, selectable collision outlines and DOS
  handler addresses. Outlines and animation frames can be inspected independently.
- **CD music** uses the original recordings. **Scores** uses a software
  instrument to preview the original note sequences, without emulating the DOS
  sound hardware. **Replays** shows recorded input paths and events. Miscellaneous
  binaries such as drivers are available as hex previews and original downloads.

Run `npm run test:viewer` with the full installation and disc present to check
the four languages, base archive, frame decoders, simulation, and audio banks.

## Build and check

Use Python 3, bsdtar with LHa support, DOSBox-X and the February 15, 1994
Borland C++ 4.0 images in `Borland C++ 4.0/DiskNN.img`. The planar bitmap
and VQT frame decoders, EMS, VGA, MSCDEX and audio drivers, and motion and dialog
overlays need DOS Turbo Assembler, tested with version 3.1. Set `TASM` to its executable,
pass `--tasm /path/to/TASM.EXE`,
or place a copy or symlink at `build/TASM.EXE`. The tools, disks and game
stay local.
Set `DOSBOX_X` to the emulator executable if `dosbox-x` is outside PATH.

Use the default build for modified sources. It works without `game/` and
allows the executable's size, layout and SHA-256 to change. It generates
the link order and segment classes from [layout.py](tools/layout.py) and
checks the FBOV trailer and directory bounds before writing
`build/TIM2.EXE` and `build/TIM2.MAP`.

```sh
python3 -B tools/rebuild.py
python3 -B tools/test_rebuild.py StandaloneBuildTests
```

Use `--verify` to require a byte-identical rebuild. It checks the SHA-256
of `game/TIM2.EXE` against the known original and compares the freshly
linked result with it. A mismatch leaves the previous build outputs in
place. Use `--verify /path/to/TIM2.EXE` to supply the same reference
elsewhere. The full regression suite and address listings below assume
unmodified sources and the installed copy in `game/`.

```sh
python3 -B tools/rebuild.py --verify
python3 -B tools/test_rebuild.py
python3 -B tools/tim2.py --segments
python3 -B tools/tim2.py --calls
```

The build mounts a temporary directory and uses BCC 4.00 with
`-c -mm -2 -O -G -Z` and TLINK 6.00. The C modules in 3AD7 and 3C60
use 8086 code generation. The C overlays in 4532, 4536, 453A, 4541,
4546, 454E, 4552, 4555, 4559, 455D, 4563, 4568, 456B, 4570, 4579, 4581,
4584, 458F, 4592, 4597, 45A0, 45A3, 45A6, 45AA, 45AD, 45B1, 45B4, 45B7,
45BB, 45BE, 45C1 and 45C4 add `-Y` for overlay callbacks.
The parts bin, file dialog, music box, hint editor, player progress,
level and sign-in modules also use `-a1` for byte alignment.
The tables in 211B and far data in
422B, 4340, 4441, 4449, 444A, 448B, 448C, 44D4 and 44D6 use additional
compiler options described below. The build extracts 144 medium-model runtime
objects from `CM.LIB` on disk 18 and the resident overlay manager from
`OVERLAY.LIB` on disk 20. TASM assembles the medium-model startup code
and data from `C0.ASM` and `RULES.ASI` on disk 21.
TLINK writes `tim.exe` using the DOS guest date
November 8, 1994 to reproduce the embedded name and date. The batch file
renames the output to TIM2.EXE inside the temporary directory.

The optional comparison checks object lengths, all 28 nonempty resident code segments,
nine far data segments, overlay information and DGROUP. For all 34 overlays
it checks the resident stubs, separate code, ordered fixups and padding.
It then compares the complete executable, including both headers and all
alignment bytes. No original code is copied into the build and no linked
bytes are patched.

## Verified regions

Offsets below are inclusive file offsets in the installed executable.

| Source | File range | Functions | Exact bytes |
| --- | --- | ---: | ---: |
| src/resfile.c | 056A3–06754 | 36 | 4,274 |
| src/audioapi.asm including alignment | 06755–067BB | 10 | 103 |
| src/language.c | 0F5F6–0FC30 | 4 | 1,595 |
| src/cdaudio.c | 0FC31–0FF24 | 8 | 756 |
| src/mscdex.asm | 0FF25–101D5 | 10 | 689 |
| [src/video](src/video) driver and stream routines | 101D6–185D3 | 185 | 33,790 |
| [src/memory.c](src/memory.c) | 185D4–18983 | 4 | 944 |
| [src/resmgr.c](src/resmgr.c) | 18984–19669 | 17 | 3,302 |
| src/toggle.c | 1966A–19765 | 2 | 252 |
| src/main.c | 19766–1980E | 1 | 169 |
| src/init.c | 1980F–19BE4 | 2 | 982 |
| src/startup.c | 19BE5–1A00A | 7 | 1,062 |
| src/loop.c | 1A00B–1A43D | 3 | 1,075 |
| src/table.c | 1A43E–1A538 | 5 | 251 |
| src/parts.c | 1A539–1AA21 | 11 | 1,257 |
| INPUT | 1AA22–1B31A | 14 | 2,297 |
| LINKS | 1B31B–1CABC | 21 | 6,050 |
| RENDER | 1CABD–1E097 | 19 | 5,595 |
| INTERACT | 1E098–1F66E | 19 | 5,591 |
| src/widget.c | 1F66F–1F716 | 1 | 168 |
| MANAGE | 1F717–24563 | 64 | 20,045 |
| src/defaults.c | 24564–2464B | 6 | 232 |
| SEARCH | 2464C–24ED5 | 8 | 2,186 |
| src/textfx.c | 24ED6–24FCB | 3 | 246 |
| SOUND | 24FCC–25C74 | 16 | 3,241 |
| src/sndmem.c | 25C75–26175 | 4 | 1,281 |
| src/geometry.c | 26176–265B8 | 5 | 1,091 |
| tools/trigtab.py (generated C arrays) | 265BA–279BB | 0 | 5,122 |
| src/trig.c | 279BC–27AE3 | 5 | 296 |
| src/goalbar.c | 27AE4–2844F | 9 | 2,412 |
| src/head2hed.c | 28450–28942 | 5 | 1,267 |
| src/behavior/ | 28943–34D10 | 290 | 50,126 |
| src/bitmap.c | 34D12–35539 | 9 | 2,088 |
| src/bmpcache.c | 3553A–358D7 | 6 | 926 |
| src/bmpexp.c | 358D8–35A39 | 2 | 354 |
| src/planar.asm and pixel mask | 35A3A–35BCC | 1 | 403 |
| src/bmptile.c | 35BCD–35C64 | 1 | 152 |
| src/ems.c | 35C70–35DF5 | 6 | 390 |
| src/emsdrv.asm and alignment | 35DF6–3615F | 11 | 874 |
| src/emsheap.asm | 36160–363CB | 11 | 620 |
| src/shade.c | 363CC–36557 | 1 | 396 |
| MOUSE | 36558–37B24 | 21 | 5,581 |
| src/vgapixel.asm | 37B25–37D96 | 4 | 626 |
| src/ilbm.c | 37D97–38231 | 8 | 1,179 |
| src/split.c and mode table | 38232–3845A | 1 | 553 |
| src/crtc.asm | 3845B–384D0 | 2 | 118 |
| src/snapshot.c | 384D1–38735 | 1 | 613 |
| src/border.c | 38736–38AB6 | 1 | 897 |
| src/chunk.c | 38AB7–38CB5 | 2 | 511 |
| src/config.c and switch tables | 38CB6–38F47 | 1 | 658 |
| src/binio.c | 38F48–39115 | 14 | 462 |
| src/strtab.c | 39116–39969 | 12 | 2,132 |
| src/font.c | 3996A–39B29 | 5 | 448 |
| src/strings.c | 39B2A–39EB4 | 11 | 907 |
| src/stredit.c | 39EB5–3A05C | 6 | 424 |
| src/textlay.c | 3A05D–3ADEB | 9 | 3,471 |
| src/style.c | 3ADEC–3B046 | 3 | 603 |
| src/textdraw.c | 3B047–3B232 | 6 | 492 |
| src/anim.c | 3B233–3B6CC | 7 | 1,178 |
| src/animdraw.c and switch table | 3B6CD–3B8FF | 1 | 563 |
| src/animread.c | 3B900–3BE06 | 2 | 1,287 |
| src/tags.c | 3BE07–3C944 | 13 | 2,878 |
| src/widgets.c | 3C945–3D3EB | 12 | 2,727 |
| src/actions.c | 3D3EC–3D842 | 6 | 1,111 |
| src/random.c | 3D843–3D8EA | 2 | 168 |
| src/replay.c | 3D8EB–3DAD3 | 2 | 489 |
| src/record.c | 3DAD4–3DCF0 | 2 | 541 |
| src/stream.c | 3DCF1–3E242 | 10 | 1,362 |
| src/keymap.c | 3E243–3E489 | 3 | 583 |
| src/iface.c | 3E48A–3EBA0 | 5 | 1,815 |
| src/buttons.c | 3EBA1–3EDD7 | 5 | 567 |
| src/editbox.c and switch table | 3EDD8–3FA7A | 6 | 3,235 |
| src/movewin.c | 3FA7B–3FB0E | 1 | 148 |
| src/adjust.c | 3FB0F–3FBFD | 1 | 239 |
| src/chdir.c | 3FBFE–3FC69 | 1 | 108 |
| src/filelist.c | 3FC6A–40043 | 2 | 986 |
| src/getdir.c | 40044–40082 | 1 | 63 |
| src/remove.c | 40083–400BA | 1 | 56 |
| src/rename.c | 400BB–40111 | 1 | 87 |
| src/drive.c | 40112–4017E | 1 | 109 |
| src/vqt.c | 4017F–404BF | 8 | 833 |
| src/vqtleaf.c | 404C0–40704 | 1 | 581 |
| src/vqtdraw.c | 40705–407DD | 1 | 217 |
| src/frload.c | 407DE–40C6D | 6 | 1,168 |
| src/vqtfile.c | 40C6E–40EB5 | 2 | 584 |
| src/vqtexp.c | 40EB6–411CD | 1 | 792 |
| src/vqtfast.asm | 411CE–41A06 | 6 | 2,105 |
| src/seq.asm | 41A08–43E02 | 69 | 9,211 |
| src/patch.c | 43E03–43ED7 | 1 | 213 |
| src/drivers.c | 43ED8–4402F | 1 | 344 |
| src/voices.c | 44030–441AB | 4 | 380 |
| src/drvchunk.c | 441AC–4423F | 1 | 148 |
| src/voice.c | 44240–4430D | 3 | 206 |
| src/score.c | 4430E–44895 | 6 | 1,416 |
| src/sndblock.c | 44896–44955 | 1 | 192 |
| src/drvfx.c | 44956–44BA7 | 6 | 594 |
| src/dac.asm | 44BA8–44C15 | 3 | 110 |
| src/drvfree.c | 44C16–44CE2 | 3 | 205 |
| src/release.c | 44CE3–44E20 | 1 | 318 |
| src/drvstop.c | 44E21–44FC2 | 1 | 418 |
| src/drvlevel.c | 44FC3–45086 | 3 | 196 |
| src/drvload.c | 45087–4534A | 1 | 708 |
| src/drvplay.c | 4534B–4561F | 2 | 725 |
| src/drvstart.c | 45620–456DB | 1 | 188 |
| src/drvend.c | 456DC–45785 | 1 | 170 |
| src/sndentry.c | 45786–4596E | 1 | 489 |
| src/resize.asm | 4596F–459A0 | 1 | 50 |
| src/motion.asm (overlay 49) | 54250–56AF1 | 29 | 10,402 |
| src/dialog.asm (overlay 50) | 56C20–587CC | 18 | 7,085 |
| src/tooltip.c (overlay 51) | 58910–59170 | 6 | 2,145 |
| src/menu.c (overlay 52) | 591E0–59891 | 5 | 1,714 |
| src/partbin.c (overlay 53) | 59970–5ABE3 | 13 | 4,724 |
| src/panel.c (overlay 54) | 5AD20–5B6A0 | 7 | 2,433 |
| src/dosreq.c (overlay 55) | 5B790–5D7D6 | 17 | 8,263 |
| src/musicbox.c (overlay 56) | 5DA70–5E13C | 5 | 1,741 |
| src/solved.c (overlay 57) | 5E1D0–5E324 | 2 | 341 |
| src/gravity.c (overlay 58) | 5E350–5E7DA | 4 | 1,163 |
| src/info.c (overlay 59) | 5E830–5EBF4 | 4 | 965 |
| src/help.c (overlay 60) | 5EC50–5FED6 | 12 | 4,743 |
| src/progpart.c (overlay 61) | 60060–61067 | 7 | 4,104 |
| src/htlock.c (overlay 62) | 61150–6126B | 2 | 284 |
| src/profesor.c (overlay 63) | 61290–61CEC | 9 | 2,653 |
| src/solve.c (overlay 64) | 61DB0–646D7 | 23 | 10,536 |
| src/hintbox.c (overlay 65) | 649E0–66018 | 19 | 5,689 |
| src/capture.c (overlay 66) | 661E0–66200 | 1 | 33 |
| src/progress.c (overlay 67) | 66210–670AE | 26 | 3,743 |
| src/partload.c (overlay 68) | 67260–677F8 | 3 | 1,433 |
| src/level.c (overlay 69) | 67850–68C22 | 17 | 5,075 |
| src/tools.c (overlay 70) | 68D80–6ACAC | 22 | 7,981 |
| src/intro.c (overlay 71) | 6AE20–6B313 | 2 | 1,268 |
| src/backdrop.c (overlay 72) | 6B3B0–6B5AF | 3 | 512 |
| src/signin.c (overlay 73) | 6B5C0–6BF88 | 6 | 2,505 |
| src/loadsave.c (overlay 74) | 6C070–6C13F | 2 | 208 |
| src/tour.c (overlay 75) | 6C150–6C403 | 4 | 692 |
| src/userpref.c (overlay 76) | 6C450–6C7BB | 3 | 876 |
| src/sysres.c (overlay 77) | 6C820–6C9AC | 1 | 397 |
| src/credits.c (overlay 78) | 6C9D0–6CE10 | 5 | 1,089 |
| src/binsolve.c (overlay 79) | 6CE60–6CF79 | 2 | 282 |
| src/puzzdisp.c (overlay 80) | 6CFA0–6D1F0 | 3 | 593 |
| src/splitvga.c (overlay 81) | 6D230–6D2A1 | 1 | 114 |
| src/rolling.c (overlay 82) | 6D2B0–6D6C3 | 9 | 1,044 |
| src/rectvert.c (overlay 82) | 6D6C4–6D8BF | 3 | 508 |
| src/walls.c (overlay 82) | 6D8C0–6DA2D | 4 | 366 |
| src/anchors.c (overlay 82) | 6DA2E–6DABE | 3 | 145 |
| src/pipes.c (overlay 82) | 6DABF–6E20B | 5 | 1,869 |
| src/ignite.c (overlay 82) | 6E20C–6E334 | 1 | 297 |
| src/gears.c (overlay 82) | 6E335–6E9AD | 9 | 1,657 |
| src/lasers.c (overlay 82) | 6E9AE–6F921 | 16 | 3,956 |
| **Game code segments, including tables** | | **1,502** | **332,114** |
| Borland C0.ASM code | 05400–056A2 | | 675 |
| OVERLAY.LIB resident manager | 459A2–46BF4 | | 4,691 |
| OVERLAY.LIB error handler and far return | 067BC–067F0 | | 53 |
| CM.LIB C++ string runtime | 46BF5–476A1 | 19 | 2,733 |
| CM.LIB resident runtime | 067F1–0F5F5 | | 36,357 |
| **Code segments including overlay and Borland runtimes** | | | **376,623** |
| src/cursors.c | 476B0–4777F | | 208 |
| src/classes.c | 47780–477EF | | 112 |
| src/fxstyle.c | 477F0–4782F | | 64 |
| src/ovstate.c | 47830–487F7 | | 4,040 |
| src/bmpstate.c | 48800–4980F | | 4,112 |
| src/mstate.c | 49810–4988E | | 127 |
| src/chstate.c | 49890–4989D | | 14 |
| src/tstate.c | 498A0–49C8F | | 1,008 |
| src/defstyle.c | 49C90–49CAB | | 28 |
| src/animsize.c | 49CB0–49CBD | | 14 |
| src/estate.c | 49CC0–4A133 | | 1,140 |
| src/edstate.c | 4A140–4A159 | | 26 |
| src/fstate.c | 4A160–4A163 | | 4 |
| Overlay state, FBOV segment table, name and date | 4A170–4A60F | | 1,184 |
| Overlay 49 resident stub and entry table | 4A610–4A69D | | 142 |
| Overlay 49 ordered fixups | 56AF2–56BEB | | 250 |
| Overlay 49 alignment padding | 56BEC–56C1F | | 52 |
| Overlay 50 resident stub and entry table | 4A6A0–4A719 | | 122 |
| Overlay 50 ordered fixups | 587CD–58904 | | 312 |
| Overlay 50 alignment padding | 58905–5890F | | 11 |
| Overlay 51 resident stub and entry table | 4A720–4A75D | | 62 |
| Overlay 51 ordered fixups | 59171–591D0 | | 96 |
| Overlay 51 alignment padding | 591D1–591DF | | 15 |
| Overlay 52 resident stub and entry table | 4A760–4A798 | | 57 |
| Overlay 52 ordered fixups | 59892–59967 | | 214 |
| Overlay 52 alignment padding | 59968–5996F | | 8 |
| Overlay 53 resident stub and entry table | 4A7A0–4A800 | | 97 |
| Overlay 53 ordered fixups | 5ABE4–5ACFF | | 284 |
| Overlay 53 alignment padding | 5AD00–5AD1F | | 32 |
| Overlay 54 resident stub and entry table | 4A810–4A852 | | 67 |
| Overlay 54 ordered fixups | 5B6A1–5B780 | | 224 |
| Overlay 54 alignment padding | 5B781–5B78F | | 15 |
| Overlay 55 resident stub and entry table | 4A860–4A8D4 | | 117 |
| Overlay 55 ordered fixups | 5D7D7–5DA28 | | 594 |
| Overlay 55 alignment padding | 5DA29–5DA6F | | 71 |
| Overlay 56 resident stub and entry table | 4A8E0–4A918 | | 57 |
| Overlay 56 ordered fixups | 5E13D–5E1C6 | | 138 |
| Overlay 56 alignment padding | 5E1C7–5E1CF | | 9 |
| Overlay 57 resident stub and entry table | 4A920–4A949 | | 42 |
| Overlay 57 ordered fixups | 5E325–5E33E | | 26 |
| Overlay 57 alignment padding | 5E33F–5E34F | | 17 |
| Overlay 58 resident stub and entry table | 4A950–4A983 | | 52 |
| Overlay 58 ordered fixups | 5E7DB–5E82A | | 80 |
| Overlay 58 alignment padding | 5E82B–5E82F | | 5 |
| Overlay 59 resident stub and entry table | 4A990–4A9C3 | | 52 |
| Overlay 59 ordered fixups | 5EBF5–5EC46 | | 82 |
| Overlay 59 alignment padding | 5EC47–5EC4F | | 9 |
| Overlay 60 resident stub and entry table | 4A9D0–4AA2B | | 92 |
| Overlay 60 ordered fixups | 5FED7–6003E | | 360 |
| Overlay 60 alignment padding | 6003F–6005F | | 33 |
| Overlay 61 resident stub and entry table | 4AA30–4AA72 | | 67 |
| Overlay 61 ordered fixups | 61068–6112F | | 200 |
| Overlay 61 alignment padding | 61130–6114F | | 32 |
| Overlay 62 resident stub and entry table | 4AA80–4AAA9 | | 42 |
| Overlay 62 ordered fixups | 6126C–6128B | | 32 |
| Overlay 62 alignment padding | 6128C–6128F | | 4 |
| Overlay 63 resident stub and entry table | 4AAB0–4AAFC | | 77 |
| Overlay 63 ordered fixups | 61CED–61D96 | | 170 |
| Overlay 63 alignment padding | 61D97–61DAF | | 25 |
| Overlay 64 resident stub and entry table | 4AB00–4AB8D | | 142 |
| Overlay 64 ordered fixups | 646D8–6495D | | 646 |
| Overlay 64 alignment padding | 6495E–649DF | | 130 |
| Overlay 65 resident stub and entry table | 4AB90–4AC04 | | 117 |
| Overlay 65 ordered fixups | 66019–661BA | | 418 |
| Overlay 65 alignment padding | 661BB–661DF | | 37 |
| Overlay 66 resident stub and entry table | 4AC10–4AC34 | | 37 |
| Overlay 66 ordered fixups | 66201–66206 | | 6 |
| Overlay 66 alignment padding | 66207–6620F | | 9 |
| Overlay 67 resident stub and entry table | 4AC40–4ACE1 | | 162 |
| Overlay 67 ordered fixups | 670AF–6724C | | 414 |
| Overlay 67 alignment padding | 6724D–6725F | | 19 |
| Overlay 68 resident stub and entry table | 4ACF0–4AD1E | | 47 |
| Overlay 68 ordered fixups | 677F9–6783C | | 68 |
| Overlay 68 alignment padding | 6783D–6784F | | 19 |
| Overlay 69 resident stub and entry table | 4AD20–4AD6C | | 77 |
| Overlay 69 ordered fixups | 68C23–68D68 | | 326 |
| Overlay 69 alignment padding | 68D69–68D7F | | 23 |
| Overlay 70 resident stub and entry table | 4AD70–4ADFD | | 142 |
| Overlay 70 ordered fixups | 6ACAD–6ADE0 | | 308 |
| Overlay 70 alignment padding | 6ADE1–6AE1F | | 63 |
| Overlay 71 resident stub and entry table | 4AE00–4AE29 | | 42 |
| Overlay 71 ordered fixups | 6B314–6B3A1 | | 142 |
| Overlay 71 alignment padding | 6B3A2–6B3AF | | 14 |
| Overlay 72 resident stub and entry table | 4AE30–4AE5E | | 47 |
| Overlay 72 ordered fixups | 6B5B0–6B5BB | | 12 |
| Overlay 72 alignment padding | 6B5BC–6B5BF | | 4 |
| Overlay 73 resident stub and entry table | 4AE60–4AE9D | | 62 |
| Overlay 73 ordered fixups | 6BF89–6C064 | | 220 |
| Overlay 73 alignment padding | 6C065–6C06F | | 11 |
| Overlay 74 resident stub and entry table | 4AEA0–4AEC9 | | 42 |
| Overlay 74 ordered fixups | 6C140–6C14F | | 16 |
| Overlay 75 resident stub and entry table | 4AED0–4AF03 | | 52 |
| Overlay 75 ordered fixups | 6C404–6C44B | | 72 |
| Overlay 75 alignment padding | 6C44C–6C44F | | 4 |
| Overlay 76 resident stub and entry table | 4AF10–4AF3E | | 47 |
| Overlay 76 ordered fixups | 6C7BC–6C80F | | 84 |
| Overlay 76 alignment padding | 6C810–6C81F | | 16 |
| Overlay 77 resident stub and entry table | 4AF40–4AF64 | | 37 |
| Overlay 77 ordered fixups | 6C9AD–6C9CA | | 30 |
| Overlay 77 alignment padding | 6C9CB–6C9CF | | 5 |
| Overlay 78 resident stub and entry table | 4AF70–4AFA8 | | 57 |
| Overlay 78 ordered fixups | 6CE11–6CE5C | | 76 |
| Overlay 78 alignment padding | 6CE5D–6CE5F | | 3 |
| Overlay 79 resident stub and entry table | 4AFB0–4AFD9 | | 42 |
| Overlay 79 ordered fixups | 6CF7A–6CF9F | | 38 |
| Overlay 80 resident stub and entry table | 4AFE0–4B00E | | 47 |
| Overlay 80 ordered fixups | 6D1F1–6D22C | | 60 |
| Overlay 80 alignment padding | 6D22D–6D22F | | 3 |
| Overlay 81 resident stub and entry table | 4B010–4B034 | | 37 |
| Overlay 81 ordered fixups | 6D2A2–6D2AD | | 12 |
| Overlay 81 alignment padding | 6D2AE–6D2AF | | 2 |
| Overlay 82 resident stub and entry table | 4B040–4B145 | | 262 |
| Overlay 82 ordered fixups | 6F922–6F9A3 | | 130 |
| Overlay 82 alignment padding | 6F9A4–6F9CF | | 44 |
| Borland C0.ASM startup data | 4B150–4B1F1 | | 162 |
| src/language.c archive names and language strings | 4B1F2–4B301 | | 272 |
| src/resdata.c resource settings, strings and CD track map | 4B302–4B49B | | 410 |
| src/main.c overlay buffer size and cursor defaults | 4B49C–4B4A3 | | 8 |
| src/init.c and src/startup.c literals | 4B4A4–4B5A4 | | 257 |
| src/runstate.c | 4B5A6–4B5CB | | 38 |
| TIM string and handle animation IDs | 4B5CC–4B5E9 | | 30 |
| src/gamevars.c game and editor defaults | 4B5EA–4B609 | | 32 |
| src/partdefs.c part index, descriptors and level number | 4B60A–4E225 | | 11,292 |
| Sound settings, ID tables and buffer defaults | 4E226–4E2DB | | 182 |
| Goal bar and two-player setup data | 4E2DC–4E335 | | 90 |
| src/dlgdata.c | 4E336–4E3A3 | | 110 |
| src/tipdata.c and word alignment | 4E3A4–4E3DD | | 58 |
| src/menu.c tab order and literals | 4E3DE–4E419 | | 60 |
| src/partbin.c defaults, controls, tab order, literals and alignment | 4E41A–4E469 | | 80 |
| src/panel.c defaults, controls, tab order, filename and alignment | 4E46A–4E4A5 | | 60 |
| src/dosreq.c control tables, widget adjustments, strings and alignment | 4E4A6–4E61B | | 374 |
| src/musicbox.c volume steps, tab order, filenames and alignment | 4E61C–4E669 | | 78 |
| src/solved.c tab order, filename and alignment | 4E66A–4E67F | | 22 |
| src/gravity.c color, tab order and filename | 4E680–4E69B | | 28 |
| src/info.c tab order, filenames and alignment | 4E69C–4E6C1 | | 38 |
| src/help.c tutorial state, tab order and literals | 4E6C2–4E721 | | 96 |
| src/progpart.c colors, characters, slider values, tab order, literals and alignment | 4E722–4E869 | | 328 |
| src/htlock.c result, tab order, filename and alignment | 4E86A–4E881 | | 24 |
| src/profesor.c timer, voice flag, animation tags, filename table and literals | 4E882–4E9B9 | | 312 |
| src/solve.c editor defaults, tab order, filenames and format strings | 4E9BA–4EA45 | | 140 |
| src/hintbox.c editor state, temporary widget, tab order and filename | 4EA46–4EA95 | | 80 |
| src/progress.c save path pointer, bin prefixes, filenames and formats | 4EA96–4EB1D | | 136 |
| src/partload.c animation and property filenames and chunk identifiers | 4EB1E–4EB3D | | 32 |
| src/level.c file modes, text resource name and alignment | 4EB3E–4EB55 | | 24 |
| src/intro.c palette, screen and animation filenames and alignment | 4EB56–4EBBB | | 102 |
| src/backdrop.c bitmap handle and frame | 4EBBC–4EBBF | | 4 |
| src/signin.c filenames, tab order, literals and alignment | 4EBC0–4EC03 | | 68 |
| src/loadsave.c tab order, interface filename and alignment | 4EC04–4EC19 | | 22 |
| src/tour.c tab order, filenames and replay format | 4EC1A–4EC53 | | 58 |
| src/userpref.c defaults, language name, tab order and filenames | 4EC54–4ECBB | | 104 |
| src/sysres.c message pointers, filename, file modes and error text | 4ECBC–4ECF1 | | 54 |
| src/credits.c color tables and filenames | 4ECF2–4ED21 | | 48 |
| src/binsolve.c interface and message filenames | 4ED22–4ED3B | | 26 |
| src/puzzdisp.c interface filename and puzzle number format | 4ED3C–4ED4F | | 20 |
| src/rolling.c idle delay and src/lasers.c reflection, color and geometry tables | 4ED50–4EDC1 | | 114 |
| Part animation, anchor, geometry and other initial data | 4EDC2–4F137 | | 886 |
| Initial bitmap flags | 4F138–4F139 | | 2 |
| EMS settings, device name, error message and handle table | 4F13A–4F231 | | 248 |
| Lower display height, callback guard and screenshot strings | 4F232–4F241 | | 16 |
| Chunk placeholder, configuration defaults, driver tables and strings | 4F242–4F394 | | 339 |
| String table and font file modes | 4F396–4F39C | | 7 |
| Animation chunk tags | 4F39E–4F3AC | | 15 |
| Recording, replay and keymap file modes, stream buffer pointer and name | 4F3AE–4F3CA | | 29 |
| Interface chunk tag and default edit text | 4F3CC–4F3D7 | | 12 |
| Drive, directory and wildcard strings | 4F3D8–4F3EF | | 24 |
| src/gfxdata.asm codec, graphics and palette tables | 4F3F0–502FD | | 3,854 |
| src/inputdat.asm packed drawing vector, input and image tables | 502FE–50A47 | | 1,866 |
| VQT callbacks, bitmap and screen chunk names, and padding | 50A48–50A92 | | 75 |
| Audio driver tags, defaults and volume curve | 50A94–50B80 | | 237 |
| Overlay size | 50B82–50B85 | | 4 |
| CM.LIB runtime data | 50B86–51287 | | 1,794 |
| CM.LIB string settings and range error messages | 51288–512ED | | 102 |
| CM.LIB conversion vector (4BEE) | 512EE–512EF | | 2 |
| CM.LIB scanning table | 512F0–512F5 | | 6 |
| Overlay startup callback | 512F6–512FB | | 6 |
| CM.LIB startup callbacks | 512FC–51325 | | 42 |
| Overlay exit callback | 51326–5132B | | 6 |
| CM.LIB exit callback | 5132C–51331 | | 6 |
| Application and runtime BSS | 51332–541BB | | 11,914 |
| Stack alignment and initial stack | 541BC–5423F | | 132 |

All 4,206 MZ relocation records and 3,070 overlay fixups match, including
their encoding and order across segments. See the
[compiler probes](tools/bc40/README.md) for the separate runtime library
comparisons. The totals count only fully linked matches. The preliminary
library scans that skip linker operands are separate.

Names and types are inferred. For example, the part free list uses
186-byte records, and the table at DS:04BA indexes 72-byte descriptors.
The size checks in parts.h enforce both layouts. The code intentionally
preserves the original compiler's behavior, including legacy file handling
and a calibration loop that reads uninitialized stack bytes. This source
is for the 16-bit Borland target.

## Address map

The resident image starts at 0x5400. C0M calls 1436:0006 at 0x5547.
The FBOV directory at 0x54240 points to 94 segment records at 0x4A310.
The mapper parses 34 overlays, 311 stub entries and 3,070 overlay fixups.
The calls listing shows candidates with a relocated far-call operand.
It omits near calls and indirect dispatch.

TLINK emits MZ relocations in object order. For example, the part table
relocations occur between two groups of 1A31 code references. The far
widget and style tables follow the code that uses them. In 3AD7 the
four calls from `draw_leaf` precede the two DGROUP drawing callbacks,
then the code references resume. [The link order](tools/layout.py)
preserves these boundaries while the initial segment declarations
keep the load addresses fixed.

TLINK sizes the MZ header before shortening far calls within a segment.
The sequencer in [seq.asm](src/seq.asm) emits 49 far calls with symbolic
targets. TLINK converts them to NOP, PUSH CS and a near CALL. Assembling
the shortened forms directly reduces the MZ header from 5400h to 5200h
and shifts the FBOV file pointer by 512 bytes.

### Segment 0000 is complete

FBOV entry 0 spans 0000:0000–A1F5. All 41,462 bytes at file offsets
05400–0F5F5 and all 118 ordered MZ relocation records match. The
segment SHA-256 is
`61f29648b27406bc807781131c7944e4079ed347bdd2f00c6af0d12156827388`.

| Offset | Source | Purpose |
| --- | --- | --- |
| 0000–02A2 | C0.ASM | Medium-model startup |
| 02A3–05F3 | [resfile.c](src/resfile.c) | Load the main and CD resource maps, release them and reset the active volume |
| 05F4–0B1F | resfile.c | Build filename keys, search volumes, seek and look up handles |
| 0B20–11C1 | resfile.c | Open, read, write, seek and close files and archive entries |
| 11C2–120A | resfile.c | Handle DOS critical errors through INT 24h |
| 120B–1354 | resfile.c | Wrap descriptors, near heap allocations and string operations |
| 1355–13BB | [audioapi.asm](src/audioapi.asm) | Align the code, dispatch eight driver commands and query sample position |
| 13BC–13F0 | OVERLAY.LIB | Overlay error handler and far return |
| 13F1–A1F5 | CM.LIB | Medium-model runtime |

BCC compiles the 36 resource routines together with `-a2 -zC_TEXT`.
The ten 18-byte handles at DS:64E6 track loose files and slices of
the active archive. The six 28-byte volume records start at DS:659A.
The first four bytes of RESOURCE.MAP select filename characters for
the key. The weighted sum and XOR use the uppercased filename.
The driver wrappers pass the command in AX and the arguments in
SS:SI. Command 13 reads the sample position into a six-byte buffer
and returns its last four bytes in DX:AX.

A standalone DOS test linked the recovered resource object with
Borland's file runtime and a substitute far allocator. Using copies
of the installed files, it checked all 1,467 map keys and compared
3,667,909 payload bytes with direct reads from RESOURCE.001. It
also checked seeks from the end, rewind, EOF, loose-file writes
and reads, and cleanup.

[The medium-model link order](tools/bc40/medium.py) selects 144
unmodified members from disk 18's `CM.LIB`. They reproduce 36,357
consecutive bytes at 0000:13F1–A1F5 and all 109 relocation records
in that range, in order. The SHA-256 of these bytes is
`e324cbef47acb475c3d80eba92484992da3c9f23552bec87ec94b132c37298e9`.

The library contains multiple objects with the same source filename.
The second occurrences of `memcmp.cas`, `memcpy.cas`, `memset.cas` and
`strcmp.cas` supply the far-pointer routines at 0000:A132–A1F5.
The library symbols also distinguish `atol` at 3BFB from `atoi` at
3C6B. All six conversions in the solution editor call `atol` and
store the low word of the result.

### Segment 0A1F is complete

FBOV entry 1 spans 0A1F:0006–0640. All four routines in
[language.c](src/language.c) compile together with the standard
`bcc -c -mm -2 -O -G -Z` options. All 1,595 bytes at file offsets
0F5F6–0FC30 and all 82 ordered MZ relocation records match. The
segment SHA-256 is
`abc4f6d71bdef49cb6b38a798fdd3e4b7ddade9b8a9f75fe0ca7e2220b8ec61b`.

| Offset | Routine | Purpose |
| --- | --- | --- |
| 0006–01EF | `config_step` | Read the language setting during startup and handle fallback to English |
| 01F0–036A | `save_language` | Rewrite the configuration through a temporary .NEW file |
| 036B–049C | `change_language` | Switch archives, refresh the keyboard and cursors, reload messages and preserve guest status |
| 049D–0640 | `list_languages` | Extract display names from SYSTEM.RES in each language pack and write LANGUAGE.RES |

[Startup](src/startup.c) calls `config_step(1)` before resource
initialization to load the system messages. [Game initialization](src/init.c)
later calls `config_step(0)` to apply the selected language. Both paths
use the archive name at DS:61E2. The same compilation unit supplies the
272 initialized bytes at DS:00A2–01B1, including the default archive
name, temporary filename buffer and strings.

A standalone DOS test used copies of RESOURCE.CFG and all four installed
language packs. It linked the recovered resource, keyboard and system
message routines with substitutes for directory enumeration, cursor
services, player state and memory management. The test skipped an invalid
archive, listed all four name and filename pairs, switched among the
languages and reloaded Spanish on startup. The saved configuration
differed only in the language value.

### Segment 0A83 is complete

[cdaudio.c](src/cdaudio.c) supplies all eight routines at 0A83:0001–02F4.
The 756 bytes and ten ordered MZ relocations match. Seven far calls
reach MSCDEX routines in 0AB2. The remaining three call `stream_active`,
`sound_enabled` and `random_word`.

[The track map](src/resdata.c) at DS:01B2 assigns 23 sound IDs to
19 physical tracks. Four tracks have a second ID. The word at DS:0212
selects repeat, sequential or shuffled playback. `cd_play` remembers
requests deferred during streaming or suspension. `update_cd` at
0A83:015C checks for completion and selects the next track.

### Segment 0AB2 is complete

[mscdex.asm](src/mscdex.asm) reproduces 689 bytes at 0AB2:0005–02B5.
The first 53 bytes hold the drive and track state, request packet and
IOCTL buffers. Nine far entries and one near request routine follow.
All addresses are local to CS, with no MZ relocation records.

The driver detects the CD-ROM through INT 2Fh. It computes a track
length from consecutive start times in 75 Hz frames. The play request
subtracts the 150-frame lead-in and reuses the IOCTL transfer fields
for the start sector and length. The position check detects a head
that has moved backwards or passed the next track boundary.

### Segment 0ADD is complete

FBOV entry 4 spans 0ADD:0006–8403. TASM assembles 25 modules in
[VIDEO_TEXT](src/video). All 33,790 bytes and 118 ordered MZ relocations
match. The segment SHA-256 is
`0b01b9ee1ed983d4ac923c88e87b49c704b3fc963c74a1d3f0b68cf8001df7d3`.

The count of 185 inferred routines includes interrupt handlers and short
driver jumps. The code at 086A resets the LZW decoder, 384D terminates
the unrolled span loop and 5AC1 is part of backward address normalization.

| Offset | Module | Routines | Purpose |
| --- | --- | ---: | --- |
| 0006–0797 | [packio.asm](src/video/packio.asm) | 18 | Buffered input and output for four compressed streams |
| 0798–0C42 | [lzw.asm](src/video/lzw.asm) | 6 | Variable-width LZW dictionary and bit reader |
| 0C43–12AD | [packfile.asm](src/video/packfile.asm) | 8 | Open, close, read and seek compressed streams |
| 12AE–210B | [lzh.asm](src/video/lzh.asm) | 18 | Adaptive Huffman coding with a 4096-byte sliding window |
| 210C–25B6 | [palette.asm](src/video/palette.asm) | 15 | Video entry vectors, planar registers and palette resources |
| 25B7–384D | [spans.asm](src/video/spans.asm) | 7 | Edge stepping and scan conversion |
| 384E–3959 | [boxes.asm](src/video/boxes.asm) | 1 | Rectangle fill and border clipping |
| 395A–3EBF | [packdraw.asm](src/video/packdraw.asm) | 2 | Packed bitmap commands and clipped runs |
| 3EC0–40A4 | [tickirq.asm](src/video/tickirq.asm) | 5 | INT 08h chaining, PIT rate and callback slots |
| 40A5–4436 | [tileplan.asm](src/video/tileplan.asm) | 5 | Video page vectors and planar tiles |
| 4437–48E9 | [vgaclip.asm](src/video/vgaclip.asm) | 2 | Display hardware checks and viewport clipping |
| 48EA–4D1A | [keyirq.asm](src/video/keyirq.asm) | 9 | INT 09h and INT 1Ch installation, scan translation and key queue |
| 4D1B–538D | [fontdraw.asm](src/video/fontdraw.asm) | 13 | Font selection, glyph measurement and text drawing |
| 538E–5425 | [pixmem.asm](src/video/pixmem.asm) | 4 | Framebuffer allocation and release |
| 5426–5808 | [joyport.asm](src/video/joyport.asm) | 8 | Joystick timing, calibration and line drawing |
| 5809–5A9E | [mouseirq.asm](src/video/mouseirq.asm) | 10 | INT 33h mouse driver and callback |
| 5A9F–5CD1 | [farmem.asm](src/video/farmem.asm) | 11 | Normalized far addresses, overlap-safe copies and fills |
| 5CD2–60E9 | [vidmode.asm](src/video/vidmode.asm) | 14 | Divide exception vector, pixel entry points and display setup |
| 60EA–687F | [tilepack.asm](src/video/tilepack.asm) | 2 | Scaled row lookup and packed tiles |
| 6880–6EBA | [bankio.asm](src/video/bankio.asm) | 11 | Tagged resource banks and nested chunk search |
| 6EBB–731E | [fontfile.asm](src/video/fontfile.asm) | 2 | Font resource loader and storage release |
| 731F–74B5 | [vidload.asm](src/video/vidload.asm) | 1 | Select the display format and load the video overlay |
| 74B6–7ABD | [framebuf.asm](src/video/framebuf.asm) | 6 | Frame flags, buffer layout and planar conversion |
| 7ABE–7D93 | [scrfile.asm](src/video/scrfile.asm) | 1 | Decode legacy screen resources |
| 7D94–8403 | [bmpfile.asm](src/video/bmpfile.asm) | 6 | Bitmap headers, frame data and packed nibble expansion |

[resdata.c](src/resdata.c) defines the four 14-byte stream descriptors
at DS:0218. Their seven nonzero callbacks are near offsets in VIDEO_TEXT.
[video.inc](src/video/video.inc) names the shared data offsets. The
driver table initially contains 51 pointers to the far return at 2136.
The mode loader installs the selected video driver. The scan converter
indexes a sequence of 400 seven-byte steps by jumping backwards from
the return instruction at 384D.

The recovered sources use symbolic calls and branches. Eighteen
two-byte register instructions use explicit encodings with their
mnemonics alongside them because TASM selects a different equivalent
form. The [object ordering code](tools/overlays.py) reproduces BCC's
reverse fixup order within 1 KiB records for twelve modules while
preserving self-relative near calls and the original frame and target
fields. The native interrupt routines keep TASM order.

An isolated 16-bit CPU test exercised raw, run-length, LZW and adaptive
Huffman streams with synthetic inputs. It also decoded the BIN chunks
of SIERRA.SCR and TITLE.SCR in reads of up to 4,093 bytes. The 153,600
and 120,640 output bytes matched an independent LZW decoder.

### Segment 131D is complete

[memory.c](src/memory.c) covers 131D:0004–03B3. All 944 bytes and 39
ordered MZ relocations match. The startup check measures the largest DOS
block and available EMS pages. If either budget falls short, the prompt
offers to run INSTALL.EXE or quit.

The allocator reads its two 16-bit policy arguments as a single mask.
Bits 0, 3 and 2 of the low word select EMS, the local heap and the near
heap in that order. DOS paragraphs are the fallback. Bit 1 allows a
retry after reclaiming a resource. The high word requests zero filling
through bit 0. The EMS path also checks the byte at 0ADD:4BAE for an
INT 3 breakpoint. The [keyboard handler](src/video/keyirq.asm) exports
the address of that instruction.

### Segment 1358 is complete

[resmgr.c](src/resmgr.c) covers 1358:0004–0CE9. All 3,302 bytes and 21
ordered MZ relocations match. The 17 routines manage one-based handles
in linked blocks of 18-byte entries. Each entry holds path and filename
tags, a release handler index, an access timestamp, reference and lock
counts, and either a far data pointer or a 16-bit index. Startup requests
640 entries and ten handler slots.

When allocation fails, the manager selects the oldest unlocked entry.
A release attempt advances its timestamp even if the handler declines.
The search stops once the oldest candidate is newer than the clock value
at the start of the pass.

### Segment 1426 is complete

[toggle.c](src/toggle.c) rebuilds the two type 3 widget routines at
1426:000A–0105. All 252 bytes and the sole relocation at 1426:00C1
match. The class table at 422B:00D0 dispatches to `toggle_event`,
which advances one frame per call and releases capture when the animation
reaches its target. The 14-byte payload holds a WidgetAnim and a selection
word. The 98 calls to `set_toggle` at 1426:00B1 select an endpoint
immediately after looking up the widget by ID.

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

### Segment 1562 is complete

FBOV index 9 covers 1562:0002 through 1562:4CF6 inclusive. All 74 functions
match across 19,701 consecutive bytes, including the switch tables. The
SHA-256 of both the original and linked range is
`fe4ff33c79c4bec0731152b3777c69207ec15c2c5c37c51617138335617c8ccc`.

The five Borland objects share FIELD_TEXT. The grouping below reproduces
all 181 MZ relocation records in order. Linking widget.c separately places
the final two records after the ones for collect_neighbors. The order was
the only difference when those routines shared an object.

| Object | C sources in compilation order | Responsibility |
| --- | --- | --- |
| INPUT | input, redraw, frame | Poll input, paint widgets and present frames |
| LINKS | regions, links, damage, layers, bounds | Schedule and merge dirty rectangles, including belt and rope spans |
| RENDER | preview, render, sprites, handles | Queue parts in nine layers and draw sprites, previews and edit handles |
| INTERACT | interact, joints, types, corners, nearby | Find neighbors, select junction frames and update their bounds |
| WIDGET | widget | Clip and draw the widget handle |

The ten entry points called directly from segment 1436 are listed below.
The names describe the inferred behavior. The remaining entry points are
in `build/TIM2.MAP`.

| Entry | Routine | File offset | Bytes |
| --- | --- | --- | ---: |
| 1562:0002 | poll_input | 1AA22 | 422 |
| 1562:03BB | present_frame | 1ADDB | 328 |
| 1562:0503 | draw_field | 1AF23 | 166 |
| 1562:0767 | finish_frame | 1B187 | 404 |
| 1562:08FB | init_regions | 1B31B | 78 |
| 1562:0949 | close_regions | 1B369 | 30 |
| 1562:0994 | mark_connections | 1B3B4 | 173 |
| 1562:1013 | mark_part | 1BA33 | 95 |
| 1562:209D | draw_preview | 1CABD | 141 |
| 1562:3678 | update_joints | 1E098 | 139 |

The code preserves the original 16-bit layout and control flow. For
example, the drawing loops use the address of a list head as a sentinel
with a far pointer at offset zero. In draw_group the group slot remains
uninitialized when the caller passes a zero ID. The string at DS:047C
and the 13 handle animation IDs at DS:0480 are compiled from frame.c and
handles.c and checked separately from the code.

### Segment 1A31 is complete

FBOV index 10 covers 1A31:0007 through 1A31:57C5 inclusive. The original
and rebuilt ranges contain 78 functions in 22,463 consecutive bytes.
Both have SHA-256
`c5968fb0c5e4d42ef2a7a326b0bdb347d676b1faf7c0fe981db46fb8693ba3ef`.
Three objects share SIM_TEXT and reproduce all 78 MZ relocations in order.
Keeping DEFAULTS separate from SEARCH puts the two calls in default_flip
before the calls in use_default_bounds in the relocation table.

| Entry | Source | Routines |
| --- | --- | --- |
| 1A31:0007 | overlap.c | Test polygons, containment and part ordering |
| 1A31:08BD | pick.c | Pick parts and connection points |
| 1A31:1233 | edit.c | Select cursors and test edit handles |
| 1A31:1CB6 | connect.c | Update pulleys, belts, ropes and sockets |
| 1A31:254F | lists.c | Disconnect, remove, insert and flag parts |
| 1A31:2F17 | clone.c | Copy, iterate and size parts |
| 1A31:366F | physics.c | Compute edge angles, rope slack and velocity |
| 1A31:3CCE | tension.c | Redistribute slack and constrain connected parts |
| 1A31:467E | history.c | Queue forces, save frame history and restore the machine |
| 1A31:4D93 | calendar.c | Check mouse bounds and seasonal flags |
| 1A31:4E54 | defaults.c | Apply default part callbacks |
| 1A31:4F3C | search.c | Find neighbors, contacts and line intersections |
| 1A31:54F1 | carry.c | Identify and move the contents of containers |

The first ten files form MANAGE. The final two form SEARCH. BCC 4.00
selects BX for the single-switch version of size_part at 1A31:33C6.
The reconstruction uses Borland's `_AX` pseudoregister and inline jumps
to reuse comparison flags. BCC emits the three jump tables from C.
The original find_on_line at 1A31:529C tests SI even when the first
candidate has no vertex storage. The reconstruction preserves that
potentially uninitialized read.

### Segment 1FAD is complete

FBOV index 11 spans 1FAD:0006 through 1FAD:16E8 inclusive. All 28 routines
compile from C with Borland C++ 4.00. The four objects share AUDIO_TEXT
and reproduce all 100 MZ relocation records in order. The original and
rebuilt ranges both contain 5,859 bytes with SHA-256
`ee30db52e4597a99d6087c738763b841975e1347b874df6893b3c98d7434e21a`.

| Entry | Source | Routines |
| --- | --- | --- |
| 1FAD:0006 | textfx.c | Register and draw two embossed text styles |
| 1FAD:00FC | sound.c | Open drivers, switch banks, load and release sounds |
| 1FAD:0464 | playback.c | Play and stop sounds, control volume and pause by ID range |
| 1FAD:0997 | queue.c | Process ten request slots and look up sample priorities |
| 1FAD:0DA5 | sndmem.c | Manage eight 378-byte channel records, 20-byte blocks and reusable buffers |
| 1FAD:12A6 | geometry.c | Rotate vectors, compute angles, test edge intersections and extend endpoints |

The initial call from init_game registers text styles 2 and 3. Their
[records](src/fxstyle.c) at 422B:0140 and 422B:015C point to the drawing
functions at 1FAD:0028 and 1FAD:0092. The sound calls link to the rebuilt 3C60 drivers,
and the geometry routines link to the rebuilt 211B segment.

The SOUND object combines sound.c, playback.c and queue.c. Its 182 bytes
of initialized data at DS:30D6..318B include two nine-entry music ID tables,
the 64-entry priority table at DS:3100 and the cache list pointer. The
verifier checks this range separately. The lookup at 1FAD:0D66 is the
routine first matched in the [compiler probes](tools/bc40/README.md).

### Segment 211B is complete

FBOV index 12 spans 211B:000A through 211B:1533 inclusive. The original
and rebuilt segments both have 5,418 bytes, no MZ relocation records and
SHA-256 `dfbe55c7a62a546d3bc07be9dc07c323ee7ecb747ecbf7e7e4d03fa70828efcb`.

| Entry | Symbol | Bytes | Purpose |
| --- | --- | ---: | --- |
| 211B:000A | cos_table | 4,098 | 2,049 cosine values for a half turn including both endpoints |
| 211B:100C | atan_table | 1,024 | 512 arctangents for ratios from 0 to 511/512 |
| 211B:140C | trig_x | 40 | Sine via a quarter-turn phase shift |
| 211B:1434 | trig_y | 37 | Cosine via reflection into the first half turn |
| 211B:1459 | angle16 | 195 | Angle of a signed 16-bit vector from the positive x axis |
| 211B:151C | atan_lookup | 15 | Read an arctangent in units of 1/4096 turn |
| 211B:152B | signed_product | 9 | Multiply signed words and return a 32-bit result in DX:AX |

[The generator](tools/trigtab.py) computes the two arrays independently of
the executable. The entries are `floor(16384 * cos(i * pi / 2048))` and
`floor(atan(i / 512) * 2048 / pi)`. Rounding toward negative infinity
matters for the second half of the cosine table. BCC compiles the arrays
with `-zC_TEXT -zRTRIG_TEXT -zTCODE -zS`, placing them in TRIG_TEXT outside DGROUP.

[The five routines](src/trig.c) use Borland register variables and inline
8086 assembly. The additional `-k-` option allows the two trigonometric
lookups and signed_product to access their arguments without a BP frame.
TLINK resolves the CS-relative table references. Short branches retain
the original NOP padding. The 40 direct far calls found by the mapper
target four routines. There is no direct far call to angle16 in that scan.

### Segment 226E is complete

FBOV index 13 spans 226E:0004 through 226E:0E62 inclusive. The two
objects share TURNS_TEXT and reproduce all 99 MZ relocation records in
order. The 3,679 original and rebuilt bytes have SHA-256
`26395b6bc4c52162769ddbb6ca4b43c0fa87f64e582de2c72a27241871a8aa6c`.

| Entry | Source | Routines |
| --- | --- | --- |
| 226E:0004 | goalbar.c | Load and unload the goal bar and draw individual widgets |
| 226E:01B4 | goalbar.c | Update scores, countdown digits and the active player banner |
| 226E:0336 | goalbar.c | Show or edit the 400-byte goal text at DS:68AF |
| 226E:074C | goalbar.c | Paint the goal bar and copy it to the display |
| 226E:0970 | head2hed.c | Set up names, round count and turn times |
| 226E:0B24 | head2hed.c | Handle dialog events and refresh the setup digits |
| 226E:0DBF | head2hed.c | Format and display the match result or a tie |

The turn change in [loop.c](src/loop.c) calls set_player_banner and
refresh_turn_clock. The scoreboard displays seconds and tenths from
the countdown in ticks. Each player starts with 45 seconds and can
choose 10 to 90 seconds in five-second steps.

[head2hed.c](src/head2hed.c) uses Borland's `_AX` and inline branches
to preserve the setup dialog's comparison order and jump tables. Both
empty-name paths restore player A's name, including the path for player B.
The verifier also checks DS:318C..31E5, including the interface filenames,
initial settings, widget order and result format strings.

### Segment 2354 is complete

FBOV index 14 spans 2354:0003 through 2354:C3D0 inclusive. The 82 objects
in [src/behavior](src/behavior) share BEHAVE_TEXT. The 50,126 bytes and
708 ordered MZ relocation records match. The original and rebuilt code
have SHA-256 `b576d1d05ccb3214a90fc37a7c096ea4cd90bc91f13cc1df44cfedc3d9bedd36`.
The DGROUP check includes 886 bytes at DS:3C72..3FE7.

The original part table at DS:04BA contains near pointers to 72-byte
descriptors. The first eight slots of each descriptor are far pointers
for collision, update, reset, flip, resize, pull, draw and creation.
The tests follow 276 references from 91 type IDs to 256 distinct functions
in this segment. The other 34 functions are helpers. The descriptors
are defined in [src/partdefs.c](src/partdefs.c).

| Entry | Source | Behavior |
| --- | --- | --- |
| 2354:0003 | [type3.c](src/behavior/type3.c) | Collision, anchors and movement shared with type 139 |
| 2354:0BA7 | [type5.c](src/behavior/type5.c) | Allocate the type 8 belt, then handle type 5 |
| 2354:113C, 19CD, 5EF0 | type6.c, type12.c, type42.c | Frame tests called by the part search in 1A31 |
| 2354:25C3 | [type19.c](src/behavior/type19.c) | Spawn type 41 and set its fixed-point position |
| 2354:31C1 | [type27.c](src/behavior/type27.c) | Launch type 20 in either direction |
| 2354:46BF | [type37.c](src/behavior/type37.c) | Shared logic and separate draw callbacks for types 37 and 77 |
| 2354:AC0F | [type117.c](src/behavior/type117.c) | Eight orientations and two rings of contact points |
| 2354:B857 | [type121.c](src/behavior/type121.c) | Shared resizing and clipped tile drawing |
| 2354:B9B9 | [effects.c](src/behavior/effects.c) | Walk the effect list and dispatch by part type |

Of the 290 functions, 123 compile without inline assembly. The other 167
use Borland inline assembly alongside C. In [behave.h](src/behave.h),
`CURRENT` addresses the part in ES:BX and `CALL` invokes a routine after
the caller has placed the arguments on the stack. Assembly operands
index local storage in bytes. The labels retain their original offsets
to help with further translation to C. Names, field meanings and object
boundaries are inferred.

### Segment 2F91 is complete

FBOV index 15 is empty. Index 16 spans 2F91:0002 through 2F91:0F54
inclusive. All 3,923 bytes and 106 ordered MZ relocation records match.
The original and rebuilt segment have SHA-256
`72048a507515038b102b46fa62d1b37b3a9e752c5beb5dda061a6502cbe503f8`.

| Entry | Source | Behavior |
| --- | --- | --- |
| 2F91:0002 | [bitmap.c](src/bitmap.c) | Read frames, release storage and count frames |
| 2F91:0154 | bitmap.c | Map banked pixels for drawing and restore the EMS page |
| 2F91:01E0 | bitmap.c | Release banks, select expansion by video mode, pack headers and move pixels to EMS |
| 2F91:082A | [bmpcache.c](src/bmpcache.c) | Register and release handles, load frames on demand and evict them |
| 2F91:0AC9 | bmpcache.c | Look up a frame and query the cached frame count |
| 2F91:0BC8 | [bmpexp.c](src/bmpexp.c) | Allocate expanded storage and rebase frame pointers |
| 2F91:0D32 | [planar.asm](src/planar.asm) | Decode literal pairs, solid runs, skips and scanline changes |
| 2F91:0EBD | [bmptile.c](src/bmptile.c) | Draw tiles with optional EMS mapping |

BCC compiles 18 routines entirely from C. TASM assembles the decoder
and its eight pixel masks at 2F91:0D2A. The decoder writes four color
planes and a transparency mask. A packed frame has 0xFFFE in the mask
field of its ten-byte header. The [far arrays](src/bmpstate.c) at
4340:0000 and 4340:0070 hold the EMS handles and 500 cache slots.
Drawing calls resolve to the routines in 3AD7.

### Segment 3087 is complete

FBOV index 17 spans 3087:0000 through 3087:075B inclusive. All 1,884
bytes and three ordered MZ relocation records match. The original and
rebuilt segment have SHA-256
`a63ae8bd026dc61050763cf58b76658abea82e8317cc22bb4135c66046473e84`.

| Entry | Source | Behavior |
| --- | --- | --- |
| 3087:0000 | [ems.c](src/ems.c) | Open and close a conventional-memory heap of one to four pages |
| 3087:0099 | ems.c | Save the EMS state, switch to the local heap for allocation or release, then restore it |
| 3087:0186 | [emsdrv.asm](src/emsdrv.asm) | Query or map a handle, check the device, allocate pages and release handles |
| 3087:02EF | emsdrv.asm | Allocate, optionally clear, and free a block in the mapped frame |
| 3087:0368 | emsdrv.asm | Map by logical page or byte offset into the full frame or its upper half |
| 3087:04A5 | emsdrv.asm | Prepare, release and restore the default mapping |
| 3087:04F0 | [emsheap.asm](src/emsheap.asm) | Set or grow the heap break |
| 3087:0531 | emsheap.asm | Trim the tail, merge neighbors and maintain a circular free list |
| 3087:062B | emsheap.asm | Initialize the heap, search for space, split a free block or extend the heap |

The six C functions share [ems.h](src/ems.h) with the game and bitmap
callers. TASM assembles the other 22 routines. The driver tracks up to
100 handles at DS:4014. Handle zero queries the current bank in
`map_ems` and releases all banks in `release_memory`.

On first allocation, the heap converts the page count in the first word
to a byte limit. Blocks start at offset 16 and have a four-byte header.
The low bit of the size marks an allocated block. A free block uses the
next four bytes for ring links, making eight bytes the smallest block.
The driver keeps the original five alignment bytes before the heap code.

### Segment 30FC is complete

FBOV index 18 spans 30FC:000C through 30FC:26F6 inclusive. All 39
routines, 9,963 bytes and 308 ordered MZ relocation records match.
The original and rebuilt segment have SHA-256
`0d8a8150c29a0c6f3a6d52498e95b1e1082e16f4f28171070baa2ac989f69c9e`.

| Entry | Source | Behavior |
| --- | --- | --- |
| 30FC:000C | [shade.c](src/shade.c) | Clip and stipple a rectangle using alternating VGA bit masks |
| 30FC:0198 | [mouse.c](src/mouse.c) | Install mouse and timer callbacks, load cursor frames and manage visibility |
| 30FC:0579 | [mupdate.c](src/mupdate.c) | Preserve cursor backgrounds across page flips and rectangle copies |
| 30FC:0A39 | [mkeys.c](src/mkeys.c) | Read buttons, keyboard modifiers and coordinates for either display area |
| 30FC:0E1F | mkeys.c | Poll mouse buttons and emulate movement and clicks from the keypad |
| 30FC:111B | [mcursor.c](src/mcursor.c) | Restore and redraw the cursor with clipping on each page |
| 30FC:158A | mcursor.c | Distinguish single clicks, double clicks and drags on press or release |
| 30FC:1765 | [vgapixel.asm](src/vgapixel.asm) | Read and write the VGA palette and convert between indexed pixels and bit planes |
| 30FC:19D7 | [ilbm.c](src/ilbm.c) | Write uncompressed ILBM screenshots with a palette and planar scanlines |
| 30FC:1E72 | [split.c](src/split.c) | Lay out the visible page, back buffer and lower display |
| 30FC:209B | [crtc.asm](src/crtc.asm) | Program the VGA split line and vertical display limit |
| 30FC:2111 | [snapshot.c](src/snapshot.c) | Choose a numbered .LBM filename and hide the cursor during capture |
| 30FC:2376 | [border.c](src/border.c) | Draw a panel with tiled edges and four corner frames |

BCC compiles 31 routines entirely from C. The stipple and mouse speed
routines use inline assembly. TASM assembles the six VGA routines.
The MOUSE object combines mouse.c, mupdate.c, mkeys.c and mcursor.c.
Both callbacks poll the buttons, but only timer polls advance the click
timeout. Reading input clears the click bits and retains the held and
drag bits.

The mouse and screenshot routines share [far data in 4441](#segment-4441-is-complete).
The 16 bytes at DS:40E2 through DS:40F1 hold
the default lower display height of 80, the callback guard and the
file strings.

### Segment 336B is complete

FBOV index 19 spans 336B:0007 through 336B:0665 inclusive. BCC 4.00
compiles all 17 routines from C. All 1,631 bytes and 50 ordered MZ
relocation records match. The original and rebuilt segment have SHA-256
`0b71c95aa704e402668feeca9cbd86960cf1d2041dee89675f35a017d13cfb88`.

| Entry | Source | Behavior |
| --- | --- | --- |
| 336B:0007 | [chunk.c](src/chunk.c) | Write a four-character tag and reserve the length field with `####` |
| 336B:0108 | chunk.c | Fill in the payload length, set bit 31 for a parent and restore the file position |
| 336B:0206 | [config.c](src/config.c) | Parse RESOURCE.CFG and return the number of recognized keys |
| 336B:0498 | [binio.c](src/binio.c) | Read 8-, 16- and 32-bit values |
| 336B:0536 | binio.c | Read a string up to the terminator or byte limit |
| 336B:0580 | binio.c | Write 8-, 16- and 32-bit values |
| 336B:0610 | binio.c | Write a string including the terminator if it fits |

The parser uses an 80-byte line buffer and case-insensitive comparisons.
It expects whitespace between the key and the equals sign. It counts
`VideoDrv` and `KeyDrv` without changing settings. `SoundDrv` selects
a pair of driver IDs and a later `AudioDrv` can replace the first ID.
Both `ARM.DRV` and `NONE` enable EMS, which stays enabled across further
`MemoryDrv` lines. The command-line parser runs afterward and can still
disable EMS. The 339 bytes at DS:40F2 through DS:4244 include the chunk
placeholder, defaults, nine key names, eight sound and four audio driver
names, their near pointer tables and the parser's string literals.

The chunk writer uses [far data in 4449](#segment-4449-is-complete).
The scalar I/O entry pairs generate identical instructions, so their
signed and unsigned names are inferred from callers and entry order.

### Segment 33D1 is complete

FBOV index 20 spans 33D1:0006 through 33D1:2122 inclusive. All 52
routines, 8,477 bytes and 130 ordered MZ relocation records match.
The original and rebuilt segment have SHA-256
`3795bd43e5f1263c224c7ff38ddf06cf0a231ec20db643d32b067b9ebe44cd8a`.

| Entry | Source | Behavior |
| --- | --- | --- |
| 33D1:0006 | [strtab.c](src/strtab.c) | Allocate table slots and rotating 256-byte near buffers |
| 33D1:0133 | strtab.c | Register a file, load its text on demand and index the lines |
| 33D1:04BB | strtab.c | Release table storage and handle resource eviction |
| 33D1:057F | strtab.c | Count lines, locate marked sections and look up string IDs |
| 33D1:085A | [font.c](src/font.c) | Register, select, measure and evict fonts |
| 33D1:0A1A | [strings.c](src/strings.c) | Copy, append, compare and search far strings |
| 33D1:0DA5 | [stredit.c](src/stredit.c) | Parse integers, edit characters and navigate words |
| 33D1:0F4D | [textlay.c](src/textlay.c) | Draw aligned lines, wrap words and cache layout results |
| 33D1:168F | textlay.c | Locate the caret, map a point to a character and count lines |
| 33D1:1CDC | [style.c](src/style.c) | Register, remove and look up text styles |
| 33D1:1F37 | [textdraw.c](src/textdraw.c) | Draw text and carets and measure glyphs and strings |

A string ID selects a table by division by 1,000 and a one-based line
by the remainder. The loader compacts DOS line endings in place and
interprets backslash escapes unless flag 1 is set. Font selection
protects the active font from eviction and restores the previous font
if loading fails. The file modes at DS:4246 and DS:424A both read `rb`.

BCC compiles 51 routines entirely from C. The word wrapping loop in
`layout_text` uses one inline `dec count` to keep two height checks
from sharing a single exit. The original hit test advances its scan
pointer before measuring the first prefix. At the left edge of a
multi-character line it can therefore return the second character.

The string loader, layout routines and style registry share
[far data in 444A](#segment-444a-is-complete).

### Segment 35E3 is complete

FBOV index 21 spans 35E3:0003 through 35E3:0BD6 inclusive. All 10
routines, 3,028 bytes and 68 ordered MZ relocation records match.
The original and rebuilt segment have SHA-256
`416c53cc8ffbef62b2a9c31bfee165830aa2ca41f3da1266b3c8654fc7e2d4ba`.

| Entry | Source | Behavior |
| --- | --- | --- |
| 35E3:0003 | [anim.c](src/anim.c) | Register an animation and load bitmap names from the tag list |
| 35E3:00FE | anim.c | Evict cached frames and release their bitmaps |
| 35E3:0178 | anim.c | Drop a reference and remove the resource on final release |
| 35E3:01DD | anim.c | Select and mirror a frame, lock it while drawing and retry once on bitmap error 7 |
| 35E3:0309 | anim.c | Find a marker ID by logical frame index |
| 35E3:0371 | anim.c | Find a frame by marker ID or return the frame count for ID −1 |
| 35E3:03EC | anim.c | Return the selected frame's bounding rectangle |
| 35E3:049D | [animdraw.c](src/animdraw.c) | Draw bitmaps, boxes and lines and start or stop sounds |
| 35E3:06D0 | [animread.c](src/animread.c) | Load animation data on demand and resolve bitmap IDs to handles |
| 35E3:0B03 | animread.c | Collect distinct bitmap handles for release |

BCC compiles the three C files together as `ANIM.OBJ`. An explicit
`(void)0` in the default case preserves the two-byte jump at 35E3:0695
after the stop-sound command. The original vertical flip for a filled
box subtracts the box width from the reflected Y coordinate.

The loader checks the `TB` signature and accepts versions through 1001.
One allocation holds the header, optional frame order, frame descriptors,
markers and command words. The order can refer to the same frame more
than once. The strings at DS:424E are `TAG:`, `ANM:` and `TAG:`.

The loader, renderer and bitmap scan share the
[command length table in 448B](#segment-448b-is-complete).

### Segment 36A0 is complete

FBOV index 22 spans 36A0:0007 through 36A0:2689 inclusive. All 50
routines, 9,859 bytes and 108 ordered MZ relocation records match.
The original and rebuilt segment have SHA-256
`78eb58648e2ca996cfead4549768281a243a61d1a76be8891adff47cf6e061b9`.

| Entry | Source | Behavior |
| --- | --- | --- |
| 36A0:0007 | [tags.c](src/tags.c) | Allocate tag groups and pools for names of up to 12 or 20 characters |
| 36A0:0291 | tags.c | Insert by ID, look up names and read or write tag lists |
| 36A0:0B45 | [widgets.c](src/widgets.c) | Insert, remove and find widgets in group and ID order |
| 36A0:101C | widgets.c | Set redraw counts for one widget or a group |
| 36A0:1093 | widgets.c | Dispatch input to the captured widget and then eligible widgets from front to back |
| 36A0:1315 | widgets.c | Draw from back to front and decrement redraw counts |
| 36A0:141F | widgets.c | Link matching widgets through the sibling field |
| 36A0:14C5 | widgets.c | Release and request capture through the widget callbacks |
| 36A0:15EC | [actions.c](src/actions.c) | Manage tab order, keyboard focus, default and cancel actions |
| 36A0:1A43 | [random.c](src/random.c) | Update the circular random number table and advance its state |
| 36A0:1AEB | [replay.c](src/replay.c) | Restore recorded mouse and keyboard state |
| 36A0:1CD4 | [record.c](src/record.c) | Write a change mask followed by the changed input words |
| 36A0:1EF1 | [stream.c](src/stream.c) | Allocate a buffer within a 64 KiB page and manage streamed samples |
| 36A0:2443 | [keymap.c](src/keymap.c) | Load translation rules and match multi-key sequences |

BCC compiles eight C modules under the shared name `EVENT.C`. Keeping
recording and replay in separate objects reproduces the word alignment
of their file modes and the relocation order of the two input hooks.

The widget callback returns a bit mask. Bit 0 stops dispatch and bit 1
requests notification by widget ID. If the callback removes its own
widget, the dispatcher skips notification and resumes from the updated
list. Newly inserted widgets become eligible on the next dispatch.

Two edge cases in the original remain in the reconstruction. A redraw
request for an empty group leaves the previous count undefined. If a
stream buffer allocation fails, the cleanup loop can inspect an
uninitialized pointer.

Keyboard navigation and the random number generator share
[far data in 448C](#segment-448c-is-complete).

### Segment 3908 is complete

FBOV index 23 spans 3908:000A through 3908:177D inclusive. All 18
routines, 6,004 bytes and 133 ordered MZ relocation records match.
The original and rebuilt segment have SHA-256
`26f7badccf279da2dceeb6462015c5e952c8e01a2f52b09ceadd04d5e4372a88`.

| Entry | Source | Behavior |
| --- | --- | --- |
| 3908:000A | [iface.c](src/iface.c) | Load an interface, resolve animation markers and register its widgets |
| 3908:03C5 | iface.c | Remove the group and release its animation and storage |
| 3908:04B7 | iface.c | Compute animation bounds for a widget or group |
| 3908:067C | iface.c | Select the starting frame and draw the current frame |
| 3908:0721 | [buttons.c](src/buttons.c) | Bind and dispatch custom input and drawing callbacks |
| 3908:082B | buttons.c | Initialize buttons and handle animation, hover and mouse capture |
| 3908:0958 | [editbox.c](src/editbox.c) | Initialize a text field from the interface record or defaults |
| 3908:0A8F | editbox.c | Handle focus, caret movement, character filters and text changes |
| 3908:1375 | editbox.c | Draw the editor, text and caret |
| 3908:1524 | editbox.c | Get or replace the text buffer and set the font |
| 3908:15FB | [movewin.c](src/movewin.c) | Move the entire group and its text fields |
| 3908:168F | [adjust.c](src/adjust.c) | Adjust selected coordinates and dimensions by widget ID |

The `ITF:` loader checks the `TB` signature and accepts versions through
1103. A list of widget types precedes the records. The loader uses it to
size one allocation for the 40-byte headers and class-specific data.
Version 1102 added animation offsets and 1103 added a per-widget animation
switch. The installed `RESOURCE.001` contains 40 interface chunks with
423 widgets across all six classes.

BCC compiles the five modules as C under the shared name `IFACE.C`.
The edit handler uses a seven-entry scan code table at 3908:1367.
The edit handler and the goal bar share the [editor state in 44D4](#segment-44d4-is-complete).

[classes.c](src/classes.c) rebuilds the count and six 18-byte class
records at 422B:00D0 through 422B:013D with `-zRCLASSES_TEXT -zTFAR_DATA -zS -a1`.
All 18 pointer relocations match in order.
The loading and drawing callbacks now resolve to [overlay 50](#segment-452a-is-complete).
The type 3 callback resolves to [the toggle handler in 1426](#segment-1426-is-complete).

### Segment 3A7F is complete

FBOV index 24 spans 3A7F:000E through 3A7F:058E inclusive. All seven
routines, 1,409 bytes and 42 ordered MZ relocation records match.
The SHA-256 of the linked segment is
`20594b0e1f7c5693a65cd756f972c000efcbf2c17936277048e9a370b413ddb5`.

| Address | Source | Behavior |
| --- | --- | --- |
| 3A7F:000E | [chdir.c](src/chdir.c) | Change directory or select a drive by letter |
| 3A7F:007A | [filelist.c](src/filelist.c) | Collect drive labels, directories and matching files, then optionally sort by name or extension |
| 3A7F:040D | filelist.c | Clear the tags and release the pointer array |
| 3A7F:0454 | [getdir.c](src/getdir.c) | Copy the current directory of a requested drive into a far buffer |
| 3A7F:0493 | [remove.c](src/remove.c) | Delete a file and return success as 1 |
| 3A7F:04CB | [rename.c](src/rename.c) | Rename a file and return success as 1 |
| 3A7F:0522 | [drive.c](src/drive.c) | Query DOS and MSCDEX for fixed, removable, remote and CD-ROM drives |

BCC compiles the six modules under the shared name `FILES.C`. Only the
drive probe uses inline assembly. Paths retain the original 80-byte near
buffers. Borland's `remove` and `unlink` have identical code in `CM.LIB`,
so the name chosen for the runtime entry at 0000:2036 is inferred.

The file picker tracks the active list in [segment 44D6](#segment-44d6-is-complete).
The verifier also checks all 24 bytes of literals at DS:4288 through DS:429F,
including the repeated path separator and wildcard.

### Segment 3AD7 is complete

FBOV index 25 spans 3AD7:000F through 3AD7:1896 inclusive. All 25
routines, 6,280 bytes and 63 ordered MZ relocation records match.
The SHA-256 of the linked segment is
`8d289e9eb6b21eea831e7a21fd3b6b6d7c0b389d8eb1fbc93940117fa69177fe`.
The verifier also checks 75 bytes at DS:58F8 through DS:5942, including
two ordered far callback relocations and the near bit reader pointer.

| Entry | Source | Behavior |
| --- | --- | --- |
| 3AD7:000F | [vqt.c](src/vqt.c) | Acquire the bit stream, split rectangles recursively and handle flips |
| 3AD7:0350 | [vqtleaf.c](src/vqtleaf.c) | Draw transparent raw, solid or palette-indexed rectangles |
| 3AD7:0595 | [vqtdraw.c](src/vqtdraw.c) | Select the clipped or direct pixel writer and restore drawing state |
| 3AD7:066E | [frload.c](src/frload.c) | Read SCN and VQT frames, assign formats and handle the legacy fallback |
| 3AD7:09CC | frload.c | Release or count a null-terminated frame list |
| 3AD7:09FC | frload.c | Check visibility and dispatch bitmap and tile drawing by format |
| 3AD7:0AFE | [vqtfile.c](src/vqtfile.c) | Read a 320×200 VQT screen and stage large reads through a near buffer |
| 3AD7:0D46 | [vqtexp.c](src/vqtexp.c) | Expand consecutive frames, retaining unused input between refills |
| 3AD7:105E | [vqtfast.asm](src/vqtfast.asm) | Extract bits and decode opaque rectangles directly to planar VGA |
| 3AD7:1495 | vqtfast.asm | Copy pixel buffers and decode opaque rectangles to linear frame memory |

The six C modules share the name `FRAMES.C` and use Borland register
variables and inline assembly with `-c -mm -2- -Od -G -Z`. The first
three also use `-B` to pass through TASM. This reproduces the ascending
fixups in the direct decoder. The other three use BCC's object writer.
The two opaque decoders share TASM macros for quadrant traversal, bit
extraction and palette handling.

In `draw_vqt`, the original code saves the low four address bits but
passes DX from `CWD` to `open_vqt`. For segments below 8000h, decoding
therefore starts at offset zero in the adjusted segment. The rebuild
preserves this behavior. The installed `RESOURCE.001` contains 467 BMP
chunks with 3,054 frames using SCN and OFF. Standalone DOS tests used
the eight frames in `PART0.BMP` for the offset path and synthetic VQT
input for the recursive decoder, transparency, flips and expansion.
The bank and video driver routines now link to segment 0ADD.

### Segment 3C60 is complete

FBOV index 26 spans 3C60:0008 through 3C60:3FA0 inclusive. All 110
routines, embedded data and tables match across 16,281 bytes, with SHA-256
`96be7a4a100f4df32092561e4c80bddf582629c95509c9147690cc052d8a77cd`.
The link preserves the encoding and order of all 85 MZ relocation
records. The installed and CD versions differ inside the channel
allocator at 3C60:1573–1595. This reconstruction targets the installed one.

| Entry | Source | Role |
| --- | --- | --- |
| 3C60:020D | [seq.asm](src/seq.asm) | Dispatch commands using the resident queue and channel maps at CS:0008 |
| 3C60:0D9A | seq.asm | Allocate physical channels by priority and restore controller state |
| 3C60:193E | seq.asm | Advance fades, samples and MIDI tracks on timer ticks |
| 3C60:2175 | seq.asm | Replace the device directory with track offsets and mark the prepared header |
| 3C60:224F | seq.asm | Marshal C arguments for the register-based sequencer |
| 3C60:2403 | [patch.c](src/patch.c), [drivers.c](src/drivers.c) | Load SSM patches and initialize music and sample devices |
| 3C60:2630 | [voices.c](src/voices.c), [voice.c](src/voice.c) | Match sounds to playback records and allocate seven reusable effect voices |
| 3C60:290E | [score.c](src/score.c) | Select the device, sort track descriptors and copy a filtered score |
| 3C60:2F56 | [drvfx.c](src/drvfx.c) | Start and stop linked voices and pooled effects |
| 3C60:31AE | [dac.asm](src/dac.asm) | Bind the sample driver and handle normal and timer-side calls |
| 3C60:32E3 | [release.c](src/release.c), [drvstop.c](src/drvstop.c) | Stop playback and unlink matching sound entries |
| 3C60:35C3 | [drvlevel.c](src/drvlevel.c) | Control volume and query the signed sequence signal |
| 3C60:3687 | [drvload.c](src/drvload.c), [sndentry.c](src/sndentry.c) | Read the bank index and load one or all sounds |
| 3C60:394B | [drvplay.c](src/drvplay.c) | Iterate by ID or type and start or defer playback |
| 3C60:3C20 | [drvstart.c](src/drvstart.c), [drvend.c](src/drvend.c) | Install and remove timer callbacks and release owned resources |
| 3C60:3F6F | [resize.asm](src/resize.asm) | Round the allocation to paragraphs for DOS function 4Ah |

The 17 C modules share the filename `DRIVER.C` and use Borland register
variables and inline assembly with `-mm -2- -Od -G -Z`. The playback
module also uses `-B` for the short immediate form of OR. The sequencer
uses TASM's `nosmart` locally for full-width channel masks. The four
score dispatch words at 2ACF share a public with the track-list cleanup
code at 2AD7. Keeping both in the same object preserves the original
ordering of fixups across the score reader.

[driver.h](src/driver.h) describes the 378-byte voice and 20-byte bank
entry. The 237 initialized bytes at DS:5944–5A30 include the SSM templates,
14 tag pointers and strings, a default rate of 11,025 Hz and 65 volume
levels. The level routine clamps the index to 63, so it reaches 125 even
though the table ends with 127.

A standalone DOS test used simulated music and sample drivers to check
dispatch, volume clamping, timer ticks and both DAC entry points. A
synthetic score with out-of-order tracks exercised device selection,
sorting, copying, cleanup and rejection of unsupported devices. The
timer and stream services link to segment 0ADD.

### Segment 405A is complete

FBOV entries 27 and 28 have zero length. Entry 29 spans 405A:0002
through 405A:1254 inclusive. All 4,691 bytes and all 29 MZ relocation
records match in order. The segment SHA-256 is
`6298c115b6d9f048b8af94e66020274eabce794895f1d423262cce7168ee5087`.

[The OMF reader](tools/bc40/runtime.py) extracts the original object
records from the supplied Borland C++ 4.0 `OVERLAY.LIB` in
`Disk20.img` → `XLIB16.PAK`. [The build](tools/rebuild.py) passes those
objects to TLINK 6.00 in the following order. The repository contains
neither the library nor extracted objects.

| CS range | Library member | Bytes | Relocations | Role |
| --- | --- | ---: | ---: | --- |
| 0002–08E7 | OVRMAN | 2,278 | 15 | Locate the executable, initialize the manager, load overlays and check return addresses |
| 08E8–0D23 | OVRSWAP | 1,084 | 6 | Initialize expanded or extended memory and swap overlays |
| 0D24–0D7E | OVRUSER | 91 | 5 | Prepare the overlay heap and run initialization at startup |
| 0D7F–1252 | OVRDETEC | 1,236 | 3 | Detect and release EMS and extended memory, copy extended memory blocks |
| 1253–1254 | OVRDATA | 2 | 0 | Provide default near and far returns |

`main` calls `__OvrInitEms` at 405A:08E8. The runtime also calls
`__OvrPrepare` at startup and `__OvrExit` at shutdown through the
six-byte records at DS:61A6 and DS:61D6. The game overrides the library's
zero buffer default with 0x500 paragraphs (20 KiB) at DS:034C.
OVRHALT and OVRHP supply the error handler and far return in segment 0000.

The overlay manager shares its state and segment directory in
[segment 44D7](#segment-44d7-is-complete).

### Segment 417F is complete

FBOV entry 30 spans 417F:0005 through 417F:0AB1 inclusive. All 2,733
bytes and all 75 MZ relocation records match in order. The segment
SHA-256 is `b5d20862eabef715753448bff5c37e8e4af6cab08666072911d6d093c9fbe331`.

TLINK links three unmodified members of Borland's medium-model
`CM.LIB` from `Disk18.img` → `MLIB.PAK`. Their `_TEXTC` contributions
include 19 public routines and the associated type information.
[The build](tools/rebuild.py) names the last object `CSTRINGS.OBJ`
to keep it separate from the game's [strings.c](src/strings.c) in 33D1.

| CS range | Library member | Bytes | Relocations | Role |
| --- | --- | ---: | ---: | --- |
| 0005–00D2 | ctor2.cpp | 206 | 6 | Copy a string and increment its shared reference count |
| 00D3–02C1 | ctor3.cpp | 495 | 13 | Construct a string from a character pointer |
| 02C2–0AB1 | strings.cpp | 2,032 | 56 | Destroy strings, check indices, manage storage, splice text and set defaults |

The same members supply 712 bytes of exception helpers and tables at
0000:9E6A through 0000:A131, with 31 ordered relocations. The 102 bytes
at DS:6138 through DS:619D hold six settings and three copies of
`String reference out of range`. The string runtime calls the standard
`malloc` and `free` at 0000:3226 and 0000:3157. The game calls separate
[near heap wrappers](src/resfile.c) at 0000:127A, 12BF and 130C.
They free allocations whose end would exceed the near heap limit set by `_stklen`.

### Segment 422B is complete

FBOV entry 31 spans 422B:0000 through 422B:1147 inclusive. All 4,424
bytes and all 20 ordered MZ relocation records match. The segment SHA-256
is `e816a30babca76a18db6aee40efbd248d4935edf1aa96d61b8bd2d0916b8531f`.

BCC compiles four C modules into the shared far data segment
`CLASSES_TEXT` with `-zC_TEXT -zRCLASSES_TEXT -zTFAR_DATA -zS -a1`.
The [widget classes](src/classes.c) and [text styles](src/fxstyle.c)
use separate objects so TLINK emits the 18 class relocations before the
two style relocations. Only the draw methods are set in these styles.
[Registration](src/style.c) fills the other callbacks at runtime.

| Offset | Contents | Used by |
| --- | --- | --- |
| 0000 | 50 [cursor hotspots](src/cursors.c) populated from CURSOR.RES | 1436 and 0A1F |
| 00D0 | Class count and six 18-byte records | 226E and 3908 |
| 0140 | Shadow and highlight styles | 1FAD |
| 0180 | Control text box | Overlay 50 |
| 01A0 | Tooltip widget | Overlay 51 |
| 01D0 | Menu text box | Overlay 52 |
| 01F0 | Inventory order and ten visible slots | Overlay 53 |
| 04A0 | File indices and DOS path | Overlay 55 |
| 05F0 | Text box and 16 part choices | Overlay 61 |
| 0670 | Hint count, eight 261-byte hints and eight widgets | Overlays 65 and 69 |
| 0FE0 | Player settings and puzzle progress, including 250 status bytes | Overlay 67 |
| 1120 | Guided tour input widget | Overlay 75 |

The [overlay data](src/ovstate.c) uses field names and types inferred
from reads, writes and record strides in the overlay code. Overlay 53
scans a list of 280 part IDs terminated by `-1`. IDs 63, 203, 205, 271
and 280 each appear twice. The code keeps the original order. Overlay
67 reads the last two words of the packed progress record at offsets
111B and 111D.

### Segment 4340 is complete

FBOV entry 32 spans 4340:0000 through 4340:100F inclusive. All 4,112
bytes match and the segment contains no MZ relocation records. Its SHA-256
is `d7af8f8bddfd8b18ae03171150ad5c100f8c114c81cff5031c581e1164f18593`.

[Bitmap state](src/bmpstate.c) starts with 50 two-byte EMS handles.
Bank zero is unused. Twelve zero bytes separate the handles from the
500 [bitmap cache slots](src/bitmap.h) at offset 0070. Each slot contains
a four-byte far pointer to a frame list, a flags word and a frame count.
BCC places the arrays in `BMPSTATE_TEXT` with
`-zC_TEXT -zRBMPSTATE_TEXT -zTFAR_DATA -zS -a1`.

Both arrays start at zero. The [tests](tools/test_rebuild.py) also check
the symbol offsets in the link map and the 36 segment references from
2F91. Seventeen use a two-byte index stride for handles and nineteen
use an eight-byte stride for cache slots.

### Segment 4441 is complete

FBOV entry 33 spans 4441:0000 through 4441:007E inclusive. All 127
bytes match and the segment contains no MZ relocation records. Its SHA-256
is `57b24de9a4c34d3b089ef0af4c9138f3729faefd611ed32b54cb3adeef421b6a`.

BCC compiles [mstate.c](src/mstate.c) with
`-zC_TEXT -zRMSTATE_TEXT -zTFAR_DATA -zS -a1`. The [tests](tools/test_rebuild.py)
check the offsets of all 27 symbols in the link map. Segment 30FC has
165 references to 4441 in the mouse routines and 26 in the ILBM writer.

| Offset | Bytes | Contents |
| --- | ---: | --- |
| 0000 | 4 | Click timeout of four timer ticks and keypad step of four pixels |
| 0004 | 36 | Two cursor page records with saved background pointers |
| 0028 | 16 | Two button records with click counts and timers |
| 0038 | 32 | Cursor frames, hotspots, palette, locks, button bits and display flags |
| 0058 | 8 | Zero bytes of unknown purpose before the next paragraph |
| 0060 | 25 | Five null-terminated tags, `FORM`, `ILBM`, `BMHD`, `CMAP` and `BODY` |
| 0079 | 6 | Color count, plane count and capture height |

The [ILBM writer](src/ilbm.c) passes four bytes of each tag to
`iff_write`. Byte alignment keeps the final three words at 0079, 007B
and 007D without padding after the last terminator.

### Segment 4449 is complete

FBOV entry 34 spans 4449:0000 through 4449:000D inclusive. All 14
bytes match and the segment contains no MZ relocation records. Its SHA-256
is `e7ecebbc590bc88b3761fa6cd03d749f87463dabb67021a5c6768c25ec68b3f2`.

BCC compiles [chstate.c](src/chstate.c) with
`-zC_TEXT -zRCHSTATE_TEXT -zTFAR_DATA -zS -a1`. The three objects start
at zero. The [writer](src/chunk.c) and the arrays share a
[two-level nesting limit](src/chstate.h).

| Offset | Bytes | Contents |
| --- | ---: | --- |
| 0000 | 2 | Number of open chunks |
| 0002 | 4 | One 16-bit child flag per level |
| 0006 | 8 | One 32-bit payload start position per level |

The [tests](tools/test_rebuild.py) check the linker map and the indexing
instructions at the 18 references from 336B. Ten occur in `begin_chunk`,
which marks the parent when a nested chunk opens. Eight occur in
`end_chunk`, which uses the flag to set bit 31 of the stored length.

### Segment 444A is complete

FBOV entry 35 spans 444A:0000 through 444A:040B inclusive. All 1,036
bytes and six ordered MZ relocation records match. The segment SHA-256
is `f36d26c4c83f28df6e163b81a27f4f2320c85818a802afb719711b062cb272d2`.

BCC compiles [tstate.c](src/tstate.c) and [defstyle.c](src/defstyle.c)
with `-zC_TEXT -zRTSTATE_TEXT -zTFAR_DATA -zS -a1`. The [shared header](src/tstate.h)
defines the line and style limits used by the arrays and their callers.

| Offset | Bytes | Contents |
| --- | ---: | --- |
| 0000 | 16 | String table and rotating buffer state, including four reserved bytes |
| 0010 | 200 | 50 far pointers to line starts |
| 00D8 | 24 | Last text box |
| 00F0 | 14 | Cached layout |
| 00FE | 2 | Null-terminated space for measuring gaps between words |
| 0100 | 752 | 25 style records of 30 bytes each and two reserved bytes |
| 03F0 | 28 | Six default method pointers and one reserved doubleword |

Segment 33D1 references this data 26 times for string resources,
18 times for layout and 27 times for styles. The default methods point
back to 33D1 for drawing, caret rendering, character width and height,
and string width and height. Compiling the default style separately
keeps its six fixups in one OMF record. TLINK emits the relocation
words in descending order from 0406 to 03F2.

### Segment 448B is complete

FBOV entry 36 spans 448B:0000 through 448B:000D inclusive. All 14
bytes match and the segment contains no MZ relocation records. Its SHA-256
is `96e85f0c47b243d259cdffc7fd294fca0e6796fae1a8562302b4e4daee4b0887`.

[animcmd.h](src/animcmd.h) defines both the opcode order and the
lengths used by [animsize.c](src/animsize.c). BCC places the table
outside DGROUP with `-zC_TEXT -zRANIMSIZE_TEXT -zTFAR_DATA -zS -a1`.
Each length includes the opcode word itself.

| Opcode | Command | Words |
| ---: | --- | ---: |
| 0 | End frame | 1 |
| 1 | End animation | 1 |
| 2 | Draw bitmap | 6 |
| 3 | Draw box | 7 |
| 4 | Draw line | 6 |
| 5 | Play sound | 2 |
| 6 | Stop sound | 2 |

The [tests](tools/test_rebuild.py) check all five table references
in 35E3. When the installed `game/RESOURCE.001` is available, they
walk its 433 animation streams using the rebuilt table and check all
5,583 frame offsets and the final animation markers. The archive uses
opcodes 0 through 5. The handler at 35E3:0686 confirms that opcode 6
passes one sound ID to `halt_sound`.

### Segment 448C is complete

FBOV entry 37 spans 448C:0000 through 448C:0473 inclusive. All 1,140
bytes match and the segment contains no MZ relocation records. Its SHA-256
is `9c98ffc00602e70d0b88a8166de3fccd9d294aea983817f5dcb0e4adb43885d0`.

BCC compiles [estate.c](src/estate.c) with
`-zC_TEXT -zRESTATE_TEXT -zTFAR_DATA -zS -a1`. The [shared header](src/estate.h)
defines the array lengths used by the data and the routines in 36A0.

| Offset | Bytes | Contents |
| --- | ---: | --- |
| 0000 | 1,024 | 512 initially empty widget ID slots in tab order |
| 0400 | 2 | Source index A, initially 24 |
| 0402 | 2 | Destination index B, initially 55 |
| 0404 | 112 | 56 initial unsigned 16-bit words |

[Keyboard navigation](src/actions.c) accounts for 11 references from
36A0. The other eight belong to [random_word](src/random.c), which adds
entry A to entry B modulo 65,536, returns the updated word and advances
both indices modulo 56. The first call returns `0xEA0B` and wraps B to
zero. The [tests](tools/test_rebuild.py) check the table against outputs
from a standalone Borland DOS build over two passes through the array.

### Segment 44D4 is complete

FBOV entry 38 spans 44D4:0000 through 44D4:0019 inclusive. All 26
bytes match and the segment contains no MZ relocation records. Its SHA-256
is `659d36ca563ba4622daabb36a71dafaf6060cdcbf89bb12e75426198496d272c`.

BCC compiles [edstate.c](src/edstate.c) with
`-zC_TEXT -zREDSTATE_TEXT -zTFAR_DATA -zS -a1`. The active editor uses
one zero-initialized [EditState](src/iface.h) record. Grouping the fields
lets BCC reuse segment register loads.

| Offset | Bytes | Contents |
| --- | ---: | --- |
| 0000 | 6 | Saved font, style and color, restored when capture ends |
| 0006 | 8 | Current and previous caret positions as far pointers into the text |
| 000E | 6 | Redraw counters for focus changes, text edits and caret movement |
| 0014 | 6 | Caret X, Y and height |

The [tests](tools/test_rebuild.py) check 30 references from `edit_event`
and six from `draw_edit` in [editbox.c](src/editbox.c). At 226E:0605,
[edit_goal](src/goalbar.c) loads 44D4 once to check both the focus and
text counters. The tests also check seven fixups in the rebuilt
`paint_editor` routine in overlay 50.

### Segment 44D6 is complete

FBOV entry 39 spans 44D6:0000 through 44D6:0003 inclusive. All four
bytes match and the segment contains no MZ relocation records. Its SHA-256
is `df3f619804a92fdb4057192dc43dd748ea778adc52bc498ce80524c014b81119`.

BCC compiles [fstate.c](src/fstate.c) with
`-zC_TEXT -zR_FARDATA -zTFAR_DATA -zS -a1`. The [file_names](src/files.h)
far pointer starts with both its offset and segment set to zero.
[tag_names](src/tags.c) builds a null-terminated array of far pointers
to the strings owned by tag group 5FC2.

The [tests](tools/test_rebuild.py) check all five references from
[3A7F](src/filelist.c). At 0087 and 02B4, `list_files` checks for an
outstanding list and saves the new pointer if the slot was free. At 0411,
0429 and 0440, `free_file_list` checks the pointer, passes it to
`deallocate` after clearing the tags, and resets both words to zero.

### Segment 44D7 is complete

FBOV entries 40 and 41 have zero length. Entry 42 spans 44D7:0000
through 44D7:049F inclusive. All 1,184 bytes and 96 ordered MZ relocation
records match. The segment SHA-256 is
`1199ec0c60b370f28db6138e03a772e6cd2f88db76602aaa5e923da803de17d7`.

The first 416 bytes come from Borland's `OVERLAY.LIB` and paragraph
alignment. TLINK 6.00 generates the remaining 768 bytes in `_EXEINFO_`.
The ranges below include trailing alignment bytes.

| Offset | Source | Contents |
| --- | --- | --- |
| 0000–002F | OVRMAN, OVRSWAP, OVRDETEC | INT 3Fh handler pointer, swap state and `VDISK` signature |
| 0030–007F | OVRDAT | EMS and XMS state, six descriptor table entries |
| 0080–010F | OVRDATA | Swap and exit callbacks, hook, backlink and 128-byte filename buffer |
| 0110–012F | OVRDATA | [44E8 overlay state](#segment-44e8-is-complete) and two alignment bytes |
| 0130–014F | OVRDAT | [Extended memory](#segment-44ea-is-complete) and [expanded memory](#segment-44eb-is-complete) records, 16 bytes each |
| 0150–019F | OVRDAT | [VDISK record and boot handler](#segment-44ec-is-complete) |
| 01A0–048F | TLINK | 94 eight-byte segment records in [44F1](#segment-44f1-is-complete) |
| 0490–049F | TLINK | `tim.exe` in a 12-byte field followed by November 8, 1994 |

Two relocations adjust the handler at 405A:04F1 and the default hook at
0000:13F0. The remaining 94 adjust the first word of each directory row.
TLINK encodes those sites relative to 44F1 in ascending order. The
[verifier](tools/rebuild.py) also follows the FBOV trailer's file pointer.
The directory starts at file offset 4A310, corresponding to load offset 44F10.

The [layout generator](tools/layout.py) keeps the directory length stable
by aligning existing segments and merging empty C code sections into
`_TEXT`. TLINK creates all 34 resident stubs with 311 entries. The entire
112,512-byte overlay payload matches TIM2.EXE at 54250–6F9CF. Its SHA-256 is
`b2730491ea79e735e29706b817befc44af61a0b66d5e456eec9ee6e775c250c8`.

### Segment 44E8 is complete

FBOV entry 43 names `_STUB_` within the 44D7 overlay group. Its flag
is 4 and its end word is FFFF. The OVRDATA object and TLINK map give
the actual length of 30 bytes, spanning 44E8:0000 through 44E8:001D
(file offsets 4A280–4A29D). All 30 bytes match with no internal MZ
relocations. The SHA-256 is
`d1b16bd678b107252dbe9eba9ce81066202ffdc27ee13e2c1c717204acab520d`.

Borland's `OVERLAY.LIB` supplies zeroed storage. TLINK writes the
`CD 3F` instruction at `__OVRTRAP__`. The remaining 28 bytes start at
zero. The same record is accessible at 44D7:0110, so its bytes count
only once in the verified total.

| Offset | Bytes | Contents |
| --- | ---: | --- |
| 0000 | 2 | INT 3Fh overlay trap |
| 0002 | 2 | Memory swap flag |
| 0004 | 4 | Overlay file base |
| 0008 | 4 | Retry size and minimum heap size |
| 000C | 4 | Trap count and probation value |
| 0010 | 4 | Heap pointer and code list head |
| 0014 | 4 | Heap origin and end |
| 0018 | 6 | DOS handle, load count and loaded list head |

The [tests](tools/test_rebuild.py) check all 14 public offsets.
At 405A:02A9, `__InitModules` loads the segment to link the code list
through offset 0012. At 405A:073B the loader uses it to append a stub
to the loaded list through offset 001C. The third reference is the
directory row at 44F1:0158. The [verifier](tools/rebuild.py) checks that
row separately and leaves the two alignment bytes to the 44D7 check.

### Segment 44EA is complete

FBOV entry 44 identifies `_EXTSEG_`, the extended memory record from
the OVRDAT member of Borland's `OVERLAY.LIB`. The object and TLINK map
give its length as 16 bytes. All bytes at 44EA:0000 through 44EA:000F
(file offsets 4A2A0–4A2AF) match, with no internal MZ relocations.
The SHA-256 is
`374708fff7719dd5979ec875d56cd2286f6d3cf7ec317a3b25632aab28ec37bb`.

The record starts zeroed. Its public symbol `__ExtRec` at 44D7:0130
refers to the same storage. At 405A:0B6F, `__OvrInitExt` uses that
group offset to initialize the first three fields.

| Offset | Bytes | Contents after initialization |
| --- | ---: | --- |
| 0000 | 4 | Start address of the extended memory buffer |
| 0004 | 4 | Exclusive limit, equal to the start plus the buffer size |
| 0008 | 4 | Next allocation address, initially the start |
| 000C | 2 | Offset of the overlay read routine at 405A:0BFB |
| 000E | 2 | First cached overlay's segment, initially zero |

The [tests](tools/test_rebuild.py) check both references to the segment
paragraph. The swap routine uses it at 405A:0BCD to pass the record to
the allocator at 405A:0C2B. The directory row starts at 44F1:0160.
An isolated DOSBox-X test with a simulated overlay confirmed that a
seven-byte allocation advances the cursor from `0x0010FFFC` to
`0x00110004` and links the overlay into the list.

### Segment 44EB is complete

FBOV entry 45 identifies `_EMSSEG_`, the expanded memory record from
the OVRDAT member of Borland's `OVERLAY.LIB`. TLINK places `__EmsRec`
at 44D7:0140, the same address as 44EB:0000. All 16 bytes at file
offsets 4A2B0–4A2BF match. The record starts zeroed and contains no
MZ relocation records. Its SHA-256 is
`374708fff7719dd5979ec875d56cd2286f6d3cf7ec317a3b25632aab28ec37bb`.

At 405A:0977, `__OvrInitEms` selects the record by its group offset.
It converts the first logical EMS page and page count to byte offsets
using 16 KiB per page.

| Offset | Bytes | Contents after initialization |
| --- | ---: | --- |
| 0000 | 4 | First page number multiplied by 16,384 |
| 0004 | 4 | Exclusive limit, equal to the start plus the page count times 16,384 |
| 0008 | 4 | Next allocation offset, initially the start |
| 000C | 2 | Offset of the EMS read routine at 405A:0A48 |
| 000E | 2 | First cached overlay's segment, initially zero |

The [tests](tools/test_rebuild.py) check both references to 44EB.
The swap routine passes the paragraph at 405A:09C9 to the allocator
at 405A:0C2B. The directory row starts at 44F1:0168.
An isolated DOSBox-X test wrote and read back 16,391 bytes of synthetic
overlay data across EMS pages 3 and 4. The allocator rounded the length
up to an even number and advanced the cursor from `0xC000` to `0x10008`.

### Segment 44EC is complete

FBOV entry 46 identifies `_VDISKSEG_` at 44D7:0150. All 80 bytes from
44EC:0000 through 44EC:004F (file offsets 4A2C0–4A30F) match, with no
internal MZ relocations. The segment SHA-256 is
`9f220bf61cf8212c797b3e6c58560952a52430a2f9da5121dd229e08bb1292d8`.

The [verifier](tools/rebuild.py) checks the 68-byte contribution from
OVRDAT in Borland's `OVERLAY.LIB` and the 12 zero bytes TLINK adds
before `_EXEINFO_`. The object's single offset fixup at 0042 resolves
to 002F within this segment.

| Offset | Bytes | Contents |
| --- | ---: | --- |
| 0000 | 18 | Zeroes at the start of `__FakeVdisk` |
| 0012 | 11 | `VDISK FAKE` and a terminating zero |
| 001D | 15 | Zeroes |
| 002C | 3 | Exclusive end of reserved extended memory, initially zero |
| 002F | 4 | Saved INT 19h vector, initially zero |
| 0033 | 7 | Zeroes except for 01 at 0037 |
| 003A | 3 | Start of reserved extended memory, initially zero |
| 003D | 2 | Zeroes |
| 003F | 5 | `__BootHandler` jumps through the saved far pointer at CS:002F |
| 0044 | 12 | Paragraph alignment |

When XMS is unavailable, the overlay manager uses this record to mark
reserved memory. The [tests](tools/test_rebuild.py) check the segment
references in 405A at 1106 and 1128 during setup and at 1188 during
cleanup, plus the directory row at 44F1:0170. Cleanup restores the saved
vector only if the current vector still points into segment 44EC.

An isolated DOSBox-X test with synthetic addresses verified the 24-bit
bounds. The detection routine recognizes the first five signature bytes
and raises the available memory start to the recorded limit when needed.
It preserves a higher start and ignores a missing signature.

### Segment 44F1 is complete

FBOV entry 47 identifies `_EXEINFO_`, the final member of the 44D7
overlay group. TLINK generates all 768 bytes at 44F1:0000 through
44F1:02FF (file offsets 4A310–4A60F). The bytes and all 94 MZ
relocation records match in order. The SHA-256 is
`eeade43c9e8605cb38dd21bb90664e7c20de784f03608c807dd89f91e6e48b5d`.

| Offset | Bytes | Contents |
| --- | ---: | --- |
| 0000 | 752 | `__SEGTABLE__`, 94 rows of four 16-bit words each |
| 02F0 | 12 | `__SEGTABEND__` and `__EXENAME__`, `tim.exe` followed by five zero bytes |
| 02FC | 4 | `__EXEDATE__`, day 8, month 11 and 16-bit year 1994 |

Each row contains the segment paragraph, end offset, flags and start
offset. DOS relocates the first word of each row, including the
directory's own row at 0178. The [verifier](tools/rebuild.py) checks
that the FBOV trailer points to this segment and that the rows plus
the name and date fill it exactly.

The overlay manager uses 44F1:02F0 as the default filename at 405A:0033.
Its lookup loop at 405A:043F uses byte offsets into the directory to
resolve overlay fixups. An isolated DOSBox-X test ran the rebuilt loop
with all 3,070 fixup indices from the 34 original overlays. All resolved
to the expected relocated paragraphs across 58 distinct rows. The
[regression tests](tools/test_rebuild.py) repeat the directory lookups
with a simulated DOS load address.

### Segment 4521 is complete

FBOV row 48 marks the zero-length `_1STUB_` at 4521. Row 49 describes
the first overlay. Its resident stub at 4521:0000–008D contains a 32-byte
header and 22 five-byte entries. Each entry contains `INT 3Fh`, a 16-bit
offset into the loaded overlay and a zero byte. The 43 direct calls from
resident code use eight of these entries.

All 29 routines in [motion.asm](src/motion.asm) match. The first column
gives offsets within the loaded code. The second gives the entry offset
in the resident stub. Seven private helpers have no stub entry.

| Code | Stub | Inferred routine |
| --- | --- | --- |
| 0000 | 002A | `run_machine` |
| 014A | 0025 | `begin_run` |
| 017E | 0020 | `end_run` |
| 01B4 | 0089 | `environment_forces` |
| 01EE | 0084 | `relative_acceleration` |
| 0272 | 007F | `update_part_forces` |
| 02F5 | 007A | `limit_velocity` |
| 035F | 0075 | `apply_acceleration` |
| 03DE | 0070 | `integrate_position` |
| 04CE | — | `material_properties` |
| 0522 | 006B | `slide_contact` |
| 084B | 0066 | `bounce_contact` |
| 0A5D | 0061 | `collide_pair` |
| 0FA3 | — | `motion_delta_xy` |
| 0FC0 | — | `swept_bounds` |
| 104B | — | `candidate_bounds` |
| 1092 | — | `continuous_contact` |
| 117B | — | `travel_angle` |
| 11A1 | 0057 | `angle_quadrant` |
| 11CA | — | `classify_edge` |
| 1219 | 005C | `resolve_motion` |
| 1520 | 0052 | `test_candidate_edges` |
| 18AC | 004D | `test_moving_edges` |
| 1C6B | 0048 | `step_machine` |
| 2113 | 0043 | `move_part` |
| 2353 | 003E | `respond_to_contact` |
| 24A1 | 002F | `goal_index` |
| 24F8 | 0039 | `reset_goal_timer` |
| 2503 | 0034 | `check_goals` |

TASM assembles the routines. BCC compiles the 38 bytes of shared data
at DS:0456–047B in [runstate.c](src/runstate.c). Before linking,
[overlays.py](tools/overlays.py) orders the OMF public definitions and fixups
to reproduce Borland's stub and fixup order. The fixup runs suggest five
compilation units beginning at 0000, 01B4, 0FA3, 1C6B and 24A1. The tool
checks that the instruction bytes, fixup sites and targets stay unchanged.
TLINK shortens 21 far calls to local calls with a leading NOP, producing
54 local calls in total.

The complete 10,704-byte payload at 54250–56C1F includes 10,402 bytes
of code, 125 ordered fixup words and 52 bytes of padding. Its SHA-256 is
`dae6af55b7ca1917d2a970b00c599b0a2bfd41f6667651dc2981a343dda61028`.
An isolated DOSBox-X probe exercised velocity limits, angle boundaries,
environment forces and goal timing. Checking an empty goal list advances
the timer.

### Segment 452A is complete

FBOV row 50 describes a 122-byte resident stub at 452A:0000–0079.
All 18 routines in [dialog.asm](src/dialog.asm) have resident entries.
The code starts at offset 29D0 in the FBOV payload, immediately after
the aligned motion overlay. All 7,085 bytes match, including four jump
tables with 45 destinations.

| Code | Stub | Inferred routine |
| --- | --- | --- |
| 0000 | 006B | `load_dialog_resources` |
| 0078 | 0066 | `release_dialog_resources` |
| 00D4 | 0061 | `notify_control` |
| 0117 | 0057 | `wait_dialog` |
| 029A | 002A | `dialog_event` |
| 02CA | 005C | `control_text` |
| 0650 | 0020 | `load_control` |
| 0764 | 004D | `paint_editor` |
| 0BA9 | 0052 | `paint_control` |
| 0FFC | 0048 | `paint_underlay` |
| 1145 | 0043 | `show_dialog` |
| 17A9 | 0025 | `nearest_root` |
| 1821 | 0075 | `close_dialog` |
| 1A23 | 0070 | `clear_widget_damage` |
| 1A55 | 003E | `run_dialog` |
| 1AB2 | 0034 | `disable_group` |
| 1AF3 | 0039 | `enable_group` |
| 1B34 | 002F | `set_default_widget` |

TASM assembles the routines. BCC compiles [dlgdata.c](src/dlgdata.c)
at DS:31E6–3253, including the font pointers, adjustment and tab order
tables, and resource names. The six widget classes at 422B use the
resident entries for loading controls and painting controls or editors.

The 156 ordered fixups cover 139 far calls, nine references to the
control text box in 422B, seven to editor state in 44D4 and one callback
segment. At code offset 01B0, `wait_dialog` passes the address of the
third stub entry to `dispatch_events`. Its offset is 002A even though
`dialog_event` starts at 029A within the loaded overlay. The assembly
uses the original full-width PUSH for that stub offset.

The 7,408-byte payload at 56C20–5890F includes the code, 312 bytes of
fixups and 11 padding bytes. Its SHA-256 is
`5a82b8aec6ddf7fc58d4c0ab1b86cef47d540e3f16e6ea422e1a928222d74f31`.
An isolated DOSBox-X probe used synthetic widgets and substitutes for
four resident calls. It checked button and cancel results, square root
rounding, sibling flags, default selection and clearing dirty widgets.

### Segment 4532 is complete

FBOV row 51 describes a 62-byte resident stub at 4532:0000–003D. All six
routines in [tooltip.c](src/tooltip.c) compile directly from C with
`bcc -c -mm -2 -O -G -Z -Y`. The prototype order controls the stub slots.
TLINK links the BCC object unchanged, including its fixup order.

| Code | Stub | Inferred routine |
| --- | --- | --- |
| 0000 | 0039 | `load_tooltips` |
| 0144 | 0034 | `release_tooltips` |
| 01DE | 002F | `update_tooltip` |
| 03CD | 0025 | `draw_tooltip` |
| 069A | 002A | `reset_tooltip` |
| 06BF | 0020 | `show_tooltips` |

The loader registers widget 65123 at 422B:01A0. With `-Y`, the draw and
event pointers use resident entries 0025 and 002F. These two references,
four references to the widget segment and 42 far calls account for all
48 fixups. [tipdata.c](src/tipdata.c) supplies the DESCRIPT resource
names and two separate page labels at DS:3254–328C. TLINK adds a zero
byte at DS:328D.

The frame update searches enabled widgets in the current group for a
matching description in the string table starting at 5001. A new target
starts a 30-tick delay. The renderer keeps a separate background buffer
for each page. After the seven-byte string prefix, `!` reverses the side
and `@` moves the anchor to the widget edge.

The 2,256-byte payload at 58910–591DF includes 2,145 bytes of code,
96 bytes of ordered fixups and 15 padding bytes. Its SHA-256 is
`59c25879932406f6d663a3e34c8cd353657cbf92e9fe9c8cb6e1606732e35c70`.
An isolated DOSBox-X probe exercised all six routines with synthetic
widgets and substitutes for resident calls. It checked resource reference
counts, the hover delay, edge placement, capture and restoration on both
pages, and the grid of descriptions.

### Segment 4536 is complete

FBOV row 52 describes a 57-byte resident stub at 4536:0000–0038.
All five routines in [menu.c](src/menu.c) compile directly from C with
`bcc -c -mm -2 -O -G -Z -Y`. TLINK uses the resulting object unchanged.

| Code | Stub | Inferred routine |
| --- | --- | --- |
| 0000 | 0020 | `menu_background` |
| 0007 | 0034 | `show_menu` |
| 0135 | 002F | `menu_event` |
| 0506 | 002A | `track_menu_help` |
| 05F2 | 0025 | `draw_menu_help` |

The menu object also supplies 60 bytes at DS:328E–32C9. The ten-word
tab order precedes `MAINMENU.ITF`, `MAINBUTN.BMP`, `SIGNIN.RES` and
`wb`. The [layout generator](tools/layout.py) places the overlay objects
after TIPDATA so the table and strings reach these addresses in DGROUP.

The menu binds three widget callbacks and passes the fourth callback
to `run_dialog`. After unloading the interface, it calls `menu_event`
locally with 10,000 added to the result. A zero result selects the
intro sequence. The switch tables at 04F6 and 04FE handle choices
26010–26013 and 16013–16016. The original sign-in check opens
`SIGNIN.RES` in write mode, which can truncate the file.

The 107 ordered fixups cover 100 far calls, four callback segments and
three references to the text box at 422B:01D0. The complete 1,936-byte
payload at 591E0–5996F contains 1,714 bytes of code, 214 bytes of fixups
and eight alignment bytes. Its SHA-256 is
`7bfb54a394bbc2fcad8a474dabaef11da605c2cecaa1a73a2076f40e342f257d`.

An isolated DOSBox-X probe exercised all five routines with synthetic
widgets and substitutes for external calls. It checked cancellation,
both sign-in file outcomes, timeout handling, mode selection, two-player
initialization, hover boundaries and text box parameters.

### Segment 453A is complete

FBOV row 53 describes a 97-byte resident stub at 453A:0000–0060.
All 13 routines in [partbin.c](src/partbin.c) match with
`bcc -c -mm -2 -O -G -Z -Y -a1`. Twelve compile entirely from C.
In `bin_event`, three inline assembly jumps at 085B, 086F and 088A
preserve the shared return to the menu at 080E. TLINK links the BCC
object unchanged. The declarations in [partbin.h](src/partbin.h)
set the stub order.

| Code | Stub | Inferred routine |
| --- | --- | --- |
| 0000 | 005C | `open_bin` |
| 010F | 0057 | `close_bin` |
| 0154 | 002A | `earlier_type` |
| 0191 | 0052 | `configure_bin` |
| 0340 | 0048 | `bin_event` |
| 08B4 | 004D | `reset_view` |
| 0BFA | 0025 | `bin_input` |
| 0ECF | 0020 | `draw_bin` |
| 0FEC | 0039 | `can_pick_from_bin` |
| 1008 | 0043 | `commit_bin_pick` |
| 1042 | 003E | `remember_bin_pick` |
| 1064 | 002F | `part_icon` |
| 111C | 0034 | `bin_shortcut` |

The bin displays up to ten slots at 422B:0422. In modes 1 and 6,
`reset_view` scans the catalog at 422B:01F0 and filters background
and seasonal parts. In puzzle mode it groups consecutive parts of
the same type and excludes the part being dragged. The jump tables
at 032E, 089A and 1240 select the mode, control and keyboard shortcut.

At DS:32CA the text color byte immediately precedes the target word
at 32CB. The control IDs, tab order, `PARTSBIN.ITF`, `%d` and
`icons%d.bmp` follow. A final alignment byte brings the total to 80
bytes through DS:3319.

The 142 ordered fixups cover 132 far calls, two callbacks and eight
inventory references. The 5,040-byte payload at 59970–5AD1F contains
4,724 code bytes, 284 fixup bytes and 32 alignment bytes. Its SHA-256 is
`f62f4ef13f56fbe6b8922bd43be6830d8dd04480d3748066882a223ca43098ba`.

An isolated DOSBox-X probe exercised all 13 routines with synthetic
widgets and substitutes for external calls. It checked opening and
closing the bin, inventory order, two-player picks, icon selection
and release, paging, a keyboard shortcut, cursor boundaries, drawing
and confirmation of a return to the menu.

### Segment 4541 is complete

FBOV row 54 describes a 67-byte resident stub at 4541:0000–0042.
All seven routines in [panel.c](src/panel.c) compile from C with
`bcc -c -mm -2 -O -G -Z -Y`. The Borland `_AX` extension keeps
the subtraction of 10002 in AX before BX indexes the jump table
at 0700. TLINK links the object unchanged.

| Code | Stub | Inferred routine |
| --- | --- | --- |
| 0000 | 003E | `show_panel` |
| 024B | 0039 | `hide_panel` |
| 0295 | 0020 | `close_panel` |
| 02E7 | 0034 | `panel_event` |
| 0716 | 002A | `lock_parts` |
| 082D | 0025 | `unlock_parts` |
| 0936 | 002F | `set_panel_toggle` |

The control panel reserves 48 pixels on the left of the field. Hiding
it disables the widget group for reuse. Closing it unloads the group.
The panel object supplies 60 bytes at DS:331A–3355, including the initial
`menu_edit` flag, ten control IDs, the tab order, the saved state of
control 10012, `CNTRLPNL.ITF` and one alignment byte.

Both bulk commands traverse list B before list A. Locking skips parts
with either the background or lock bit set. Unlocking visits every
locked part. Each change presents two frames, with bit 0040 of
`flags3` changing between them.

The 2,672-byte payload at 5AD20–5B78F contains 2,433 bytes of code,
112 ordered far call fixups and 15 alignment bytes. Its SHA-256 is
`d0951350319605515ad3292c25a27231a133b048e3c8ebc96c335c27cf76788b`.

An isolated DOSBox-X probe exercised all seven routines with synthetic
widgets, part lists and substitutes for external calls. It checked panel
reuse and unloading, mode changes, event routing, confirmation choices,
toggle refresh and the part flags observed on each frame.

### Segment 4546 is complete

FBOV row 55 describes a 117-byte resident stub at 4546:0000–0074.
All 17 routines in [dosreq.c](src/dosreq.c) match with
`bcc -c -mm -2 -O -G -Z -Y -a1`. Sixteen compile entirely from C.
The page-up macro in `file_event` uses an inline assembly store at
081D and 0A5F. BCC otherwise merges each reset with the corresponding
page-down branch. TLINK links the object unchanged.

| Code | Stub | Inferred routine |
| --- | --- | --- |
| 0000 | 0070 | `file_dialog` |
| 0199 | 0066 | `open_file_box` |
| 034E | 0061 | `close_file_box` |
| 0392 | 005C | `resize_file_box` |
| 04D2 | 0057 | `file_event` |
| 0B60 | 0052 | `list_levels` |
| 111D | 004D | `file_input` |
| 12B1 | 0048 | `draw_files` |
| 164E | 0043 | `draw_file_path` |
| 1751 | 003E | `browse_folder` |
| 1998 | 0039 | `load_selection` |
| 1B01 | 0034 | `save_selection` |
| 1D08 | 002F | `center_file_box` |
| 1D5A | 006B | `suggest_filename` |
| 1E75 | 002A | `file_error` |
| 1F5B | 0025 | `file_spec` |
| 1FAD | 0020 | `create_folder` |

The dialog opens `DOSREQ.RES` in write mode and rebuilds it as string
group 9000. It reads built-in puzzle titles from `LEVELS.INF` when
available and otherwise reads the level header. The drive-type jump
table starts at 110D. The file list and directory browser share the
input and drawing callbacks. A successful load sets the result flag.
A successful save dismisses the dialog without setting that flag.

The 374 bytes at DS:3356–34CB include the resource name, seven bin
button IDs, four tab orders, three widget adjustment tables, string
literals and one alignment byte. Byte alignment places the first
button ID at DS:3361, immediately after the terminated resource name.

The 297 ordered fixups cover 264 far calls, six callback pointers and
27 references to the file indices and path in 422B. The 8,928-byte
payload at 5B790–5DA6F contains 8,263 bytes of code, 594 bytes of fixups
and 71 alignment bytes. Its SHA-256 is
`8d6c14097ed2b4e6e9ea32ddc130846dce7ebb927f8738460fb9cb4012bbf225`.

An isolated DOSBox-X probe exercised all 17 routines with rebuilt string
helpers, synthetic widgets and simulated disk operations. It checked
cancellation, centering, paging, row selection, drawing, load and save
results, parent directory navigation, folder creation and disk errors.

### Segment 454E is complete

FBOV row 56 describes a 57-byte resident stub at 454E:0000–0038.
All five routines in [musicbox.c](src/musicbox.c) match with
`bcc -c -mm -2 -O -G -Z -Y -a1`. Four compile entirely from C.
In `music_event`, Borland's `_AX` extension and two inline `JA`
instructions preserve the comparison flags and register choice.
The jump table at 0578 covers controls 15002–15010. TLINK links
the object unchanged.

| Code | Stub | Inferred routine |
| --- | --- | --- |
| 0000 | 0034 | `show_music_box` |
| 035E | 002F | `music_event` |
| 058A | 002A | `draw_sound_name` |
| 0611 | 0025 | `init_sound_toggle` |
| 0687 | 0020 | `update_volume_bar` |

The dialog reads track names from string group 3001 and effects from
4001. Both previews share a five-iteration countdown. Changing either
selection while the countdown runs updates the pending preview without
restarting the delay. Closing the dialog releases the previous effect.

The 78 bytes at DS:34CC–3519 start with the seven volume settings
0, 3, 5, 8, 10, 13 and 15. The tab order begins at the odd offset 34D3.
The four filenames `MUSICBOX.ITF`, `MUSIC2.RES`, `MUSIC.RES` and
`SOUND.RES` follow, with one final alignment byte.

The 69 ordered fixups cover 65 far calls and four callback pointers.
The 1,888-byte payload at 5DA70–5E1CF contains 1,741 bytes of code,
138 bytes of fixups and nine alignment bytes. Its SHA-256 is
`a87dfc36658f52ec35098312a4579188f3654ca93bd1034edd0b22301e9ae094`.

An isolated DOSBox-X probe exercised all five routines with synthetic
widgets, the rebuilt number parser and simulated audio calls. It checked
preview timing, effect release, selection wraparound, toggle states,
label text and placement, volume limits and volume bar redraws.

### Segment 4552 is complete

FBOV row 57 describes a 42-byte resident stub at 4552:0000–0029.
Both routines in [solved.c](src/solved.c) match entirely from C with
`bcc -c -mm -2 -O -G -Z -Y`. TLINK links the object unchanged.

| Code | Stub | Inferred routine |
| --- | --- | --- |
| 0000 | 0025 | `show_puzzle_solved` |
| 00EB | 0020 | `solved_event` |

After loading `PUZZSOLV.ITF`, the dialog checks the previous solution
status before recording progress. Bin mode 6 skips both calls. A first
solution can also trigger the bin completion dialog. DS:351A–352F holds
the tab order (17004, 17003, 17002, 0), filename and one alignment byte.

`run_dialog` receives the resident callback at 4552:0020. The callback
saves the button ID at DS:7516, mapping event 65124 to dismiss. After
the dialog returns, the caller adds 10000 to the saved ID and calls
the handler directly at 00EB. Dismiss and advance return to idle.
Replay sets the run action for the parts bin.

The 384-byte payload at 5E1D0–5E34F contains 341 bytes of code, 13 ordered
fixups for twelve far calls and one callback pointer, and 17 alignment
bytes. Its SHA-256 is
`566336d6780583e20ff692cd4fa095fe4f4a53d40982d8b69133039ee7e4c3a5`.

An isolated DOSBox-X probe exercised both routines with simulated
interface and progress calls. It checked load failure, first and repeat
solutions, the conditions for showing bin completion, all three choices,
event 65124, an unknown event and dialog cleanup.

### Segment 4555 is complete

FBOV row 58 describes a 52-byte resident stub at 4555:0000–0033.
All four routines in [gravity.c](src/gravity.c) match with
`bcc -c -mm -2 -O -G -Z -Y`. The slider uses Borland's `_AX` extension
to subtract the first widget ID before indexing the jump table at 040E
with BX. TLINK links the object unchanged.

| Code | Stub | Inferred routine |
| --- | --- | --- |
| 0000 | 002F | `show_gravity_box` |
| 0172 | 002A | `gravity_event` |
| 0225 | 0025 | `gravity_slider` |
| 0416 | 0020 | `draw_swatch` |

Panel button 10004 opens `GRAVITY.ITF`. The 28 bytes at DS:3530–354B
hold the initial color 11, the tab order and the filename. The color
buttons cycle through 1–15. In modes 1 and 6, the two sliders set
gravity (0–512) and air density (0–128). Initial knob placement uses
unsigned long division. Dragging uses signed long division after
clamping the knob to its track.

On close, the dialog writes the settings to DS:6A45 and DS:6A43 and
calls `update_part_forces` through 4521:007F to recompute acceleration
and speed limits. These uses identify the two words previously labeled
`view_h` and `view_w` as `gravity` and `air_density`, respectively.

The 1,248-byte payload at 5E350–5E82F contains 1,163 bytes of code,
40 ordered fixups for 34 far calls and six callback pointers, and five
alignment bytes. Its SHA-256 is
`7e01ba978cdf950cd6af43633a5f0628e27cc0ca117cb0094f35020bf13fbf84`.

An isolated DOSBox-X probe exercised all four routines with synthetic
widgets and simulated external calls. It checked load failure, unchanged
and changed settings, slider capture and release, range limits, color
wraparound, swatch bounds, help and cleanup.

### Segment 4559 is complete

FBOV row 59 describes a 52-byte resident stub at 4559:0000–0033.
All four routines in [info.c](src/info.c) match entirely from C with
`bcc -c -mm -2 -O -G -Z -Y`. TLINK links the object unchanged.

| Code | Stub | Inferred routine |
| --- | --- | --- |
| 0000 | 002F | `show_part_info` |
| 0292 | 002A | `info_event` |
| 0309 | 0025 | `draw_info_preview` |
| 036A | 0020 | `update_info_preview` |

The 38 bytes at DS:354C–3571 hold the tab order, `INFO.ITF`, `INFO.RES`,
`INFO%d.ANM` and one alignment byte. The selected part type supplies
the animation number and the string index relative to 7001. The dialog
copies the title starting at the first tab into DS:7522, temporarily
replacing the second tab with a zero. The text renderer in overlay 50
reads the description after the restored separator.

The first draw measures the visible and total line counts. If the
description spans multiple pages, the dialog narrows both text widgets
by 27 pixels. Page Up uses the previous Page Down step and stops at
line zero. The preview centers frame zero and aligns the horizontal
clip bounds to eight pixels. It waits for the initial redraw to finish
before advancing and skips redundant redraws for a single frame.

The 1,056-byte payload at 5E830–5EC4F contains 965 bytes of code,
41 ordered fixups for 38 far calls and three callback pointers, and
nine alignment bytes. Its SHA-256 is
`fca3d295144aada4154934643d8f0b796bd511547f7d57c7d5ad95a76117c16b`.

An isolated DOSBox-X probe exercised all four routines with the rebuilt
`far_find` and `far_copy_n`, synthetic widgets and simulated resource
and drawing calls. It checked the missing part and load failure paths,
title extraction, paging, preview bounds, frame wraparound and cleanup.

### Segment 455D is complete

FBOV row 60 describes a 92-byte resident stub at 455D:0000–005B.
All twelve routines in [help.c](src/help.c) match with
`bcc -c -mm -2 -O -G -Z -Y`. The two tutorial step scans use Borland's
`_AX` extension. In `help_event`, five inline instructions keep a setup
call and two retry paths separate. A register self-assignment preserves
the fifth slot in the widget jump table at 0A0B without emitting code.
TLINK links the object unchanged.

| Code | Stub | Inferred routine |
| --- | --- | --- |
| 0000 | 004D | `reset_tutorial` |
| 0017 | 0052 | `mark_tutorial_step` |
| 0023 | 0057 | `show_help` |
| 0294 | 0048 | `help_event` |
| 0A15 | 0043 | `setup_help` |
| 0B3F | 0039 | `pick_help_topic` |
| 0CAE | 003E | `set_help_topic` |
| 0D15 | 0034 | `find_help_topic` |
| 0D95 | 002F | `check_help_target` |
| 0F56 | 002A | `tutorial_text` |
| 11A7 | 0025 | `count_help_parts` |
| 11F7 | 0020 | `save_tutorial` |

Topic zero opens the puzzle tutorial. Three masks track actions performed,
steps passed and steps attempted. The first clear bit in the passed mask
selects the current step. The parts step counts both part lists and
requires at least five parts. The save step probes numbered filenames
starting with `PUZB0001.TIM`.

Context help scans strings starting at 8001 and skips the seven-byte
prefix of a matching entry. Widget 15019 shares topic 13026. Clicking
a foreground part opens the part information dialog in overlay 59.
Nested help reuses the loaded interface, moves its widgets to a temporary
group and restores the previous group when the dialog closes.

The 96 bytes at DS:3572–35D1 contain eleven zero-initialized words,
the nine-word tab order, `HELP.ITF`, `PROFESOR.RES`, two copies of
`HELP.RES`, `PUZB%04d.TIM` and `rb`. The 5,136-byte payload at
5EC50–6005F contains 4,743 bytes of code, 180 ordered fixups for
179 far calls and the event callback, and 33 alignment bytes.
Its SHA-256 is
`9728319e971c28179046c79c8a7da9262de9e0ad7e223006a9a9293ecbe3f8d2`.

An isolated DOSBox-X probe exercised all twelve routines with the rebuilt
`far_number` and `far_copy`, synthetic widgets and simulated external
calls. It checked nesting, paging, topic lookup, part selection, tutorial
progress, retry and exit handling, filename selection and disk errors.

### Segment 4563 is complete

FBOV row 61 describes a 67-byte resident stub at 4563:0000–0042.
All seven routines in [progpart.c](src/progpart.c) match with
`bcc -c -mm -2 -O -G -Z -Y`. The slider uses Borland's `_AX` extension
and two inline `JA` instructions to preserve comparison flags before the
jump table at 0FF0. TLINK links the object unchanged.

| Code | Stub | Inferred routine |
| --- | --- | --- |
| 0000 | 003E | `program_part` |
| 0227 | 0039 | `program_event` |
| 0514 | 0034 | `init_choices` |
| 0804 | 002F | `apply_choice` |
| 08FF | 002A | `update_choice` |
| 0A10 | 0025 | `draw_choice` |
| 0CFA | 0020 | `choice_slider` |

The dialog loads `PROG%d.ITF` using the selected part type. It scans
`PROGPART.RES` from string 11001 and stores up to 16 matching choices
at 422B:0608. Each [six-byte record](src/progpart.h) holds the part
frame, the preview animation tag and an optional label index.

Type 87 uses four sliders for mass, bounce, density and friction.
Type 108 maps its slider to the six frame choices in reverse order.
Types 27, 127 and 136 use a shot count, a color and a character.
For types 4 and 71 the preview applies the frame before testing for
overlap. An invalid choice draws a cross and blocks acceptance.
Event 65124 skips the final call to `apply_choice`.

The 328 bytes at DS:35D2–3719 include 44 color indices, 109 characters
and a terminator, four eleven-word slider tables, the tab order,
filenames, format strings and one alignment byte. The 4,336-byte
payload at 60060–6114F contains 4,104 bytes of code, 100 ordered fixups
and 32 alignment bytes. The fixups cover 76 far calls, 13 callback
pointers and 11 references to the text box and choices in segment 422B.
The payload SHA-256 is
`0d811708271a653f8dc9f3db026c7f1f7cdd74cff78dc6201fb87f9878ca69f7`.

An isolated DOSBox-X probe exercised all seven routines with synthetic
parts and widgets, the rebuilt `far_number` and `far_length` helpers
and simulated external calls. It checked resource filtering, acceptance,
cancellation, slider positions and capture, keyboard input, preview
drawing, overlap warnings and cleanup.

### Segment 4568 is complete

FBOV row 62 describes a 42-byte resident stub at 4568:0000–0029.
Both routines in [htlock.c](src/htlock.c) match with
`bcc -c -mm -2 -O -G -Z -Y`. The event handler uses Borland's `_AX`
extension and one inline `JA` to reuse the first comparison's flags.
TLINK links the object unchanged.

| Code | Stub | Inferred routine |
| --- | --- | --- |
| 0000 | 0025 | `show_hint_lock_box` |
| 0095 | 0020 | `hint_lock_event` |

Panel button 10008 opens `HTLOCK.ITF`. The four entries in the jump
table at 0114 all save the button ID at DS:371A. Event 65124 selects
dismiss (31007). After unloading the interface, the dialog adds 10000
to the saved ID and calls the handler locally. Choices 31004 and 31005
lock and unlock parts. Choice 31006 resets the mouse bounds and opens
the hint dialog.

The 24 bytes at DS:371A–3731 hold the result word, tab order, filename
and one alignment byte. The 320-byte payload at 61150–6128F contains
284 bytes of code, 16 ordered fixups and four alignment bytes. The
fixups cover 15 far calls and the callback passed to `run_dialog`.
The payload SHA-256 is
`331cba24bea923f51ce7b8b498daf7073e2d73cffccac0a291fb024bcd8c370c`.

An isolated DOSBox-X probe exercised both routines with simulated
external calls. It checked load failure, widget setup, all four buttons,
cancellation, ignored events and the order of cleanup and actions.

### Segment 456B is complete

FBOV row 63 describes a 77-byte resident stub at 456B:0000–004C.
All nine routines in [profesor.c](src/profesor.c) match with
`bcc -c -mm -2 -O -G -Z -Y`. The source uses C throughout, including
Borland's `__abs__` intrinsic. TLINK links the object unchanged.

| Code | Stub | Inferred routine |
| --- | --- | --- |
| 0000 | 0048 | `open_professor` |
| 012A | 0043 | `close_professor` |
| 01E0 | 003E | `professor_loaded` |
| 01FA | 002F | `draw_professor` |
| 0319 | 002A | `professor_event` |
| 0640 | 0025 | `finish_voice` |
| 0772 | 0039 | `play_voice` |
| 07EE | 0034 | `stop_professor` |
| 0857 | 0020 | `load_voice` |

Help widget 23106 displays the Professor. During speech the widget
draws separate body and mouth frames from `PROFSPCH.ANM`. The event
handler converts the 11,025 Hz stream position to 60 Hz ticks and
uses the change since the previous update to anticipate the next pose.
The idle sequence uses `PROFAMBT.ANM`.

The voice ID divided by 500 selects a CD filename. The remainder
indexes a table of 32-bit file offsets after a 16-bit count. Each
record holds a byte count for the cues, the cues themselves, a stream
length and the audio. Four Help recordings (4563, 4584, 4587 and 4606)
continue with 4684 through 4687 respectively. The goal bar calls
`play_voice` directly with 5000 plus the turn number.

The 312 bytes at DS:3732–3869 include the timer and voice defaults,
11 speech tags, 16 mouth tags, 13 idle tags, 23 filename pointers and
the string literals. The 2,848-byte payload at 61290–61DAF contains
2,653 bytes of code, 85 ordered fixups and 25 alignment bytes. The
fixups cover 83 far calls and two widget callbacks. The payload
SHA-256 is
`02b8a8b40605508e19e79d24beacc7388fc0fa0a625be29864f08c1f637ae421`.

An isolated DOSBox-X probe exercised all nine routines with the local
CD's `HELP.VOC` and simulated graphics and audio output. It checked
cue decoding, stream offsets and lengths, the transition from 4563
to 4684, idle animation, replay, interruption and cleanup.

### Segment 4570 is complete

FBOV row 64 describes a 142-byte resident stub at 4570:0000–008D.
All 22 public routines and the internal helper in [solve.c](src/solve.c)
match with `bcc -c -mm -2 -O -G -Z -Y`. The two event handlers use
Borland's `_AX` extension for the jump tables at 0194, 01A0 and 1191.
Two inline `JA` instructions reuse the preceding comparisons. Inline
assembly also keeps the full-table error calls for the Gone button
separate from the other buttons. TLINK links the object unchanged.

| Code | Stub | Inferred routine |
| --- | --- | --- |
| 0000 | 0061 | `edit_goals` |
| 00F3 | 005C | `solve_event` |
| 01D4 | 0057 | `change_goal` |
| 11EB | 0052 | `add_goal` |
| 126E | 007A | `remove_goal` |
| 13DA | 0089 | `clear_goals` |
| 1453 | 0084 | `read_goals` |
| 153A | 007F | `write_goals` |
| 162D | 004D | `select_area` |
| 1860 | 0043 | `setup_goals` |
| 1DAB | 003E | `update_goal_controls` |
| 1FB9 | 0048 | `draw_goal_label` |
| 20DC | 0075 | `has_goals` |
| 20E4 | 0039 | `preview_event` |
| 2288 | 0034 | `draw_goal_preview` |
| 233B | internal | `can_explode` |
| 2362 | 002F | `setup_goal_preview` |
| 24BA | 002A | `goal_frame` |
| 25AF | 0070 | `remap_goal` |
| 273F | 0025 | `find_goal_column` |
| 2828 | 0020 | `override_frame` |
| 2915 | 006B | `set_advanced_goals` |
| 2920 | 0066 | `advanced_goals` |

The solution editor and [simulation](src/motion.asm) share eight
[18-byte goal records](src/solve.h) at DS:7898. Each holds a part
pointer, two frame numbers, a count and a rectangle. Files store the
part number in place of the pointer. Through version 265 the reader
uses the first frame for both endpoints. The goal block occupies 116
bytes in that format and 132 bytes with separate endpoints.

`SOLVE.ITF` supplies the controls. The editor reads pairs of animation
tags from `SOLVE.RES` and uses the part's starting frame to select a
column. Changing a programmable part remaps the chosen frame range.
The reconstruction preserves two original quirks. The slot search
reads the next pointer before checking the eight-slot limit, and one
delay-field branch passes the delay word to a `%s` format.

The 140 bytes at DS:386A–38F5 hold seven initial values, the tab order,
filenames and format strings. The 11,312-byte payload at 61DB0–649DF
contains 10,536 code bytes, 323 ordered fixups and 130 alignment bytes.
The fixups cover 318 far calls and five callback pointers. The payload
SHA-256 is
`640b74e8f3e5e3866c94915dd01143f4cf9f5649e96eb7461d33ec27ca477196`.

An isolated DOSBox-X probe exercised all 23 routines using the Balloon
and Dynamite entries from the installed `SOLVE.RES`, the rebuilt
`goal_index`, `far_find` and `far_number` helpers, and simulated
external calls. It checked the eight-slot limit, removal and compaction,
both file formats, reverse-direction dragging, frame remapping, preview
updates and dialog callbacks.

### Segment 4579 is complete

FBOV row 65 describes the 117-byte resident stub at 4579:0000–0074.
All 17 public routines and two internal helpers in [hintbox.c](src/hintbox.c)
match with `bcc -c -mm -2 -O -G -Z -Y -a1`. A short inline assembly block
keeps the empty-text dialog call in the Close handler separate from the
shared Display and New paths. TLINK links the object unchanged.

| Code | Stub | Inferred routine |
| --- | --- | --- |
| 0000 | 006B | `read_hints` |
| 00DC | 0043 | `register_hint` |
| 0236 | 0066 | `write_hints` |
| 02B9 | 0061 | `clear_hints` |
| 0349 | internal | `add_hint` |
| 03C3 | internal | `delete_hint` |
| 0546 | 0048 | `draw_hint_handles` |
| 0607 | 0070 | `show_hint_box` |
| 0866 | 0025 | `confirm_delete_hint` |
| 08D3 | 0039 | `hint_event` |
| 0D50 | 0020 | `hint_handle` |
| 0E88 | 003E | `hint_input` |
| 11B5 | 0034 | `save_hint` |
| 1296 | 005C | `count_hints` |
| 12A4 | 0057 | `show_hints` |
| 1314 | 0052 | `hide_hints` |
| 135E | 004D | `hints_visible` |
| 1366 | 002F | `move_hint` |
| 15D1 | 002A | `hint_voice_event` |

The eight [261-byte hint records](src/hintdata.h) start at 422B:0672.
Each holds two coordinates, a direction and a 255-byte text buffer.
The reader counts nonempty slots independently of the stored count.
Files before version 274 omit the direction word, so the reader sets
it to zero. Eight 40-byte widgets at 422B:0E9A represent the markers.
Rotation cycles through directions 0, 1, 3, 2 and back to 0. Deletion
shifts coordinates and text while retaining each destination's direction.

The 80 bytes at DS:38F6–3945 include the editor state, a temporary
widget, the tab order, `HINT.ITF` and an alignment byte. The widget's
draw callback accounts for the relocation at DS:3924. The text buffer
at DS:7980 ends just before the active widget pointer at DS:7A7F.

The 6,144-byte payload at 649E0–661DF contains 5,689 code bytes,
209 ordered fixups and 37 alignment bytes. The fixups cover 126 far
calls, 79 far data references and four callback pointers. The payload
SHA-256 is
`1783dc9e0a10d1864b91f92052f819703dbd57c1201c5e2a83f33b6690ac8d68`.

An isolated DOSBox-X probe exercised all 19 routines with the rebuilt
`far_copy` and simulated file, input, display and sound services. It
checked version 273 and 274 reads, a write round trip, visibility,
handle selection, rotation, drag limits, saving, deletion, insertion,
voice replay and animation wraparound.

### Segment 4581 is complete

FBOV row 66 describes a 37-byte resident stub at 4581:0000–0024.
Its only entry at 4581:0020 invokes `capture_screen` at code offset
0000 in [capture.c](src/capture.c). All 33 bytes match with
`bcc -c -mm -2 -O -G -Z -Y`.

[finish_frame](src/frame.c) passes `TIM` and [show_tooltips](src/tooltip.c)
passes `DESCRIPT` for each page. The wrapper selects the default cursor,
copies `game_page` to `work_page` and passes the name as a far pointer to
[snapshot](src/snapshot.c). It restores the cursor and leaves the game
page selected. The three fixups at 001D, 0015 and 0006 correspond to
the calls to 1A31:126F, 30FC:2111 and 1A31:1233 in reverse code order.

The 48-byte payload at 661E0–6620F includes six fixup bytes and nine
alignment bytes. Its SHA-256 is
`d6090544a1680a11c73c507e9a7d8e812dcf50a06fcb3879e84140cd05e6de66`.
An isolated DOSBox-X probe used the rebuilt cursor helpers, snapshot
and string routines with simulated cursor and file services. It checked
page selection, cursor restoration and the filenames `TIM0.LBM`,
`DESCRIP1.LBM` and `DESCRIP2.LBM` with zero, one and two existing files.

### Segment 4584 is complete

FBOV row 67 describes a 162-byte resident stub at 4584:0000–00A1.
All 26 routines in [progress.c](src/progress.c) match entirely from C
with `bcc -c -mm -2 -O -G -Z -Y -a1`. The declarations in
[progress.h](src/progress.h) determine the reverse order of the entry
slots. TLINK links the object unchanged.

| Code | Stub | Inferred routine |
| --- | --- | --- |
| 0000 | 009D | `new_progress` |
| 00D6 | 0098 | `load_progress` |
| 02FC | 0093 | `save_progress` |
| 055E | 0025 | `valid_progress` |
| 0615 | 008E | `next_puzzle` |
| 07C3 | 0089 | `record_solution` |
| 08FD | 0084 | `puzzle_status` |
| 0928 | 007F | `puzzle_number` |
| 095F | 007A | `current_bin` |
| 097F | 0075 | `puzzle_index` |
| 09B0 | 0070 | `unsolved_count` |
| 09E2 | 006B | `unlock_puzzles` |
| 0A18 | 0066 | `system_id` |
| 0AA8 | 0061 | `check_system_id` |
| 0AFA | 005C | `puzzle_name` |
| 0B3E | 0057 | `bin_solved` |
| 0B8A | 0052 | `bin_size` |
| 0BAE | 0020 | `progress_defaults` |
| 0C52 | 004D | `read_player_name` |
| 0CDA | 0048 | `unused_save_path` |
| 0D3D | 0043 | `player_name` |
| 0D55 | 0039 | `last_player` |
| 0DCC | 003E | `remember_player` |
| 0E48 | 0034 | `puzzle_solved` |
| 0E64 | 002F | `use_guest` |
| 0E82 | 002A | `is_guest` |

The [319-byte progress record](src/progdata.h) at 422B:0FE0 holds two
player names, a system ID, the puzzle count and resume position, seven
bin boundaries, audio settings, 250 status bytes and two unaligned
option words. The file stores the two option words before the bin
boundaries and writes only the active status bytes. `TIM.SAV` ends
with 4D. For numbered saves the bytes after the header, including the
last byte, sum to 4D modulo 256.

The six built-in bins start at puzzle numbers 0, 40, 66, 96, 127 and
156, with 206 as the end index. The head-to-head bin keeps the saved
single-player position intact. When choosing a puzzle, the game searches
forward and wraps within the selected bin before looking elsewhere.
The original reader trusts the stored puzzle count, and `bin_solved`
assumes a valid bin index. The reconstruction retains both behaviors.

The 136 bytes at DS:3946–39CD include eight near pointers, the bin
prefixes, DOS filenames, file modes, format strings and an alignment
byte. The 4,176-byte payload at 66210–6725F contains 3,743 code bytes,
207 ordered fixups and 19 alignment bytes. The fixups cover 101 far
calls and 106 references to the progress record. The payload SHA-256 is
`d7a8a42f646fb7a221eae670ff3dc6c4171d6e78ececb1174b24e4a2d5da91d2`.

An isolated DOSBox-X probe exercised all 26 routines with rebuilt
binary I/O and string helpers, DOS file adapters and simulated external
services. Using the installed save's header and a temporary copy of
the file, it reproduced all 346 bytes of `TIM.SAV`. It also checked
named saves, last-player updates, bin wraparound, puzzle completion,
unlocking and the head-to-head resume behavior.

### Segment 458F is complete

FBOV row 68 describes a 47-byte resident stub at 458F:0000–002E.
All three routines in [partload.c](src/partload.c) match entirely
from C with `bcc -c -mm -2 -O -G -Z -Y`. TLINK links the object unchanged.

| Code | Stub | Inferred routine |
| --- | --- | --- |
| 0000 | 002A | `load_part_type` |
| 0464 | 0025 | `free_part_type` |
| 04F7 | 0020 | `mirror_vertices` |

[prepare_entry](src/table.c) releases the previous resources before
loading a part. The loader registers `PART%d.ANM`, then looks for a
`PAR:` chunk in `PART%d.PAR`. It checks the `PROP` signature, version
1 through 0x149 and part number before updating the [72-byte type
descriptor](src/parts.h). A zero mass defaults to 1,000.

One allocation holds all frame pointers followed by six-byte vertices.
Bit 0x4000 marks the last vertex of each outline. Options 0x08 and 0x10
request horizontal and vertical reflections. When both bits are set,
the loader also generates a third copy reflected across both axes.
A single reflection reverses the order of the output vertices to
preserve winding. The loader uses the integer quotient of total vertices
and frames for each reflected outline. In `PART37.PAR` the two original
outlines have eight and seven vertices, so both reflected outlines have
seven. Types 92, 93, 99–102 and 126 keep their vertex storage on cleanup.

The 32 bytes at DS:39CE–39ED hold the two filename formats and the
chunk and property identifiers. The 1,520-byte payload at 67260–6784F
contains 1,433 code bytes, 34 ordered far-call fixups and 19 alignment
bytes. Its SHA-256 is
`ac61489ae25eb29b3a1223c152be047cceca1f174e8233f911d1a75d63a2f99a`.

An isolated DOSBox-X probe ran all 149 part property records from the
installed `RESOURCE.001` through the rebuilt code with simulated resource,
animation and heap services. An independent comparison checked the
descriptor fields, frame pointers and 1,276 original and reflected
vertices. The probe also covered six failure cases and all seven cleanup
exceptions.

### Segment 4592 is complete

FBOV row 69 describes a 77-byte resident stub at 4592:0000–004C.
All 17 routines in [level.c](src/level.c) match entirely from C with
`bcc -c -mm -2 -O -G -Z -Y -a1`. The [header](src/level.h) fixes the
order of the nine public entries. TLINK links the object unchanged.

| Code | Stub | Inferred routine |
| --- | --- | --- |
| 0000 | 002F | `part_number` |
| 006C | 0034 | `numbered_part` |
| 0091 | internal | `allocate_parts` |
| 00DD | internal | `read_part` |
| 0774 | internal | `read_part_list` |
| 07D0 | internal | `read_level` |
| 09BD | internal | `write_part` |
| 0CF2 | internal | `write_part_list` |
| 0D31 | internal | `write_part_count` |
| 0D6E | internal | `write_level` |
| 0E72 | 0048 | `advance_level` |
| 0E8E | 0043 | `load_level` |
| 0F51 | 003E | `save_level` |
| 0F7D | 0039 | `is_level` |
| 0FC7 | 002A | `setup_puzzle` |
| 12C1 | 0025 | `setup_editor` |
| 1331 | 0020 | `read_level_text` |

Level files start with 0xACEF. The writer emits version 0x0113 and
stores both part lists in one numbering space, with −1 for a null
reference. The reader allocates every part before decoding the first
record. This lets belts, ropes, sockets and goals refer to parts in
either list. A pulley reads the other part's first rope pointer
immediately, so a later record may still have an empty slot.

The loader saves 456 bytes starting at the level name before resetting
the machine. Reloading without a path restores that block, except in
mode 9 where it restores only the sound ID. Modes 1 and 6 use editor
setup. Other modes use puzzle setup, which can detach parts and remap
goals. The text lookup uses the turn index in `LEVELS.INF` to replace
the name, goal and eight hint strings.

The 24 bytes at DS:39EE–3A05 hold the file modes, resource name and
alignment byte. The 5,424-byte payload at 67850–68D7F contains 5,075
code bytes, 163 ordered fixups and 23 padding bytes. The fixups cover
162 far calls and one reference to the packed hint array. Its SHA-256 is
`f09e805f4006fb3fc8dd6623324bc5a0a886d501d5ca8605ce7c8113ec9c5c17`.

An isolated DOSBox-X probe exercised all 17 routines with rebuilt
binary I/O, hint and goal serialization, DOS file adapters and simulated
game services. It loaded and saved all 206 levels in `RESOURCE.001`
(8,583 parts across versions 0x0111–0x0113). An independent comparison
matched every output byte after accounting for the format upgrade,
the simulated part defaults, flag masks and reference resolution.

### Segment 4597 is complete

FBOV row 70 describes a 142-byte resident stub at 4597:0000–008D.
All 22 routines in [tools.c](src/tools.c) match with
`bcc -c -mm -2 -O -G -Z -Y`. The [header](src/tools.h) sets the order
of the entry slots. In `handle_tools`, inline assembly keeps the argument
pushes and shared `insert_part` call for handles 16 and 17 in the original
order. The other 21 routines match entirely from C. TLINK links the
object unchanged.

| Code | Stub | Inferred routine |
| --- | --- | --- |
| 0000 | 002A | `reset_tools` |
| 0027 | 0025 | `handle_tools` |
| 04CE | 0020 | `preview_outside` |
| 0507 | 007F | `drag_selection` |
| 062A | 007A | `drag_belt` |
| 0775 | 0075 | `drag_rope` |
| 0C7E | 0070 | `drag_part` |
| 107E | 006B | `drag_keys` |
| 11FE | 0066 | `start_drag` |
| 130D | 0089 | `remove_current_part` |
| 144E | 0061 | `flip_horizontal` |
| 147E | 005C | `flip_vertical` |
| 14AE | 0057 | `rotate_part` |
| 1517 | 0052 | `resize_selection` |
| 161C | 004D | `resize_left` |
| 1793 | 0048 | `resize_right` |
| 18D1 | 0043 | `resize_top` |
| 1A6B | 003E | `resize_bottom` |
| 1BA9 | 0039 | `can_edit_part` |
| 1C5D | 0034 | `remember_turn_edit` |
| 1C93 | 0084 | `finish_turn_edit` |
| 1D20 | 002F | `duplicate_part` |

The [game loop](src/loop.c) dispatches the 17 handle IDs returned by
[hit_handle](src/edit.c). Tool 9 keeps the selected part attached to
the pointer. Bit 0x8000 keeps a resize handle active. Depending on the
part, placement moves freely or snaps to an 8- or 16-pixel grid. Resizing
backs off in 16-pixel steps on overlap and restores the previous geometry
if the next step would go below the minimum. The bottom handle uses the
horizontal view origin in its height calculation.

DS:7C00 holds the current rope endpoint. Clicking the last pulley
again removes one link. DS:7C04 and DS:7C08 hold the position and size
before a resize step. In two-player mode the editor tracks the part
taken from the bin and the existing part edited during the turn. When
time runs out, an overlapping part being dragged is discarded.

The 8,352-byte payload at 68D80–6AE1F contains 7,981 code bytes, 154
ordered far-call fixups and 63 padding bytes. Its SHA-256 is
`0d818c288e56baf53790bd11681b61e2c26622f7ee1f2907c515694702328533`.

An isolated DOSBox-X probe exercised all 22 routines with simulated
external services. It checked the four list insertion paths, placement
and overlap handling, all four resize handles, flips and rotation, belt
and pulley connections, programmable part duplication and turn expiry.

### Segment 45A0 is complete

FBOV row 71 describes a 42-byte resident stub at 45A0:0000–0029.
Both routines in [intro.c](src/intro.c) match entirely from C with
`bcc -c -mm -2 -O -G -Z -Y`. TLINK links the object unchanged.

| Code | Stub | Inferred routine |
| --- | --- | --- |
| 0000 | 0025 | `sierra_intro` |
| 0249 | 0020 | `title_intro` |

[Startup](src/main.c) and the [main menu](src/menu.c) call the two
routines in order and show the credits if both return zero. Each routine
waits for the user to release the key or mouse button before returning.
A modifier value of 7 clears the skip result.

`sierra_intro` starts with `SIERRA13.PAL`, advances through palette 17
and wraps to 00. It changes the two digits in the filename at DS:3A06
in place. The palette cycle continues while sound 1022 delays the
animation. Frames draw at A960 and the copy to A753 clips the right
edge to the screen width.

`title_intro` draws frame zero of `TITLE2.ANM` in the lower display and
plays `TITLE.ANM` on the game page. The five tags at frames 127, 128,
130, 131 and 211 select the medium, light, medium, dark and light
palettes. The last tag raises the level of sound 1000 from 16 to 32.
The final frame raises it to 63 and stays on screen for 60 iterations.

The 102 bytes at DS:3A06–3A6B hold nine filenames and one alignment
byte. The 1,424-byte payload at 6AE20–6B3AF contains 1,268 code bytes,
71 ordered far-call fixups and 14 padding bytes. Its SHA-256 is
`81f783ab77e1b099615ede1f4931beac84651aa62f5180ef6e11772ab53cd3be`.

An isolated DOSBox-X probe used the installed frame tables and tags
with rebuilt [frame lookup routines](src/anim.c) and simulated video,
audio and input services. It checked all 73 Sierra frame copies,
including 22 clipped rectangles, and 417 title frame draws. It also
verified palette and volume changes, early exits and input release.

### Segment 45A3 is complete

FBOV row 72 describes a 47-byte resident stub at 45A3:0000–002E.
All three routines in [backdrop.c](src/backdrop.c) match entirely
from C with `bcc -c -mm -2 -O -G -Z -Y`. TLINK links the object unchanged.

| Code | Stub | Inferred routine |
| --- | --- | --- |
| 0000 | 002A | `open_backdrop` |
| 0049 | 0025 | `close_backdrop` |
| 006C | 0020 | `draw_backdrop` |

The [main menu](src/menu.c) uses frame 4 of `MAINBUTN.BMP` with
widget 16001. The bitmap handle and frame at DS:3A6C and DS:3A6E
start at zero. While the backdrop is active, opening it again keeps
both values and updates the widget pointer at DS:7C0C. Closing it
releases the bitmap and clears the active flag at DS:04B8.

The [dialog painter](src/dialog.asm) starts the tile grid at (−16, −23).
It skips tiles covered by the widget, except those aligned with its
left or top edge. The [goal bar](src/goalbar.c) uses the same horizontal
offset and computes its first row from the screen and tile heights.
Both paths clip to the selected display area and restore the caller's
viewport and drawing page.

The 528-byte payload at 6B3B0–6B5BF contains 512 code bytes, six
ordered far-call fixups and four padding bytes. Its SHA-256 is
`d53e313bab381118354ad349e824e735f070468e9998ba1cf48fc494e11c0b58`.

An isolated DOSBox-X probe used the installed menu bounds and 96×80
tile dimensions with simulated bitmap and widget services. All 114
draw calls matched independently calculated positions and clipping
rectangles. The probe also checked bitmap reuse, missing frames, cleanup
and restoration of the drawing state.

### Segment 45A6 is complete

FBOV row 73 describes a 62-byte resident stub at 45A6:0000–003D.
All six routines in [signin.c](src/signin.c) match from C with
`bcc -c -mm -2 -O -G -Z -Y -a1`. Byte alignment places the seven tab
order words immediately after `SIGNIN.RES` at DS:3A7B.

| Code | Stub | Inferred routine |
| --- | --- | --- |
| 0000 | 0020 | `open_signin` |
| 01C7 | 0034 | `list_players` |
| 0304 | 002F | `signin_event` |
| 06CB | 0025 | `player_input` |
| 07AB | 0039 | `sign_in` |
| 082D | 002A | `draw_players` |

The [game loop](src/loop.c) and [menu](src/menu.c) open `SIGNIN.ITF`
with frame 2 of `sign_in.bmp`. The dialog reads names from `TIM*.SAV`
in filename order and writes one line per readable name to `SIGNIN.RES`
for string group 12000. It compacts the corresponding paths in place
but retains the original file index when selecting the last player.

The list highlights the selection and enables scrolling when the names
exceed the available space. The editor trims whitespace and matches
names without regard to case. A new name requires confirmation before
the game creates the save and resets the tutorial. If the dialog times
out, event 65124 selects the first save.

The 2,736-byte payload at 6B5C0–6C06F includes 2,505 code bytes,
110 ordered fixups for 107 far calls and three callbacks, and 11 padding
bytes. Its SHA-256 is
`2dfa5ab851c9c5df4de42bb189b7b6c8120999d3ac2cf76d98ae76912f20c7ad`.

An isolated DOSBox-X probe exercised all six routines with synthetic
saves and simulated file, widget, progress and sound services. It checked
write failure, skipped names, row highlighting, scrolling, selection,
name trimming, existing and new profiles, cancellation and timeout cleanup.

### Segment 45AA is complete

FBOV row 74 describes a 42-byte resident stub at 45AA:0000–0029.
Both routines in [loadsave.c](src/loadsave.c) match from C with
`bcc -c -mm -2 -O -G -Z -Y`.

| Code | Stub | Inferred routine |
| --- | --- | --- |
| 0000 | 0025 | `choose_load_save` |
| 00A2 | 0020 | `loadsave_event` |

The [control panel](src/panel.c) opens `LOADSAVE.ITF` to choose a
command for the [file dialog](src/dosreq.c). The default button is
Save when `level_state` is nonzero and Load otherwise. The tab order
at DS:3AB4 is Cancel, Load, Save. The callback records the selected
button at DS:7CA2 and maps event 65124 to Cancel. The chooser returns
1 for Load, 2 for Save and 0 for cancellation or interface load failure.

The 224-byte payload at 6C070–6C14F contains 208 code bytes and eight
ordered fixups for seven far calls and the callback pointer, with no
padding. Its SHA-256 is
`580ebc3cf426ce934559c6409b4c8004b92ea9836a4aab592161cb3e001fbd3d`.

An isolated DOSBox-X probe checked all 65,536 callback inputs and eight
chooser scenarios using simulated dialog services. It verified the default
button, tab order, command results, cleanup and interface failure path.

### Segment 45AD is complete

FBOV row 75 describes a 52-byte resident stub at 45AD:0000–0033.
All four routines in [tour.c](src/tour.c) match from C with
`bcc -c -mm -2 -O -G -Z -Y`.

| Code | Stub | Inferred routine |
| --- | --- | --- |
| 0000 | 002F | `show_tour` |
| 0231 | 002A | `tour_event` |
| 0289 | 0020 | `tour_input` |
| 02AF | 0025 | `draw_tour` |

The [menu](src/menu.c) opens the guided tour with event 26013. The
selector saves the player's progress path at DS:7CA6 and centers the
396×213 dialog from `TOUR.ITF` across both display areas. The jump
table at 0279 handles Help, Done and six tour buttons. Buttons 28005
through 28010 select recordings `TOUR1.REC` through `TOUR6.REC`.

The game sets up `TIM.SAV` for the tour. When [replay](src/replay.c)
starts, the selector adds widget 65124 at 422B:1120. Its draw callback
is empty. Its input callback stops dispatch and requests notification
when input is active or was already seen. The [dialog dispatcher](src/dialog.asm)
then reopens the selector, which stops playback, removes the widget and
reloads the saved progress path.

The 768-byte payload at 6C150–6C44F contains 692 code bytes, 36 ordered
fixups and four padding bytes. The fixups cover 30 far calls, three
callback pointers and three references to segment 422B. Its SHA-256 is
`5c4d5508a94121944d293dc30bcf37dd15255af1479812aff1c759b0f83f74b7`.

An isolated DOSBox-X probe used the installed dialog bounds and simulated
widget, replay and save services. It checked all six choices, Help, Done,
input interruption, progress restoration, cleanup and failures to load
the interface or start playback.

### Segment 45B1 is complete

FBOV row 76 describes a 47-byte resident stub at 45B1:0000–002E.
All three routines in [userpref.c](src/userpref.c) match from C with
`bcc -c -mm -2 -O -G -Z -Y`.

| Code | Stub | Inferred routine |
| --- | --- | --- |
| 0000 | 002A | `show_preferences` |
| 00AF | 0025 | `open_preferences` |
| 0240 | 0020 | `preference_event` |

[Menu](src/menu.c) event 26018 opens `USERPREF.ITF`. The dialog reads
ambient animation, scenery and background animation from bits 0, 1
and 2 of `render_flags`. Bit 4 hides the info handles. Turning off
scenery also clears background animation. The sound effects button
queries and toggles sound group zero.

The base interface in `RESOURCE.001` omits widgets 29019–29021. All
four installed language packs include them. The selector reads pairs
of display names and filenames from `LANGUAGE.RES` starting at string
15001. It wraps in both directions and requests a language change only
if the final index differs from the original. The dialog calls [list_languages and
change_language](src/language.c) at 0A1F:049D and 0A1F:036B.

The 976-byte payload at 6C450–6C81F contains 876 code bytes including
the 20-entry jump table, 42 ordered fixups for 41 far calls and one
callback, and 16 padding bytes. Its SHA-256 is
`effb0d80e03153024987fbec8a70128adbcacaeede01421595f47e0cb29c7345`.

An isolated DOSBox-X probe used the installed language names and
filenames with simulated dialog, language, sound and save services.
It checked 64 combinations of the low five flag bits and sound state,
language selection and wraparound, an unknown name, an empty list,
Help, Done and interface load failure.

### Segment 45B4 is complete

FBOV row 77 describes a 37-byte resident stub at 45B4:0000–0024.
The single routine in [sysres.c](src/sysres.c) matches from C with
`bcc -c -mm -2 -O -G -Z -Y`.

| Code | Stub | Inferred routine |
| --- | --- | --- |
| 0000 | 0020 | `load_system_strings` |

[The resident language routines](src/language.c) call this loader at
0A1F:01E4 with `RESOURCE.001` and at 0A1F:0482 with the selected language
archive. A standalone `SYSTEM.RES` takes precedence.
Otherwise the loader scans the archive for the resource name, skips
the remaining three bytes of its 13-byte field and reads a 32-bit size.

The loader frees the previous buffer and decodes the messages in place.
It replaces a backslash and the following byte with CR/LF and turns
physical carriage returns into string terminators. The table at DS:3B6C
points to eleven slots at DS:7CF8–7D0D for the language name, default
goal text, save header, guest name, exit message and memory prompts.

The 432-byte payload at 6C820–6C9CF contains 397 code bytes, 15 ordered
far-call fixups and five padding bytes. Its SHA-256 is
`6de06c5265373768d814d43762b068b24054e700b89e15abbe5b2d5439b9369d`.

An isolated DOSBox-X probe linked the rebuilt object with Borland's
file runtime and substitutes for game allocation and shutdown. It
verified all 66 messages across the base archive, four language packs
and a standalone override. It also checked buffer replacement and
the error path for a missing archive and an incomplete resource name.

### Segment 45B7 is complete

FBOV row 78 describes a 57-byte resident stub at 45B7:0000–0038.
All five routines in [credits.c](src/credits.c) match from C with
`bcc -c -mm -2 -O -G -Z -Y`.

| Code | Stub | Inferred routine |
| --- | --- | --- |
| 0000 | 0034 | `credits` |
| 019F | 002F | `credits_event` |
| 01B1 | 002A | `scroll_credits` |
| 01EE | 0025 | `draw_credits` |
| 0408 | 0020 | `animate_hands` |

[Startup](src/main.c) and the [main menu](src/menu.c) call the same
entry after the intro sequences. It centers the platform from
`CREDITS.ITF` across both display areas. Widget 33005 scrolls the
text in a 184×139 window. Widget 33004 cycles through the hand animation.
The Done button or the end of the string table closes the dialog.

The scroll offset starts at 50 pixels. Each update advances it by one
pixel and uses the [timer](src/startup.c) at DS:67EB to compensate for
slower updates. Three four-byte color tables at DS:3BA2 fade headings,
underlines and names near the edges. Lines starting with `_` or `-`
are underlined. Only `_` adds five pixels of space below the heading.

The 1,168-byte payload at 6C9D0–6CE5F contains 1,089 code bytes, 38
ordered fixups for 34 far calls and four callback pointers, and three
padding bytes. Its SHA-256 is
`4acd58e919b3631666410a553e5697d6671b3e1b84dcc3e1c5fe842cc2867e52`.

An isolated DOSBox-X probe used the installed interface bounds and
the credit lists from `RESOURCE.001` and all four language packs.
With simulated graphics and font metrics, all 11,321 text and underline
calls matched independently calculated positions and colors over 824
frames. The probe also checked timer values 0–60, hand animation
wraparound, clipping restoration, dialog exit and display cleanup.

### Segment 45BB is complete

FBOV row 79 describes a 42-byte resident stub at 45BB:0000–0029.
Both routines in [binsolve.c](src/binsolve.c) match from C with
`bcc -c -mm -2 -O -G -Z -Y`.

| Code | Stub | Inferred routine |
| --- | --- | --- |
| 0000 | 0025 | `show_bin_solved` |
| 0107 | 0020 | `bin_solved_event` |

The [puzzle completion dialog](src/solved.c) passes the result of
[`record_solution`](src/progress.c) to this overlay. Result 4 selects
the gold cup and the sixth message for completing all bins. Other
results select the silver cup and the message for the current bin.
The dialog copies the text into a 254-byte buffer at DS:7D14 and
displays the professor. Only Done (32008) sets the flag at DS:7E12.
The original loads `binsolve.res` as string group 14000 and releases
group 6000 during cleanup.

The 320-byte payload at 6CE60–6CF9F contains 282 code bytes and 19
ordered fixups for 18 far calls and the callback pointer, with no
padding. Its SHA-256 is
`45ae4d1ce345679cdfecbbebd30964e18fc41b84271264a1bc5576d511652741`.

An isolated DOSBox-X probe used the 24 messages in `RESOURCE.001` and
the French, German and Spanish language packs with simulated dialog
services. It checked 60 combinations of bin, result and message set,
interface load failure, cleanup and all 65,536 possible callback inputs.

### Segment 45BE is complete

FBOV row 80 describes a 47-byte resident stub at 45BE:0000–002E.
All three routines in [puzzdisp.c](src/puzzdisp.c) match from C with
`bcc -c -mm -2 -O -G -Z -Y`.

| Code | Stub | Inferred routine |
| --- | --- | --- |
| 0000 | 002A | `show_puzzle_title` |
| 013D | 0020 | `puzzle_title_event` |
| 0155 | 0025 | `draw_puzzle_title` |

The [menu](src/menu.c), [parts bin](src/partbin.c) and [control
panel](src/panel.c) call the puzzle title dialog at five sites.
It loads `PUZZDISP.ITF` and selects one of seven bin icons. Widgets
34002 and 34003 share a painter for the puzzle number and level name.
The number combines localized string 2064 with the one-based index
within the bin using Borland's `%Fs %d` format.

The code hides the number when `bin_mode` is 6. A separate check
of `state_6716` controls whether to play voice ID 5000 plus the turn.
Done (34004) and event 65124 dismiss the dialog. Cleanup resets the
stream, CD state and four sound groups.

The 656-byte payload at 6CFA0–6D22F contains 593 code bytes, 30 ordered
fixups for 27 far calls and three callback pointers, and three padding
bytes. Its SHA-256 is
`f131f07af2b3686aea7448eeeaf2a23d1fc9785063648c38b3ab636f05825d99`.

An isolated DOSBox-X probe used the installed widget bounds and four
localized puzzle labels with simulated interface, drawing and audio
services. It checked 56 combinations of bin, label and narration state,
all 65,536 callback inputs, interface load failure and audio cleanup.

### Segment 45C1 is complete

FBOV row 81 describes a 37-byte resident stub at 45C1:0000–0024.
The single routine in [splitvga.c](src/splitvga.c) matches from C with
`bcc -c -mm -2 -O -G -Z -Y`.

| Code | Stub | Inferred routine |
| --- | --- | --- |
| 0000 | 0020 | `ensure_split_screen` |

[Playfield setup](src/loop.c), the [menu](src/menu.c), the
[intro](src/intro.c) and the [credits](src/credits.c) share this entry.
It returns immediately if `video_rows` is nonzero. Otherwise it selects
the black palette, hides the cursor and asks [split_screen](src/split.c)
for a 377-row playfield. It saves the returned lower display height in
`video_rows`, resets clipping and clears the lower display at A000
before clearing the playfield at `page_base`.

The 128-byte payload at 6D230–6D2AF contains 114 code bytes, six ordered
far-call fixups and two padding bytes. Its SHA-256 is
`9e8b38b1c0d19f36d30b10d03b2881a54ec845eb0ceb172cb7772f37e3a87fcd`.

An isolated DOSBox-X probe used the rebuilt layout and clipping code
with simulated video services. It checked the fill order and dimensions
for modes 13, 14 and 15 and verified that repeated calls leave an active
split alone. In mode 8 the split request returns zero, so the first
fill has zero height and the second covers the full screen.

### Segment 45C4 is complete

FBOV row 82 describes the final overlay. The 262-byte resident stub at
45C4:0000–0105 contains 46 entries. Four private gear helpers at 1085,
10A0, 10BF and 10DA bring the total to 50 routines.

The [build](tools/rebuild.py) compiles eight C sources separately as
`DEVICES.C` with `bcc -c -mm -2 -O -G -Z -Y`. The file boundaries are
inferred from the order of the fixups. Each compilation starts a fresh
set of 1 KiB object records. TLINK combines the eight contributions to
`DEVICES_TEXT` into one overlay. The declaration order in
[devices.h](src/devices.h) gives each public routine its original stub slot.

| Code | Source | Behavior |
| --- | --- | --- |
| 0000–0413 | [rolling.c](src/rolling.c) | Material properties, ball animation and velocity damping |
| 0414–060F | [rectvert.c](src/rectvert.c) | Rectangular collision outlines and resizing |
| 0610–077D | [walls.c](src/walls.c) | Shared outlines and orientation |
| 077E–080E | [anchors.c](src/anchors.c) | Rope allocation and attachment points |
| 080F–0F5B | [pipes.c](src/pipes.c) | Pipe entry, endpoint search, bends and exit velocities |
| 0F5C–1084 | [ignite.c](src/ignite.c) | Activation of nearby parts |
| 1085–16FD | [gears.c](src/gears.c) | Gear contacts, belt drives, ratios and jam detection |
| 16FE–2671 | [lasers.c](src/lasers.c) | Laser paths, mirror reflections, mixers, receivers and heating |

Two details matter when reading the DOS code. The pipe traversal reads
the next section's type before checking for a null far pointer at the
loop head. Beam tracing subtracts `origin_x` from both coordinates.
The rebuild preserves both behaviors.

The 10,016-byte payload at 6D2B0–6F9CF includes 9,842 code bytes, 65
ordered far-call fixups and 44 padding bytes. Its SHA-256 is
`d3a11555deb86d347f6cf0b720a87914971ef31e15c5b1b95e5fbd5fecfbc71f`.
The 114 initialized bytes at DS:3C00–3C71 include the idle countdown,
the mirror direction table, two color tables and three sets of vectors.

An isolated DOSBox-X probe linked the eight modules with the rebuilt
edge intersection code and simulated game services. Its 308 checks
included a two-section pipe, all eight gear contact directions, conflicting
gear rotations, beam clipping and all seven color masks in four orientations.

### Segment 45D5 is complete

FBOV index 83 covers the main data group at 45D5:0000–906B. The 36,972
bytes at file offsets 4B150–541BB and all 1,147 ordered MZ relocation
records match. The segment SHA-256 is
`c415bc67e1a1dc6f6f879c2d73cf79c2001ebc6c208c6411c629a2139b445a86`.
TLINK emits 25,058 initialized bytes followed by 11,914 zero bytes of
BSS. The separately aligned stack starts at 4EDC:0000.

Assembling disk 21's startup source with `/m /mx /q /d__MEDIUM__`
reproduces the 1993 copyright year at DS:0035. The prebuilt C0M.OBJ
on disk 18 has 1994 there. [resdata.c](src/resdata.c) supplies the
resource strings and [gamevars.c](src/gamevars.c) sets the stack size
and initial game settings.

[partdefs.c](src/partdefs.c) keeps the 281 near pointers at DS:04BA
and 149 descriptors at DS:06EC in one compilation unit. This preserves
BCC's reverse fixup order within each data record. Of the 1,062 populated
callback slots, 93 point at the resident stubs for overlay 82. The level
number follows the last descriptor at DS:30D4.

[gfxdata.asm](src/gfxdata.asm) generates position prefix codes and
their inverse lookup tables, the video and resource callbacks and
palette tags. [inputdat.asm](src/inputdat.asm) supplies the packed drawing
vector, timer state, keyboard translation tables and image tags. The two
palette code relocations in 0ADD fall between the first 70 far pointer
fixups and the last one.

Of the 144 medium-model library members, 35 supply runtime data before
the three C++ string modules. TLINK resolves their local pointers into
the linked `_TEXT` code. The application BSS reservation ends at
DS:8D54, where the runtime's exit table begins.

### Segment 4BEE is complete

FBOV row 84 identifies `_CVTSEG` at 4BEE:000E, also addressed as
DGROUP:619E. Its flag is 4, so the end word 000D is a group member
marker. The CVTFAK object and TLINK map give its size as two bytes.
Both bytes at file offsets 512EE–512EF match, as does the directory
row at 4A5B0 and its MZ relocation at 44F1:02A0.

Borland's `__REALCVTVECTOR` contains `B3 92`. TLINK resolves a near
offset fixup to 0000:92B3, so the vector itself has no MZ relocation.
The build now links the complete `cvtfak.asm` member from `CM.LIB`.
All 31 bytes of the shared printf and scanf fallback match. It writes
the floating-point format diagnostic to standard error and jumps to
the linked `_abort` routine at 0000:143A.

### Segments 4BEF through 4EDC are complete

The remaining DGROUP members have independent checks for their data,
directory rows and relocation records. Empty members have a directory
row but contribute no bytes. The TLINK map supplies their boundaries.

| FBOV row | Address | Member | Bytes | MZ relocations in data |
| ---: | --- | --- | ---: | ---: |
| 85 | 4BEF:0000 | `_SCNSEG` | 6 | 0 |
| 86 | 4BEF:0006 | `_CONST` | 0 | 0 |
| 87 | 4BEF:0006 | `_INIT_` | 48 | 3 |
| 88 | 4BF2:0006 | `_INITEND_` | 0 | 0 |
| 89 | 4BF2:0006 | `_EXIT_` | 12 | 2 |
| 90 | 4BF3:0002 | `_EXITEND_` | 0 | 0 |
| 91 | 4BF3:0002 | `_BSS` | 11,914 | 0 |
| 92 | 4EDB:000C | `_BSSEND` | 0 | 0 |
| 93 | 4EDC:0000 | `_STACK` | 128 | 0 |

The three near offsets in `__SCANTODVECTOR` resolve to the scanf
entry at 0000:92B8 in CVTFAK. The startup and exit arrays contain eight
and two six-byte callbacks respectively. Four zero bytes follow DGROUP
to align the separate stack. The initial MZ SS:SP is 4EDC:0080, at the
end of the resident image.

### Extending the build

The complete overlay list follows FBOV order in `OVERLAYS`.
`overlay_objects` gives the link order for overlays with multiple
compilation units. Preserve the order of their initialized data before
the part tables.

For resident code, UNITS in tools/layout.py lists contiguous file
intervals. With `--verify`, the layout check rejects missing or overlapping contributions.
Fragments sharing a code segment are compiled under a common DOS source
filename. Keep initialized data in DGROUP order when splitting a module.
