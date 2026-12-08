# Game 4729 (Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04729). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (3687136 top-level bytes in 32 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 6 raw-word lines |
| Functions named and described | pass, 58 of 58 named (0 author symbols), 58 of 58 described (9 by rule, 17 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 23194 of 23194 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 381292 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 24516 of 24516 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 9485 |
| code | 81944 |
| data | 3163642 |
| padding | 961 |
| unused | 431104 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][h Mailman].adf:bootblock | 1 | 16 | 1 |
| Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][h Mailman].adf:bootblock | 1 | 83 | 5 |
| Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL][h Mailman].adf:bootblock | 1 | 83 | 5 |
| Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL][h Mailman].adf:bootblock | 1 | 83 | 5 |
| logged disk load from Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][h Mailman].adf boot-block load | 1 | 94 | 2 |
| logged disk load from Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][h Mailman].adf boot-block load | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1089 | 15 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23068 | 25 |
| Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][h Mailman].adf:blocks 1100-1335 (bytes 563200-684032)#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL][h Mailman].adf:blocks 500-710 (bytes 256000-364032)#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][h Mailman].adf: custom-format (non-DOS) disk, 1598 non-empty blocks: matched against track-loaded segments
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][h Mailman].adf: custom-format (non-DOS) disk, 1529 non-empty blocks: matched against track-loaded segments
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL][h Mailman].adf: custom-format (non-DOS) disk, 1542 non-empty blocks: matched against track-loaded segments
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL][h Mailman].adf: custom-format (non-DOS) disk, 1521 non-empty blocks: matched against track-loaded segments
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][h Mailman].adf: the boot block reads 7168 bytes from disk offset 889856 to an address (found statically); recovered as a unit
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][h Mailman].adf: the boot block reads 1024 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address: 562 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 22632 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][h Mailman].adf: 2 logged loads cover 8192 bytes of the image
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][h Mailman].adf: blocks 4-10 (bytes 2048-5632) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.16)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][h Mailman].adf: blocks 20-350 (bytes 10240-179712) outside the filesystem hold data, not code (opcode density 0.021, entropy 6.93)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][h Mailman].adf: blocks 353-746 (bytes 180736-382464) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.89)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][h Mailman].adf: blocks 750-1599 (bytes 384000-819200) outside the filesystem hold data, not code (opcode density 0.006, entropy 7.05)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][h Mailman].adf: blocks 2-2 (bytes 1024-1536) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][h Mailman].adf: blocks 10-275 (bytes 5120-141312) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 96% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][h Mailman].adf: blocks 280-348 (bytes 143360-178688) hold a RNC2: Rob Northen RNC2 Compressor stream (35328 -> 69210 bytes)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][h Mailman].adf: blocks 350-380 (bytes 179200-195072) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.41)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][h Mailman].adf: blocks 390-645 (bytes 199680-330752) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 96% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][h Mailman].adf: blocks 650-715 (bytes 332800-366592) hold a RNC2: Rob Northen RNC2 Compressor stream (33792 -> 69152 bytes)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][h Mailman].adf: blocks 720-738 (bytes 368640-378368) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.23)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][h Mailman].adf: blocks 1040-1094 (bytes 532480-560640) hold a RNC2: Rob Northen RNC2 Compressor stream (28160 -> 69120 bytes)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][h Mailman].adf: blocks 1100-1335 (bytes 563200-684032) hold a RNC2: Rob Northen RNC2 Compressor stream (120832 -> 205762 bytes)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][h Mailman].adf:blocks 1100-1335 (bytes 563200-684032)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][h Mailman].adf: blocks 1340-1404 (bytes 686080-719360) hold a RNC2: Rob Northen RNC2 Compressor stream (33280 -> 70656 bytes)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][h Mailman].adf: blocks 1410-1489 (bytes 721920-762880) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.33)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][h Mailman].adf: blocks 1491-1493 (bytes 763392-764928) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.09)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][h Mailman].adf: blocks 1498-1553 (bytes 766976-795648) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.32)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][h Mailman].adf: blocks 1560-1599 (bytes 798720-819200) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.36)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL][h Mailman].adf: blocks 2-2 (bytes 1024-1536) outside the filesystem hold data, not code (opcode density 0.004, entropy 0.08)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL][h Mailman].adf: blocks 10-353 (bytes 5120-181248) hold a RNC2: Rob Northen RNC2 Compressor stream (176128 -> 231274 bytes)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL][h Mailman].adf: blocks 360-447 (bytes 184320-229376) hold a RNC2: Rob Northen RNC2 Compressor stream (45056 -> 74240 bytes)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL][h Mailman].adf: blocks 450-490 (bytes 230400-251392) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.06)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL][h Mailman].adf: blocks 500-710 (bytes 256000-364032) hold a RNC2: Rob Northen RNC2 Compressor stream (108032 -> 175530 bytes)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL][h Mailman].adf:blocks 500-710 (bytes 256000-364032)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL][h Mailman].adf: blocks 720-783 (bytes 368640-401408) hold a RNC2: Rob Northen RNC2 Compressor stream (32768 -> 73216 bytes)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL][h Mailman].adf: blocks 790-1045 (bytes 404480-535552) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 88% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL][h Mailman].adf: blocks 1050-1105 (bytes 537600-566272) hold a RNC2: Rob Northen RNC2 Compressor stream (28672 -> 72704 bytes)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL][h Mailman].adf: blocks 1110-1143 (bytes 568320-585728) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.12)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL][h Mailman].adf: blocks 1150-1377 (bytes 588800-705536) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 95% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL][h Mailman].adf: blocks 1380-1558 (bytes 706560-798208) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.57)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL][h Mailman].adf: blocks 1560-1599 (bytes 798720-819200) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.37)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL][h Mailman].adf: blocks 2-2 (bytes 1024-1536) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL][h Mailman].adf: blocks 10-291 (bytes 5120-149504) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 96% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL][h Mailman].adf: blocks 300-361 (bytes 153600-185344) hold a RNC2: Rob Northen RNC2 Compressor stream (31744 -> 75264 bytes)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL][h Mailman].adf: blocks 370-399 (bytes 189440-204800) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.11)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL][h Mailman].adf: blocks 410-678 (bytes 209920-347648) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 96% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL][h Mailman].adf: blocks 680-747 (bytes 348160-382976) hold a RNC2: Rob Northen RNC2 Compressor stream (34816 -> 75264 bytes)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL][h Mailman].adf: blocks 750-770 (bytes 384000-394752) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.17)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL][h Mailman].adf: blocks 780-1056 (bytes 399360-541184) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 89% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL][h Mailman].adf: blocks 1060-1116 (bytes 542720-571904) hold a RNC2: Rob Northen RNC2 Compressor stream (29184 -> 73216 bytes)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL][h Mailman].adf: blocks 1120-1393 (bytes 573440-713728) hold 5 packed streams (C: Compact, RNC2: Rob Northen RNC2 Compressor) found by scanning, 89% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL][h Mailman].adf: blocks 1400-1473 (bytes 716800-754688) hold a RNC2: Rob Northen RNC2 Compressor stream (37888 -> 69120 bytes)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL][h Mailman].adf: blocks 1480-1500 (bytes 757760-768512) outside the filesystem hold data, not code (opcode density 0.008, entropy 5.92)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL][h Mailman].adf: blocks 1510-1584 (bytes 773120-811520) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.46)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][h Mailman]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL][h Mailman].adf: blocks 1590-1599 (bytes 814080-819200) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.43)
- 2 never-loaded region(s), 381292 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 1 packed track region(s), 146432 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][h Mailman].adf:bootblock

- `load_chip_code_and_jump`: Sets up two memory ranges via a library call at offset -456 in a6, saving all registers before calling into chip memory at address a fixed address and restoring them afterward.

### Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][h Mailman].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `initialize_hardware_and_copy_font_data`: Saves all registers, enables interrupts via INTENA, sets DMACON to 33776, clears chip memory from a fixed address to a fixed address in longword steps, zeroes 32 sprite position words starting at offset 320 of the custom registers, then calls a font-copy routine repeatedly for each entry in a data table.
- `copy_font_glyph_rows_to_chip_memory`: Reads a null-terminated string of character codes from the pointer in a1, subtracting 32 from each to index into an 8-byte-per-entry source table.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.

### Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL][h Mailman].adf:bootblock

- `boot_entry_2`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `initialize_hardware_and_copy_font_data_2`: Saves all registers, enables interrupts via INTENA, sets DMACON to 33776, clears chip memory from a fixed address to a fixed address in longword steps, zeroes 32 sprite position words starting at offset 320 of the custom registers, then calls a font-copy routine repeatedly for each entry in a data table.
- `copy_font_glyph_rows_to_chip_memory_2`: Reads a null-terminated string of character codes from the pointer in a1, subtracting 32 from each to index into an 8-byte-per-entry source table.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.

### Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL][h Mailman].adf:bootblock

- `boot_entry_3`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `initialize_hardware_and_load_font`: Disables interrupts, enables DMA channels for blitter and bitplane, clears chip memory from address an address to an address in longword increments, zeroes all 32 sprite position registers starting at offset 320 of the custom registers, then calls a font-glyph copy routine with two dimension parameters read from a data table.
- `copy_char_tiles_to_vram`: Reads a null-terminated string of character indices from the pointer in a1, subtracting 32 from each byte to index into an 8-byte-per-entry source table.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.

### logged disk load from Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][h Mailman].adf boot-block load

- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_render_state`: Processes rendering states by dispatching on a global word variable and handling text decoding into a bitmap buffer, followed by computing parallax scroll offsets and drawing background tiles with depth effects using integer square root approximation.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `check_timer_and_update_audio`: Saves registers d0-d7/a0-a6, increments a global byte counter at offset 416f7, then compares it against a threshold byte; if the counter has not exceeded the threshold it branches away.
- `update_audio_channel_periods`: Updates four audio channel period values by writing to AUD0LCH, AUD1LCH, AUD2LCH, and AUD3LCH hardware registers.
- `process_scroll_layer_entry`: Processes one scroll layer entry by extracting a combined command nibble from bytes 0 and 2 of the structure in a6, looking up a stage descriptor via a table indexed by that value, computing the layer's pixel-data pointer and scroll dimensions (clamping height to 64), then dispatching to sub-handlers based on the low nibble of byte 2 for commands such as scroll adjustment or boundary lookup.
- `dispatch_scroll_command_nibble`: Calls another routine, then reads the low nibble of the word at offset 2 of the structure in a6 and branches to one of several handlers based on that value (0 through 7, plus 14).
- `dispatch_scroll_command_nibble_2`: Reads a nibble from offset 3 of the structure in a6, adjusts the 16-bit scroll position at offset 16 by subtracting or adding it with clamping to bounds (decimal 855 and 11304), or looks up a value in a table indexed by byte at offset 18, then stores the result to offset 6 of the structure in a5.
- `search_boundary_table_for_scroll_limit`: Reads a 12-bit value from offset 0 of the structure in a6, then searches a table of 16-bit entries indexed by byte at offset 18 times 74 for the first entry greater than or equal to that value.
- `clamp_scroll_position_and_search`: Checks a word at offset 24 of the structure in a6; if nonzero, adds or subtracts a byte from offset 23 to the word at offset 16 depending on a direction flag at offset 22, clamping the result against the value at offset 24 and clearing that limit.
- `update_scroll_position_from_input_state`: Reads a byte at offset 27 of the structure in a6 as a row index (shifted right by 2, masked to 5 bits), looks up a value from a table pointed to by a4, and scales it by a speed nibble at offset 26 using multiply and shift.
- `dispatch_command_nibble_handlers`: Calls another routine, then reads the low nibble of byte 2 of the structure in a6 as a command type and branches to one of several handlers (types 9, B, C, D, E, F) or falls through to a default handler.
- `dispatch_input_nibble_to_handler_routines`: A large dispatch block that reads the low nibble of byte at offset 3 of the structure in a6 and branches to one of many sub-handlers based on its value.
- `clear_sprite_entry`: The routine reads a nibble from a byte in a structure, uses it as an index into a global table and adds the result to another byte in the same structure.
- `transform_packed_nibble_triples`: Extracts three 4-bit nibbles from d1, subtracts corresponding nibbles from d0, multiplies each difference by a scale factor in d2, shifts right by four, masks the results into separate byte and word fields, adds back the original nibbles from d0, and combines all three via bitwise OR into d3 before returning.
- `integer_sqrt_approximation`: Computes an integer square root of an unsigned input by starting from a bit-length estimate and repeating divide-and-average steps until the estimate stops changing.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_bset_rts`: Short code fragment that merges 40 into the memory at a6 (advancing a6), then merges 4 into the stack, then sets bit d7 of the memory at an offset from a1, then returns.
- `expand_bitmask_to_structure`: Reads a bitmask from a buffer in a0 and, for every set bit, sets a corresponding bit in a multi-byte structure pointed to by a1 at offsets 8, 9, and 10.
- `propagate_collision_bits`: The routine reads a small bitfield from a source byte pointer and, using a set of bit indices supplied in registers, sets corresponding bits in two bytes located at offsets eight and nine from a base pointer, and continues the same pattern into further bytes.
- `expand_bitmask_adjacency_bits`: Reads individual bits from a source bitmask buffer pointed to by a0, byte by byte across offsets 0 through at least 8, and for each set bit found, sets a corresponding adjacent bit in the destination structure pointed to by a1 at offsets 7 through 12.
- `expand_bitmask_to_adjacency_matrix`: Reads a multi-byte bitmask from a buffer in a0 and, for every set bit, updates a corresponding bit in a target structure pointed to by a1 at offsets 7, 8, and 9 based on a predefined mapping of bit positions.
- `propagate_bitfield_mappings`: Reads bits from a source bitfield at a byte pointer and, based on bit indices stored in registers, conditionally sets specific bits in a series of destination bytes located at increasing offsets from a base pointer.
- `expand_bitmask_to_structure_2`: Reads bits from a source buffer pointed to by a0 and, based on the bit position, sets corresponding bits in a destination structure pointed to by a1 at offsets 6, 7, and 8.
- `copy_bitfield_to_bytes`: The routine tests individual bits in four consecutive bytes pointed to by a pointer and sets corresponding bits in three bytes at offsets six, seven and eight from a base pointer.
- `propagate_bitmask_bytes`: The routine copies bits from three bytes pointed to by a pointer using a set of bit indices supplied in registers, and ORs the corresponding bits into three consecutive bytes pointed to by another pointer.
- `map_bits_to_bitmask`: Reads a bitstream from a buffer in a0 and, based on the value of each bit, sets specific bits in a three-byte bitmask located at offsets 5, 6, and 7 of a structure pointed to by a1.
- `propagate_bitmask_flags`: The routine reads a four-byte bitmask from a pointer and, using several input registers as bit selectors, sets corresponding bits in three bytes located at offsets five, six and seven from a base pointer.
- `copy_bitfield_to_bytes_2`: The routine copies bits selected by eight bit indices from four consecutive bytes pointed to by a pointer into three consecutive bytes pointed to by an integer offset.
- `map_bitmask_to_structure`: Reads bits from a source buffer pointed to by a0 and, based on the bit position, sets corresponding bits in a destination structure pointed to by a1 at offsets 4 through 7.
- `map_collision_bits`: The routine reads a source byte stream through a pointer and, based on a set of bit tests driven by several registers, sets individual bits in three consecutive bytes pointed to by another pointer.
- `propagate_bitmask_to_bytes`: The routine copies bits from four bytes pointed to by a pointer into three bytes at an offset from a pointer.
- `map_bitmask_to_structure_2`: Reads bits from a source buffer pointed to by a0 and, based on the bit position, sets corresponding bits in a target structure pointed to by a1 at offsets 3 through 6.
- `expand_bitmask_to_structure_3`: Reads a bitmask from a source buffer pointed to by a0 and, based on the status of specific bits, sets corresponding bits in a destination structure pointed to by a1 at offsets 3, 4, and 5.
- `map_bits_to_bitmask_2`: Reads a sequence of bits from a source buffer pointed to by a0 and, based on the position of each set bit, sets corresponding bits in a destination buffer pointed to by a1 at various offsets.
- `copy_bits_to_output_bytes`: The routine copies bits from four input bytes pointed to by a pointer, using bit positions supplied in registers, into four output bytes pointed to by an integer pointer.
- `copy_bitfield_to_bytes_3`: The routine copies bits selected by a set of bit indices from four consecutive bytes pointed to by a pointer into three consecutive bytes pointed to by an integer pointer, setting destination bits according to the source bits.
- `map_bits_to_bitmask_3`: Reads bits from a source buffer pointed to by a0 and, based on the bit position, sets corresponding bits in a destination buffer pointed to by a1.
- `copy_bitplane_mask`: The routine copies bits from a four-byte source pointed to by a pointer, using bit positions supplied in registers, into four consecutive bytes pointed to by an integer pointer by setting individual bits with OR operations.
- `propagate_bitmask_bytes_2`: The routine reads a source byte stream via a pointer and, using a set of bit positions supplied in registers, conditionally sets bits in three destination bytes pointed to by an offset.
- `map_bit_permutation`: Reads bits from a source buffer pointed to by a0 and, based on a bit-mapping pattern defined by registers d0 through d7, sets corresponding bits in a destination buffer pointed to by a1.
- `map_bitfield_to_bytes`: Maps bits from four input bytes pointed to by a0 into four output bytes pointed to by a1 using a fixed permutation defined by d0, d1, and d2 through d7.
