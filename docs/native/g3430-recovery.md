# Game 3430 (Dr. Plummet's House of Flux): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03430). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901376 top-level bytes in 127 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 5 raw-word lines |
| Functions named and described | pass, 541 of 541 named (0 author symbols), 541 of 541 described (265 by rule, 222 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3776 of 3776 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 12832 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 18235 of 18236 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 543341 |
| code | 64236 |
| data | 236668 |
| padding | 28971 |
| unused | 28160 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| type | 2 | 434 | 12 |
| assign | 2 | 435 | 7 |
| grav | 28 | 15812 | 402 |
| wait | 2 | 395 | 13 |
| Disk-Validator | 1 | 386 | 1 |
| mathtrans.library | 17 | 848 | 96 |
| Dr. Plummet's House of Flux.adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 26 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 8 |
| Shrink (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- runtime segment an address: 21 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk02): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Dr. Plummet's House of Flux/Dr. Plummet's House of Flux.adf:data/Shrink: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- 1 never-loaded region(s), 12832 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_structure_members`: Initializes several members of a data structure pointed to by a1, clears specific global variables, and sets up pointers for subsequent operations based on values in the structure.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `update_counters_and_call_routines_2`: Loads a 32-bit value from memory at offset 220 of a register, shifts it left by 2 bits, adds another 32-bit value from offset 224 of the same register, uses the result as an index to read a byte from a buffer, then calls a routine through a pointer with parameters based on the computed index.
- `check_and_update_counters`: Loads and processes counter values, performs byte lookups, compares results against specific constants, and updates memory locations based on comparison outcomes.
- `update_counters_and_call_routines`: Updates counters and performs conditional checks on structure members, then calls routines through pointers with varying parameters based on the results of these comparisons.
- `initialize_and_process`: Initializes a global variable at offset 616 of the structure in a2 to 1, then performs a series of operations including calling another routine multiple times with specific offsets and values, and updates a global variable at offset 632 of the structure in a2 to 5 before branching to another routine.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_move_movea_jsr_jmp`: Short code fragment that copies 232 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.

### assign

- `find_max_and_prepare_buffer_2`: Walks a linked list to find the maximum value, writes a header, fills a buffer with sequential words, and sets up a stack frame for a subsequent call.
- `frag_move_bra_2`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_object_fields_2`: Initializes multiple fields within an object structure based on data from arrays, including setting counters, pointers, and status flags.
- `initialize_object_fields`: Initializes multiple fields within an object structure based on data from arrays, including setting counters, pointers, and status flags.
- `update_object_links_3`: Updates linked list pointers for an object structure by copying data between array elements and clearing specific fields, then performs several conditional operations based on object state.
- `update_object_links_2`: Updates linked list pointers for an object structure by copying data between array elements and clearing specific fields, then performs several operations based on conditional checks involving object properties and global state.
- `update_object_links`: Updates linked list pointers for an object structure by copying data between array elements and clearing specific fields, then performs several conditional operations involving library calls and status checks.

### grav

- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `process_memory_block`: Processes a memory block by walking a linked list to find maximum values, updating pointers, and managing memory allocation and deallocation while handling library function calls.
- `initialize_and_process_3`: Initializes global data structures, sets up signal handling, processes messages from a port, and handles file operations based on message content.
- `cleanup_and_exit`: Cleans up library handles and messages, then returns the original parameter value.
- `frag_lea_moveq_jsr_move_beq_rts`: Short code fragment that loads the address of a location in the code into a1, then loads 0 into d0, then calls another routine, then copies d0 to the memory at an offset from a4, then branches if the last result was zero, then returns.
- `rotate_word_data`: Performs bitwise rotation operations on 16-bit words from one memory location to another, processing multiple data sets through nested loops with specific bit manipulation patterns.
- `copy_word_data`: Copies 32-bit word values between memory locations in a structured pattern, using loop counters and address calculations to transfer data across multiple memory regions.
- `clear_tile_pattern`: Clears a grid pattern of tile data by writing zero bytes to calculated memory offsets using nested loops.
- `clear_byte_pattern`: Writes zero bytes to specific memory offsets calculated from coordinate parameters, creating a pattern of writes across multiple memory locations based on mathematical operations.
- `copy_tile_data_pattern`: Copies tile data chunks in a grid pattern, using loop counters and offset calculations to traverse memory locations.
- `copy_tile_data`: Copies 4-byte tile data chunks from one memory area to another for multiple tile positions, using loop counter d2 and offset calculations based on input coordinates d0 and d1.
- `update_collision_flags`: Updates collision detection flags and positions based on input parameters, performing bit shifts and arithmetic operations.
- `toggle_bit_flag`: Updates a bit flag in a memory location based on input parameters and returns immediately.
- `initialize_sprite_data`: Initializes sprite data by setting flags and calculating position values using bitwise operations and memory lookups.
- `update_sprite_animation`: Manages sprite animation timing and updates sprite positions by performing arithmetic operations on coordinates.
- `frag_move_dbra_rts`: Short code fragment that copies 30000 to d0, then loops back while counting down d0, then returns.
- `update_random_seed`: Modifies a global random seed value using bitwise operations and division, then returns the result.
- `frag_clr_tst_beq_subq_moveq_rts`: Short code fragment that clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then loads 1 into d0, then returns.
- `process_input_stream_2`: Processes input characters from a stream, handling different character ranges and updating buffer pointers accordingly.
- `call_library_function`: Calls a library function through a vector table with specific parameters and returns the result.
- `frag_move_subq_bne_adda_rts`: Short code fragment that copies d0 to the memory at a1 (advancing a1), then subtracts 1 from d2, then subtracts 1 from a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to a fixed memory address, then adds a fixed memory address to a1, then returns.
- `process_input_sequence`: Reads bytes from a pointer, performs bit tests on memory locations, and updates values in a local structure based on comparisons.
- `clear_bits_and_set_flags`: Clears a specific bit in multiple memory locations pointed to by various registers, sets high bits in several word values, and stores a byte value from a register at offset 114 of the structure in a4.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `update_game_state`: Updates game state variables based on conditions, performing bit operations and memory writes to control program flow.
- `frag_moveq_cmp_blt_ble_movea_move_bra`: Short code fragment that loads 48 into d0, then compares d7 with d0, then branches if the comparison was less, then loads 55 into d0, then compares d7 with d0, then branches if the comparison was less or equal, then copies the memory at an offset from a5 to a0, then copies d7 to the memory at a0, then loads 0 into d0, then jumps to another point in the code.
- `process_game_input`: Processes input values using bit operations and memory lookups, updating state variables and calling other routines based on conditions.
- `frag_movea_move_bra`: Short code fragment that copies the memory at a2 to a0, then copies the memory at an offset from a5 to the memory at a0, then jumps to another point in the code.
- `handle_user_input_2`: Tests a 32-bit value at a specific offset from a register, branches if not zero, stores a byte value to memory, checks a bit flag in a buffer using an index from another register, and calls a routine with parameters based on the bit test result.
- `handle_user_input`: Handles user input by checking character ranges and bit flags, then updates game state and calls other routines accordingly.
- `frag_clr_subq_bra`: Short code fragment that clears the memory at an offset from a5, then subtracts 1 from the memory at an offset from a5, then jumps to another point in the code.
- `process_input_bits`: Processes input bit flags from memory locations, updates a value based on conditions, and calls another routine.
- `frag_move_beq_tst_bne_movea_bra`: Short code fragment that copies a2 to d0, then branches if the last result was zero, then tests the memory at an offset from a5, then branches if the last result was not zero, then copies the memory at a2 to a0, then copies the memory at an offset from a5 to d0, then copies d0 to the memory at a0, then jumps to another point in the code.
- `frag_movea_move_bra_2`: Short code fragment that copies the memory at a2 to a0, then copies the memory at an offset from a5 to the memory at a0, then jumps to another point in the code.
- `frag_lea_btst_bne_movea_move_moveq_bra`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then tests bit 2 of an indexed entry from a0, then branches if the last result was not zero, then copies the memory at an offset from a5 to a0, then copies d7 to the memory at a0, then loads 0 into d0, then jumps to another point in the code.
- `update_position_and_state`: Updates a position value using fixed-point arithmetic and manages game state variables.
- `update_character_buffer`: Updates a character buffer with input values while decrementing a counter, and returns a specific value.
- `frag_moveq_cmp_bne_movea_move_bra`: Short code fragment that loads 255 into d0, then compares d7 with d0, then branches if the last result was not zero, then copies the memory at an offset from a5 to a0, then copies d7 to the memory at a0, then loads 0 into d0, then jumps to another point in the code.
- `frag_lea_move_bra`: Short code fragment that loads the address of the memory at an offset from a3 into a0, then copies a0 to d0, then jumps to another point in the code.
- `increment_and_check_condition`: Increments a value pointed to by a register and stores a byte value at that location.
- `validate_and_store_value`: Compares a 32-bit value against specific constants and branches based on the comparison results.
- `write_memory_value_2`: Pushes memory locations onto the stack, calls another routine with parameters, processes a 32-bit value from the called routine, tests a value at a specific offset, stores the processed value to memory if the test passes, and returns.
- `frag_move_beq_tst_bne_movea_bra_2`: Short code fragment that copies a2 to d0, then branches if the last result was zero, then tests the memory at an offset from a5, then branches if the last result was not zero, then copies the memory at a2 to a0, then copies the memory at an offset from a5 to d0, then copies d0 to the memory at a0, then jumps to another point in the code.
- `write_memory_value`: Writes a memory value to a location pointed by a2, then calls another routine and returns.
- `parse_and_initialize`: Initializes multiple local variables with specific byte and word values, then reads from a pointer and performs comparisons against a lookup table.
- `frag_ori_bra`: Short code fragment that merges 0 into the memory just below a3 (moving a3 down), then merges 32 into the memory at an offset from a4, then merges 43 into the memory at a6 (advancing a6), then jumps to another point in the code.
- `frag_ori_move_bra`: Short code fragment that merges 0 into the memory at an offset from a5, then copies 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies 1 to the memory at an offset from a5, then jumps to another point in the code.
- `parse_signed_decimal_2`: Increments a pointer through a string, compares byte values with constants, handles character parsing for numbers and special characters, manages memory pointers for data storage, calls another routine to process decimal values, and performs conditional jumps based on parsed results.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `set_bit_and_branch`: Sets bit 13 of a global variable at offset an address, clears bit 0 of a register, sets bit 13 of another global variable at offset 180, sets bit 13 of a value pointed to by a0 plus offset 111, then branches unconditionally to an address.
- `frag_tst_beq_movea_lea_move_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then copies the memory at a2 to a0, then loads the address of the memory at an offset from a0 into a1, then copies a1 to the memory at a2, then copies the memory at a0 to d0, then jumps to another point in the code.
- `frag_movea_lea_move_bra`: Short code fragment that copies the memory at a2 to a0, then loads the address of the memory at an offset from a0 into a1, then copies a1 to the memory at a2, then copies the memory at a0 to d0, then copies d0 to the memory at an offset from a5, then jumps to another point in the code.
- `check_and_update_pointer`: Tests a global variable and branches if zero, otherwise loads a pointer from another global variable, increments it by four, updates the pointer in the second global variable, and reads a long word from the incremented pointer.
- `update_counter_and_buffer`: Updates a counter and memory buffer, performs conditional operations based on a global state, and handles data movement and processing.
- `update_gravity_state`: Updates a gravity-related counter and conditionally modifies memory based on a global state flag.
- `process_gravity_data_2`: Updates gravity-related memory values and performs conditional operations based on global state, including copying data blocks and modifying counters.
- `process_string_length`: Calculates the length of a null-terminated string referenced through a pointer, stores the result in a local variable, and updates game state variables based on comparison with a threshold value.
- `frag_moveq_move_bra_3`: Short code fragment that loads 2 into d0, then copies d0 to the memory at an offset from a5, then loads 1 into d0, then copies d0 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `process_game_state_variables`: Processes game state variables using fixed-point arithmetic operations.
- `parse_percent_sequences`: Iterates through a string to identify and process sequences starting with percent characters, calling a provided function for each character.
- `process_input_sequence_2`: Reads bytes from a pointer, performs bit tests on memory locations, and updates values in a local structure based on comparisons.
- `frag_link_moveq_movea_move_movem_bne_un`: Short code fragment that creates a stack frame in a5, then loads 0 into d0, then copies the memory at an offset from a4 to a0, then copies the memory at a0 (advancing a0) to d0, then copies d0 to the memory at an offset from a5, then copies several registers to or from memory, then branches if the last result was not zero, then loads 255 into d0, then removes the stack frame held in a5, then returns.
- `frag_move_addq_movea_rts`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a7 to d7, then adds 1 to the memory at an offset from a4, then copies d7 to d0, then copies the memory at an offset from a4 to a0, then copies d0 to the memory at a0 (advancing a0), then copies a0 to the memory at an offset from a4, then copies the top of the stack to d7, then returns.
- `parse_string_sequence`: Parses a string sequence using a callback function, clears a buffer, and returns a parsed value.
- `write_character_to_buffer`: Writes a character to an output buffer, updates counters, and flushes the buffer when full.
- `initialize_and_execute_buffered_output`: Initializes a buffer and executes a sequence of output operations.
- `open_math_libraries`: Opens two mathematical libraries and stores their handles in global variables, branching to another routine with error codes if either library fails to open.
- `close_library_handles`: Closes two library handles if they are not null, then returns immediately.
- `frag_link_move_movea_jsr_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies a6 to the stack, then copies the memory at an offset from a5 to d0, then copies the memory at an offset from a4 to a6, then calls another routine, then copies the top of the stack to a6, then removes the stack frame held in a5, then returns.
- `frag_link_move_movea_jsr_unlk_rts_2`: Short code fragment that creates a stack frame in a5, then copies a6 to the stack, then copies the memory at an offset from a5 to d0, then copies the memory at an offset from a4 to a6, then calls another routine, then copies the top of the stack to a6, then removes the stack frame held in a5, then returns.
- `frag_link_move_movea_jsr_unlk_rts_3`: Short code fragment that creates a stack frame in a5, then copies a6 to the stack, then copies the memory at an offset from a5 to d0, then copies the memory at an offset from a4 to a6, then calls another routine, then copies the top of the stack to a6, then removes the stack frame held in a5, then returns.
- `format_integer_to_string`: Converts a 32-bit integer into a decimal string representation, handling sign bits and storing the resulting ASCII characters into a buffer.
- `frag_lsr_roxr_subq_bne_rts`: Short code fragment that shifts d0 right by 1, then rotates d1 right through the extend flag by 1, then subtracts 1 from d2, then branches if the last result was not zero, then returns.
- `multiply_64bit_by_ten`: Multiplies a 64-bit value held in d0 and d1 by ten using shifts and adds with carry, producing the high word in d0 and the low word in d1.
- `shift_bits_into_decimal_digits`: Runs a 64-iteration loop that shifts a 64-bit value in d0 and d1 left one bit at a time, moving each bit into a 16-bit accumulator in d6 and subtracting ten with a carry into d1 whenever the accumulator exceeds nine.
- `initialize_float_components`: Initializes multiple components of a floating-point number representation structure to zero, then processes exponent notation by setting specific flags and modifying component values based on sign and digit characters.
- `parse_exponent`: Processes exponent notation in a floating-point number representation, modifying bit flags and adjusting component values based on sign and digit input.
- `frag_bsr_move_andi_add_clr_addx_bra`: Short code fragment that calls another routine, then copies the memory at an offset from a1 to d6, then masks d6 with 15, then adds d6 to d1, then clears d6, then adds d6 and the extend flag to d0, then jumps to another point in the code.
- `frag_cmpi_bne_tst_addq_bra`: Short code fragment that compares d6 with 46, then branches if the last result was not zero, then tests the memory at an offset from a1, then branches if the last result was not zero, then adds 1 to the memory at an offset from a1, then jumps to another point in the code.
- `parse_number`: Processes numeric characters from a buffer, performing bit shifts and additions to build a word value, then scales the result down while ensuring it stays within a maximum limit.
- `frag_move_andi_bne_movea_clr_bra`: Short code fragment that copies the memory at an offset from a1 to the stack, then masks the top of the stack with 8192, then branches if the last result was not zero, then copies the memory at an offset from a0 to a2, then clears the memory at a2, then jumps to another point in the code.
- `adjust_gravity_and_position`: Adjusts a gravity-related value based on a bit flag, modifies a position value, and performs bit shifts and decrements in a loop until a condition is met.
- `frag_tst_beq_bmi_moveq_add_bsr_subq_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was zero, then branches if the last result was negative, then loads 4 into d2, then adds d2 to the memory at an offset from a1, then calls another routine (2 times in a row), then subtracts 1 from the memory at an offset from a1, then jumps to another point in the code.
- `frag_bsr_addq_bra`: Short code fragment that calls another routine, then adds 1 to the memory at an offset from a1, then jumps to another point in the code.
- `modify_and_store_register_value`: Checks bit 15 of a word at offset 4 of a structure in a1, sets bit 31 of a word at offset 0 of the same structure, calls another routine, and stores the result in a longword at offset 24 of a structure in a0.
- `frag_move_beq_rts`: Short code fragment that copies the memory at an offset from a0 to d6, then branches if the last result was zero, then copies 0 to the memory at an offset from a0, then returns.
- `update_gravity`: Updates a gravity-related value in a structure, decrements a counter, and sets a status bit if the counter reaches zero.
- `frag_move_andi_beq_moveq_rts`: Short code fragment that copies the memory at an offset from a1 to the stack, then masks the top of the stack with 2048, then branches if the last result was zero, then loads 255 into d6, then returns.
- `frag_move_or_beq_tst_bne_clr_subi_bra`: Short code fragment that copies d3 to the stack, then copies d0 to the stack, then merges d1 into the top of the stack, then branches if the last result was zero, then tests d0, then branches if the last result was not zero, then copies d1 to d0, then clears d1, then subtracts 32 from d2, then jumps to another point in the code.
- `shift_and_accumulate`: Shifts data through registers while accumulating values, performs conditional updates based on comparison results, and returns a modified value.
- `frag_move_jsr_moveq_bra`: Short code fragment that copies 1 to the stack, then calls another routine, then loads 0 into d0, then jumps to another point in the code.
- `frag_move_jsr_moveq_tst_bmi_bclr_lea_br`: Short code fragment that copies 2 to the stack, then calls another routine, then loads 255 into d0, then tests d2, then branches if the last result was negative, then clears bit 7 of d0, then loads the address of the memory at an offset from a7 into a7, then jumps to another point in the code.
- `execute_callback`: Loads a value from a global variable, stores it in another global variable, then checks if the value is not zero and not equal to one.
- `frag_movem_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a6, then copies the memory at an offset from a7 to a0, then copies several registers to or from memory, then copies the memory at an offset from a7 to a1, then copies several registers to or from memory, then calls another routine, then restores saved registers from the stack, then returns.
- `open_file_and_run_script`: Opens the named file, optionally seeks to offset two, then runs the file handle with the given arguments and returns the result or minus one on failure.
- `write_string_to_output_buffer`: Measures the string length, then writes each character either into the output buffer or through the character output call when the buffer count is exhausted, returning the length.
- `parse_command_line`: Parses command line arguments from a string, storing pointers to each argument in a global table until reaching 32 arguments or end of string, then initializes game system components and sets up display elements.
- `open_stream_if_unopened`: Checks the stream flags at offset 20 and bit 3 of offset 27, calls the open routine with the global handle, stores the result in offsets 4 and 16, and clears offsets 8 and 12 on success.
- `buffered_stream_write_char`: Writes character d7 into the stream buffer at a3, flushing through the low-level write routine when the buffer fills, handling newline expansion and returning the character or minus one.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (movep.w) and then falls through into the code that follows, with no return of its own.
- `flush_all_active_windows_then_one`: Loops from the window count minus one down to zero, calling the flush routine for each active window whose flags lack bit 2, then flushes the window passed on the stack.
- `process_byte_table`: Reads bytes from a table, checks a global variable at an offset based on each byte, and if bit 1 is clear, subtracts 32 from the byte before storing it back.
- `frag_moveq_move_addq_bra`: Short code fragment that loads 0 into d1, then copies d0 to d1, then copies d1 to the memory at a2, then adds 1 to a2, then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `append_bounded_string`: Appends up to a limit of characters from a source string to the end of a destination string, writes a terminating zero, and returns the destination.
- `convert_decimal_to_ascii_string`: Repeatedly divides the long value by ten, stores each remainder plus character zero on the stack, then reverses the digits into the destination buffer and null-terminates it.
- `convert_number_to_ascii`: Converts an integer into ASCII decimal digits using a temporary stack buffer and copies them in reverse order to a provided buffer.
- `format_hex_value_into_buffer`: Converts the 32-bit value in d0 to lowercase hexadecimal digits using a lookup table, writes them reversed into the caller's buffer, terminates with a zero byte and returns the digit count.
- `parse_signed_decimal`: Parses a signed decimal integer from a string, stores the result in a memory location pointed to by a parameter, and returns the number of characters processed.
- `allocate_block_in_free_list`: Rounds the requested size up to a multiple of four with a minimum of eight, walks the free-list at the global pointer, inserts or merges the block, updates the total free counter and returns zero on success or minus one on failure.
- `open_file_and_check_flag`: Opens a file and checks a global flag, returning -1 if the file fails to open or the flag is set, otherwise returning the result of the file operation.
- `rand`: Short code fragment that copies a fixed memory address to d0, then copies 3677 to d1, then calls another routine, then adds 3 to d0, then masks d0 with an address, then copies d0 to a fixed memory address, then returns.
- `frag_move_rts`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a7 to d7, then copies d7 to a fixed memory address, then copies the top of the stack to d7, then returns.
- `process_input_stream`: Reads characters from a stream, writes them to a buffer, and handles newline expansion by calling another routine.
- `copy_memory_block`: Copies data from one memory location to another while advancing both pointers, using a counter to control the number of bytes copied.
- `frag_move_subq_bne_rts`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `free_linked_list_nodes`: Traverses a linked list and calls a memory deallocation routine for every node before clearing a global pointer.
- `find_node_by_key_and_run_callback`: Saves registers, looks up a node by the first argument, calls a routine with the node's field and two arguments, returns minus one on failure or if a global flag is set.
- `initialize_linked_list_node`: Checks if a memory block exists, then initializes a new node by setting a pointer, a global variable, and a zeroed first element, before updating global pointers.
- `allocate_aligned_block_from_free_list`: Rounds the requested size up to a multiple of four with a minimum of eight, searches the free list for a fitting block, splits it, and allocates a new block if none fits.
- `frag_move_jsr_addq_rts`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a7 to d7, then copies d7 to the stack, then calls another routine, then adds 4 to a7, then copies the top of the stack to d7, then returns.
- `walk_node_list_and_dispatch_pending`: Walks a linked list of nodes from a global head, and for each node with specific flag bits set and a nonzero size difference, calls a routine with its fields.
- `open_library_and_store_error_code`: Saves registers, optionally calls a cleanup routine, clears a global, calls an Amiga library open function with three arguments, and on failure calls another library function and stores its result plus a status value.
- `dos_seek_with_mode_offset`: Saves registers, optionally calls a helper, then calls the DOS library seek function with file handle, offset and mode, returning the resulting position or -1 on error.
- `dos_write_buffer_to_file`: Saves registers, optionally calls a helper, then calls the DOS library write function with file handle, buffer pointer and length, returning the byte count or -1 on error.
- `close_workbench_window_if_open`: Saves d7 and a6, loads the window pointer from the stack, calls cleanup if a global flag is set, closes the window via the library, returns zero.
- `compute_fixed_point_product`: The routine takes two 32-bit fixed-point values from registers and returns their product as a 32-bit fixed-point value.
- `normalize_fixed_point_divide_2`: Performs a 32-bit division of d0 by d1 using normalized fixed-point arithmetic and returns the quotient in d0.
- `normalize_fixed_point_divide`: The routine divides a 32-bit dividend in d0 by a 32-bit divisor in d1 using a normalized fixed-point method.
- `validate_and_copy_data`: Reads a byte from a global variable, validates it against a maximum value of 79, stores the validated value in a local structure, then copies bytes from a buffer to that structure while decrementing a counter until it reaches zero.
- `copy_and_initialize_task`: Copies bytes from one memory location to another in a loop, clears a specific byte in a structure, and performs several operations involving task handling and library initialization based on conditional checks.
- `initialize_graphics_library`: Checks if a graphics library is open and opens it if not, then stores the library pointer in a global variable and sets up a structure pointer in another global variable.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `allocate_and_set_node`: Allocates a memory block through the system routine and, when it succeeds, stores a type value of five, clears one byte and records the argument in the node.
- `create_message_port`: Allocates memory for a message port structure, initializes its fields with provided parameters, and adds it to the system port list if a name is given.
- `lookup_object_slot_by_index`: Clears the pending flag, validates the index against the object count, returns a pointer to the eight-byte slot when occupied, otherwise stores error code nine and returns null.
- `wait_signal_then_call_callback`: Calls exec SetSignal for mask 12288, returns zero if no signal, otherwise invokes the stored callback pointer and returns its result, calling the delay routine with twenty on failure.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `initialize_global_variables`: Initializes global variables based on a library call result, setting specific memory locations to predefined values when the call succeeds.
- `execute_graphics_operation`: Calls a graphics function through an indirect pointer with multiple parameters including registers and address pointers.
- `initialize_game_system`: Initializes game system components by checking available memory, setting up global flags, and configuring display elements.
- `initialize_and_process_2`: Saves registers on the stack, loads a pointer from a table, calls a library function with specific parameters, checks if the result is zero and branches if so, otherwise performs several memory operations including shifting, loading addresses, and calling another library function before restoring registers and returning.
- `update_gravity_system`: Updates gravity-related game state by incrementing a counter, processing collision flags, and managing sprite animation states based on conditional checks and arithmetic operations.
- `update_display_elements`: Saves the frame pointer on the stack, loads a pointer from a table, writes a word value to the memory location pointed to, calls a library function with specific parameters, writes another word value, calls the same library function again, copies data from one global variable to another, writes a word value to a third global variable, and finally restores the frame pointer and returns.
- `frag_movea_move_rts`: Short code fragment that copies a fixed memory address to a0, then copies 15 to the memory at a0, then returns.
- `initialize_game_state_2`: Initializes game state variables by calling library functions and storing results in a local memory area.
- `update_display_buffers`: Updates display buffers by performing library calls for graphics operations.
- `initialize_scores`: Initializes score-related data by calling library functions to retrieve and process data, then stores results in global variables while handling potential errors from these operations.
- `initialize_scores2`: Similar to the previous routine but processes different score data with distinct parameters, performing library calls and storing results in global variables while managing error conditions.
- `setup_and_render`: Saves registers on the stack, loads a pointer from a table, calls a library function with specific parameters, checks if the result is zero and branches if so, otherwise sets a word value in memory, performs several memory operations including shifting and calling library functions for graphics rendering, then restores registers and returns.
- `frag_link_moveq_unlk_rts`: Short code fragment that creates a stack frame in a5, then loads 0 into d0, then removes the stack frame held in a5, then returns.
- `process_input_message`: Processes input messages from a message port by reading character values and comparing them against specific key codes to set various control flags based on the input received.
- `process_input_messages`: Retrieves messages from a message port, validates their data, updates a global flag when valid data is found, compares input values against a lookup table, and executes corresponding handler functions based on the match.
- `activate_and_update`: Tests three global variables for non-zero values and branches if any are zero, otherwise writes a word value to multiple memory locations, copies data from one global variable to another, writes several word values to different memory locations, and finally writes a specific word value to another location before returning.
- `frag_tst_beq_moveq_move_movea_clr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then loads 0 into d0, then copies d0 to a fixed memory address, then copies a fixed memory address to a0, then copies 4 to the memory at a0, then clears a fixed memory address, then returns.
- `conditionally_execute`: Tests three global variables for non-zero values and branches if any are zero, otherwise sets a word value in memory, writes another word value to a memory location, calls another routine, performs several memory operations including copying data from global variables, writes multiple word values to different memory locations, and finally writes a specific word value before returning.
- `reset_and_configure`: Sets a register to zero, writes that value to a global variable, tests another global variable for non-zero value and branches if so, otherwise writes a value to a third global variable, loads a pointer from memory, writes a word value to the memory location pointed to, copies data from a global variable to another, and writes a word value to a fourth memory location.
- `update_gravity_effects`: Processes gravity-related calculations involving horizontal and vertical components, updates global variables with computed values, and performs rendering data transformations.
- `update_gravity_animation`: Updates sprite animation states and gravity-related calculations, manages collision detection flags, and handles sprite position adjustments based on computed acceleration values.
- `calculate_sprite_parameters`: Calculates and sets sprite parameters including position and animation state by performing arithmetic operations on stored values and calling graphics library functions.
- `update_sprite_animation_2`: Updates sprite animation state by modifying counters and flags, calculating position values using table lookups and arithmetic operations, and setting sprite attributes including coordinates and color components.
- `update_sprite_position`: Calculates and updates sprite coordinates based on velocity and position data, then moves the sprite to the calculated location using graphics.MoveSprite.
- `update_sprites`: Updates sprite configurations by calling the graphics library function with different parameter combinations, then loads a view using another graphics library call.
- `calculate_and_load_view`: Calculates an address offset based on a word value, stores it on the stack, and uses it to call a graphics library function before loading a view.
- `load_sound_resources`: Initializes multiple sound resource pointers in global memory by parsing resource headers and handling allocation failures.
- `update_sprite_positions`: Iterates through a sequence of sprite-related operations, updating sprite positions and handling sprite data retrieval.
- `parse_resource_header`: Reads a resource file header and validates its format, returning a pointer to allocated memory or zero on failure.
- `open_graphics_libraries`: Attempts to open the graphics and intuition libraries, storing their handles in global variables and calling an error handler if either fails.
- `initialize_graphics_system`: Initializes multiple graphics structures including bitmaps, raster ports, view ports, and views by allocating memory and setting up data pointers.
- `initialize_gameport`: Initializes a gameport device by allocating memory for an IO request structure, setting up command and data fields, and performing multiple I/O operations with the device.
- `process_io_request`: Checks an I/O request and updates global variables based on its status and values.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `convert_color_components`: Extracts red, green, and blue color components from a 16-bit color value and sets them using the graphics library.
- `frag_movem_move_suba_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to d7, then subtracts a1 from a1, then copies a fixed memory address to a6, then calls another routine, then copies d0 to a fixed memory address, then copies d0 to a0, then copies d7 to the memory at an offset from a0, then restores saved registers from the stack, then returns.
- `frag_move_jmp`: Short code fragment that copies 24 to d0, then jumps to another point in the code.
- `frag_move_jmp_2`: Short code fragment that copies 0 to d0, then jumps to another point in the code.
- `call_library_vector_42`: Library stub: loads a library base from a global variable and calls the library function at offset minus 42 of that base, returning its result to the caller.
- `call_wait_t_o_f`: Library stub: loads its arguments and the graphics library base, calls WaitTOF and returns its result to the caller.
- `call_change_sprite`: Library stub: loads its arguments and the graphics library base, calls ChangeSprite and returns its result to the caller.
- `initialize_game_loop`: Initializes game loop state by clearing global flags, setting up display elements, and configuring input handling.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `frag_moveq_bra`: Short code fragment that loads 20 into d4, then jumps to another point in the code.
- `frag_moveq_bra_2`: Short code fragment that loads 21 into d4, then jumps to another point in the code.
- `frag_moveq_bra_3`: Short code fragment that loads 22 into d4, then jumps to another point in the code.
- `frag_moveq_bra_4`: Short code fragment that loads 23 into d4, then jumps to another point in the code.
- `clear_collision_flag`: Clears a collision flag word at offset -18 relative to the frame pointer and sets another collision flag word at offset -12 to zero.
- `frag_bra_15`: Short code fragment that jumps to another point in the code.
- `frag_bra_16`: Short code fragment that jumps to another point in the code.
- `frag_bra_17`: Short code fragment that jumps to another point in the code.
- `frag_bra_18`: Short code fragment that jumps to another point in the code.
- `frag_bra_19`: Short code fragment that jumps to another point in the code.
- `frag_bra_20`: Short code fragment that jumps to another point in the code.
- `frag_bra_21`: Short code fragment that jumps to another point in the code.
- `frag_bra_22`: Short code fragment that jumps to another point in the code.
- `frag_bra_23`: Short code fragment that jumps to another point in the code.
- `frag_bra_24`: Short code fragment that jumps to another point in the code.
- `frag_bra_25`: Short code fragment that jumps to another point in the code.
- `frag_bra_26`: Short code fragment that jumps to another point in the code.
- `frag_bra_27`: Short code fragment that jumps to another point in the code.
- `frag_bra_28`: Short code fragment that jumps to another point in the code.
- `frag_bra_29`: Short code fragment that jumps to another point in the code.
- `frag_bra_30`: Short code fragment that jumps to another point in the code.
- `frag_bra_31`: Short code fragment that jumps to another point in the code.
- `frag_bra_32`: Short code fragment that jumps to another point in the code.
- `frag_bra_33`: Short code fragment that jumps to another point in the code.
- `frag_bra_34`: Short code fragment that jumps to another point in the code.
- `frag_bra_35`: Short code fragment that jumps to another point in the code.
- `frag_bra_36`: Short code fragment that jumps to another point in the code.
- `frag_bra_37`: Short code fragment that jumps to another point in the code.
- `frag_moveq_cmp_beq_move_bsr_bra`: Short code fragment that loads 1 into d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then copies d0 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `frag_bsr_move_bra`: Short code fragment that calls another routine, then copies 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_moveq_cmp_beq_move_bsr_bra_2`: Short code fragment that loads 2 into d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then copies d0 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `frag_bsr_move_bra_2`: Short code fragment that calls another routine, then copies 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_moveq_cmp_beq_move_bsr_bra_3`: Short code fragment that loads 3 into d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then copies d0 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `frag_bsr_move_bra_3`: Short code fragment that calls another routine, then copies 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_moveq_cmp_beq_move_bsr_bra_4`: Short code fragment that loads 4 into d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then copies d0 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `frag_bsr_move_bra_4`: Short code fragment that calls another routine, then copies 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_bsr_moveq_move_bra`: Short code fragment that calls another routine, then loads 1 into d0, then copies d0 to a fixed memory address, then loads 1 into d1, then copies d1 to a fixed memory address, then copies d0 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_jsr_bsr_bra`: Short code fragment that calls another routine (4 times in a row), then jumps to another point in the code.
- `frag_jsr_bsr_bra_2`: Short code fragment that calls another routine (4 times in a row), then jumps to another point in the code.
- `frag_addq_cmpi_ble_moveq_move_bsr_bra`: Short code fragment that adds 1 to a fixed memory address, then compares a fixed memory address with 4, then branches if the comparison was less or equal, then loads 1 into d0, then copies d0 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `frag_bsr_moveq_move_cmp_bne_bra`: Short code fragment that calls another routine, then loads 1 into d0, then copies d0 to the memory at an offset from a5, then loads 5 into d1, then compares d1 with a fixed memory address, then branches if the last result was not zero, then copies d0 to a fixed memory address, then loads 1 into d0, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `initialize_game_state_3`: Sets up initial game state variables including display flags, graphics parameters, and window management settings.
- `frag_jsr_bsr_bra_3`: Short code fragment that calls another routine (4 times in a row), then jumps to another point in the code.
- `initialize_game_state_4`: Sets up initial game state variables including display configuration, graphics parameters, and input handling flags.
- `initialize_game_display`: Initializes graphics display by setting up color registers, clearing the raster, and drawing text elements for score and mission information.
- `draw_text_pattern`: Draws a text pattern using graphics operations with specific pen settings and coordinates, looping through a grid of positions to place characters.
- `draw_text_at_position`: Moves the graphics cursor to specified coordinates, sets pen colors, and draws text at those positions using graphics library functions.
- `frag_pea_bsr_addq_rts`: Short code fragment that pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then adds 8 to a7, then returns.
- `frag_pea_bsr_addq_rts_2`: Short code fragment that pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then adds 8 to a7, then returns.
- `frag_pea_bsr_addq_rts_3`: Short code fragment that pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then adds 8 to a7, then returns.
- `frag_pea_bsr_addq_rts_4`: Short code fragment that pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then adds 8 to a7, then returns.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `update_sprite_position_1`: Updates the position and appearance of a sprite using graphics library functions with fixed coordinate values and calls another routine to draw text at specific coordinates.
- `update_sprite_position_2`: Updates the position and appearance of a sprite using graphics library functions with different fixed coordinate values and calls another routine to draw text at specific coordinates.
- `update_sprite_position_3`: Updates the position and appearance of a sprite using graphics library functions with specific coordinate values and calls another routine to draw text at specific coordinates.
- `update_sprite_position_4`: Updates the position and appearance of a sprite using graphics library functions with calculated coordinates and calls another routine to draw text at specific coordinates.
- `call_change_sprite_2`: Library stub: loads its arguments and the graphics library base, calls ChangeSprite and returns its result to the caller.
- `initialize_graphics`: Initializes graphics resources by setting up color palettes, sprite configurations, and clearing display areas.
- `initialize_display`: Initializes graphics display by setting up color registers, clearing the raster, and drawing text elements for score and mission information.
- `update_sprite_attributes`: Copies data from global memory locations to various sprite attribute tables, updating their values with specific constants and parameters.
- `set_sprite_flags_and_update`: Checks a flag value and if zero, writes multiple sprite attributes to memory locations before setting the flag to 8 and calling another routine.
- `update_sprite_attributes_part2`: Writes sprite attribute data to memory locations using global variables as source and destination addresses, then calls a routine to update additional attributes.
- `update_sprite_attributes_part3`: Copies sprite attribute values from global memory locations to various tables, setting specific constants and calling a routine to finalize updates.
- `update_object_fields`: Loads values from global tables into multiple memory locations pointed to by table entries, then sets a global variable to 8 before calling another routine and updating more memory locations.
- `update_graphics_data`: Writes various 16-bit values from memory locations to specific addresses in a table, then calls another routine and writes additional data to the same table.
- `initialize_display_state`: Checks a global variable for zero value, and if true, writes several 16-bit values to addresses in a table, sets the global variable to 3, then calls another routine and writes additional data.
- `update_graphics_data_2`: Writes various 16-bit values from memory locations to specific addresses in a table, then calls another routine and writes additional data to the same table.
- `update_object_fields_2`: Loads values from a table into multiple memory locations, then sets a global variable to 3 before calling another routine and updating additional memory locations.
- `update_graphics_with_wait`: Writes various 16-bit values from memory locations to specific addresses in a table, then calls another routine, writes additional data, makes an OS library call, and returns.
- `set_display_attributes`: Writes a fixed 16-bit value to one address, then writes several 16-bit values from memory locations to addresses in a table, sets a global variable to 5, then calls another routine and writes additional data.
- `update_display_parameters`: Writes several 16-bit values from memory locations to addresses in a table, sets a global variable to 8, and returns.
- `update_graphics_with_os_call`: Writes various 16-bit values from memory locations to specific addresses in a table, makes an OS library call, writes additional data, makes another OS library call, and returns.
- `update_palette_animation`: Saves registers, waits for vertical blank, copies data from one memory location to another, waits for vertical blank again, loads RGB color values, and repeats this process 24 times.
- `frag_move_movea_jsr_lea_moveq_addq_bra`: Short code fragment that copies d5 to a fixed memory address, then copies a fixed memory address to a0, then copies a fixed memory address to a6, then calls another routine, then copies a fixed memory address to a0, then loads the address of a fixed memory address into a1, then loads 32 into d0, then calls another routine, then adds 1 to d7, then jumps to another point in the code.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `process_input_loop_2`: Processes input messages in a loop until a condition is met, updating a counter and checking mouse coordinates against specific ranges.
- `compare_memory_blocks`: Compares memory blocks in a nested loop structure, performing byte-by-byte comparisons and calling another routine with parameters when certain conditions are met.
- `compare_tile_data`: Compares tile data blocks in a loop structure, performing byte-by-byte comparisons and calling another routine with parameters when certain conditions are met.
- `copy_memory_blocks`: Copies 20 bytes between different memory locations in a table based on parameters, then copies another 20 bytes between different memory locations, and finally copies 20 bytes from one location to another.
- `copy_tile_data_2`: Copies 20 bytes of tile data between three different memory locations using parameters as indices into a global table, with overlapping read and write operations.
- `update_text_input`: Handles text input updates by moving a cursor, setting pen colors, and drawing characters on screen while managing a text buffer.
- `initialize_graphics_and_input_loop`: Initializes graphics resources including sprite changes, RGB loading, and text rendering for mission display.
- `process_input_loop`: Processes input messages in a loop until a condition is met, updating a counter and checking mouse coordinates against specific ranges.
- `frag_bsr_jsr_rts`: Short code fragment that calls another routine (3 times in a row), then returns.
- `copy_byte_blocks`: Copies 20 bytes from 12 different source tables to 12 corresponding destination locations in a global variable block.
- `copy_byte_blocks_2`: Copies 20 bytes from multiple source tables to corresponding locations in a global structure, repeating this operation 16 times with different source and destination offsets.
- `frag_bsr_jsr_rts_2`: Short code fragment that calls another routine (3 times in a row), then returns.
- `render_score_display`: Iterates through a grid of score elements, calculates text positions, and renders character data using graphics routines.
- `render_score_lines`: Iterates through a sequence of score-related data, rendering text elements at calculated positions using a global raster port.
- `update_score_display`: Updates and displays score-related text elements on screen by clearing buffers, parsing string sequences, and rendering formatted text at specific coordinates.
- `update_game_state_3`: Updates game state variables including counters and flags based on conditional checks, then calls other routines to handle rendering and sprite updates.
- `update_sprite_colors`: Processes sprite color data by extracting high and low nibbles from a word value, using these values as indices to access color tables, and then calling graphics routines to load RGB4 color data and move sprites.
- `render_hud_elements`: Renders text elements for fuel, score, and ship counts using graphics routines, updates global variables with computed values, and handles conditional display logic based on game state flags.
- `frag_jsr_rts`: Short code fragment that calls another routine, then returns.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_jsr_rts_2`: Short code fragment that calls another routine, then returns.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `validate_index`: Validates an index value against a table of conditions and returns a boolean result based on the comparison.
- `frag_bra_38`: Short code fragment that jumps to another point in the code.
- `frag_bra_39`: Short code fragment that jumps to another point in the code.
- `frag_bra_40`: Short code fragment that jumps to another point in the code.
- `frag_bra_41`: Short code fragment that jumps to another point in the code.
- `frag_bra_42`: Short code fragment that jumps to another point in the code.
- `frag_bra_43`: Short code fragment that jumps to another point in the code.
- `frag_bra_44`: Short code fragment that jumps to another point in the code.
- `frag_bra_45`: Short code fragment that jumps to another point in the code.
- `frag_bra_46`: Short code fragment that jumps to another point in the code.
- `frag_bra_47`: Short code fragment that jumps to another point in the code.
- `frag_bra_48`: Short code fragment that jumps to another point in the code.
- `frag_bra_49`: Short code fragment that jumps to another point in the code.
- `frag_bra_50`: Short code fragment that jumps to another point in the code.
- `frag_bra_51`: Short code fragment that jumps to another point in the code.
- `frag_bra_52`: Short code fragment that jumps to another point in the code.
- `frag_bra_53`: Short code fragment that jumps to another point in the code.
- `frag_bra_54`: Short code fragment that jumps to another point in the code.
- `frag_bra_55`: Short code fragment that jumps to another point in the code.
- `frag_bra_56`: Short code fragment that jumps to another point in the code.
- `frag_bra_57`: Short code fragment that jumps to another point in the code.
- `frag_bra_58`: Short code fragment that jumps to another point in the code.
- `frag_bra_59`: Short code fragment that jumps to another point in the code.
- `frag_bra_60`: Short code fragment that jumps to another point in the code.
- `frag_bra_61`: Short code fragment that jumps to another point in the code.
- `frag_bra_62`: Short code fragment that jumps to another point in the code.
- `frag_bra_63`: Short code fragment that jumps to another point in the code.
- `frag_bra_64`: Short code fragment that jumps to another point in the code.
- `frag_bra_65`: Short code fragment that jumps to another point in the code.
- `frag_move_subq_bne_moveq_bra`: Short code fragment that copies a fixed memory address to d0, then subtracts 3 from d0, then branches if the last result was not zero, then loads 1 into d7, then jumps to another point in the code.
- `frag_move_subq_bne_moveq_bra_2`: Short code fragment that copies a fixed memory address to d0, then subtracts 1 from d0, then branches if the last result was not zero, then loads 1 into d7, then jumps to another point in the code.
- `frag_move_subq_bne_moveq_bra_3`: Short code fragment that copies a fixed memory address to d0, then subtracts 1 from d0, then branches if the last result was not zero, then loads 1 into d7, then jumps to another point in the code.
- `check_collision_and_set_flag`: Performs bitwise operations on two 16-bit values, checks if the result is non-zero, and if so, sets a global flag to one while clearing another global variable before making additional calls.
- `frag_cmpi_bge_moveq_bra`: Short code fragment that compares a fixed memory address with 2, then branches if the comparison was greater or equal, then loads 1 into d7, then jumps to another point in the code.
- `check_and_load`: Tests a word value at a fixed memory location and branches if zero, otherwise copies that value to a register, extends it to long format, adds it to itself, loads another word value, extends it to long format, compares the extended values, and branches if not equal.
- `frag_move_moveq_cmp_bne_bra`: Short code fragment that copies a fixed memory address to d0, then loads 20 into d1, then compares d0 with d1, then branches if the last result was not zero, then loads 1 into d7, then jumps to another point in the code.
- `frag_move_subq_bne_moveq_bra_4`: Short code fragment that copies a fixed memory address to d0, then subtracts 4 from d0, then branches if the last result was not zero, then loads 1 into d7, then jumps to another point in the code.
- `frag_move_subq_bne_moveq_bra_5`: Short code fragment that copies a fixed memory address to d0, then subtracts 4 from d0, then branches if the last result was not zero, then loads 1 into d7, then jumps to another point in the code.
- `frag_move_bne_moveq_bra`: Short code fragment that copies a fixed memory address to d0, then branches if the last result was not zero, then loads 1 into d7, then jumps to another point in the code.
- `frag_move_bne_moveq_bra_2`: Short code fragment that copies a fixed memory address to d0, then branches if the last result was not zero, then loads 1 into d7, then jumps to another point in the code.
- `frag_moveq_bra_5`: Short code fragment that loads 1 into d7, then jumps to another point in the code.
- `frag_move_cmpi_bge_moveq_bra`: Short code fragment that copies a fixed memory address to d0, then compares d0 with 500, then branches if the comparison was greater or equal, then loads 1 into d7, then jumps to another point in the code.
- `frag_tst_bne_beq_move_cmp_moveq_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was zero, then copies a fixed memory address to d0, then copies a fixed memory address to d1, then compares d0 with d1, then branches if the last result was not zero, then loads 1 into d7, then jumps to another point in the code.
- `frag_move_moveq_cmp_bls_bra`: Short code fragment that copies a fixed memory address to d0, then loads 50 into d1, then compares d0 with d1, then branches if the comparison was lower or same (unsigned), then loads 1 into d7, then jumps to another point in the code.
- `frag_move_cmpi_bge_moveq_bra_2`: Short code fragment that copies a fixed memory address to d0, then compares d0 with 200, then branches if the comparison was greater or equal, then loads 1 into d7, then jumps to another point in the code.
- `frag_move_subq_bne_moveq_bra_6`: Short code fragment that copies a fixed memory address to d0, then subtracts 4 from d0, then branches if the last result was not zero, then loads 1 into d7, then jumps to another point in the code.
- `frag_move_moveq_cmp_ble_bra`: Short code fragment that copies a fixed memory address to d0, then loads 50 into d1, then compares d0 with d1, then branches if the comparison was less or equal, then loads 1 into d7, then jumps to another point in the code.
- `frag_move_cmpi_bge_moveq_bra_3`: Short code fragment that copies a fixed memory address to d0, then compares d0 with 650, then branches if the comparison was greater or equal, then loads 1 into d7, then jumps to another point in the code.
- `frag_tst_beq_move_muls_ext_cmp_bne_move`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies a fixed memory address to d0, then multiplies d0 by 3 (signed), then copies a fixed memory address to d1, then sign-extends d1, then compares d1 with d0, then branches if the last result was not zero, then loads 1 into d7, then jumps to another point in the code.
- `frag_move_moveq_cmp_bgt_bra`: Short code fragment that copies a fixed memory address to d0, then loads 3 into d1, then compares d0 with d1, then branches if the comparison was greater, then loads 1 into d7, then jumps to another point in the code.
- `frag_tst_beq_move_cmp_bne_moveq_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies a fixed memory address to d0, then copies a fixed memory address to d1, then compares d0 with d1, then branches if the last result was not zero, then loads 1 into d7, then jumps to another point in the code.
- `frag_move_moveq_cmp_bcc_bra`: Short code fragment that copies a fixed memory address to d0, then loads 23 into d1, then compares d0 with d1, then branches if the carry flag is clear, then loads 1 into d7, then jumps to another point in the code.
- `frag_tst_bne_moveq_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads 1 into d7, then jumps to another point in the code.
- `frag_tst_beq_bne_moveq_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then tests a fixed memory address, then branches if the last result was not zero, then loads 1 into d7, then jumps to another point in the code.
- `frag_tst_bne_moveq_bra_2`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads 1 into d7, then jumps to another point in the code.
- `frag_tst_bne_moveq_bra_3`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads 1 into d7, then jumps to another point in the code.
- `frag_moveq_move_movem_rts`: Short code fragment that loads 0 into d7, then copies d7 to d0, then restores saved registers from the stack, then returns.
- `update_frame_counter`: Increments a global frame counter and performs bitwise operations on it before storing the result back.
- `frag_move_jmp_3`: Short code fragment that copies 0 to d0, then jumps to another point in the code.
- `frag_move_jmp_4`: Short code fragment that copies 8 to d0, then jumps to another point in the code.
- `frag_move_jmp_5`: Short code fragment that copies 16 to d0, then jumps to another point in the code.
- `call_library_vector_30`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `update_gravity_fields`: Processes gravity field data by clearing flags, updating acceleration values, and managing collision detection for multiple game elements.
- `update_acceleration_values`: Updates acceleration values in a data structure based on input parameters and performs arithmetic operations with bit shifts.
- `process_acceleration_data`: Processes acceleration data by adding values from arrays, clamping results to a range, and performing bit shifting operations.
- `handle_acceleration_update`: Handles acceleration updates by reading from fixed memory locations, adding values, and performing arithmetic operations with bit shifts.
- `update_line_coordinates`: Updates line segment coordinates by reading from tables, performing arithmetic operations, clamping values within bounds, and storing results back to memory locations.
- `initialize_particles`: Initializes particle data structures by setting up coordinates and flags, performing boundary checks and value adjustments based on computed random values.
- `update_game_elements`: Processes game elements in a nested loop structure, checking conditions and updating values in multiple tables based on calculated offsets.
- `process_rendering_data`: Iterates through three different data ranges and calls another routine with shifted values from specific memory locations.
- `copy_graphics_data`: Copies graphics data between memory locations using indexed addressing, performs bit manipulation on coordinates, and sets up display list parameters before drawing.
- `frag_addq_bra`: Short code fragment that adds 1 to d6, then jumps to another point in the code.
- `setup_graphics_display_list`: Initializes graphics display list parameters including flags, coordinates, and drawing settings before calling the graphics library to draw.
- `process_rendering_data_2`: Processes rendering data by copying and transforming values between different memory locations using indexed addressing and bit manipulation operations.
- `perform_bitwise_operation`: Performs a bitwise XOR operation on data read from memory locations after validating address ranges and performing arithmetic calculations.
- `compute_logical_and`: Computes a logical AND operation between bytes read from memory locations after performing arithmetic operations and address calculations.
- `update_bitwise_operation`: Performs another bitwise XOR operation on data read from memory locations after validating address ranges and performing arithmetic calculations.
- `draw_line_segment`: Draws a line segment between two points after validating coordinate ranges and setting drawing modes.
- `compute_logical_and_2`: Computes another logical AND operation between bytes read from memory locations after performing arithmetic operations and address calculations.
- `perform_complex_bitwise_operation`: Performs a complex bitwise operation involving multiple memory reads, address validations, and XOR operations on data values.
- `compute_logical_and_3`: Computes a third logical AND operation between bytes read from memory locations after performing arithmetic operations and address calculations.
- `update_gravity_vectors`: Processes gravity vector data from a table, modifies position and velocity values based on distance calculations, and updates corresponding entries in the table.
- `update_sprite_positions_2`: Updates sprite positions based on calculated offsets and handles collision detection with boundaries.
- `update_gravity_vector`: Processes gravity-related calculations involving horizontal and vertical components, updates global variables with computed values, and performs bit manipulation on a table entry before returning a calculated result.
- `process_gravity_data`: Processes gravity-related data by reading values from multiple memory locations, performing fixed-point arithmetic operations, and updating global variables based on comparisons and calculations.
- `initialize_audio_system`: Initializes audio device resources by allocating memory blocks for device structures, setting up message ports, and configuring device pointers.
- `cleanup_resources`: Cleans up allocated resources by closing devices, freeing memory blocks, and clearing pointers in a structured sequence of conditional checks.
- `process_message`: Retrieves a message from a global port, processes its data, updates global variables based on message content, and sends a reply message.
- `frag_move_tst_bpl_addq_addi_bra`: Short code fragment that copies the memory at an offset from a5 to d0, then tests d0, then branches if the last result was not negative, then adds 1 to the memory at an offset from a5, then adds 288 to the memory at an offset from a5, then jumps to another point in the code.
- `process_gravity_message`: Retrieves a message from a global port, processes its data, updates global variables based on message content, and sends a reply message.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `handle_message`: Retrieves a message from a global queue and processes it by clearing its successor pointer and setting a status byte, then returns a boolean indicating whether a message was retrieved.
- `initialize_game_state`: Initializes game state variables by clearing a global counter, setting up buffer pointers, and configuring various flags and values in global memory locations.
- `fix_point_multiply`: Performs fixed-point multiplication of two 32-bit values and stores the result in a global variable, using a specialized routine for computing the product and another for normalization.
- `initialize_counter`: Initializes a global variable to zero, then iterates a loop three times calling another routine with the loop counter as parameter.
- `initialize_system_components`: Initializes system components by validating data structures, allocating memory, and setting up internal state variables through a series of conditional checks and memory operations.
- `manage_memory_blocks`: Manages memory blocks by iterating through a loop up to fifteen times, calling another routine with the loop counter, and processing a linked list of memory nodes when a global variable is non-zero.
- `allocate_memory_block`: Calculates memory requirements based on two input parameters, allocates memory using a system call, and handles allocation failure by freeing previously allocated memory.
- `frag_move_beq_movem_rts`: Short code fragment that copies d7 to the memory at an offset from a2, then copies d6 to the memory at an offset from a2, then copies a3 to d0, then branches if the last result was zero, then copies a2 to the memory at a3, then copies a2 to d0, then restores saved registers from the stack, then returns.
- `free_memory_chain`: Processes a linked list starting at an offset in a global table, frees each node's memory using another routine, and clears the list head pointer.
- `allocate_memory`: Allocates memory block with aligned size based on input parameter, clears the allocated memory block using a graphics routine, and returns the pointer to the allocated block or null if allocation fails.
- `deallocate_memory`: Frees a memory block previously allocated by another routine, performing alignment calculations and calling a system routine to release the memory.
- `update_interrupt_data`: Updates interrupt-related data in a structure, modifies interrupt enable register, and processes input data by copying values from source to destination with adjustments.
- `process_collision`: Processes collision detection by checking object boundaries and updating position data, then calls a handler routine to manage the collision event.
- `frag_movem_jsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `create_structure`: Allocates memory for a structure of fixed size, initializes its fields including a status byte and linked list pointers, and returns a pointer to the initialized structure or null if allocation fails.
- `destroy_structure`: Frees a previously allocated structure by setting specific bytes to indicate deallocation, updating linked list pointers, and calling a system routine to release the memory block.
- `frag_movem_movea_move_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to a2, then copies the memory at an offset from a7 to d2, then copies a fixed memory address to a3, then copies d2 to d4, then jumps to another point in the code.
- `frag_movea_clr_move_bra`: Short code fragment that copies a2 to a1, then clears d0, then copies the memory at a0 (advancing a0) to d0, then jumps to another point in the code.
- `frag_clr_move_bmi_beq_add_adda_dbra_bra`: Short code fragment that clears d1, then copies the memory at a0 (advancing a0) to d1, then branches if the last result was negative, then branches if the last result was zero, then adds d1 to d1, then adds an indexed entry from a3 to a1, then loops back while counting down d0, then jumps to another point in the code.
- `frag_move_asr_andi_add_neg_jmp`: Short code fragment that copies the memory at a0 (advancing a0) to d1, then copies the memory at a0 (advancing a0) to d3, then copies d1 to d5, then shifts d5 right by 3, then masks d1 with 7, then adds d1 to d1 (2 times in a row), then negates d1, then jumps to another point in the code.
- `fill_pattern_loop`: Writes a byte value to memory locations spaced by a fixed offset, iterating a specified number of times using a loop counter.
- `frag_andi_move_asr_add_neg_jmp`: Short code fragment that masks d1 with 127, then copies d1 to d5, then shifts d5 right by 3, then masks d1 with 7, then adds d1 to d1 (2 times in a row), then negates d1, then jumps to another point in the code.
- `copy_and_advance`: Copies bytes from a source buffer to a destination with offset advancement, handling control codes and repeated patterns while updating pointers and counters.

### wait

- `find_max_and_prepare_buffer_3`: Walks a linked list to find the maximum value, writes a header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra_5`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_character_data`: Initializes multiple fields in a data structure with zero values, updates a pointer value, and performs conditional checks on indexed table entries before branching based on their contents.
- `update_character_data`: Reads character data from a table using indexed offsets, updates multiple structure fields with parsed values, and performs conditional calls based on character code ranges.
- `frag_move_lsl_tst_beq_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then copies the memory at an offset from a1 to the memory at an offset from a1, then jumps to another point in the code.
- `update_game_timing`: Updates game timing values by performing bit shifts, arithmetic operations, and function calls to modify various time-related parameters stored in memory locations pointed to by registers.
- `process_flux_character`: Reads a character from a buffer using an index, validates its range, and updates multiple global state variables based on the character's value.
- `validate_character_range`: Checks if a character from a buffer falls within specific numeric ranges and updates flags accordingly.
- `update_flux_state`: Reads and processes game state values from a buffer, performs arithmetic operations on them, and stores results to global variables.
- `update_game_state_2`: Processes game state updates by reading values from a buffer, performing arithmetic operations on them, and storing results to global variables.
- `process_game_loop`: Initializes counter variables, performs conditional jumps based on comparison results, and handles sequential game state updates through multiple library calls with varying parameters.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.

### Disk-Validator

- `initialize_validator`: Sets up validation state variables and initializes data structures based on global configuration.

### mathtrans.library

- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (illegal) and then falls through into the code that follows, with no return of its own.
- `frag_move_rts_2`: Short code fragment that copies a0 to a fixed memory address, then returns.
- `free_memory_and_clear_flag`: Checks if a word at offset 32 of the structure in a6 is zero, and if so, frees memory using exec.FreeMem and clears bit 3 of the status byte at offset 34 of the structure.
- `frag_bset_moveq_rts`: Short code fragment that sets bit 3 of the memory at an offset from a6, then loads 0 into d0, then returns.
- `initialize_library_state`: Library code that checks a flag byte at offset 14 of a structure in a6; if clear, it increments a 16-bit counter at offset 32 and, if the counter is 1, stores a global pointer and calls another routine to store its result in a global variable, otherwise it returns -1.
- `decrement_counter_and_call`: Library code that decrements the 16-bit counter at offset 32 of the structure at A6.
- `frag_andi_bsr_ori_rts`: Short code fragment that masks d0 with 127, then calls another routine, then merges 2 into the condition codes, then returns.
- `process_bitfield_value`: Processes a byte value in d0 by shifting and masking bits, then performs iterative arithmetic operations to build a result in registers d4, d5, and d6 based on bit comparisons.
- `adjust_bitfield_value`: Library code that sets the bit selected by register D1 in D0, then repeatedly shifts a running difference with a doubling accumulator until a termination condition is met.
- `frag_move_tst_jsr_bset_bclr_bra`: Short code fragment that copies d0 to d7, then tests d7, then calls another routine, then sets bit 1 of d0, then clears bit 3 of d0, then jumps to another point in the code.
- `call_jump_table_entries`: Calls function pointers located at fixed offsets from a register-derived base in an alternating pattern, then calls a third entry once and calls the second entry once more.
- `frag_clr_bra_2`: Short code fragment that clears d1, then jumps to another point in the code.
- `process_math_operations`: Processes mathematical operations using a function table based on input values, with conditional execution paths and recursive calls, then returns a modified result.
- `execute_math_operations_2`: Processes mathematical operations using function pointers from a table based on input values, with conditional execution paths and recursive calls.
- `execute_math_operations`: Executes a series of mathematical operations based on input parameters, calling different routines through function pointers in a5 depending on the values of d4, d6 and d7.
- `execute_with_conditional_calls`: Executes a series of conditional operations based on d7 and d4 values, calling routines through pointers in a5 with specific parameters, then copies results between registers.
- `frag_move_jsr_bra`: Short code fragment that copies d2 to d0, then calls another routine, then copies d0 to d2, then jumps to another point in the code.
- `frag_move_tst_bne_bra`: Short code fragment that copies d2 to d0, then tests d4, then branches if the last result was not zero, then copies an address to d2, then jumps to another point in the code.
- `mask_return_value`: The library code calls a function through a pointer stored in a global variable twice, then calls another routine and returns its result with certain bits cleared.
- `frag_move_bra_6`: Short code fragment that copies 65534 to the stack, then jumps to another point in the code.
- `frag_move_bra_7`: Short code fragment that copies 65535 to the stack, then jumps to another point in the code.
- `frag_move_bra_cmpi_bhi_addq_tst_rts`: Short code fragment that copies 1 to the stack, then jumps to another point in the code, then compares d7 with 184, then branches if the comparison was higher (unsigned), then adds 2 to a7, then tests d7, then returns.
- `process_fixed_point_arithmetic`: Processes a byte value in d7 through various arithmetic and bit manipulation operations, including conditional jumps, shifts, and iterations involving fixed-point values and table lookups.
- `frag_move_bmi_cmpi_bhi_moveq_rts_asr_ad`: Short code fragment that copies d6 to d4, then branches if the last result was negative, then compares d6 with 255, then branches if the comparison was higher (unsigned), then loads 0 into d6, then returns, then shifts d4 right by 8, then adds 1 to d4, then branches if the last result was zero, then jumps to another point in the code.
- `frag_movem_move_moveq_jsr_rts`: Short code fragment that saves registers on the stack, then copies d0 to d7, then loads 0 into d1, then calls the routine whose address is in a0, then saves registers on the stack, then restores saved registers from the stack, then returns.
- `frag_movem_move_moveq_jsr_rts_2`: Short code fragment that saves registers on the stack, then copies d1 to d6, then copies d0 to d7, then loads 0 into d1, then calls the routine whose address is in a0, then saves registers on the stack, then restores saved registers from the stack, then returns.
- `frag_lea_bra`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_3`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_4`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_5`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_6`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_7`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_8`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_9`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_10`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_11`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_12`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_13`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_14`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_15`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_16`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `mathtrans_call_vector_store_d7`: Loads a library vector address into a0, saves d3-d7, calls the vector with d1 zeroed, then stores d7 through the returned pointer and returns d6 in d0.
- `frag_lea_bra_17`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_18`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_19`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_20`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_21`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_22`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_23`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_24`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_25`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_26`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_27`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_28`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_29`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_30`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_31`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_32`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_33`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_34`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_movem_adda_move_jsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then saves registers on the stack, then adds a fixed memory address to a0, then copies d6 to d1, then copies d7 to d0, then calls the routine whose address is in a0, then saves registers on the stack, then restores saved registers from the stack (2 times in a row), then returns.
- `frag_movem_adda_move_jsr_rts`: Short code fragment that saves registers on the stack, then adds a fixed memory address to a0, then copies d7 to d0, then calls the routine whose address is in a0, then copies d0 to d7, then restores saved registers from the stack, then returns.
- `call_library_vector_414`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_528`: Library stub: loads a library base from a global variable and calls the library function at offset minus 528 of that base, returning its result to the caller.
- `call_library_vector_552`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `normalize_and_shift_value`: Normalizes a byte value in d7 by masking and comparing against constants, then performs bit-shifting operations on a fixed-point value while executing a loop with decrementing counters.
- `frag_lsr_moveq_move_lea_bra`: Short code fragment that shifts d7 right by d7, then loads 0 into d6, then copies an address to d5, then loads the address of a fixed memory address into a0, then loads 24 into d1, then loads 1 into d2, then jumps to another point in the code.
- `execute_loop_with_branching`: The library code executes a loop that performs bit-shifting and decrementing, potentially calling other routines if a counter reaches a certain value.
- `validate_and_transform`: Validates a byte value from a register by masking its upper bits, then calls another routine to process the value.
- `transform_and_validate`: Calls a routine to process a byte value from a register, then performs validation checks on the result.
- `conditional_arithmetic_operation`: Performs a conditional arithmetic operation on a byte value from a register by testing if it's zero, incrementing it if not, then calling routines to process the value.
- `frag_move_roxr_bra`: Short code fragment that copies an address to d7, then rotates d7 right through the extend flag by 1, then jumps to another point in the code.
- `frag_move_bra_8`: Short code fragment that copies an address to d7, then jumps to another point in the code.
- `frag_move_tst_bpl_moveq_bra`: Short code fragment that copies the top of the stack to d6, then tests d6, then branches if the last result was not negative, then loads 0 into d7, then jumps to another point in the code.
- `frag_moveq_lsr_ori_movem_rts`: Short code fragment that loads 255 into d7, then shifts d7 right by 1, then merges 2 into the condition codes, then restores saved registers from the stack, then returns.
- `frag_move_lea_tst_rts`: Short code fragment that copies an address to d7, then loads the address of the memory at an offset from a7 into a7, then tests d7, then returns.
- `process_fixed_point_value`: Processes a byte value from a register by masking its upper bits, performing several arithmetic operations including shifts and subtractions, then stores the result in memory at the stack pointer offset.
- `initialize_fixed_point`: Initializes a fixed-point value in a register by loading a constant, performing bit shifts based on an input byte, and setting up control variables for subsequent operations.
- `perform_bitwise_operations`: Performs bitwise arithmetic operations on registers d5, d6, d7, and memory locations through a loop that shifts values and updates counters based on conditional branches.
- `frag_sub_add_dbra_rts`: Short code fragment that subtracts d4 from d5, then subtracts d3 from d6, then adds the memory at a0 (advancing a0) to d7, then loops back while counting down d1, then returns.
- `frag_tst_beq_bpl_andi_bsr_ori_rts`: Short code fragment that tests d7, then branches if the last result was zero, then branches if the last result was not negative, then masks d7 with 127, then calls another routine, then merges 2 into the condition codes, then returns.
- `frag_moveq_bra_6`: Short code fragment that loads 255 into d7, then jumps to another point in the code.
- `perform_fixed_point_calculation`: Performs fixed-point arithmetic calculations by loading values into registers, executing loops with bit-shifting operations, and calling other routines for specific mathematical functions.
- `execute_complex_loop_with_branching`: Executes a loop involving bit-shifting and conditional jumps, potentially calling other routines and performing arithmetic on a fixed-point value with iterative adjustments.
- `frag_jsr_move_rts`: Short code fragment that calls another routine (2 times in a row), then copies an address to d6, then calls another routine, then copies d0 to the condition codes, then returns.
- `frag_tst_bpl_andi_bsr_ori_rts`: Short code fragment that tests d7, then branches if the last result was not negative, then masks d7 with 127, then calls another routine, then merges 2 into the condition codes, then returns.
- `frag_jsr_movem_jmp`: Short code fragment that calls another routine, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.
- `frag_add_beq_eori_asr_subi_swap_rol_rts`: Short code fragment that adds d7 to d7, then branches if the last result was zero, then exclusive-ors 128 into d7, then shifts d7 right by 1, then subtracts 130 from d7, then swaps the halves of d7, then rotates d7 left by 7, then returns.
- `frag_swap_ror_eori_add_bvs_addq_rts`: Short code fragment that swaps the halves of d7, then rotates d7 right by 7, then exclusive-ors 128 into d7, then adds d7 to d7, then branches if the overflow flag is set, then adds 5 to d7, then branches if the overflow flag is set, then exclusive-ors 128 into d7, then rotates d7 right by 1, then returns.
- `frag_bcc_cmpi_beq_bne_addi_ror_tst_bra`: Short code fragment that branches if the carry flag is clear, then compares d7 with 124, then branches if the last result was zero, then compares d7 with 126, then branches if the last result was not zero, then adds 133 to d7, then rotates d7 right by 1, then tests d7, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_andi_tst_beq_moveq_bra`: Short code fragment that masks d7 with 65279, then tests d7, then branches if the last result was zero, then tests d7, then loads 0 into d7, then jumps to another point in the code.
- `frag_cmpi_bne_lsr_bra`: Short code fragment that compares d7 with 254, then branches if the last result was not zero, then shifts d7 right by 8, then shifts d7 right by 1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_lsl_moveq_roxr_ori_bra`: Short code fragment that shifts d7 left by 8, then loads 255 into d7, then rotates d7 right through the extend flag by 1, then merges 2 into the condition codes, then jumps to another point in the code.
- `frag_moveq_bra_7`: Short code fragment that loads 0 into d7, then jumps to another point in the code.
- `normalize_fixed_point_value`: The library code normalizes a signed 32-bit fixed-point value in D6 by swapping its high and low words, adjusting a shift count based on sign and magnitude, then left-shifting the value while decrementing the count until the count reaches zero or the value overflows, returning early on overflow.

### Dr. Plummet's House of Flux.adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_and_call_library_routines`: Calls library functions multiple times with different parameters using a fixed address in a6, each call passing specific values in d1, d2, and d3 registers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_3`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_4`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_4`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
