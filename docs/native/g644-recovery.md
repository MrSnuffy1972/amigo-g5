# Game 644 (VenusTheFlytrap v1.1 NoIntro): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00644). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1934240 top-level bytes in 26 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 23 of 23 units identical (bytes and relocations), 168 raw-word lines |
| Functions named and described | pass, 219 of 219 named (0 author symbols), 219 of 219 described (39 by rule, 144 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 4966 of 4973 (99.86%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 7441 of 7441 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 161323 |
| code | 33204 |
| data | 1738943 |
| padding | 2 |
| unused | 768 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 275 | 20 |
| logged disk load from disk.1 | 1 | 161 | 14 |
| logged disk load from disk.1 | 1 | 161 | 7 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| logged disk load from disk.2 | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3975 | 70 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2191 | 51 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 177 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 158 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 135 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 49 | 26 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 29 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 67 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 22 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 2 |

## Cases handled

- VenusTheFlytrap_v1.1_NoIntro/VenusTheFlytrap_v1.1_NoIntro_hdf/VenusTheFlytrapNoIntro/disk.1: raw disk image (80708 bytes, no filesystem): matched against track-loaded segments in 256-byte chunks
- VenusTheFlytrap_v1.1_NoIntro/VenusTheFlytrap_v1.1_NoIntro_hdf/VenusTheFlytrapNoIntro/disk.2: raw disk image (749568 bytes, no filesystem): matched against track-loaded segments in 256-byte chunks
- VenusTheFlytrap_v1.1_NoIntro/VenusTheFlytrap_v1.1_NoIntro.hdf: hard-disk image (AmigaDOS OFS, 2048 blocks): its filesystem parses and all 8 files in it are byte-identical to the extracted tree VenusTheFlytrap_v1.1_NoIntro_hdf, which is recovered file by file; no block outside the filesystem holds data
- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- 6 logged WHDLoad disk loads recovered as units built from the disk image bytes
- runtime segment an address: 2921 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1429 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 171 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 151 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 135 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 address+address
- VenusTheFlytrap_v1.1_NoIntro/VenusTheFlytrap_v1.1_NoIntro_hdf/VenusTheFlytrapNoIntro/disk.1: 2 logged loads cover 80708 bytes of the image
- VenusTheFlytrap_v1.1_NoIntro/VenusTheFlytrap_v1.1_NoIntro_hdf/VenusTheFlytrapNoIntro/disk.2: 4 logged loads cover 72976 bytes of the image
- VenusTheFlytrap_v1.1_NoIntro/VenusTheFlytrap_v1.1_NoIntro_hdf/VenusTheFlytrapNoIntro/disk.2: chunks 1860-2196 (bytes 476160-562432) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.22)
- VenusTheFlytrap_v1.1_NoIntro/VenusTheFlytrap_v1.1_NoIntro_hdf/VenusTheFlytrapNoIntro/disk.2: chunks 2198-2201 (bytes 562688-563712) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.94)
- VenusTheFlytrap_v1.1_NoIntro/VenusTheFlytrap_v1.1_NoIntro_hdf/VenusTheFlytrapNoIntro/disk.2: chunks 2203-2807 (bytes 563968-718848) outside the filesystem hold data, not code (opcode density 0.006, entropy 7.20)
- VenusTheFlytrap_v1.1_NoIntro/VenusTheFlytrap_v1.1_NoIntro_hdf/VenusTheFlytrapNoIntro/disk.2: chunks 2882-2927 (bytes 737792-749568) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.94)
- RAMSCAN: 10 confirmed routine segment(s) from the run-end RAM image, 2798 bytes, added as run-time units
- 2 packed track region(s), 421376 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `select_cpu_variant_and_setup`: Calls two operating-system library routines through a library table and compares the result with two fixed values to choose a variant, storing the choice in a global.
- `patch_memory_instructions_to_calls`: Scans a memory region for specific move instruction encodings that write to a fixed global and replaces them with calls to a routine.
- `install_jump_hook`: Writes an absolute jump to a routine into a fixed low-memory location and writes a call instruction to a second fixed address, then returns the byte argument unchanged.
- `patch_move_instructions_range`: Scans a memory range for move instructions that write to a fixed global, replacing each with a call to a routine.
- `copy_block_and_install_jump`: Copies a block of longword pairs into low memory from a fixed address, writes an absolute jump instruction to a fixed low-memory location, then calls a routine and returns its byte result.
- `patch_move_instructions_range_2`: Scans a memory range for move instructions that write to a fixed global, replacing each with a call to a routine.
- `return_argument_unchanged`: Returns its data register argument unchanged.
- `start_blitter_and_wait`: Writes a word taken from the stack to the blitter size register, then spins while the blitter-busy bit is set before returning.
- `start_blitter_size_from_pointer`: Reads a word through a pointer passed on the stack, writes it to the blitter size register, and spins while the blitter-busy bit is set.
- `write_blitter_size_and_wait`: Writes the word in a data register to the blitter size register, then spins while the blitter-busy bit is set.
- `enable_dma_and_strobe_copper`: Clears one global and writes a fixed DMA enable value to another.
- `enter_infinite_loop`: Executes an infinite loop that traps the instruction pointer without modifying any registers or performing any computational operations.
- `execute_infinite_loop`: The routine executes an infinite loop that does not perform any computational or register-altering operations before looping back to itself.
- `execute_infinite_loop_2`: Performs an infinite loop that never exits.
- `call_object_method_passthrough`: Calls a routine through a function pointer at a fixed offset in an object held in a global, then returns the data register values it was given.
- `call_object_method_passthrough_2`: Calls a routine through a function pointer at a fixed offset in an object held in a global, then returns the stack argument it was given.
- `call_external_subroutine`: Calls a routine via a pointer stored in a table and returns the concatenated result.
- `update_interrupt_and_wait_vpos`: If a byte in a global variable does not match d0, it updates the global variable, sets bit 6 of a custom register, clears a byte at a specific address, and enters a loop that waits for the vertical position register to change twice before clearing bit 6 of the custom register and calling another routine; otherwise it calls another routine and returns.
- `update_global_interrupt_mask`: Compares a register to a global variable and, if equal, writes a value to that global variable.

### logged disk load from disk.1

- `install_vectors_and_copy_image`: Issues a system trap, clears the colour registers, and copies a small routine and a block of longwords into low memory.
- `clear_colors_and_copy_image`: Disables interrupts, clears the colour registers, and copies a small routine and a block of longwords into low memory.
- `copy_image_and_call_entry`: Copies a block of longwords from the source into low memory at a fixed address, then calls a routine through a pointer taken from the argument.
- `shuffle_marked_block_in_place`: If the first longword matches a fixed signature, it copies 120 bytes into globals, moves the block's bytes in a chunked loop with helper calls, and copies the 120 saved bytes back at the end.
- `decode_flagged_packed_chunk`: Decodes one step of a packed stream: it reads a flag bit from a bit reader, copies a run of earlier output bytes backward when the flag is set, and returns once the output pointer passes its limit.
- `spin_short_delay_loop`: Counts a short register down from three to minus one with no other work and returns, so it only consumes a few cycles as a pause.
- `read_bits_into_register`: Shifts bits out of a stored longword one at a time into a bit buffer, consuming as many bits as the count register requests and returning when that count is reached.
- `shift_out_packed_bits`: Pulls bits off a bit register one at a time, and when the register is empty it loads the next 16-bit word from the input pointer, moving that pointer backward.
- `check_stream_flags_only`: Tests whether a counter register is zero and the low bit of a pointer is clear, then returns; it changes no memory and no state beyond the processor flags.
- `test_pointer_low_bit`: Tests the lowest bit of a 16-bit address register and returns; it writes nothing to memory or hardware.
- `stub_return_only`: Routine consisting only of a return, with no calls, memory access or hardware register use; it does no work.
- `shift_bit_buffer_by_count`: Shifts a bit buffer left by a counted number of positions, and when the buffer empties it reloads a word from the input pointer while keeping the carry bit between reloads.
- `decode_packed_match_chunk`: Main unpacking loop: it decodes a match length and distance from the bit reader, copies that run of earlier output bytes backward, optionally copies a second run from the input, and returns once the output pointer reaches its limit.
- `resume_packed_decode_loop`: Alternate entry into the packed-data decoder that reads a length value and copies a run, then loops back into the same copy routine until the output limit is reached.

### logged disk load from disk.1

- `initialize_display`: Clears color registers, sets up DMA and interrupt controls, copies data to a memory region, and configures blitter parameters.
- `frag_move_lea_subq_bne_bsr_jmp`: Short code fragment that copies 10250 to d7, then loads the address of a fixed memory address into a0, then loads the address of the memory at a0 into a1, then copies the memory at a2 (advancing a2) to the memory at a1 (advancing a1) (2 times in a row), then subtracts 1 from d7, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `copy_and_process_data`: Copies data between memory locations using a counter and shifts, then performs byte-wise operations on a global variable and another memory region.
- `process_data_blocks_2`: Reads values from tables, performs arithmetic operations, and copies bytes between memory locations based on conditional checks.
- `rotate_bytes`: Rotates bytes from a memory location through a loop using a counter and shifts the data in d7.
- `check_conditional_bits_2`: Returns immediately if the 31st bit of a 32-bit value is set or if the 0th bit of a 16-bit value is clear; otherwise it returns.
- `process_data_blocks`: Processes data blocks by reading values from tables, performing arithmetic operations, and copying bytes between memory locations based on conditional checks and loop counters.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_blt_window_parameters_2`: Calculates and stores new window or or-pattern-related address or size values into a table or global variable based on conditional checks or pointer-based lookups.
- `copy_memory_block_2`: Checks a global variable and, if a certain condition is met, copies a block of memory from one location to another using a loop.
- `loop_until_value`: Executes a routine repeatedly until a register or a certain value is reached.
- `process_object_type_event`: Checks an object type or flag and executes a specific handler, such as updating a counter, resetting object state, or traversing a table to update or remove object properties.
- `reset_global_variable`: Sets a global variable to zero and then checks if it should be set to one.
- `initialize_data_structure`: Initializes a block of memory with specific constant values and certain offsets based on a global variable.
- `update_pointer_and_check_value`: Increments a value at a pointer offset and checks a byte at a specific memory location, potentially updating other memory or a global variable.
- `set_global_state`: Checks a global variable and sets it to a fixed value or a sequence of values.
- `reset_object_state_2`: Checks a global variable and, if it meets certain criteria, resets a pointer or object state to fixed values.
- `modify_pointer_and_value`: Modifies a pointer or a value in a structure based on a type-check or a global variable value.
- `update_structure_state_and_position`: Checks a type-identifier byte within a structure and applies conditional offsets to a pointer or a value, while potentially updating a secondary pointer or a global flag.
- `modify_structure_fields`: Checks certain offsets within a structure and, if a condition is met, writes fixed values to other offsets in that structure.
- `initialize_global_state`: Sets a global variable to certain values and writes a byte to a memory location pointed to by a register.
- `initialize_table_values_2`: Sets a global variable to certain values and writes a sequence of bytes to a memory location pointed to by a register.
- `initialize_complex_state`: Performs a series of complex assignments to a global variable and several memory-based pointers or values if certain conditions are met.
- `reset_and_initialize_state`: Resets a global variable to zero and executes a loop that terminates immediately.
- `configure_blt_registers`: Calculates an offset and configures several hardware bitplane or block transfer registers before calling another routine.
- `return_from_subroutine`: The routine is empty and performs a single return instruction to the caller.
- `set_address_pointer`: Calculates a new address based on a global variable and stores it into a pointer-sized memory location.
- `iterate_and_update_pointer`: Performs a loop that updates a global variable using a calculated offset and stores a pointer-sized value into a memory location.
- `update_global_address_logic`: Calculates a new value for a global variable using a pointer, a table, and several conditional checks or offsets.
- `calculate_global_address`: Calculates a new value for a global variable based on a pointer and a table, using several conditional checks and offsets.
- `update_blt_blitter_parameters`: Calculates and writes new source or destination addresses and control parameters to the blitter registers.
- `update_blt_window_parameters`: Calculates and stores new window or or-pattern-related address or size values into a table or global variable based on conditional checks of a pointer's target byte.
- `process_sprite_attribute_table`: Iterates through a table of attribute or sprite-related data, performing conditional pointer-based lookups and updating a global variable or a byte in the table.
- `calculate_address_from_table`: Performs a series of checks on a table and calculates a new value for a global variable based on certain byte patterns.
- `increment_and_validate_pointer`: Increments a value at a memory location pointed to by a register and calls another routine before performing a conditional check against a value in a table.
- `execute_control_flow`: Performs a sequence of function calls and updates a global variable before checking a bit in a global variable and potentially calling another routine.
- `set_global_value`: Stores the value five into a global variable and returns a constant.
- `decrement_and_branch`: Decrements a 16-bit word in a global variable and branches if the result is not zero, otherwise it sets d0 to one and returns.
- `process_input_and_loop`: Reads joystick fire state in a loop until a condition is met, updates a table based on input, and performs final operations before returning.
- `process_game_loop`: Sets up global variables, calls other routines multiple times, and continues looping until a condition is met before returning a value.
- `spin_forever`: Enters an endless loop that never returns.
- `loop_spin_forever`: Repeatedly calls a routine a fixed number of times, where each iteration calls another routine multiple times.
- `decrement_table_values`: Iterates through a table of words, decrementing certain bitfields or bytes within each word and storing the result back.
- `configure_blitter_registers`: Writes values to several Blitter hardware registers including control, mode, and area registers.
- `initialize_struct_from_input`: Checks a global variable and a pointer, then searches a table to initialize a structure with certain values and pointers.
- `update_bitmask_state`: Tests individual bits of a global variable and overwrites that same variable with the boolean result of each check.
- `update_global_bitmask`: Checks specific bits of a global variable and updates a global variable with a new value based on those checks.
- `copy_memory_block_with_offset`: Checks a global flag and, if non-zero, copies a block of memory using a pointer-based loop.
- `find_empty_slot_and_initialize`: Searches a table for a null entry and initializes that entry with a constant value and a pointer to a global variable.
- `find_empty_slot`: Searches a table for a null entry and initializes that entry with several values and a pointer to a global variable.
- `execute_unnamed_routine`: Calls another routine and returns a concatenated result of two registers.
- `set_global_counter_and_pointer`: Sets a global variable to a constant and stores a register value into a global variable.
- `update_audio_parameters`: Updates a global variable using a value fetched from a table and sets certain hardware-related or global values to constants.
- `update_table_entry_from_register`: Updates a table entry or pointer using a value from a register and modifies a global variable via a table lookup.
- `set_table_entry_from_register`: Sets a pointer or a table entry to a constant and updates a global variable using a value fetched from a table.
- `decrement_and_update_dma_control`: Decrements two consecutive global bytes; if the first byte reaches zero, it writes eight to the DMA control register, and if the second byte reaches zero, it writes four to the DMA control register, otherwise it returns.
- `branch_on_global_state`: Evaluates a global variable through a series of conditional branches and potentially modifies it or calls another routine.
- `update_global_value`: Checks a global variable and either increments or decrements its value and certain bytes within it based on specific conditional checks.
- `initialize_table_structure`: Searches a table for a zeroed entry and populates its fields with constant values, pointers, and or other derived data.
- `initialize_struct_element`: Searches a memory table for the first zero-valued entry and initializes a structure or object with a set of constant values, pointers, and offsets derived from another routine or memory location.
- `initialize_table_entry_from_pointer`: Searches a table for a zeroed entry and populates that entry's fields with data or pointers derived from a provided pointer.
- `update_sprite_attribute_table`: Calculates new attribute values and writes them to a table in memory, specifically updating sprite or attribute-related data or pointers.
- `update_sprite_attribute_data`: Calculates X and Y coordinates and attribute flags for multiple sprite entries, then writes them to a sprite attribute table.
- `read_joystick_fire_state`: Clears four shared state bytes, reads the joystick port and fire-button status and records them in shared variables.
- `decode_joystick_status_bits`: Decodes bits from a memory location into direction and button flags, storing each in a shared variable.
- `update_mouse_position_counters`: Reads the mouse port movement register and subtracts the change from two stored position counters, clamping each to its range.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `update_display_table`: Calculates an offset from a global variable and writes a series of bytes to a table or memory area, then updates a pointer or global variable.
- `update_object_properties`: Iterates through a fixed-size list of object structures to reset or modify specific fields if a certain type or flag is detected.
- `initialize_object_list`: Iterates through a list of pointers until a null-terminated entry is found, then initializes that entry with specific values and clears a separate table.
- `find_and_reset_object_entry`: Iterates through a table of structures to find the first entry where a specific field is zero, then initializes that entry and a separate pointer-based buffer with a fixed set of values and a global variable.
- `reset_object_state`: Checks a value at a pointer, potentially clearing a global variable, and then writes several fixed values to that pointer or its offset.
- `search_and_copy_table_entry`: Iterates through a table or memory range looking for specific sentinel or marker values, then copies a block of data or a pointer-based entry into a destination buffer.
- `update_blt_parameters_2`: Updates a global variable with a new offset or address before calling another routine.
- `update_blt_parameters`: Calculates a memory address or offset and updates a global variable before executing a loop that increments a pointer and calls another routine.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `compute_address_table`: Calculates several memory addresses based on a global variable and stores the lower and upper halves of these addresses into a series of global variables.
- `get_mouse_button_state`: reads the state of a mouse button or a hardware register or a bitmask from a specific hardware address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decrement_table_values_2`: Iterates through a table and subtracts a constant value from each word stored there.
- `traverse_and_update_table`: Iterates through a table or list, checking for specific sentinel or termination values, and copies or updates data in a secondary table or buffer.
- `calculate_table_offset`: Calculates a new address or offset based on values in a pointer and a global variable, then performs conditional checks against a table.
- `update_entity_bounds_and_state`: Updates an entity's size or position or flags based on a lookup table and modifies a secondary table or pointer.
- `update_entity_state_and_bounds`: Iterates through a table of structures to check for specific type identifiers and update state flags or pointer offsets.
- `update_entity_state_and_bounds_2`: Iterates through a table of structures to check for specific type identifiers and update state flags or pointer offsets.
- `process_opcode_and_update_state`: Checks a byte or flag and branches to other routines or updates a global variable based on specific constant values.
- `set_memory_and_global`: Stores a constant byte into a memory location pointed to by a register and resets a global variable to zero.
- `check_bounds_and_set_flag`: Checks if a certain value or a pointer-based range falls within a specific boundary and sets a global variable to one or zero accordingly.
- `validate_and_initialize_table`: Checks a range of memory or a pointer-based boundary and, if certain conditions are met, initializes a table entry with a pointer to another routine and a constant byte.
- `initialize_table_entry`: Iterates through a table and, if a zero-value sentinel is found, initializes several fields in that table entry with constant values and copies data from another source.
- `increment_short_at_offset`: Adds a constant value to a short integer stored at an offset of two bytes from a pointer.
- `traverse_and_recurse_table`: Iterates through a table of bytes, performing recursive calls and updating a global variable using bitwise XOR and arithmetic or table-based lookups.
- `decrement_global_variable`: Decrements a global variable and sets it to a constant if it reaches a certain value.
- `decrement_global_variable_2`: Checks a global variable and, if it is neither certain constant values, decrements it by one.
- `update_global_state`: Checks a global variable and, depending on its value, potentially increments it or sets it to a constant value.
- `increment_global_variable`: Checks a global variable and, if it does not equal a certain constant, increments it by one.
- `modify_global_recursively`: Performs a recursive call while applying bitwise XOR, arithmetic, and conditional checks to a global variable.
- `recursively_modify_global`: Performs a recursive call and modifies a global variable using bitwise XOR and arithmetic operations based on its current value.
- `update_global_with_table_lookup`: Calculates an offset using a global variable and a table, then checks if a value from that table or another offset is less than the current global variable to potentially update a global flag.
- `calculate_table_index`: Calculates a complex index or offset using a global variable and a table lookup, then updates a global variable based on a comparison.
- `execute_recursive_counter_increment`: Executes a recursive routine that increments a global variable by a fixed amount if it is non-zero, or resets it to zero, or executes a sequence of recursive calls with conditional increments.
- `compute_pointer_and_check_bounds`: Calculates a pointer using a global variable and a table, then checks if a value at that pointer is within a certain range relative to a global variable.
- `update_global_sequence`: Resets a global variable to zero and then calls another routine twice, potentially adding certain constant values to the global variable if it is non-zero.
- `calculate_table_index_and_validate`: Calculates a pointer into a table or array using a global variable and an offset, then checks if the retrieved value falls within a specific range relative to the global variable.
- `update_state_via_table_lookup`: Performs a table-based lookup and updates a global variable to a specific constant based on the result of a comparison.
- `execute_nested_loops`: Executes a nested loop structure that increments a global variable until certain fixed counts are reached.
- `validate_pointer_range_and_lookup`: Checks if a pointer or value is within a specific range and performs a table-based lookup to potentially update a global variable.
- `write_pattern_to_memory`: Writes a repeating sequence of two specific bytes to a fixed memory location using an incrementing pointer.
- `copy_memory_blocks_with_offset`: Copies blocks of memory from a source to a destination, including certain offsets, and initializes a structure with constant values.
- `initialize_structure_and_increment_global`: Initializes a memory structure with constant values and increments a global variable through a series of calls.
- `copy_memory_blocks_2`: Copies certain words from a source pointer to a destination pointer, where the destination address is calculated from a global variable.
- `execute_repeated_routines`: Executes a sequence of calls to another routine a fixed number of times.
- `copy_swapped_data`: Copies or swaps data between a source and destination pointer, using an offset or a conditional swap based on a global variable.
- `initialize_table_values`: Writes a constant value to a range of memory and then writes a different constant or a value from a table to another range of memory.
- `write_alternating_values`: Iterates through a memory range, writing different pairs of 16-bit values to a memory location based on whether a character in a string is null.
- `initialize_and_rearrange_memory_table`: Initializes a global variable and then iterates through several null-terminated string tables, recursively calling itself.
- `copy_swapped_memory_blocks_2`: Iterates through a memory-based string and then copies or swaps bytes between a source and destination pointer based on a global variable.
- `copy_swapped_memory_blocks`: Iterates through a string and then copies or swaps bytes between a source and destination pointer based on a global variable's value.
- `copy_swapped_table_data`: Iterates through a string, then enters a loop that copies or swaps bytes between a source and destination pointer based on the value of a global variable, using a fixed number of iterations.
- `copy_swapped_data_offset`: Copies or swaps data between a source and destination pointer, where the source pointer or certain offsets are selected based on a global variable.
- `process_input_and_copy`: Checks an input character and either clears a range of memory or copies or swaps data between a source and destination pointer using an offset or a conditional swap.
- `perform_swapped_data_copy`: Copies bytes between a source and destination pointer, swapping which source offset is used based on the value of a global variable.
- `perform_swapped_data_copy_variant`: Performs a data copy or swap between a source and destination pointer, where the source or destination or certain offsets are selected based on a global variable.
- `update_global_variable`: Performs a series of conditional checks and updates a global variable to a new or fixed value.
- `copy_displaced_data_blocks`: Copies bytes from a source pointer to a destination pointer, including certain offsets, while incrementing a counter.
- `copy_structured_data_loop`: Enters a loop that copies three bytes from a source at an offset calculated from a global variable and d0 to a destination at d1, using specific offsets of 13312 and 26624 for the subsequent bytes, and repeats this until d0 reaches eleven.
- `increment_and_reset_counters`: Checks and increments or resets a series of adjacent bytes in memory if they have not reached a certain value.
- `increment_global_bytes`: Checks if a global byte equals a certain value, then increments it or resets it to zero.
- `increment_global_bytes_subset`: Checks if a subset of global bytes equals a certain value, then increments or resets them to zero.
- `increment_remaining_global_bytes`: Checks if a remaining global byte equals a certain value, then increments or resets it to zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `init_work_tables_and_flags`: Sets several working variables and flag fields, scans a length table for its largest entry, and zeroes a chain of fourteen fixed-size entries.
- `advance_audio_channel_state`: Advances the playback state of four audio channels each time it is called: it writes the DMA enable bits, moves each channel's data pointer and volume along, and on a counted step loads the next pattern entry and clamps the per-channel values to their limits.
- `process_event_record_list`: Copies one record from a source address into a buffer and returns early when its marker word is the end code.
- `extract_nibble_from_state`: Masks a state variable down to four bits and shifts them into the low bits, then returns the caller's data register unchanged.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `manage_audio_dma`: Configures audio DMA channels and interrupt settings, processes sprite data updates, manages audio volume levels, and handles game state transitions based on timing conditions.
- `update_sprite_data`: Loads sprite coordinates and attributes from a table based on a lookup index, performs arithmetic operations on the data, and stores the results in memory locations pointed to by a6 and a5.
- `frag_move_and_andi_lsr_rte`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then masks d0 with a fixed memory address, then masks d0 with 1920, then copies d0 to a fixed memory address (2 times in a row), then shifts d0 right by 7, then copies d0 to a fixed memory address, then copies the top of the stack to d0, then returns from the exception.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_large_block_to_memory`: Copies a large block of longwords from a source pointer into low memory in one loop, then calls the follow-up routine and returns the byte it produces.
- `copy_memory_blocks`: The routine checks a value at a pointer, copies a block of bytes from a source to a destination, and then copies a second block of bytes between different memory locations.
- `decode_packed_stream_loop`: Main unpacking loop for a flagged bit stream: it reads a flag bit, copies a backward run of earlier output when the flag is set, and repeats until the output pointer reaches its limit, calling the bit readers for each decision.
- `decrement_counter`: The routine decrements a local register or variable a fixed number of times before returning.
- `check_conditional_bits`: Returns immediately if the 31st bit of a 32-bit value is set or if the 0th bit of a 16-bit value is clear; otherwise it returns.
- `unpack_bit_stream`: The routine processes a bit stream by checking a flag bit and either copying a value from a pointer or updating a value using a bit-shifted or modified bitmask.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_routine`: An empty routine that does nothing and returns.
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
- `return_nothing`: the routine is empty and performs no operations before returning.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_20`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_21`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_22`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_23`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `validate_input_character`: Checks if a byte value from memory is between 'P' and 'V', then processes it to determine a new value for another memory location based on comparison results.
- `frag_move_rts`: Short code fragment that copies 6 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_memory_block_forward`: Copies 10 longwords from one memory area to another, with conditional logic that selects different source and destination addresses based on a global variable's value.
- `copy_memory_block_reverse`: Copies 10 longwords from one memory area to another in reverse order, with conditional logic that selects different source and destination addresses based on a global variable's value.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_rendering_data`: Initializes various rendering parameters including clearing memory areas, setting up data structures for graphics processing, and copying sprite information from a lookup table.
- `setup_structure_values`: Clears memory locations in a structure, sets specific values at offsets within that structure, and then fills another section of memory with data using a loop with a counter.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `handle_input_interrupt`: Saves processor registers to memory, reads from a hardware port, checks bit states to determine interrupt handling paths, and manages system interrupts through register writes.
- `frag_move_not_ror_jsr_bra`: Short code fragment that copies the memory at an offset from a0 to d0, then inverts d0, then rotates d0 right by 1, then calls another routine, then jumps to another point in the code.
- `clear_interrupt_and_return`: Clears bit 6 of a byte at offset e00 from a pointer in a0, writes a 16-bit value to the interrupt request register, restores registers from memory, and returns from an interrupt.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_movea_clr_addq_rts`: Short code fragment that copies 1 to a fixed memory address, then copies 44154 to a3, then copies a fixed memory address to d3, then clears an indexed entry from a3, then clears a fixed memory address, then adds 1 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts_2`: Short code fragment that copies 69740 to a fixed memory address, then copies 13808 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movea_move_addq_jsr_rts`: Short code fragment that copies an address to a0, then copies a fixed memory address to d0, then adds 1 to d0, then calls another routine, then copies an address to a0, then copies a fixed memory address to d0, then calls another routine, then returns.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.
