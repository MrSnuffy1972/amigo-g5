# Game 459 (B.a.t.): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00459). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1807072 top-level bytes in 6 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 10 raw-word lines |
| Functions named and described | pass, 118 of 118 named (0 author symbols), 118 of 118 described (45 by rule, 52 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 327 of 327 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 36864 bytes, 38 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1270 of 1270 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 71435 |
| code | 10770 |
| data | 1484732 |
| padding | 1031 |
| unused | 239104 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf:bootblock | 1 | 19 | 2 |
| logged disk load from B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf boot-block load | 1 | 320 | 20 |
| logged disk load from B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf boot-block load | 1 | 149 | 14 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 505 | 34 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 116 | 8 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 157 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf bytes 434176-435200 (code never loaded by a reference run) | 1 | 74 | 9 |
| B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf bytes 435712-444928 (code never loaded by a reference run) | 1 | 97 | 1 |
| B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf bytes 445440-472064 (code never loaded by a reference run) | 1 | 1399 | 28 |

## Cases handled

- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: custom-format (non-DOS) disk, 1347 non-empty blocks: matched against track-loaded segments
- b.a.t. (1990)(ubi soft)[cr qtx](disk 2 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 2 of 2).adf: custom-format (non-DOS) disk, 1701 non-empty blocks: matched against track-loaded segments
- reference run failed (Karl 4 Nov 2026): run ref slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; its slide PCs are excluded from executed game code and a fresh valid extended run (no slide, re-executes every other canonical PC) stands in for it
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: the boot block reads 69632 bytes from disk offset 704000 to an address (found statically); recovered as a unit
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: the boot block reads 3072 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address (play-lgpwide): 68 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 32 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: bytes 434176-435200 look like code no run loaded: recovered position-independently (load address unknown)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: bytes 435712-444928 look like code no run loaded: recovered position-independently (load address unknown)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: bytes 445440-472064 look like code no run loaded: recovered position-independently (load address unknown)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: 5 logged loads cover 109568 bytes of the image
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: 5 track-loaded blocks found in recovered runtime segments and classified through them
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
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: blocks 807-845 (bytes 413184-433152) outside the filesystem hold data, not code (opcode density 0.043, entropy 5.81)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: blocks 923-1008 (bytes 472576-516608) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.77)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: blocks 1029-1029 (bytes 526848-527360) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.78)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: blocks 1053-1059 (bytes 539136-542720) outside the filesystem hold data, not code (opcode density 0.045, entropy 6.52)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 1 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf: blocks 1065-1374 (bytes 545280-704000) outside the filesystem hold data, not code (opcode density 0.006, entropy 7.01)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 2 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 2 of 2).adf: blocks 11-11 (bytes 5632-6144) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.78)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 2 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 2 of 2).adf: blocks 1266-1331 (bytes 648192-681984) outside the filesystem hold data, not code (opcode density 0.011, entropy 6.74)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 2 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 2 of 2).adf: blocks 1340-1383 (bytes 686080-708608) outside the filesystem hold data, not code (opcode density 0.013, entropy 6.62)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 2 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 2 of 2).adf: blocks 1390-1505 (bytes 711680-771072) outside the filesystem hold data, not code (opcode density 0.015, entropy 6.95)
- b.a.t. (1990)(ubi soft)[cr qtx](disk 2 of 2)/B.A.T. (1990)(UBI Soft)[cr QTX](Disk 2 of 2).adf: blocks 1513-1699 (bytes 774656-870400) outside the filesystem hold data, not code (opcode density 0.016, entropy 6.26)
- 1 never-loaded region(s), 9216 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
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

- `process_input_and_update_table`: Checks joystick and mouse button states, calculates movement deltas from hardware registers, and updates a global coordinate pair.
- `check_input_and_modify_register`: Checks bit 6 of a byte at a hardware register and bit 2 of another hardware register, then checks bit 0 of a byte at offset 24 of a structure in a0; if bit 0 is set, it writes the value 15 to hardware register offset 520.
- `modify_hardware_register`: Writes the value 10 to a hardware register at offset 520, clears a byte at offset 18 of a structure in a0, and then branches based on the sign of d0 and a comparison of d0 against 253.
- `modify_structure_fields`: Clears a byte at offset 19 of a structure in a0, shifts a byte at offset 18, and conditionally clears a byte at offset 16 or shifts a byte at offset 17 based on d0.
- `frag_clr_cmpi_shi_move_rts`: Short code fragment that clears the memory at an offset from a0, then compares d0 with 2, then sets the memory at an offset from a0 if the comparison was higher (unsigned), then copies a fixed memory address to the memory at an offset from a0, then returns.
- `calculate_average_offsets`: Calculates the average of two values by subtracting one from another, shifting the result, and adding the subtrahend back, then stores the results in offsets 12 and 14 of a structure.
- `modify_counters_based_on_globals`: Tests three global bytes and, if all are zero, loads a pointer from a global variable, loads a byte from another global variable into a signed word, and if a fourth global byte is also zero, increments d0 by 6, increments d1 by 2, and shifts d0 right by 1.
- `process_data_list`: Iterates through a list of 8-byte entries using a counter in d2, performing comparisons against d0 and d1 with values loaded from the entries, and updates a global variable based on the results.
- `update_lookup_table`: Stores d2 into a global variable at 1280, then processes a byte from a0 to fetch a value from a table, potentially updating global variables at 1312, 1316, or 1281.
- `frag_moveq_dbra_move_add_addx_rts`: Short code fragment that loads 0 into d0, then loops back while counting down d4, then loads 15 into d4, then copies the memory at a1 (advancing a1) to d7, then adds d7 to d7, then adds d0 and the extend flag to d0, then loops back while counting down d5, then returns.
- `shift_and_store_bit_pattern`: Multiplies a byte value in d1 by 32 into d6, then shifts two word values in d2 and d3 left through pointers in a3 and a0 using repeated add and rotate-left-through-memory instructions.
- `configure_custom_chips_and_wait`: Passes d3 as a byte argument to another routine via d0, loads an absolute address into a2, and calls a third routine.
- `fill_pattern_and_copy_data_blocks`: Fills a table at an absolute address with the long value a fixed address repeated 3171 times, then builds a descriptor word from a global byte and constant 11.
- `frag_bsr_jmp`: Short code fragment that calls another routine (2 times in a row), then jumps to another point in the code.
- `frag_jsr_rts`: Short code fragment that calls another routine (2 times in a row), then returns.
- `frag_btst_beq_bclr_rts`: Short code fragment that tests bit 0 of the memory at an offset from a1, then branches if the last result was zero, then clears bit 7 of the memory at a1, then returns.
- `frag_moveq_lea_lsr_move_bsr_btst_beq_br`: Short code fragment that loads 0 into d6, then loads the address of an indexed entry from a1 into a3, then shifts d5 right by 2, then copies the memory at a0 (advancing a0) to d0, then calls another routine, then tests bit 0 of the memory at an offset from a1, then branches if the last result was zero, then jumps to another point in the code.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `copy_longwords_with_bit_test_loop`: Clears bit 31 of d3, tests bit 0 of memory at a negative offset from a3, and if zero branches away.
- `call_two_routines_in_order`: Calls two other routines one after another and returns.
- `frag_move_lsl_lsr_or_eor_rts`: Short code fragment that copies d7 to d3, then shifts d3 left by 1, then copies d0 to d1, then copies d0 to d2, then shifts d1 left by 1, then shifts d2 right by 1, then merges d1 into d2, then exclusive-ors d2 into d3, then merges d0 into d3, then returns.
- `pulse_disk_drive_via_ciaa_pra`: Saves registers, reads CIAA_PRA into d3, then toggles bit 1 of CIAA_PRA while busy-waiting through nested delay loops counting down from 480 and 1.
- `frag_move_movem_rts`: Short code fragment that copies d3 to the memory at a0, then restores saved registers from the stack, then returns.
- `frag_movem_move_jsr_bset_btst_beq_bclr`: Short code fragment that saves registers on the stack, then copies d0 to d3, then calls another routine (2 times in a row), then restores saved registers from the stack, then sets bit 2 of a fixed memory address, then tests bit 0 of d0, then branches if the last result was zero, then clears bit 2 of a fixed memory address, then returns.
- `frag_bne_move_subi_jsr_movem_adda_rts`: Short code fragment that branches if the last result was not zero, then copies the memory at an offset from a2 to d0, then subtracts 49 from d0, then copies d0 to a fixed memory address (2 times in a row), then calls another routine, then restores saved registers from the stack, then adds d7 to a2, then returns.
- `frag_move_rts_2`: Short code fragment that copies 127 to a fixed memory address, then copies 119 to a fixed memory address, then returns.
- `pulse_cia_prb_and_check_counter`: Writes three consecutive byte values to the CIAA parallel register at address a fixed address: first all bits set, then bit 3 cleared, then all bits set again.
- `frag_clr_bclr_rts`: Short code fragment that clears a fixed memory address, then clears bit 2 of a fixed memory address, then returns.
- `increment_and_toggle_hardware_bit`: Increments a byte in a global variable and checks bit zero of that same byte; if bit zero is not set, it clears bit one of a hardware register and branches to another routine, otherwise it returns.
- `decrement_counter_and_pulse_ciab_prb`: Decrements a global byte at address 5428 by 1, then tests bit 0 of that same byte.
- `frag_move_asl_rts`: Short code fragment that copies a fixed memory address to d0, then shifts d0 left by 8, then copies a fixed memory address to d0, then returns.
- `frag_bsr`: Short code fragment that calls another routine.
- `frag_bsr_sub_cmp_bcs_rts`: Short code fragment that calls another routine, then subtracts d1 from d0, then compares d0 with d2, then branches if the carry flag is set, then returns.
- `copy_bytes_from_chip_to_globals`: Calls a subroutine, then loads two addresses: a destination in chip RAM and a source in absolute memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_interrupt_handler_chain`: Checks if a global function pointer is nonzero and calls it if so.
- `frag_move_rte`: Short code fragment that copies 8192 to a fixed memory address, then returns from the exception.
- `configure_interrupt_mask`: Saves a word value on the stack, reads interrupt registers, applies a bitwise AND with 6144, and writes the result to an interrupt control register before returning.
- `configure_interrupt_mask_2`: Saves a word value on the stack, reads interrupt registers, applies a bitwise AND with 896, and writes the result to an interrupt control register before returning.
- `handle_interrupt_request`: Saves d0 to the stack, reads the interrupt status and interrupt mask registers, writes the masked status to the interrupt mask register, and if bit 5 is set, calls another routine before returning from an interrupt.
- `handle_keyboard_input`: Reads keyboard input from a CIA register, processes bit tests, updates memory locations, and configures timer registers while handling interrupt requests.
- `check_and_execute_interrupt`: Saves a word value on the stack, reads interrupt registers, applies a bitwise AND with 7, writes result to an interrupt control register, and conditionally calls another routine based on bit 1.
- `initialize_level_state`: Clears a table of 12000 entries to zero, initializes fields in a structure pointed to by a6 including pointers and constants, then reads input state from global variables at offsets 60232-60246 and sets up player or entity properties based on those flags.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_sprite_command_stream`: Processes a stream of sprite commands from a data buffer, setting up sprite properties (graphic pointer, dimensions, position) in a structure at offset 160 of a6 for up to four sprites, and handles timed display sequences with countdown timers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_lea_suba_dbra_jmp`: Short code fragment that copies 36 to a fixed memory address, then loads the address of a fixed memory address into a0, then subtracts a1 from a1, then copies 32767 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then jumps to another point in the code.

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

### B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf bytes 435712-444928 (code never loaded by a reference run)

- `apply_bitmask_to_byte_planes`: Computes an index from d0 by multiplying by 6, uses it to address into a table at a2, then reads six pairs of bytes and applies each pair as a bitmask via rotate-right and AND operations against two byte planes in a1 at offsets 0/1, 40/41, 80/81, 120/121, 160/161, and 200/201.

### B.A.T. (1990)(UBI Soft)[cr QTX](Disk 1 of 2).adf bytes 445440-472064 (code never loaded by a reference run)

- `advance_wrapping_counter_and_scan_table`: Reads and increments a global word counter at offset 54c, wrapping it to 139 when it exceeds that value.
- `deactivate_entity_and_update_counter`: Reads a byte from offset 1 of the structure in a0, multiplies it by 12 to index into a global table at offset 285a, and tests bit 7 of that entry.
- `compare_byte_scan_table`: Loads a base address into a0, advances it by 6 bytes, then compares the low byte of d0 against the byte at offset 1 from that pointer.
- `frag_swap_lea_move_tst_bne_bra`: Short code fragment that swaps the halves of d0, then loads the address of a fixed memory address into a0, then copies 139 to d1, then loads the address of the memory at an offset from a0 into a0, then tests the memory at a0, then branches if the last result was not zero, then tests a fixed memory address, then jumps to another point in the code.
- `process_input_and_update_flags`: Contains several code paths.
- `scan_entry_table_and_dispatch`: Loads a table address from a fixed location, reads a global counter at offset 1356, decrements it with wrapping to 139, then computes an index by multiplying by 3 and shifts.
- `frag_move_bchg_bne_lsl_rts_or_cmpa`: Short code fragment that copies d4 to d7, then flips bit 0 of d3, then branches if the last result was not zero, then shifts d7 left by 4, then copies d7 to the memory at a0, then returns, then merges d7 into the memory at a0 (advancing a0), then compares a5 with a0, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `decode_bitstream_into_output_buffer`: Contains multiple code paths: one reads bytes from a1, shifts them through d6 and d7 with rotate-extend to build a bitmask in a loop controlled by d5; another shifts d4 right and uses roxl to extract 4-bit fields from words at a3, writing them into the output buffer at a1.
- `process_entity_collision_response`: Reads a byte from the address in a3, then calls another routine to test it.
- `frag_tst_beq_move_bsr`: Short code fragment that tests d3, then branches if the last result was zero, then copies d3 to d0, then calls another routine, then copies d2 to d0.
- `run_main_game_loop_dispatcher`: A large routine containing many code paths.
- `decrement_timers_and_check_expiry`: Decrements a word at offset 172 of the structure in a5 by 4, and if it goes negative clears it and decrements a byte at offset 384, returning -4 in d7 if that byte also goes negative.
- `frag_move_ext_lea_adda_andi_rts`: Short code fragment that copies the memory at an offset from a0 to d1, then sign-extends d1, then loads the address of a location in the code into a2, then adds an indexed entry from a2 to a2, then copies the memory at an offset from a0 to d1, then masks d1 with 255, then returns.
- `search_table_for_matching_entry`: Loads a jump table from a PC-relative address, uses a byte from the structure in a0 as an index into that table to compute an entry pointer in a1, then compares a byte at that entry against d1.
- `compare_word_against_table_entries`: Loads the address of offset 2ea in the structure pointed to by a5 into a3, then loops 17 times comparing a word at (a3) against d2, advancing a3 by 6 bytes each iteration.
- `frag_movem_jsr_rts`: Short code fragment that saves registers on the stack, then calls the routine whose address is in a3, then restores saved registers from the stack, then returns.
- `initialize_display_and_copy_planes`: Clears a word at offset 20 of a4, reads a byte from offset 253 of the structure in a5, then loads pointers from offsets 4, 36, and 100 of that structure.
- `configure_display_and_render_sprites`: Initializes hardware registers in the structure pointed to by a6 (offsets 64, 68, 76, 80, 84, 88, 96, 98, 100, 102) with values derived from tables and computed parameters, calling another routine four times to set up bitplane pointers.
- `configure_bitplane_and_copy_data`: Saves d0 on the stack, loads a pointer from offset 100 of the structure in a5 into a3, and calls another routine via a branch-to-subroutine.
- `copy_bitplane_data_via_lookup`: Saves registers, then uses three sequential blocks each guarded by a sign test on a word at offset 6 of the structure in a4.
- `copy_doubled_bytes_and_call_lookup`: Copies three bytes from offsets 1, 2, and 3 of the structure in a0 into offsets 3, 1, and 5 of the structure in a4 respectively, doubling the values read from offsets 2 and 3 before storing.
- `search_table_for_matching_entry_2`: Loads a PC-relative offset table into a0, adds a word from a global variable as an index, then compares a byte at the computed address against a second global word.
- `frag_move_lea_adda_rts`: Short code fragment that copies a location in the code to d1, then loads the address of a location in the code into a2, then adds an indexed entry from a2 to a2, then adds a location in the code to a2, then returns.
- `update_sprite_animation_state`: Checks a byte at offset 5 of a structure for a negative value and exits if set.
- `initialize_sprite_descriptor_from_bitmap`: Checks that a byte at offset 5 of a structure is negative; if not, it computes a screen position from a word at offset 264 of the base structure using multiply-and-shift arithmetic.
- `frag_move_lea_st_movea_rts`: Short code fragment that copies a0 to the stack, then loads the address of a location in the code into a0, then sets the memory at a0 to all ones, then copies the top of the stack to a0, then returns.
- `frag_move_lea_st_movea_rts_2`: Short code fragment that copies a0 to the stack, then loads the address of a location in the code into a0, then sets the memory at a0 to all ones, then copies the top of the stack to a0, then returns.
