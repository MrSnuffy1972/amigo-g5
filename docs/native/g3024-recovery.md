# Game 3024 (car v2.0 (1989)(a. bjerin)[cr vf]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03024). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 30 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 3 raw-word lines |
| Functions named and described | pass, 465 of 465 named (25 author symbols), 465 of 465 described (274 by rule, 155 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 5353 of 5353 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 12973 of 12973 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 173053 |
| code | 42066 |
| data | 175923 |
| padding | 8830 |
| unused | 501248 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Car v2.0 (1989)(A. Bjerin)[cr VF].adf:Type | 2 | 434 | 12 |
| Disk-Validator | 1 | 386 | 1 |
| Car v2.0 (1989)(A. Bjerin)[cr VF].adf:intro | 1 | 89 | 3 |
| Car v2.0 (1989)(A. Bjerin)[cr VF].adf:car | 30 | 12054 | 448 |
| Car v2.0 (1989)(A. Bjerin)[cr VF].adf:bootblock | 1 | 10 | 1 |

## Cases handled

- car v2.0 (1989)(a. bjerin)[cr vf]/Car v2.0 (1989)(A. Bjerin)[cr VF].adf:intro: TetraPack 2.1 (xfd) stream found by ancient scan (126548 -> 266240 bytes) but only 0 of 73 sampled windows are in reference RAM: not used
- car v2.0 (1989)(a. bjerin)[cr vf]/Car v2.0 (1989)(A. Bjerin)[cr VF].adf:intro: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- Car v2.0 (1989)(A. Bjerin)[cr VF].adf:intro

## Copy protection found

- none found

## Functions


### Car v2.0 (1989)(A. Bjerin)[cr VF].adf:Type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_game_state_2`: Initializes game state variables including counters and flags, sets up pointers for game object processing, and prepares data structures for subsequent game loop operations.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `process_game_loop_2`: Manages game loop operations by incrementing counters, performing conditional checks on game state, and calling various routines based on events.
- `process_game_type`: Reads a byte from a calculated memory address using two long values as indices, then performs conditional comparisons against specific constants to determine which routine to call next.
- `process_game_loop`: Manages game loop operations by incrementing counters, performing conditional checks on game state, and calling various routines based on evaluation results.
- `initialize_and_process`: Initializes a value at offset 616 of the structure in a2 to 1, then performs a series of operations including calling another routine multiple times with specific offsets and values, and updates a value at offset 632 of the same structure to 5 before branching to another routine.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_move_movea_jsr_jmp`: Short code fragment that copies 232 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.

### Disk-Validator

- `initialize_game_state`: Sets up initial game parameters including screen buffer pointers, counter values, and memory mappings.

### Car v2.0 (1989)(A. Bjerin)[cr VF].adf:intro

- `decode_stream_data`: Initializes registers and memory pointers, then processes bit streams through multiple conditional branches while handling data copying operations based on shift operations.
- `decode_bit_stream`: Processes a bit stream by shifting bits, handling byte values, and copying data between memory locations while managing conditional branches.
- `decode_data_stream`: Decodes a data stream by shifting bits, processing byte values, and copying data between memory locations while handling conditional branches.

### Car v2.0 (1989)(A. Bjerin)[cr VF].adf:car

- `initialize_and_process_2`: Initializes a data structure at an offset from a global pointer, sets up signal handling and message processing, then performs file operations including directory changes and opening a file based on a message parameter, before returning.
- `cleanup_and_exit`: Performs cleanup operations including library closing, interrupt handling, and message reply operations before returning to the caller.
- `frag_lea_moveq_jsr_move_beq_rts`: Short code fragment that loads the address of a location in the code into a1, then loads 0 into d0, then calls another routine, then copies d0 to the memory at an offset from a4, then branches if the last result was zero, then returns.
- `transform_input_values`: Loads values from a stack frame into registers, performs bitwise operations and conditional shifts on an input value, then stores processed results back to memory locations relative to a5.
- `transform_input_values_2`: Saves and restores register values from the stack, performs conditional arithmetic operations on input parameters, and calls routines to process game state with multiple parameters.
- `execute_wrapped_processing`: Calls another routine, retrieves a value from a subsequent call, and then calls a third routine with five parameters including the retrieved value.
- `process_and_transform_values_2`: Performs complex bitwise manipulations and conditional logic on input values, handles mathematical operations including shifts and rotations, and calls various routines based on comparison results.
- `frag_link_move_bsr_jsr_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to the stack (2 times in a row), then calls bit_manipulate_and_store, then copies an address to d2, then copies an address to d3, then calls frag_movem_bsr_rts, then removes the stack frame held in a5, then returns.
- `bit_manipulate_and_store`: Performs bitwise rotations and conditional logic based on input bitmasks, calls two different routines depending on the input state, and returns immediately.
- `process_input_values`: Loads two long values from the stack frame into registers d0 and d1, calls a function with these values, and branches based on the result.
- `process_and_transform_values`: Processes input values through multiple mathematical operations including bitwise manipulation, conditional shifts, and arithmetic calculations before returning a transformed result.
- `frag_bcs_moveq`: Short code fragment that branches if the carry flag is set, then loads 0 into d0.
- `append_to_buffer`: Appends a byte value to a buffer by incrementing counters, updating buffer pointers, and handling overflow conditions through a call to another routine when the buffer is full.
- `initialize_and_process_3`: Initializes a global variable to zero, calls a routine with specific parameters including a pointer to stack location, then calls another routine with a buffer address and a negative one.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (ori.b, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_movem_bsr_movea_rts`: Short code fragment that saves registers on the stack, then copies several registers to or from memory, then calls another routine, then copies the memory at an offset from a7 to a0, then copies several registers to or from memory, then restores saved registers from the stack, then returns.
- `process_bit_operations`: Processes 32-bit values through bitwise operations including swapping, masking, and shifting based on comparison results, then returns modified data or calls another routine for further processing.
- `set_render_mode`: Reads a value from a pointer, compares it to 1 and 2, and stores either 33 or 34 into a global variable at offset 7960 relative to a4; otherwise it stores 34.
- `transform_bit_rotated_word`: Swaps the two 16-bit halves of a 32-bit value in d0, then branches to a global variable if the high word is zero.
- `transform_and_store_bit_manipulated_value`: Performs bitwise rotations and conditional logic based on input bitmasks, calls two different routines depending on the input state, and returns a bit-swapped result while storing a calculated short integer via a pointer.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `store_input_coordinates`: Copies eight long values from the stack frame to global memory locations starting at offset 7408 relative to a4, then calls a function with a pointer to these values and returns the result of that call.
- `update_car_state`: Updates car state information including counters and position data, handling overflow conditions and branching based on specific value checks before continuing with further processing.
- `frag_lsr_roxr_subq_bne_rts`: Short code fragment that shifts d0 right by 1, then rotates d1 right through the extend flag by 1, then subtracts 1 from d2, then branches if the last result was not zero, then returns.
- `multiply_64bit_by_ten`: Multiplies a 64-bit value held in d0 and d1 by ten using shifts and adds with carry, producing the high word in d0 and the low word in d1.
- `shift_bits_into_decimal_digits`: Runs a 64-iteration loop that shifts a 64-bit value in d0 and d1 left one bit at a time, moving each bit into a 16-bit accumulator in d6 and subtracting ten with a carry into d1 whenever the accumulator exceeds nine.
- `initialize_numeric_input`: Initializes memory locations for numeric input processing and sets up flags based on the first character, then branches to a loop that processes subsequent characters.
- `parse_number`: Processes a numeric value from input, updating memory locations based on digit characters and handling special cases like decimal points and exponents.
- `frag_bsr_move_andi_add_clr_addx_bra`: Short code fragment that calls another routine, then copies the memory at an offset from a1 to d6, then masks d6 with 15, then adds d6 to d1, then clears d6, then adds d6 and the extend flag to d0, then jumps to another point in the code.
- `frag_cmpi_bne_tst_addq_bra`: Short code fragment that compares d6 with 46, then branches if the last result was not zero, then tests the memory at an offset from a1, then branches if the last result was not zero, then adds 1 to the memory at an offset from a1, then jumps to another point in the code.
- `parse_number_2`: Parses a numeric value from input characters, storing the result in a memory location and applying bit masking operations.
- `frag_move_andi_bne_movea_clr_bra`: Short code fragment that copies the memory at an offset from a1 to the stack, then masks the top of the stack with 8192, then branches if the last result was not zero, then copies the memory at an offset from a0 to a2, then clears the memory at a2, then jumps to another point in the code.
- `adjust_coordinate`: Adjusts coordinate values based on a flag, performs bitwise operations and arithmetic shifts, then updates the structure with modified values.
- `frag_tst_beq_bmi_moveq_add_bsr_subq_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was zero, then branches if the last result was negative, then loads 4 into d2, then adds d2 to the memory at an offset from a1, then calls another routine (2 times in a row), then subtracts 1 from the memory at an offset from a1, then jumps to another point in the code.
- `frag_bsr_addq_bra_2`: Short code fragment that calls another routine, then adds 1 to the memory at an offset from a1, then jumps to another point in the code.
- `process_coordinate_data`: Reads coordinate values from a structure, applies bitwise operations and arithmetic shifts to them, then stores the results into another structure while updating a counter.
- `frag_move_beq_rts`: Short code fragment that copies the memory at an offset from a0 to d6, then branches if the last result was zero, then copies 0 to the memory at an offset from a0, then returns.
- `process_game_data`: Saves registers to the stack, reads a pointer from a structure, calls through that pointer, stores a result word to a structure, decrements a counter in the structure, and branches back if the counter is not zero.
- `frag_move_andi_beq_moveq_rts`: Short code fragment that copies the memory at an offset from a1 to the stack, then masks the top of the stack with 2048, then branches if the last result was zero, then loads 255 into d6, then returns.
- `transform_integer_bit_pattern`: Performs complex bitwise shifts, rotations, and masking on a 32-bit value based on a modified offset or temporary or calculated value.
- `validate_input_range`: Loads a value from d0 into d2, checks if it's positive and compares it with a specific constant, branching based on the comparison results to either process or skip further operations.
- `transform_input_value`: Performs bitwise manipulation and conditional shifts on an input value, returning a processed result.
- `compute_bit_logic_result`: Performs bitwise operations and table lookups to return a computed 64-bit or 32-bit result.
- `check_negative_limit`: Moves a value from d0 into d1, tests if it's negative and compares it against another specific constant, taking different execution paths depending on the outcome of these checks.
- `convert_float_to_fixed`: Converts a 32-bit floating-point number into a fixed-point representation by extracting the exponent and mantissa to perform bitwise shifts and normalization.
- `frag_movem_moveq_bra`: Short code fragment that saves registers on the stack, then loads 0 into d4, then loads 0 into d1, then jumps to another point in the code.
- `process_absolute_value`: Clears registers d4 and d1, returns immediately when d0 is zero, makes d0 positive when negative, calls another routine with specific parameters based on whether the absolute value is below an address, otherwise swaps words of d0 and calls the routine again.
- `frag_move_tst_beq_moveq_bra`: Short code fragment that copies d6 to the stack, then tests d0, then branches if the last result was zero, then loads 0 into d6, then jumps to another point in the code.
- `check_magnitude_threshold`: Saves d6 to the stack, checks if d0 is zero, and if d0 is negative, performs a series of shifts and additions to adjust d6 based on the magnitude of d0 before calling another routine or returning.
- `frag_movem_pea_jsr_addq_moveq_eor_swap`: Short code fragment that saves registers on the stack, then pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 4 to a7, then restores saved registers from the stack, then loads 0 into d0, then loads 0 into d1, then exclusive-ors d4 into d0, then swaps the halves of d0, then returns.
- `call_and_mask_shift`: Calls another routine with the argument 2, then returns a 64-bit value whose upper 16 bits are the low word of d4 XORed with 32752 and whose remaining bits are zero.
- `modify_and_swap_bits`: Tests bit 3 of d0 and, when it is set, calls another routine with the argument 4 and clears bit 3 while setting bit 1 of d0.
- `apply_table_rotation`: Normalizes the 32-bit value in d0 by shifting its leading set bit toward the top, looks up a byte from a table indexed by the normalized high word, and combines rotated and shifted copies of d0 and d1 with that count.
- `frag_cmpi_bge_swap_move_clr_subi_bra`: Short code fragment that compares d0 with 32, then branches if the comparison was greater or equal, then swaps the halves of d0, then swaps the halves of d1, then copies d1 to d0, then clears d1, then subtracts 256 from d5, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `calculate_normalized_value`: Normalizes the value in d0 by repeated conditional shifts of 16, 8, 4, 2 and 1 bits while decrementing a bias in d6, then returns a rounded shifted result adjusted by the carry and the accumulated bias.
- `frag_move_or_beq_bchg_rts`: Short code fragment that copies d0 to the stack, then merges d1 into the top of the stack, then branches if the last result was zero, then flips bit 31 of d0, then returns.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `normalize_and_multiply`: Normalizes input values using bitwise operations and table lookups, then performs multiplication and addition operations on the normalized data to produce a final result stored in multiple registers.
- `frag_move_andi_bne_moveq_bra`: Short code fragment that copies d0 to d2, then masks d0 with an address, then branches if the last result was not zero, then loads 0 into d0, then loads 0 into d1, then loads 0 into d2, then jumps to another point in the code.
- `normalize_coordinates`: Processes coordinate data through bit shifting and masking operations, adjusting values based on input parameters and storing results in global variables.
- `shift_and_combine_bits`: Performs bit manipulation operations including shifting, rotating, and masking on data values, then combines results through logical OR operations and returns a modified value.
- `frag_move_jsr_moveq_bra`: Short code fragment that copies 1 to the stack, then calls another routine, then loads 0 into d0, then jumps to another point in the code.
- `frag_move_jsr_swap_or_clr_lea_moveq_bra`: Short code fragment that copies 2 to the stack, then calls another routine, then copies 32752 to d0, then swaps the halves of d2, then merges d2 into d0, then swaps the halves of d0, then clears d0, then loads the address of the memory at an offset from a7 into a7, then loads 0 into d1, then jumps to another point in the code.
- `execute_function_pointer`: Saves the current value of d7 to the stack, loads a value from memory, stores it to another memory location, checks if the value is zero or one, and calls a function through a pointer with a fixed argument.
- `frag_movem_bsr_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `normalize_and_compare`: Processes two 16-bit values by masking their upper bits, XORing them, and comparing the results against thresholds.
- `compare_and_process_values`: Compares multiple register values using various conditional branches, performs arithmetic operations on some values, and returns early in several conditions based on comparison results.
- `frag_movem_bsr_rts_3`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts_4`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (bchg.b) and then falls through into the code that follows, with no return of its own.
- `normalize_fixed_point`: Processes 32-bit fixed-point values in registers d0/d1 and d2/d3, performing bit manipulations, comparisons, and arithmetic operations to normalize the values according to specific criteria.
- `parse_input_string_2`: Initializes a structure with default values, processes characters from a buffer, and handles parsing of specific control characters while updating the structure fields accordingly.
- `frag_ori_bra`: Short code fragment that merges 0 into the memory just below a3 (moving a3 down), then merges 32 into the memory at an offset from a4, then merges 43 into the memory at a6 (advancing a6), then jumps to another point in the code.
- `frag_ori_move_bra`: Short code fragment that merges 0 into the memory at an offset from a5, then copies 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies 1 to the memory at an offset from a5, then jumps to another point in the code.
- `parse_input_string`: Processes characters from a buffer starting at address in a3, storing parsed values into a structure at a5 offset by -5, -10, -14, and -16.
- `frag_tst_beq_movea_lea_move_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then copies the memory at a2 to a0, then loads the address of the memory at an offset from a0 into a1, then copies a1 to the memory at a2, then copies the memory at a0 to d0, then jumps to another point in the code.
- `frag_movea_lea_move_bra`: Short code fragment that copies the memory at a2 to a0, then loads the address of the memory at an offset from a0 into a1, then copies a1 to the memory at a2, then copies the memory at a0 to d0, then copies d0 to the memory at an offset from a5, then jumps to another point in the code.
- `validate_input_pointer`: Checks if an input pointer is valid and branches to another routine if it's not.
- `update_input_buffer`: Updates a pointer in a global structure and stores a value from another global variable at a specific offset.
- `set_default_value`: Sets a default character value in a global structure and updates a counter.
- `parse_numeric_input`: Processes numeric input by converting values to ASCII format and storing them in a buffer.
- `initialize_string_pointer`: Initializes a pointer to a string constant and performs basic pointer arithmetic.
- `frag_moveq_move_movea_lea_clr_bra`: Short code fragment that loads 1 into d0, then copies d0 to the memory at an offset from a5, then copies the memory at a2 to a0, then loads the address of the memory at an offset from a0 into a1, then copies a1 to the memory at a2, then copies the memory at a0 to d0, then copies d0 to the memory at an offset from a5, then clears the memory at an offset from a5, then jumps to another point in the code.
- `frag_moveq_move_bra_3`: Short code fragment that loads 2 into d0, then copies d0 to the memory at an offset from a5, then loads 1 into d0, then copies d0 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `process_car_movement`: Handles car state updates and movement calculations using fixed-point arithmetic.
- `parse_percent_sequences`: Iterates through characters in a string buffer, identifies sequences starting with percent characters, and calls a provided function for each character while processing specific control sequences.
- `process_file_operations`: Processes file operations by validating a pointer, checking a bit in its structure, and calling multiple library routines to seek, read, and validate file data.
- `parse_command_line`: Parses command line arguments from a string, storing up to 32 argument pointers in a table and handling quoted strings.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `initialize_object`: Initializes an object structure by calling another routine to get a value, storing it in multiple fields, and setting flags based on the result.
- `append_byte_to_buffer`: Appends a byte value to a managed buffer structure, updating the buffer's pointer and handling overflow conditions.
- `parse_data_stream_structure`: Iterates through a data buffer by advancing pointers and evaluating type tags to manage state flags.
- `update_input_state`: Processes a sequence of input bytes by checking a flag in a table and decrementing the value if the flag is set, then stores the updated values back to the sequence.
- `decode_hex_character`: Converts a character from hexadecimal format into its numeric value and stores it back in the input buffer.
- `append_bounded_string`: Appends up to a limit of characters from a source string to the end of a destination string, writes a terminating zero, and returns the destination.
- `compare_c_strings`: Compares two null-terminated strings byte by byte.
- `convert_decimal_to_ascii_string`: Repeatedly divides the long value by ten, stores each remainder plus character zero on the stack, then reverses the digits into the destination buffer and null-terminates it.
- `convert_number_to_ascii`: Converts an integer into ASCII decimal digits using a temporary stack buffer and copies them in reverse order to a provided buffer.
- `format_hex_string`: Converts a byte value into its hexadecimal string representation using a lookup table.
- `parse_signed_decimal`: Parses a signed decimal integer from a string, stores the result in a memory location pointed to by a parameter, and returns the number of characters processed.
- `insert_collision_node`: Inserts a collision node into a linked list, updating node pointers and adjusting a global counter based on the input size.
- `frag_movem_movea_move_jsr_addq_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to a3, then copies the memory at an offset from a7 to d7, then copies d7 to the stack, then copies a3 to the stack, then calls another routine, then adds 8 to a7, then restores saved registers from the stack, then returns.
- `process_file_data`: Reads file data using a handle, validates table access with an index, and returns either the table entry pointer or an error code.
- `manage_file_operations`: Handles file opening, locking, and deletion operations with various seek modes and bit manipulation logic.
- `copy_memory_block`: Copies a block of bytes from source to destination.
- `seek_and_read_file`: Seeks to a file position using a handle, reads data from the file, and returns either the read result or an error code.
- `allocate_memory_block_2`: Allocates a memory block of specified size by managing a linked list of free blocks, updating pointers and a global counter, and may call another routine to obtain a new block when no suitable free block is found.
- `frag_move_jsr_addq_rts`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a7 to d7, then copies d7 to the stack, then calls another routine, then adds 4 to a7, then copies the top of the stack to d7, then returns.
- `read_bytes_until_eof_into_buffer`: Copies up to a requested count of bytes from a stream buffer into the destination pointer, refilling via the stream read routine and stopping early on end-of-file, returning the number of bytes stored.
- `initialize_structure`: Initializes a data structure by checking for an existing entry in a linked list, allocating memory if needed, clearing the allocated memory block, and then calling another routine with the initialized structure.
- `handle_file_access_and_flags`: Handles file access operations by analyzing command strings, testing node flags, and updating structure fields including pointers and bitmasks based on character analysis.
- `check_node_flags_and_run_children`: Saves d6-d7/a2-a3, reads a node pointer from the stack, tests bit 1 of its flags at offset 27, optionally calls a routine with the node and minus one, then calls two routines on its fields and returns zero or minus one.
- `process_active_entries`: Processes entries in a table by testing specific bit flags, calculating a difference between two values, and calling a library routine with the calculated difference and other parameters when conditions are met.
- `write_file_data`: Writes data to a file handle using the Amiga DOS library and handles error conditions by setting an error code in a global variable.
- `seek_file_position`: Moves the file position indicator to a specified location within a file, with special handling for different seek modes and updates a global status flag upon failure.
- `read_file_data`: Reads data from a file handle using the Amiga DOS library and manages error states by updating a global error code when the operation fails.
- `open_file_handle`: Opens a file with specified access mode and returns a file handle, setting an error code in a global variable if the operation fails.
- `delete_std_io`: Sets specific fields in a structure to fixed values and then frees the memory allocated for that structure.
- `cleanup_display_context`: Conditionally invokes a callback when a structure field is nonzero, then writes reset values at two fixed offsets and calls cleanup callbacks from the structure and a global table.
- `lock_or_open_file`: Attempts to lock a file for exclusive access, and if that fails, opens it with read-only permissions, returning a file handle or -1 on failure.
- `delete_and_open_file`: Tries to lock and unlock a file before deleting it, then opens the file for reading, returning a file handle or -1 if opening fails.
- `close_file_handle`: Checks if a file handle is valid and closes it using the Amiga OS library function dos.Close.
- `initialize_user_interface`: Initializes the intuition library if not already done, copies data from a global buffer to a local structure, sets up a string in a global variable, and displays a user interface dialog box with multiple parameters.
- `compute_fixed_point_product`: The routine takes two 32-bit fixed-point values from registers and returns their product as a 32-bit fixed-point value.
- `divide_fixed_point_numbers`: Performs division of two 32-bit numbers using a normalized fixed-point method, handling negative inputs and returning the quotient with proper sign adjustment.
- `normalize_fixed_point_divide`: The routine divides a 32-bit dividend in d0 by a 32-bit divisor in d1 using a normalized fixed-point method.
- `validate_data_size`: Loads a byte value from a specific memory location, compares it against a constant, and stores the larger of the two values in another memory location if the first is greater than or equal to the constant.
- `copy_and_write_string`: Copies bytes from one memory location to another until a counter reaches zero, then clears a byte in a global structure.
- `open_intuition_library`: Opens the intuition.library using the exec.OpenLibrary system call and initializes a global variable with the library pointer.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `allocate_and_set_node`: Allocates a memory block through the system routine and, when it succeeds, stores a type value of five, clears one byte and records the argument in the node.
- `initialize_and_link_object`: Allocates a structure and populates its fields with provided arguments, a value from a function call, and a system-derived value, then initializes linked list pointers.
- `validate_and_clear_flag`: Validates a pointer from a table, checks a bit flag at an offset, and clears the pointer if the bit is not set.
- `validate_and_access_table`: Validates an index against table bounds, performs bit shifts to calculate memory offsets, and returns a pointer to the table entry if valid.
- `check_system_signal`: Sets a system signal flag, checks if specific bits are set in the returned value, and if so, calls another routine with a parameter before returning the signal result.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `display_user_interface`: Calls the intuition library's AutoRequest function with multiple parameters to display a user interface dialog box and returns the result.
- `process_table_entries`: Iterates through entries in a table, tests flags at each entry, and calls another routine with data from the table if certain conditions are met.
- `free_memory_blocks`: Frees all memory blocks in a linked list starting from a global variable and clears the list head and tail pointers.
- `allocate_memory_block`: Allocates a memory block of specified size using a system call, initializes its header fields, and inserts it into a linked list structure.
- `frag_movem_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a4 to a6, then copies the memory at an offset from a7 to a0, then copies several registers to or from memory, then copies the memory at an offset from a7 to a1, then copies several registers to or from memory, then calls another routine, then restores saved registers from the stack, then returns.
- `initialize_game_resources`: Initializes game resources including memory allocation, library handling, and hardware setup.
- `frag_jmp_2`: Short code fragment that jumps to another point in the code (2 times in a row).
- `frag_jmp_3`: Short code fragment that jumps to another point in the code.
- `frag_jmp_4`: Short code fragment that jumps to another point in the code.
- `frag_jmp_5`: Short code fragment that jumps to another point in the code.
- `frag_jmp_6`: Short code fragment that jumps to another point in the code.
- `frag_jmp_7`: Short code fragment that jumps to another point in the code.
- `frag_jmp_8`: Short code fragment that jumps to another point in the code.
- `frag_jmp_9`: Short code fragment that jumps to another point in the code.
- `frag_jmp_10`: Short code fragment that jumps to another point in the code.
- `frag_jmp_11`: Short code fragment that jumps to another point in the code.
- `frag_jmp_12`: Short code fragment that jumps to another point in the code.
- `frag_jmp_13`: Short code fragment that jumps to another point in the code.
- `frag_jmp_14`: Short code fragment that jumps to another point in the code.
- `frag_jmp_15`: Short code fragment that jumps to another point in the code.
- `frag_jmp_16`: Short code fragment that jumps to another point in the code.
- `frag_jmp_17`: Short code fragment that jumps to another point in the code.
- `frag_jmp_18`: Short code fragment that jumps to another point in the code.
- `frag_jmp_19`: Short code fragment that jumps to another point in the code.
- `frag_jmp_20`: Short code fragment that jumps to another point in the code.
- `frag_jmp_21`: Short code fragment that jumps to another point in the code.
- `frag_jmp_22`: Short code fragment that jumps to another point in the code.
- `frag_jmp_23`: Short code fragment that jumps to another point in the code.
- `frag_jmp_24`: Short code fragment that jumps to another point in the code.
- `frag_jmp_25`: Short code fragment that jumps to another point in the code.
- `frag_jmp_26`: Short code fragment that jumps to another point in the code.
- `frag_jmp_27`: Short code fragment that jumps to another point in the code.
- `frag_jmp_28`: Short code fragment that jumps to another point in the code.
- `frag_jmp_29`: Short code fragment that jumps to another point in the code.
- `frag_jmp_30`: Short code fragment that jumps to another point in the code.
- `frag_jmp_31`: Short code fragment that jumps to another point in the code.
- `frag_jmp_32`: Short code fragment that jumps to another point in the code.
- `frag_jmp_33`: Short code fragment that jumps to another point in the code.
- `frag_jmp_34`: Short code fragment that jumps to another point in the code.
- `frag_jmp_35`: Short code fragment that jumps to another point in the code.
- `frag_jmp_36`: Short code fragment that jumps to another point in the code.
- `frag_jmp_37`: Short code fragment that jumps to another point in the code.
- `frag_jmp_38`: Short code fragment that jumps to another point in the code.
- `frag_jmp_39`: Short code fragment that jumps to another point in the code.
- `frag_jmp_40`: Short code fragment that jumps to another point in the code.
- `frag_jmp_41`: Short code fragment that jumps to another point in the code.
- `frag_jmp_42`: Short code fragment that jumps to another point in the code.
- `frag_jmp_43`: Short code fragment that jumps to another point in the code.
- `frag_jmp_44`: Short code fragment that jumps to another point in the code.
- `frag_jmp_45`: Short code fragment that jumps to another point in the code.
- `frag_jmp_46`: Short code fragment that jumps to another point in the code.
- `frag_jmp_47`: Short code fragment that jumps to another point in the code.
- `frag_jmp_48`: Short code fragment that jumps to another point in the code.
- `initialize_graphics_system_3`: Initializes graphics system variables by copying values from one memory location to another, sets up hardware registers with specific floating-point constants, and calls several Amiga OS library functions to configure display and input handling.
- `update_render_state`: Copies data from global memory locations to local variables, performs calculations using a lookup table, and calls Amiga OS library functions to update graphics rendering state and handle input events.
- `initialize_graphics`: Sets up graphics system by preparing parameter lists on the stack, calling library functions with specific parameters, and executing multiple routine calls including a data processing routine.
- `update_car_position_3`: Processes input state by reading from a table, updating values based on flags, and storing results back to memory locations.
- `update_car_position_4`: Updates car position coordinates based on input state and performs rendering calculations, storing intermediate results in memory locations.
- `process_game_data_2`: Iterates through nested loops updating counters and performing memory operations including byte reads, shifts, and calculations based on loop indices.
- `process_device_parameters`: Prepares and passes device-related parameters to another routine using stack manipulation and multiple move operations before calling a handler.
- `sort_and_copy_data`: Sorts data elements using a nested loop algorithm and copies byte values between memory locations based on comparison results.
- `process_input_and_update`: Processes input state by reading from a table, updating values based on flags, and storing results back to memory locations.
- `frag_jmp_49`: Short code fragment that jumps to another point in the code.
- `frag_jmp_50`: Short code fragment that jumps to another point in the code.
- `frag_jmp_51`: Short code fragment that jumps to another point in the code.
- `frag_jmp_52`: Short code fragment that jumps to another point in the code.
- `frag_jmp_53`: Short code fragment that jumps to another point in the code.
- `frag_jmp_54`: Short code fragment that jumps to another point in the code.
- `frag_jmp_55`: Short code fragment that jumps to another point in the code.
- `frag_jmp_56`: Short code fragment that jumps to another point in the code.
- `frag_jmp_57`: Short code fragment that jumps to another point in the code.
- `frag_jmp_58`: Short code fragment that jumps to another point in the code.
- `frag_jmp_59`: Short code fragment that jumps to another point in the code.
- `frag_jmp_60`: Short code fragment that jumps to another point in the code.
- `frag_jmp_61`: Short code fragment that jumps to another point in the code.
- `frag_jmp_62`: Short code fragment that jumps to another point in the code.
- `frag_jmp_63`: Short code fragment that jumps to another point in the code.
- `frag_jmp_64`: Short code fragment that jumps to another point in the code.
- `update_car_input`: Processes input events and updates car movement parameters based on input state.
- `process_game_objects`: Iterates through multiple object tables, performs library calls on entries, and handles memory management for game resources.
- `process_input_event_2`: Reads input state from a table, checks flags, and calls another routine with data from a lookup table before updating a global variable and setting a flag in a second table.
- `handle_input_event`: Checks if a specific flag in a table is set for a given input index, and if so, calls another routine with a value from a data table before clearing the flag.
- `frag_jmp_65`: Short code fragment that jumps to another point in the code.
- `frag_jmp_66`: Short code fragment that jumps to another point in the code.
- `frag_jmp_67`: Short code fragment that jumps to another point in the code.
- `frag_jmp_68`: Short code fragment that jumps to another point in the code.
- `frag_jmp_69`: Short code fragment that jumps to another point in the code.
- `frag_jmp_70`: Short code fragment that jumps to another point in the code.
- `jump_to__close`: Jump stub: passes control straight on to _Close.
- `frag_jmp_71`: Short code fragment that jumps to another point in the code.
- `frag_jmp_72`: Short code fragment that jumps to another point in the code.
- `frag_jmp_73`: Short code fragment that jumps to another point in the code.
- `frag_jmp_74`: Short code fragment that jumps to another point in the code.
- `frag_jmp_75`: Short code fragment that jumps to another point in the code.
- `frag_jmp_76`: Short code fragment that jumps to another point in the code.
- `frag_jmp_77`: Short code fragment that jumps to another point in the code.
- `frag_jmp_78`: Short code fragment that jumps to another point in the code.
- `frag_jmp_79`: Short code fragment that jumps to another point in the code.
- `frag_jmp_80`: Short code fragment that jumps to another point in the code.
- `process_data_with_stack_check`: Performs stack pointer validation and executes a series of operations on data elements, returning a pointer to processed data or error codes based on conditions.
- `initialize_car_data`: Sets up car-related data structure fields with zero values and processes associated data, returning a pointer to the initialized structure or an error code.
- `copy_object_attributes`: Copies attributes from one object structure to another, performs calculations on position values, and sets flags based on comparison results.
- `update_position_values`: Updates position-related fields in an object structure by adding a delta value to existing coordinates and storing the new value.
- `adjust_object_coordinates`: Adjusts object coordinate values by adding a delta parameter, performs bounds checking, and returns error codes for invalid conditions.
- `process_object_data`: Processes object data by checking bounds, updating coordinates, and handling different object types based on their identifiers.
- `compute_fixed_point_product_2`: The routine takes two 32-bit fixed-point values from registers and returns their product as a 32-bit fixed-point value.
- `update_position`: Updates position values in a structure based on input parameters and performs boundary checks, returning different error codes based on comparison results.
- `frag_link_cmpa_bcs_unlk_rts`: Short code fragment that creates a stack frame in a5, then compares a7 with the memory at an offset from a4, then branches if the carry flag is set, then removes the stack frame held in a5, then returns.
- `process_file_header`: Validates file headers by comparing data against specific constants, calls different routines based on header type, and returns a value indicating success or failure of processing.
- `divide_fixed_point_numbers_2`: Performs division of two 32-bit numbers using a normalized fixed-point method, handling negative inputs and returning the quotient with proper sign.
- `frag_cmpi_bne_moveq_bra`: Short code fragment that compares the memory at an offset from a3 with an address, then branches if the last result was not zero, then loads 0 into d6, then jumps to another point in the code.
- `validate_object_identifier`: Stores a pointer in memory, calls another routine with the stored pointer, compares the returned value against a constant, and jumps to an address based on the comparison result.
- `validate_object_properties`: Checks if a specific value matches a constant and performs conditional operations based on a counter, then returns the counter value.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `frag_cmpa_bcs_move_movea_clr_bsr_addq_r`: Short code fragment that compares a7 with the memory at an offset from a4, then branches if the carry flag is set, then copies a3 to the stack, then copies the memory at an offset from a7 to a3, then clears the stack, then copies a3 to the stack, then calls another routine, then adds 8 to a7, then copies the top of the stack to a3, then returns.
- `process_property_data`: Calls another routine to retrieve data, compares the result against a specific constant, and if they match, stores a negative value in memory at a specific offset before returning.
- `jump_table_lookup`: Calls another routine to retrieve data, performs a loop that decrements a counter until it becomes negative, compares the retrieved data against values in a table, and jumps to an address based on the comparison result.
- `frag_move_movem_rts`: Short code fragment that copies d7 to d0, then copies d0 to the memory at an offset from a3, then restores saved registers from the stack, then returns.
- `validate_object_type`: Checks if a value matches entries in a lookup table and jumps to corresponding addresses, otherwise returns immediately.
- `frag_move_movem_rts_jmp`: Short code fragment that copies d7 to d0, then restores saved registers from the stack, then returns, then jumps to another point in the code.
- `jump_to__seek`: Jump stub: passes control straight on to _Seek.
- `jump_to__read`: Jump stub: passes control straight on to _Read.
- `initialize_graphics_system_2`: Initializes various graphics system components including raster ports, view ports, color maps, and display parameters.
- `initialize_graphics_system`: Initializes various graphics system components including raster ports, view ports, color maps, and display parameters.
- `jump_to__initrastport`: Jump stub: passes control straight on to _InitRastPort.
- `jump_to__initbitmap`: Jump stub: passes control straight on to _InitBitMap.
- `jump_to__bltclear`: Jump stub: passes control straight on to _BltClear.
- `frag_jmp_81`: Short code fragment that jumps to another point in the code.
- `frag_jmp_82`: Short code fragment that jumps to another point in the code.
- `jump_to__makevport`: Jump stub: passes control straight on to _MakeVPort.
- `frag_jmp_83`: Short code fragment that jumps to another point in the code.
- `jump_to__allocraster`: Jump stub: passes control straight on to _AllocRaster.
- `jump_to__mrgcop`: Jump stub: passes control straight on to _MrgCop.
- `frag_jmp_84`: Short code fragment that jumps to another point in the code.
- `jump_to__initvport`: Jump stub: passes control straight on to _InitVPort.
- `jump_to__getcolormap`: Jump stub: passes control straight on to _GetColorMap.
- `jump_to__initview`: Jump stub: passes control straight on to _InitView.
- `initialize_display_data`: Initializes display data by setting up pointers and processing 128 iterations of data through multiple subroutine calls, then returns after updating counters.
- `setup_rendering_context`: Sets up rendering context by initializing various memory locations with zero values, configuring window parameters, and calling several graphics-related subroutines before returning a pointer value.
- `configure_graphics_buffer`: Configures graphics buffer settings by initializing multiple memory locations to zero, setting window parameters, and calling graphics library functions to prepare for rendering operations.
- `prepare_rendering_pipeline`: Prepares the rendering pipeline by initializing memory locations to zero, configuring window parameters, and calling graphics library functions to set up rendering context before returning a pointer value.
- `update_car_positions`: Updates car position values in global variables based on calculations involving multiple parameters, with conditional checks and clamping of results to specific ranges.
- `populate_display_table`: Fills a display table with data from multiple sources through a loop that processes 128 iterations.
- `frag_jmp_85`: Short code fragment that jumps to another point in the code.
- `frag_jmp_86`: Short code fragment that jumps to another point in the code.
- `frag_jmp_87`: Short code fragment that jumps to another point in the code.
- `frag_jmp_88`: Short code fragment that jumps to another point in the code.
- `frag_jmp_89`: Short code fragment that jumps to another point in the code.
- `frag_jmp_90`: Short code fragment that jumps to another point in the code.
- `frag_jmp_91`: Short code fragment that jumps to another point in the code.
- `frag_jmp_92`: Short code fragment that jumps to another point in the code.
- `frag_jmp_93`: Short code fragment that jumps to another point in the code.
- `frag_jmp_94`: Short code fragment that jumps to another point in the code.
- `frag_jmp_95`: Short code fragment that jumps to another point in the code.
- `frag_jmp_96`: Short code fragment that jumps to another point in the code.
- `frag_jmp_97`: Short code fragment that jumps to another point in the code.
- `frag_jmp_98`: Short code fragment that jumps to another point in the code.
- `frag_jmp_99`: Short code fragment that jumps to another point in the code.
- `frag_jmp_100`: Short code fragment that jumps to another point in the code.
- `frag_jmp_101`: Short code fragment that jumps to another point in the code.
- `frag_jmp_102`: Short code fragment that jumps to another point in the code.
- `update_car_state_2_2`: Updates car state by processing movement parameters including position, speed, and collision detection, storing processed data in memory and returning a pointer to the result.
- `update_car_state_2`: Processes car movement parameters including position, speed, and collision detection.
- `frag_jmp_103`: Short code fragment that jumps to another point in the code.
- `frag_jmp_104`: Short code fragment that jumps to another point in the code.
- `frag_jmp_105`: Short code fragment that jumps to another point in the code.
- `frag_jmp_106`: Short code fragment that jumps to another point in the code.
- `process_game_loop_step`: Processes a single step of the main game loop by calling multiple subroutines with specific parameters.
- `process_game_loop_step_b`: Processes a second step of the main game loop by calling multiple subroutines with specific parameters.
- `process_game_loop_3`: Processes game loop operations by checking flags, calling other routines with specific parameters, and updating state variables until certain conditions are met.
- `frag_jmp_107`: Short code fragment that jumps to another point in the code.
- `frag_jmp_108`: Short code fragment that jumps to another point in the code.
- `frag_jmp_109`: Short code fragment that jumps to another point in the code.
- `frag_jmp_110`: Short code fragment that jumps to another point in the code.
- `frag_jmp_111`: Short code fragment that jumps to another point in the code.
- `setup_and_dispatch_2`: Sets up function pointers in a structure, initializes two bytes in the structure to zero, stores several values from the stack into global variables, and returns a value based on comparison operations.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `update_sprite_data`: Reads a value from another routine and stores it in a structure at offset 20 of the register a2, then returns the value that was stored.
- `setup_and_dispatch`: Sets up function pointers in a structure, initializes two bytes in the structure to zero, stores several values from the stack into global variables, and calls another routine with parameters from the stack.
- `frag_jmp_112`: Short code fragment that jumps to another point in the code.
- `frag_jmp_113`: Short code fragment that jumps to another point in the code.
- `frag_jmp_114`: Short code fragment that jumps to another point in the code.
- `frag_jmp_115`: Short code fragment that jumps to another point in the code.
- `jump_to__initbitmap_2`: Jump stub: passes control straight on to _InitBitMap.
- `frag_jmp_116`: Short code fragment that jumps to another point in the code.
- `frag_jmp_117`: Short code fragment that jumps to another point in the code.
- `frag_jmp_118`: Short code fragment that jumps to another point in the code.
- `frag_jmp_119`: Short code fragment that jumps to another point in the code.
- `frag_jmp_120`: Short code fragment that jumps to another point in the code.
- `frag_jmp_121`: Short code fragment that jumps to another point in the code.
- `setup_device_dispatch`: Initializes device structure parameters, performs conditional jumps based on a counter value, and sets up memory allocation for device resources.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_move`: Short code fragment that jumps to another point in the code, then copies 1 to the memory at an offset from a4, then jumps to another point in the code, then copies 2 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies 4 to the memory at an offset from a4, then jumps to another point in the code.
- `allocate_device_resources`: Allocates memory for device structures, initializes device parameters, and sets up buffer pointers while handling allocation failures.
- `initialize_io_operation`: Sets up I/O operation parameters including device structure initialization, memory allocation, and buffer coordinate updates.
- `cleanup_io_operation`: Performs cleanup operations on I/O structures by calling multiple routines to free resources and close devices based on condition flags.
- `update_buffer_coordinates`: Updates buffer coordinate values by clamping input to maximum allowed value, then performs boundary checks and updates related data structures accordingly.
- `adjust_buffer_values`: Adjusts buffer values by subtracting a fixed amount from source and adding it to destination, then clears the source buffer when conditions are met.
- `frag_jmp_122`: Short code fragment that jumps to another point in the code (2 times in a row).
- `jump_to__freemem`: Jump stub: passes control straight on to _FreeMem.
- `jump_to__closedevice`: Jump stub: passes control straight on to _CloseDevice.
- `frag_jmp_123`: Short code fragment that jumps to another point in the code.
- `jump_to__opendevice`: Jump stub: passes control straight on to _OpenDevice.
- `jump_to__checkio`: Jump stub: passes control straight on to _CheckIO.
- `jump_to__beginio`: Jump stub: passes control straight on to _BeginIO.
- `jump_to__abortio`: Jump stub: passes control straight on to _AbortIO.
- `jump_to__allocmem`: Jump stub: passes control straight on to _AllocMem.
- `handle_io_request`: Processes an I/O request by setting up command values, calling handler routines, and managing stack space for multiple operations.
- `setup_io_request`: Initializes an I/O request structure with specific command and data values, then calls multiple handler routines to process the request.
- `initialize_io_block`: Sets up an I/O block with command code and data length, stores a pointer to a local buffer, and initializes several word values in the structure.
- `initialize_device_structure`: Sets up device parameters including command codes, buffer pointers, and various word values in a structure while handling different conditional branches.
- `process_input_event`: Handles input events by calling a message processing routine, then updates various game state variables based on input data and performs conditional operations.
- `frag_jmp_124`: Short code fragment that jumps to another point in the code.
- `frag_jmp_125`: Short code fragment that jumps to another point in the code (2 times in a row).
- `jump_to__doio`: Jump stub: passes control straight on to _DoIO.
- `jump_to__waitport`: Jump stub: passes control straight on to _WaitPort.
- `jump_to__getmsg`: Jump stub: passes control straight on to _GetMsg.
- `jump_to__closedevice_2`: Jump stub: passes control straight on to _CloseDevice.
- `frag_jmp_126`: Short code fragment that jumps to another point in the code.
- `jump_to__opendevice_2`: Jump stub: passes control straight on to _OpenDevice.
- `frag_jmp_127`: Short code fragment that jumps to another point in the code.
- `frag_jmp_128`: Short code fragment that jumps to another point in the code.
- `jump_to__sendio`: Jump stub: passes control straight on to _SendIO.
- `frag_jmp_129`: Short code fragment that jumps to another point in the code.
- `frag_jmp_130`: Short code fragment that jumps to another point in the code.
- `update_car_states`: Processes up to five car state entries, clearing flags, updating positions, and managing collision detection based on input data.
- `jump_to__freemem_2`: Jump stub: passes control straight on to _FreeMem.
- `frag_jmp_131`: Short code fragment that jumps to another point in the code.
- `frag_jmp_132`: Short code fragment that jumps to another point in the code.
- `frag_jmp_133`: Short code fragment that jumps to another point in the code.
- `jump_to__allocmem_2`: Jump stub: passes control straight on to _AllocMem.
- `initialize_display`: Initializes display components by calling setup routines and handling initialization errors, returning different values based on the success or failure of initialization steps.
- `handle_input_sequence`: Checks if a stack pointer is within bounds, processes input bytes by modifying their values based on a flag in a table, and returns a pointer to the processed sequence.
- `jump_to__initrastport_2`: Jump stub: passes control straight on to _InitRastPort.
- `jump_to__open`: Jump stub: passes control straight on to _Open.
- `jump_to__close_2`: Jump stub: passes control straight on to _Close.
- `frag_jmp_134`: Short code fragment that jumps to another point in the code.
- `frag_jmp_135`: Short code fragment that jumps to another point in the code.
- `frag_jmp_136`: Short code fragment that jumps to another point in the code.
- `initialize_and_setup`: Initializes game state variables and sets up data structures by calling various system routines with specific parameters.
- `process_input_sequence_3`: Processes a sequence of input bytes by checking a flag in a table and decrementing the value if the flag is set, then stores the updated value.
- `jump_to__open_2`: Jump stub: passes control straight on to _Open.
- `jump_to__close_3`: Jump stub: passes control straight on to _Close.
- `jump_to__seek_2`: Jump stub: passes control straight on to _Seek.
- `jump_to__write`: Jump stub: passes control straight on to _Write.
- `frag_jmp_137`: Short code fragment that jumps to another point in the code.
- `jump_to__read_2`: Jump stub: passes control straight on to _Read.
- `frag_jmp_138`: Short code fragment that jumps to another point in the code.
- `open_and_read_file`: Opens a file using a table lookup, reads data into a buffer, and validates the read operation.
- `jump_to__open_3`: Jump stub: passes control straight on to _Open.
- `jump_to__close_4`: Jump stub: passes control straight on to _Close.
- `jump_to__read_3`: Jump stub: passes control straight on to _Read.
- `allocate_and_setup`: Allocates memory and sets up data structures by calling allocation routines, storing values in allocated memory, and returning a pointer to the allocated block.
- `frag_cmpa_bcs_move_bsr_addq_rts`: Short code fragment that compares a7 with the memory at an offset from a4, then branches if the carry flag is set, then copies d7 to the stack, then copies the memory at an offset from a7 to d7, then copies 65539 to the stack, then copies d7 to the stack, then calls another routine, then adds 8 to a7, then copies the top of the stack to d7, then returns.
- `frag_cmpa_bcs_move_pea_bsr_addq_rts`: Short code fragment that compares a7 with the memory at an offset from a4, then branches if the carry flag is set, then copies d7 to the stack, then copies the memory at an offset from a7 to d7, then pushes the address of a fixed memory address onto the stack, then copies d7 to the stack, then calls another routine, then adds 8 to a7, then copies the top of the stack to d7, then returns.
- `frag_cmpa_bcs_move_bsr_addq_rts_2`: Short code fragment that compares a7 with the memory at an offset from a4, then branches if the carry flag is set, then copies d7 to the stack, then copies the memory at an offset from a7 to d7, then copies 65537 to the stack, then copies d7 to the stack, then calls another routine, then adds 8 to a7, then copies the top of the stack to d7, then returns.
- `frag_cmpa_bcs_move_pea_bsr_addq_rts_2`: Short code fragment that compares a7 with the memory at an offset from a4, then branches if the carry flag is set, then copies d7 to the stack, then copies the memory at an offset from a7 to d7, then pushes the address of a fixed memory address onto the stack, then copies d7 to the stack, then calls another routine, then adds 8 to a7, then copies the top of the stack to d7, then returns.
- `process_input_sequence`: Checks a flag in a table for each input byte in a sequence, decrements the value if the flag is set, and stores the updated value.
- `jump_to__freemem_3`: Jump stub: passes control straight on to _FreeMem.
- `jump_to__allocmem_3`: Jump stub: passes control straight on to _AllocMem.
- `handle_input_sequence_2`: Handles input sequences by processing parameters and calling other routines based on conditions, returning different values depending on the execution path.
- `frag_jmp_139`: Short code fragment that jumps to another point in the code.
- `frag_jmp_140`: Short code fragment that jumps to another point in the code.
- `frag_jmp_141`: Short code fragment that jumps to another point in the code.
- `frag_jmp_142`: Short code fragment that jumps to another point in the code.
- `frag_jmp_143`: Short code fragment that jumps to another point in the code.
- `frag_jmp_144`: Short code fragment that jumps to another point in the code.
- `validate_input_data`: Validates input data by checking conditions and calling other routines to process or validate input parameters, returning a pointer based on validation results.
- `frag_jmp_145`: Short code fragment that jumps to another point in the code.
- `frag_jmp_146`: Short code fragment that jumps to another point in the code.
- `frag_jmp_147`: Short code fragment that jumps to another point in the code.
- `frag_jmp_148`: Short code fragment that jumps to another point in the code.
- `frag_jmp_149`: Short code fragment that jumps to another point in the code.
- `_Open`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `_Close`: Library stub: loads a library base from a global variable and calls the library function at offset minus 36 of that base, returning its result to the caller.
- `_Read`: Library stub: loads a library base from a global variable and calls the library function at offset minus 42 of that base, returning its result to the caller.
- `_Write`: Library stub: loads a library base from a global variable and calls the library function at offset minus 48 of that base, returning its result to the caller.
- `_Seek`: Library stub: loads a library base from a global variable and calls the library function at offset minus 66 of that base, returning its result to the caller.
- `_InitRastPort`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `_InitVPort`: Library stub: loads a library base from a global variable and calls the library function at offset minus 204 of that base, returning its result to the caller.
- `_MrgCop`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `_MakeVPort`: Library stub: loads a library base from a global variable and calls the library function at offset minus 216 of that base, returning its result to the caller.
- `_BltClear`: Library stub: loads a library base from a global variable and calls the library function at offset minus 300 of that base, returning its result to the caller.
- `_InitView`: Library stub: loads a library base from a global variable and calls the library function at offset minus 360 of that base, returning its result to the caller.
- `_InitBitMap`: Library stub: loads a library base from a global variable and calls the library function at offset minus 390 of that base, returning its result to the caller.
- `_AllocRaster`: Library stub: loads a library base from a global variable and calls the library function at offset minus 492 of that base, returning its result to the caller.
- `_GetColorMap`: Library stub: loads a library base from a global variable and calls the library function at offset minus 570 of that base, returning its result to the caller.
- `decode_compressed_data`: Processes compressed data by reading commands from a source buffer and either copying bytes or repeating previous bytes, updating pointers in global variables.
- `_AllocMem`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `_FreeMem`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `_GetMsg`: Library stub: loads a library base from a global variable and calls the library function at offset minus 372 of that base, returning its result to the caller.
- `_WaitPort`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.
- `_OpenDevice`: Library stub: loads a library base from a global variable and calls the library function at offset minus 444 of that base, returning its result to the caller.
- `_CloseDevice`: Library stub: loads a library base from a global variable and calls the library function at offset minus 450 of that base, returning its result to the caller.
- `_DoIO`: Library stub: loads a library base from a global variable and calls the library function at offset minus 456 of that base, returning its result to the caller.
- `_SendIO`: Library stub: loads a library base from a global variable and calls the library function at offset minus 462 of that base, returning its result to the caller.
- `_CheckIO`: Library stub: loads a library base from a global variable and calls the library function at offset minus 468 of that base, returning its result to the caller.
- `_AbortIO`: Library stub: loads a library base from a global variable and calls the library function at offset minus 480 of that base, returning its result to the caller.
- `update_position_data`: Processes input sequence data by checking a flag in a table and decrementing the value if the flag is set, then stores the updated value.
- `decrement_counter_loop`: Decrements a counter variable and performs conditional updates based on the counter's value.
- `initialize_render_loop`: Initializes rendering data by setting up position variables and calling graphics routines.
- `process_input_sequence_2`: Processes a sequence of input bytes by checking a flag in a table and decrementing the value if the flag is set, then stores the updated value.
- `_BeginIO`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `frag_link_cmpa_bcs_moveq_unlk_rts_jmp`: Short code fragment that creates a stack frame in a5, then compares a7 with the memory at an offset from a4, then branches if the carry flag is set, then loads 0 into d0, then removes the stack frame held in a5, then returns, then jumps to another point in the code.

### Car v2.0 (1989)(A. Bjerin)[cr VF].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
