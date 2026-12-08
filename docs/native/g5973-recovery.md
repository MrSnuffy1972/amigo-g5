# Game 5973 (world soccer (1990)(zeppelin)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05973). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (902800 top-level bytes in 4 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 4 raw-word lines |
| Functions named and described | pass, 17 of 17 named (0 author symbols), 17 of 17 described (6 by rule, 10 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 290 of 290 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 17408 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 365 of 365 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 32313 |
| code | 2150 |
| data | 807921 |
| unused | 60416 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| World Soccer (1990)(Zeppelin).adf:bootblock | 1 | 22 | 1 |
| logged disk load from World Soccer (1990)(Zeppelin).adf boot-block load | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 119 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 190 | 9 |
| World Soccer (1990)(Zeppelin).adf bytes 436224-449024 (code never loaded by a reference run) | 1 | 0 | 0 |
| World Soccer (1990)(Zeppelin).adf bytes 451072-455680 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- world soccer (1990)(zeppelin)/World Soccer (1990)(Zeppelin).adf: custom-format (non-DOS) disk, 1588 non-empty blocks: matched against track-loaded segments
- world soccer (1990)(zeppelin)/World Soccer (1990)(Zeppelin).adf: the boot block reads 32768 bytes from disk offset 814080 to an address (found statically); recovered as a unit
- runtime segment an address: 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 102 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 181 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- world soccer (1990)(zeppelin)/World Soccer (1990)(Zeppelin).adf: bytes 436224-449024 look like code no run loaded: recovered position-independently (load address unknown)
- world soccer (1990)(zeppelin)/World Soccer (1990)(Zeppelin).adf: bytes 451072-455680 look like code no run loaded: recovered position-independently (load address unknown)
- world soccer (1990)(zeppelin)/World Soccer (1990)(Zeppelin).adf: 3 logged loads cover 50176 bytes of the image
- world soccer (1990)(zeppelin)/World Soccer (1990)(Zeppelin).adf: 1 track-loaded blocks found in recovered runtime segments and classified through them
- world soccer (1990)(zeppelin)/World Soccer (1990)(Zeppelin).adf: blocks 2-225 (bytes 1024-115712) outside the filesystem hold data, not code (opcode density 0.006, entropy 7.08)
- world soccer (1990)(zeppelin)/World Soccer (1990)(Zeppelin).adf: blocks 228-241 (bytes 116736-123904) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.90)
- world soccer (1990)(zeppelin)/World Soccer (1990)(Zeppelin).adf: blocks 244-450 (bytes 124928-230912) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.93)
- world soccer (1990)(zeppelin)/World Soccer (1990)(Zeppelin).adf: blocks 453-466 (bytes 231936-239104) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.90)
- world soccer (1990)(zeppelin)/World Soccer (1990)(Zeppelin).adf: blocks 469-481 (bytes 240128-246784) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.84)
- world soccer (1990)(zeppelin)/World Soccer (1990)(Zeppelin).adf: blocks 485-497 (bytes 248320-254976) outside the filesystem hold data, not code (opcode density 0.005, entropy 2.14)
- world soccer (1990)(zeppelin)/World Soccer (1990)(Zeppelin).adf: blocks 500-513 (bytes 256000-263168) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.96)
- world soccer (1990)(zeppelin)/World Soccer (1990)(Zeppelin).adf: blocks 516-528 (bytes 264192-270848) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.37)
- world soccer (1990)(zeppelin)/World Soccer (1990)(Zeppelin).adf: blocks 532-846 (bytes 272384-433664) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.93)
- world soccer (1990)(zeppelin)/World Soccer (1990)(Zeppelin).adf: blocks 849-849 (bytes 434688-435200) outside the filesystem hold data, not code (opcode density 0.008, entropy 0.39)
- world soccer (1990)(zeppelin)/World Soccer (1990)(Zeppelin).adf: blocks 890-905 (bytes 455680-463872) outside the filesystem hold data, not code (opcode density 0.030, entropy 6.71)
- world soccer (1990)(zeppelin)/World Soccer (1990)(Zeppelin).adf: blocks 907-920 (bytes 464384-471552) outside the filesystem hold data, not code (opcode density 0.054, entropy 5.60)
- world soccer (1990)(zeppelin)/World Soccer (1990)(Zeppelin).adf: blocks 926-927 (bytes 474112-475136) outside the filesystem hold data, not code (opcode density 0.023, entropy 2.31)
- world soccer (1990)(zeppelin)/World Soccer (1990)(Zeppelin).adf: blocks 962-962 (bytes 492544-493056) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.02)
- 2 never-loaded region(s), 17408 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 5 packed track region(s), 348160 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### World Soccer (1990)(Zeppelin).adf:bootblock

- `allocate_and_run_boot_io`: Allocates a memory block of 32768 bytes with custom memory type through the exec library, and if that succeeds fills in an I/O request structure pointed to by a1 with the allocated address, a size of 32768, a command value of 2, and a data field of an address, then issues it with DoIO. It jumps to the routine stored at the allocated address when the request status byte clears, otherwise returns minus one.

### logged disk load from World Soccer (1990)(Zeppelin).adf boot-block load

- `frag_move_lea_clr_dbra_rts`: Short code fragment that copies 15 to d0, then loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_addi_andi_rts`: Short code fragment that copies d0 to the stack, then copies the memory at an offset from a5 to d0, then adds 1 to d0, then masks d0 with 255, then copies d0 to the memory at an offset from a5, then copies the top of the stack to d0, then returns.
- `update_indexed_value`: Loads a byte from a table using an index stored at offset 332 of the structure in a5, stores that sign-extended byte at offset 312 of the same structure, masks the index to 8 bits and writes it back, then calls another routine after saving and restoring all registers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `wait_for_button_release_press`: Loops reading the CIAA_PRA register, waiting for bit 6 to clear (button release) then waiting for bit 6 to set again (button press), calling helper routines between polls.
- `frag_move_lsr_andi_cmp_bne_rts`: Short code fragment that copies the memory at an offset from a6 to d4, then shifts d4 right by 8, then masks d4 with 511, then compares d4 with 250, then branches if the last result was not zero, then returns.
- `read_mouse_axis_movement`: Reads the JOY0DAT register twice to get horizontal and vertical mouse movement, computes the signed difference from stored previous values, clamps each axis step so it does not exceed the current position magnitude, updates the stored positions, then clamps two global position variables to ranges (1 to 169 and 1 to 289).
- `find_matching_table_index`: Reads a word from offset 36 of the structure in a5, sets the word at offset 40 to 255, loads four table pointers indexed by that value, and computes two boundary values from global variables by shifting right by 3 and adding 1.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `handle_custom_interrupts`: Reads INTENAR and INTREQR from the custom chips, masks with 112, and writes the result to INTREQ to acknowledge those interrupts.
- `frag_movea_move_rts`: Short code fragment that copies an address to a6, then copies 32767 to the memory at an offset from a6 (2 times in a row), then copies 127 to a fixed memory address, then returns.
- `advance_frame_counter_and_offset`: Increments a frame counter at offset 416 of the structure in a5 modulo 64, then computes a new offset by extracting bits from two globals: one shifted and masked to form a high word multiplied by 40, the other masked and shifted right by 3.
- `frag_movea_move_rts_2`: Short code fragment that copies an address to a6, then copies a fixed memory address to the memory at an offset from a6, then copies 65535 to the memory at an offset from a6, then copies 0 to the memory at an offset from a6, then copies 34 to the memory at an offset from a6 (4 times in a row), then returns.
- `blit_five_frame_indexed_stripes`: Sets a control word at offset 64 of the structure in a6 by ORing a constant with a global, then computes source and destination addresses from a frame counter at offset 416 of the structure in a5 (shifted right by 1, masked to 252) plus fixed offsets.
- `frag_movea_clr_move_rts`: Short code fragment that copies an address to a6, then clears the memory at an offset from a6, then copies 65535 to the memory at an offset from a6 (2 times in a row), then copies 0 to the memory at an offset from a6, then copies 34 to the memory at an offset from a6, then returns.
- `copy_stripes_from_fixed_source`: Sets a control word at offset 64 of the structure in a6 to 2544, then programs five blit operations that all read from a fixed source address loaded from a global and write to destinations advancing by 8000 bytes each time.
- `frag_clr_move_rts`: Short code fragment that clears the memory at an offset from a6, then copies 65535 to the memory at an offset from a6 (2 times in a row), then copies 34 to the memory at an offset from a6, then copies 0 to the memory at an offset from a6, then returns.
- `copy_stripes_to_fixed_target`: Sets a control word at offset 64 of the structure in a6 to 2544, then programs five blit operations that read from a source address advancing by 8000 bytes each time (loaded from a global) and write to destinations advancing by 192 bytes per step starting from a fixed address.
