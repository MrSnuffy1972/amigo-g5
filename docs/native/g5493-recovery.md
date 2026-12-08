# Game 5493 (Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CLS - RZR][h Majic 12]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05493). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (902160 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 12 of 12 named (0 author symbols), 12 of 12 described (0 by rule, 3 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 124 of 124 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 3072 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 200 of 200 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 3584 |
| code | 1038 |
| data | 882176 |
| padding | 2 |
| unused | 15360 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CLS - RZR][h Majic 12].adf:bootblock | 1 | 12 | 1 |
| logged disk load from Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CLS - RZR][h Majic 12].adf boot-block load | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 169 | 10 |
| Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CLS - RZR][h Majic 12].adf bytes 1024-4096 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CLS - RZR][h Majic 12]/Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CLS - RZR][h Majic 12].adf: custom-format (non-DOS) disk, 1728 non-empty blocks: matched against track-loaded segments
- Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CLS - RZR][h Majic 12]/Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CLS - RZR][h Majic 12].adf: the boot block reads 3584 bytes from disk offset 890880 to an address (found statically); recovered as a unit
- runtime segment an address: 15 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 109 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CLS - RZR][h Majic 12]/Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CLS - RZR][h Majic 12].adf: bytes 1024-4096 look like code no run loaded: recovered position-independently (load address unknown)
- Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CLS - RZR][h Majic 12]/Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CLS - RZR][h Majic 12].adf: 2 logged loads cover 6656 bytes of the image
- Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CLS - RZR][h Majic 12]/Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CLS - RZR][h Majic 12].adf: blocks 22-1736 (bytes 11264-889344) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.68)
- 1 never-loaded region(s), 3072 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr CLS - RZR][h Majic 12].adf:bootblock

- `fill_chip_memory_and_jump`: Sets up an Exec DoIO request to load data into chip memory at address 65536 with length 3584 bytes, calls DoIO, then fills 3584 bytes starting at address 65536 by storing the bitwise complement of each byte (initialized to zero) in a loop, and finally jumps to address 65536.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `load_chip_then_complement_block`: Issues two Exec DoIO calls: the first loads data from chip address an address into the buffer pointed to by a4 with length 1024 bytes, and the second loads from fixed address 64512 into the same buffer with length 1024 bytes.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `wait_vblank_shutdown_and_exit`: Waits until VHPOSR equals 248, calls three subroutines, then tests CIAA_PRA bit 6 and loops back if set.
- `copy_344_strided_words_hack`: Using a0 and d0, copies 344 words from offset 2 plus the stride to offset 2 while advancing a0 by that stride in the hacktro release.
- `blit_zero_modulo_block_hack`: Programs full blitter masks, zero modulos, control value 2544, source and destination pointers, and size 21524 before returning in the hacktro release.
- `blit_40_modulo_strip_hack`: Programs full blitter masks, 40-byte source and destination modulos, control value 2544, two pointers, and size 596 before returning in the hacktro release.
- `advance_timed_text_command_hack`: Decrements a countdown, scans a text record when it reaches zero, dispatches commands K or G, and advances the stored text pointer in the hacktro release.
- `render_k_text_and_reset_9_hack`: Calls the K preparation routine, measures text, centers it within 320 units, renders it, and resets the countdown to 9 in the hacktro release.
- `render_g_text_blit_reset_17_hack`: Calls the G preparation routine, measures and centers text using height 163, renders it, starts a blit, and sets countdown 17 in the hacktro release.
- `copy_ten_spaced_glyph_words_hack`: Derives a glyph table offset from the preceding character and copies ten words using four-byte source steps and the stored destination stride in the hacktro release.
- `copy_nineteen_glyph_words_hack`: Derives a glyph table offset from the preceding character and copies nineteen consecutive words using two-byte source steps and the stored destination stride in the hacktro release.
- `fill_eight_pointer_records_hack`: Splits one pointer across offsets 6 and 2 of eight records, advancing a0 by 8 bytes for each record in the hacktro release.
