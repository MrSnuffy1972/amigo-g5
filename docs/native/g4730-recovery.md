# Game 4730 (Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04730). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (2703424 top-level bytes in 26 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 1 of 1 named (0 author symbols), 1 of 1 described (1 by rule, 0 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1 of 1 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 42496 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1 of 1 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 2 |
| data | 2616889 |
| padding | 5 |
| unused | 86528 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf bytes 1024-40960 (code never loaded by a reference run) | 1 | 0 | 0 |
| Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf bytes 868352-870912 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: custom-format (non-DOS) disk, 1741 non-empty blocks: matched against track-loaded segments
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: custom-format (non-DOS) disk, 1697 non-empty blocks: matched against track-loaded segments
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: custom-format (non-DOS) disk, 1667 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 1 of the 562 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference crashes at an address (OSHLE RUNAWAY: PC reached an address after an address (op 00CC) A7=an address (A7)=an address, slid to exec.library -an address): 557 executed addresses of the slide through empty memory after it (an address) are not game code and are excluded from proof 4
- runtime segment an address (play-lgpwide): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: bytes 1024-40960 look like code no run loaded: recovered position-independently (load address unknown)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: bytes 868352-870912 look like code no run loaded: recovered position-independently (load address unknown)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: 1 logged loads cover 39936 bytes of the image
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 81-343 (bytes 41472-176128) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.91)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 346-739 (bytes 177152-378880) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.89)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 743-999 (bytes 380416-512000) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 99% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 1003-1249 (bytes 513536-640000) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 99% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 1253-1481 (bytes 641536-758784) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 99% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 1483-1718 (bytes 759296-880128) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 99% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 104-158 (bytes 53248-81408) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 99% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 164-228 (bytes 83968-117248) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 98% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 234-283 (bytes 119808-145408) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.61)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 285-287 (bytes 145920-147456) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.09)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 292-348 (bytes 149504-178688) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.27)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 354-384 (bytes 181248-197120) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.42)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 394-758 (bytes 201728-388608) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 94% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 764-990 (bytes 391168-507392) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 99% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 994-1205 (bytes 508928-617472) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 99% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 1214-1431 (bytes 621568-733184) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 99% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 1434-1522 (bytes 734208-779776) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 98% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 1524-1580 (bytes 780288-809472) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 97% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 1584-1648 (bytes 811008-844288) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 97% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 1655-1759 (bytes 847360-901120) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 94% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: 1 logged loads cover 2560 bytes of the image
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 2-73 (bytes 1024-37888) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.63)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 75-115 (bytes 38400-59392) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.06)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 125-159 (bytes 64000-81920) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.03)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 165-436 (bytes 84480-223744) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 99% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 445-703 (bytes 227840-360448) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 99% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 705-952 (bytes 360960-487936) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 99% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 955-1199 (bytes 488960-614400) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 99% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 1205-1267 (bytes 616960-649216) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 98% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 1275-1343 (bytes 652800-688128) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 97% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 1345-1402 (bytes 688640-718336) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 97% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 1406-1479 (bytes 719872-757760) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 99% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 1486-1560 (bytes 760832-799232) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.46)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 1566-1596 (bytes 801792-817664) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.02)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 1606-1626 (bytes 822272-833024) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.19)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 1636-1686 (bytes 837632-863744) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.28)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 1705-1708 (bytes 872960-875008) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.91)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 3)[cr CSL][h Defjam - CCS][Quarterback 5.0 archive].adf: blocks 1716-1759 (bytes 878592-901120) outside the filesystem hold data, not code (opcode density 0.019, entropy 6.82)
- 2 never-loaded region(s), 42496 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 2 packed track region(s), 69120 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
