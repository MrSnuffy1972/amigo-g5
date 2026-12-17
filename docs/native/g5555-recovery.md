# Game 5555 (Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f crack Angels][h Krayzi - Talisman][t +1 Angels]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05555). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (2704400 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 12 of 12 named (0 author symbols), 12 of 12 described (0 by rule, 3 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 126 of 126 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 52736 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 200 of 200 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 3584 |
| code | 1038 |
| data | 2444798 |
| padding | 4 |
| unused | 254976 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f crack Angels][h Krayzi - Talisman][t +1 Angels].adf:bootblock | 1 | 12 | 1 |
| logged disk load from Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f crack Angels][h Krayzi - Talisman][t +1 Angels].adf boot-block load | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 169 | 10 |
| Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f crack Angels][h Krayzi - Talisman][t +1 Angels].adf bytes 591872-644608 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f crack Angels][h Krayzi - Talisman][t +1 Angels]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f crack Angels][h Krayzi - Talisman][t +1 Angels].adf: custom-format (non-DOS) disk, 1754 non-empty blocks: matched against track-loaded segments
- shadow of the beast ii (1990)(psygnosis)(disk 2 of 3)(1)[cr angels]/Shadow of the Beast II (1990)(Psygnosis)(Disk 2 of 3)(1)[cr Angels].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- shadow of the beast ii (1990)(psygnosis)(disk 3 of 3)(2)[cr angels]/Shadow of the Beast II (1990)(Psygnosis)(Disk 3 of 3)(2)[cr Angels].adf: custom-format (non-DOS) disk, 1264 non-empty blocks: matched against track-loaded segments
- Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f crack Angels][h Krayzi - Talisman][t +1 Angels]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f crack Angels][h Krayzi - Talisman][t +1 Angels].adf: the boot block reads 3584 bytes from disk offset 845824 to an address (found statically); recovered as a unit
- runtime segment an address: 15 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 111 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f crack Angels][h Krayzi - Talisman][t +1 Angels]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f crack Angels][h Krayzi - Talisman][t +1 Angels].adf: bytes 591872-644608 look like code no run loaded: recovered position-independently (load address unknown)
- Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f crack Angels][h Krayzi - Talisman][t +1 Angels]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f crack Angels][h Krayzi - Talisman][t +1 Angels].adf: 2 logged loads cover 56320 bytes of the image
- Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f crack Angels][h Krayzi - Talisman][t +1 Angels]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f crack Angels][h Krayzi - Talisman][t +1 Angels].adf: blocks 2-1152 (bytes 1024-590336) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.88)
- Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f crack Angels][h Krayzi - Talisman][t +1 Angels]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f crack Angels][h Krayzi - Talisman][t +1 Angels].adf: blocks 1260-1651 (bytes 645120-845824) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.75)
- Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f crack Angels][h Krayzi - Talisman][t +1 Angels]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f crack Angels][h Krayzi - Talisman][t +1 Angels].adf: blocks 1659-1759 (bytes 849408-901120) hold ASCII text
- shadow of the beast ii (1990)(psygnosis)(disk 3 of 3)(2)[cr angels]/Shadow of the Beast II (1990)(Psygnosis)(Disk 3 of 3)(2)[cr Angels].adf: blocks 990-1759 (bytes 506880-901120) outside the filesystem hold data, not code (opcode density 0.006, entropy 4.72)
- 1 never-loaded region(s), 52736 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 2 packed track region(s), 1153024 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f crack Angels][h Krayzi - Talisman][t +1 Angels].adf:bootblock

- `fill_chip_and_jump_bootloader`: Sets up an IORequest structure in a1 with command 2, length 65536, and destination address chip memory at the low end, then calls DoIO. After the call returns, it fills 3584 bytes starting at absolute address 65536 by storing the bitwise complement of zero (all bits set) to each byte in a loop, then jumps to that filled region.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `load_chip_block_and_invert_buffer`: Issues two DoIO calls using an IORequest on the stack: the first loads 1024 bytes from chip address an address into a buffer pointed to by a4, and the second loads 1024 bytes from absolute address 64512 with no source offset.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `wait_vblank_shutdown_and_disable_dma`: Loops waiting until VHPOSR register reads value 248, then calls three subroutines and tests bit 6 of CIAA_PRA; if that bit is clear it falls through to shutdown, otherwise it loops back to wait for the next vertical blank.
- `copy_344_strided_words_hack`: Using a0 and d0, copies 344 words from offset 2 plus the stride to offset 2 while advancing a0 by that stride in the hacktro release.
- `blit_zero_modulo_block_hack`: Programs full blitter masks, zero modulos, control value 2544, source and destination pointers, and size 21524 before returning in the hacktro release.
- `blit_40_modulo_strip_hack`: Programs full blitter masks, 40-byte source and destination modulos, control value 2544, two pointers, and size 596 before returning in the hacktro release.
- `advance_timed_text_command_hack`: Decrements a countdown, scans a text record when it reaches zero, dispatches commands K or G, and advances the stored text pointer in the hacktro release.
- `render_k_text_and_reset_9_hack`: Calls the K preparation routine, measures text, centers it within 320 units, renders it, and resets the countdown to 9 in the hacktro release.
- `render_g_text_blit_reset_17_hack`: Calls the G preparation routine, measures and centers text using height 163, renders it, starts a blit, and sets countdown 17 in the hacktro release.
- `copy_ten_spaced_glyph_words_hack`: Derives a glyph table offset from the preceding character and copies ten words using four-byte source steps and the stored destination stride in the hacktro release.
- `copy_nineteen_glyph_words_hack`: Derives a glyph table offset from the preceding character and copies nineteen consecutive words using two-byte source steps and the stored destination stride in the hacktro release.
- `fill_eight_pointer_records_hack`: Splits one pointer across offsets 6 and 2 of eight records, advancing a0 by 8 bytes for each record in the hacktro release.
