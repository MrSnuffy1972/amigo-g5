# Game 5486 (Speedball 2 - Brutal Deluxe (1994)(Kixx)[budget][1876]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05486). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (4878258 top-level bytes in 9 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 5 raw-word lines |
| Functions named and described | pass, 151 of 151 named (0 author symbols), 151 of 151 described (38 by rule, 25 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1342 of 1342 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 2048 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2858 of 2858 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 2015207 |
| code | 13962 |
| data | 2849089 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Speedball 2 - Brutal Deluxe (1994)(Kixx)[budget][1876].adf:bootblock | 1 | 85 | 4 |
| Speedball 2 - Brutal Deluxe (1994)(Kixx)[budget][1876].ipf#adf:bootblock | 1 | 85 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 468 | 20 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1853 | 106 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 366 | 16 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| Speedball 2 - Brutal Deluxe (1994)(Kixx)[budget][1876].adf bytes 1024-2048 (code never loaded by a reference run) | 1 | 0 | 0 |
| Speedball 2 - Brutal Deluxe (1994)(Kixx)[budget][1876].ipf#adf bytes 1024-2048 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Speedball 2 - Brutal Deluxe (1994)(Kixx)[budget][1876]/Speedball 2 - Brutal Deluxe (1994)(Kixx)[budget][1876].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Speedball 2 - Brutal Deluxe (1994)(Kixx)[budget][1876]/Speedball 2 - Brutal Deluxe (1994)(Kixx)[budget][1876].ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0-79.1: AmigaDOS)
- Speedball 2 - Brutal Deluxe (1994)(Kixx)[budget][1876]/Speedball 2 - Brutal Deluxe (1994)(Kixx)[budget][1876].ipf#adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 131 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 898 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 312 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 1 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 0 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- Speedball 2 - Brutal Deluxe (1994)(Kixx)[budget][1876]/Speedball 2 - Brutal Deluxe (1994)(Kixx)[budget][1876].adf: bytes 1024-2048 look like code no run loaded: recovered position-independently (load address unknown)
- Speedball 2 - Brutal Deluxe (1994)(Kixx)[budget][1876]/Speedball 2 - Brutal Deluxe (1994)(Kixx)[budget][1876].ipf#adf: bytes 1024-2048 look like code no run loaded: recovered position-independently (load address unknown)
- Speedball 2 - Brutal Deluxe (1994)(Kixx)[budget][1876]/Speedball 2 - Brutal Deluxe (1994)(Kixx)[budget][1876].adf: 1 logged loads cover 1024 bytes of the image
- Speedball 2 - Brutal Deluxe (1994)(Kixx)[budget][1876]/Speedball 2 - Brutal Deluxe (1994)(Kixx)[budget][1876].adf: 3 track-loaded blocks found in recovered runtime segments and classified through them
- Speedball 2 - Brutal Deluxe (1994)(Kixx)[budget][1876]/Speedball 2 - Brutal Deluxe (1994)(Kixx)[budget][1876].adf: blocks 7-1759 (bytes 3584-901120) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.48)
- Speedball 2 - Brutal Deluxe (1994)(Kixx)[budget][1876]/Speedball 2 - Brutal Deluxe (1994)(Kixx)[budget][1876].ipf#adf: 1 logged loads cover 1024 bytes of the image
- Speedball 2 - Brutal Deluxe (1994)(Kixx)[budget][1876]/Speedball 2 - Brutal Deluxe (1994)(Kixx)[budget][1876].ipf#adf: 3 track-loaded blocks found in recovered runtime segments and classified through them
- Speedball 2 - Brutal Deluxe (1994)(Kixx)[budget][1876]/Speedball 2 - Brutal Deluxe (1994)(Kixx)[budget][1876].ipf#adf: blocks 7-1759 (bytes 3584-901120) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.48)
- 2 never-loaded region(s), 2048 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Speedball 2 - Brutal Deluxe (1994)(Kixx)[budget][1876].adf:bootblock

- `copy_patch_bytes_and_invoke_trap`: Calls another routine via bsr, then copies 80 bytes from a PC-relative data table into the buffer at absolute address a fixed address using a byte-copy loop.
- `load_chip_memory_and_jump`: Disables DMA by writing 416 to DMACON, clears the color register, then attempts to allocate chip memory using three different sizes (an address, an address, and an address bytes) with type flags 2, 4, and 2 respectively.
- `patch_memory_and_copy_bytes`: Writes several immediate constants into global memory locations, then copies 80 bytes from a data table pointed to by a4 into a buffer at a5 using a byte-copy loop with dbra.
- `execute_trap_zero`: Invokes trap zero and returns the combined 64-bit value of the D0 and D1 registers.

### Speedball 2 - Brutal Deluxe (1994)(Kixx)[budget][1876].ipf#adf:bootblock

- `copy_bytes_and_trap_zero`: Calls another routine, then copies 80 bytes from a data table into an absolute buffer at address 32512 using a byte loop of 80 iterations.
- `allocate_chip_and_fast_memory`: Disables DMA, sets the background color to black, then attempts to allocate an address bytes of chip memory and an address bytes of fast memory via three Exec AllocCardMem calls (types 2, 4, and 2), storing a type flag in a global byte based on which allocations succeed.
- `patch_memory_and_return`: Writes several immediate constants into global memory locations at offsets a fixed address, a fixed address, a fixed address, 52340, 52344, 34062, and 34066, then returns.
- `execute_trap_zero_2`: Invokes trap zero and returns the combined 64-bit value of the D0 and D1 registers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_and_wait_vposr`: Calls several initialization routines, then enters a loop that reads the vertical beam position register and waits until the beam passes scan line 76800.
- `initialize_game_data_tables`: Performs a series of large memory block copies to populate various data structures and tables from source locations to destination offsets.
- `copy_data_to_global_offset`: It copies a block of data from a source to a fixed destination, and then copies another block of data to a destination calculated by adding a global variable to a base address.
- `initialize_game_data_tables_2`: Checks a global flag; if zero it calls several subroutines, otherwise it copies 136 longwords from a fixed source to a destination in a loop.
- `clear_memory_table`: It performs a calculation on a global variable and then fills a table with zeros.
- `frag_bsr_rts`: Short code fragment that calls another routine (2 times in a row), then returns.
- `copy_two_data_blocks`: If a global variable is non-zero, it copies a block of data to a fixed destination and then copies a second block of data to a destination offset by that same global variable.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_bmi_movea_jsr_tst_bne_nop_rts`: Short code fragment that copies a3 to d0, then copies d0 to a fixed memory address, then branches if the last result was negative, then copies a fixed memory address to d0, then copies a4 to a0, then calls another routine, then tests d0, then branches if the last result was not zero, then pauses for one no-operation step, then returns.
- `assign_constant_sequence`: Stores a sequence of large constant values into a global variable and then calls another routine.
- `initialize_data_tables`: Fills a byte table with divided values, a short table with multiplied values, and copies data from one table to another.
- `populate_scaled_table`: Fills a table with values calculated by multiplying an incrementing index by a constant, repeating this process several times.
- `tiny_addq_addq_rts`: Small routine of 3 instructions that adds 2 to a7, then adds 2 to (a7), then returns.
- `frag_lea_moveq_bra`: Short code fragment that loads the address of a fixed memory address into a0, then loads 18 into d7, then jumps to another point in the code.
- `average_structure_fields`: Iterates through a list of structures to calculate the average of two word fields and stores the result in a third field.
- `nested_loop_with_calls`: It executes a series of nested loops that perform bitwise operations and call another routine multiple times.
- `process_bit_depth_table`: It iterates through a table, performing bitwise checks and subtractions on values based on their bit patterns, while calling another routine.
- `frag_tst_bne_move_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies 254 to a fixed memory address, then returns.
- `execute_infinite_loop`: Contains an infinite loop that repeatedly performs bitwise operations and calls other routines without ever returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `poll_interrupt_status`: Checks bits 7, 8, 9, and 10 of a 16-bit word at offset 30 of the hardware registers in a0; if bit 10 is set, it checks various bits in a structure at offset 40 and 41 of the hardware registers and calls another routine if corresponding bits are set, then returns from interrupt.
- `update_table_entry`: Calculates an offset into a table based on the value in d0, updates a byte at that offset, and either performs a series of conditional data merges or inserts a new entry into a list.
- `update_coordinate_data`: Updates 32-bit values and 16-bit values in various memory locations based on conditional checks of a structure.
- `frag_tst_bne_movem_lea_movea_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then saves registers on the stack, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies a0 to a5, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_lea_bsr`: Short code fragment that loads the address of a fixed memory address into a4, then calls another routine, then loads the address of a fixed memory address into a4, then calls another routine, then loads the address of a fixed memory address into a4, then calls another routine, then loads the address of a fixed memory address into a4.
- `update_hardware_configuration`: Updates several fields in a structure and modifies hardware registers related to interrupts and DMA based on conditional logic.
- `frag_lea_bsr_2`: Short code fragment that loads the address of a fixed memory address into a4, then calls another routine, then loads the address of a fixed memory address into a4, then calls another routine, then loads the address of a fixed memory address into a4, then calls another routine, then loads the address of a fixed memory address into a4.
- `decrement_countdown_and_branch`: Tests a longword at offset 58 of the structure in a4 and branches if zero; tests a longword at offset 20 and branches if zero; then tests a byte at offset 48, decrements it by one, and if it reaches zero calls another routine before returning.
- `process_state_transitions`: Manages complex state changes within a structure by updating various word and byte fields based on comparisons with a table of values.
- `initialize_audio_structures`: Clears several memory blocks, sets bit 1 of a CIA register, and populates four distinct audio control structures with hardware register pointers, volume, period, and channel settings.
- `initialize_data_structure`: Clears a block of memory, updates several fields within a structure using pointers and offsets, and modifies DMA and interrupt enable registers.
- `update_game_state_and_hardware`: Updates hardware registers for interrupts and DMA while managing state counters and structure fields.
- `frag_move_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then jumps to another point in the code.
- `frag_movea_move_bra`: Short code fragment that copies the memory at an offset from a4 to a2, then copies a2 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_mulu_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then copies the memory at a6 to d1, then multiplies d0 by d1 (unsigned), then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_divu_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then copies 750 to d1, then divides d1 by d0 (unsigned), then copies d1 to the memory at a6, then jumps to another point in the code.
- `multiply_accumulated_bytes_by_width`: Reads a count byte from the buffer in a2, loops that many times accumulating each successive byte into d2, then multiplies the sum by a 16-bit value read from the structure in a6 and stores the product as a word at offset 64 of the structure in a4 before branching away.
- `initialize_team_match_state`: Clears bits 2 and 3 of the flags byte at offset 138 of the structure in a4, reads a team index byte from the buffer in a2, multiplies it by 15 to locate a data table, and copies 14 word-sized entries into consecutive fields starting at offset 94 of the structure.
- `frag_move_bra_3`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then jumps to another point in the code.
- `frag_move_or_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then merges d0 into the memory at an offset from a4, then jumps to another point in the code.
- `reset_effect_timers_and_sync_display`: Stores a word from d0 at offset 62 of the structure in a4, clears a byte in a table indexed by the value at offset 146, zeroes the long at offset 54 and the word at offset 46, then copies three words from offsets 2 and 6 of the structure into offsets 150, 154, and 156 of the structure in a5 before branching to another routine.
- `frag_move_add_movea_adda_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then copies a2 to the memory just below a3 (moving a3 down), then adds d0 to d0 (2 times in a row), then copies a fixed memory address to a0, then adds an address to a0, then copies an indexed entry from a0 to a2, then adds an address to a2, then jumps to another point in the code.
- `frag_movea_bra`: Short code fragment that copies the memory at a3 (advancing a3) to a2, then jumps to another point in the code.
- `frag_move_beq_ext_add_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then branches if the last result was zero, then sign-extends d0, then adds d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_ext_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then sign-extends d0, then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_beq_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then branches if the last result was zero, then copies a2 to the memory just below a3 (moving a3 down), then copies d0 to the memory just below a3 (moving a3 down), then jumps to another point in the code.
- `frag_move_bra_6`: Short code fragment that copies d0 to the memory just below a3 (moving a3 down) (2 times in a row), then jumps to another point in the code.
- `frag_tst_beq_movea_subq_bne_move_bra`: Short code fragment that tests the memory at an offset from a3, then branches if the last result was zero, then copies the memory at an offset from a3 to a2, then subtracts 1 from the memory at a3, then branches if the last result was not zero, then copies d0 to the memory at an offset from a3, then jumps to another point in the code.
- `frag_addq_bra`: Short code fragment that adds 6 to a3, then jumps to another point in the code.
- `frag_move_asl_addi_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then shifts d0 left by 3, then adds 81076 to d0, then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_bra_7`: Short code fragment that copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `load_team_data_from_index`: Reads a byte index from the stream in a2, multiplies it by 14, and uses the result as an offset into a global table to copy three words and two longwords into fields at offsets 36, 38, 40, and 28 of the structure in a4.
- `assign_global_pointer`: Assigns one of three different constant addresses to a pointer located at offset 16 of a structure in a4 based on the value of d0.
- `frag_move_add_movea_adda_bra_2`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then adds d0 to d0 (2 times in a row), then copies a fixed memory address to a0, then adds an address to a0, then copies an indexed entry from a0 to a2, then adds an address to a2, then jumps to another point in the code.
- `frag_moveq_movea_move_addq_dbra_rts`: Short code fragment that loads 2 into d0, then copies a4 to a1, then copies the memory at an offset from a1 to the memory at an offset from a1 (2 times in a row), then adds 2 to a1, then loops back while counting down d0, then returns.
- `frag_moveq_movea_move_addq_dbra_rts_2`: Short code fragment that loads 1 into d0, then copies a4 to a1, then copies the memory at an offset from a1 to the memory at an offset from a1 (2 times in a row), then adds 2 to a1, then loops back while counting down d0, then returns.
- `perform_arithmetic_operations`: Saves two registers on the stack, loads data from a memory location, performs several arithmetic operations including shifts and additions, stores the results back to memory locations, and then restores the saved registers before returning.
- `frag_move_rts_2`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address, then returns.
- `initialize_hardware_registers`: Disables interrupts, writes the value 56 to eight consecutive memory locations starting at offset 0 of the custom chip address space, and writes 32767 to three specific hardware registers.
- `frag_jsr_rts`: Short code fragment that calls another routine (5 times in a row), then returns.
- `setup_interrupt_handlers`: Stores a routine address in memory, sets up interrupt handlers for polling and updating global words, configures hardware registers, and calls another routine.
- `execute_trap`: Executes a system trap instruction and returns the contents of registers D0 and D1.
- `frag_movem_move_cmp_beq_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then restores saved registers from the stack, then returns.
- `handle_coprocessor_interrupt`: XORs a global variable with a constant mask, then tests bit 5 of the custom interrupt-request register.
- `update_joystick_status`: Reads input from joystick and mouse hardware registers and updates a global variable with a masked version of the input.
- `decode_joystick_word_to_direction_bits`: Takes a joystick word in d0 and sets direction bits in d1 for up, down, left and right by testing bit patterns and an xor of shifted copies.
- `copy_masked_words_to_structures`: Calls another routine, then loads three pointer addresses into a2, a3, and a4, sets a count of 31 in d0 and an index of 4 in d1 with a buffer address in a1, and branches to a masked-copy helper.
- `copy_and_store_masked_words`: Loops over a count in d0, reading a word from the source buffer in a0 and copying it to the destination in a1, then applies a series of masks (low 4 bits, bits 4-7, bits 8-11) with OR operations to produce a combined masked value, stores that masked word at offset 6 of three separate structures pointed to by a2, a3, and a4, advancing each structure pointer by the stride in d1 each iteration.
- `initialize_pointers_and_fill_table`: Clears specific bits of a global word variable, then loads three address constants into consecutive global variables.
- `initialize_structure_fields`: Stores byte values from registers d1, d2, and d3 at specific offsets (155, 143, 163, 167) within the structure in a2, writes the constant 45 at offset 216, then runs two loops of 4 iterations each that write pairs of words from a 32-bit value in d5 into memory at offsets 170 and 222 of the structure, incrementing the source value by 8778 between entries.
- `set_global_variables`: Loads immediate 16-bit and 32-bit values into several global variables located at fixed offsets.
- `initialize_dma_and_coprocessor`: Clears a global variable, loads values from memory locations into registers, sets up pointers to various data structures, calls another routine three times with different parameters, and configures custom hardware registers including COP1LCH, COPJMP1, and DMACON.
- `process_data_and_update_pointers`: Copies data from one memory location to multiple locations, performs a loop that copies word values from a table to two pointers, and then writes specific values to memory locations.
- `frag_movem_move_bsr_ori_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d7, then copies 16383 to a fixed memory address, then calls another routine, then merges 32776 into d7, then copies d7 to a fixed memory address, then restores saved registers from the stack, then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 0 to the memory at an offset from a0, then copies 136 to the memory at an offset from a0, then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then returns.
- `handle_disk_interrupt_request`: Reads the CIAA interrupt flag register at offset 3328 from the custom chip base and checks bits 4 and 3.
- `write_word_to_color_and_structures`: Doubles the index in d1 and tests whether d0 is non-negative.
- `swap_global_values`: Swaps the contents of a global variable with a temporary value based on conditional checks of the variable's sign.
- `validate_and_lookup_ca19_entry`: Clears a global variable at offset 1b7ee, then checks whether it contains the ASCII value for 'CA19' followed by '90'. If both match, it uses the input word in d0 doubled and quadrupled as an index into the table starting at offset 16 from that global address, reads two words into d1 and d2, zeroes d3, loads a pointer from the system variable at a4, and calls a lookup routine.
- `check_global_signature_match`: Saves registers d1-d7 and a0-a6 on the stack, copies the incoming d0 into d7, clears a global long variable to zero, then calls another routine.
- `clear_and_validate_ca19_header`: Clears two consecutive global variables at offsets 1b7ee and 1b7f2, then calls a validation subroutine.
- `perform_calculation_and_clear`: Loads a value from memory, performs a scaled division calculation, and clears two global variables.
- `frag_movem_lea_moveq_move_movea_jsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then loads 0 into d0, then copies 622 to d1, then copies 1 to d2, then loads 0 into d3, then copies a fixed memory address to a1, then calls another routine, then restores saved registers from the stack, then returns.
- `calculate_scaled_division`: Performs a division-like calculation using a loop and arithmetic operations to determine a value based on input parameters.
- `process_dma_validation_loop`: Runs a fixed loop of four iterations, clearing a small block of fields and calling helper routines to validate and repack a 32-bit result.
- `init_and_poll_view`: Initializes a buffer by clearing two words and then, if a specific byte matches a value, calls another routine.
- `write_block_pattern_loop`: Copies d0 into d3, sets bits 8-15 of d3's lower word, swaps bytes, then loads 11 into d3.
- `frag_moveq_lea_move_bsr_bne_beq_dbra_br`: Short code fragment that loads 10 into d2, then loads the address of the memory at an offset from a5 into a0, then copies 64 to d0, then calls another routine (2 times in a row), then branches if the last result was not zero, then calls another routine, then branches if the last result was zero, then loops back while counting down d2, then jumps to another point in the code.
- `process_dma_slot_validation_loop`: Loads a base pointer from offset -24 of a6, adds 1024 to it, then indexes into an array by multiplying the word at offset -8 of a6 by 1088 and adding the result.
- `frag_move_sub_mulu_rts`: Short code fragment that copies d3 to d1, then subtracts the memory at an offset from a6 from d1, then copies 512 to d0, then multiplies d1 by d0 (unsigned), then returns.
- `frag_move_bset_addq_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then sets bit d3 of d0, then copies d0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then returns.
- `frag_movea_moveq_lea_move_dbra_rts`: Short code fragment that copies a5 to a0, then loads 10 into d1, then loads 0 into d0, then loads the address of the memory at an offset from a0 into a0, then copies d0 to the memory at a0, then loops back while counting down d1, then returns.
- `repack_result_word_and_byte`: Calls a routine and repacks its 32-bit result, placing the low word first and the top byte of the result in the second word.
- `frag_move_andi_add_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with an address, then masks d1 with an address, then adds d0 to d0, then merges d1 into d0, then returns.
- `frag_bsr_move_lea_cmp_rts`: Short code fragment that calls another routine, then copies d0 to the stack, then loads the address of the memory at an offset from a5 into a0, then calls another routine, then compares d0 with the top of the stack, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_lsr_subq_moveq_eor_dbra_andi`: Short code fragment that copies d2 to the stack, then shifts d1 right by 2, then subtracts 1 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then copies the top of the stack to d2, then masks d0 with an address, then returns.
- `fill_memory_pattern`: Fills a block with an alternating-bit pattern, writing backwards from the end.
- `initialize_object_state`: Calls a helper and derives three integers from its result and two output values, storing them at fixed offsets in the structure.
- `set_object_transforms`: Stores helper results into several fields of a structure, sets constant words and derives a short field from a call result.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `frag_lea_bsr_move_clr_rts`: Short code fragment that loads the address of a fixed memory address into a2, then calls another routine, then copies 32832 to the memory at an offset from a2, then copies an address to the memory at an offset from a2, then copies 21845 to the memory at an offset from a2, then clears the memory at an offset from a2 (3 times in a row), then returns.
- `frag_move_lsr_bsr`: Short code fragment that copies d0 to the stack, then shifts d0 right by 1, then calls another routine, then copies the top of the stack to d0, then calls another routine.
- `frag_move_btst_bne_bset_bra_bclr_rts`: Short code fragment that copies the memory at a0 to d0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of d0, then branches if the last result was not zero, then sets bit 7 of d0, then jumps to another point in the code, then clears bit 7 of d0, then copies d0 to the memory at a0, then returns.
- `bitwise_mix_store_word`: Combines a 16-bit input word with a mask derived from its own low bits, optionally clears bit 15 depending on a flag byte located before the output pointer, and stores the resulting word through that pointer.
- `start_disk_dma_read`: Programs the custom chip registers for disk DMA: sets ADKCON, DMACON, DSKSYNC, DSKPTH, DSKLEN twice, and starts a read of d0/2 words from a0.
- `frag_lea_move_bsr_btst_bne_moveq_bra`: Short code fragment that loads the address of a fixed memory address into a1, then copies 6000 to d0, then calls another routine, then tests bit 1 of the memory at an offset from a1, then branches if the last result was not zero, then calls another routine, then branches if the last result was not zero, then loads 255 into d0, then jumps to another point in the code, then loads 0 into d0.
- `frag_move_tst_rts`: Short code fragment that copies 2 to a fixed memory address, then copies 16384 to a fixed memory address, then tests d0, then returns.
- `frag_move_tst_bpl_moveq`: Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a6, then branches if the last result was not negative, then loads 255 into d1.
- `frag_move_addq_bclr_bset_rts`: Short code fragment that copies d1 to a fixed memory address, then copies the memory at an offset from a6 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns.
- `frag_moveq_move_bclr_bsr_rts`: Short code fragment that loads 255 into d1, then copies d1 to a fixed memory address, then clears bit 7 of d1, then calls another routine, then copies 200 to d0, then calls another routine, then returns.
- `update_table_entry_2`: Reads a 16-bit entry from a table indexed by a structure field and calls a helper when the entry is negative.
- `frag_movem_moveq_btst_beq_bsr_dbra_bra`: Short code fragment that saves registers on the stack, then loads 85 into d2, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then loads 3 into d0, then loads 255 into d1, then calls another routine, then loops back while counting down d2, then loads 30 into d0, then jumps to another point in the code.
- `read_port_into_status_byte`: It calls another routine to obtain a byte, clears bit one of that byte when a secondary value from the same call is non-negative, and then forces bit zero high before storing the result into a global variable.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `compute_ciab_mask_from_table`: It derives a bit mask from a global variable by clearing one bit chosen by a frame-relative index, and also clears a second bit when a related table entry has its low bit set.
- `frag_bsr_btst_bne_subq_rts`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `frag_move_rts`: Short code fragment that copies 8 to a fixed memory address, then copies 204 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `dispatch_hamp_resource_by_type`: Compares the resource type in register a6 against two global type identifiers, selecting one of two filename strings from a table accordingly.
- `decompress_form_hamp_cmap_body`: Parses a FORM container by scanning for BMHD, CMAP, and BODY chunk tags: copies the raw header bytes into the structure at parameter four, unpacks 4-bit-per-pixel palette entries from the CMAP chunk into 16-bit words at the destination in parameter two, then decodes RLE-compressed pixel data from the BODY chunk into per-row buffers indexed through the pointer table in parameter three.
- `decompress_byte_run_encoded_data`: Decodes RLE-style byte data from the source buffer in a0 into the destination buffer in a1, using d4 as a remaining-byte counter.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `execute_complex_conditional_logic`: This routine performs a series of conditional checks on a global variable and executes another routine twice before entering a loop.
- `frag_lea_movea_jsr_bsr`: Short code fragment that loads the address of a fixed memory address into a5, then copies a fixed memory address to a6, then calls another routine, then loads the address of a fixed memory address into a4, then calls another routine, then loads the address of a fixed memory address into a4.
- `initialize_team_data_tables`: Clears a memory block via the system library, loads two data sources into a5 (one through an external routine at offset 16994, one processed as string data from offset 5AE00), then loops 12 times copying team data from source tables, merging it into destination tables, and writing it back to the destination tables.
- `register_data_tables_first_group`: Loads the address of nine successive data tables in the code segment into a4 and calls a registration subroutine for each one.
- `run_conditional_loop`: Checks a global variable against specific bit patterns and characters before executing a subroutine twice and entering a loop that calls another routine multiple times.
- `register_data_tables_second_group`: Loads the address of eight successive data tables in the code segment into a4 and calls a registration subroutine for each one.
- `run_variable_loop`: Verifies a global variable's status and then executes a subroutine twice followed by a loop that runs for a fixed number of iterations.
- `frag_lea_movea_jsr_rts`: Short code fragment that loads the address of a fixed memory address into a5, then copies a fixed memory address to a6, then calls another routine, then loads the address of a fixed memory address into a5, then calls another routine, then returns.
- `validate_and_update_global_variable`: Performs conditional checks on a global variable based on specific bit patterns and values, returning early if certain conditions are met.
- `process_string_data`: Iterates through a buffer, performing conditional indirect calls and data merging based on the contents of the buffer and a global variable.
- `execute_indirect_routine`: This routine calls another routine using a pointer stored in a register.
- `merge_data_into_tables`: It iterates through a source table and merges five 16-bit values into specific offsets of a destination table using bitwise operations.
- `copy_data_to_tables`: It iterates through a source table and copies five 16-bit values into specific offsets of a destination table.
- `copy_data_from_tables`: It iterates through a source table and copies five 16-bit values from specific offsets of a destination table into the source.
- `clear_memory_block`: It clears a large block of memory by writing zero to successive 32-bit words in a loop.
- `execute_infinite_loop_2`: The routine enters an unconditional infinite loop, preventing further execution of the calling thread.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (addq.l) and then falls through into the code that follows, with no return of its own.
