# Game 459 (B.a.t.): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00459). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1818976 top-level bytes in 6 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 13 of 13 units identical (bytes and relocations), 17 raw-word lines |
| Functions named and described | pass, 127 of 127 named (0 author symbols), 127 of 127 described (57 by rule, 62 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1348 of 1348 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 31232 bytes, 11 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2077 of 2077 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 82047 |
| code | 8302 |
| data | 1488402 |
| padding | 1121 |
| unused | 239104 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf:bootblock | 1 | 19 | 2 |
| logged disk load from B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf boot-block load | 1 | 320 | 20 |
| logged disk load from B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf boot-block load | 1 | 149 | 14 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 639 | 53 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 163 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 651 | 24 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 1 |
| B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf bytes 434176-435200 (code never loaded by a reference run) | 1 | 74 | 9 |
| B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf bytes 435712-436224 (code never loaded by a reference run) | 1 | 0 | 0 |
| B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf bytes 437248-437760 (code never loaded by a reference run) | 1 | 43 | 1 |
| B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf bytes 441856-442368 (code never loaded by a reference run) | 1 | 0 | 0 |
| B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf bytes 444928-472064 (code never loaded by a reference run) | 1 | 9 | 1 |
| B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf bytes 539136-540672 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: custom-format (non-DOS) disk, 1347 non-empty blocks: matched against track-loaded segments
- b.a.t. (1990)(ubi soft)[cr qtx](disk 2 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 2 of 2).adf: custom-format (non-DOS) disk, 1701 non-empty blocks: matched against track-loaded segments
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: the boot block reads 69632 bytes from disk offset 704000 to an address (found statically); recovered as a unit
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: the boot block reads 3072 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- 3 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 186 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 112 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 584 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 10 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: bytes 434176-435200 look like code no run loaded: recovered position-independently (load address unknown)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: bytes 435712-436224 look like code no run loaded: recovered position-independently (load address unknown)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: bytes 437248-437760 look like code no run loaded: recovered position-independently (load address unknown)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: bytes 441856-442368 look like code no run loaded: recovered position-independently (load address unknown)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: bytes 444928-472064 look like code no run loaded: recovered position-independently (load address unknown)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: bytes 539136-540672 look like code no run loaded: recovered position-independently (load address unknown)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: 8 logged loads cover 103936 bytes of the image
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: 20 track-loaded blocks found in recovered runtime segments and classified through them
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: blocks 11-11 (bytes 5632-6144) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.78)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: blocks 22-22 (bytes 11264-11776) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.31)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: blocks 27-32 (bytes 13824-16896) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.30)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: blocks 44-245 (bytes 22528-125952) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.52)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: blocks 265-266 (bytes 135680-136704) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.82)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: blocks 268-577 (bytes 137216-295936) outside the filesystem hold data, not code (opcode density 0.019, entropy 6.69)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: blocks 585-635 (bytes 299520-325632) outside the filesystem hold data, not code (opcode density 0.012, entropy 6.74)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: blocks 659-682 (bytes 337408-349696) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.89)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: blocks 684-692 (bytes 350208-354816) outside the filesystem hold data, not code (opcode density 0.011, entropy 4.80)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: blocks 708-787 (bytes 362496-403456) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.52)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: blocks 807-846 (bytes 413184-433664) outside the filesystem hold data, not code (opcode density 0.044, entropy 5.84)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: blocks 923-1008 (bytes 472576-516608) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.77)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: blocks 1029-1029 (bytes 526848-527360) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.78)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: blocks 1058-1059 (bytes 541696-542720) outside the filesystem hold data, not code (opcode density 0.051, entropy 5.95)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: blocks 1065-1374 (bytes 545280-704000) outside the filesystem hold data, not code (opcode density 0.006, entropy 7.01)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 2 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 2 of 2).adf: blocks 11-11 (bytes 5632-6144) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.78)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 2 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 2 of 2).adf: blocks 1266-1331 (bytes 648192-681984) outside the filesystem hold data, not code (opcode density 0.011, entropy 6.74)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 2 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 2 of 2).adf: blocks 1340-1383 (bytes 686080-708608) outside the filesystem hold data, not code (opcode density 0.013, entropy 6.62)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 2 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 2 of 2).adf: blocks 1390-1505 (bytes 711680-771072) outside the filesystem hold data, not code (opcode density 0.015, entropy 6.95)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 2 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 2 of 2).adf: blocks 1513-1699 (bytes 774656-870400) outside the filesystem hold data, not code (opcode density 0.016, entropy 6.26)
- 4 never-loaded region(s), 29696 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 2 packed track region(s), 658944 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `increment_and_toggle_hardware_bit_2` (B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf bytes 434176-435200 (code never loaded by a reference run)): Increments a byte in a global variable and checks bit zero of that same byte; if bit zero is not set, it clears bit one of a hardware register and branches to another routine, otherwise it returns. Kind: disk hardware check. Pass path: branch taken when (DAT_00001534 & 1) == 0, and CIAB_PRB is modified to toggle bit 2.
- `toggle_hardware_bit` (B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf bytes 434176-435200 (code never loaded by a reference run)): Decrements a global counter, tests a bit in the same global variable, and if the bit is clear, sets another hardware register bit, calls two routines, clears and sets bits in a memory address, then updates a global variable with a value from one of the called routines. Kind: hardware bit toggle check. Pass path: The check passes if the condition (DAT_00001534 & 1) != 0 is true, and the routine proceeds to toggle CIAB_PRB bit 1, call u6__sub_03F4(), and set _DAT_00001532. The 'bra.b an address' after the call suggests a jump back to a previous location, l.

## Functions


### B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf:bootblock

- `frag_bsr_move_jsr_jmp`: Short code fragment that calls another routine, then copies 2 to the memory at an offset from a1, then copies 69632 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `initialize_dma`: Sets up DMA configuration by writing specific values to a structure pointed to by a1, then enables DMA channels and clears a memory location.

### logged disk load from B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf boot-block load

- `setup_and_execute`: Sets up interrupt enable registers, calculates memory addresses, copies data from one location to another, and then jumps to a specific address in memory.
- `copy_and_process_data`: Copies data from an input buffer to an output buffer, initializes several memory locations with specific values, and then calls multiple routines in sequence before jumping to a final address.
- `frag_movea_move_cmpa_bne_rts`: Short code fragment that copies an address to a1, then copies a fixed memory address to a0, then copies the memory just below a2 (moving a2 down) to the memory just below a1 (moving a1 down), then compares a0 with a2, then branches if the last result was not zero, then returns.
- `initialize_jump_table`: Initializes a jump table by setting up pointers to various code fragments in memory, then performs a lookup based on a byte value from the input buffer and jumps to the corresponding routine.
- `frag_move_bra`: Short code fragment that copies the memory at an offset from a0 to the memory at a2 (advancing a2), then jumps to another point in the code.
- `decode_and_copy_with_branching`: Reads bytes from memory with conditional branching logic, handles special values by copying data from fixed locations, and manages a counter for repeated operations.
- `decode_and_copy_data`: Reads a byte from memory, handles special cases based on its value, and copies data to another location while managing a counter for repeated operations.
- `frag_move_beq_bra`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then branches if the last result was zero, then copies d0 to the memory at a2 (advancing a2) (3 times in a row), then jumps to another point in the code, then copies the memory at an offset from a4 to the memory at a2 (advancing a2), then jumps to another point in the code.
- `frag_move_lsl_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then shifts d0 left by 8, then copies the memory at a0 (advancing a0) to d0, then returns.
- `frag_moveq_move_lsl_rts`: Short code fragment that loads 0 into d0, then copies the memory at a4 (advancing a4) to d0, then shifts d0 left by 2, then returns.
- `frag_move_rts`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a4 (advancing a4) (3 times in a row), then returns.
- `populate_jump_table`: Populates a jump table with pointers to different code fragments, then performs a lookup based on a byte value from the input buffer and jumps to the corresponding routine.
- `frag_move_bra_2`: Short code fragment that copies the memory at an offset from a0 to the memory at a2 (advancing a2), then jumps to another point in the code.
- `frag_move_bne_bra_moveq_bsr_movea_suba`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then branches if the last result was not zero, then copies the memory at a4 to the memory at a2 (advancing a2), then jumps to another point in the code, then copies d0 to d1, then loads 0 into d0, then calls another routine, then copies a2 to a3, then subtracts d0 from a3, then jumps to another point in the code.
- `decode_and_copy_with_offset_calculation`: Processes byte values to calculate an offset from memory, then copies data from that calculated location while managing a loop counter and handling special cases.
- `frag_moveq_move_bne_bra_movea_suba`: Short code fragment that loads 0 into d0, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was not zero, then copies the memory at an offset from a4 to the memory at a2 (advancing a2), then jumps to another point in the code, then copies a2 to a3, then subtracts d0 from a3, then loads 3 into d1, then jumps to another point in the code.
- `copy_byte_from_buffer`: Reads a byte from the input buffer pointed to by a0, checks if it's zero, and if not, copies a byte from offset 3 of a4 to the output buffer pointed to by a2.
- `copy_with_offset_calculation`: Processes a byte value from the input buffer, calculates an offset based on that value, and copies bytes from a calculated location in memory to the output buffer while decrementing a counter.
- `decode_and_copy_with_offset`: Processes a byte value by masking and shifting it, calculates an offset from memory, then copies bytes from that location to the output buffer with a loop counter.
- `decode_data_stream`: Reads compressed data from a source buffer and writes decompressed bytes to a destination, using lookup tables and bit manipulation to reconstruct the original sequence.

### logged disk load from B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf boot-block load

- `clear_display_and_dma_registers`: Clears specific display and DMA registers by writing zero values to multiple locations, then calls other routines to manage system state and perform cleanup operations.
- `frag_move_clr_rts`: Short code fragment that copies an address to the memory at an offset from a5, then copies 33728 to the memory at an offset from a5, then clears the memory at an offset from a5, then copies 33280 to the memory at an offset from a5, then returns.
- `forbid_and_save_display_state`: Calls exec Forbid, then saves four state values from a structure and clears the DMA and interrupt enable registers with a clear-all mask.
- `restore_saved_state_and_permit`: Restores the four saved state values, rewrites the DMA and interrupt enable registers with them, and calls the exec Permit function.
- `call_old_open_library`: Library stub: loads its arguments and the exec library base, calls OldOpenLibrary and returns its result to the caller.
- `call_close_library`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `initialize_color_values`: Loads a constant value into a data register, writes it to a color register, swaps the data register, writes the swapped value to another color register, adds a constant to the data register, and writes the result to a third color register.
- `frag_bsr_movea_btst_bne_rts`: Short code fragment that calls another routine, then copies an address to a0, then calls another routine, then tests bit 6 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_clr_move_tst_beq_bsr_bra_rts`: Short code fragment that clears d0, then clears a fixed memory address, then copies the memory at a0 (advancing a0) to d0, then tests d0, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then returns.
- `dispatch_handler_command`: Handles different command values in d0 by copying data from a0 to global variables at specific offsets, or calling another routine for other values.
- `update_glyph_position`: Calculates a memory address based on two global variables, calls another routine to copy data, and updates the position variables with increment and wraparound logic.
- `frag_lea_moveq_move_subi_cmpi_blt_adda`: Short code fragment that loads the address of a fixed memory address into a0, then loads 0 into d0, then copies d1 to d0, then subtracts 32 from d0, then compares d0 with 40, then branches if the comparison was less, then adds 320 to a0, then subtracts 40 from d0, then jumps to another point in the code.
- `frag_adda_move_dbra_rts`: Short code fragment that adds d0 to a0, then copies 7 to d0, then copies 40 to d1, then copies 42 to d2, then copies the memory at a0 to the memory at a1, then adds d2 to a1, then adds d1 to a0, then loops back while counting down d0, then returns.
- `copy_glyph_with_optional_mirror`: Maps a character to a glyph row like the other glyph routines and copies eight bytes into the destination.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts_2`: Short code fragment that copies 70 to a fixed memory address, then returns.
- `frag_btst_beq_bra`: Short code fragment that tests bit 6 of the memory at an offset from a6, then branches if the last result was zero, then jumps to another point in the code.
- `raise_priority_spin_bit_six`: Raises the processor priority to level 7 by masking the status register, then enters a tight loop testing bit 6 of the byte at offset 2 of the structure pointed to by a6.
- `poll_input_update_camera`: Reads fire-button state from CIAA port A and POTGOR with debounce counters, reads JOY0DAT for mouse X/Y deltas, accumulates them into a camera position clamped to boundary values, calls another routine to adjust the view, then copies eight sprite entries from a table at an offset selected by the view mode into two separate buffers and computes packed screen-coordinate words for the camera center.
- `read_joystick_fire_buttons`: Loads the address of a structure into a0, reads bit 6 of CIAA_PRA and stores the result as a byte at offset 5, then reads bit 2 of POTGOR and stores the result as a byte at offset 15.
- `frag_move_moveq_bpl_clr_cmpi_sls_bra`: Short code fragment that copies 10 to a fixed memory address, then loads 0 into d0, then branches if the last result was not negative, then clears the memory at an offset from a0, then compares d0 with 253, then sets the memory at an offset from a0 if the comparison was lower or same (unsigned), then jumps to another point in the code.
- `clear_direction_flags_by_value`: Clears the byte at offset 19 of the structure in a0, then compares d0 with 2 and conditionally sets or clears the byte at offset 18 based on whether d0 is above 2.
- `frag_clr_cmpi_shi_move_rts`: Short code fragment that clears the memory at an offset from a0, then compares d0 with 2, then sets the memory at an offset from a0 if the comparison was higher (unsigned), then copies a fixed memory address to the memory at an offset from a0, then returns.
- `calculate_midpoints_of_ranges`: Computes the midpoint of two word values by subtracting the value at offset 16 from the value at offset 20, shifting the difference right by one bit, and adding the subtrahend back, storing the result at offset 14.
- `check_global_flags_before_scan`: Tests two global flag bytes; if the first is nonzero it branches away, and if the second is nonzero it jumps to another address.
- `scan_sprite_hit_regions`: Loops over a table of eight-byte entries pointed to by a0, reading bounding-box coordinates from each entry and testing whether the position in d0 and d1 falls within the box, optionally adjusting the upper bounds by adding 8 when a global flag is zero.
- `process_chip_event_byte`: Reads a byte from the buffer pointed to by a0, extracts its high nibble into d2, and if that nibble is zero derives an index from bits 1-2 of the byte shifted right by one plus 16, then looks up a value from a small table.
- `frag_move_rts_3`: Short code fragment that copies 15 to a fixed memory address, then returns.
- `frag_move_rts_4`: Short code fragment that copies 18 to a fixed memory address, then returns.
- `clear_flags_and_test_conditions`: Clears the byte at global offset 1275 and the word at global offset 1282, then tests the word at offset 1282 and branches if it is nonzero.
- `poll_input_with_dispatch_loop`: Sets up pointers relative to a2 and a0 with offsets of 16 and 32768, initializes d3 to 1, d4 to 0, clears d1, and sets d5 to 1.
- `query_and_dispatch_status_codes`: Calls another routine via bsr, stores zero in d5, calls a second routine via bsr, and if the returned value in d0 is nonzero branches away.
- `frag_moveq_bsr_addq_ext_dbra_bra`: Short code fragment that loads 4 into d5, then calls another routine, then adds 2 to d0, then sign-extends d0, then calls another routine, then loops back while counting down d0, then jumps to another point in the code.
- `frag_move_andi_bsr_bra`: Short code fragment that copies an indexed entry from a2 to d1, then masks d1 with 15, then calls another routine, then jumps to another point in the code.
- `frag_move_lsr_bsr_bra`: Short code fragment that copies an indexed entry from a2 to d1, then shifts d1 right by 4, then calls another routine, then jumps to another point in the code.
- `frag_moveq_dbra_move_add_addx_rts`: Short code fragment that loads 0 into d0, then loops back while counting down d4, then loads 15 into d4, then copies the memory at a1 (advancing a1) to d7, then adds d7 to d7, then adds d0 and the extend flag to d0, then loops back while counting down d5, then returns.
- `multiply_16bit_pair_shifted`: Copies d1 into d6, shifts d6 left by 5 bits, then performs a series of adds and conditional rotate-left-execute operations on d6 combined with values in d2, d3, the word at a3, and the word at a0, propagating carries through roxl instructions.
- `store_values_and_shift_data`: Stores d2 as a word at offset 8000 of the structure in a4, stores d3 as a word through a4 with post-increment, then doubles d6 via add and rotates in words from two source pointers using roxl.
- `frag_addq_clr_rts`: Short code fragment that adds 4 to a7, then clears a fixed memory address, then returns.
- `frag_btst_beq_bclr_rts`: Short code fragment that tests bit 0 of the memory at an offset from a1, then branches if the last result was zero, then clears bit 7 of the memory at a1, then returns.
- `frag_move_bsr_btst_beq_bra`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then calls another routine, then tests bit 0 of the memory at an offset from a1, then branches if the last result was zero, then jumps to another point in the code.
- `frag_lea_bra`: Short code fragment that loads the address of a fixed memory address into a2, then jumps to another point in the code.
- `clear_bits_and_copy_pairs`: Clears bit 31 of d3, tests bit 0 of the byte before a3, and conditionally clears bit 31 of d4.
- `call_two_routines_in_order`: Calls two other routines one after another and returns.
- `frag_move_lsl_lsr_or_eor_rts`: Short code fragment that copies d7 to d3, then shifts d3 left by 1, then copies d0 to d1, then copies d0 to d2, then shifts d1 left by 1, then shifts d2 right by 1, then merges d1 into d2, then exclusive-ors d2 into d3, then merges d0 into d3, then returns.
- `toggle_port_bit_with_delay`: Saves registers, reads CIAA_PRA into d3, then enters nested loops that toggle bit 1 of CIAA_PRA while counting down from 480 in d0 and counting up from 1 in d1.
- `frag_move_movem_rts`: Short code fragment that copies d3 to the memory at a0, then restores saved registers from the stack, then returns.
- `frag_movem_move_jsr_bset_btst_beq_bclr`: Short code fragment that saves registers on the stack, then copies d0 to d3, then calls another routine (2 times in a row), then restores saved registers from the stack, then sets bit 2 of a fixed memory address, then tests bit 0 of d0, then branches if the last result was zero, then clears bit 2 of a fixed memory address, then returns.
- `frag_bne_move_subi_jsr_movem_adda_rts`: Short code fragment that branches if the last result was not zero, then copies the memory at an offset from a2 to d0, then subtracts 49 from d0, then copies d0 to a fixed memory address (2 times in a row), then calls another routine, then restores saved registers from the stack, then adds d7 to a2, then returns.
- `frag_move_rts_5`: Short code fragment that copies 127 to a fixed memory address, then copies 119 to a fixed memory address, then returns.
- `reset_ciia_and_dispatch_input`: Writes 255, then 247, then 255 to CIAB_PRB to reset the joystick port.
- `frag_btst_bne_clr_bclr_rts`: Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was not zero, then clears a fixed memory address, then clears bit 2 of a fixed memory address, then returns.
- `frag_addq_btst_bne_lea_bclr_bra`: Short code fragment that adds 1 to a fixed memory address, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then clears bit 1 of the memory at a0, then jumps to another point in the code.
- `frag_subq_btst_beq`: Short code fragment that subtracts 1 from a fixed memory address, then tests bit 0 of a fixed memory address, then branches if the last result was zero.
- `frag_lea_bset_bclr_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then sets bit 1 of the memory at a0, then clears bit 0 of the memory at a0, then sets bit 0 of the memory at a0, then copies 12288 to d0, then loops back while counting down d0, then returns (2 times in a row).
- `frag_move_asl_rts`: Short code fragment that copies a fixed memory address to d0, then shifts d0 left by 8, then copies a fixed memory address to d0, then returns (2 times in a row).
- `copy_block_to_chip_memory`: Calls another routine with d7 set to zero, then copies 4225 bytes from a source at chip address a fixed address to a destination at offset 1194 using a byte loop with dbra.
- `adjust_coordinates_and_tail_call`: Saves d2 through d5 and a3 on the stack, subtracts 3 from d2, adds 6 to d4, subtracts 4 from d3, and adds 8 to d5.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `mask_buffer_elements_with_rotated_table`: Computes an index as d0 multiplied by 6 and adds it to a2 to locate a table entry, then reads six consecutive bytes from that table.
- `dispatch_frame_update_routines`: Saves all registers on the stack, loads the custom chip base into a6, then checks a global function pointer at offset 4AC; if nonzero it swaps it into a0 and calls it with a5 pointing to a data area at offset 406.
- `frag_move_rte`: Short code fragment that copies 8192 to a fixed memory address, then returns from the exception.
- `frag_move_and_andi_rte`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then masks d0 with a fixed memory address, then masks d0 with 6144, then copies d0 to a fixed memory address, then copies the top of the stack to d0, then returns from the exception.
- `frag_move_and_andi_rte_2`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then masks d0 with a fixed memory address, then masks d0 with 896, then copies d0 to a fixed memory address, then copies the top of the stack to d0, then returns from the exception.
- `frag_move_and_andi_btst_beq_bsr_rte`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then masks d0 with a fixed memory address, then masks d0 with 112, then copies d0 to a fixed memory address, then tests bit 5 of d0, then branches if the last result was zero, then calls another routine, then copies the top of the stack to d0, then returns from the exception.
- `handle_cia_keyboard_interrupt`: Reads the CIA-A interrupt control register and, if bit 3 is set (keyboard interrupt), reads the serial data register, inverts it, shifts right by one, and uses the resulting index to look up a byte from a table stored at a PC-relative address, writing that byte to a global variable.
- `frag_move_and_andi_btst_beq_jsr_rte`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then masks d0 with a fixed memory address, then masks d0 with 7, then copies d0 to a fixed memory address, then tests bit 1 of d0, then branches if the last result was zero, then calls another routine, then copies the top of the stack to d0, then returns from the exception.
- `initialize_structure_and_clear_table`: Sets up several pointer values into a structure via a6, stores constants and zeroed fields at various offsets including 80, 88, 2E, 96, and 9A, then loops 11999 times writing zeros to a large table starting from a fixed address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_not_and_rts`: Short code fragment that inverts d1, then masks a fixed memory address with d1, then returns.
- `process_message_queue_and_timers`: Reads a message type from a global word; if nonzero, looks up the corresponding entry in a table at an absolute address, writes the pointer and two words into a 16-byte slot in the structure pointed to by a6 (base offset 160), sets a flag bit in a global byte, and stores a value into another indexed table.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bsr_btst_bne_move_rts`: Short code fragment that calls another routine (3 times in a row), then does the same 3 steps again, then tests bit 6 of a fixed memory address, then branches if the last result was not zero, then copies 33792 to the memory at an offset from a6, then returns.
- `process_structure_and_call`: Calls a routine via a pointer at offset 100 of a structure in a5, then populates fields in the structure pointed to by a6 using values from a5 and a computed address.
- `update_structure_parameters`: Calls a difference-calculation subroutine twice with values from d2/d3 and a2/a3, storing results at offsets 788 and 790 of a PC-relative structure.
- `calculate_swapped_difference`: Computes four differences by subtracting constants from PC-relative table entries from values in d7 and d6, doubling each result with add.l or negation followed by add.l, then packs two of the results into the high and low words of d1 via a swap before returning.
- `compare_and_update_values`: Calculates midpoints between values in d2 and a2, and d3 and a3 by adding pairs and shifting right by one, then calls a helper routine.
- `calculate_structure_offsets`: Calculates a memory address using multiplication and addition, determines differences between values from a table, and writes several 16-bit and 32-bit values into a structure pointed to by a6.
- `frag_btst`: Short code fragment that tests bit d0 of the memory at a1, then tests bit d4 of the memory at a5, then tests bit d2 of the memory at a1 (advancing a1), then tests bit d6 of the memory at a5 (advancing a5).
- `copy_data_structure_fields`: Loads a source pointer from a global variable, then copies four longwords and eight words from specific offsets of that source table into a destination area at fixed absolute addresses (offsets 2340 through 3264 relative to a base), transferring the data in a single linear sequence before returning.
- `calculate_table_index_value`: Tests whether d0 is negative; if so, adds 360 to it.
- `frag_lea_tst_bpl_addi_add_move_rts`: Short code fragment that loads the address of a location in the code into a1, then tests d0, then branches if the last result was not negative, then adds 360 to d0, then adds d0 to d0, then copies an indexed entry from a1 to d1, then returns.
- `compute_affine_transformation_matrices`: Computes and stores a set of 2D affine transformation coefficients by performing integer multiplications and bit shifts on input values from global variables, then uses these coefficients in a loop to transform a table of coordinates into three separate destination buffers.
- `frag_btst_ori`: Short code fragment that tests bit d5 of the memory at a5 (advancing a5), then merges 7 into d0, then merges 0 into d0, then merges 249 into d0, then merges 29 into d0.
- `frag_btst_ori_2`: Short code fragment that tests bit d5 of the memory at a5 (advancing a5), then merges 7 into d0, then merges 0 into d0, then merges 249 into d0, then merges 29 into d0.
- `process_scaled_table_values`: Loops a number of times given by a global counter, reading one word each from three source tables pointed to by pointers in globals.
- `iterate_table_calling_updater`: Loads two PC-relative table pointers into a4 and a0, reads a count from offset 0BAE into d0, then loops that many times.
- `dispatch_ride_phases`: Increments a 16-bit timer at offset 2 of a global structure by 10, wrapping it at 360, then dispatches through a jump table on a global phase variable (values 1 through 9).
- `setup_system_parameters`: Clears and initializes multiple global variables and data structures: sets a byte at offset 3035 to 1, clears and stores values in several PC-relative locations (including setting a word to 10000 and 65286), stores pointers to three code/data addresses into a structure, stores another pointer at offset 9986 of the base area, sets a word at offset 3038 to 80, and clears several other bytes and words before returning.
- `frag_lea_cmpi_bgt_addq_rts`: Short code fragment that loads the address of a location in the code into a0, then compares the memory at an offset from a1 with 15, then branches if the comparison was greater, then adds 5 to the memory at an offset from a1, then returns.
- `frag_lea_cmpi_bgt_addq_rts_clr`: Short code fragment that loads the address of a location in the code into a0, then compares the memory at an offset from a0 with 100, then branches if the comparison was greater, then adds 1 to the memory at an offset from a0, then returns, then clears the memory at an offset from a0 (2 times in a row), then adds 1 to the memory at an offset from a0, then returns.
- `update_accumulator_value`: Compares a 16-bit value at offset 6 of the structure in a1 against 10000; if less, it increments a global counter by 2, adds that counter to the value at offset 6, and returns.
- `modify_bit_depth_value`: Compares a byte at offset 3036 against 30; if greater, it resets that byte to 0, clears a word at offset 3040, sets a word at offset 800 to 65535, increments a byte at offset 3035, and sets a byte at offset 3034.
- `decrement_and_adjust_counters`: Compares a word at offset 6 of the structure in a1 against 200; if greater, it increments a global counter and subtracts it from the value at offset 6.
- `frag_lea_cmpi_ble_subi_rts`: Short code fragment that loads the address of a location in the code into a0, then compares the memory at an offset from a1 with 65386, then branches if the comparison was less or equal, then subtracts 10 from the memory at an offset from a1, then returns.
- `interpolate_table_data`: If a global 16-bit value is not 16384, it loops through a table to perform weighted multiplication and division on 16-bit elements to interpolate values, then increments the global value by 1024.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_hardware`: Sets multiple hardware registers to specific values including disabling interrupts and DMA channels, clears a custom register, configures display and audio settings, and then jumps to another location.

### B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf bytes 434176-435200 (code never loaded by a reference run)

- `shift_and_rotate_words_via_carry`: Copies d1 to d6, shifts it left by 5 bits, then uses addx and add to propagate carry through d2 and d3.
- `store_and_rotate_words_forward`: Stores d2 into a word at offset 8000 of the table in a4 and stores d3 through a post-incremented a4.
- `poll_joystick_and_toggle_cia_bits`: Tests bit 5 of the CIAA peripheral data register for a joystick fire button; if not pressed it returns immediately.
- `increment_and_toggle_hardware_bit_2`: Increments a byte in a global variable and checks bit zero of that same byte; if bit zero is not set, it clears bit one of a hardware register and branches to another routine, otherwise it returns.
- `toggle_hardware_bit`: Decrements a global counter, tests a bit in the same global variable, and if the bit is clear, sets another hardware register bit, calls two routines, clears and sets bits in a memory address, then updates a global variable with a value from one of the called routines.
- `toggle_bit_and_call_subroutines`: Sets bit 1 of a hardware register, calls a subroutine, clears bit 0 and sets bit 0 of the same hardware register, calls another subroutine, and stores a word from d0 into a global variable.
- `frag_move_asl_rts_2`: Short code fragment that copies a fixed memory address to d0, then shifts d0 left by 8, then copies a fixed memory address to d0, then returns.
- `frag_bsr_2`: Short code fragment that calls another routine.
- `frag_bsr_sub_cmp_bcs`: Short code fragment that calls another routine, then subtracts d1 from d0, then compares d0 with d2, then branches if the carry flag is set.

### B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf bytes 437248-437760 (code never loaded by a reference run)

- `process_mask_buffer_elements`: Calculates an index using two registers, fetches bytes from a table, rotates them, and performs bitwise AND operations against specific offsets in a buffer.

### B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf bytes 444928-472064 (code never loaded by a reference run)

- `frag_move_and_andi_btst_beq_jsr_rte_2`: Short code fragment that copies a fixed memory address to d0, then masks d0 with a fixed memory address, then masks d0 with 7, then copies d0 to a fixed memory address, then tests bit 1 of d0, then branches if the last result was zero, then calls another routine, then copies the top of the stack to d0, then returns from the exception.
