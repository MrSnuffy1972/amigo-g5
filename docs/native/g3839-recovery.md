# Game 3839 (GoofysRailwayExpress v1.0 2473): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03839). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1120399 top-level bytes in 40 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 2 of 2 units identical (bytes and relocations), 7 raw-word lines |
| Functions named and described | pass, 343 of 343 named (0 author symbols), 343 of 343 described (141 by rule, 122 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 0 of 0 (0.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 8719 of 8719 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 405547 |
| code | 32184 |
| data | 682606 |
| padding | 62 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 466 | 29 |
| main | 4 | 8636 | 314 |

## Cases handled

- GoofysRailwayExpress_v1.0_2473/GoofysRailwayExpress_v1.0_2473.hdf: hard-disk image (AmigaDOS OFS, 1280 blocks): its filesystem parses and all 38 files in it are byte-identical to the extracted tree GoofysRailwayExpress_v1.0_2473_hdf, which is recovered file by file; no block outside the filesystem holds data
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate+address

## Cracktros (kept, not protection)

- none

## Copy protection found

- `process_disk_operation` (game.slave): Handles disk-related operations including reading from hardware registers and performing mathematical calculations on data. Kind: disk hardware check. Pass path: DSKLEN and DSKPTH registers are validated to ensure proper disk hardware configuration before proceeding with normal operation.

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `call_library_vector_30_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `compare_structure_data`: Compares byte sequences from two structures and updates a pointer based on the comparison result.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a location in the code into a6, then copies d0 to the memory at a6, then loads the address of a fixed memory address into a6, then returns.
- `frag_move_jmp`: Short code fragment that copies a location in the code to a fixed memory address, then jumps to the address in a0.
- `frag_move_rts_2`: Short code fragment that copies the memory at an offset from a0 to d0, then copies d0 to the memory at an offset from a6, then returns.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_moveq_move_cmpi_beq_rts`: Short code fragment that loads 4 into d0, then copies a location in the code to d1, then compares d1 with an address, then branches if the last result was zero, then loads 1 into d0, then returns.
- `initialize_object_fields`: Initializes object fields with default values and sets up pointers to related data structures.
- `tiny_addq_rts`: Small routine of 2 instructions that adds 8 to a7, then returns.
- `frag_move_beq_rts`: Short code fragment that copies a0 to d0, then branches if the last result was zero, then copies a1 to d0, then branches if the last result was zero, then copies the memory at an offset from a0 to the memory at an offset from a1, then returns.
- `update_bit_flags`: Performs bitwise operations on flags and updates a global bit field based on the results.
- `process_disk_operation`: Handles disk-related operations including reading from hardware registers and performing mathematical calculations on data.
- `frag_neg_move_ori_btst_bchg_seq_rts`: Short code fragment that negates the memory at an offset from a1, then copies d0 to d7, then merges 2 into d0, then tests bit d1 of d4, then merges 0 into d0, then flips bit 7 of the memory at an offset from a3, then sets d0 if the last result was zero, then returns.
- `frag_moveq_move_btst_seq_addi_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a3 to d1, then copies a location in the code to d0, then tests bit d1 of d0, then sets d0 if the last result was zero, then copies d0 to the memory at an offset from a1, then adds 44 to the top of the stack, then returns.
- `frag_move_addi_rts_2`: Short code fragment that copies a location in the code to the stack, then adds an address to the top of the stack, then returns.
- `recursive_flag_toggle`: Toggles a flag bit recursively while incrementing a counter, then calls itself to continue the process.
- `frag_move_bra_3`: Short code fragment that copies 65537 to d1, then jumps to another point in the code.
- `frag_tst_bmi_move_rts`: Short code fragment that tests d2, then branches if the last result was negative, then copies an indexed entry from a0 to d3, then copies d3 to d1, then returns.
- `frag_move_bra_4`: Short code fragment that copies 280 to d1, then jumps to another point in the code.
- `frag_clr_moveq_lea_move_rts`: Short code fragment that clears the memory at an offset from a1, then loads 12 into d4, then loads the address of a location in the code into a6, then copies a4 to the memory at a6, then loads the address of a location in the code into a6, then returns.
- `frag_cmpa_beq_jmp`: Short code fragment that compares a4 with a location in the code, then branches if the last result was zero, then jumps to another point in the code.
- `frag_lea_movem_move_tst_beq_bsr_jmp`: Short code fragment that loads the address of the memory at an offset from a5 into a6, then saves registers on the stack, then copies the memory at a1 to d0, then tests d1, then branches if the last result was zero, then calls another routine, then restores saved registers from the stack, then calls another routine, then jumps to the address in a6.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a3, then copies a3 to the memory at an offset from a3, then loads the address of a location in the code into a3, then copies a3 to d1, then returns.
- `frag_move_addi_rts`: Short code fragment that copies a location in the code to the stack, then adds 32 to the top of the stack, then returns.
- `parse_and_compare_string`: Processes a string from a table, skipping colons and forward slashes, then compares the resulting substring with entries in another table while converting lowercase letters to uppercase during the comparison.
- `frag_movea_move_bra`: Short code fragment that copies a1 to a0, then copies d2 to d0, then jumps to another point in the code.
- `compare_string_with_table`: Compares a string from a buffer with entries in a table, converting lowercase letters to uppercase during the comparison.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.

### main

- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `process_directory_entry`: Processes a directory entry by reading data from a buffer, constructing a path string, and updating global variables with file information.
- `process_message_chain`: Processes a chain of messages by calling several library functions and handling different message types based on global variable pointers.
- `frag_lea_jsr_rts`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then calls another routine, then loads the address of the memory at an offset from a4 into a0, then calls another routine, then returns.
- `frag_lea_moveq_jsr_move_beq_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads 0 into d0, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `call_library_function_4`: Calls a library function using a value from a table and passes a pointer and a constant as arguments.
- `call_two_routines_with_table_values`: Stores two values from a table into global variables, then calls another routine with a pointer and two constants, followed by another routine with that same pointer.
- `empty_c_function`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `extract_bit_pattern`: Extracts a bit pattern from a byte value and performs bitwise operations to determine a conditional result.
- `increment_counter_and_update`: Increments a byte counter at a global address, masks it with 3, and branches to a label if the result is zero.
- `update_object_property`: Calls a routine with a pointer from a global variable, sets a byte counter at another global address to zero, and calls another routine if the counter is not zero and less than 2.
- `update_game_state`: Loads a value from a global variable, stores it in a local register, and conditionally calls another routine with an immediate value if the loaded value is greater than one.
- `open_graphics_and_intuition`: Opens the graphics and intuition libraries by name through a library call and stores their base pointers in global variables.
- `empty_c_function_2`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `empty_c_function_3`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `setup_graphics_and_audio`: Initializes graphics and audio subsystems by opening libraries, allocating memory for audio structures, and setting up data pointers.
- `run_setup_and_global_call`: Calls one routine with no arguments, then calls a second routine with the address of a global variable, and returns.
- `frag_link_movea_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to a0, then copies the memory at an offset from a0 to the memory at an offset from a5, then copies the memory at an offset from a5 to a1, then copies the memory at an offset from a1 to a0, then copies a0 to d0, then removes the stack frame held in a5, then returns.
- `copy_sixteen_words`: Obtains a destination pointer from an unnamed routine, then copies sixteen 16-bit words from the source table into it.
- `execute_multiple_indirects`: The routine performs several indirect calls using a combination of a parameter, a global variable, and library function offsets.
- `frag_link_pea_jsr_addq_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 4 to a7, then copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then calls another routine, then removes the stack frame held in a5, then returns.
- `initialize_structure_with_values`: Initializes a structure with various values, performs calculations on data registers, and populates array elements with computed results.
- `call_library_functions_with_data`: The routine calls several library functions using various offsets and data extracted from a structure passed in a register.
- `update_position_bounds`: Updates position coordinates with boundary checks and clamps values within predefined limits, storing results in a structure.
- `setup_blitter`: Configures multiple blitter control registers with specific values, including setting up source and destination pointers from stack parameters, and initializes blitter size and control words.
- `update_sprite_position`: Updates sprite position coordinates with boundary checks, clamps values within limits, and configures bit-block transfer registers for rendering.
- `iterate_string_offset`: Iterates through a string table using a counter from a global variable, accumulates byte values from the table, and returns the final accumulated address plus one.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `update_sprite_coordinates`: Calculates and updates sprite position coordinates based on input parameters and state flags, then performs multiple rendering calls with specific position adjustments and boundary checks.
- `process_sprite_coordinates`: Calculates and updates sprite position coordinates with boundary checks, calls rendering routines with specific parameters, and manages sprite state variables.
- `initialize_visual_effect`: Calls library functions with global variable addresses and fixed values, then clears a byte counter at a global address to initialize visual effects.
- `frag_clr_pea_jsr_lea_rts`: Short code fragment that clears the stack, then pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then loads the address of the memory at an offset from a7 into a7, then returns.
- `frag_clr_pea_move_jsr_lea_rts`: Short code fragment that clears the stack, then pushes the address of a fixed memory address onto the stack, then copies a fixed memory address to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then returns.
- `convert_string_to_number`: Processes characters from a string, converts them to numeric values using fixed-point arithmetic, and accumulates the results into a short integer.
- `process_input_values`: Reads a word value from offset 10 and a byte value from offset 15 of the structure, passes them to another routine, then stores the word result back to offset 4 of the structure.
- `handle_movement_update`: Updates position coordinates in the structure based on movement parameters and calls a library function with calculated values, while also handling conditional state changes for movement direction.
- `update_position_coordinates`: Reads position and movement data from a structure, extends signed words to longs, passes multiple values on the stack to another routine, updates a long value in the structure, and then calls a routine to handle movement updates.
- `update_sprite_rendering_state`: Updates sprite rendering parameters including coordinates and state flags, calls multiple library functions for different rendering operations, and manages string-based rendering calculations.
- `handle_collision_detection`: Loads data from a table through a pointer, performs arithmetic operations on coordinates and dimensions, calls another routine with calculated values, and updates position coordinates based on the results.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `skip_whitespace_and_parse_token`: Skips leading whitespace in a text buffer and extracts the next token until a space, null terminator, or specific marker is encountered, storing the result in a local array.
- `parse_text_token`: Extracts characters from a text buffer until a space, null terminator, or specific marker is encountered, stores the result in a local array, and processes the parsed token.
- `parse_text_buffer`: Processes characters from a text buffer, storing them in a local array until encountering a space, null terminator, or specific marker.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `process_string_input`: Parses string parameters using a routine, stores the result in memory, then calls another routine with the parsed values and the stored result.
- `update_position_coordinates_3`: Reads movement data from a table using an index from the structure, updates position coordinates in the structure, and performs fixed-point arithmetic on the coordinates before calling another routine with the updated values.
- `parse_token_and_call`: Extracts a byte from a structure at offset 11 of the frame pointer, passes it as a parameter to another routine along with a global table address, then retrieves another value from the same structure and passes it as a second parameter to the same routine.
- `process_string_input_2`: Parses string parameters using a routine, stores the result in memory, then calls another routine with the parsed values and the stored result.
- `format_number_buffer`: Writes digits of a 32-bit value into a buffer while maintaining a position counter, and clears a table entry when the value is zero.
- `update_number_buffer`: Updates a number buffer by incrementing a position counter and writing digits to memory while performing arithmetic operations on 32-bit values.
- `clear_table_entry`: The routine stores a zero byte into a memory location computed as the sum of an uninitialized pointer and an offset, effectively clearing a single table entry, then returns without further operations.
- `frag_link_movea_move_tst_beq_addq_bra`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to a0, then copies the memory at a0 to d0, then tests d0, then branches if the last result was zero, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_movea_move_tst_beq_addq_bra`: Short code fragment that copies the memory at an offset from a5 to a0, then copies the memory at a0 to d0, then tests d0, then branches if the last result was zero, then copies the memory at an offset from a5 to a1, then copies d0 to the memory at a1, then adds 1 to the memory at an offset from a5 (2 times in a row), then jumps to another point in the code.
- `clear_table_entry_2`: The routine stores a zero byte into a memory location computed as the sum of an uninitialized pointer and an offset, effectively clearing a single table entry, then returns without further operations.
- `initialize_game_state_2`: Saves a byte from a global variable, clears the global variable, calls multiple routines with various parameters including fixed values and data from the frame pointer, then restores the saved byte to the global variable.
- `update_position_coordinates_2`: Processes input values, performs arithmetic calculations on position data, and stores the results in global variables.
- `adjust_coordinates`: Calculates adjusted coordinates by dividing a value by two and subtracting it from another value.
- `frag_link_move_ext_jsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to d0, then sign-extends d0, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a5, then returns.
- `handle_collision_response`: Processes collision responses by loading data from a table, performing arithmetic operations on coordinates and dimensions, then calling a library function with calculated parameters when collision conditions are met.
- `decrease_effect_parameters`: Processes a table of word values by decrementing specific bit fields, combining the results with bitwise OR operations, and updating the table through repeated iterations until all values reach zero.
- `call_library_function`: Calls a library function using a base address stored in a global variable.
- `process_collision_data`: Loads coordinates and parameters from a structure, then calls two library functions with different parameter combinations to handle collision detection and response.
- `call_library_function_2`: Calls a library function using a base address stored in a global variable.
- `call_library_function_3`: Calls a library function using a base address stored in a global variable.
- `conditional_library_call`: Performs a conditional check on a byte value in the structure, then calls a library function with either a value of 1 or 0 depending on whether the condition is met.
- `frag_link_movea_move_jsr_addq_unlk_rts_2`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to a0, then copies the memory at an offset from a0 to the stack, then copies the memory at an offset from a5 to a0, then copies the memory at an offset from a0 to the stack, then calls another routine, then adds 8 to a7, then removes the stack frame held in a5, then returns.
- `copy_and_clear_data`: Copies data from two source tables into a destination area while clearing specific memory locations, then performs a second copy operation with data movement between the tables.
- `calculate_collision_rectangles`: Reads coordinates and dimensions from a structure, performs arithmetic operations to calculate rectangle parameters, and invokes a drawing routine with the computed values.
- `process_game_event`: Handles game events based on a state value by calling different routines with specific parameters, performing conditional logic and arithmetic operations.
- `perform_collision_check`: Loads coordinate data from a table, performs multiplication and division operations on the values, and compares the results to determine if a collision occurred between two objects.
- `process_collision_response`: Loads collision data from a table, adjusts coordinates and dimensions based on comparison conditions, and calls another routine with calculated parameters when specific collision thresholds are met.
- `read_joystick_input`: Reads joystick input from a hardware register, processes bit patterns to determine button states, and returns one of two constant values based on the input.
- `compare_joystick_directions`: The routine compares bits within a global variable to determine if joystick directions have changed and returns a constant value based on the result.
- `update_position_bounds_2`: Updates position coordinates with boundary checks, clamps values within defined limits, and manages a global counter that increments or resets based on conditions.
- `frag_move_movem_unlk_rts`: Short code fragment that copies 8 to a fixed memory address, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `frag_link_movea_move_unlk_rts_2`: Short code fragment that creates a stack frame in a5, then copies a fixed memory address to a0, then copies the memory at an offset from a0 to d0, then removes the stack frame held in a5, then returns.
- `frag_link_movea_move_unlk_rts_3`: Short code fragment that creates a stack frame in a5, then copies a fixed memory address to a0, then copies the memory at an offset from a0 to d0, then removes the stack frame held in a5, then returns.
- `process_controller_input`: Reads controller input from a hardware register, performs bitwise operations to determine button states, and calls library functions with specific parameters.
- `check_global_change`: Calls a library function and returns true if a global variable's value changed during the call.
- `frag_moveq_move_jsr_addq_tst_beq_rts`: Short code fragment that loads 69 into d0, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then tests d0, then branches if the last result was zero, then loads 1 into d0, then returns, then loads 0 into d0, then returns.
- `frag_link_move_andi_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies a fixed memory address to d0, then masks d0 with 255, then removes the stack frame held in a5, then returns.
- `frag_link_move_lsr_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies a fixed memory address to d0, then copies d0 to the memory at an offset from a5, then shifts d0 right by 8, then removes the stack frame held in a5, then returns.
- `update_and_compare_counter_2`: Updates a 16-bit value in a local variable based on a comparison with another value, then performs sign extension and conditional updates to manage counter states.
- `update_and_compare_counter`: Updates a 16-bit value in a local variable based on a comparison with another value, then performs sign extension and conditional updates to the same local variable.
- `validate_and_update_counter`: Checks if a signed 16-bit value at offset 10 of the stack frame is less than 127, then performs sign extension and comparison with another value at offset 14 before updating a counter at offset -2.
- `frag_move_ext_tst_bpl_neg_bra`: Short code fragment that copies the memory at an offset from a5 to d0, then sign-extends d0, then tests d0, then branches if the last result was not negative, then negates d0, then jumps to another point in the code.
- `frag_move_ext_cmp_ble_unlk_rts`: Short code fragment that copies the memory at an offset from a5 to d0, then sign-extends d0, then copies the memory at an offset from a5 to d1, then sign-extends d1, then compares d0 with d1, then branches if the comparison was less or equal, then copies 65486 to the memory at an offset from a5, then copies the memory at an offset from a5 to d0, then removes the stack frame held in a5, then returns.
- `check_controller_states`: Repeatedly reads controller input states and performs conditional jumps based on the returned values.
- `frag_jsr_move_rts`: Short code fragment that calls another routine (2 times in a row), then copies 32 to a fixed memory address, then calls another routine, then returns.
- `frag_jsr_move_rts_2`: Short code fragment that calls another routine (2 times in a row), then copies 32800 to a fixed memory address, then calls another routine, then returns.
- `decrement_counter_loop`: Loads a byte value from offset 11 of a local structure, initializes a counter with this value, and enters a loop that decrements the counter while calling another routine.
- `validate_position_bounds`: Reads multiple values from memory locations and compares them against coordinate parameters.
- `update_digit_buffer_2`: Updates a digit buffer at a memory location pointed to by a5+8, incrementing a counter at a5+8 and storing ASCII '0' characters.
- `update_digit_buffer`: Updates a digit buffer at a memory location pointed to by a5+8, incrementing a counter at a5+8 and storing ASCII '0' characters.
- `clear_table_entry_3`: The routine stores a zero byte into a memory location computed as the sum of an uninitialized pointer and an offset, effectively clearing a single table entry, then returns without further operations.
- `manage_collision_objects`: Manages collision objects by checking a value in the structure, then either calling library functions with specific parameters or recursively calling itself with values 0 and 1 to handle different object states.
- `process_and_clear_entries`: Processes entries in a data structure by calling another routine with specific parameters, clears the processed entry's value, and manages a loop counter that decrements until zero.
- `frag_move_bsr_addq_unlk_rts`: Short code fragment that copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a5, then returns.
- `frag_link_cmpi_bge_movea_adda_move_tst`: Short code fragment that creates a stack frame in a5, then compares the memory at an offset from a5 with 2, then branches if the comparison was greater or equal, then copies the memory at an offset from a5 to a0, then adds 959 to a0, then copies the memory at a0 to d0, then tests d0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_move_tst_bne_unlk_rts`: Short code fragment that copies a fixed memory address to d0, then tests d0, then branches if the last result was not zero, then copies a fixed memory address to d0, then tests d0, then branches if the last result was not zero, then removes the stack frame held in a5, then returns.
- `initialize_object_properties`: Initializes object properties by calculating offsets, copying data between memory locations, and setting various structure fields including coordinates and flags.
- `frag_link_movea_adda_clr_move_bsr_addq`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to a0, then adds 953 to a0, then clears the memory at a0, then copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a5, then returns.
- `update_object_properties`: Loads object data from a table using an index, increments a counter at the table entry, reads a word value from the loaded address, stores it in multiple locations within the routine's stack frame, and then calls another routine with several parameters.
- `initialize_object_data`: Copies data from a structure to a table entry using an index, reads word values from the source structure, stores them in multiple locations within the routine's stack frame, sets specific bytes in the structure to fixed values, and then calls another routine with several parameters.
- `process_and_clear_entry`: Accesses a table entry at an offset calculated from a parameter, calls another routine with the entry's contents if it's not zero, then clears the entry's value before returning.
- `iterate_and_process_entries`: Iterates through entries in a table up to ten times, calls another routine with each non-zero entry's contents, clears the entry's value, and increments a counter after processing.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `initialize_game_state`: Initializes game coordinates and parameters by loading values from a structure, performing arithmetic operations on them, and storing the results back to the structure.
- `frag_movea_move_clr_jsr_addq_rts`: Short code fragment that copies a fixed memory address to a0, then copies 9 to the memory at an offset from a0, then copies a fixed memory address to a0, then clears the memory at an offset from a0, then copies a fixed memory address to the stack, then calls another routine, then adds 4 to a7, then returns.
- `frag_movea_move_clr_jsr_addq_rts_2`: Short code fragment that copies a fixed memory address to a0, then copies 9 to the memory at an offset from a0, then copies a fixed memory address to a0, then clears the memory at an offset from a0, then copies a fixed memory address to the stack, then calls another routine, then adds 4 to a7, then returns.
- `frag_link_clr_cmpi_bge_jsr_addq_bra_unl`: Short code fragment that creates a stack frame in a5, then clears the memory at an offset from a5, then compares the memory at an offset from a5 with 250, then branches if the comparison was greater or equal, then calls another routine, then adds 1 to the memory at an offset from a5, then jumps to another point in the code, then removes the stack frame held in a5, then returns.
- `frag_link_movea_move_jsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies a fixed memory address to a0, then copies 14 to the memory at an offset from a0, then copies a fixed memory address to the stack, then calls another routine, then adds 4 to a7, then copies a fixed memory address to a0, then copies the memory at an offset from a0 to d0, then removes the stack frame held in a5, then returns.
- `set_value_and_get_long_alt`: Writes a different word to a table, calls a library function, and returns a long value from that table.
- `set_value_and_get_long_alt_2`: Writes a different word to a table, calls a library function, and returns a long value from that table.
- `update_cached_value_if_changed`: Reads a value from an unnamed routine and, when it differs from a stored global, passes it to a second unnamed routine and stores the value returned by a third.
- `update_cached_value_if_changed_2`: Reads a value from an unnamed routine and, when it differs from a stored global, passes it to a second unnamed routine and stores the value returned by a third.
- `set_audio_parameter`: Sets a fixed value of 14 at an offset in a memory region, then calls another routine with a specific address before returning a value from that same memory region.
- `increment_counter_loop`: Calls another routine and stores its result, performs conditional logic based on the result, increments a local counter, and continues looping until the result becomes zero.
- `loop_and_set_byte`: Iterates through a loop calling another routine and updates a global variable with a constant byte value.
- `read_byte_from_buffer`: Checks if a global flag is set, reads data from a memory region using a buffer index, updates the buffer index, and returns a byte value from either the main or alternative buffer.
- `update_data_buffer`: Updates a data buffer by reading from a memory region, performing arithmetic operations on values, and managing flags based on the read data.
- `process_game_data_2`: Processes game data by reading from a buffer, updating memory locations, and calling library functions with specific parameters based on conditional logic.
- `initialize_railway_data_3`: Initializes railway data structures by reading from a buffer, processing tile information, and setting up pointers and counters for each railway segment.
- `process_game_data`: Iterates through a table of game objects, calculates memory offsets for each entry, copies byte sequences with bit manipulation, and updates pointers and counters in the table entries while managing memory allocation for game objects.
- `initialize_railway_data_4`: Initializes railway-related data by copying sixteen-word tables from a source buffer into allocated memory, setting up global variables for data processing, and preparing structures for subsequent game logic operations.
- `process_game_data_3`: Processes game data by reading from a buffer, updating memory locations, and calling library functions with specific parameters based on content.
- `modify_text_buffer`: Modifies character values in a text buffer by applying a constant offset and writes results to another memory location.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `audio_buffer_setup`: Sets up audio buffer pointers, processes data from a memory region, calculates addresses for audio registers, clears audio volume registers, and stores a byte value to a global variable.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `update_audio_channels`: Increments a global counter and processes audio channel states based on flags, updating DMA registers for audio output.
- `process_command_branch`: Processes a command byte from a structure, extracts its lower four bits, and branches to different handling routines based on the value.
- `conditional_branch_table`: Compares a fixed memory value with several constants and branches to different locations based on the comparison results, returning immediately if no match is found.
- `frag_clr_move_lsr_bra`: Short code fragment that clears d0, then copies the memory at an offset from a6 to d0, then shifts d0 right by 4, then jumps to another point in the code.
- `frag_clr_move_andi_bra`: Short code fragment that clears d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies the memory at an offset from a6 to d2, then jumps to another point in the code.
- `frag_lsl_clr_move_lea_cmp_beq_addq_bra`: Short code fragment that shifts d0 left by 1, then clears d1, then copies the memory at an offset from a6 to d1, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to d2, then compares d1 with the memory at a0, then branches if the last result was zero, then adds 2 to a0, then jumps to another point in the code.
- `frag_move_rts`: Short code fragment that copies d2 to the memory at an offset from a5, then returns.
- `frag_bsr_clr_move_andi_add_cmpi_bmi_rts`: Short code fragment that calls another routine, then clears d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then adds d0 to the memory at a4, then compares the memory at a4 with 856, then branches if the last result was negative, then copies 856 to the memory at a4, then copies the memory at a4 to the memory at an offset from a5, then returns.
- `frag_bsr_clr_move_andi_sub_cmpi_bpl_rts`: Short code fragment that calls another routine, then clears d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then subtracts d0 from the memory at a4, then compares the memory at a4 with 113, then branches if the last result was not negative, then copies 113 to the memory at a4, then copies the memory at a4 to the memory at an offset from a5, then returns.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `set_flag_bit_from_command`: Sets bit value 2 of a global variable from bit zero of a command byte, leaving the other bits unchanged.
- `store_masked_byte`: Extracts the lower four bits from a byte at a memory location and stores the result in a global variable.
- `frag_cmpa_bne_lea_rts`: Short code fragment that compares a6 with 454, then branches if the last result was not zero, then loads the address of a fixed memory address into a4, then returns.
- `frag_cmpa_bne_lea_rts_2`: Short code fragment that compares a6 with 478, then branches if the last result was not zero, then loads the address of a fixed memory address into a4, then returns.
- `frag_cmpa_bne_lea_rts_3`: Short code fragment that compares a6 with 502, then branches if the last result was not zero, then loads the address of a fixed memory address into a4, then returns.
- `frag_lea_rts`: Short code fragment that loads the address of a fixed memory address into a4, then returns.
- `setup_audio_dma`: Configures DMA parameters for audio channels by calculating memory addresses using a lookup table, copying data to structures, and enabling DMA channels.
- `setup_dma_parameters`: Sets up DMA parameters by calculating memory addresses using a lookup table, copying data from those locations to a structure, and updating DMA control registers.
- `dma_setup_and_update`: Updates DMA control registers with calculated values, enables DMA channels, calls another routine, and updates memory locations with values from a data structure before returning.
- `read_file_and_update`: Reads data from a file handle, updates memory locations with the read content, and performs file position adjustments using library calls.
- `initialize_counter`: Initializes a counter variable to a specific value and calls several routines while decrementing the counter until it reaches zero.
- `increment_counter`: Increments a counter variable until it reaches a threshold value, then calls several routines and loops back to continue incrementing.
- `generate_character_output`: Generates character output by iterating through a series of conditions, calling another routine for each condition, and storing the result in a memory location.
- `calculate_coordinates`: Performs arithmetic operations on coordinate values from a structure, calculates adjusted coordinates, and calls a routine with multiple parameter combinations.
- `process_position_data`: Processes position data from a structure, performs calculations to determine new coordinates, and calls a routine with various parameter combinations.
- `load_railway_flag`: Reads a character from a global variable, validates it as a digit between '1' and '5', uses the adjusted value as an index to access a table, and stores the resulting byte into another global variable.
- `process_menu_selection`: Handles menu navigation by reading input states, updating selection indices, and managing display updates for a multi-option interface.
- `validate_input_sequence`: Validates a sequence of input values against expected criteria, updating a counter and returning a status flag based on matching conditions.
- `initialize_railway_data_5`: Initializes railway data structures by reading tile information from a buffer, setting up pointers and counters for each rail segment, and configuring sprite positions based on calculated coordinates.
- `initialize_railway_data`: Initializes railway-related data structures by setting up multiple global variables with specific values based on loop iterations and conditional checks, then performs a series of assignments and calculations involving global variables and table lookups.
- `process_railway_tile`: Reads railway tile data from global variables, processes it through multiple routines with different parameters, and updates railway structure pointers based on indexed offsets.
- `update_pixel_data_block`: Updates pixel data by copying from source to destination addresses calculated using a counter, performing bit operations on the data, and calling another routine with calculated parameters.
- `update_pixel_data`: Updates pixel data by reading from a source address calculated using a counter and writing to a destination address, then increments the counter and repeats until the counter reaches a specified limit.
- `frag_moveq_move_add_subq_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a5 to d0, then adds d0 to the memory at an offset from a5, then subtracts 1 from the memory at an offset from a5, then jumps to another point in the code.
- `frag_moveq_move_jsr_addq_movem_unlk_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a5 to d0, then copies d0 to the stack, then copies the memory at an offset from a5 to the stack, then calls another routine, then adds 8 to a7, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `initialize_bit_table`: Initializes a lookup table for bit-reversed values of bytes from 0 to 255, storing each reversed byte at an offset in a global memory area.
- `update_counter_loop`: Updates a counter value in memory by incrementing it and calling another routine until reaching a specified limit.
- `frag_move_jsr_addq_unlk_rts`: Short code fragment that copies 256 to the stack, then copies a fixed memory address to the stack, then calls another routine, then adds 8 to a7, then removes the stack frame held in a5, then returns.
- `update_railway_data`: Updates railway-related data based on input parameter, modifying global variables and handling conditional logic for different states.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `update_railway_counters`: Decrements a railway counter at a calculated offset, increments another counter, and stores the result in a local variable.
- `decrement_railway_counters`: Decrements two railway-related counters and stores the result of the second decrement in a global variable.
- `frag_move_ext_asl_movea_adda_addq_bra`: Short code fragment that copies the memory at an offset from a5 to d0, then sign-extends d0, then shifts d0 left by 2, then copies d0 to a0, then adds 1552 to a0, then copies the memory at a0 to a1, then adds 2 to the memory at a0, then copies the memory at a1 to the memory at an offset from a5, then jumps to another point in the code.
- `update_railway_state`: Reads a global variable, updates railway data based on its value, and modifies another global variable.
- `frag_move_ext_asl_movea_adda_addq_bra_2`: Short code fragment that copies the memory at an offset from a5 to d0, then sign-extends d0, then shifts d0 left by 2, then copies d0 to a0, then adds 1552 to a0, then adds 2 to the memory at a0, then jumps to another point in the code.
- `update_railway_state_2`: Updates railway data based on input parameter, modifying global variables and handling conditional logic for different states.
- `update_railway_state_5`: Reads a railway state value from a table using an index, compares it with another value, and updates the table entry based on the comparison result.
- `update_railway_state_3`: Updates railway-related data based on input parameter, modifying global variables and handling conditional logic for different states.
- `frag_move_ext_asl_movea_adda_bra`: Short code fragment that copies 20 to a fixed memory address, then copies the memory at an offset from a5 to d0, then sign-extends d0, then shifts d0 left by 1, then copies d0 to a0, then adds 1592 to a0, then copies the memory at a0 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_tst_beq_move_ext_asl_movea_adda_su`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies the memory at an offset from a5 to d0, then sign-extends d0, then shifts d0 left by 2, then copies d0 to a0, then adds 1552 to a0, then subtracts 2 from the memory at a0, then jumps to another point in the code.
- `update_railway_state_4`: Updates railway data based on input parameter, modifying global variables and handling conditional logic for different states.
- `initialize_railway_state`: Initializes railway-related data by setting specific global variables to -1, clears a counter, and updates values in a table based on input parameters.
- `update_railway_position`: Updates railway position data based on comparison between two values, modifying global variables and handling conditional logic for different states.
- `frag_move_ext_asl_movea_adda_addq_bra_3`: Short code fragment that copies the memory at an offset from a5 to d0, then sign-extends d0, then shifts d0 left by 2, then copies d0 to a0, then adds 1552 to a0, then adds 2 to the memory at a0, then jumps to another point in the code.
- `update_railway_position_2`: Updates railway position data based on comparison between two values, modifying global variables and handling conditional logic for different states.
- `frag_move_ext_asl_movea_adda_addq_bra_4`: Short code fragment that copies the memory at an offset from a5 to d0, then sign-extends d0, then shifts d0 left by 2, then copies d0 to a0, then adds 1552 to a0, then adds 2 to the memory at a0, then jumps to another point in the code.
- `reset_railway_states`: Initializes multiple railway-related global variables to zero, then updates specific variables based on conditional checks involving another global variable's value and a fixed memory address.
- `frag_move_bra_2`: Short code fragment that copies 50 to a fixed memory address, then copies 74 to a fixed memory address, then jumps to another point in the code.
- `frag_clr_tst_bne_move_moveq_bra`: Short code fragment that clears a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then copies 74 to a fixed memory address, then loads 50 into d0, then copies d0 to a fixed memory address (4 times in a row), then jumps to another point in the code.
- `initialize_railway_data_2_2`: Loads and processes railway-related data from tables using indices from the stack, then sets multiple global variables to zero before branch.
- `initialize_railway_data_2`: Loads and processes railway-related data from tables using indices from the stack, then sets multiple global variables to zero before branching to a loop.
- `validate_position`: Checks if a position value is within valid bounds by comparing it against values read from global variables, and updates several game state variables when the condition is met.
- `accumulate_values`: Accumulates calculated values in a loop while maintaining counters and updating memory locations based on comparison results between computed values and thresholds.
- `frag_move_add_unlk_rts`: Short code fragment that copies the memory at an offset from a5 to d0, then adds d0 to the memory at an offset from a5, then copies the memory at an offset from a5 to d0, then removes the stack frame held in a5, then returns.
- `update_tile_properties`: Updates tile-related properties by reading from memory tables, performing arithmetic operations on values, and modifying data based on conditional checks and bit manipulations.
- `update_object_state`: Processes object state changes by checking controller input, updating flags and counters, and managing object properties based on conditional logic.
- `initialize_railway_system`: Initializes railway data structures by setting up global variables with specific values based on loop iterations and conditions, then processes railway tile information to configure pointers and counters for each rail segment.
- `wait_for_vblank`: Waits for vertical blanking interval by polling hardware registers until specific conditions are met, then enables or disables interrupts accordingly.
- `parse_command_string`: Parses a space, tab, or newline-delimited string into a table of pointers, supporting quoted segments by replacing the closing quote with a null terminator.
- `copy_string_segment`: Copies a sequence of characters from a source to a destination, ensuring the result is null-terminated.
- `traverse_callback_list`: Iterates through a linked list of structures and calls another routine if specific bitmask conditions are met within the structure, then calls another routine with a parameter.
- `check_and_set_flag`: Checks if a global variable is zero, and if so, calls another routine with specific parameters and stores the result.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `execute_callback_chain`: Iterates through a list of pointers and executes a routine for each non-zero entry that meets a specific bitmask condition, then calls another routine with two parameters.
- `frag_link_tst_beq_jsr_move_addq_moveq_u`: Short code fragment that creates a stack frame in a5, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then loads 0 into d0, then removes the stack frame held in a5, then returns.
- `frag_movea_cmpi_bne_subq_suba_move_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then compares the memory at a0 (advancing a0) with 0, then branches if the last result was not zero, then subtracts 1 from a0, then subtracts the memory at an offset from a7 from a0, then copies a0 to d0, then returns.
- `handle_io_error`: Checks a bitmask status and attempts to process a string buffer, potentially calling an error routine and updating a global variable if an error occurs.
- `allocate_memory_block`: Allocates a memory block by calling a library function, stores the result in a local variable, and updates global pointers if the allocation succeeds.
- `update_offset_pointer`: Retrieves a value from a pointer offset, adds a constant to another value at an offset, and stores the result back into a memory location.
- `frag_link_move_bsr_addq_tst_beq_unlk_rt`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then copies d0 to the memory at an offset from a5, then tests d0, then branches if the last result was zero, then removes the stack frame held in a5, then returns.
- `frag_movea_move_unlk_rts`: Short code fragment that copies an address to a0, then copies a0 to d0, then removes the stack frame held in a5, then returns.
- `initialize_memory_blocks`: Clears multiple global variables to zero and performs memory allocation calculations before calling another routine, then returns a negative value if the allocation fails.
- `frag_move_jsr_addq_moveq_movem_unlk_rts`: Short code fragment that copies d7 to the stack, then copies a4 to the stack, then calls another routine, then adds 8 to a7, then loads 0 into d0, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `traverse_and_clear_list`: Iterates through a linked list, calling another routine for each element, and then clears the list head.
- `append_node_to_list`: Appends a node to the tail of a doubly linked list whose header holds the head and tail pointers, setting the node's forward link to empty and its back link to the old tail.
- `multiply_32bit_words`: Multiplies two 32-bit values taken from the data registers using 16-bit partial products, adding the two cross terms to the low-word product.
- `divide_fixed_point`: Performs fixed-point division of two 32-bit values with sign handling, using normalization techniques to ensure accurate results across different input combinations.
- `normalize_fixed_point_divide`: The routine divides a 32-bit dividend in d0 by a 32-bit divisor in d1 using a normalized fixed-point method.
- `frag_link_move_bsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to d0, then copies d0 to the stack, then copies the memory at an offset from a5 to the stack, then copies d0 to the memory at an offset from a5, then calls another routine, then adds 8 to a7, then removes the stack frame held in a5, then returns.
- `frag_link_movem_move_tst_bgt_moveq_unlk`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies the memory at an offset from a5 to d7, then tests d7, then branches if the comparison was greater, then loads 255 into d0, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `update_linked_list_node_2`: Validates and updates linked list node sizes, modifies pointers in a linked list structure, and handles boundary conditions for memory management operations.
- `update_linked_list`: Updates a linked list node by comparing pointers and modifying memory contents, then returns a zero value after completing the update operations.
- `frag_cmpa_bcc_sub_moveq_movem_unlk_rts`: Short code fragment that compares a2 with the memory at an offset from a5, then branches if the carry flag is clear, then subtracts d7 from a fixed memory address, then loads 255 into d0, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `validate_and_update_node`: Validates a linked list node by comparing pointer values and performing conditional updates to global memory locations before returning a constant value.
- `update_linked_list_node`: Adds the value from d7 to the word at offset 4 of the structure pointed to by a4, and if the pointer at a4 matches d6, updates the pointer at a4 with the value from offset 4 of the structure pointed to by d6.
- `frag_movea_move_bra_2`: Short code fragment that copies a4 to a3, then copies the memory at an offset from a5 to the memory at an offset from a5, then copies the memory at a4 to a4, then jumps to another point in the code.
- `frag_move_suba_movem_unlk_rts`: Short code fragment that copies a2 to the memory at a3, then subtracts a0 from a0, then copies a0 to the memory at a2, then copies d7 to the memory at an offset from a2, then copies a0 to d0, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `check_bitmask_status`: Calls a library function with a value of 3072 and returns 0 if the result does not have bits 13 or 14 set.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `range_ran`: Steps a 32-bit shift-register pseudo-random generator once per bit of the argument, reseeding it with a fixed feedback constant when the carry is set or the state is zero.
- `frag_move_add_bhi_eori_rts`: Short code fragment that copies the memory at an offset from a7 to d0, then adds d0 to d0, then branches if the comparison was higher (unsigned), then exclusive-ors an address into d0, then returns.
- `call_library_vector_30`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `frag_movea_move_addq_clr_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to the memory at a0, then adds 4 to the memory at a0, then clears the memory at an offset from a0, then copies a0 to the memory at an offset from a0, then returns.
- `allocate_and_init_message_node`: Allocates a node via the memory routines, fills its type, size, flags and data pointer fields from the arguments, links it into a list or queue, and returns the node pointer.
- `delete_port`: Removes the block from a global list when its stored pointer is non-zero, sets a status byte to 255 and a longword to all ones, frees the signal bit recorded in the block, then frees the 34-byte memory block.
- `frag_move_pea_jsr_addq_rts`: Short code fragment that copies d2 to the stack, then copies the memory at an offset from a7 to d2, then pushes the address of a fixed memory address onto the stack, then copies d2 to the stack, then calls another routine, then adds 8 to a7, then copies the top of the stack to d2, then returns.
- `frag_move_jsr_addq_rts`: Short code fragment that copies d2 to the stack, then copies the memory at an offset from a7 to d2, then copies d2 to the stack, then calls another routine, then adds 4 to a7, then copies the top of the stack to d2, then returns.
- `create_ext_io`: Allocates a cleared memory block of a given size for an I/O request, marks its type, stores its size and attaches it to a port.
- `delete_ext_io`: The routine clears specific fields in the I/O request structure and frees the memory block using the size stored within the structure, performing no operation if the pointer is zero.
- `call_open`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_close`: Library stub: loads its arguments and the dos library base, calls Close and returns its result to the caller.
- `call_read`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `call_write`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `call_input`: Library stub: loads its arguments and the dos library base, calls Input and returns its result to the caller.
- `call_output`: Library stub: loads its arguments and the dos library base, calls Output and returns its result to the caller.
- `call_seek`: Library stub: loads its arguments and the dos library base, calls Seek and returns its result to the caller.
- `call_io_err`: Library stub: loads its arguments and the dos library base, calls IoErr and returns its result to the caller.
- `call_library_vector_132`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `call_library_vector_138`: Library stub: loads a library base from a global variable and calls the library function at offset minus 138 of that base, returning its result to the caller.
- `call_library_vector_168`: Library stub: loads a library base from a global variable and calls the library function at offset minus 168 of that base, returning its result to the caller.
- `call_library_vector_174`: Library stub: loads a library base from a global variable and calls the library function at offset minus 174 of that base, returning its result to the caller.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_294`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_306`: Library stub: loads a library base from a global variable and calls the library function at offset minus 306 of that base, returning its result to the caller.
- `call_library_vector_330`: Library stub: loads a library base from a global variable and calls the library function at offset minus 330 of that base, returning its result to the caller.
- `call_library_vector_336`: Library stub: loads a library base from a global variable and calls the library function at offset minus 336 of that base, returning its result to the caller.
- `call_library_vector_354`: Library stub: loads a library base from a global variable and calls the library function at offset minus 354 of that base, returning its result to the caller.
- `call_library_vector_360`: Library stub: loads a library base from a global variable and calls the library function at offset minus 360 of that base, returning its result to the caller.
- `call_library_vector_372`: Library stub: loads a library base from a global variable and calls the library function at offset minus 372 of that base, returning its result to the caller.
- `call_library_vector_444`: Library stub: loads a library base from a global variable and calls the library function at offset minus 444 of that base, returning its result to the caller.
- `call_library_vector_456`: Library stub: loads a library base from a global variable and calls the library function at offset minus 456 of that base, returning its result to the caller.
- `call_library_vector_462`: Library stub: loads a library base from a global variable and calls the library function at offset minus 462 of that base, returning its result to the caller.
- `call_library_vector_468`: Library stub: loads a library base from a global variable and calls the library function at offset minus 468 of that base, returning its result to the caller.
- `call_library_vector_474`: Library stub: loads a library base from a global variable and calls the library function at offset minus 474 of that base, returning its result to the caller.
- `call_library_vector_552`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `frag_movem_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a6, then copies the memory at an offset from a7 to a0, then copies several registers to or from memory, then copies the memory at an offset from a7 to a1, then copies several registers to or from memory, then calls another routine, then restores saved registers from the stack, then returns.
- `call_library_vector_36`: Library stub: loads a library base from a global variable and calls the library function at offset minus 36 of that base, returning its result to the caller.
- `call_library_vector_198_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_204`: Library stub: loads a library base from a global variable and calls the library function at offset minus 204 of that base, returning its result to the caller.
- `call_library_vector_210_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_216`: Library stub: loads a library base from a global variable and calls the library function at offset minus 216 of that base, returning its result to the caller.
- `call_library_vector_222`: Library stub: loads a library base from a global variable and calls the library function at offset minus 222 of that base, returning its result to the caller.
- `call_library_vector_228`: Library stub: loads a library base from a global variable and calls the library function at offset minus 228 of that base, returning its result to the caller.
- `call_library_vector_234`: Library stub: loads a library base from a global variable and calls the library function at offset minus 234 of that base, returning its result to the caller.
- `call_library_vector_270`: Library stub: loads a library base from a global variable and calls the library function at offset minus 270 of that base, returning its result to the caller.
- `call_library_vector_306_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 306 of that base, returning its result to the caller.
- `call_library_vector_342`: Library stub: loads a library base from a global variable and calls the library function at offset minus 342 of that base, returning its result to the caller.
- `call_library_vector_348`: Library stub: loads a library base from a global variable and calls the library function at offset minus 348 of that base, returning its result to the caller.
- `call_library_vector_354_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 354 of that base, returning its result to the caller.
- `call_library_vector_360_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 360 of that base, returning its result to the caller.
- `call_library_vector_366`: Library stub: loads a library base from a global variable and calls the library function at offset minus 366 of that base, returning its result to the caller.
- `call_library_vector_378`: Library stub: loads a library base from a global variable and calls the library function at offset minus 378 of that base, returning its result to the caller.
- `call_library_vector_390`: Library stub: loads a library base from a global variable and calls the library function at offset minus 390 of that base, returning its result to the caller.
- `call_library_vector_402`: Library stub: loads a library base from a global variable and calls the library function at offset minus 402 of that base, returning its result to the caller.
- `call_library_vector_456_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 456 of that base, returning its result to the caller.
- `call_library_vector_462_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 462 of that base, returning its result to the caller.
- `call_library_vector_540`: Library stub: loads a library base from a global variable and calls the library function at offset minus 540 of that base, returning its result to the caller.
- `call_library_vector_564`: Library stub: loads a library base from a global variable and calls the library function at offset minus 564 of that base, returning its result to the caller.
- `call_library_vector_570`: Library stub: loads a library base from a global variable and calls the library function at offset minus 570 of that base, returning its result to the caller.
- `call_library_vector_576`: Library stub: loads a library base from a global variable and calls the library function at offset minus 576 of that base, returning its result to the caller.
- `call_library_vector_594`: Library stub: loads a library base from a global variable and calls the library function at offset minus 594 of that base, returning its result to the caller.
- `call_library_vector_66`: Library stub: loads a library base from a global variable and calls the library function at offset minus 66 of that base, returning its result to the caller.
- `call_library_vector_72`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.
- `call_library_vector_78`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_198_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_204_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 204 of that base, returning its result to the caller.
- `call_library_vector_270_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 270 of that base, returning its result to the caller.
- `call_library_vector_282`: Library stub: loads a library base from a global variable and calls the library function at offset minus 282 of that base, returning its result to the caller.
- `call_global_library_function`: Calls one library function through a library base read from a global variable at a fixed offset, passing no arguments, and returns.
- `call_library_vector_402_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 402 of that base, returning its result to the caller.
