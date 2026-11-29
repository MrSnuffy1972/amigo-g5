# Game 4610 (ork (1991)(psygnosis)[cr skr]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04610). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1806112 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 6 raw-word lines |
| Functions named and described | pass, 6 of 6 named (0 author symbols), 6 of 6 described (1 by rule, 5 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 114 of 114 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 179 of 179 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 123626 |
| code | 706 |
| data | 1681780 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Ork (1991)(Psygnosis)[cr SKR](Disk 1 of 2).adf:bootblock | 1 | 26 | 1 |
| logged disk load from Ork (1991)(Psygnosis)[cr SKR](Disk 1 of 2).adf boot-block load | 1 | 0 | 0 |
| logged disk load from Ork (1991)(Psygnosis)[cr SKR](Disk 1 of 2).adf boot-block load | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 63 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 69 | 1 |

## Cases handled

- ork (1991)(psygnosis)[cr skr](disk 1 of 2)/Ork (1991)(Psygnosis)[cr SKR](Disk 1 of 2).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- ork (1991)(psygnosis)[cr skr](disk 2 of 2)/Ork (1991)(Psygnosis)[cr SKR](Disk 2 of 2).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- ork (1991)(psygnosis)[cr skr](disk 1 of 2)/Ork (1991)(Psygnosis)[cr SKR](Disk 1 of 2).adf: the boot block reads 35328 bytes from disk offset 524288 to an address (found statically); recovered as a unit
- ork (1991)(psygnosis)[cr skr](disk 1 of 2)/Ork (1991)(Psygnosis)[cr SKR](Disk 1 of 2).adf: the boot block reads 92672 bytes from disk offset 393216 to an address (found statically); recovered as a unit
- runtime segment an address: 13 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 51 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 50 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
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

- `wait_for_vblank`: Waits for vertical blank by polling the vertical position register until a specific condition is met, then updates global variables with computed values.
