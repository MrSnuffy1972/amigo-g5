# Game 4725 (Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][t +2 SCX]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04725). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (3610944 top-level bytes in 32 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 11 of 11 units identical (bytes and relocations), 8 raw-word lines |
| Functions named and described | pass, 67 of 67 named (0 author symbols), 67 of 67 described (27 by rule, 36 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1111 of 1111 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 381292 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1700 of 1700 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 26686 |
| code | 6104 |
| data | 3168700 |
| padding | 878 |
| unused | 408576 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +2 SCX].adf:bootblock | 1 | 23 | 1 |
| Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL].adf:bootblock | 1 | 39 | 3 |
| Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf:bootblock | 1 | 39 | 3 |
| Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf:bootblock | 1 | 39 | 3 |
| logged disk load from Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +2 SCX].adf boot-block load | 1 | 163 | 3 |
| logged disk load from Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +2 SCX].adf boot-block load | 1 | 94 | 2 |
| logged disk load from Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +2 SCX].adf boot-block load | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1289 | 51 |
| Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL].adf:blocks 1100-1335 (bytes 563200-684032)#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf:blocks 500-710 (bytes 256000-364032)#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][t +2 SCX]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +2 SCX].adf: custom-format (non-DOS) disk, 1642 non-empty blocks: matched against track-loaded segments
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 2 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL].adf: custom-format (non-DOS) disk, 1529 non-empty blocks: matched against track-loaded segments
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 3 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf: custom-format (non-DOS) disk, 1542 non-empty blocks: matched against track-loaded segments
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 4 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf: custom-format (non-DOS) disk, 1521 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 527 of the 1103 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][t +2 SCX]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +2 SCX].adf: the boot block reads 18944 bytes from disk offset 844800 to an address (found statically); recovered as a unit
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][t +2 SCX]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +2 SCX].adf: the boot block reads 7168 bytes from disk offset 889856 to an address (found statically); recovered as a unit
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][t +2 SCX]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +2 SCX].adf: the boot block reads 1024 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- prefix run f150 ignored: it logged 120718 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 120718 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address (play-rs-m1500): 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 958 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][t +2 SCX]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +2 SCX].adf: 3 logged loads cover 27136 bytes of the image
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][t +2 SCX]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +2 SCX].adf: blocks 4-10 (bytes 2048-5632) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.16)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][t +2 SCX]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +2 SCX].adf: blocks 20-350 (bytes 10240-179712) outside the filesystem hold data, not code (opcode density 0.021, entropy 6.93)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][t +2 SCX]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +2 SCX].adf: blocks 353-746 (bytes 180736-382464) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.89)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][t +2 SCX]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +2 SCX].adf: blocks 750-1599 (bytes 384000-819200) outside the filesystem hold data, not code (opcode density 0.006, entropy 7.05)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][t +2 SCX]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +2 SCX].adf: blocks 1687-1693 (bytes 863744-867328) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.46)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 2 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL].adf: blocks 2-2 (bytes 1024-1536) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 2 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL].adf: blocks 10-275 (bytes 5120-141312) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 96% of the bytes
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 2 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL].adf: blocks 280-348 (bytes 143360-178688) hold a RNC2: Rob Northen RNC2 Compressor stream (35328 -> 69210 bytes)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 2 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL].adf: blocks 350-380 (bytes 179200-195072) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.41)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 2 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL].adf: blocks 390-645 (bytes 199680-330752) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 96% of the bytes
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 2 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL].adf: blocks 650-715 (bytes 332800-366592) hold a RNC2: Rob Northen RNC2 Compressor stream (33792 -> 69152 bytes)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 2 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL].adf: blocks 720-738 (bytes 368640-378368) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.23)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 2 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL].adf: blocks 1040-1094 (bytes 532480-560640) hold a RNC2: Rob Northen RNC2 Compressor stream (28160 -> 69120 bytes)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 2 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL].adf: blocks 1100-1335 (bytes 563200-684032) hold a RNC2: Rob Northen RNC2 Compressor stream (120832 -> 205762 bytes)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 2 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL].adf:blocks 1100-1335 (bytes 563200-684032)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 2 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL].adf: blocks 1340-1404 (bytes 686080-719360) hold a RNC2: Rob Northen RNC2 Compressor stream (33280 -> 70656 bytes)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 2 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL].adf: blocks 1410-1489 (bytes 721920-762880) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.33)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 2 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL].adf: blocks 1491-1493 (bytes 763392-764928) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.09)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 2 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL].adf: blocks 1498-1553 (bytes 766976-795648) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.32)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 2 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL].adf: blocks 1560-1599 (bytes 798720-819200) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.36)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 3 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf: blocks 2-2 (bytes 1024-1536) outside the filesystem hold data, not code (opcode density 0.004, entropy 0.08)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 3 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf: blocks 10-353 (bytes 5120-181248) hold a RNC2: Rob Northen RNC2 Compressor stream (176128 -> 231274 bytes)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 3 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf: blocks 360-447 (bytes 184320-229376) hold a RNC2: Rob Northen RNC2 Compressor stream (45056 -> 74240 bytes)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 3 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf: blocks 450-490 (bytes 230400-251392) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.06)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 3 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf: blocks 500-710 (bytes 256000-364032) hold a RNC2: Rob Northen RNC2 Compressor stream (108032 -> 175530 bytes)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 3 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf:blocks 500-710 (bytes 256000-364032)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 3 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf: blocks 720-783 (bytes 368640-401408) hold a RNC2: Rob Northen RNC2 Compressor stream (32768 -> 73216 bytes)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 3 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf: blocks 790-1045 (bytes 404480-535552) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 88% of the bytes
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 3 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf: blocks 1050-1105 (bytes 537600-566272) hold a RNC2: Rob Northen RNC2 Compressor stream (28672 -> 72704 bytes)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 3 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf: blocks 1110-1143 (bytes 568320-585728) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.12)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 3 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf: blocks 1150-1377 (bytes 588800-705536) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 95% of the bytes
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 3 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf: blocks 1380-1558 (bytes 706560-798208) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.57)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 3 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf: blocks 1560-1599 (bytes 798720-819200) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.37)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 4 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf: blocks 2-2 (bytes 1024-1536) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 4 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf: blocks 10-291 (bytes 5120-149504) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 96% of the bytes
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 4 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf: blocks 300-361 (bytes 153600-185344) hold a RNC2: Rob Northen RNC2 Compressor stream (31744 -> 75264 bytes)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 4 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf: blocks 370-399 (bytes 189440-204800) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.11)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 4 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf: blocks 410-678 (bytes 209920-347648) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 96% of the bytes
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 4 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf: blocks 680-747 (bytes 348160-382976) hold a RNC2: Rob Northen RNC2 Compressor stream (34816 -> 75264 bytes)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 4 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf: blocks 750-770 (bytes 384000-394752) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.17)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 4 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf: blocks 780-1056 (bytes 399360-541184) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 89% of the bytes
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 4 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf: blocks 1060-1116 (bytes 542720-571904) hold a RNC2: Rob Northen RNC2 Compressor stream (29184 -> 73216 bytes)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 4 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf: blocks 1120-1393 (bytes 573440-713728) hold 5 packed streams (C: Compact, RNC2: Rob Northen RNC2 Compressor) found by scanning, 89% of the bytes
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 4 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf: blocks 1400-1473 (bytes 716800-754688) hold a RNC2: Rob Northen RNC2 Compressor stream (37888 -> 69120 bytes)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 4 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf: blocks 1480-1500 (bytes 757760-768512) outside the filesystem hold data, not code (opcode density 0.008, entropy 5.92)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 4 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf: blocks 1510-1584 (bytes 773120-811520) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.46)
- street fighter ii - the world warrior (1992)(u.s. gold)(disk 4 of 4)[cr csl]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf: blocks 1590-1599 (bytes 814080-819200) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.43)
- 2 never-loaded region(s), 381292 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 1 packed track region(s), 146432 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +2 SCX].adf:bootblock

- `boot_block_load_and_jump`: Loads three memory segments via a library call at offset -456 in the Exec base, saving and restoring all registers around the first two calls.

### Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL].adf:bootblock

- `frag_lea_move_trap`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then raises software trap 0.
- `initialize_hardware_and_copy_vectors`: Raises the interrupt priority level to 7, sets the stack pointer to a fixed address, loads the Custom chip base into a6, writes 32767 to DMACON, INTENA, and INTREQ registers at offsets 150, 154, and 156.
- `clear_chip_memory_and_jump`: Clears 9984 longwords of Chip RAM starting at address 16384 by looping with a counter initialized to 9999, then copies 41 blocks of three longwords from a ROM table into Chip RAM at 18956 with a stride of 28 bytes per block.

### Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf:bootblock

- `frag_lea_move_trap_2`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then raises software trap 0.
- `initialize_hardware_and_copy_vectors_2`: Raises the interrupt priority level to 7, sets the stack pointer to a fixed address, loads the Custom chip base into a6, writes 32767 to DMACON, INTENA, and INTREQ registers at offsets 150, 154, and 156.
- `clear_chip_memory_and_jump_2`: Clears 9984 longwords of Chip RAM starting at address 16384 by looping with a counter initialized to 9999, then copies 41 blocks of three longwords from a ROM table into Chip RAM at 18956 with a stride of 28 bytes per block.

### Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf:bootblock

- `frag_lea_move_trap_3`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then raises software trap 0.
- `disable_interrupts_copy_jump_table`: Raises the interrupt priority level to 7, sets the stack pointer to chip RAM at offset 32752, and writes 32767 to three consecutive Custom registers at offsets 150, 154, and 156 of the chip memory base.
- `clear_chip_memory_and_init_struct`: Clears 10000 longwords of chip memory starting at address 4000, then copies 41 entries of three longwords each from a ROM table into chip memory at offset 4a0c with a stride of 40 bytes per entry.

### logged disk load from Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +2 SCX].adf boot-block load

- `decompress_huffman_encoded_block`: Decompresses a Huffman-encoded data block by reading bit flags from a bitstream via repeated calls to a bit-reading routine, using the decoded values as offsets and lengths into a global dictionary table, and writing the resulting bytes backward into a destination buffer starting from a high address.
- `store_word_and_shift_register`: Pops a long from the stack into d0, stores its low byte in d7, writes that word to the address in a5, sets condition-code bit 4, rotates d0 right through extend by one bit, then returns.
- `decompress_and_load_data_block`: Reads a count byte from d1, then loops shifting d0 right and calling another routine when the low bit is zero, accumulating bits into d2 via ADDX. After the loop it uses d2 as an index to copy bytes backward within a buffer pointed to by a2, then checks if the source pointer in a1 has passed the end of the compressed data at a fixed address before branching back or falling through.

### logged disk load from Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][t +2 SCX].adf boot-block load

- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `load_chip_segments_via_cache`: Sets up two chip memory segments by writing source address, destination address, and length into offsets 36, 40, and 44 of a structure pointed to by a1, then calls the library function at offset -456 in a6 to load each segment.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_and_main_loop`: Saves all registers, disables interrupts by writing 32767 to the interrupt-enable register, zeroes bitmaps at chip RAM address an address and sets up four blitter descriptor entries with a stride of 1640 bytes each.
- `frag_st_rts`: Short code fragment that sets the memory at an offset from a4 to all ones, then returns.
- `frag_lea_moveq_move_subq_bne_bra`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then loads 24 into d0, then loads the address of a fixed memory address into a2, then copies the memory at a2 (advancing a2) to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_cmpa_bne_clr_rts`: Short code fragment that compares a5 with an address, then branches if the last result was not zero, then clears the memory at an offset from a5, then returns.
- `frag_addq_rts`: Short code fragment that adds 2 to the memory at an offset from a5, then returns.
- `copy_bytes_from_rom_table`: Tests the byte at offset 0 of the structure pointed to by a0; if it is zero it skips ahead.
- `store_flag_and_copy_bytes`: Stores the value 74 into a global variable, then tests the byte at offset 1 of the structure pointed to by a0; if that byte is zero it skips ahead.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `process_pending_flags_and_return`: Saves all registers, then checks three flag bytes at offsets -20315, -20316, and -20314 from a4.
- `frag_cmpi_bne_bsr_tst_bpl_clr_rts`: Short code fragment that compares the memory at an offset from a6 with 255, then branches if the last result was not zero, then calls another routine, then tests a fixed memory address, then branches if the last result was not negative, then clears the memory at an offset from a4, then returns.
- `display_two_text_sequences_sequentially`: Sets a line counter to 7, toggles a global byte, sets a repeat count to 20, points a data pointer to a table at offset -17391 from a4, and sets an active flag.
- `display_two_text_sequences`: Initializes a text display state by writing 8 to a column counter, toggling a global flag, setting a line delay to 20, storing a pointer to a first text buffer at offset -17391 from a4, and activating the display.
- `display_single_text_sequence`: Reads a word from offset -20948 relative to a4 into the column counter at offset -18616, stores the incremented pointer as the data source, and sets the active flag.
- `frag_move_st_rts`: Short code fragment that copies 0 to the memory at an offset from a4 (2 times in a row), then copies 319 to the memory at an offset from a4, then copies 143 to the memory at an offset from a4, then copies the memory at an offset from a4 to the memory at an offset from a4 (2 times in a row), then sets the memory at an offset from a4 to all ones, then returns.
- `update_clipped_line_segment`: Clamps a line segment's four endpoint coordinates stored in the frame at negative offsets from a4 against boundary values using increments of 4 for horizontal bounds and 8 for vertical bounds, then builds an array of ten vertex pairs (x,y) into a local buffer by combining the clamped endpoints with the original start coordinate incremented or decremented by one.
- `initialize_blitter_and_draw_lines`: Writes fixed blitter control values to the hardware registers via a6, reads two coordinate words from a structure at a4 and stores them into a bounding box in memory with five-pixel padding clamped to bounds of 319 horizontally and 120 vertically.
- `run_two_text_display_sequences`: Calls one routine to set up and run a first text sequence, waits for a hardware register at offset 6 of the structure in a6 to equal 255 before calling another routine until the active flag clears.
- `queue_two_text_messages`: Stores 7 as a countdown value, then selects one of two text message sources based on a global flag and copies the first word from the chosen source into a display buffer pointer while advancing the pointer past it.
- `initialize_display_and_run_timed_text`: Sets a flag byte, writes several values to the structure in a6 (offsets 64, 68, 84, 102, 88), points a data pointer to a table at offset -17640 from a4, sets column to 0, line count to 3, repeat count to 1, and reload count to 4.
- `frag_st_rts_2`: Short code fragment that sets the memory at an offset from a4 to all ones, then returns.
- `init_dialog_state_and_dispatch`: Initializes several hardware registers via a6 (offsets 64, 68, 84, 102, 88) and sets up dialog-related fields in the structure pointed to by a4, including storing a pointer, zeroing two words, setting values of 6 and 4 at offsets -18600 and -18606, and activating a flag at offset -18612.
- `queue_blit_operations_with_delays`: Pushes three source addresses from offsets relative to a4 onto the stack as arguments for repeated calls to another routine that sets up blit descriptors.
- `frag_st_cmpi_bne_bsr_tst_rts`: Short code fragment that sets the memory at an offset from a4 to all ones, then compares the memory at an offset from a6 with 255, then branches if the last result was not zero, then calls another routine, then tests the memory at an offset from a4, then branches if the last result was not zero, then returns.
- `frag_cmpi_bne_move_bsr_subq_rts`: Short code fragment that compares the memory at an offset from a6 with 255, then branches if the last result was not zero, then compares the memory at an offset from a6 with 254, then branches if the last result was not zero, then copies d0 to the stack, then calls another routine, then copies the top of the stack to d0, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_pea_move_clr_st_rts`: Short code fragment that pushes the address of the memory at an offset from a4 onto the stack, then copies the top of the stack to the memory at an offset from a4, then clears the memory at an offset from a4 (2 times in a row), then sets the memory at an offset from a4 to all ones, then returns.
- `frag_pea_move_st_rts`: Short code fragment that pushes the address of the memory at an offset from a4 onto the stack, then copies the top of the stack to the memory at an offset from a4, then copies 280 to the memory at an offset from a4, then copies 12 to the memory at an offset from a4, then sets the memory at an offset from a4 to all ones, then returns.
- `frag_subq_bmi_bne_move_not_rts`: Short code fragment that subtracts 1 from the memory at an offset from a4, then branches if the last result was negative, then subtracts 1 from the memory at an offset from a4, then branches if the last result was not zero, then copies 9 to the memory at an offset from a4, then inverts the memory at an offset from a4, then returns.
- `frag_tst_beq_subq_bne_move_not_moveq`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a4, then branches if the last result was not zero, then copies 5 to the memory at an offset from a4, then inverts the memory at an offset from a4, then loads 95 into d2, then tests the memory at an offset from a4, then branches if the last result was zero.
- `load_coordinates_and_dispatch_row_copy`: Sets d2 to 32, reads two coordinate words from offsets -19588 and -19586 relative to a4 into d0 and d1, then branches forward.
- `process_text_display_line_buffer`: Checks an active flag at offset -18612 relative to a4; if set, decrements a countdown word and reloads it from another offset when it reaches zero.
- `start_blit_and_wait_busy`: Writes fixed blitter control values (consecutive-word mode, all-ones mask, size word) to hardware registers via a6, loads the destination pointer from a stored value at offset -16394 from a4 into register offset 84 of a6, clears the modulo at offset 102, and sets the size to 27860.
- `copy_sprite_row_to_chip_memory`: Computes a destination address in chip RAM at base a fixed address from two coordinate words and a character code, mapping the code through several ranges (space, plus, underscore, digits, letters) to a 0-based index.
- `find_containing_region_and_dispatch`: Reads two coordinate words from offsets -19590 and -19588 relative to a4 into d0 and d1.
- `update_scroll_position_with_clamping`: Reads a 16-bit value from offset 10 of the structure in a6 and uses its low byte to update a horizontal scroll position stored at offset -17920 from a4, applying a delta masked to 7 bits with wrapping arithmetic and clamping the result between 1 and a stored maximum at offset -17928.
- `compute_bitfield_from_coordinates`: Reads two coordinate words from offsets -17922 and -17924 relative to a4, adds constants 45, 1, and 54 to them respectively, shifts or halves each result, and tests the carry flag after each shift.
- `setup_blitter_line_draw`: Orders two endpoints, computes their horizontal and vertical distances and an octant code, then waits for the blitter to be free and writes line-drawing control values and a size word to its registers.
- `relocate_pointer_table_entries`: Walks a table of 28 word-sized offsets starting at a PC-relative address and rewrites each entry in place by adding the routine's own base address (loaded into d1 from a0) to the stored offset, converting relative offsets into absolute long-word addresses.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `frag_jmp_2`: Short code fragment that jumps to another point in the code.
- `frag_jmp_3`: Short code fragment that jumps to another point in the code.
- `frag_lea_bclr_tst_beq_bset_bra`: Short code fragment that loads the address of a location in the code into a5, then clears bit 0 of the memory at an offset from a5, then tests d0, then branches if the last result was zero, then sets bit 1 of the memory at an offset from a5, then jumps to another point in the code.
- `initialize_sprite_animation_system`: Clears bit 1 of a flag at offset 290 of the structure in a5, stores seven function pointers into consecutive longword slots starting at offset 0 of that structure, then stores a pointer to a data table and computes a second pointer by shifting a byte at offset 308 left by 4 and adding it to the first.
- `frag_move_bra`: Short code fragment that copies d0 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies d0 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_bra_movea_adda`: Short code fragment that copies d0 to the memory at an offset from a0, then jumps to another point in the code, then copies a4 to a3, then adds d2 to a3, then copies a3 to the memory at an offset from a0 (2 times in a row), then copies a2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_clr_bra`: Short code fragment that copies 1 to the memory at an offset from a5, then copies d0 to the memory at an offset from a5 (2 times in a row), then clears the memory at an offset from a5, then copies the memory at an offset from a5 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_clr_bra_2`: Short code fragment that copies 255 to the memory at an offset from a5, then copies d0 to the memory at an offset from a5 (2 times in a row), then clears the memory at an offset from a5, then jumps to another point in the code.
- `clear_sprite_priority_and_set_vscroll`: Clears bit 0 of a global flag byte, then loops four times clearing longwords at offsets 0, -4, -8 and -12 from an address in the chip memory range.
- `process_sprite_animation_frame`: Iterates over eight sprite animation slots, decoding per-frame command bytes from a data table to set position offsets, scroll deltas, and DMA blit parameters; writes copper-list entries with bit 15 set to DMACON for display synchronization, then loops back via dbra to process the next slot.
