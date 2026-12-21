# Checking Borland C++ 4.0 against TIM2

The February 15, 1994 disks supply BCC 4.00 and TLINK 6.00. The target is
`game/TIM2.EXE` with SHA-256
`028237bc6cd24026b9ea61c08b451992fce30ee82e157ecf90be4ed02bf5a071`.

Run from the TIM2 root with Python 3 and bsdtar. The second command also
compiles and links the probes using DOSBox-X. Replace the emulator path
with the local executable. Both commands unpack into a temporary directory.

```sh
python3 -B tools/bc40/verify.py
python3 -B tools/bc40/verify.py --dosbox /path/to/dosbox-x
```

## Results

The four functions in MATCH.C were inferred from x86 instructions. Field
names are placeholders. DRIVER.C gives the lookup table the original
offset of DS:3100. TLINK resolves the table reference. The check compares
the resulting MATCH_TEXT bytes directly, with no masks or patches.

| Function | TIM2 file offset | Exact bytes in both builds |
| --- | --- | ---: |
| lookup | 0x25C36 | 63 |
| init | 0x2DC9B | 24 |
| copy_pair | 0x33AC7 | 24 |
| branch | 0x2B49E | 35 |

The C build uses `-mm -2 -O -G -Z`. The C++ build adds `-k -P`.
These settings reproduce the samples. They do not uniquely identify the
original command line, source language, or compiler patch level.

## Runtime comparison

* C0M.OBJ matches 675 of 675 startup code bytes at 0x5400 after applying
  the target layout and TLINK call transformations in runtime.py. The
  model word at 0x56A1 is 0x8002, medium (far code, near data).
* The startup data matches 161 of 162 bytes. At 0x4B185 the EXE has the
  final digit of 1993 and the supplied C0M.OBJ has the final digit of 1994.
  The full reconstruction assembles C0.ASM from disk 21's START16.PAK
  with `/m /mx /q /d__MEDIUM__` and matches all 162 bytes. This probe
  continues to compare the prebuilt object.
* The OMF scan compares CODE segments with at least 16 fixed bytes,
  skipping link-time operands and allowing TLINK's far-call relaxation.
  It counts a location once when a block matches uniquely. CM.LIB gives
  128 distinct blocks (34,700 fixed bytes) and OVERLAY.LIB gives five
  (4,038 fixed bytes). These counts measure matches, not library coverage.
