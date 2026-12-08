# Game 5508 (Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr DC][b doscopy]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05508). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (917078 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 5 raw-word lines |
| Functions named and described | pass, 144 of 144 named (0 author symbols), 144 of 144 described (40 by rule, 46 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1342 of 1342 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 1024 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2757 of 2757 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 4921 |
| code | 12012 |
| data | 900145 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr DC][b doscopy].adf:bootblock | 1 | 81 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 461 | 19 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1853 | 106 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 361 | 15 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr DC][b doscopy].adf bytes 1024-2048 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr DC][b doscopy]/Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr DC][b doscopy].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 131 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 898 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 312 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 1 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 0 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr DC][b doscopy]/Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr DC][b doscopy].adf: bytes 1024-2048 look like code no run loaded: recovered position-independently (load address unknown)
- Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr DC][b doscopy]/Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr DC][b doscopy].adf: 1 logged loads cover 1024 bytes of the image
- Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr DC][b doscopy]/Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr DC][b doscopy].adf: 3 track-loaded blocks found in recovered runtime segments and classified through them
- Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr DC][b doscopy]/Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr DC][b doscopy].adf: blocks 7-1759 (bytes 3584-901120) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.47)
- 1 never-loaded region(s), 1024 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr DC][b doscopy].adf:bootblock

- `boot_block_init_and_trap`: Writes the value 2 to offset 28 of the Kickstart jump table via a1, then branches forward.
- `load_chip_resources_and_copy_stub`: Writes to the DMA control register and color register, then attempts to load chip memory resources via three successive library calls at addresses c8000, 6fc00, and 19000.
- `patch_trap_vectors_and_check_cia`: Patches several global memory locations with specific constants including the ASCII string 'DULK' followed by 'kCREW', then tests bits 6 and 7 of the CIAA PRA register to conditionally overwrite two more globals, and finally jumps through vector 32.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_data_and_loop`: Calls several initialization subroutines to populate data tables, conditionally copies large memory blocks based on a global flag, then loops 2879 times scanning a table for entries equal to 162 and zeroing them.
- `initialize_game_data_tables`: Performs a series of large memory block copies to populate various data structures and tables from source locations to destination offsets, calling helper routines between copy batches.
- `copy_blocks_conditional_on_flag`: Checks a global flag; if non-zero it copies a block of 14965 longwords from a source offset relative to a global pointer to a fixed destination, then copies 3558 longwords from another source to a destination computed by adding a global variable to a base address.
- `copy_or_process_then_clear_table`: If a global flag is non-zero, copies 22208 longwords from a source relative to a global pointer to a fixed destination; otherwise calls several subroutines.
- `frag_bsr_rts`: Short code fragment that calls another routine (2 times in a row), then returns.
- `copy_two_data_blocks_conditionally`: Tests a byte at offset 238; if non-zero it copies 14960 longwords from a source computed by subtracting an offset from a global pointer to a fixed destination, then copies 2695 longwords from another source to a destination based on a global variable plus a base address.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_bmi_movea_jsr_tst_bne_nop_rts`: Short code fragment that copies a3 to d0, then copies d0 to a fixed memory address, then branches if the last result was negative, then copies a fixed memory address to d0, then copies a4 to a0, then calls another routine, then tests d0, then branches if the last result was not zero, then pauses for one no-operation step, then returns.
- `assign_constant_sequence_and_call`: Stores a constant into a global, loads a large value into d6, computes three descending values by repeatedly subtracting 43890 from a fixed address, stores them into consecutive globals and also into offsets 144, 146, and 150 of the structure in a0, then calls another routine and copies one of the computed values to a global.
- `populate_scaled_table_and_copy_pointers`: Divides zero by 10 and stores the byte result at offset 2130, then loops 256 times multiplying an incrementing index by 42 and storing each word result into a table starting at offset 21266.
- `populate_scaled_table`: Fills a table with values calculated by multiplying an incrementing index by a constant, repeating this process several times.
- `tiny_addq_addq_rts`: Small routine of 3 instructions that adds 2 to a7, then adds 2 to (a7), then returns.
- `frag_lea_moveq_bra`: Short code fragment that loads the address of a fixed memory address into a0, then loads 18 into d7, then jumps to another point in the code.
- `average_structure_fields_in_loop`: Iterates d7 times over a list of pointers loaded from a0, and for each structure averages two pairs of word fields: it adds the words at offsets 54 and 56, shifts right by 1, masks to even, and stores at offset 50; then does the same with offsets 58 and 60 stored to offset 52.
- `nested_loop_with_bitwise_calls`: Stores 254 into a global byte, then runs two nested loops (14 outer by 32 inner) that call another routine with value 65535, perform bitwise nibble extraction and subtraction on the result, call the routine again with the modified value, and after each outer iteration calls a helper subroutine.
- `process_bit_depth_table_entries`: Runs two nested loops (14 outer by 32 inner) that read word values from a table indexed via a5 and d5, perform three levels of nibble-based subtraction (by 256, 16, and 1) on the extracted bits, accumulate results into d0, call another routine with the combined value, decrement d5 by 2 each inner iteration, and call a helper after each outer pass.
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
- `check_state_and_decrement_counter`: Tests a longword at offset 58 of the structure in a4 and branches if zero, then loads a pointer from offset 20 and tests it; if non-zero it checks a byte at offset 48, decrements it by 1, and if it reaches zero calls a subroutine before returning.
- `process_state_transitions`: Manages complex state changes within a structure by updating various word and byte fields based on comparisons with a table of values.
- `initialize_audio_structures`: Clears several memory blocks, sets bit 1 of a CIA register, and populates four distinct audio control structures with hardware register pointers, volume, period, and channel settings.
- `initialize_data_structure`: Clears a block of memory, updates several fields within a structure using pointers and offsets, and modifies DMA and interrupt enable registers.
- `process_team_state_updates`: Iterates through three team structures, processing command bytes from a data pointer via a jump table, updating hardware registers for DMA and interrupts, and decrementing various state counters.
- `frag_move_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then jumps to another point in the code.
- `frag_movea_move_bra`: Short code fragment that copies the memory at an offset from a4 to a2, then copies a2 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_mulu_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then copies the memory at a6 to d1, then multiplies d0 by d1 (unsigned), then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_divu_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then copies 750 to d1, then divides d1 by d0 (unsigned), then copies d1 to the memory at a6, then jumps to another point in the code.
- `accumulate_bytes_multiply_store`: Reads a count byte from the buffer pointed to by a2, then loops that many times accumulating successive bytes into d2.
- `reset_team_state_and_load_players`: Clears bits 2-3 of the command byte at offset 138 of the team structure in a4, reads a byte from the data pointer in a2 and multiplies it by 15 to index into a player data table, then copies 14 word-sized values from that table into consecutive 2-byte slots starting at offset 94 of the team structure.
- `frag_move_bra_3`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then jumps to another point in the code.
- `frag_move_or_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then merges d0 into the memory at an offset from a4, then jumps to another point in the code.
- `reset_team_state_and_sync_display`: Stores d0 into offset 62 of the structure in a4, clears a byte in a table indexed by the value at offset 146, zeroes offsets 54 and 46, copies values from offsets 2 and 6 of the a4 structure to offsets 150, 154, and 156 of the a5 structure, then branches to the main team processing loop.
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
- `load_team_data_from_table`: Reads a command byte from the data pointer in a2, multiplies it by 14, and uses that as an index into a global table to copy three words to offsets 36, 38, and 40 of the structure in a4.
- `assign_global_pointer`: Assigns one of three different constant addresses to a pointer located at offset 16 of a structure in a4 based on the value of d0.
- `frag_move_add_movea_adda_bra_2`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then adds d0 to d0 (2 times in a row), then copies a fixed memory address to a0, then adds an address to a0, then copies an indexed entry from a0 to a2, then adds an address to a2, then jumps to another point in the code.
- `frag_moveq_movea_move_addq_dbra_rts`: Short code fragment that loads 2 into d0, then copies a4 to a1, then copies the memory at an offset from a1 to the memory at an offset from a1 (2 times in a row), then adds 2 to a1, then loops back while counting down d0, then returns.
- `frag_moveq_movea_move_addq_dbra_rts_2`: Short code fragment that loads 1 into d0, then copies a4 to a1, then copies the memory at an offset from a1 to the memory at an offset from a1 (2 times in a row), then adds 2 to a1, then loops back while counting down d0, then returns.
- `double_sixteen_bit_pair`: Loads a 32-bit value from a global variable, shifts it left by one bit with carry propagation across the two halves, stores the doubled result back to the same location, and writes the original value to another global variable.
- `frag_move_rts_2`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address, then returns.
- `initialize_hardware_registers`: Disables interrupts, writes the value 56 to eight consecutive memory locations starting at offset 0 of the custom chip address space, and writes 32767 to three specific hardware registers.
- `frag_jsr_rts`: Short code fragment that calls another routine (5 times in a row), then returns.
- `install_interrupt_handler_addresses`: Loops writing a handler address into successive offsets of a table starting at offset 4 in chip RAM, skipping two special slots by advancing extra bytes.
- `execute_trap`: Executes a system trap instruction and returns the contents of registers D0 and D1.
- `frag_movem_move_cmp_beq_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then restores saved registers from the stack, then returns.
- `handle_coprocessor_interrupt`: XORs a global variable with a constant mask, then tests bit 5 of the custom interrupt-request register.
- `update_joystick_status`: Reads input from joystick and mouse hardware registers and updates a global variable with a masked version of the input.
- `decode_joystick_word_to_direction_bits`: Takes a joystick word in d0 and sets direction bits in d1 for up, down, left and right by testing bit patterns and an xor of shifted copies.
- `copy_and_mask_words_to_structures`: Calls another routine, then loads three pairs of structure pointers from global variables and sets a count of 32 and a stride of 4.
- `copy_and_store_masked_words`: Loops over a count in d0, reading a word from the buffer pointed to by a0 and copying it to the destination at a1.
- `initialize_pointers_and_fill_table`: Clears specific bits of a global word variable, then loads three address constants into consecutive global variables.
- `initialize_structure_bytes_and_word_pairs`: Stores byte values from registers d1, d2, and d3 into specific offsets within the structure in a2, writes the constant 45 to offset 216, then runs two loops of four iterations each that store pairs of words (high and low halves of a 32-bit value) at stride-4 intervals starting at offsets 170 and 222 respectively, incrementing the source value by 8778 between entries.
- `set_global_variables`: Loads immediate 16-bit and 32-bit values into several global variables located at fixed offsets.
- `initialize_dma_and_coprocessor`: Clears a global variable, loads values from memory locations into registers, sets up pointers to various data structures, calls another routine three times with different parameters, and configures custom hardware registers including COP1LCH, COPJMP1, and DMACON.
- `populate_display_lists_and_copy_data`: Loops four times storing a 32-bit value from d7 into successive longword slots at a0 while incrementing d7 by 8778 each iteration.
- `frag_movem_move_bsr_ori_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d7, then copies 16383 to a fixed memory address, then calls another routine, then merges 32776 into d7, then copies d7 to a fixed memory address, then restores saved registers from the stack, then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 0 to the memory at an offset from a0, then copies 136 to the memory at an offset from a0, then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then returns.
- `handle_disk_drive_interrupt`: Reads the custom interrupt-request register, masks with 8, and clears those bits in the interrupt-request register.
- `write_word_to_color_and_structures`: Doubles the index in d1 and tests whether d0 is non-negative.
- `transfer_and_reset_global_pointers`: Tests whether a global variable at offset 92 is non-negative; if so, copies its value to the variable at offset 9a, sets it to minus one, and stores it into another global variable.
- `validate_header_and_dispatch`: Saves registers, clears a global variable, then checks whether the data at that global matches the ASCII identifier 'CA19' followed by '90'. If both checks pass, it computes an offset from the input in d0 (multiplied by 4), reads two words from the matched structure, and calls another routine via a library jump table.
- `clear_global_and_verify_signature`: Saves registers d1 through d7 and a0 through a6 on the stack, copies d0 into d7, clears a global longword variable to zero, calls another routine, then loads the address of that global variable into a1.
- `validate_header_and_set_result`: Clears two consecutive global longword variables, then calls another routine whose result determines the path.
- `compute_division_and_clear_globals`: Loads the GraphicsBase pointer into a1, zeroes d0, sets d3 to 2, passes values from d6 and d7 as parameters, then calls another routine that performs a scaled division calculation.
- `frag_movem_lea_moveq_move_movea_jsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then loads 0 into d0, then copies 622 to d1, then copies 1 to d2, then loads 0 into d3, then copies a fixed memory address to a1, then calls another routine, then restores saved registers from the stack, then returns.
- `compute_division_based_offset`: Divides a 16-bit input by the constant 11 to obtain quotient and remainder, then iteratively processes chunks of size 11 using those values.
- `process_dma_validation_loop`: Runs a fixed loop of four iterations, clearing a small block of fields and calling helper routines to validate and repack a 32-bit result.
- `init_and_poll_view`: Initializes a buffer by clearing two words and then, if a specific byte matches a value, calls another routine.
- `initialize_repeated_block_pattern`: Writes a constant longword value into memory derived from a pointer offset by 1024 bytes, then loops 11 times calling helper routines to process each block.
- `frag_moveq_lea_move_bsr_bne_beq_dbra_br`: Short code fragment that loads 10 into d2, then loads the address of the memory at an offset from a5 into a0, then copies 64 to d0, then calls another routine (2 times in a row), then branches if the last result was not zero, then calls another routine, then branches if the last result was zero, then loops back while counting down d2, then jumps to another point in the code.
- `process_object_with_validation_checks`: Loads a structure pointer from a local variable, scales an index by 1104 decimal to select an object slot, then performs multiple validation checks including bit tests and range comparisons.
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
- `dispatch_image_by_source_identifier`: Compares the value in a6 against two global identifiers and branches to an exit if either matches; otherwise it pushes three arguments onto the stack (a table address, a data pointer, and the original a5 value) and calls another routine to parse the structured data block, then cleans up the stack and returns.
- `decode_ilbm_image_chunk`: Parses an IFF FORM containing BMHD, CMAP, and BODY chunks: copies the header bytes from the BMHD chunk into a metadata structure at param_4, decodes 12-bit packed pixel data from the CMAP chunk into a 16-bit word buffer at param_1, then run-length-decodes the BODY chunk into planar bitmap row pointers indexed by a table at param_3, iterating over 200 rows and columns determined by the header metadata.
- `decode_run_length_encoded_data`: Reads bytes from a source buffer pointed to by a0 and decodes run-length-encoded data into a destination buffer at a1.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `execute_complex_conditional_logic`: This routine performs a series of conditional checks on a global variable and executes another routine twice before entering a loop.
- `execute_sequential_init_tasks`: Loads a data pointer into a4 and the GraphicsBase into a6, calls a validation routine, then performs an indirect jump through a library address.
- `initialize_table_entries_sequentially`: Loads nine different long-word addresses into a4 in sequence, calling a subroutine after each load to process the data at that address.
- `run_conditional_data_loop`: Checks a global byte against the value 64 and tests bit 7 of an adjacent global; if either condition is true it returns immediately.
- `invoke_seven_subroutines_sequentially`: Loads seven different absolute addresses into register a4 one after another, calling the same subroutine after each load.
- `run_variable_loop`: Verifies a global variable's status and then executes a subroutine twice followed by a loop that runs for a fixed number of iterations.
- `frag_lea_movea_jsr_rts`: Short code fragment that loads the address of a fixed memory address into a5, then copies a fixed memory address to a6, then calls another routine, then loads the address of a fixed memory address into a5, then calls another routine, then returns.
- `validate_and_update_global_variable`: Performs conditional checks on a global variable based on specific bit patterns and values, returning early if certain conditions are met.
- `iterate_buffer_conditional_dispatch`: Sets a global byte to 251 then iterates through a buffer pointed to by a4, reading bytes and dispatching based on their values.
- `execute_indirect_routine`: This routine calls another routine using a pointer stored in a register.
- `merge_data_into_tables`: It iterates through a source table and merges five 16-bit values into specific offsets of a destination table using bitwise operations.
- `copy_data_to_tables`: It iterates through a source table and copies five 16-bit values into specific offsets of a destination table.
- `copy_data_from_tables`: It iterates through a source table and copies five 16-bit values from specific offsets of a destination table into the source.
- `clear_memory_block`: It clears a large block of memory by writing zero to successive 32-bit words in a loop.
- `search_table_and_update_state`: Saves registers then loops from 31 down to 0, calling a library function with each index and comparing the result against entries in a table indexed by a5.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (addq.l) and then falls through into the code that follows, with no return of its own.
