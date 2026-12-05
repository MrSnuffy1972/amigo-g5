# Game 2282 (star wars - return of the jedi (1988)(domark)[cr qtx][a2]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02282). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (912032 top-level bytes in 40 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 14 of 14 units identical (bytes and relocations), 1784 raw-word lines |
| Functions named and described | pass, 740 of 740 named (0 author symbols), 740 of 740 described (153 by rule, 163 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2067 of 2067 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 13389 of 13389 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 343866 |
| code | 49652 |
| data | 80121 |
| padding | 8313 |
| unused | 430080 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Star Wars - Return of the Jedi (1988)(Domark)[cr QTX][a2].adf:run | 2 | 458 | 12 |
| ex | 2 | 117 | 2 |
| type | 2 | 117 | 2 |
| Star Wars - Return of the Jedi (1988)(Domark)[cr QTX][a2].adf:jedi | 28 | 8949 | 542 |
| Star Wars - Return of the Jedi (1988)(Domark)[cr QTX][a2].adf:add21k | 2 | 26 | 1 |
| Star Wars - Return of the Jedi (1988)(Domark)[cr QTX][a2].adf:wait | 2 | 395 | 13 |
| Star Wars - Return of the Jedi (1988)(Domark)[cr QTX][a2].adf:nofastmem | 9 | 306 | 14 |
| Star Wars - Return of the Jedi (1988)(Domark)[cr QTX][a2].adf:bootblock | 1 | 37 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 37 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1276 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 32 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1612 | 145 |

## Cases handled

- extended reference run ignored: it does not re-execute 5 of the 1513 PCs the canonical run logged (1949 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 16 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 1265 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 32 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 748 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying code at an address (55 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- star wars - return of the jedi (1988)(domark)[cr qtx][a2]/Star Wars - Return of the Jedi (1988)(Domark)[cr QTX][a2].adf: blocks 2-10 (bytes 1024-5632) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.97)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Star Wars - Return of the Jedi (1988)(Domark)[cr QTX][a2].adf:run

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_data_block`: Copies sixteen bytes from a source offset into a destination buffer and then calls another routine.
- `initialize_sprite_data`: Writes sprite-related values to memory locations pointed to by registers, including position, frame counters, and animation indices.
- `update_sprite_data_2`: Reads sprite animation data from a table using an index, updates position and frame counters, then performs conditional operations based on the animation state before jumping to another routine.
- `update_sprite_animation`: Updates sprite animation data including position, state, and frame counters while performing conditional checks on related values.
- `update_sprite_data`: Updates sprite-related data in a structure, including position, state, and animation counters, while performing conditional checks on related values.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_tst_bne_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then jumps to another point in the code.
- `update_structure_fields_2`: Updates multiple fields in a data structure based on values from another structure, clears specific array elements, and sets up pointers and.
- `update_structure_fields`: Updates multiple fields in a data structure based on values from another structure, clears specific array elements, and sets up pointers and counters before branching based on a condition.
- `initialize_structure`: Initializes multiple fields in a data structure, clears specific array elements, and sets up pointers and counters based on values from the structure.
- `initialize_and_process`: Initializes multiple global variables and performs conditional operations based on structure field values before jumping to another routine.

### ex

- `find_max_and_prepare_buffer_2`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_data_block_2`: Copies sixteen bytes of data from a memory location offset from a pointer to a destination address.

### type

- `find_max_and_prepare_buffer_3`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_memory_block`: Copies sixteen bytes of data from a memory location offset from a pointer to a destination address.

### Star Wars - Return of the Jedi (1988)(Domark)[cr QTX][a2].adf:jedi

- `apply_bit_rotated_additions`: Iterates through a nested list of data entries to perform bitwise rotations and additions on values stored in a memory buffer.
- `update_buffer_with_bit_manipulated_values`: Iterates through a list of data entries to perform bitwise rotations and additions to values stored in a memory buffer.
- `decrement_and_return`: Decrements a register value in a loop until it reaches zero.
- `copy_longwords_then_zero_fill`: Copies 32-bit values from a source region into a destination region until the destination reaches a limit, zero-fills the remainder, saves the register values into fixed globals and returns the stacked value.
- `execute_complex_logic`: A large routine that performs multiple operations including setting global variables, busy-waiting, and executing various subroutines.
- `execute_system_sequence`: Executes a series of system initialization and configuration routines while managing a global state variable through various conditional branches.
- `increment_global_counter_2`: Increments a global variable by one.
- `execute_unnamed_logic`: Performs a series of operations involving setting and checking a global variable.
- `execute_complex_sequence`: Performs a long sequence of operations including setting multiple global variables, busy-waiting on a global, and executing a large memory block copy.
- `call_three_subroutines_2`: Sets a global variable to zero multiple times, sets it to three, and then calls three other routines in sequence.
- `wait_until_global_reaches_four`: Spins until a shared global reaches at least four, then resets it to zero and returns.
- `wait_for_status_bit`: Decrements a value in a loop while waiting for the high bit of a global variable to clear.
- `wait_status_bit_clear`: Waits while the high bit of a status global is set, then returns.
- `initialize_global_state`: Sets a global variable to zero or a specific constant and enters a loop that checks for non-zero values.
- `execute_conditional_loop`: Checks a global variable and either enters a loop that decrements a counter or a loop that increments a counter.
- `increment_and_loop`: Increments a global variable in a loop until it reaches a specific negative threshold.
- `recurse_and_loop`: Recursively calls itself and then enters a loop that executes a sequence of other routines a variable number of times.
- `execute_recursive_string_traversal_2`: Recursively calls itself multiple times before decrementing a counter in a loop that traverses a sequence of calls based on a value starting at eighty.
- `update_global_flag`: Sets a global variable to a specific value and enters a loop that performs conditional checks and subroutine calls.
- `match_table_entry`: Performs a loop that compares values and modifies a global variable through several conditional branches.
- `check_condition_and_return`: Compares register values against constants and returns if a specific condition is met.
- `process_state_loop`: Executes a complex loop that modifies a global variable and calls various subroutines based on its value.
- `decrement_and_validate_global_counter`: Decrements a global variable through a series of conditional checks and branches.
- `process_global_loop_variant`: Executes a complex loop involving conditional branches and modifications to a global variable.
- `process_complex_loop`: Enters a loop that modifies a global variable and performs multiple conditional calls and branches based on that variable's value.
- `process_global_loop`: Enters a complex loop that modifies a global variable and performs multiple conditional calls and branches based on that variable's value.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `advance_counter_table_lookup`: Increments a shared counter and replaces it with a byte from a small table indexed by bits of the counter.
- `iterate_string_from_global`: Adds the character zero to a global variable if it is zero, then iterates through a null-terminated string starting at the address of that global variable.
- `increment_and_iterate_string`: Increments a global byte by the character zero and then iterates through a null-terminated string.
- `iterate_fixed_string`: Iterates through a null-terminated string located at a fixed memory address.
- `iterate_offset_string`: Performs two initial routine calls and then iterates through a null-terminated string at a fixed memory address.
- `dispatch_and_set_constant`: Checks a global variable for specific byte values to determine which routine to call, then sets a global variable to all ones.
- `set_global_minus_one_2`: Checks a byte for a specific value and then sets a global variable to all ones.
- `execute_recursive_string_traversal`: Calls itself twice before traversing a null-terminated string and calling itself for every non-zero byte encountered.
- `spin_on_non_zero`: Enters an infinite loop if a global variable is not zero.
- `spin_forever_after_wait`: Waits until a shared flag reads zero and then spins in an endless loop without returning.
- `call_with_saved_global_value`: Writes its input into a shared global and makes two calls, keeping the global's value from after the first call and restoring it at the end.
- `copy_memory_block_2`: Copies a block of data from a source pointer to a destination pointer using a loop.
- `set_global_to_max`: Sets a global variable to a specific maximum value.
- `call_sequence_with_branch`: Performs a conditional branch if a global variable matches a tab character, followed by a sequence of eleven routine calls.
- `make_eleven_calls`: Makes eleven calls to other routines in sequence and returns.
- `make_seven_calls`: Makes seven calls to other routines in sequence and returns.
- `make_long_call_sequence`: Makes a long fixed sequence of calls to other routines and then returns.
- `copy_block_after_ten_calls`: Makes ten calls, then copies a 32000-byte block of memory from one buffer to another in 4000 double-longword steps.
- `save_global_around_two_calls`: Makes one call, saves a shared global, makes two calls, then restores the saved global value.
- `iterate_string_pointer`: Iterates through a null-terminated string using a pointer.
- `nop_padding_routine`: This routine is empty and performs no operations.
- `decrement_local_variable`: Decrements a local variable in a loop until it returns to its original value.
- `clear_and_copy_strided_block`: Clears an 8000-longword block of memory, makes one call, then makes a run of calls.
- `clear_block_and_make_calls`: Clears an 8000-longword block of memory, makes one call and then a long series of calls.
- `iterate_null_terminated_string`: Traverses a null-terminated string by checking each byte and calling another routine for every non-zero character encountered.
- `return_nothing`: This routine is empty and performs no operations before returning.
- `copy_self_block_then_calls`: Makes two calls, runs a 10752-longword copy loop whose decompiled source and destination are the same global so that, as shown, it changes nothing, then makes eleven more calls.
- `fill_buffer_pattern`: Fills a memory buffer with a repeating sequence of four longwords.
- `composite_masked_plane_rows`: Combines source and destination over a block of rows: for each pair of bytes the destination becomes the source OR the destination bits selected by a fourth mask plane.
- `poll_until_zero_twice`: Calls a routine repeatedly until it returns zero, then repeats that polling once more before returning.
- `execute_iterative_calls`: Calls another routine repeatedly until it returns a non-zero value, then repeats the process once more.
- `copy_four_buffer_longwords`: Copies a run of longwords into four buffers spaced 10752 bytes apart.
- `deinterleave_four_planes`: Splits each group of four source bytes across four destination buffers spaced 10752 bytes apart.
- `copy_planes_between_strides`: Makes two calls, then copies 192 rows of ten-longword groups across four planes, reading them 8000 bytes apart and writing them 10752 bytes apart.
- `blit_planar_tile_data`: Iterates through a lookup table to copy longword groups from a source buffer into four separate plane offsets within a destination buffer.
- `copy_tiles_to_buffers`: Iterates through a lookup table to copy sixteen-longword groups from a source buffer into four plane offsets within a destination buffer.
- `copy_tiles_from_fixed_table`: Uses one fixed lookup table, then for each nonzero entry copies a sixteen-longword group from a source buffer across four plane offsets.
- `clear_rows_of_longwords`: Zeroes 192 rows of 56 longwords each, advancing a buffer pointer continuously through memory.
- `execute_iterative_calls_2`: Makes two calls, then repeatedly calls another routine until it returns zero, repeating this entire process twice.
- `swap_plane_bytes_via_table`: Exchanges bytes between two regions across four planes, passing each byte through a small lookup table before it is stored.
- `copy_planar_block_rows`: Copies 108 rows of 24 bytes in each of four planes from a fixed source to a destination, reading the planes 8000 bytes apart and writing them 10752 bytes apart.
- `build_bit_reverse_table`: Fills a 256-byte table so that each entry holds the bit-reversed value of its index.
- `dispatch_table_actions`: Updates a global variable from a table, clears specific bits in a memory range, and then executes routines from a jump table based on values read from a buffer.
- `dispatch_five_table_actions`: For each of five bytes from a table selected by a shared index, calls the routine in a jump table that matches the byte's high bits, skipping bytes whose low nibble is zero.
- `process_bit_flags`: Processes bits from a register through a loop that decrements a counter and shifts the register value right by one bit each iteration.
- `initialize_graphics_data_2`: Sets up multiple memory locations with specific 16-bit and 32-bit values, then calls another routine multiple times with different parameters.
- `initialize_graphics_data`: Sets up multiple memory locations with specific 16-bit and 32-bit values, then calls another routine multiple times with different parameters before setting a final value.
- `configure_rendering_params_2`: Writes several 16-bit and 32-bit values to memory locations, then performs a series of operations involving register modifications and calls.
- `configure_rendering_params`: Writes several 16-bit and 32-bit values to memory locations, then performs a series of operations involving register modifications and calls to another routine with varying parameters.
- `frag_move_bra`: Short code fragment that copies d5 to the memory at an offset from a0, then copies d3 to the memory at an offset from a0, then copies d4 to the memory at an offset from a0, then jumps to another point in the code.
- `copy_memory_block_2_2`: Copies memory data between two locations using a helper routine, with the source and destination addresses calculated from fixed offsets and global variables.
- `handle_bit_operations`: Processes bits from a register through a loop that decrements a counter and shifts the register value right by one bit each iteration, similar to R1 but with different initial values.
- `update_and_copy_data`: Updates global state variables based on bit manipulation of a counter, then performs multiple memory copy operations with different parameters using a helper routine.
- `frag_beq_addi_rts`: Short code fragment that branches if the last result was zero, then adds 1 to the memory at an offset from a0, then returns.
- `frag_btst_beq_move_bra`: Short code fragment that tests bit 7 of d1, then branches if the last result was zero, then copies 72 to d4, then copies 3 to d5, then jumps to another point in the code.
- `validate_and_process_input`: Compares a register value against memory content, adjusts registers based on comparison results, then performs bit processing and calls another routine multiple times with varying parameters.
- `setup_rendering_context`: Saves and restores a register value while calling another routine multiple times with different parameters, including specific memory addresses and register values.
- `frag_tst_beq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `store_status_word`: Stores a specific word value at offset 22 of the structure in a0, then branches unconditionally to another location.
- `frag_move_bra_2`: Short code fragment that copies 36938 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_lea_btst_beq_move_bra`: Short code fragment that loads the address of a fixed memory address into a0, then tests bit 7 of d1, then branches if the last result was zero, then copies 24 to d4, then jumps to another point in the code.
- `frag_move_tst_bmi_bra`: Short code fragment that copies 65528 to d4, then tests d3, then branches if the last result was negative, then copies 71 to the memory at an offset from a0, then copies 0 to the memory at an offset from a0, then copies 0 to a fixed memory address, then jumps to another point in the code.
- `frag_tst_bne_move_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies 39 to the memory at an offset from a0, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `update_character_position`: Calculates a new position based on input and compares it against limits, then stores the result in memory and calls another routine with updated parameters.
- `frag_tst_beq_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `handle_special_event`: Checks for specific conditions based on input and memory state, then calls another routine multiple times with different parameters and register values before branching to another location.
- `frag_tst_beq_rts_3`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `process_data_block`: Reads a 16-bit value from a global variable, checks conditions, and copies data from a table to a memory block while updating specific offsets.
- `frag_tst_beq_rts_4`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `process_render_data`: Processes rendering data by storing word values at specific memory offsets and then copying data from a table until a condition is met.
- `execute_state_machine_opcode`: Reads a byte from an offset determined by a global state variable and updates that variable based on the byte's high nibble.
- `process_state_opcode_machine`: Updates a global state variable by reading a byte from an offset determined by the current state and evaluating its high nibble as an opcode.
- `update_state_via_opcode`: Updates a global state variable by reading a byte from an offset determined by the current state and evaluating its high nibble as an opcode.
- `handle_input_and_records`: Processes an input value to either update a global variable via a table lookup or scan a table to copy eighteen words from a fixed source to a found entry.
- `dispatch_input_actions`: Handles different input values by updating global variables, modifying memory, and copying word blocks from a fixed source.
- `manage_state_and_records`: Updates a global variable and performs conditional logic to either modify a global variable or scan a table to copy eighteen words from a fixed source to a found entry.
- `update_state_and_copy_2`: Updates a global variable based on input and copies a sequence of words from a fixed source to a destination found via a table search.
- `set_global_flag_to_one`: Sets a global variable to one.
- `set_global_flag`: Sets a global variable to one.
- `call_adjust_state_then_call`: Makes one call, adds sixty-four to a shared state, sets the state to three and makes a second call.
- `call_add_offset_then_call`: Makes one call, adds 192 to a global variable, sets that variable to two, and makes a second call.
- `find_and_fill_record`: Scans a table for the first entry with a clear low flag bit and copies eighteen words from a fixed source to that entry.
- `nop_noop_sequence`: This routine is empty and performs no functional operations.
- `set_state_one_checked`: Sets a shared state to one, then runs a conditional that cannot succeed in the decompiled logic, so the state stays at one.
- `reset_state_to_two`: If a shared state is zero it makes one call, then sets the state to two.
- `set_state_one_after_call`: If a shared state is nonzero it sets it to one and to 256 and makes one call, then sets the state to one.
- `load_state_from_table_entry`: Loads a shared state from a table entry selected by the current state value, with the index scaled by four.
- `copy_global_to_free_record`: Scans a table of nineteen-word records for the first record with a clear low flag bit and copies a global variable into it.
- `initialize_and_fill_record_3`: Sets a global variable to zero, performs several operations, and then copies eighteen words from a fixed source to the first available record in a table.
- `initialize_and_fill_record`: Clears a block of memory, performs several operations that modify a global variable, and if a specific value is met, copies eighteen words from a fixed location into the first available record in a table.
- `return_immediately`: An empty routine that performs no operations and returns.
- `update_table_index`: Modifies a global variable through bitwise operations and uses it to fetch a new value from a table.
- `cycle_table_index_2`: Modifies a global variable using a bitwise operation and updates it with a value from a table.
- `cycle_table_index`: Increments a global variable within a specific range and updates it with a value from a table.
- `cycle_table_index_and_recurse`: Increments a global variable within a three-step cycle and updates it with a value from a table.
- `cycle_three_entries`: Increments a global variable within a three-entry cycle and loads a value from a table based on that index.
- `cycle_three_entries_always`: Steps a three-entry cycle, loads the selected entry and makes one call.
- `find_and_fill_free_record`: Iterates through a table to find the first entry where the low bit of the first word is clear, then copies eighteen words from a fixed memory location into that entry.
- `copy_data_to_free_record`: Scans a table for the first record with a clear low flag bit and copies eighteen words from a fixed memory location into it.
- `copy_fixed_data_to_free_record`: Scans a table of nineteen-word records for the first record with a clear low flag bit and copies data from a fixed memory location into it.
- `process_and_fill_record`: Performs several operations on a global variable and, if a specific value is met, copies eighteen words from a fixed source to the first available record in a table.
- `cycle_and_fill_record`: Checks a global variable against a range, updates it using a table, and copies eighteen words from a fixed source to the first available record in a table.
- `cycle_and_copy_data_2`: Increments a global variable in a three-entry cycle, loads a value from a table, and copies eighteen words from a fixed memory location into a free record.
- `cycle_and_copy_data`: Increments a global variable in a three-entry cycle, loads a value from a table, and copies eighteen words from a fixed memory location into the first available record in a table.
- `update_state_and_copy_data`: Increments a state variable within a three-entry cycle, fetches a value from a table, and copies data from a fixed memory location into the first free record found in a table.
- `initialize_free_record`: Locates the first available entry in a table by searching for a record with a cleared low bit and a non-negative sentinel.
- `execute_fill_sequence`: Performs a series of operations on a global variable and then copies eighteen words from a fixed source to the first available record in a table.
- `initialize_and_fill_record_2`: Performs several operations that modify a global variable and, if a specific value is met, copies eighteen words from a fixed memory location into a free record.
- `copy_input_to_record_2`: Sets a global variable to a sequence of values, calls another routine, and then copies eighteen words from a fixed memory location into a free record.
- `copy_input_to_record`: Copies a value from a register into a global variable and then calls another routine.
- `copy_input_to_free_record`: Copies a value from a register into a global variable, calls another routine, and then copies data from a fixed memory location into the first free record found in a table.
- `toggle_global_and_copy`: Toggles a global variable between zero and one, updates several other global variables, and performs a memory copy from a table to a destination pointed to by a pointer.
- `update_state_and_copy`: Toggles a global variable between zero and one and performs several updates to other global variables before calling another routine.
- `copy_record_from_table`: Finds the first available record in a table by checking a flag bit and then copies eighteen words from a source table into that record.
- `dispatch_state_actions`: Updates a global variable and conditionally calls other routines or writes values to two specific memory locations based on that variable's value.
- `call_when_input_is_three`: Checks if the input value in a register is equal to three and calls another routine if it is.
- `branch_on_state_2`: Checks a global variable and sets it to various specific values before making multiple conditional calls.
- `branch_on_state`: Checks a global variable and a register to set a global variable to various values before calling other routines.
- `set_global_and_call`: Sets a global variable to a specific value and calls another routine, then conditionally resets that variable to zero and calls another routine.
- `branch_on_registers`: Checks the values of two input registers and sets a global variable to one of several specific values before conditionally calling another routine.
- `set_negative_global_and_call`: Sets a global variable to a negative value and calls another routine, then conditionally resets that variable to zero and calls another routine.
- `conditional_set_global_and_call`: Checks a register and either sets a global variable to a negative value or sets it to a positive value and performs a conditional second call.
- `set_forty_then_wrap_call`: Sets a global variable to forty and makes a call, then resets the variable to zero and makes a second call if the value exceeds four.
- `call_add_packed_bcd_and_dispatch`: Calls a routine that adds a packed decimal value to a global variable and then dispatches several calls.
- `forward_single_call`: A two-instruction wrapper that makes one call to another unnamed routine and then returns.
- `execute_empty_call`: This routine is empty and performs no operations before returning to its caller.
- `call_dispatch_routine`: This routine acts as a wrapper that calls another routine and then returns.
- `call_packed_bcd_addition_routine`: This routine acts as a wrapper that calls a procedure to add a packed BCD value to a global variable and then executes a dispatch sequence.
- `store_global_and_call_twice`: Stores a fixed constant into a global variable and then calls an unnamed routine twice before returning.
- `frag_move_bra_3`: Short code fragment that copies 1090 to a fixed memory address, then copies 1280 to d0, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies 1092 to a fixed memory address, then copies 512 to d0, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies 1094 to a fixed memory address, then copies 256 to d0, then jumps to another point in the code.
- `invoke_two_subroutines`: Calls two unnamed routines in sequence and returns.
- `frag_subi_bpl_bra`: Short code fragment that subtracts 1 from the memory at an offset from a0, then branches if the last result was not negative, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `set_and_or_bits`: Sets bits in a memory location and performs bitwise OR operations with immediate values, but does not return as it flows into the next routine.
- `frag_tst_beq_move_bsr_movea_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies a0 to the stack, then copies 1 to d0, then calls add_packed_bcd_and_dispatch, then copies the top of the stack to a0, then returns.
- `call_three_subroutines`: Calls three unnamed routines in sequence and then returns.
- `step_counter_and_copy_bitplanes`: Increments a global counter up to a fixed limit, then copies 16-row blocks of source data into four bitplanes spaced a full screen apart.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (subi.b) and then falls through into the code that follows, with no return of its own.
- `draw_tile_rows_across_planes`: Copies sixteen tile rows from fixed graphics data into each listed buffer position across four planes spaced 8000 bytes apart, filling the remaining positions with a second tile.
- `increment_global_counter`: Adds one to a global variable and returns.
- `add_bcd_and_dispatch`: Adds three to a global value using packed decimal adjustment, then calls unnamed routines six times in total.
- `call_six_subroutines`: Calls six unnamed routines in sequence and then returns.
- `call_six_subroutines_2`: Executes six calls to another routine in sequence.
- `call_five_subroutines`: Calls five unnamed routines in sequence and then returns.
- `call_four_subroutines`: Calls four unnamed routines in sequence and then returns.
- `call_three_subroutines_3`: Executes three calls to another routine in sequence.
- `call_two_subroutines`: Calls two unnamed routines in sequence and then returns.
- `forward_single_call_2`: A short wrapper that makes one call to another unnamed routine and then returns.
- `add_packed_bcd_and_dispatch`: Adds a three-byte packed decimal value into a global variable with carry handling, then calls unnamed routines seven times.
- `execute_six_sequential_calls`: Performs six consecutive calls to the same subroutine.
- `execute_sequential_calls_3`: Performs six consecutive calls to another routine.
- `execute_sequential_calls_2`: Performs five consecutive calls to other routines.
- `execute_sequential_calls`: Executes four consecutive calls to other routines.
- `call_subroutines_sequentially`: Executes three consecutive calls to other routines.
- `copy_row_block_wrapper`: This routine acts as a wrapper that invokes two subroutines to copy twelve rows of four-bitplane words from a source offset to a destination pointer.
- `call_row_copy_routine`: This routine serves as a wrapper that calls a procedure to copy twelve rows of four-bitplane words from a source offset to a destination pointer.
- `repeat_paired_calls_loop`: After a guard comparison, repeatedly calls an unnamed routine twice per pass until a global value test fails.
- `repeat_paired_calls_loop_2`: Repeatedly calls an unnamed routine twice per pass, looping while a global value test holds.
- `copy_rows_from_offset_source`: Copies twelve rows of four bitplane words from a source block selected by the input offset into the destination pointer, stepping forty bytes per row.
- `frag_move_btst_beq_add_bra`: Short code fragment that copies the memory at an offset from a0 to d1, then tests bit 0 of d0, then branches if the last result was zero, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_btst_beq_sub_bra`: Short code fragment that tests bit 1 of d0, then branches if the last result was zero, then subtracts the memory at an offset from a1 from d1, then jumps to another point in the code.
- `validate_y_coordinate`: Checks if a Y coordinate value from a global variable is within valid range, adjusts it when necessary, and updates the global variable with the validated value.
- `frag_sub_cmp_bge_move_bra`: Short code fragment that subtracts the memory at an offset from a1 from d1, then compares d1 with a fixed memory address, then branches if the comparison was greater or equal, then copies a fixed memory address to d1, then compares d1 with the memory at an offset from a1, then branches if the comparison was greater or equal, then copies the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_cmp_ble_move_sub_add_rts`: Short code fragment that compares d1 with the memory at an offset from a1, then branches if the comparison was less or equal, then copies the memory at an offset from a1 to d1, then copies d1 to the memory at an offset from a0, then subtracts a fixed memory address from d1, then adds d1 to the memory at an offset from a0, then returns.
- `frag_move_cmp_bge_bra`: Short code fragment that copies the memory at an offset from a0 to d1, then compares d1 with the memory at an offset from a1, then branches if the comparison was greater or equal, then copies the memory at an offset from a1 to d1, then copies a fixed memory address to the memory at an offset from a0, then jumps to another point in the code.
- `frag_cmp_ble_move_rts`: Short code fragment that compares d1 with the memory at an offset from a1, then branches if the comparison was less or equal, then copies the memory at an offset from a1 to d1, then copies a fixed memory address to the memory at an offset from a0, then copies d1 to the memory at an offset from a0, then returns.
- `frag_move_btst_beq_tst_bmi_sub_bra`: Short code fragment that copies the memory at an offset from a0 to d2, then tests bit 2 of d0, then branches if the last result was zero, then tests d2, then branches if the last result was negative, then copies 0 to d2, then subtracts the memory at an offset from a1 from d2, then jumps to another point in the code.
- `frag_btst_beq_tst_bpl_move_add_bra`: Short code fragment that tests bit 3 of d0, then branches if the last result was zero, then tests d2, then branches if the last result was not negative, then copies 0 to d2, then adds the memory at an offset from a1 to d2, then jumps to another point in the code.
- `frag_tst_beq_bpl_add_bmi_moveq_bra`: Short code fragment that tests d2, then branches if the last result was zero, then branches if the last result was not negative, then adds the memory at an offset from a1 to d2, then branches if the last result was negative, then loads 0 into d2, then jumps to another point in the code.
- `frag_sub_bpl_moveq_cmp_bge_move_bra`: Short code fragment that subtracts the memory at an offset from a1 from d2, then branches if the last result was not negative, then loads 0 into d2, then compares d2 with the memory at an offset from a1, then branches if the comparison was greater or equal, then copies the memory at an offset from a1 to d2, then jumps to another point in the code.
- `update_and_compare_coordinates`: Compares a word value at offset 10 of the structure in a1 with d2, updates d2 to the smaller value if necessary, stores the updated value into a global variable at offset 32 of the structure in a0, then adds another word from the structure in a0 to d2 and compares it with a word at offset 22 of the structure in a1.
- `frag_cmp_ble_move_clr_rts`: Short code fragment that compares d2 with the memory at an offset from a1, then branches if the comparison was less or equal, then copies the memory at an offset from a1 to d2, then clears the memory at an offset from a0, then copies d2 to the memory at an offset from a0, then returns.
- `check_and_set_globals`: Loads word values from specific offsets in memory into registers, compares a register with 16, branches to another routine if not equal, otherwise continues execution and sets global variables based on bit tests.
- `frag_btst_beq_move_bra_2`: Short code fragment that tests bit 3 of d0, then branches if the last result was zero, then copies 500 to a fixed memory address, then copies 4 to d2, then jumps to another point in the code.
- `check_and_set_global_2`: Tests bit 2 of a register and branches to another location if the bit is clear, otherwise sets a global variable to 500 and continues execut.
- `frag_btst_beq_move_bra_3`: Short code fragment that tests bit 2 of d0, then branches if the last result was zero, then copies 500 to a fixed memory address, then copies 65532 to d2, then jumps to another point in the code.
- `frag_btst_beq_move_bra_4`: Short code fragment that tests bit 3 of d0, then branches if the last result was zero, then copies 500 to a fixed memory address, then copies 4 to d2, then jumps to another point in the code.
- `compare_and_branch_3`: Compares a register with the value 208 and branches to another location if they are not equal, otherwise calls another routine and sets a register to zero.
- `frag_btst_beq_move_bra_5`: Short code fragment that tests bit 2 of d0, then branches if the last result was zero, then copies 500 to a fixed memory address, then copies 65532 to d2, then jumps to another point in the code.
- `frag_btst_beq_move_bra_6`: Short code fragment that tests bit 2 of d0, then branches if the last result was zero, then copies 500 to a fixed memory address, then copies 65532 to d2, then jumps to another point in the code.
- `frag_btst_beq_move_add_rts`: Short code fragment that tests bit 3 of d0, then branches if the last result was zero, then copies 500 to a fixed memory address, then copies 4 to d2, then copies d2 to a fixed memory address, then branches if the last result was zero, then copies 0 to a fixed memory address, then adds d2 to the memory at an offset from a0, then returns.
- `frag_move_bra_6`: Short code fragment that copies 1 to a fixed memory address, then copies 16 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_7`: Short code fragment that copies 3 to a fixed memory address, then copies 112 to a fixed memory address, then jumps to another point in the code.
- `frag_move_tst_bne_bra`: Short code fragment that copies 5 to a fixed memory address, then copies 208 to a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then copies 1 to a fixed memory address (2 times in a row), then jumps to another point in the code.
- `initialize_and_copy_memory`: Clears a global variable at offset 46, sets another global variable to 1, clears bit 5 of a word at the address in a0, saves the value of a0 onto the stack, calls write_enables_after_call with d0 set to 3, calls save_global_around_two_calls, copies memory from offset 152 of the data segment to a0 using fill_first_free_record, and repeats this process for another memory region.
- `frag_movea_adda_move_bra`: Short code fragment that copies a fixed memory address to a1, then adds 4164 to a1, then copies 1 to d3, then jumps to another point in the code.
- `frag_movea_adda_move_bra_2`: Short code fragment that copies a fixed memory address to a1, then adds 4176 to a1, then copies 2 to d3, then jumps to another point in the code.
- `toggle_bits_and_update_counter`: Loads a global variable into a1, adds 4192 to it, loads 1 into d3, decrements a global variable at offset 40 and branches to offset 5bd8 if the result is positive.
- `adjust_values_with_limits`: Decrements a word value at offset 10 of the structure in a0 by 3, loads that value into d0, compares it with 64, and branches to offset 5bfa if it's greater or equal.
- `increment_and_update_coordinates`: Increments a word value at offset 10 of the structure in a0 by 4, loads a global variable into d0, increments it, compares it with 24, and branches to offset 5c2e if it's less or equal.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `update_and_check_coordinates`: Loads a word value at offset 26 of the structure in a0 into d0, increments it, performs bitwise AND with 3, stores the result back at offset 26 of that structure, shifts the result left by 2 bits, loads a long value from offset 268 of the data segment using the shifted result as an index, and stores it at offset 34 of the structure in a0.
- `update_game_state`: Reads a word value from a global variable at offset 26, increments it if not zero, compares it to four, and if less stores specific values into multiple global variables.
- `frag_move_subq_asl_lea_rts`: Short code fragment that copies d0 to the memory at an offset from a0, then subtracts 1 from d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a1, then copies an indexed entry from a1 to the memory at an offset from a0, then returns.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bsr_move_cmpi_bne_bra`: Short code fragment that calls another routine, then copies a fixed memory address to d0, then compares d0 with 2, then branches if the last result was not zero, then copies 10 to d0, then jumps to another point in the code.
- `update_and_compare_coordinates_3`: Loads a word value from a global memory location, tests a word value at offset 92 of the structure in a0 and branches to another location if that value is zero, then performs several operations including loading indexed values and calling routines before branching unconditionally.
- `frag_move_asl_lea_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a1, then copies an indexed entry from a1 to the memory at an offset from a0, then returns.
- `frag_addi_move_lsr_andi_asl_lea_bra`: Short code fragment that adds 1 to the memory at an offset from a0, then copies the memory at an offset from a0 to d0, then shifts d0 right by 1, then masks d0 with 1, then shifts d0 left by 2, then loads the address of a fixed memory address into a1, then copies an indexed entry from a1 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_subi_bne_bsr_tst_bpl_rts`: Short code fragment that subtracts 1 from the memory at an offset from a0, then branches if the last result was not zero, then calls initialize_and_fill_record, then tests a fixed memory address, then branches if the last result was not negative, then returns.
- `frag_move_cmpi_bne_ori_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then compares d0 with 20, then branches if the last result was not zero, then merges 2 into the memory at a0, then returns.
- `frag_cmpi_bne_move_rts`: Short code fragment that compares d0 with 19, then branches if the last result was not zero, then copies 0 to a fixed memory address, then returns.
- `update_counter_and_flags`: Increments a byte value at offset 36 of the structure in a0, shifts it right by one bit, masks the result with 1, tests bit 0 of d0, and adds 2 to the shifted value if the bit is clear.
- `load_and_process`: Loads values from specific offsets of structures into registers, performs arithmetic operations on those values, then calls another routine and returns based on the result of that call.
- `frag_move_andi_beq_cmpi_bra`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 48, then branches if the last result was zero, then copies a fixed memory address to d0, then branches if the last result was zero, then compares d0 with 1, then branches if the last result was zero, then compares d0 with 2, then branches if the last result was zero, then jumps to another point in the code.
- `adjust_and_check_codes`: Reads a word value from a global variable at offset 424, adds hexadecimal 10 to it, masks the result with hexadecimal 30, and branches to different locations based on the outcome.
- `frag_moveq_move_bsr_bra`: Short code fragment that loads 0 into d0, then copies 65472 to d1, then calls another routine, then copies 0 to d2, then calls another routine, then jumps to another point in the code.
- `frag_moveq_move_bsr_bra_2`: Short code fragment that loads 0 into d0, then copies 0 to d1, then calls another routine, then copies 40 to d2, then calls another routine, then jumps to another point in the code.
- `frag_moveq_move_bsr_bra_3`: Short code fragment that loads 0 into d0, then copies 64 to d1, then calls another routine, then copies 0 to d2, then calls another routine, then jumps to another point in the code.
- `frag_moveq_move_bsr_bra_4`: Short code fragment that loads 0 into d0, then copies 0 to d1, then calls another routine, then copies 65496 to d2, then calls another routine, then jumps to another point in the code.
- `update_counter_and_check_bounds`: Increments a counter at offset 36 of a structure, tests if it equals zero, and if so, checks position bounds and updates another value accordingly.
- `update_position_and_check_bounds`: Updates a position value and checks if it exceeds certain bounds, decrementing a global counter when conditions are met.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_cmpi_bge_bsr_subi_rts`: Short code fragment that compares d0 with 65400, then branches if the comparison was greater or equal, then calls another routine, then subtracts 1 from a fixed memory address, then returns.
- `initialize_and_branch_2`: Initializes three data registers with the same value, calls another routine, and based on conditions involving a global variable and memory comparisons, either branches to a specific location or continues execution with further memory operations before returning.
- `frag_bsr_tst_beq_bra`: Short code fragment that calls another routine, then tests d7, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `calculate_and_compare_distances`: Loads word values from specific offsets, performs arithmetic operations including subtraction and negation, compares results with constants, and calls routines based on comparison outcomes while updating values in a structure.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_cmp_bge_move_bsr_movea_bra`: Short code fragment that compares d0 with a fixed memory address, then branches if the comparison was greater or equal, then copies a0 to the stack, then calls another routine, then copies the top of the stack to a0, then jumps to another point in the code.
- `initialize_and_copy_data`: Initializes three word registers with specific values, calls another routine, compares a memory address in a1 with zero, and branches to another location if the address is not zero.
- `frag_move_cmpi_bcs_bne_tst_addi_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then compares d0 with 9, then branches if the carry flag is set, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was not zero, then adds 2 to the memory at an offset from a0, then adds 1 to the memory at an offset from a0, then returns.
- `update_position_data`: Increments a counter in a structure, uses the incremented value as an index to load several values from different tables, updates multiple fields in the structure with these loaded values, and increments another field by four.
- `frag_move_cmp_bge_bset_bclr_bra`: Short code fragment that copies a fixed memory address to d1, then compares d1 with the memory at an offset from a0, then branches if the comparison was greater or equal, then sets bit 0 of d0, then clears bit 1 of d0, then jumps to another point in the code.
- `frag_bset_bclr_rts`: Short code fragment that sets bit 1 of d0, then clears bit 0 of d0, then clears bit 7 of d0, then returns.
- `frag_add_sub_bne_rts`: Short code fragment that adds a fixed memory address to d1, then subtracts the memory at an offset from a0 from d1, then branches if the last result was not zero, then returns.
- `frag_bpl_tst_beq_bset_bra`: Short code fragment that branches if the last result was not negative, then tests a fixed memory address, then branches if the last result was zero, then sets bit 1 of d0, then jumps to another point in the code.
- `frag_bset_rts`: Short code fragment that sets bit 0 of d0, then returns.
- `frag_tst_beq_add_sub_bpl_bset_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then tests the memory at an offset from a0, then branches if the last result was zero, then adds a fixed memory address to d2, then subtracts the memory at an offset from a0 from d2, then branches if the last result was not negative, then sets bit 2 of d0, then jumps to another point in the code.
- `frag_bset_rts_2`: Short code fragment that sets bit 3 of d0, then returns.
- `frag_move_btst_bne_rts`: Short code fragment that copies a fixed memory address to d2, then tests bit 7 of d2, then branches if the last result was not zero, then returns.
- `frag_subi_bmi_rts`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was negative, then returns.
- `validate_and_flag`: Performs several arithmetic operations on values from memory and a structure, compares results with thresholds, and sets bit 7 of a register if all conditions are met.
- `frag_move_andi_beq_subi_btst_bne_bra`: Short code fragment that copies the memory at an offset from a0 to d4, then masks d4 with 255, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a0, then tests bit 7 of d0, then branches if the last result was not zero, then copies 0 to the memory at an offset from a0, then jumps to another point in the code.
- `conditional_store_and_return`: Tests if bit 7 of a value is set, and if so, stores a byte from another register into a structure at offset 37, calls another routine with values from registers, and if the called routine returns a non-zero value, stores a longword into another structure at offset 28 and returns one.
- `return_constant`: Returns the constant 0 in d0 to the caller without any other effect.
- `update_and_conditionally_move`: Updates several fields in a structure based on arithmetic operations, uses an index to load a longword from a table, updates a field with that value, decrements another field by two, and if the decremented value is less than -120, calls another routine.
- `update_and_loop`: Updates values at multiple offsets of a structure, compares a value with -5, sets it to -5 if it's less than that, increments another value, and compares it with 7 before branching to another location.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `check_collision_conditions`: Loads a word value from a memory location, tests a bit in that value, and if the bit is clear or if the address comparison fails, it branches to a specific location.
- `frag_lea_bra`: Short code fragment that loads the address of the memory at an offset from a1 into a1, then jumps to another point in the code.
- `tiny_movea_rts_2`: Small routine of 2 instructions that copies 0 to a1, then returns.
- `frag_move_bra_8`: Short code fragment that copies 8 to d0, then jumps to another point in the code.
- `frag_move_bra_9`: Short code fragment that copies 24 to d0, then jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_move_bra_10`: Short code fragment that copies 8 to d0, then jumps to another point in the code.
- `frag_move_bra_11`: Short code fragment that copies 12 to d0, then jumps to another point in the code.
- `frag_bsr_move_bra`: Short code fragment that calls another routine, then copies 0 to d0, then jumps to another point in the code.
- `frag_move_btst_bne_rts_2`: Short code fragment that copies a fixed memory address to d1, then tests bit 7 of d1, then branches if the last result was not zero, then returns.
- `initialize_structure_2`: Sets up a data structure by writing specific word values to various offsets in memory, then calls another routine with a parameter and performs a branch to a different location.
- `frag_move_btst_bne_rts_3`: Short code fragment that copies the memory at a0 to d1, then tests bit 7 of d1, then branches if the last result was not zero, then returns.
- `frag_andi_move_subi_bsr_bra`: Short code fragment that masks the memory at a0 with 65407, then copies d0 to the stack, then subtracts 1 from a fixed memory address, then copies 3 to d0, then calls another routine, then copies the top of the stack to d0, then calls another routine, then jumps to another point in the code.
- `frag_lea_move_bra`: Short code fragment that loads the address of a fixed memory address into a1, then copies 0 to d1, then copies 65535 to d2, then jumps to another point in the code.
- `frag_bsr_lea_move_cmpa_beq_ori_rts`: Short code fragment that calls create_clamped_table_record, then loads the address of a fixed memory address into a1, then copies 0 to d0, then copies d0 to d1, then copies 65535 to d2, then calls tiny_move_rts, then compares a0 with 0, then branches if the last result was zero, then merges 512 into the memory at a0, then returns.
- `compare_and_update_position`: Compares a memory address in a1 with zero and branches to another location if not equal, otherwise calls another routine, then performs arithmetic operations on word values at specific offsets in memory addresses.
- `frag_addi_move_bmi_add_bra`: Short code fragment that adds 4 to the memory at an offset from a0, then copies the memory at an offset from a1 to d0, then branches if the last result was negative, then adds d0 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_subi_move_cmpi_ble_bra`: Short code fragment that subtracts 8 from the memory at an offset from a0, then copies the memory at an offset from a0 to d0, then compares d0 with 65528, then branches if the comparison was less or equal, then copies 65528 to the memory at an offset from a0, then jumps to another point in the code.
- `update_position_and_clamp`: Decrements a word value at an offset in memory by four, then conditionally adds or subtracts values based on comparisons with other memory locations and constants before clamping the result to specific ranges.
- `frag_addi_bra`: Short code fragment that adds 2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_subi_move_cmpi_ble_bra_2`: Short code fragment that subtracts 8 from the memory at an offset from a0, then copies the memory at an offset from a0 to d0, then compares d0 with 4, then branches if the comparison was less or equal, then copies 4 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_subi_bpl_move_rts`: Short code fragment that subtracts 2 from the memory at an offset from a0, then branches if the last result was not negative, then copies 0 to the memory at an offset from a0, then returns.
- `frag_move_btst_bne_rts_4`: Short code fragment that copies a fixed memory address to d0, then tests bit 7 of d0, then branches if the last result was not zero, then returns.
- `frag_bsr_lea_move_andi_bra`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a0, then copies 0 to a fixed memory address, then masks the memory at a0 with 65407, then copies 0 to a fixed memory address, then copies 15036 to the memory at an offset from a0, then copies 16 to the memory at an offset from a0, then copies 20 to d0, then jumps to another point in the code.
- `process_and_loop`: Processes pairs of word values from memory, stores them in another location, calls a memory copying routine, and continues looping with an incrementing counter until it reaches a specific limit.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `decrement_and_calculate`: Decrements a word value at a specific memory offset by one, then performs arithmetic operations including division and bit manipulation before using the result to index into a table and call a routine.
- `frag_move_andi_bne_rts`: Short code fragment that copies d0 to d2, then masks d2 with 15, then branches if the last result was not zero, then returns.
- `frag_move_andi_lsr_asl_lea_movea_jmp`: Short code fragment that copies d0 to d2, then masks d2 with 112, then shifts d2 right by 2, then copies a fixed memory address to d4, then shifts d4 left by 2, then loads the address of a fixed memory address into a2, then copies an indexed entry from a2 to a2 (2 times in a row), then jumps to the address in a2.
- `frag_cmpi_ble_rts`: Short code fragment that compares d3 with 48, then branches if the comparison was less or equal, then returns.
- `validate_and_update_counter_2`: Copies a register value to another register, tests if that value is less than or equal to six, and if so, it branches to a different location.
- `validate_and_execute`: Compares a register value with a constant, checks a global flag, validates an address, calls another routine with parameters, and sets a global variable before returning.
- `frag_cmpi_ble_rts_2`: Short code fragment that compares d3 with 48, then branches if the comparison was less or equal, then returns.
- `test_and_update_flag_2`: Loads a word value from offset 86 in memory into d2, tests bit 7 of d0 and branches to another location if the bit is set, otherwise subtracts 2 from d2 and compares it with 3.
- `frag_btst_bne_subi_cmpi_blt_bgt_move_rt`: Short code fragment that tests bit 7 of d0, then branches if the last result was not zero, then subtracts 2 from d2, then compares d2 with 3, then branches if the comparison was less, then compares d2 with 5, then branches if the comparison was greater, then copies 3 to d7, then returns.
- `frag_cmpi_blt_bgt_move_bra`: Short code fragment that compares d2 with 9, then branches if the comparison was less, then compares d2 with 11, then branches if the comparison was greater, then copies 3 to d7, then jumps to another point in the code.
- `validate_and_execute_2`: Compares d3 against 20 and branches out if not greater.
- `step_grid_and_call_routine`: Advances a cycling index and looks up a value in a four-entry table.
- `align_and_walk_position_grid`: Aligns the input horizontal position down to a multiple of eight and calls an unnamed routine.
- `walk_grid_from_column`: Advances a cycling index and reads a four-entry table, then walks the input x position in steps of sixteen and y in steps of eight, calling an unnamed routine at each stop.
- `walk_grid_positions_xy`: Walks x positions from the input register in steps of sixteen and y positions from a second register in steps of eight, storing each pair in scratch words and calling an unnamed routine at each stop.
- `stub_return_only`: A stub that returns immediately without doing any work.
- `dispatch_matching_table_records`: Scans a table of nineteen-word records from a fixed start.
- `scan_records_by_countdown`: Calls an unnamed routine and then scans the nineteen-word record table for active entries whose index field matches a countdown value passed on the stack.
- `scan_records_for_each_count`: For each value counting down from the input value, scans the nineteen-word record table and calls an unnamed routine for every active entry whose index matches.
- `step_field_and_call`: Saves a 16-bit field of the structure, then ten times calls an unnamed routine and advances the field by sixteen.
- `draw_shifted_masked_sprite`: Clips a sprite's position against the screen edges and draws it into four bitplanes.
- `compute_and_draw_sprite_struct`: Reads a sprite structure, computes its clipped screen position and stores the result back into the structure.
- `draw_sprite_struct_at_position`: Reads a sprite structure's stored clipped position and draws it into four bitplanes at a word-aligned offset.
- `draw_shifted_sprite_unmasked`: Clips a sprite given its position and size in registers, then draws it into four bitplanes with a sub-word bit shift.
- `draw_unmasked_sprite_rows`: Clips a sprite passed in registers and copies its rows into four bitplanes, shifting each word by the sub-word offset.
- `draw_shifted_sprite_skipping_rows`: Skips a number of leading sprite rows taken from a register, then draws the rest into four bitplanes with a sub-word bit shift.
- `draw_masked_sprite_skipping_rows`: Skips a number of leading sprite rows taken from a register, then draws the rest into four bitplanes at a word-aligned offset.
- `draw_shifted_sprite_row_clip`: Checks the visible row range of a sprite and skips the clipped top rows, then draws the visible rows into four bitplanes with a sub-word bit shift and no transparency mask.
- `dispatch_sprite_shift_draw`: Clips a sprite and then selects one of several shifted or aligned drawing loops, based on the sub-word shift and the mask flag.
- `draw_shifted_sprite_rows`: Draws a fixed number of sprite rows into four bitplanes with a sub-word bit shift taken from a register.
- `copy_masked_sprite_rows`: Copies rows of sprite data into four bitplanes without any shift.
- `fill_rectangle_with_plane_colors`: Fills a rectangle in four bitplanes with constant plane values held in registers, combining each word with the mask so only the selected pixels change.
- `draw_byte_aligned_sprite_rows`: Copies byte-aligned sprite data into four bitplanes, using AND and OR masks drawn from the extra mask bytes of the source, and advances two bytes per column.
- `draw_masked_sprite_rows_shifted`: Draws a masked sprite block into four bitplanes without clipping, shifting each source word right by the bit count held in a register.
- `draw_masked_rows_reverse_shift`: Draws a masked sprite block into four bitplanes with a pixel shift computed as sixteen minus the bit count, so the shift runs in the opposite direction to its sibling.
- `copy_sprite_rows_stride`: Copies two columns of sprite words into four bitplanes.
- `copy_sprite_columns_stride`: Copies sprite columns into four bitplanes.
- `fill_rows_from_plane_colors`: Writes constant plane values into a rectangle of four bitplanes, masked by a register value, and clears the fourth plane for each row.
- `draw_masked_sprite_bytes`: Draws masked sprite rows byte by byte into four bitplanes.
- `blit_masked_rows_shift_count`: Draws a masked sprite block into four bitplanes with a sub-word shift set by a register, applying the mask and data words to each plane.
- `blit_masked_rows_reverse_count`: Draws a masked sprite block into four bitplanes with the shift computed as sixteen minus the register value, so it shifts in the opposite direction to its sibling blitter.
- `call_two_then_library_vector`: Calls two unnamed routines and then calls a library function through a vector loaded from a global base pointer at offset minus 36.
- `call_via_offset_pointer`: Calls a routine using a function pointer stored at an offset from a global variable.
- `call_six_then_library_vector`: Calls six unnamed routines and then calls a library function through a vector loaded from a global base pointer at offset minus 36.
- `decode_marker_run_length`: Unpacks a run-length encoded word stream into a destination buffer.
- `call_five_then_library_vector`: Calls five unnamed routines and then calls a library function through a vector loaded from a global base pointer at offset minus 36.
- `call_three_then_library_vector`: Calls three unnamed routines and then calls a library function through a vector loaded from a global base pointer at offset minus 36.
- `poll_library_functions`: Repeatedly calls a routine until a condition is met, then executes a function via a pointer stored in a global variable.
- `set_flag_and_decode_runs`: Sets a global value to one, then decodes a run-length encoded word stream into the destination.
- `set_flag_and_decode_runs_2`: Sets a global value to two, then decodes a run-length encoded word stream into the destination.
- `set_flag_and_decode_runs_3`: Sets a global value to three, then decodes a run-length encoded word stream into the destination.
- `decode_runs_after_setup_calls`: Calls three unnamed routines, then decodes a run-length encoded word stream into the destination.
- `fill_then_decode_runs`: Writes a repeated word into the destination for a counted length, then decodes a run-length encoded word stream.
- `write_word_then_decode_runs`: Writes one word into the destination and then decodes a run-length encoded word stream.
- `null_operation_stub`: This routine is empty and performs no actions.
- `init_audio_channels_silent`: Sets all four audio channels to the same sample pointer, a sixteen-word length, a period of 400 and zero volume, then disables the four audio interrupt bits in the interrupt enable register.
- `wait_until_flag_cleared`: Sets a global flag to one, calls an unnamed routine, then busy-waits until the flag reads zero.
- `disable_audio_interrupt_bits`: Writes the interrupt enable register with the four audio interrupt bits set and the enable bit clear, which disables them.
- `disable_audio_interrupts_if_idle`: If a global state value is zero, sets it through a short sequence and disables the four audio interrupt bits.
- `return_from_subroutine`: This is an empty routine that performs no operations before returning.
- `update_audio_state`: updates a global variable multiple times and writes a value to a specific memory location.
- `modify_audio_parameters`: updates a global variable with different values and writes a value to a specific memory location.
- `disable_audio_interrupt_bits_2`: Sets a global state value, writes the interrupt enable register to disable the four audio interrupt bits, then sets the state value again.
- `frag_tst_bne_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns.
- `set_audio_volumes_2`: Initializes several memory locations with values from specific offsets in memory, using bit shifts and writes to hardware registers related to audio volume control.
- `process_state_machine`: Reads a state value, processes it through several conditional checks and memory operations, then jumps to an address calculated from the state.
- `frag_clr_move_bra`: Short code fragment that clears a fixed memory address, then copies 0 to a fixed memory address, then jumps to another point in the code.
- `load_and_branch`: Loads data from memory locations with specific offsets and a1 register values, then conditionally branches based on a bit in a global variable, followed by a final branch to another routine.
- `process_and_update_data`: Sets a byte value to 6 in register d1, calls another routine, loads a long value of a fixed address into register d0, calls another routine, masks register d7 with 63, loads memory addresses with offset 480 and 560 into registers a0 and a1 respectively, calls another routine, loads memory addresses with offset 560 and 640 into registers a0 and a1 respectively, calls another routine, and branches to another location.
- `configure_and_execute`: Sets a byte value to 6 in register d1, calls another routine, loads memory addresses with offset 544 and 624 into registers a0 and a1 respectively, calls another routine, loads memory addresses with offset 624 and 704 into registers a0 and a1 respectively, calls another routine, sets a word value of 1 in register d1, and branches to another location.
- `frag_move_bsr_cmpi_bcs_bra`: Short code fragment that copies 5 to d1, then calls another routine, then compares d7 with 128, then branches if the carry flag is set, then copies 2056 to d0, then copies 63 to a fixed memory address, then jumps to another point in the code.
- `initialize_and_conditionally_process`: Loads a long value of a fixed address into register d0, sets a word value of 32 in memory at offset 2, calls another routine, loads memory addresses with offset 720 and 976 into registers a0 and a1 respectively, calls another routine, shifts register d7 right by one bit and branches to another location if the carry flag is set.
- `setup_and_conditionally_execute`: Sets a byte value to 5 in register d1, calls another routine, shifts register d7 right by one bit and branches to another location if the carry flag is set.
- `frag_move_bsr_cmpi_bcs_bra_2`: Short code fragment that copies 5 to d1, then calls another routine, then compares d7 with 128, then branches if the carry flag is set, then copies an address to d0, then jumps to another point in the code.
- `execute_and_update_state`: Loads a long value of 0 into register d0, calls another routine, loads memory addresses with offset 1488 and 1616 into registers a0 and a1 respectively, calls another routine, loads memory addresses with offset 1616 and 1742 into registers a0 and a1 respectively, calls another routine, shifts register d7 right by one bit and branches to another location if the carry flag is set.
- `initialize_render_data`: Sets up rendering parameters by loading specific values into registers and calling multiple subroutines to configure display buffers and counters, then branches to another routine to continue processing.
- `frag_move_andi_lea_and_beq_movem_bsr_rt`: Short code fragment that copies a fixed memory address to d2, then masks d2 with 15, then loads the address of a fixed memory address into a0, then masks d0 with an indexed entry from a0, then branches if the last result was zero, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `clear_memory_range`: sets several bytes and a word in a memory range to zero or a constant value.
- `frag_move_addq_cmp_bne_clr_subq_rts`: Short code fragment that copies a fixed memory address to d0, then adds 1 to d0, then compares d1 with d0, then branches if the last result was not zero, then clears d0, then subtracts 4 from a7, then copies d0 to a fixed memory address, then adds 4 to a7, then copies a fixed memory address to d7, then returns.
- `frag_clr_bsr_lsr_move_swap`: Short code fragment that clears d6, then calls another routine, then shifts d0 right by 8, then copies 12 to d6, then calls another routine, then swaps the halves of d0, then copies 24 to d6.
- `frag_move_lea_andi_rts`: Short code fragment that copies d0 to d1, then loads the address of a fixed memory address into a0, then masks d1 with 255, then copies an indexed entry from a0 to d1, then copies d1 to an indexed entry from a6, then returns.
- `validate_and_update_counter`: Compares a calculated value with another memory value, and if they match, updates a global byte and increments a counter.
- `validate_and_increment_state`: Validates a condition based on memory values, and if the condition is met, increments a state value and updates a counter.
- `frag_move_bra_12`: Short code fragment that copies 0 to d6, then jumps to another point in the code.
- `frag_move_bra_13`: Short code fragment that copies 12 to d6, then jumps to another point in the code.
- `frag_move_bra_14`: Short code fragment that copies 24 to d6, then jumps to another point in the code.
- `frag_clr_move_bne_rts`: Short code fragment that clears d4, then copies an indexed entry from a0 to d4, then branches if the last result was not zero, then returns.
- `update_structure_and_call`: Performs arithmetic operations including addition, subtraction, bit manipulation, and division to calculate indices for memory access, then stores values at multiple offsets before calling another routine with parameters.
- `frag_addi_move_sub_beq_rts`: Short code fragment that adds 1 to an indexed entry from a6, then copies an indexed entry from a6 to d1, then subtracts an indexed entry from a6 from d1, then branches if the last result was zero, then returns.
- `frag_clr_move_bne_rts_2`: Short code fragment that clears an indexed entry from a6, then clears d1, then copies an indexed entry from a6 to d1, then branches if the last result was not zero, then returns.
- `frag_addi_move_lea_eori_add_rts`: Short code fragment that adds 255 to d1, then copies d1 to an indexed entry from a6, then loads the address of a fixed memory address into a0, then exclusive-ors 15 into d1, then adds an indexed entry from a6 to d1, then copies an indexed entry from a0 to an indexed entry from a6, then returns.
- `store_value_then_call_five`: Stores the input register value into a global variable, then calls five unnamed routines in sequence.
- `setup_exec_memory_or_halt`: Clears a block of low memory up to a global variable, finds the current task and marks it, then opens a system library and allocates memory through it.
- `install_interrupt_server_then_halt`: Calls the operating system to install an interrupt server through the library base, then loops forever.
- `setup_playfield_display_registers`: Sets the display window, data fetch, and bitplane modulo registers, then starts the copper list and writes the playfield control register after a delay loop.
- `setup_copper_plane_pointers`: Writes the high and low words of four bitplane addresses into copper list entries spaced 8000 bytes apart.
- `poll_library_functions_2`: repeatedly polls a library function until ready, then calls two different library functions.
- `poll_library_until_ready`: Calls a library function repeatedly until it returns a non-zero result, storing that result in a global variable.
- `store_input_value_global`: Stores the input register value into a global variable and returns.
- `store_library_result_or_halt`: Calls a library function through a base pointer at offset minus 30 and stores its non-zero result in a global variable.
- `call_library_vector_42`: Library stub: loads a library base from a global variable and calls the library function at offset minus 42 of that base, returning its result to the caller.
- `call_library_vector_48`: Library stub: loads a library base from a global variable and calls the library function at offset minus 48 of that base, returning its result to the caller.
- `call_library_vector_36`: Library stub: loads a library base from a global variable and calls the library function at offset minus 36 of that base, returning its result to the caller.
- `call_fallback_then_halt`: Calls a routine through a global function pointer and then loops forever, so it never returns.
- `cycle_state_and_run_handlers`: Advances a three-state counter global, resets it when it reaches one, calls the stored handler pointer, runs three runtime routines, and sets the state back to one.
- `copy_conditional_block_2`: Checks if a global variable equals a specific value and, if so, calls a routine and copies a fixed number of 3deleted-bit words from a source address to a destination address.
- `handle_four_interrupt_requests`: An RTE exception handler that saves all registers, reads INTREQR and INTENAR from the custom chips, and for each of four interrupt bits (7 through 10) writes the corresponding mask to INTREQ, increments a dedicated global counter, and when that counter reaches 3 resets it to zero, re-enables the interrupt via INTENA, and sets DMACON to a specific value (1, 2, 4, or 8).
- `keyboard_input_process`: Saves all registers to the stack, reads a byte from a hardware register, rotates it right by one bit, inverts the result, masks it to 8 bits, compares it with a constant value, and branches if the comparison is not less than.
- `frag_clr_movem_move_rts`: Short code fragment that clears an indexed entry from a0, then restores saved registers from the stack, then copies 0 to d0, then returns.
- `clear_global_variable`: Writes zero to the same global variable four times and returns.
- `compute_status_flags_global`: Builds status flag bits in a global variable through a chain of comparisons, returning early when the variable is already non-zero.
- `compute_status_flags_global_2`: Builds status flag bits in a global variable through a chain of comparisons, with the same flag steps as its neighbour but without the early return.
- `compute_status_bits_register`: Builds status flag bits in a register from comparisons of a global variable, then stores the result if it is zero.
- `compute_status_bits_partial`: Applies the status flag steps to a global variable when it is zero, then calls one unnamed routine.
- `compute_status_bits_global`: Builds status flag bits in a global variable through a chain of comparisons.
- `compute_status_and_clamp`: Builds status bits from a global value and stores them back.
- `compute_status_from_input_clamp`: Builds status bits from an input value and a global, stores the result, and then steps the global toward zero by ten with clamping at zero.
- `step_status_toward_zero`: Builds status bits from an input value and a global, stores the result in the global, and steps it toward zero by ten twice with clamping at zero.
- `subtract_ten_clamped_global`: Stores the input value less ten into a global variable, clamping at zero, then steps it toward zero by ten again.
- `store_input_minus_ten`: Stores the input value less ten into a global variable, clamping at zero.
- `decode_joystick_direction_bits`: Clears a global variable and then tests its bits to build a direction value, setting the high bit at the end.
- `pack_joystick_bits_to_global`: Packs bits from an input value and the global status byte into a combined direction value and stores it in the global variable.
- `pack_button_state_bits`: Packs one input bit into bit zero of a button state value and sets the high bit when the global variable's high bit is clear.
- `compute_port_movement_delta`: Computes a movement delta from bit tests on a fixed mask and the global variable's previous value, then updates the global with a clamped subtraction.
- `compute_button_delta_clamped`: Computes a button-state delta from fixed-mask bit tests and updates the global variable with a clamped subtraction.
- `compute_mouse_delta_clamped`: Computes a mouse movement delta from the global variable and updates it with a clamped subtraction.
- `store_max_then_subtract`: Stores the larger of an input value and the global variable into the global, then subtracts a second input value and stores the result only when it does not wrap.
- `store_larger_value_global`: Stores the larger of an input value and the global variable into the global variable and returns.
- `set_global_minus_one`: Sets a global variable to all ones, which reads as minus one, and returns.
- `wait_until_global_zero`: Busy-waits until a global variable reads zero, then returns.
- `update_nibble_flag_bits`: Returns early when the low nibble of the input already matches the global variable.
- `store_nibble_flag_bits`: Stores the input value in the global variable, then sets or clears bit six for each of the four low input bits.
- `update_bit_flags_by_mask`: Clears the bit in the global variable selected by the low three bits of a second input, then sets or clears that bit according to several input bit tests.
- `update_bit_flags_partial`: Clears the bit selected by the low three bits of a second input in the global variable, then sets or clears it according to bits two and three of the first input.
- `update_single_bit_flag`: Clears the bit selected by the low three bits of a second input in the global variable, then sets or clears it according to bit three of the first input.
- `clear_selected_flag_bit`: Clears the bit in the global variable selected by the low three bits of the input register.
- `clear_pixel_in_bitplanes`: Computes a byte address from a row and column pair, then clears one pixel bit in four bitplanes spaced a screen apart.
- `clear_bit_in_bitplanes`: Clears one bit, selected by the low three bits of a register, in the same byte of four bitplanes spaced a screen apart.
- `fill_bitplane_with_pattern`: Calls four unnamed routines, then fills 200 rows of the buffer working backwards from its end with a repeating four-longword pattern read from fixed memory locations.
- `fill_bitplane_with_pattern_2`: Fills one 8000-byte bitplane by repeating a four-long pattern read from fixed low memory locations, writing forty longs per row for 200 rows.
- `call_single_routine`: calls one runtime routine and returns.
- `copy_eight_longwords`: Copies eight longwords from the source pointer into the destination pointer held in the global variable, then returns.
- `copy_eight_longwords_global`: Copies eight longwords from one pointer to another, with both pointers taken from the global variable, stepping both forward together.
- `fill_memory_block`: Fills a block of memory with zeros by calculating addresses through bit shifts and loop counters, writing to multiple offsets within the target area.
- `forward_single_call_3`: A short wrapper that makes one call to another unnamed routine and then returns.
- `wait_for_blitter_then_finish`: Calls five runtime routines, waits until the blitter busy flag clears, then calls one more routine.
- `start_blitter_rectangle_copy`: Waits for the blitter to become free, sets its source and destination pointers, modulo values, first and last word masks, and control registers, then starts a rectangle operation sized from the caller's width and height.
- `forbid_then_library_call`: Disables multitasking through the system library's forbid function, then calls another library function at offset minus 132 and returns.
- `permit_then_library_call`: Re-enables multitasking through the system library's permit function, then calls another library function at offset minus 138 and returns.
- `clear_plane_word_columns`: Calls a routine, then zeroes one word in each of four bitplane regions for nine rows, repeating the clear at a second offset in the same regions.
- `clear_bitplane_rows_block`: Zeroes twenty-four rows of a single word column in four bitplanes spaced a screen apart, starting at a fixed offset into the buffer.
- `set_global_to_four`: Writes a short sequence of values to a global variable, ending with four.
- `set_global_to_eight`: Writes a short sequence of values to a global variable, ending with eight.
- `set_global_to_minus_eight`: Writes zero and then the value minus eight to a global variable, then returns.
- `compute_row_offset_lookup`: Takes an input value modulo 192, derives a remainder and padding adjustment, selects one of two entries in a fixed lookup table, and stores a scaled byte offset in the global variable.
- `advance_row_offset_lookup`: Doubles a global value and resets it to a fixed pattern when its top bit is set.
- `zero_global_variable`: Writes zero to a global variable and returns.
- `compute_row_offset_from_global`: Takes the global variable modulo 192, derives a remainder and padding adjustment, selects one of two lookup entries, and stores a scaled byte offset back in the global variable.
- `compute_table_offset_from_registers`: Looks up an entry in a fixed table using one register value, then stores a combined offset built from the other two input registers and a fixed scale factor of fifty-six.
- `call_twice_if_flag_set`: Calls an unnamed routine when a global variable is non-zero, then repeats the same test and call once more.
- `wait_blitter_then_finish_b`: calls five runtime routines, waits until the blitter busy flag clears, then calls one more routine.
- `start_blitter_copy_with_shift`: Waits for the blitter to become free, sets source and destination pointers and masks, sets the modulo values, and writes the control register using a shift value from a global before starting the operation.
- `compute_screen_pixel_offset`: Computes a linear pixel offset from an x and a y input, using a row length of 320 pixels, and stores the result in the global variable.
- `copy_table_bytes_down_column`: Copies eight bytes from a fixed table, chosen by the input value, down a column of the buffer with a stride of forty bytes.
- `frag_move_lsr_andi_bsr_bra`: Short code fragment that copies d0 to d7, then shifts d0 right by 4, then masks d0 with 15, then calls copy_table_bytes_down_column, then copies d7 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_move_lsr_bsr_bra`: Short code fragment that copies d0 to d6, then shifts d0 right by 8, then calls another routine, then copies d6 to d0, then jumps to another point in the code.
- `advance_and_scale_offset`: Calls two unnamed routines, adds one to the global value, then scales it by 322 and stores the result in the global variable.
- `scale_global_value`: increments a global variable and then scales it using a series of arithmetic operations.
- `reduce_value_into_band`: Reduces the input value into a 32-wide band by subtracting 32, 64 or 96 according to the range it falls in.
- `subtract_band_offset_signed`: Reduces the input value by 32, 64 or 96 according to its range, without passing small values through unchanged.
- `subtract_sixty_four`: Returns the input value minus 64.
- `subtract_thirty_two`: Returns the input value minus 32.
- `copy_eight_rows_bitplanes`: Copies eight rows of four bitplanes from a source pointer to a destination pointer, each row forty bytes apart, stepping both pointers forward together.
- `merge_masked_eight_rows`: Merges eight rows of sprite data into three bitplanes by ORing the source over the destination, with the fourth plane masking which destination bits are kept.
- `set_colour_register_entry`: Writes a 16-bit colour value into the hardware palette register selected by the index input.
- `clear_low_memory_block`: Clears a block of low memory word by word from address zero, then writes a marker word just after the cleared range.
- `fill_first_free_record`: Scans a table of nineteen-word records from the start for the first record whose low flag bit is clear, stopping at a negative sentinel.
- `fill_next_free_record`: Scans nineteen-word records forward from the given record pointer for one whose low flag bit is clear, stopping at a negative sentinel.
- `tiny_movea_rts`: Small routine of 2 instructions that copies 0 to a0, then returns.
- `invoke_flagged_record_handlers`: Walks the nineteen-word record table from the start until a negative sentinel.
- `return_void`: The routine is empty and performs no operations before returning.
- `tiny_move_rts`: Small routine of 2 instructions that copies 0 to (a0), then returns.
- `frag_andi_move_rts`: Short code fragment that masks the memory at a0 with 65407, then copies 29516 to the memory at an offset from a0, then copies d0 to the memory at an offset from a0, then copies 0 to the memory at an offset from a0, then returns.
- `frag_move_sub_cmpi_bge_bra`: Short code fragment that copies the memory at an offset from a0 to d0, then subtracts a fixed memory address from d0, then compares d0 with 65408, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `frag_move_rts`: Short code fragment that copies d0 to the memory at an offset from a0, then returns.
- `create_clamped_table_record`: Builds a nineteen-word record from a source template.
- `store_clamped_record_slot`: Clamps an input value to at most sixteen and stores it in a record field, then copies the nineteen-word record from the source into the first free slot of the table.
- `frag_tst_beq_rts_5`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `frag_tst_beq_rts_6`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `frag_movea_move_bra`: Short code fragment that copies 96132 to a0, then copies 1300 to d0, then copies 428 to d1, then copies 3 to d2, then copies a fixed memory address to d3, then jumps to another point in the code.
- `write_enables_after_call`: Sets a global state value, calls an unnamed routine, then writes two values to the interrupt enable and DMA control registers at fixed offsets from a base pointer.
- `write_enables_after_call_2`: Calls an unnamed routine, then writes two values to the interrupt enable and DMA control registers at fixed offsets from a base pointer.
- `call_then_write_enable_registers`: Calls an unnamed routine, then writes two values to the interrupt enable and DMA control registers at fixed offsets from a base pointer.
- `frag_bsr_move_rts`: Short code fragment that calls start_audio_channel_playback, then copies d5 to the memory at an offset from a2, then returns.
- `start_audio_channel_playback`: Starts playback on one of the four audio channels, selected by an input index.
- `call_if_flag_clear`: Calls an unnamed routine only when a global variable is zero, then returns the input register pair unchanged.
- `frag_lea_bra_2`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_3`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_4`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_5`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_6`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_7`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_8`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_9`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `frag_lea_bra_10`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_11`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `return_from_subroutine_2`: The routine is empty and performs no operations before returning to the caller.
- `return_register_pair_2`: Checks a global variable and returns the values of two registers.
- `frag_lea_bra_12`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_13`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_14`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_15`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_16`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `perform_no_operation`: The routine is empty and performs no actions before returning.
- `call_and_return_high_longword`: Calls two unnamed routines and keeps the upper half of the second result.
- `frag_lea_bra_17`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_18`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_19`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_20`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_21`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_22`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_23`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `return_register_pair`: Calls another routine and returns the original values of the input register pair unchanged.
- `call_and_return_registers`: Calls an unnamed routine and then returns the input register pair unchanged.
- `search_sorted_threshold_table`: Walks a table of three-byte threshold entries, comparing a global value against each one and calling an unnamed routine on each step past the first entry.
- `format_padded_text_field`: Fills a field of twenty-four bytes with spaces, writes a sign character chosen by comparing a global value with nine, then calls an unnamed routine to format the rest of the field.
- `search_threshold_table_strided`: Walks a table of threshold entries in fixed steps, comparing a global value against each entry and calling an unnamed routine on each step past the first.
- `search_threshold_table`: Walks a table of three-byte threshold entries, comparing a global value against each one and calling another routine on each step past the threshold.
- `clear_global_variable_2`: Sets a global variable to zero.
- `format_padded_text_field_2`: Fills a field of twenty-three spaces after a three-byte header, writes a sign character chosen by comparing a global value with nine, then calls an unnamed routine to format the rest of the field.
- `draw_score_marker_and_render`: Sets a marker character in a table entry, then calls runtime routines to render the line.
- `write_decimal_digit`: Writes one ASCII digit.
- `write_zero_if_padded`: Writes an ASCII zero character when a width flag is non-zero, and leaves the position unchanged otherwise.
- `copy_text_field_with_header`: Copies a three-byte header into the destination, then copies twenty-six further bytes from the source pointer into the field after it.
- `draw_dotted_text_leader`: If a text pointer is set, writes an underscore and thirteen periods, fills dots and digits across up to fifteen positions while calling an unnamed routine, then blanks out the underscores and dots and calls two routines.
- `draw_dotted_text_leader_2`: Writes an underscore and thirteen periods, fills dots and digits across up to fifteen positions while calling an unnamed routine, then blanks out the underscores and dots and calls two routines.
- `write_char_with_cursor`: Writes a character into a text buffer at the given index, advances a position counter and places an underscore cursor after it.
- `blank_name_cursor_and_dots`: Replaces the underscore cursor and dot characters in a name field with spaces.
- `store_library_result_then_call`: Calls a library function at offset minus 30 and, if it returns a non-zero result, stores that result, calls an unnamed routine and calls another library function at offset minus 36.
- `nop_padding_routine_2`: An empty routine that performs no operations and returns immediately.
- `initialize_library_pointers`: Loads a library base from a global variable and calls two functions at specific offsets from that base.
- `scan_region_for_nonzero_entry`: Repeatedly scans a fixed byte region for non-zero entries, tracking the position of the last one found in a global pointer.
- `lookup_region_entry_value`: Scans a fixed byte region for non-zero entries and returns a byte taken from a fixed offset within the entry found, clamped to be non-negative.
- `scan_region_entries_status`: Scans a fixed byte region for non-zero entries, updating a global pointer as it goes.
- `scan_region_entries_restart`: Scans the fixed byte region for non-zero entries, with a restart flag that resets the scan position.
- `match_string_in_table`: Compares a stored key against ten fixed-width entries in a table, one character at a time.
- `match_table_key_string`: Walks a table of fixed-width entries, comparing each stored string with a key one character at a time.
- `search_table_for_key`: Steps through fixed-width table entries, comparing each stored string with the key.

### Star Wars - Return of the Jedi (1988)(Domark)[cr QTX][a2].adf:add21k

- `initialize_libraries_and_cleanup`: Entry routine that opens two system libraries through the exec library, sets a flag byte in a structure reached from the opened library, then calls library functions for raster and display cleanup and closes both libraries.

### Star Wars - Return of the Jedi (1988)(Domark)[cr QTX][a2].adf:wait

- `find_max_and_prepare_buffer_4`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_sixteen_longs_then_callback`: Copies sixteen 32-bit words from a fixed offset in the structure at A2 into a caller-supplied buffer when that buffer pointer is non-null, then calls through the function pointer held in A5.
- `initialize_wait_state`: Initializes wait state variables by clearing specific memory locations and setting up data pointers.
- `process_wait_data`: Copies data from a table through pointers, performs arithmetic operations on byte values, and calls functions based on comparison results.
- `frag_move_lsl_tst_beq_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then copies the memory at an offset from a1 to the memory at an offset from a1, then jumps to another point in the code.
- `process_wait_state`: Processes wait state calculations by reading values from memory locations, performing arithmetic operations, and updating multiple fields in a structure before branching to a loop.
- `update_wait_state_3`: Reads a value from a table using an index from a structure, adjusts it by subtracting 48, and stores the result in another field of that structure.
- `validate_character_range`: Checks if a character from a buffer falls within specific numeric ranges and updates flags accordingly.
- `update_wait_state_2`: Reads a value from a table using an index from a global structure, adjusts it by subtracting 48, and stores the result in another field of the structure.
- `update_wait_state`: Reads a value from a table using an index from a global structure, adjusts it by subtracting 48, and stores the result in another field of the same structure.
- `update_wait_counter`: Increments a global counter and performs conditional operations based on its value, then branches to another routine when the counter exceeds a threshold.
- `frag_moveq_add_bra_2`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.

### Star Wars - Return of the Jedi (1988)(Domark)[cr QTX][a2].adf:nofastmem

- `initialize_fast_memory_and_parse_args`: The routine attempts to locate a fast memory block and then retrieves the command line arguments from the operating system.
- `install_alloc_vector_or_error`: Installs a replacement memory allocation vector through the system library.
- `call_library_vector_132`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `call_library_vector_138`: Library stub: loads a library base from a global variable and calls the library function at offset minus 138 of that base, returning its result to the caller.
- `call_library_vector_294`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_318`: Library stub: loads a library base from a global variable and calls the library function at offset minus 318 of that base, returning its result to the caller.
- `call_library_vector_324`: Library stub: loads a library base from a global variable and calls the library function at offset minus 324 of that base, returning its result to the caller.
- `call_library_vector_420`: Library stub: loads a library base from a global variable and calls the library function at offset minus 420 of that base, returning its result to the caller.
- `forward_saved_vector_one`: Jump-through stub that calls the routine address held in one global slot and returns to its caller.
- `forward_saved_vector_two`: Jump-through stub that calls the routine address held in a second global slot and returns to its caller.
- `call_supervisor`: Library stub: loads its arguments and the exec library base, calls Supervisor and returns its result to the caller.
- `call_exit_intr`: Library stub: loads its arguments and the exec library base, calls ExitIntr and returns its result to the caller.
- `call_reschedule`: Library stub: loads its arguments and the exec library base, calls Reschedule and returns its result to the caller.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.

### Star Wars - Return of the Jedi (1988)(Domark)[cr QTX][a2].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_and_btst_beq_movea_jmp_rts`: Short code fragment that copies a fixed memory address to d1, then masks d1 with a fixed memory address, then tests bit 4 of d1, then branches if the last result was zero, then copies an address to a5, then jumps to the address in a5, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_5`: Short code fragment that jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_data_structure`: Initializes a data structure by setting up pointers, copying data, and performing various arithmetic operations on register values.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `setup_stack_and_registers`: Saves register values to the stack, adjusts the stack pointer, and sets up memory management operations before continuing execution.
- `accumulate_table_then_save_state_2`: Walks a table of entries and adds a rotated byte value into memory for each nonzero entry, then saves the register set to the stack and copies thirteen 16-bit words from code into a fixed low-memory address.
- `setup_animation_parameters`: Sets up animation parameters by calculating addresses, moving data between registers and memory locations, and calling animation routines with specific offsets.
- `frag_move_cmpa_blt_clr_movem_rte`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then compares a1 with a2, then branches if the comparison was less, then clears the memory at a1 (advancing a1), then compares a1 with a0, then branches if the comparison was less, then copies several registers to or from memory, then restores saved registers from the stack, then returns from the exception.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `build_bit_reversal_table`: Fills a 256-byte table so that each entry holds its index with the bit order reversed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_saved_pointer_two_calls`: Calls two unnamed routines, then calls through the function pointer stored in a global slot.
- `call_saved_pointer_unreached_twin`: Calls two unnamed routines, then calls through the function pointer stored in a global slot; the same dispatch as its sibling and not reached in the reference run.
- `call_saved_pointer_six_calls`: Makes six calls to unnamed routines and then calls through the function pointer stored in a global slot.
- `unpack_stream_to_global_buffer`: Copies 16-bit words from a source stream to a destination buffer, and when a word carries a marker byte of 178 it expands the following word into a run of repeated words, stopping when a run record with count eight is reached.
- `call_saved_pointer_five_calls`: Makes five calls to unnamed routines and then calls through the function pointer stored in a global slot.
- `call_saved_pointer_three_calls`: Makes three calls to unnamed routines and then calls through the function pointer stored in a global slot.
- `frag_bsr_lea_movea_move_bra`: Short code fragment that calls execute_loop_with_library_call, then loads the address of a fixed memory address into a0, then calls forward_library_call_minus_36, then copies a fixed memory address to a0, then copies 17408 to d0, then calls forward_library_call_minus_42, then jumps to another point in the code.
- `unpack_stream_to_fixed_buffer`: Sets a mode value of one, makes setup calls, then unpacks the marker-based word stream into a fixed destination buffer.
- `unpack_word_stream_mode_two`: Sets a mode value of two, makes setup calls, then unpacks the marker-based word stream into the destination buffer held in a global.
- `frag_move_lea_bsr_bra`: Short code fragment that copies 3 to a fixed memory address, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls process_function_table, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `process_function_table`: Executes a loop that copies data from a table, resets a global variable, and calls a routine via a pointer or a library function.
- `initialize_audio_registers`: writes several constant values to audio-related registers and certain memory locations, and modifies a global variable.
- `frag_move_bsr_tst_bne_rts`: Short code fragment that copies 1 to a fixed memory address, then calls another routine, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_bra_15`: Short code fragment that copies 5 to a fixed memory address, then jumps to another point in the code.
- `frag_tst_bne_move_bra_2`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies 8 to a fixed memory address, then jumps to another point in the code.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_bra_16`: Short code fragment that copies 3 to a fixed memory address, then jumps to another point in the code.
- `frag_move_lea_rts`: Short code fragment that copies 1 to a fixed memory address, then loads the address of a fixed memory address into a2, then copies 1920 to the memory at an offset from a2, then copies 15 to the memory at an offset from a2, then returns.
- `set_audio_volumes`: Sets certain audio volume registers by shifting and masking bytes from a memory range.
- `dispatch_through_state_jump_table`: Moves a pending state byte into the active slot, clears the pending value, and calls the routine selected by the active slot from a jump table.
- `clear_channel_record_with_global`: Clears six byte fields of a channel record, sets a 16-bit field to fifteen, and clears a global variable.
- `update_frame_timers`: Increments a counter with wrap-around behavior, stores a table word at an offset, and calls various frame animation routines with different parameters.
- `configure_animation_timers`: Updates a counter with wrap-around behavior, stores a table word at an offset, masks a register value, and calls multiple frame animation routines with specific parameters.
- `set_frame_animation_flags`: Increments a counter with wrap-around behavior, then calls several frame animation routines with different parameters while setting a flag to one.
- `select_level_then_advance`: Sets a level value to 32 or 63 depending on whether an input word is below 128, makes calls, and advances the level by one or two based on a table entry.
- `advance_level_with_conditional_calls`: When an input word's low bit is clear it makes four calls, then makes one call and advances the level by one, plus one more if the next level matches a table entry.
- `initialize_animation_sequence`: Increments a counter using a specific routine, then conditionally sets a long word value based on a comparison with an immediate constant, and calls multiple animation start routines with different parameters.
- `setup_frame_animation`: Increments a counter and stores a specific long word value into a table, then calls three different animation start routines with varying parameters for each call.
- `advance_level_or_reset`: Advances a level counter by one, first replacing it with the argument byte when the next value matches a table entry.
- `test_mask_bit_then_call`: Tests one bit of a mask table entry, selected by the low four bits of a counter, against the argument byte, and returns the result of a call when that bit is set or zero otherwise.
- `clear_channel_record_fields`: Clears six byte fields of a channel record and sets a 16-bit field to fifteen.
- `advance_counter_wrap_at_argument`: Increments a counter and resets it to zero when it reaches the byte passed in the D1 register.
- `store_table_word_in_record`: Makes two calls to unnamed routines, then stores a 16-bit constant looked up from a table by the byte in D0 into a record field.
- `start_channel_a_note`: When the sample byte is non-zero, stores an octave value and a period from a 48-entry table into the first voice record, sets its volume to fifteen, and steps the volume envelope down one level.
- `start_channel_b_note`: When the sample byte is non-zero, stores an octave value and a period from a 48-entry table into the second voice record, sets its volume to fifteen, and steps the volume envelope down one level.
- `start_channel_c_note`: When the sample byte is non-zero, stores an octave value and a period from a 48-entry table into the third voice record, sets its volume to fifteen, and steps the volume envelope down one level.
- `increment_and_update_table_entry`: increments a byte in a memory range and, if it matches a certain value, updates another memory location using a table lookup.
- `store_argument_and_call_five`: Stores the longword passed in the address register into a global and then makes five calls to unnamed routines.
- `open_library_and_allocate_memory`: Clears a block of global words, opens an exec library through a vector, allocates memory, and on success sets three memory pointers from offsets into the block; on any failure it calls the failure vector and spins forever.
- `update_dma_mask`: Checks a global flag and, if set, updates a hardware register with a new bitmask and resets a counter.
- `populate_display_registers`: Writes a sequence of values to a memory range and then copies and shifts data from a source pointer to a destination pointer, while updating certain hardware or custom registers.
- `populate_table_from_registers`: writes a sequence of values to a memory range and then copies and shifts data from a source pointer to a destination pointer.
- `invoke_four_routines`: Makes four calls to unnamed routines and returns.
- `execute_loop_with_library_call`: Resets a global variable, then executes a loop that calls a routine via a pointer and a library function, decrementing a loop counter.
- `call_library_or_halt`: Calls a library function and stores a non-zero result in a global, and on a zero result calls the failure vector and loops forever.
- `forward_library_call_minus_42`: Forwards to a library entry at a fixed negative offset of 42 from a global library base.
- `forward_library_call_minus_48`: Forwards to a library entry at a fixed negative offset of 48 from a global library base; not reached in the reference run.
- `forward_library_call_minus_36`: Forwards to a library entry at a fixed negative offset of 36 from a global library base.
- `increment_and_branch_global`: Increments a global variable, resets it if it reaches one, and executes a routine pointer or sets a global to one.
- `copy_conditional_block`: Checks if a global variable equals a specific value and, if so, calls another routine and copies a fixed number of words from a source address to a destination address.
- `rotate_interrupt_mask`: Checks specific bits in a global flag and, if set, updates a hardware register with a new bitmask and resets a counter.
- `decode_keyboard_scancode_into_table`: Decodes the keyboard serial byte by rotating and inverting it, and when the key code is below 232 it stores the code in a key-state table if the key is pressed or zero if it is released.
- `pack_direction_status_bits`: Returns early when the global is non-zero; otherwise it maps comparison results onto single bit values that combine into a packed direction code, and adds ten to a negative value.
- `modify_global_bit_flags`: Performs a series of conditional checks and bitwise OR operations on a global variable.
- `calculate_value_from_global`: Performs arithmetic operations involving a global variable and its previous value.
- `reset_global_to_minus_one`: Sets the global word to minus one and returns.
- `wait_until_global_clears`: Busy-waits until a global byte becomes zero.
- `update_nibble_flag_bits_2`: Returns early if the low nibble of the argument matches the global; otherwise it stores that nibble and sets or clears bit 64 of the global from each of its four bits in turn.
- `set_flag_bits_from_nibble`: Stores the argument word in the global, then sets or clears bit 64 of it according to each of its four low bits.
- `apply_three_flag_bits`: Clears the bit selected by the low three bits of the D1 argument in a global byte, then sets or clears that bit according to the values two, four and eight in the D0 argument.
- `apply_two_flag_bits`: Clears the bit selected by the low three bits of the D1 argument in a global byte, then sets or clears it according to the values four and eight in the D0 argument.
- `apply_single_flag_bit`: Clears the bit selected by the D1 argument in a global byte, then sets or clears it according to the value eight in the D0 argument.
- `clear_selected_bit_in_byte`: Clears the bit selected by the low three bits of the D1 argument in a global byte and returns.
- `clear_bitplane_bits`: Calculates an address based on a pointer in a table and values in registers, then clears a specific bit in four separate bitplane bytes if a condition is met.
- `clear_bit_four_plane_bytes`: Clears one bit in four bitplane bytes at an address held in a pointer register, with the bit number taken from a register.
- `fill_region_pattern_after_calls`: Makes four calls to unnamed routines, then writes a four-longword pattern from a constant table repeatedly through a 32000-byte region, working backwards from its end.
- `fill_memory_with_vector`: Repeatedly writes a sequence of four 32-bit registers into a destination memory area using a loop.
- `invoke_single_routine`: Calls one unnamed routine and returns.
- `frag_movea_move_dbra_rts`: Short code fragment that copies a fixed memory address to a1, then copies 7 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `copy_eight_longs_in_place`: Copies eight 32-bit words starting at a global pointer; the source and destination are both set from that same global, so the copy leaves memory unchanged.
- `clear_memory_block_with_loops`: Computes a base address by indexing through a global pointer using d1 shifted left by three then added again after shifting left by two, and d0 shifted right by three masked to an even value.
- `call_single_routine_2`: Calls one runtime routine and returns.
- `wait_for_blitter_then_finish_2`: Calls five runtime routines, waits until the blitter busy flag clears, then calls one more routine.
- `start_blitter_rectangle_copy_2`: Waits for the blitter to become free, sets its source and destination pointers, modulo values, first and last word masks, and control registers, then starts a rectangle operation sized from the caller's width and height.
- `forbid_task_switching_and_call`: Disables task switching through an exec library vector, then calls a second library entry and returns both results as one value.
- `permit_task_switching_and_call`: Re-enables task switching through an exec library vector, then calls a second library entry and returns both results as one value.
- `initialize_blitter`: Initializes blitter parameters by loading addresses into registers, setting up various word values, calling a subroutine with calculated parameters, and then performing multiple memory operations with loop structures.
- `clear_strided_plane_words`: Zeroes one word in each of four bitplane regions for twenty-four rows, stepping through the region by a fixed stride.
- `set_state_four_after_reset`: Stores one, then zero, then four in a state global variable.
- `set_state_eight_after_reset`: Stores zero, then zero again, then eight in a state global variable.
- `set_state_minus_eight`: Stores zero in a global, then stores minus eight in it.
- `frag_move_bra_17`: Short code fragment that copies d0 to a fixed memory address, then jumps to another point in the code.
- `compute_offset_with_state_update`: Doubles a state global when it is set, updates two state flags from its sign, then computes a combined screen offset and table value as its sibling does.
- `frag_move_rts_2`: Short code fragment that copies 0 to a fixed memory address, then returns.
- `compute_offset_mask_alt`: Computes a combined screen offset and table value from a position, with the same band split and row length as its sibling, but without the state update.
- `frag_move_asl_lea_ext_mulu_add_rts`: Short code fragment that copies 256 to a fixed memory address, then shifts d2 left by 1, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to a fixed memory address, then sign-extends d0, then multiplies d1 by 56 (unsigned), then adds d0 to d1, then copies d1 to a fixed memory address, then copies d0 to a fixed memory address, then returns.
- `manage_blitter_operations`: Checks two global flags for nonzero values; if set, loads source and destination pointers from globals with added offsets, computes a destination address offset by 40 bytes from a global pointer (optionally adjusted by negative two), and calls another routine to perform the blit.
- `run_blitter_ops_and_wait`: Disables task switching, then calls a helper routine four times while advancing source and destination pointers by 10752 and 8000 bytes respectively between each call.
- `configure_blitter_registers`: Sets up multiple blitter registers with calculated values including source and destination addresses, dimensions, and control words, then returns immediately after configuration.
- `compute_linear_pixel_offset`: Stores the x and y arguments and computes a linear pixel offset of x plus y times 320 into a global.
- `copy_byte_to_destination`: Copies bytes from a source table to a destination using a loop counter, with specific addressing calculations and memory operations for each iteration.
- `frag_move_lsr_andi_bsr_bra_2`: Short code fragment that copies d0 to d7, then shifts d0 right by 4, then masks d0 with 15, then calls copy_byte_to_destination, then copies d7 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_move_lsr_bsr_bra_2`: Short code fragment that copies d0 to d6, then shifts d0 right by 8, then calls another routine, then copies d6 to d0, then jumps to another point in the code.
- `frag_move_addq_bra`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to d1, then adds 1 to d0, then jumps to another point in the code.
- `frag_bsr_bra`: Short code fragment that calls another routine (2 times in a row), then jumps to another point in the code.
- `frag_cmpi_bcc_rts`: Short code fragment that compares d0 with 32, then branches if the carry flag is clear, then returns.
- `frag_cmpi_bcs_adda_subi_bra`: Short code fragment that compares d0 with 64, then branches if the carry flag is set, then compares d0 with 96, then branches if the carry flag is set, then adds 640 to a0, then subtracts 96 from d0, then jumps to another point in the code.
- `frag_adda_subi_bra`: Short code fragment that adds 320 to a0, then subtracts 64 from d0, then jumps to another point in the code.
- `frag_subi_lea_movea_rts`: Short code fragment that subtracts 32 from d0, then loads the address of an indexed entry from a0 into a0, then copies a fixed memory address to a1, then returns.
- `copy_eight_rows_four_planes`: Copies an eight-row block across four bitplanes, advancing both source and destination by 40 words per row.
- `merge_masked_eight_rows_2`: Merges eight rows of sprite data into three bitplanes by ORing the source over the destination, with the fourth plane masking which destination bits are kept.
- `set_palette_entry`: Writes a colour value into the palette register selected by an index register.
- `clear_status_table_with_sentinel`: Clears 532 words starting at a fixed address, then writes the value 32768 into the word after the cleared block.
- `load_and_process_flag`: Loads a word from a global variable, checks its sign bit, and if negative, jumps to another routine.
- `frag_lea_bra_24`: Short code fragment that loads the address of the memory at an offset from a1 into a1, then jumps to another point in the code.
- `tiny_movea_rts_3`: Small routine of 2 instructions that copies 0 to a0, then returns.
- `process_status_flags`: Loads a word value from memory at offset 0 of the structure in a0, checks bit 5 of that value, and branches to different code sections based on the result.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `tiny_move_rts_2`: Small routine of 2 instructions that copies 0 to (a0), then returns.
- `frag_andi_move_rts_2`: Short code fragment that masks the memory at a0 with 65407, then copies an address to the memory at an offset from a0, then copies d0 to the memory at an offset from a0, then copies 0 to the memory at an offset from a0, then returns.
- `frag_subi_bmi_move_sub_cmpi_bge_bra`: Short code fragment that subtracts 1 from the memory at an offset from a0, then branches if the last result was negative, then copies the memory at an offset from a0 to d0, then subtracts a fixed memory address from d0, then compares d0 with 65408, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `frag_move_rts_3`: Short code fragment that copies d0 to the memory at an offset from a0, then returns.
- `frag_add_move_bpl_moveq_bra`: Short code fragment that adds the memory at an offset from a0 to d0, then copies d0 to the memory at an offset from a1, then adds the memory at an offset from a0 to d1, then copies d1 to the memory at an offset from a1, then adds the memory at an offset from a0 to d2, then branches if the last result was not negative, then loads 0 into d2, then jumps to another point in the code.
- `frag_cmpi_bls_move_movea_bra`: Short code fragment that compares d2 with 16, then branches if the comparison was lower or same (unsigned), then copies 16 to d2, then copies d2 to the memory at an offset from a1, then copies a1 to a0, then jumps to another point in the code.
- `write_dma_regs_if_idle`: Returns early when a global flag is set; otherwise it makes a call and writes two argument words into the interrupt-enable and DMA-control registers.
- `set_flag_write_dma_words`: Sets a global flag, makes one call, writes two argument words to the interrupt-enable and DMA-control registers, and clears the flag.
- `configure_dma_interrupts`: Sets a bitmask in a global variable and writes certain values to a memory location calculated from a register and an offset, while configuring hardware registers.
- `frag_bsr_move_rts_2`: Short code fragment that calls start_audio_channel_playback_2, then copies d4 to the memory at an offset from a2, then copies d5 to the memory at an offset from a2, then returns.
- `call_then_write_dma_control`: Makes one call, then writes the argument word to the DMA-control register.
- `start_audio_channel_playback_2`: Selects an audio channel from the low two bits of the D2 argument, sets its control bit, loads its sample address, length, period and volume from the arguments, waits through a delay loop, sets the final period and clears the channel's pending interrupt request.
- `frag_lea_bra_25`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_26`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_27`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_28`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_29`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_30`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_31`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_32`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_33`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `empty_stub_9`: Empty routine: returns to the caller immediately without doing anything.
- `frag_lea_bra_34`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_35`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_tst_beq_rts_7`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `store_register_pair`: Calls another routine and then stores two registers into a single memory record.
- `compare_byte_sequences`: Compares three bytes from memory locations pointed to by a0 with corresponding values from fixed memory addresses, branching to different sections based on comparison results.
- `frag_cmpa_beq_bra`: Short code fragment that compares a0 with an address, then branches if the last result was zero, then jumps to another point in the code.
- `frag_cmpa_beq_bsr_lea_bcc_bra`: Short code fragment that compares a0 with an address, then branches if the last result was zero, then calls another routine, then loads the address of the memory at an offset from a1 into a1, then loads the address of the memory at an offset from a0 into a0, then compares a0 with an address, then branches if the carry flag is clear, then jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_move_rts_4`: Short code fragment that copies 0 to a fixed memory address, then returns.
- `format_score_entry_unchecked`: Writes the three score bytes into a table entry given by a register, clears its name field to spaces, sets a marker character, and calls routines to render the line.
- `draw_score_marker_and_render_2`: Sets a marker character in a table entry, then calls runtime routines to render the line.
- `frag_tst_beq_move_addi_bra`: Short code fragment that tests d0, then branches if the last result was zero, then copies 1 to d1, then adds 48 to d0, then copies d0 to the memory at a2, then jumps to another point in the code.
- `frag_tst_beq_move_lea_rts`: Short code fragment that tests d1, then branches if the last result was zero, then copies 48 to the memory at a2, then loads the address of the memory at an offset from a2 into a2, then returns.
- `copy_score_record_with_name`: Copies the three score bytes and the name field from the source record into the table entry, then copies the name characters into the record.
- `call_library_forward_if_nonzero`: Calls a library function; when it returns non-zero it stores the result in a global, calls one unnamed routine, then forwards to a library entry at a fixed negative offset of 36.
