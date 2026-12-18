# Game 4610 (ork (1991)(psygnosis)[cr skr]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04610). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1808368 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 8 raw-word lines |
| Functions named and described | pass, 14 of 14 named (0 author symbols), 14 of 14 described (2 by rule, 12 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 627 of 627 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 789 of 789 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 123626 |
| code | 2748 |
| data | 1681994 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Ork (1991)(Psygnosis)[cr SKR](Disk 1 of 2).adf:bootblock | 1 | 26 | 1 |
| logged disk load from Ork (1991)(Psygnosis)[cr SKR](Disk 1 of 2).adf boot-block load | 1 | 0 | 0 |
| logged disk load from Ork (1991)(Psygnosis)[cr SKR](Disk 1 of 2).adf boot-block load | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 63 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 679 | 9 |

## Cases handled

- ork (1991)(psygnosis)[cr skr](disk 1 of 2)/Ork (1991)(Psygnosis)[cr SKR](Disk 1 of 2).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- ork (1991)(psygnosis)[cr skr](disk 2 of 2)/Ork (1991)(Psygnosis)[cr SKR](Disk 2 of 2).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- ork (1991)(psygnosis)[cr skr](disk 1 of 2)/Ork (1991)(Psygnosis)[cr SKR](Disk 1 of 2).adf: the boot block reads 35328 bytes from disk offset 524288 to an address (found statically); recovered as a unit
- ork (1991)(psygnosis)[cr skr](disk 1 of 2)/Ork (1991)(Psygnosis)[cr SKR](Disk 1 of 2).adf: the boot block reads 92672 bytes from disk offset 393216 to an address (found statically); recovered as a unit
- runtime segment an address: 16 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 51 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 560 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- ork (1991)(psygnosis)[cr skr](disk 1 of 2)/Ork (1991)(Psygnosis)[cr SKR](Disk 1 of 2).adf: 2 logged loads cover 128000 bytes of the image
- ork (1991)(psygnosis)[cr skr](disk 1 of 2)/Ork (1991)(Psygnosis)[cr SKR](Disk 1 of 2).adf: blocks 949-1023 (bytes 485888-524288) hold ASCII text
- ork (1991)(psygnosis)[cr skr](disk 1 of 2)/Ork (1991)(Psygnosis)[cr SKR](Disk 1 of 2).adf: blocks 1093-1759 (bytes 559616-901120) hold ASCII text
- 2 packed track region(s), 1292288 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Ork (1991)(Psygnosis)[cr SKR](Disk 1 of 2).adf:bootblock

- `initialize_dma_and_interrupts`: Sets up DMA and interrupt controllers with specific values, performs memory allocation, and updates a global pointer with the result.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_and_copy`: Writes the same value to multiple memory locations at fixed offsets from a base address, then enters a loop that copies data between two pointers while checking a condition variable.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_clr_movea_bsr_tst_bpl_rts`: Short code fragment that copies a0 to the memory at an offset from a5, then clears the memory at an offset from a5, then copies a1 to the stack, then copies the top of the stack to a4, then calls another routine, then tests the memory at an offset from a5, then branches if the last result was not negative, then copies the top of the stack to a1, then returns.
- `process_buffer_entry`: Reads a byte from a buffer, updates a global pointer, and writes pixel data to a screen buffer based on the byte value and offset calculations.
- `wait_and_setup`: Waits for a specific bit in a hardware register to clear, clears a word value at an offset, sets multiple values including a pointer and a word in a structure, then waits again for the same bit to clear before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts`: Short code fragment that copies d2 to the memory at an offset from a0, then copies d2 to the memory at an offset from a1, then returns.
- `initialize_level_data`: Reads four values from a data table via pointer, divides two by three, computes cumulative offsets for boundary pointers, and checks remaining memory against an address bytes (traps if exceeded).
- `initialize_blt_copper_display`: Copies a block of 5760 longs from a source table into a destination buffer, then programs the Amiga custom chipset's blitter registers through eight sequential blit operations (waiting for each to complete by polling bit 6 of DMACONR) to set up display parameters including function codes, pointer paths, modulo values, and sizes.
- `update_scroll_buffer`: If the scroll counter at offset 344 is zero, copies rows of 24-byte entries within a global buffer using a row count from offset 350, then copies three blocks of 100 entries each from a rotating source selected by a cycling index at offset 342 (masked to 0-3), sets the scroll counter and byte offset fields, and stores a frame delay of 150.
- `initialize_scroll_viewport`: Computes a pixel offset from two 4-bit coordinate fields at offsets 38 and 34 of the structure in a5, adjusts a base pointer from a table accordingly, then writes viewport parameters into the structure pointed to by a6 including scroll position, dimensions, and source pointers.
- `advance_scroll_counters`: Increments three counters at offsets 84, 34, and 38 of the structure in a5 by 1, 1, and 2 respectively; resets them to zero when the counter at offset 84 reaches 320, reloads a global pointer from a table, and advances that global pointer by 2 when bit 4 of the counter at offset 44 is set.
- `update_scroll_buffer_with_call`: Calls another routine to update a scroll buffer based on a counter at offset 344, then performs additional processing involving rows of 24-byte entries using a row count from offset 350 within a global buffer.
- `update_scroll_buffer_2`: Checks a scroll counter at offset 344 in a global structure; if zero, copies rows of 24-byte entries within a global buffer using a row count from offset 350, then continues with further processing.
- `wait_vblank_update_timer_display`: Waits for vertical blank by polling VPOSR until the beam position drops below 60, then waits again until it rises above 60.
