# Game 3463 (DrMario v1.0): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03463). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (268234 top-level bytes in 10 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 160 of 160 named (0 author symbols), 160 of 160 described (43 by rule, 106 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2075 of 2075 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 199956 bytes, 71 functions |
| Independent decoder cross-check (Ghidra against capstone) | 4628 of 4628 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 8120 |
| code | 8958 |
| data | 251154 |
| padding | 2 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| DrMario.exe | 1 | 80 | 4 |
| game.slave | 1 | 22 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2247 | 66 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 28 | 15 |
| DrMario.exe#unpacked | 1 | 2251 | 71 |

## Cases handled

- DrMario_v1.0/DrMario_v1.0.hdf: hard-disk image (AmigaDOS OFS, 288 blocks): its filesystem parses and all 5 files in it are byte-identical to the extracted tree DrMario_v1.0_hdf, which is recovered file by file; no block outside the filesystem holds data
- 3 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 1976 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- DrMario_v1.0/DrMario_v1.0_hdf/DrMario/DrMario.exe: crunched executable unpacked with ancient scan (ByteKiller 3.0 (xfd), 102472 -> 199956 bytes), 74 of 76 windows confirmed in reference RAM, loaded at an address: recovered as u4
- 1 never-loaded region(s), 199956 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### DrMario.exe

- `initialize_game_state`: Initializes game state variables and sets up pointers for memory operations, including loading data from a table and configuring registers for subsequent processing.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `shift_packed_longword_right`: Returns the longword four bytes before the address register shifted right by one bit, with the top bit set from a flag bit in a data register, which is a single step of a bit reader.
- `shift_bits_from_packed_longwords`: Shifts a register right by a count given in the argument, reloading from the previous packed longword whenever the register empties and feeding a flag into the top bit, which is a bit-reader loop.

### game.slave

- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `execute_indirect_calls`: Calls a routine at offset 16 from a pointer in a0, then calls another routine at offset 8 from a pointer in a4, stores a pointer to another routine into a global variable, sets the DMACON register to enable DMA channels, and calls a routine at a pointer in a7.
- `frag_move_pea_jmp`: Short code fragment that copies 20217 to a fixed memory address, then pushes the address of a location in the code onto the stack, then copies the top of the stack to a fixed memory address, then jumps to another point in the code.
- `frag_move_lea_rts`: Short code fragment that copies d0 to the memory at an offset from a1, then loads the address of a fixed memory address into a0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_hardware_and_table`: Reads a value from a hardware register, masks it, and stores it in several global variables, then calls three routines, clears a series of words in a table starting at a0, and writes several values to a structure in a5 before branching to a final location.
- `frag_bsr_movem_move_rte`: Short code fragment that calls another routine, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then copies 16 to the memory at an offset from a5, then returns from the exception.
- `populate_value_table`: Calls two routines, updates a global pointer, and then enters a loop that stores the high and low words of a 32-bit value into a table, incrementing the source value by 40 each iteration.
- `populate_data_table`: Loops seven times to store the high word and low word of a value from d0 into a table starting at a1, incrementing the source value by 72 each iteration.
- `frag_movea_bsr_move_rts`: Short code fragment that copies a fixed memory address to a0, then calls another routine (2 times in a row), then copies an address to the memory at an offset from a0, then returns.
- `setup_and_call_subroutines`: Loads a longword from a structure in a0, calls another routine, writes several values to a structure in a5, calls two other routines, and writes a word to a structure in a0 before returning.
- `frag_btst_bne_rts`: Short code fragment that tests bit 14 of the memory at an offset from a5, then branches if the last result was not zero, then returns.
- `update_nibble_tables`: Increments a global word, calls two routines, and if two global words match a specific value, clears them and sets two global longwords to either a fixed address/a fixed address or a fixed address/a fixed address.
- `frag_move_beq_cmp_bne_addq_rts`: Short code fragment that copies a fixed memory address to d0, then branches if the last result was zero, then compares d0 with a fixed memory address, then branches if the last result was not zero, then adds 1 to a fixed memory address, then returns.
- `handle_system_events`: Loads a pointer from a global variable, checks a 16-bit value at offset 270, and based on the value of the pointer, calls various routines to handle different state transitions.
- `handle_input_reset`: Checks a hardware register and a status byte, and if a specific condition is met, clears several fields in a structure, sets a status byte, and calls two other routines.
- `handle_input_trigger`: Checks a hardware register and a status byte, and if a specific condition is met, sets a value in a structure, clears two other fields, and calls two other routines.
- `handle_input_increment`: Checks a hardware register and a status byte, and if a specific condition is met, increments a 16-bit value in a structure, sets a status byte, clears two other fields, and calls two other routines.
- `update_sprite_attributes_2`: Updates sprite position and color data by reading from a structure and a table, and manages a list of sprite indices and pointers.
- `process_input_and_state`: Checks two 16-bit values at offsets 342 and 304 of a structure; if both are zero, it calls two routines, checks a bit in the CIAA_PRA register, and if a bit in offset 280 of a0 is set and offset 278 is zero, it calls several routines, performs a bitwise XOR on a longword at offset 4eda0 using a value from 4eda4, and updates several fields in the structure in a0.
- `update_game_state_structures`: Calls another routine twice to retrieve values used to populate multiple fields in a structure pointed to by a5, then updates values in a structure pointed to by a0 and decrements a counter in a0; if that counter reaches zero, it clears several 16-bit fields and sets a 16-bit value in the a0 structure.
- `calculate_offset_values`: Increments a 16-bit value from a structure, stores its quadruple value at offset 248 of the structure, clears offset 246, and stores a calculated value at offset 298.
- `update_sprite_animation_state`: Decrements a counter at offset 354 of the structure in a0 and, if non-zero, checks a sprite attribute bit to determine whether to update sprite position and color data via a table lookup, or to increment/decrement a value at offset 306 and call another routine to update a sprite count.
- `frag_move_divu_rts`: Short code fragment that copies the memory at an offset from a0 to d1, then copies d1 to d2, then divides d2 by 10 (unsigned), then copies the memory at an offset from a0 to d3, then copies 10 to d4, then returns.
- `frag_move_andi_lea_eor_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then masks d0 with 65534, then loads the address of a fixed memory address into a1, then copies an indexed entry from a1 to d1, then copies a fixed memory address to d2, then exclusive-ors d2 into d1, then returns.
- `scan_matching_blocks_2`: Scans a table to find matching byte sequences, updates a structure with the result, and if a counter reaches a limit, resets several structure fields and a global pointer.
- `process_timer_and_events`: Checks a bit in a global variable; if zero, it increments a 16-bit counter in a structure, updates a field in that structure, and performs several conditional calls to another routine to update fields in structures pointed to by a5.
- `update_fragment_status`: Checks several 16-bit values in a structure, calls other routines, and if specific bit patterns are found in offset 266, decrements offset 274 and calls a movement routine.
- `process_fragment_logic`: Checks a 16-bit value at offset 332 of a structure, performs arithmetic on offset 330, and if certain conditions are met, iterates through a grid to check byte values and calls other routines to update offsets 264, 274, or 328.
- `process_input_and_update_state`: Reads input states from a structure in a0, checks for specific bit patterns and empty cells in a grid, and updates internal counters and status flags.
- `frag_bsr_move_tst_beq_btst_bne_rts_clr`: Short code fragment that calls another routine, then copies the memory at an offset from a0 to d7, then tests d6, then branches if the last result was zero, then tests bit 11 of d7, then branches if the last result was not zero, then calls another routine, then returns, then clears the memory at an offset from a0, then returns.
- `frag_bsr_move_tst_beq_btst_rts_clr`: Short code fragment that calls another routine, then copies the memory at an offset from a0 to d7, then tests d6, then branches if the last result was zero, then tests bit 11 of d7, then branches if the last result was zero, then calls another routine, then returns, then clears the memory at an offset from a0, then returns.
- `rearrange_bitfield_bits`: Reads a 16-bit word from an offset of 264 in a structure pointed to by a0, performs bitwise masking and shifts to reposition specific bit groups, and writes the modified word back to the same offset.
- `update_block_position`: Reads a 16-bit value from a structure in a0, calculates two adjacent indices based on its contents, and performs conditional checks against several byte tables to determine if the value should be incremented, decremented, or cleared.
- `update_fragment_state_2`: Updates a structure by calling another routine, setting specific 16-bit values at offsets 268 and 274, and performing bitwise manipulations on a 16-bit value from offset 264 to write bytes into a table at an offset calculated from that value.
- `scan_and_update_table_2`: Clears a 16-bit value at offset 282 of a structure, enters a loop that iterates from 119 down to 0, checks bits in a table at offset 122 of a0, calls another routine, updates offset 324 of a0, and if certain conditions are met, modifies offset 122 and offsets 282 and 286 before checking a global longword and potentially calling another routine.
- `update_structure_counters`: Compares two 16-bit values from global memory, calls another routine with a pointer to a table, increments a value at offset 294 of a structure in a0, and if that value reaches 20, increments a value at offset 338 and calls another routine.
- `scan_matching_blocks`: Stores two 16-bit values into global variables and then enters a loop that scans a table at a0 using d3 as an index to find consecutive bytes matching d5, updating d1 and d7 based on the results.
- `update_piece_data_and_calculate_offset`: Updates a structure by setting a status byte and calls another routine to adjust an index based on a table lookup.
- `frag_tst_beq_andi_ori_move_lsl_bsr_rts`: Short code fragment that tests an indexed entry from a0, then branches if the last result was zero, then masks an indexed entry from a0 with 8, then merges 5 into an indexed entry from a0, then copies an indexed entry from a0 to d6, then shifts d6 left by 3, then merges 5 into d6, then calls another routine, then returns.
- `process_fragment_state_table`: Iterates through a table starting at offset 122 of a structure in a0, performing bitwise checks and conditional updates to various offsets including 114, 115, 121, and 274.
- `update_sprite_attributes_4`: Sets offset 278 of a structure to 1, checks a global longword and compares it to another global longword, and if they match, updates a global longword with a value from offset 4ec9e and calls another routine; otherwise, it sets offset 308 of a0, fetches bytes from a table at offset 294 of a0, applies a bitwise OR with 48, stores them in offsets 4ecfa and 4ecfb, and calls another routine twice.
- `process_fragment_data`: If a 16-bit value at offset 326 of the structure in a0 is non-zero, it clears that value, decrements it, sets values at offsets 292 and 274, calls another routine, and then enters a loop that updates values at offset 250 and offset 2 of a table based on bitwise operations and a byte at offset 122 of the structure.
- `update_nibble_table`: Increments a global variable and uses its value to perform a nested loop that processes nibbles from two tables, combining them with the global variable and storing the results back into a third table.
- `update_fragment_state`: Calls another routine, then enters a loop that updates a 16-bit value at offset 250 of a0 based on the returned value, repeating until specific bits in d1 are set.
- `update_global_state`: Clears a 16-bit global variable, calls another routine, and if bit 7 of d1 is not set, sets that global variable to 1984 and performs an XOR operation between a 16-bit value from offset 138 of a0 and the global variable before moving registers d3, d4, and d5 into d0, d1, and d2.
- `calculate_fragment_position`: Clears a global 16-bit variable, calls another routine, and then calculates a 32-bit value using a multiplication of d0 and d1 with a value from a0, storing the result in several offsets of a5.
- `frag_move_subi_bra`: Short code fragment that copies the memory at an offset from a0 to d6, then subtracts 3840 from d6, then jumps to another point in the code.
- `calculate_complex_offset`: Computes a 32-bit value by combining a byte from a table with a value from a0, then calls another routine to store this value and various constants into a5 and a0 based on a bit test of d7.
- `set_fragment_parameters`: Calls another routine and, if a 16-bit value at offset 262 of a0 is non-zero, populates several offsets of a5 with values derived from a0 and a global pointer.
- `calculate_mask_and_offset`: Calculates a 32-bit value using a byte from a table and a multiplication involving a0, then calls another routine to store the result and a calculated bitmask into a5.
- `execute_dual_updates`: Performs two separate calculations involving a table and a0, calls another routine twice to store different sets of values into a5 based on the results of those calculations.
- `update_fragment_with_mask`: Calculates a 32-bit value using a table and a0, generates a bitmask by rotating a value from a table, and calls another routine to store the results and the mask into a5.
- `frag_move_clr_dbra_rts`: Short code fragment that copies 119 to d0, then copies 3 to an indexed entry from a0, then clears an indexed entry from a0, then loops back while counting down d0, then returns.
- `update_sprite_attribute_structure`: Calculates a new sprite position and color based on values from a global structure and a table, then writes these values into a sprite attribute structure pointed to by a5.
- `fetch_sprite_attributes`: Loads a 16-bit value from offset 294 of a0, uses it as an index into a table to fetch a byte, calls another routine with d0 set to 10, repeats this to fetch a second byte from offset 23 of the table, writes that byte to a global variable, and calls another routine.
- `update_multiple_sprites`: Uses a 16-bit value from offset 296 of a0 as an index into a table, then performs four consecutive calls to another routine, each time fetching a byte from specific offsets of the table and passing modified values in d0 and d1.
- `loop_sprite_updates`: Checks if the byte at the pointer in a1 is not 255; if so, it calculates values for d0 and d1 using d7, fetches a byte from a1 and increments the pointer, calls another routine, increments d7, and loops if d7 is less than 192.
- `frag_bsr_rts`: Short code fragment that calls another routine (2 times in a row), then returns.
- `process_table_index`: Fetches a 16-bit value from offset 310 of a structure in a0, uses it to index into a table to retrieve a 16-bit value, performs bitwise operations and comparisons, calls two different routines, and updates the value at offset 310 and potentially a global variable.
- `update_fragment_values`: Calculates an index using a 16-bit value from offset 314 of a structure in a0 and another value from offset 296, fetches a byte from a table, updates bytes at offsets 320 and 321 of the structure, and enters a loop that swaps bytes in a structure starting at offset 572.
- `manage_fragment_loop`: Checks several global 16-bit values; if conditions are met, it enters a loop that either updates a value at offset 0 of a table and calls another routine, or performs a loop that calls another routine and writes several 32-bit and 16-bit values to offsets 40, 44, 50, 54, 64, 68, 80, 84, 100, and 102 of a structure in a5.
- `update_audio_and_hardware`: Writes a series of values to a table in memory using a loop, modifies a bit in a hardware register, clears several values in the custom chip registers, and performs a long jump.
- `mt_end`: Stops the ProTracker music replay by silencing all four audio channels and switching audio DMA off.
- `mt_music`: ProTracker music replay tick, called once per frame: advances the song and feeds new notes and effects to the four Paula audio channels.
- `set_audio_registers`: Stores a specific value and a memory address into a global variable.
- `set_audio_registers_2`: stores a series of specific values into several custom audio registers and sets a global variable.
- `process_music_command_byte`: Parses a command byte from a structure to update various parameters, including DMA control registers, CIAA port A, and specific 16-bit or 8-bit values within structures.
- `adjust_scaled_value`: Updates a 16-bit value in a structure by adding or subtracting a signed byte, clamps the result to a maximum value, and stores the result in a location pointed to by a5.
- `update_value_with_scaled_offset`: calculates a signed, scaled value using bits from a source pointer and adds it to a target location, then increments a byte in a table.
- `update_parameter_via_command_byte`: Reads a command byte from a structure in a4 to perform various arithmetic operations on 16-bit and 8-bit values at specific offsets, including clamping results to fixed limits and updating a value in a5.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.

### DrMario.exe#unpacked

- `initialize_hardware_and_tables`: Reads a value from a hardware register, masks it, stores it in two global locations, calls three routines, and then clears several offsets in a structure before entering an infinite loop.
- `initialize_data_table`: Calls two routines, writes two longwords to a global pointer, calls another routine twice, and then enters a loop that runs four times to store swapped word values into a table.
- `fill_data_table`: Fills a table with 8-byte entries by swapping the high and low words of a 32-bit value and incrementing it by 72 decimal in a loop.
- `frag_movea_bsr_move_rts_2`: Short code fragment that copies a fixed memory address to a0, then calls another routine (2 times in a row), then copies an address to the memory at an offset from a0, then returns.
- `update_structure_parameters`: Loads a longword from a structure in a0 into d0, performs a bit test, and then writes several longwords and wordwords into a structure pointed to by a5 using d0 and various constants.
- `frag_btst_bne_rts_2`: Short code fragment that tests bit 14 of the memory at an offset from a5, then branches if the last result was not zero, then returns.
- `reset_state_and_swap_pointers`: Increments a global 16-bit value by 33, calls two different routines with varying parameters, and if two specific global 16-bit values both equal 2, clears them and performs a conditional swap of two memory pointers and two 16-bit values based on the contents of two other global variables.
- `frag_move_beq_cmp_bne_addq_rts_2`: Short code fragment that copies a fixed memory address to d0, then branches if the last result was zero, then compares d0 with a fixed memory address, then branches if the last result was not zero, then adds 1 to a fixed memory address, then returns.
- `process_state_dependent_actions`: Decrements a 16-bit value at offset 270 of a structure pointed to by a global variable; if that value is not zero, it checks the value at offset 0 of the same structure and branches to various subroutines based on whether that value is 1, 2, or 3, or if specific offsets 300, 308, 340, or 342 meet certain conditions.
- `reset_structure_on_input`: Checks a bit in the CIAA_PRA register and a value at offset 278 of a structure; if both conditions are met, it clears the structure at offset 0 and 306, sets offset 278 to 1, calls two routines, and clears offsets 300, 302, and 304.
- `set_timer_on_input`: Checks a bit in the CIAA_PRA register and a value at offset 278 of a structure; if both conditions are met, it sets offset 0 to 1, offset 340 to 2, clears offsets 300 and 302, and calls two routines.
- `increment_counter_on_input`: Checks a bit in the CIAA_PRA register and a value at offset 278 of a structure; if both conditions are met, it increments offset 294, sets offset 0 to 1, clears offsets 300 and 302, calls two routines, and sets offset 308 to 0.
- `update_sprite_attributes_3`: Updates sprite data by calculating positions using a bit test, then enters a loop that iterates up to twelve times to process table entries, updating a structure with values from a table or a pointer.
- `manage_system_parameters`: Checks offsets 342 and 304 of a structure, calls two routines, checks the CIAA_PRA register, and if offset 278 is zero, calls several routines, performs a bitwise XOR on a longword at offset 4eda0 using a value from 4eda4, and updates several fields in the structure in a0.
- `configure_system_parameters`: Calls another routine twice to calculate values, stores these in a structure, and if a counter reaches zero, clears several fields and sets a specific value in a structure.
- `calculate_timer_offsets`: Increments a value from a structure, stores its quadruple in another location, clears a byte, and calculates a new value for a third location.
- `update_block_state_and_attributes`: Decrements a counter in a structure and, if non-zero, checks specific bits in a table-indexed value to determine whether to increment or decrement a secondary counter, update a pointer in a structure, or modify a value at offset 294.
- `frag_move_divu_rts_2`: Short code fragment that copies the memory at an offset from a0 to d1, then copies d1 to d2, then divides d2 by 10 (unsigned), then copies the memory at an offset from a0 to d3, then copies 10 to d4, then returns.
- `frag_move_andi_lea_eor_rts_2`: Short code fragment that copies the memory at an offset from a0 to d0, then masks d0 with 65534, then loads the address of a fixed memory address into a1, then copies an indexed entry from a1 to d1, then copies a fixed memory address to d2, then exclusive-ors d2 into d1, then returns.
- `scan_and_update_table`: Enters a loop that performs bitwise operations on a value, checks table entries, and if a condition is met, calls another routine, updates a table, and potentially resets several structure fields and a global pointer.
- `process_game_state`: Checks a bit in a global variable, increments a counter, and uses several calls to another routine to update various fields in a structure based on arithmetic calculations.
- `update_fragment_status_alt`: Checks several 16-bit values in a structure, calls other routines, and if specific bit patterns are found in offset 266, decrements offset 274 and calls an alternative movement routine.
- `process_match_logic`: Similar to routine R2, it checks offset 332 of a structure, updates offset 330, and if specific conditions are met, performs grid checks and calls other routines to update offsets 264, 274, or 328.
- `process_tetromino_matches`: Checks for matching colored blocks in a grid to clear them, updates the current piece index, and manages a timer or delay counter based on joystick input from the CIAA_PRA register.
- `clear_field_if_bit_set`: Calls another routine, checks bit 11 of a word at offset 108 of a structure, and if that bit is not set and a register is non-zero, calls another routine; otherwise it clears offset 116.
- `clear_field_if_bit_cleared`: Calls another routine, checks bit 11 of a word at offset 108 of a structure, and if that bit is set and a register is non-zero, calls another routine; otherwise it clears offset 116.
- `reorder_bitfields`: Reads a 16-bit word from a structure, performs bitwise masking and shifting to reorder specific bits, and writes the result back to the same location.
- `update_falling_block_position`: Reads a 16-bit value from a structure in a0, extracts a position and a state, and checks several byte-based tables at various offsets to determine if the position should be incremented, decremented, or kept the same.
- `update_cell_structure_properties`: Updates a structure by calling another routine, setting a 16-bit value at offset 268 to 1, and calling frag_move_subi_bra_2.
- `update_structure_cell_properties`: Iterates through a table of cells using a loop, calling another routine for each cell where the lower three bits of the byte at offset 122 are non-zero.
- `increment_and_clamp_structure_counters`: Compares two global variables and, if they are equal, calls another routine to process a table, increments a 16-bit value at offset 294 of a structure, clamps that value to 20 if it exceeds it, increments a 16-bit value at offset 338 of the structure, calls another routine, and then performs three additional calls to another routine using different table addresses before returning.
- `scan_table_entries`: Stores two 16-bit values from registers into global variables, then loops through a table to compare bytes at specific offsets with a value in d5, performing various arithmetic and bitwise operations on d1 and d3 based on the results.
- `update_block_data_and_pointer`: Updates a pointer in a structure by shifting values from a table, then iterates backwards through a list of entries to find a valid byte; if found, it calculates a new 16-bit value using bitwise operations and multiplications and stores it in the target pointer location, otherwise it clears the pointer and sets a status value.
- `modify_byte_in_table`: Checks a byte at an offset in a structure, and if it is non-zero, performs bitwise operations to set bits 0 and 2 of that byte and calls another routine.
- `process_fragment_chain_reactions`: Iterates through a sequence of elements in a structure, checking specific bit flags and type values, and performs recursive updates by calling calculate_dual_offsets, generate_mask_and_offset, update_structure_cell_properties, process_structure_elements, and update_attribute_table_and_refresh.
- `update_attribute_table_and_refresh`: Sets a 16-bit value to 1 at offset 278 of a structure, and if a global variable is negative and matches another global variable, updates that variable and calls another routine.
- `process_structure_loop`: If a value at offset 326 is non-zero, it clears that value, decrements it, sets two fields, calls another routine, and enters a nested loop to update table entries and call another routine.
- `update_nibble_table_2`: Checks a global variable, then enters a nested loop to process two tables by combining nibbles from the source and destination using bit shifts and logical operations, finally updating the destination table and a global variable.
- `update_structure_field_with_loop`: Calls another routine, updates a 16-bit value at offset 250 of a structure in a0 using the result, and enters a loop that repeats this process if specific bits are set in d1.
- `clear_and_calculate_offsets`: Clears a 16-bit word in a global variable, calls another routine, and then performs a conditional branch based on bit 7 of d1.
- `calculate_structure_offsets`: Clears a global variable, calls another routine, and then performs multiple multiplications and additions to calculate values that are stored in several offsets of a structure pointed to by a5.
- `frag_move_subi_bra_2`: Short code fragment that copies the memory at an offset from a0 to d6, then subtracts 3840 from d6, then jumps to another point in the code.
- `compute_complex_offset`: Calculates a value using a byte from a table, a 16-bit value from a structure, and several arithmetic operations, then calls another routine and stores the result and various constants into a structure pointed to by a5.
- `set_structure_parameters`: Calls another routine, checks a value at offset 262 of a structure, and if non-zero, populates a structure pointed to by a5 with several calculated longwords and word values.
- `calculate_dual_offsets`: Performs two separate sequences of calculations involving table lookups, bit shifts, and multiplications to derive values, then calls another routine twice to store these values and associated constants into a structure pointed to by a5.
- `generate_mask_and_offset`: Calculates a value using table lookups and arithmetic, generates a bitmask using a rotation, and then calls another routine to store the resulting address and mask into a structure pointed to by a5.
- `frag_move_clr_dbra_rts_2`: Short code fragment that copies 119 to d0, then copies 3 to an indexed entry from a0, then clears an indexed entry from a0, then loops back while counting down d0, then returns.
- `update_sprite_attributes`: Calculates sprite position and attribute data based on a global structure and a table, then writes these values to a sprite attribute structure pointed to by a5.
- `fetch_and_store_attributes`: Loads a byte from a table using an index from a structure in a0, calls another routine with d0 set to 10, then loads a second byte from the same table using a different offset, writes it to a global variable, and calls another routine.
- `fetch_multiple_attributes`: Uses a word from a structure in a0 as an index into a table to fetch four separate bytes at offsets 0, 3, 6, and 9, calling another routine after each fetch with d0 set to values 5, 6, 7, and 8 respectively.
- `loop_and_update_attributes`: Checks if the byte at a1 is 255 and returns if so; otherwise, it calculates values using d7, fetches a byte from a1, calls another routine, increments d7, and loops if d7 is less than 192.
- `frag_bsr_rts_2`: Short code fragment that calls another routine (2 times in a row), then returns.
- `update_offset_and_index`: Fetches a value from a table using an offset from a structure, performs bitwise operations and subtractions to derive a new index, calls two other routines, and updates a 16-bit word and a second 16-bit word in the structure and a global variable.
- `process_structure_elements`: Calculates an index based on a value in a structure and a table, updates two bytes in the structure, and enters a loop that performs byte swaps and shifts on elements within the structure.
- `update_structure_and_loop`: Checks a global variable and two other global variables to decide whether to enter a loop that calls another routine eight times, or enters a second loop that performs calculations, calls another routine, and writes several values to a structure in a5.
- `initialize_data_structures`: Fills a table with incrementing values, finds a maximum byte value in a buffer to calculate an offset, clears a series of memory locations, sets a bit in a hardware register, and resets audio volume registers to zero.
- `update_audio_and_state`: Increments a global byte, calls four routines with varying parameters and offsets, and if a specific condition is met, modifies several hardware registers and a global variable before entering a loop that updates a global byte and checks a table.
- `update_object_state_and_dma`: Loads an object structure from a table, updates its position and velocity using values from a data source, and modifies DMA control registers.
- `update_position_with_bounds`: Updates a position value based on a speed parameter, checks against bounds, and updates related counters and memory locations when the position exceeds or falls below specified limits.
- `frag_move_beq`: Short code fragment that copies the memory at an offset from a4 to d0, then branches if the last result was zero, then copies d0 to the memory at an offset from a4.
- `calculate_offset_increment`: Calculates a value by multiplying a byte from a table by another byte, shifts the result, and adds it to a 16-bit value at an offset in a structure, then updates that structure's offset field.
- `frag_sub_move_lsr_andi_add_rts`: Short code fragment that subtracts d2 from d0, then copies d0 to the memory at an offset from a5, then copies the memory at an offset from a4 to d0, then shifts d0 right by 2, then masks d0 with 60, then adds d0 to the memory at an offset from a4, then returns.
- `frag_moveq_move_beq_cmpi_lsr_bra`: Short code fragment that loads 0 into d0, then copies a location in the code to d0 (2 times in a row), then branches if the last result was zero, then compares d0 with 2, then branches if the last result was zero, then copies the memory at an offset from a4 to d0, then shifts d0 right by 4, then jumps to another point in the code.
- `frag_move_andi_asl_lea_cmp_blt_rts`: Short code fragment that copies the memory at an offset from a4 to d0, then masks d0 with 15, then shifts d0 left by 1, then copies the memory at an offset from a4 to d1, then loads the address of a location in the code into a0, then compares d1 with the memory at a0 (advancing a0), then branches if the comparison was less, then copies an indexed entry from a0 to the memory at an offset from a5, then returns.
- `frag_move_rts`: Short code fragment that copies the memory at an offset from a4 to the memory at an offset from a5, then returns.
- `dispatch_object_action_type`: Reads a 16-bit value from offset 2 of a structure in a4 and uses the lower 4 bits as a command identifier to execute different logic branches.
- `decrement_and_clamp_word`: Subtracts a byte value from a 16-bit word at a specific offset in a structure, clamps the result to a minimum value of 113, and stores the final result.
- `frag_moveq_move_add_cmpi_bmi_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a4 to d0, then adds d0 to the memory at an offset from a4, then copies the memory at an offset from a4 to d0, then compares d0 with 856, then branches if the last result was negative, then copies 856 to the memory at an offset from a4, then copies the memory at an offset from a4 to the memory at an offset from a5, then returns.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `update_position_and_clamp`: Calls another routine, adds a byte from offset 3 of a structure in a4 to offset 19 of the same structure, clamps that value to 64, and then moves a 16-bit word from offset 18 of a5 to offset 8 of a5 before returning.
- `decrement_and_clamp_counter`: Subtracts a masked byte from a value at offset 19 of a structure, clamps the result to zero if it becomes negative, and copies a 16-bit word from offset 18 of the structure to a destination at offset 8 of another structure.
