# Game 2280 (star wars (1988)(system breaker)(pd)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02280). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901648 top-level bytes in 48 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 17 of 17 units identical (bytes and relocations), 18 raw-word lines |
| Functions named and described | pass, 811 of 811 named (0 author symbols), 811 of 811 described (156 by rule, 351 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1898 of 1898 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 22557 of 22559 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 645262 |
| code | 81020 |
| data | 140895 |
| padding | 9895 |
| unused | 24576 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| run | 2 | 687 | 14 |
| type | 2 | 188 | 2 |
| ls | 1 | 491 | 15 |
| List | 2 | 286 | 18 |
| play3 | 3 | 1965 | 106 |
| WB2 | 3 | 22 | 1 |
| cs | 1 | 380 | 16 |
| Star Wars (1988)(System Breaker)(PD).adf:TSB | 1 | 124 | 7 |
| Port-Handler | 1 | 306 | 1 |
| Disk-Validator | 1 | 386 | 1 |
| Ram-Handler | 2 | 1674 | 94 |
| Star Wars (1988)(System Breaker)(PD).adf:    | 1 | 640 | 34 |
| Star Wars (1988)(System Breaker)(PD).adf:starwars | 3 | 17150 | 408 |
| Star Wars (1988)(System Breaker)(PD).adf:cat | 10 | 238 | 3 |
| Star Wars (1988)(System Breaker)(PD).adf:bootblock | 1 | 175 | 9 |
| logged disk load from Star Wars (1988)(System Breaker)(PD).adf boot-block load | 1 | 161 | 11 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 76 | 71 |

## Cases handled

- star wars (1988)(system breaker)(pd)/Star Wars (1988)(System Breaker)(PD).adf: file s/startup-sequence (header 62 bytes, blocks hold 69): its blocks are judged as raw blocks outside the filesystem
- extended reference run ignored: it does not re-execute 29 of the 34 PCs the canonical run logged (393237 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 16 64 KB pages each with >= 29491 distinct PCs executed, 393177 of its 393237 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- star wars (1988)(system breaker)(pd)/Star Wars (1988)(System Breaker)(PD).adf: the boot block reads 11264 bytes from disk offset 0 to an address (found statically); recovered as a unit
- prefix run f150 ignored: it logged 393232 PCs the canonical run never executed (not a prefix of it)
- prefix run f75 ignored: it logged 393232 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address: 27 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 displacement
- star wars (1988)(system breaker)(pd)/Star Wars (1988)(System Breaker)(PD).adf: 1 logged loads cover 6656 bytes of the image
- star wars (1988)(system breaker)(pd)/Star Wars (1988)(System Breaker)(PD).adf: blocks 908-908 (bytes 464896-465408) outside the filesystem hold data, not code (opcode density 0.016, entropy 1.87)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `process_input_and_update_hardware` (   ): Reads the keyboard serial data register and modifies CIAA_PRA, CIAB_PRB, and a custom chip register. Kind: disk hardware/track check. Pass path: not determined.

## Functions


### run

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_sixteen_longs_and_call`: Copies 16 longwords from a fixed offset in the data area into a buffer passed in, then calls a routine through an address register.
- `initialize_object_structure`: Sets various fields in a structure, including bitwise flags, pointers, and integer values fetched from tables, and performs a loop to copy bytes from one memory location to another based on a count stored in the structure.
- `update_object_type_and_index`: Fetches a byte from a table using an index stored in a structure, stores it at offset 20 of that structure, and calculates a new index at offset 24.
- `update_object_attribute_from_table`: Calculates a size and index value for a structure in a1, then copies a byte from a table in a0 to a specific offset in a0 based on a shifted index value.
- `initialize_object_properties`: Sets specific byte and longword values in a structure pointed to by a0 using offsets derived from a1, then calls another routine.
- `calculate_offset_value`: Adds a long value from an offset of 80 of the structure in a1 to one, stores the result in d1, and branches to another location.
- `branch_on_bit_test`: Tests a longword at offset 44 of a structure in a1 and branches to another routine if the value is non-zero, otherwise it branches to a different location.
- `modify_bitmask_at_offset_52`: Checks if the value at offset 52 of the structure in a1 has bit 7 set; if not, it sets bit 7 and compares the result to the constant 133, then branches based on that comparison.
- `update_entity_attribute_and_state`: Copies a longword from offset 60 of a structure to offset 104 of the same structure, then calls another routine with parameters loaded from offsets 32, 52, and 132 of various structures.
- `reset_entity_state`: Updates an entry in a table using values from a structure in a1, calls two other routines, and clears several fields in a structure in a0 based on an index derived from a1.
- `update_game_state`: Calls several routines via a pointer in a6, updates values at offsets 124 and 128 of a structure in a1, and conditionally clears a longword at an offset calculated from a value in a1 and a pointer in a1.
- `update_entity_flags`: Modifies entity state flags by testing bits in memory locations, changing byte values at specific addresses, and performing conditional jumps based on register comparisons.
- `update_entity_data`: Processes entity data by loading various table entries based on an index, performs calculations on coordinates and values, updates multiple structure fields, and handles conditional branching based on comparison results.

### type

- `find_max_and_prepare_buffer_2`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_memory_block`: Copies sixteen words from a source address to a destination address.

### ls

- `open_dos_library_at_entry`: Program entry for the ls command.
- `write_nonempty_string_to_output`: When its nonzero argument is set, measures a null-terminated string and writes it through the DOS Write routine to the saved output handle, skipping empty strings.
- `lock_examine_and_read_path`: Locks a path with dos and examines it.
- `allocate_block_with_size_header`: Allocates a memory block through the exec AllocMem call and, when the allocation succeeds, stores the requested size plus four in its first longword.
- `free_block_if_allocated`: Releases a memory block through the exec FreeMem call when the block pointer is non-zero.
- `terminate_string_at_length`: When a field in the output record is set, stores the argument pointer and writes a zero byte at the end of a string of the given length, terminating it.
- `parse_next_argument_token`: Advances a global argument pointer past spaces, then extracts the next token, accepting quoted strings and stopping at a space or comma.
- `set_task_signal_flags`: Decoded from a gap in the file, so it may be data.
- `count_string_length`: Counts the characters before the zero byte of its string argument and returns the count.
- `execute_graphics_sequence`: Calculates two 16-bit values by adding d0 and d1 and subtracting one, then calls another routine twice using these values, calls a third routine, and finally calls the third routine again using a value derived from the first calculation.
- `call_graphics_twice`: Saves d0 and d2 to the stack, calls another routine with d0 in d2, increments both values, calls that same routine again, and restores the registers before returning.
- `call_graphics_with_d3`: Saves d3 to the stack, moves the value from d1 into d3, calls another routine, and restores d3 before returning.
- `execute_graphics_calls`: Calls a routine via a6 using coordinates from d0 and d1, then calls another routine via a6 using coordinates from d2 and d3.
- `manage_loadscreen_resources`: Performs several library calls via a6, manages a string via terminate_string_at_length, allocates a block of memory with a size header, calls run_loadscreen_command, and frees the allocated block before performing further library calls.
- `run_loadscreen_command`: Command routine for LOADSCREEN. It prints usage text when no file is given and a memory message on failure.

### List

- `find_max_and_build_table_2`: Program entry routine for the List command.
- `copy_multiple_words`: Copies a fixed number of words from a source pointer to a destination pointer.
- `undecodable_bytes_13`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `search_and_update_list`: Stores a value from a pointer into a structure, compares it against a value in a table, and if they match, performs a branch; otherwise, it increments a value in a global variable and updates a table entry.
- `store_and_jump_via_table`: Increments a value in a global variable, calculates an offset using a value from a4 and a1, stores a long from a1 into a table at that offset, and jumps to an address from a6.
- `modify_and_compare_data`: Changes a byte in d3, moves a longword from a descending pointer in a0 to d0, compares d1 with a value from a table, and branches based on the result.
- `fetch_byte_and_jump`: Increments a value in a global variable, calculates an offset using a4 and a1, fetches a byte from a table at that offset, stores it in a global variable, and jumps to an address from a6.
- `flip_bit_and_call_routine`: Flips a bit in a memory location via a6, compares a value in a4 to a constant, and calls a routine via a5 twice if the comparison matches, before jumping to an address from a6.
- `update_structure_and_call`: Modifies a byte at an offset from a0 using d3 and d7, moves two longwords from offsets of a4 into a structure in a1, and calls a routine via a pointer in a5.
- `set_mask_and_jump`: Stores a long of all ones into a global variable at an offset from a4 and jumps to an address from a6.
- `execute_indirect_calls_2`: Calls a routine at the address in a5 with d0 set to 32 and a4 offset by 276, then calls the same routine with d0 set to 20 and a4 offset by 176, before jumping to the address in a6.
- `update_pointer_and_check_value`: Stores a value from a1 into d1, calls a routine at a5 with d0 set to 32 and a4 offset by 224, writes d1 back to a1, and if a value at a4 offset -204 does not equal 41, writes -1 to a4 offset -192 before calling a5 again with d0 set to 32 and a4 offset by -54 and jumping to a6.
- `dispatch_by_type`: Compares a value from a structure in a1 against several constants, and based on the match, branches to different routines or performs specific data updates.
- `execute_indirect_calls_3`: Modifies a byte at a location pointed to by a5, calls a routine via a5, and then calls another routine via a5 if certain values at an offset from a4 match specific constants.
- `modify_memory_and_call`: Calculates an offset by shifting a longword from a4 and adding a pointer in a1, writes a byte from a4 to that offset in a0, updates the pointer in a1 with a value from a4, and calls a routine via a pointer in a5.
- `call_via_pointer`: Loads values from a4 and a1 into d2 and d1, sets d0 to 24, updates a pointer in a4, calls a routine via the address in a5, and branches.
- `undecodable_bytes_14`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `process_linked_list_data`: Loops through a linked list where each node's offset is calculated by adding a value from a global variable scaled by 4 to a pointer in a1, reads a byte from a table at that calculated address into d2, stores d2 at offset 8 of the node, writes a byte from offset 7 of the node back to the table at the calculated address, and updates the node pointer until the pointer is zero, then jumps to a6.

### play3

- `open_audio_device_at_entry`: Program entry for the play3 command.
- `open_audio_load_module`: Opens a message port and the audio device, reporting failures with the messages for an unopened file, the audio device, the port and memory.
- `play_sequence_until_finished`: Starts playback of a sequence.
- `send_buffer_to_audio_output`: Stores a buffer pointer in a global slot and calls a routine to write the buffer.
- `append_byte_to_audio_buffer`: Appends one byte to a 40-byte buffer.
- `flush_audio_buffer_contents`: Passes the buffered bytes on for output, resets the buffer pointer to its start, and returns a byte value from a field.
- `format_signed_number_text`: Converts a number to text by repeatedly dividing by the base and writing each digit from a digit table backward into a buffer.
- `format_stored_number_text`: Converts the number held in its argument block to text, writing digits backward from the end of a buffer and adding a minus sign when the value is negative.
- `format_number_digits_backward`: Writes the digits of a number backward from the end of a buffer and adds a minus sign when the value is negative.
- `format_text_with_percent_codes`: Formats text in the style of printf.
- `format_signed_integer_string`: Converts a signed integer into a formatted string by calling a numeric formatting routine, then iterates through the resulting characters to handle signs, padding, and special escape sequences via a character output routine.
- `format_signed_integer_string_2`: Calls a routine to format a signed number into a text string, updates a structure with the resulting string pointer and length, and performs arithmetic to adjust the original value.
- `format_signed_integer_string_3`: Updates a structure by calling a routine to format a signed number into a text string, calculates the remaining buffer space, and then iterates through the resulting string to call another routine for each character, handling sign characters, spaces, and specific escape sequences.
- `process_string_format`: Pushes several values from a structure onto the stack, calls a routine, updates a value in the structure with the result, and performs arithmetic on a structure offset before branching.
- `parse_formatted_string_2`: Sets a6 to a pointer from a structure, increments that pointer, moves a value from the new address to the stack, calls another routine, and updates a structure value with the result before branching.
- `compare_and_branch`: Copies a pointer from a register to a6, pushes an offset from a6 onto the stack, compares a value at an offset of 20 from a5 to 10000, and either branches to a different location or sets d3 to 6 and branches forward.
- `parse_formatted_string`: Formats a numeric field into a string, calculates its length, and then iterates through the string to process percent-encoded format specifiers.
- `emit_formatted_number_field`: Writes a formatted number field by emitting a minus sign when needed and then the digits, using output library calls.
- `emit_fixed_point_digits`: Emits the integer digits of a fixed-point value through library calls, tracking a counter that places the decimal point.
- `emit_digits_with_state_flags`: Emits the digits of a number through library calls, with state flags controlling how many digits are written in each pass.
- `emit_fraction_with_leading_zeros`: When the value is below one, writes a leading zero and a decimal point, then pads the fraction with zeros as needed.
- `emit_decimal_number_text`: Writes the integer part of a value, using a zero and a decimal point when the value is below one, and then writes its digits through library calls.
- `emit_sixteen_digits`: Writes up to sixteen digit characters through library calls, one digit at a time, and writes zeros once the digit count reaches sixteen.
- `format_scientific_notation_string`: Converts a floating-point value into a string using scientific notation.
- `format_exponent_string`: Converts a value into a string representation using scientific notation with a decimal point and an exponent suffix.
- `emit_exponent_notation`: Writes a number in exponent form: a zero digit, a decimal point, the digits, then an 'e' followed by a plus or minus sign and two or three exponent digits.
- `emit_exponent_suffix`: Writes the exponent part of a number: an 'e', a sign, two or three exponent digits, and a terminating zero byte.
- `emit_positive_exponent_digits`: Writes a plus sign followed by two or three exponent digits and a terminating zero byte.
- `init_formatter_state_block`: Clears an 80-longword block in the formatter state, stores a stack pointer and a value in fixed slots, then calls a routine.
- `perform_signed_division`: Determines the sign of the result from its two inputs, calls an internal routine for unsigned division, and negates the quotient when the sign is negative.
- `perform_signed_remainder`: Determines the sign from its two inputs, calls an internal division routine, and applies the sign to the second result returned by that internal routine.
- `return_division_remainder`: Calls an internal division routine and returns its second result register unchanged.
- `perform_32_bit_division`: Calculates the quotient and remainder of a 32-bit unsigned integer division using a software algorithm, returning the results concatenated in a 64-bit value.
- `process_audio_data`: Iterates through a buffer and performs 32-bit fixed-point multiplication until a condition is met or a routine returns error.
- `insert_into_buffer`: Checks if a counter is less than a limit, then either stores a byte into a buffer and increments the counter or calls itself recursively.
- `traverse_linked_structure`: Recursively traverses a linked structure by checking bit flags in a status byte to trigger further calls.
- `clear_node_structure`: Recursively traverses a linked structure by checking bit flags in a status byte to trigger further calls.
- `recursively_clear_node_structure`: Recursively traverses a tree or linked structure by checking specific bit flags in a node's status byte to trigger further calls.
- `traverse_and_modify_node`: Recursively traverses a linked structure while checking bit flags in a status byte and performing conditional updates to node pointers and values.
- `search_and_clear_list_2`: Iterates through a list of structures and, upon finding an entry where a specific byte is zero, clears the first three words of that entry.
- `search_and_clear_list`: Iterates through a list of structures until it finds an entry where a specific byte is zero, then clears the first three words of that entry and returns its pointer.
- `clear_structure_words`: Clears the first three words of a structure pointed to by a register.
- `update_node_status`: Retrieves a value from a table using an index and performs a 32-bit fixed-point multiplication.
- `traverse_and_clear_list`: Iterates through a linked list of pointers, calling another routine for each element, and finally clears a global pointer.
- `traverse_linked_list`: Iterates through a linked list of pointers, calling another routine for each element until a null pointer is reached.
- `insert_into_list`: Calls another routine to obtain a pointer and then inserts a new node into a linked list by updating pointers.
- `forward_list_insertion`: The routine passes its argument directly to a linked list insertion helper and returns, acting as a thin wrapper for adding a node to the head of a list.
- `traverse_linked_list_2`: Iterates through a linked list to find a matching node.
- `traverse_and_store_pointer`: Traverses a linked list to find a specific node and then copies a value from that node to a global variable or another pointer before calling another routine.
- `store_and_call_routine_2`: Copies a value from one pointer to either a global variable or another pointer, then calls another routine.
- `store_and_call_routine`: Stores a value from a register into a global variable and then calls another routine.
- `lookup_and_multiply`: Retrieves a value from a table using an index and performs a 32-bit fixed-point multiplication.
- `conditionally_update_global_value`: This routine calls another routine and checks its return value.
- `return_zero_2`: An empty routine that returns zero.
- `validate_and_execute_callback`: Performs range checks on an input value and verifies a pointer from a table.
- `execute_callback_sequence_2`: Checks a global pointer to execute a callback and conditionally calls several library functions and another routine.
- `execute_callback`: Checks if a pointer in a global variable is non-zero and, if so, executes the routine at that address.
- `parse_audio_configuration_string`: Parses a string to extract configuration parameters, splitting the text into individual tokens and storing them in a newly allocated array.
- `tiny_move`: Small routine of 1 instruction that copies d0 to d0.
- `execute_conditional_callbacks_3`: Runs a loop ten times calling a routine, then executes several conditional function calls stored in global variables or tables.
- `append_string_data`: Appends characters from one string to the end of another until a null terminator is reached or a limit is hit.
- `strncat`: Appends characters from the second string to the end of the first, stopping at a zero terminator or after a given count, and terminates the result.
- `copy_string_to_buffer_2`: Copies bytes from a source pointer to a destination pointer until a zero byte is encountered, including the terminator.
- `compute_string_length_2`: Walks forward through a zero-terminated byte string to calculate the number of bytes preceding the terminator.
- `copy_string_with_padding`: Copies characters from a source string to a destination buffer up to a specified count or until a null terminator is found, then fills the remaining buffer space with null bytes.
- `validate_and_process_index`: Checks if an index is within a specific range and if the corresponding table entry is non-zero before performing a multiplication and clearing the entry.
- `multiply_32bit_fixed_point`: The routine takes two 32-bit fixed-point values from registers and returns a 32-bit fixed-point product.
- `call_library_function`: Performs an indirect call to a function located within a library retrieved from a global variable.
- `call_library_vector_36`: Library stub: loads a library base from a global variable and calls the library function at offset minus 36 of that base, returning its result to the caller.
- `call_library_function_2`: Executes a function at a specific offset within a library base found via a global variable.
- `call_library_vector_126`: Library stub: loads a library base from a global variable and calls the library function at offset minus 126 of that base, returning its result to the caller.
- `call_library_vector_72`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.
- `call_library_vector_144`: Library stub: loads a library base from a global variable and calls the library function at offset minus 144 of that base, returning its result to the caller.
- `call_library_vector_54`: Library stub: loads a library base from a global variable and calls the library function at offset minus 54 of that base, returning its result to the caller.
- `call_library_vector_132_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `call_library_vector_216_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 216 of that base, returning its result to the caller.
- `call_library_function_3`: Calls a routine by accessing a library base through a global pointer and applying an offset.
- `call_library_vector_30`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `call_library_vector_60`: Library stub: loads a library base from a global variable and calls the library function at offset minus 60 of that base, returning its result to the caller.
- `call_library_function_4`: Invokes a library function using an offset from a library base stored in a global variable.
- `call_library_vector_48`: Library stub: loads a library base from a global variable and calls the library function at offset minus 48 of that base, returning its result to the caller.
- `call_library_vector_108_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 108 of that base, returning its result to the caller.
- `call_library_function_5`: Calls a function using an offset from a library base provided through a parameter.
- `call_library_vector_450_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 450 of that base, returning its result to the caller.
- `call_library_vector_414_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `allocate_and_initialize_structure`: Attempts to allocate a structure via a series of calls and, if successful, initializes its fields with provided parameters and a pointer.
- `reset_record_and_release_resources`: Releases a record's sub-block when one is present, marks the record's state as inactive, clears its counter field, and then calls two routines with the record's stored index and a fixed code.
- `call_library_vector_354_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 354 of that base, returning its result to the caller.
- `call_library_vector_330_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 330 of that base, returning its result to the caller.
- `call_library_function_6`: Performs an indirect call to a library function using a base address from a global variable.
- `call_library_vector_198_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_function_7`: Executes a library routine by calculating an offset from a base address stored in a global variable.
- `call_library_vector_294_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_function_8`: Calls a function at a specific offset from a library base retrieved from a global variable.
- `call_library_function_9`: Performs an indirect call to a function within a library base found via a global variable.
- `call_library_vector_210_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_336_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 336 of that base, returning its result to the caller.
- `call_library_vector_372_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 372 of that base, returning its result to the caller.
- `setup_pointer_chain_2`: Stores the address of its pointer argument into the memory location pointed to by the argument, adds four to that stored value, clears the next word in the pointed-to block, and stores the original pointer value into the following word.
- `call_library_vector_444_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 444 of that base, returning its result to the caller.
- `call_library_vector_552_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_360_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 360 of that base, returning its result to the caller.
- `call_library_vector_378_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 378 of that base, returning its result to the caller.
- `call_library_vector_306_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 306 of that base, returning its result to the caller.
- `call_library_vector_474`: Library stub: loads a library base from a global variable and calls the library function at offset minus 474 of that base, returning its result to the caller.
- `call_library_vector_384_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.

### WB2

- `open_graphics_intuition_libraries`: Opens the graphics and intuition libraries through library calls, using the library names referenced in the file.

### cs

- `initialize_system_environment`: Sets up a series of global pointers and variables by calling multiple subroutines and retrieving values from a table.
- `write_nonempty_string_to_output_2`: When its nonzero argument is set, measures a null-terminated string and writes it through the DOS Write routine to the saved output handle, skipping empty strings.
- `process_filesystem_data`: Performs recursive operations involving file system metadata, disk resource parsing, and memory allocation.
- `execute_indirect_call_5`: Fetches a function pointer from a table and executes it, followed by a recursive call to itself.
- `allocate_block_with_size_header_2`: Allocates a memory block through the system allocator and, if the allocation succeeds, writes the first argument plus four into the block's first longword.
- `free_memory_block_if_set`: Frees a memory block through the system memory routine when the pointer passed in is not null.
- `terminate_text_buffer`: When a flag in a shared structure is set, records the buffer pointer and writes a zero byte at the end of the buffer, terminating the string.
- `parse_next_argument_token_2`: Advances a global argument pointer past spaces, then extracts the next token, accepting quoted strings and stopping at a space or comma.
- `call_set_signal_via_exec`: Forwards control to the exec SetSignal library function through the exec base pointer and returns the two result registers unchanged.
- `calculate_string_length`: Iterates through a string and returns the number of characters before the null terminator.
- `execute_graphics_sequence_2`: Calculates two 16-bit values by adding d0 and d1 and subtracting one, then calls another routine twice using these values, calls a third routine, and finally calls the third routine again using a value derived from the first calculation.
- `increment_and_call_twice`: Saves d0 and d2 to the stack, copies d0 to d2, calls another routine, increments both d0 and d2 by 1, calls another routine again, and restores d0 and d2 before returning.
- `copy_and_call`: Saves d3 to the stack, copies d1 to d3, calls another routine, and restores d3 before returning.
- `execute_graphics_calls_2`: Calls a routine via a6 using coordinates from d0 and d1, then calls another routine via a6 using coordinates from d2 and d3.
- `fill_graphics_rectangle`: Calls a routine to fill a rectangle using dimensions provided in d0, d1, d2, and d3.
- `process_command_argument`: Checks a string for specific characters, performs case conversion on a portion of the string, and manages several global variables based on the result of another routine.

### Star Wars (1988)(System Breaker)(PD).adf:TSB

- `dispatch_indirect_calls_2`: Calculates an offset from a global variable to execute a sequence of indirect function calls and conditional callbacks.
- `execute_indirect_calls`: Calls a routine at an address calculated by adding a signed offset to a base address held in a register.
- `call_offset_function`: Calls a routine located at a fixed negative offset from a value held in a register.
- `execute_indirect_call_6`: Performs a call to a function located at an address calculated by adding a signed offset to a base address held in a register.
- `call_dynamic_offset`: Calls a routine at an address determined by adding a short integer to a value in a register.
- `execute_offset_calls_2`: Calculates an offset from a global variable, updates a pointer, and executes a sequence of indirect calls and conditional callbacks.
- `execute_offset_calls`: Calls a routine using an offset from a base address and, if a register is non-zero, calls two additional routines using different offsets.

### Port-Handler

- `parse_amigados_hunks`: Iterates through a data structure containing hunk type codes to identify and process executable or relocation segments.

### Disk-Validator

- `update_display_buffer`: Calculates character values and writes them into a memory buffer based on a numeric value.

### Ram-Handler

- `execute_indirect_jump`: Performs an indirect jump using a pointer retrieved from a global variable.
- `update_event_table_and_dispatch_loop`: Updates an entry in a table using an index from a structure, writes the string 'DOS' to a table offset, and enters a loop that dispatches various event types based on a value read from a table.
- `update_event_table_entry_and_dispatch`: Updates an entry in a table using an index from a structure, writes a constant string to a table offset, and enters a loop that dispatches various actions by calling another routine based on values retrieved from a table.
- `update_event_table_entry`: Retrieves an index from a structure in a1, stores a value at an offset within a table in a0 based on that index, and writes a constant string to a subsequent offset in the same table.
- `execute_dual_system_calls`: Performs two consecutive calls to a subroutine using different parameters; the first call uses a value from an offset in a1 and a constant, while the second call uses a value from an offset in a2 and a different constant, before branching to another routine.
- `execute_dual_parameter_calls`: Loads a value from an offset of 200 in a structure pointed to by a1 into d1, sets d0 to 232, and calls a routine via a5.
- `dispatch_structure_member_to_function`: Loads three longwords from a structure pointed to by a1 into registers d1, d2, and d0, then calls a function using a pointer from a2 and a pointer in a5, before branching to another routine.
- `dispatch_event_handler`: Fetches an index from a structure in a1, uses it to look up a value in a table pointed to by a0, and performs a series of conditional calls to a subroutine based on that value.
- `dispatch_event_handler_2`: Calculates an index from a value at offset 200 of a structure in a1, uses this index to fetch a value from a table in a0, and then performs two calls to a function in a5 using different parameters and pointers derived from a2 and a1.
- `fetch_and_process_table_entries`: Retrieves an index from a structure in a1, scales it, and uses it to fetch four consecutive longwords from a table in a0.
- `update_object_property_via_dispatch`: Fetches an index from a structure in a1, uses it to retrieve a value from a table in a0, and calls a dispatcher to store this value at offset 204 of the structure in a1.
- `dispatch_structure_member_to_function_2`: Loads a longword from an offset of 460 in a structure pointed to by a2 into d3, clears d2, loads a longword from an offset of 200 in a structure pointed to by a1 into d1, sets d0 to 220, loads a pointer from an offset of 196 in the same structure pointed to by a2 into a4, calls a function via a pointer in a5, and branches to another routine.
- `update_structure_parameters`: Loads a value from an offset in a structure pointed to by a1, sets a constant in d0, and calls a routine via a pointer in a5.
- `update_object_state_via_table`: Fetches an index from a structure in a1, uses it to retrieve three related values from a table in a0, and performs two calls to a function in a5 with different parameters before branching to another routine.
- `dispatch_event_type_handler`: Fetches an index from a structure in a1, uses it to retrieve three values from a table in a0, and performs a series of calls to a function pointer in a5 based on the value of the retrieved index.
- `dispatch_object_event_handler`: Calculates an index from a value at offset 200 of a structure in a1, retrieves three related pointers from a table in a0, and performs two sequential calls to a function pointer in a5 using different parameters and offsets.
- `dispatch_object_event_handler_2`: Calculates an index from a value at offset 200 of a structure in a1, retrieves three related values from a table in a0 using that index, and calls a subroutine twice with different parameters.
- `process_event_table_entries`: Fetches an index from a structure in a1, uses it to retrieve three values from a table in a0, and performs a series of conditional calls to a function in a5 based on the value retrieved from the table.
- `dispatch_event_type_handler_2`: Retrieves an index from a structure in a1, uses it to look up a value in a table pointed to by a0, and then performs a series of conditional calls to another routine based on that value.
- `update_structure_field_via_callback`: Calculates an index by shifting a value from a structure, retrieves a pointer from a table using that index, and calls a routine with that pointer.
- `execute_dual_parameter_callback`: Calls a routine using a pointer from a register with a value from a structure at offset 204, then calls the same routine again using a different pointer from a structure at offset 196 and a value from offset 220.
- `update_object_property_via_table`: Fetches an index from a structure in a1, uses it to look up a value in a table pointed to by a0, and then calls a function twice with different parameters and offsets to update properties in structures pointed to by a1 and a2.
- `initialize_resource_state`: Checks a flag at offset 600 of a structure in a2; if zero, it calls a function three times with varying parameters in d2 and d3, using a pointer from offset 196 or 336 of a2 and a value from offset 200 of a1, before branching to another routine.
- `update_object_state_via_handler`: Fetches a value from a structure in a1, loads a constant into d0, and calls a subroutine via a5.
- `dispatch_event_type_handler_3`: Loads an index from a structure, uses it to look up a type value from a table, and then executes a series of conditional branches that call a handler routine based on that type.
- `dispatch_event_handler_3`: Loads a value from an offset of 200 in a structure pointed to by a1 into d1, sets d0 to 216, updates a pointer in a4 by adding 1532, and calls a routine via a pointer in a5.
- `dispatch_event_type`: Loads a value from a table using an index stored at an offset in a structure, then executes a series of conditional branches and calls to another routine based on that value.
- `invoke_indirect_handler_via_structure`: Loads a value from an offset of 200 in a structure pointed to by a1 into d1, sets d3 to 209, and calls a routine via a pointer in a5 after loading a second pointer from an offset of 196 in a2 into a4.
- `dispatch_event_by_id_2`: Fetches an index from offset 200 of a structure in a1, scales it by 4, and uses it to retrieve a value from a table in a0.
- `dispatch_event_by_id`: Compares a value in d1 against a series of constants and branches to specific subroutines based on the match.
- `dispatch_event_type_by_id_2`: Compares a value in d1 against several constants and calls a routine via a pointer in a5 a specific number of times based on the match, otherwise it returns.
- `dispatch_event_type_by_id`: Compares a value in d1 against several constants and calls another routine via a pointer in a5 a specific number of times based on the match.
- `branch_to_offset_f0`: Performs a short branch to an offset of f0.
- `setup_structure_offsets`: Initializes structure memory offsets by calculating pointer values, storing them at specific memory locations, and calling a library routine to perform memory operations before conditional branching.
- `load_memory_chunk`: Loads a memory chunk from a specific offset into a register, then calls a library routine with predefined parameters to perform memory operations before returning.
- `frag_move_lea_jsr_tst_bne_moveq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then copies 160 to d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `process_structure_data`: Processes structure data by loading values from memory locations, performing arithmetic operations on register values, and calling library routines with calculated parameters before branching.
- `initialize_structure_fields`: Initializes several structure fields by clearing a global variable and loading values from specific offsets, then calls a library routine with fixed parameters before conditional branching.
- `frag_moveq_move_lea_jsr_tst_bne_jmp`: Short code fragment that loads 45 into d1, then copies 160 to d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `handle_collision_detection`: Manages collision detection logic by reading memory values, performing calculations on coordinates, updating structure fields, and calling library routines with varying parameters.
- `process_collision_detection`: Handles collision detection logic by performing multiple memory reads and writes, calling library routines with varying parameters, and executing conditional jumps based on comparison results.
- `validate_coordinate_values`: Validates coordinate ranges by loading values from memory locations, performing arithmetic operations, and calling library routines to process data before conditional branching.
- `validate_coordinate_range`: Validates coordinate values against a range limit by reading from memory locations, performing arithmetic operations, and calling library routines to update structure fields before returning.
- `frag_move_moveq_lea_jsr_jmp`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a1, then loads 254 into d2, then copies the memory at an offset from a1 to d1, then loads 68 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `update_sprite_attributes_2`: Updates sprite attribute values by copying data from memory locations, modifying structure fields, and calling a library routine with calculated parameters before conditional branching.
- `update_sprite_attributes`: Updates sprite attributes by loading table entries, modifying memory locations with specific values, and clearing multiple memory slots before returning.
- `copy_sprite_data_3`: Copies sprite data between memory locations by reading table entries, updating structure fields, and performing conditional checks on memory.
- `copy_sprite_data_2`: Copies sprite data between memory locations by reading table entries, updating structure fields, and performing conditional checks on memory values before calling a library routine.
- `copy_sprite_data`: Copies sprite data between memory locations by reading from a table, updating structure fields, and clearing memory slots before returning.
- `load_sprite_parameters`: Loads sprite parameters from a table into structure fields, performs conditional checks on loaded values, and returns based on the comparison results.
- `frag_tst_beq_move_lsl_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was zero, then copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d1, then jumps to another point in the code.
- `frag_move_clr_bra`: Short code fragment that copies 495 to d1, then copies d1 to the memory at an offset from a1, then clears the memory at an offset from a1, then clears the memory at an offset from a2, then jumps to another point in the code.
- `process_rendering_data_2`: Calculates differences between values, stores results in a structure, performs conditional checks on the difference values, and branches to different labels depending on the comparison results.
- `process_rendering_data`: Processes rendering data by loading values from memory, performing calculations, and making conditional calls to update coordinates or handle different states based on comparison results.
- `frag_cmpi_bge_move_bra`: Short code fragment that compares the memory at an offset from a1 with 488, then branches if the comparison was greater or equal, then copies the memory at an offset from a1 to d1, then jumps to another point in the code.
- `update_structure_fields_2`: Writes a long value to a memory location calculated from a shifted index, clears another memory location, stores a byte value at an offset, and branches to a label based on a condition check.
- `update_structure_fields`: Updates fields in a structure by performing bit shifts on values from memory, storing results, and checking conditions to control execution flow.
- `update_timer_values`: Updates timer-related values in a structure by calculating differences and storing results at specific memory offsets, then compares values to determine branching behavior.
- `calculate_coordinates`: Calculates and updates multiple coordinate values in a structure based on input parameters and performs comparisons to determine whether to continue processing.
- `update_coordinates`: Calculates and updates multiple coordinate values in a structure based on input parameters and performs comparisons to determine whether to modify certain entries.
- `copy_position_data`: Copies specific memory entries from one location to another, performing shifts and storing results at calculated offsets within a structure.
- `adjust_position_values`: Adjusts position values by performing arithmetic operations on memory entries, updating structure fields with calculated results, and executing conditional jumps based on comparison outcomes.
- `frag_move_lsl_cmp_bge_moveq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d2, then compares d2 with the memory at an offset from a1, then branches if the comparison was greater or equal, then copies 219 to the memory at an offset from a2, then loads 255 into d1, then jumps to the address in a6.
- `frag_tst_bne_move_lsl_moveq_jmp`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `frag_move_lsl_tst_bne_moveq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to the memory at an offset from a1, then tests the memory at an offset from a1, then branches if the last result was not zero, then copies 219 to the memory at an offset from a2, then loads 255 into d1, then jumps to the address in a6.
- `adjust_object_values`: Performs arithmetic operations on object data, updates values in a structure based on comparisons, and copies indexed entries between memory locations.
- `update_object_coordinates`: Updates object coordinates by loading table entries, performing arithmetic operations, and storing results back to memory locations before returning.
- `update_positions`: Calculates and stores updated memory positions based on input values, then calls a handler routine with a specific parameter before branching to another routine.
- `frag_move_moveq_lea_jsr_tst_bne_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then loads 120 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `process_and_store_result`: Executes multiple library calls with specific parameters, stores results to memory locations, and branches based on comparison outcomes before returning.
- `copy_and_process`: Copies data from one memory location to another, performs several memory operations, and calls a handler routine with a specific parameter before branching to another routine.
- `frag_moveq_move_lea_jsr_tst_bne_jmp_2`: Short code fragment that loads 255 into d2, then copies the memory at an offset from a1 to d1, then loads 120 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `load_and_process_data`: Loads a longword from a structure, performs a library call with calculated parameters, and updates fields based on conditional checks before ret.
- `validate_and_update`: Compares values in a structure, performs library calls with calculated parameters, and updates fields based on conditional checks before returning.
- `transfer_and_compare`: Transfers data between memory locations using calculated offsets, performs multiple comparisons, and updates values in a structure based on comparison results.
- `frag_move_moveq_lea_jsr_jmp_2`: Short code fragment that copies the memory at an offset from a1 to d1, then loads 120 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then loads 255 into d1, then jumps to the address in a6.
- `initialize_and_process`: Calculates an offset, stores it in a structure, performs library calls with specific parameters, and branches based on comparison results before returning.
- `validate_and_set_flag`: Validates memory contents against specific criteria, sets a flag in a structure if conditions are met, and returns with a zero value.
- `frag_move_lsl_moveq_and_tst_beq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then loads 1 into d2, then masks d2 with an indexed entry from a0, then tests d2, then branches if the last result was zero, then copies 222 to the memory at an offset from a2, then loads 0 into d1, then jumps to the address in a6.
- `frag_moveq_move_lea_jsr_tst_bne_jmp_3`: Short code fragment that loads 255 into d2, then copies the memory at an offset from a1 to d1, then loads 64 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `update_counters`: Updates counter values in a structure, performs calculations involving memory addresses, and calls a handler routine with specific parameters before returning.
- `update_flag_and_call`: Loads a value from a table using a shifted index, updates a flag if the value matches a constant, then calls another routine with data from the table.
- `check_and_set_flag`: Tests a value in a structure, performs shifts and comparisons, updates memory locations, and returns with a zero value when conditions are met.
- `process_and_call`: Processes data from memory locations using calculated offsets, calls two handler routines with different parameters, and returns with a zero value if a condition is not met.
- `frag_move_cmp_bne_moveq_jmp`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a1, then copies the memory at an offset from a1 to d1, then compares d1 with the memory at an offset from a2, then branches if the last result was not zero, then copies 212 to the memory at an offset from a2, then loads 0 into d1, then jumps to the address in a6.
- `handle_conditions`: Checks conditions on memory values, performs calculations based on those conditions, and calls handler routines with specific parameters before branching to another routine.
- `frag_move_lsl_moveq_cmp_bne_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then loads 21 into d2, then compares d2 with an indexed entry from a0, then branches if the last result was not zero, then copies the memory at an offset from a1 to d3, then shifts d3 left by 2, then copies the memory at an offset from a1 to an indexed entry from a0, then jumps to another point in the code.
- `update_and_store`: Updates a counter value in a structure, performs calculations using that counter, stores calculated memory addresses, and returns with an incremented counter value.
- `frag_moveq_jmp`: Short code fragment that loads 255 into d1, then jumps to the address in a6.
- `process_data`: Processes data from memory locations using calculated offsets, calls a handler routine with specific parameters, and returns with a zero value if a condition is not met.
- `frag_move_lsl_clr_tst_bne_moveq_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to the memory at an offset from a1, then clears the memory at an offset from a2, then tests the memory at an offset from a1, then branches if the last result was not zero, then loads 0 into d1, then jumps to another point in the code.
- `update_entity_position`: Updates entity position data in a structure pointed to by a1, using table lookups and conditional branches based on stored values, then calls a routine at a5 and jumps to another routine at a6.
- `initialize_memory_fields`: Sets up memory structure fields by storing zero values at specific offsets and performing arithmetic operations on pointers before branching to another routine.
- `frag_move_jmp`: Short code fragment that copies the memory at a1 to d1, then jumps to the address in a6.

### Star Wars (1988)(System Breaker)(PD).adf:   

- `copy_code_block`: Calls another routine and, if the result is non-zero, copies a block of instructions from that routine to a location within a memory block.
- `execute_four_calls`: A 4-instruction routine that calls another routine four times in succession.
- `xor_table_with_mask`: Copies a block of data from a global variable to a destination table while xor-ing each word with a constant mask.
- `update_counter_and_hardware`: Performs bitwise operations on a hardware serial register and updates a global pointer or counter.
- `setup_callback_structure`: Initializes several memory locations with specific values and a routine pointer before calling a function via a pointer from a global variable.
- `call_indirect_function`: Stores a value into a global variable offset and then calls a function pointer retrieved from a global variable.
- `update_function_pointer`: Checks if a pointer from a global variable falls within a specific memory range and updates a global pointer if it does.
- `return_empty_subroutine`: The routine contains no executable instructions and performs no operations before returning.
- `calculate_checksum_and_clear_memory`: Calculates a checksum of a code block and, if the result does not match a specific value, enters an infinite loop while clearing a memory range.
- `access_hardware_registers`: Accesses the CIAA or POT hardware registers.
- `access_hardware_registers_2`: A 23-instruction routine that interacts with the CIAA serial data register and the COLOR00 register.
- `process_input_and_update_hardware`: Reads the keyboard serial data register and modifies CIAA_PRA, CIAB_PRB, and a custom chip register.
- `perform_complex_operations_2`: A single-instruction routine that is called by two other routines and leads to a large routine interacting with video hardware.
- `read_keyboard_register`: Reads a value from the keyboard serial data register.
- `dispatch_complex_operations`: Acts as a hub that redirects execution to several specialized subroutines for bitmask manipulation, string comparison, and absolute difference calculation.
- `dispatch_complex_subroutines_2`: Acts as a central hub that redirects execution to specialized subroutines for bitmask manipulation and string comparison.
- `dispatch_complex_subroutines`: This routine acts as a central dispatcher that calls several specialized subroutines including those for string comparison, bitmask manipulation, and video hardware interaction.
- `execute_jump_table_entry_2`: A 16-instruction routine that calls several subroutines including those for shifting, comparing strings, and performing complex operations.
- `execute_jump_table_entry`: A fifty-instruction routine that interacts with video hardware, performs bit shifting, and calculates sums before jumping to a fixed address.
- `perform_complex_operations`: A large routine that interacts with the video hardware register and calls several other routines including those for shifting values, accumulating sums, and jumping through a table.
- `shift_and_store_register`: Shifts the value of a register left by nine bits and stores the result into a memory location relative to a pointer.
- `store_accumulated_sum`: Calculates a sum of values from a list and stores the result into a memory location relative to a pointer.
- `accumulate_pointer_values`: Iterates through a list of values pointed to by a register, subtracting them from an accumulator and returning the final sum.
- `compare_string_with_case_insensitivity`: Iterates through a memory buffer, converting certain characters to lowercase and comparing them against a global variable until a mismatch or end-of-buffer occurs.
- `calculate_absolute_difference`: Calculates the absolute difference between a register value and a constant and returns the result.
- `clear_bits_based_on_string_nulls`: Iterates through a string, and if a null terminator is found, clears a corresponding bit in a global bitmask, repeating this for a range of memory.
- `find_string_length_and_set_pointer`: Calculates the length of a string located via a pointer and stores the resulting address into a memory location relative to another pointer.
- `execute_indirect_call_7`: Calls a routine via a pointer from a global variable and then performs an indirect call using a value returned by that routine.
- `convert_byte_to_ascii_digit`: Adds the ASCII offset for the character zero to a byte and stores the result at a memory location pointed to by a register.
- `convert_byte_to_ascii`: Adds a constant offset to a byte in a register and stores the result at a memory location pointed to by a register.
- `call_library_vector_408`: Library stub: loads a library base from a global variable and calls the library function at offset minus 408 of that base, returning its result to the caller.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `clear_memory_block`: Sets a sequence of longwords to zero starting from a specific memory location.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (chk.w, ori.b) and then falls through into the code that follows, with no return of its own.

### Star Wars (1988)(System Breaker)(PD).adf:starwars

- `initialize_system_environment_2`: Performs hardware initialization and memory setup by calling system routines, executing delay loops, and clearing segments of memory.
- `call_extract_masked_word`: This routine calls another routine to extract a masked word into a destination pointer based on specific byte conditions within a buffer.
- `copy_masked_flag_field`: When a byte field of the structure equals 1 and the high bit of another byte is set, writes the structure's word field, masked to its low seven bits, through the output pointer.
- `update_display_and_input`: Configures copper display registers including bitplane pointers, display enable, and vertical synchronization parameters.
- `check_and_clear_short`: Checks if a value at a specific offset in a structure is non-zero and clears it if it is, returning the original value.
- `call_subroutines_with_stack_data`: Retrieves a value via a subroutine, populates a stack buffer with a constant, and then executes two subroutines using the retrieved value and the buffer.
- `execute_indirect_call_with_parameters`: Retrieves a value via a subroutine and, if successful, calls another subroutine using that value and two provided parameters.
- `execute_indirect_call_alt_parameters`: Retrieves a value via a subroutine and, if successful, calls another subroutine using that value and two provided parameters in a different order.
- `execute_indirect_call_alt`: Performs an indirect call to a subroutine located via a pointer in a global table.
- `branch_on_retrieval_result`: Retrieves a value and, if it is zero, retrieves a second value to use as an argument for two subroutines; otherwise, it uses the first value for the subroutines.
- `update_structure_elements`: Iterates through a structure using a nested loop to update two integer values at specific offsets.
- `update_counters_and_call_subroutines`: Iteratively increments a value in a structure within a loop, calls two subroutines with calculated offsets, and updates two other values in a structure.
- `update_structure_values`: Iteratively calls two subroutines using values from a structure and updates two integer values within that structure while decrementing a counter.
- `populate_structure_data_2`: Writes several values into a structure, including a conditional bitmask check, and increments a value by a constant while right-shifting a value.
- `populate_structure_data`: Writes several values into a structure, including a conditional bitmask check, and increments a value by a constant while right-shifting a counter.
- `populate_structure_in_loop`: Repeatedly writes various values and increments a counter into a structure while right-shifting a value until it reaches zero.
- `advance_seeded_counter`: On first use, seeds a longword from a 16-bit global counter in its upper and lower halves.
- `call_dma_control_routine`: This routine calls another routine that interacts with the DMA control register.
- `access_dma_control_register`: What it reads or writes cannot be established from the evidence.
- `wait_for_zero_flag`: Enters a loop that continues to execute until a specific short value in a structure becomes zero.
- `tiny_unlk_rts`: Small routine of 2 instructions that removes the stack frame held in a5, then returns.
- `conditionally_call_and_reset`: Calls two different subroutines if their respective flags in a structure are non-zero, then sets a short value to all ones.
- `poll_and_reset_flags`: Waits for a specific value in a data structure to reach zero before conditionally executing two subroutines based on flag states and resetting a value to all ones.
- `configure_dma_blitter_transfer`: Calculates source and destination memory offsets based on input parameters and sets up DMA controller registers.
- `copy_data_and_increment_offsets`: Copies several values from one memory location to another and increments two integer values in a loop.
- `copy_structure_fields`: Copies multiple fields from one structure to another and increments two integer values within the source structure in a loop.
- `fill_fixed_length_region`: Calls a routine with a bitplane address offset from a stored base, a stored value, zero and a fixed length of 45.
- `configure_blitter`: Calls configure_dma_blitter_transfer with a pointer retrieved from a table and a value from a table plus an offset.
- `fill_row_span_from_coordinates`: Calls a routine with the bitplane address of a row, a stored value, zero, and the width between two stored coordinates.
- `fill_row_span_alt_order`: Calls a routine with a stored value, the bitplane address of a row, zero, and the width between two stored coordinates.
- `execute_conditional_subroutine`: Calls a subroutine with a parameter and, if the result is zero, calls another subroutine before returning.
- `execute_indirect_call_2`: Calls a function pointer located at an offset from a base address using two passed parameters.
- `empty_c_function`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `setup_interrupt_and_dma_state`: Calls two unnamed routines, a library function, and then two further unnamed routines with one library call between them.
- `update_stored_value`: Calls a function with a constant argument and stores the returned value into a memory location at an offset from a base address.
- `setup_input_device_request`: Requests two values from a library routine using fixed codes and calls a fallback when either is zero.
- `pass_stored_blocks_with_sizes`: Walks a six-entry table, multiplying each entry by ten, and passes every non-null stored pointer with its size to one library function.
- `pass_stored_handles_to_library`: Passes a stored value to a library function, calls an unnamed routine, then passes two stored handles to a second library function.
- `copy_bytes_backward`: Copies a sequence of bytes from a source to a destination, handling overlapping memory by copying from the end if the destination is at a higher address.
- `copy_bytes`: Copies a sequence of bytes from a source address to a destination address using a counter.
- `copy_words_backward`: Copies a sequence of 16-bit words from a source to a destination, handling overlapping memory by copying from the end if the destination is at a higher address.
- `copy_words`: Copies a sequence of 16-bit words from a source address to a destination address using a counter.
- `return_absolute_value`: Returns the absolute value of a signed 16-bit argument by negating negative values and returning others unchanged.
- `absolute_value_long`: Returns the absolute value of a signed 32-bit integer.
- `mul_div`: Multiplies two 16-bit signed integers and divides the 32-bit product by a 16-bit signed divisor, returning the remainder and quotient.
- `calculate_squared_sum`: Calculates the sum of the squares of two 16-bit values.
- `multiply_two_shorts`: Multiplies two 16-bit values and returns the result.
- `sample_three_slot_pairs`: Calls one unnamed routine twice for each of three global slots and stores each returned word in a neighbouring global word, six results in total.
- `shift_word_history_after_calls`: Calls an unnamed routine three times, then saves a word from one global slot, calls another routine and stores its returned word in a second global slot while moving the saved word into the first.
- `sample_into_pair_buffer`: Calls an unnamed routine twice with the same global slot, then calls a third routine, and stores the returned word and the first argument into the two words of the buffer passed in.
- `return_empty_routine`: This routine is empty and performs no operations before returning.
- `process_wrapped_index`: Performs arithmetic on an input value to calculate a wrapped index and fetches a 16-bit value from a table based on that index.
- `lookup_folded_table_value`: Reduces an angle argument modulo 1440 and folds it into a quarter-wave using symmetry.
- `scale_four_offsets_by_divisor`: Adds 600 to a divisor argument, then stores four values, each a sum or difference of global offsets and arguments shifted left by nine and divided by that divisor.
- `scale_two_offsets_by_divisor`: Stores two values, each a global offset plus an argument shifted into a high word and divided by a divisor formed from another argument plus 600.
- `increment_bcd_value`: Adds four separate byte values to a four-byte buffer and applies BCD adjustment to each byte.
- `add_bcd_counter_track_max`: Stores its argument in a global longword, adds four bytes of that value into a packed BCD counter with decimal adjustment, and raises a stored maximum to the counter when the counter is larger.
- `increment_bcd_counter`: Increments a single byte in a table using BCD adjustment and calls another routine.
- `project_points_perspective`: Projects fifty three-dimensional points from a table onto the screen with a perspective divide by depth plus 600, adding a centre offset passed in as a parameter, and writes the resulting 2D coordinates into an output array.
- `copy_table_entries`: Copies two consecutive word values from a table into a destination pointed to by a register.
- `apply_linear_transformations`: Performs three separate loops that apply different linear transformations to elements in a table.
- `emit_stepped_coordinate_pairs`: Walks a pair of 16-bit tables, writing coordinate pairs offset by plus or minus 30 for each step, and continues while a called routine returns a nonzero value.
- `project_sixty_records_perspective`: Sets loop counts from a mode argument, optionally copies three-word entries through called routines, then either clears three flag bytes when a global value is below minus 469 or projects a table of sixty records to 2D coordinates by dividing by depth plus 600.
- `transform_coordinates`: Calls another routine to apply a linear transformation to a set of coordinates using fixed-point arithmetic.
- `transform_and_project_vertex_groups`: Transforms groups of 3D vertices by adding and subtracting a scaled global value from their coordinates, then projects each vertex to 2D by dividing by depth plus 600, repeating over the list of groups until its counter expires.
- `copy_records_and_duplicate_entries`: Copies 16-bit coordinate records from a table into an output buffer, pairing each with a value from a called routine, then duplicates six earlier entries and, when the argument is nonzero, fills further entries with a global value offset by 300.
- `store_short_value`: Stores a two-byte value from a parameter into a global variable.
- `select_four_flag_offsets`: Tests four bits of its argument and, for each set bit, replaces a default constant with an alternative value; it writes the resulting values into several global locations and sets four flag bytes to match.
- `calculate_interpolated_value`: Calculates a single short value through a series of nested multiplications and shifts and stores it in a global variable.
- `calculate_interpolated_value_2`: Performs a series of fixed-point multiplications and shifts to compute a value based on differences between several table entries and registers, then stores the result in a memory location.
- `interpolate_clamped_coordinate_2`: Performs linear interpolation between two boundary values based on a ratio and returns the resulting coordinate if it falls within a specific range.
- `interpolate_clamped_coordinate`: Performs linear interpolation between two boundary values based on a ratio and returns the resulting coordinate if it falls within a specified range.
- `calculate_coordinate_offset`: Performs signed arithmetic involving multiplication and division to calculate a new coordinate and checks if the result falls within a specific range.
- `return_from_subroutine`: The routine is empty and performs no operations before returning.
- `draw_bitmapped_line`: Calculates a line path between two points and performs bitwise OR operations to set pixels in a bitmapped buffer.
- `plot_line_to_bitplanes`: Calculates pixel positions and bit offsets to draw a line across four bitplanes.
- `draw_line_pixels_planes`: Plots a one-pixel line into the four-plane bitmap by setting the pixel bit in each plane for every step.
- `draw_pixel_column_planes`: Sets one pixel bit in each of the four bitplanes for a vertical run of pixels, moving down by the row stride once per pixel.
- `draw_pixel_column_at_pointer`: Sets one pixel bit in each of the four bitplanes at a pointer passed in a register, then steps the pointer by a row stride for the count given.
- `draw_sloped_line_planes`: Draws a sloped line in the four bitplanes by stepping along the major axis and advancing the minor axis on an error term started at half the major length.
- `draw_slanted_line_at_pointer`: Draws a sloped line into four bitplanes spaced 8000 bytes apart, starting from a buffer address passed in an address register and advancing rows with an error term that tracks the minor axis.
- `fill_span_planes_pattern`: Fills a horizontal span of pixels across the four bitplanes by setting single bits at the ragged ends and writing whole bytes of per-plane pattern values for full eight-pixel groups.
- `fill_span_from_pointer_planes`: Sets pixel bits across a horizontal span in the four bitplanes, starting from a pointer and bit index in registers.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `draw_wide_slope_line_planes`: Draws a line with a shallow slope in the four bitplanes using nested loops, where the inner loop sets pixels along a byte run and the outer loop steps rows.
- `draw_sloped_span_at_pointer`: Draws a sloped line into four bitplanes spaced 8000 bytes apart by plotting short runs of pixels row by row, starting from a buffer address passed in an address register and using an error term to step across columns.
- `store_pair_then_call_routine`: Stores the two 16-bit halves of its argument into two global variables and then calls another routine.
- `store_point_call_and_return`: Copies the two 16-bit halves of its argument into fixed global slots, calls another routine, and returns the data registers as they stand after that call.
- `plot_pixel_in_clip_rect`: Plots one pixel in the four bitplanes only when its x and y coordinates lie inside a rectangle held as four global limits.
- `plot_pixel_at_pointer`: Sets one pixel bit in each of the four bitplanes at the address and bit index given in registers.
- `clear_display_longwords_backward`: Zeroes 32-bit words in display memory by writing backward from a row address computed from two globals, using an unrolled sequence inside a nested loop; the decompiled listing is truncated, so only the start of the clearing sequence is evident.
- `draw_fixed_offset_sequence`: Makes a long sequence of calls to a drawing vector with fixed coordinate offsets derived from a parameter and a stored value, and calls one subroutine.
- `project_strip_quads_and_plot`: Projects up to twenty-four 3D points by perspective division with depth plus 600, expands each into a strip of four coordinate pairs in a buffer, then calls another routine for each buffered point that lies within the horizontal bounds.
- `print_menu_labels_fixed_positions`: Calls a sequence of routines with fixed coordinate pairs, then indirect routines; the referenced text includes select a death star, easy, medium, hard, wave 1, wave 3, wave 5, bonus and no bonus, so it lays out labels at fixed positions.
- `update_countdown_and_input_modes`: Updates a countdown digit from a frame counter divided by 50 and advances a second counter.
- `run_prompt_state_loop`: Draws two positioned text items, then runs a three-state loop until the state reaches its end value, drawing the prompt text that tells the player to pull the trigger to start; the loop is preceded and followed by display-pointer swaps.
- `wait_for_input_or_timeout`: Runs a per-frame loop for up to 500 frames until a state variable becomes nonzero, calling four routines each frame.
- `build_point_table_from_lookup`: Builds a table of 128 points by passing each source value through two indirect lookup calls, shifting the results right, adding offsets of 100 and 2000, and storing the pairs in an output buffer, then calls another routine.
- `draw_credit_text_lines`: Draws the publisher credit, the Amiga version credit, the title text and one further element at fixed positions, using the referenced text lines as the displayed strings.
- `draw_intro_crawl_lines`: Draws eight lines of the opening text at successive vertical offsets from a base row, using the referenced lines about the Empire, the rebel planet and Obi-Wan Kenobi, then draws one further element at a computed position.
- `examine_undecompiled_routine`: The decompiler timed out, so no pseudo-code is available for this 47-instruction routine.
- `offset_point_table_lookup`: Derives two offsets from a fixed-point lookup, adds them to each of 128 entries in a point table, and writes a pair of global words into an output buffer for each entry; it also increments a global when its argument exceeds ten and has its low two bits set.
- `run_unrecovered_routine_block`: Its pseudo-code could not be produced, so only its listed facts are known and its behaviour is not recovered.
- `draw_shape_vertex_pairs`: Passes many coordinate pairs from a shape table to indirect drawing routines, offsetting the second value of each pair by a global, so that the table is drawn as an outline; it is preceded by calls that set up the drawing state.
- `run_timed_sprite_sequence`: Runs three frame-synchronised passes that step a changing value through a drawing routine: one from 100 down to minus 200, one from minus 50 up to 200 with a scaled value, and one from 100 down to minus 370.
- `select_next_game_state`: Returns the next state code from a frame counter, a flag and an argument.
- `update_particle_records_respawn`: Updates seventy three-word records by adding a velocity to each position, respawning a record with random values when it crosses a limit, and calls a drawing routine for each record; the argument selects whether the vertical or horizontal limits are tested.
- `randomize_seventy_particle_records`: Fills seventy three-word records with random values, storing the high byte of two random numbers as positions and a value from one to eight as a speed.
- `draw_briefing_text_by_mode`: Selects a display position from a mode number between zero and sixteen, then draws the matching briefing text line through a text routine; the referenced text covers the X-Wing shields, deflector strength, Trench Turrets, the Death Star and the flight instructions.
- `draw_scoring_table_labels`: Draws a scoring table of target names, including Tie Fighters, Laser Towers, Laser Bunkers, Trench Turrets, Exhaust Port and Darth Vader Ship, with their point values such as 1,000, 2,000, 25,000 and 50,000, at fixed row offsets, then draws one final element.
- `run_timed_scroll_sequence_a`: Runs a 768-frame loop that waits for each frame tick and draws a column sequence every step.
- `run_scene_frames_stepping_copy`: Runs up to 768 frames of a scene with the same stepping loop as its sibling routine, stepping a position parameter by 256 every five frames and returning early with a nonzero code when an input routine reports one.
- `run_scene_frames_descending`: Runs a scene for frames while a position counter descends from 110 to just above minus 360, stepping a second parameter, calling update routines each frame, and returning early with a nonzero code when an input routine reports one.
- `store_table_word_by_nibble`: Writes the second argument word into a 16-entry word table in the global block, indexed by the low four bits of the first argument.
- `wait_for_frame_count`: Clears a frame counter and spins until it reaches the given count, so the caller waits for that many frame ticks.
- `compute_integer_square_root`: Computes the integer square root of its argument with Newton iterations, starting from the argument divided by 200 plus two.
- `empty_routine`: This routine is empty and performs no operations.
- `set_default_bounds_fifteen`: Stores 15, minus 15 and 15 into three global 16-bit variables with no other effect.
- `set_window_limits_constants`: Stores six fixed 16-bit constants into global variables: 160, 115, minus 160, 159, minus 84 and 84.
- `scroll_depth_records_and_draw`: Moves 31 three-word records by a scroll value, wrapping each record by adding or subtracting 14500 when it passes a limit.
- `scroll_records_wrap_draw_loop`: Loops over a count of three-word records supplied in registers, moving each by a step and wrapping it by 14500 when it falls below minus 500.
- `scroll_depth_records_forward`: Moves 31 three-word records by a scroll value, wrapping each one by adding 14500 when it passes the upper limit.
- `advance_depth_records_counted_wrap`: Moves a counted run of three-word records along depth by subtracting a speed value, wrapping any record above 14000 by subtracting 14500, and draws each record through called routines when a depth test passes.
- `update_starfield_with_motion`: Moves 31 starfield records in depth, negating their lateral speeds when they wrap.
- `drift_records_wrapped_twelve_bit`: Moves a counted run of records in depth and applies fixed lateral offsets, wrapping each lateral coordinate into a 12-bit range centred on zero.
- `scroll_depth_records_mirror_wrap`: Moves 31 three-word records by a scroll value and draws each one.
- `advance_counted_records_mirrored`: Moves a counted run of three-word records along depth by subtracting a speed value, wrapping any record above 14000 by subtracting 14500 and flipping the sign of its two velocity words, then draws each record through a called routine.
- `sync_wait_then_draw_pair`: Clears a frame counter, calls two routines with the same argument and then two more routines.
- `forward_single_routine_call`: Calls one routine with no arguments and returns.
- `remove_expired_list_entries`: Walks backward through a list of six-byte entries, calling a routine for each entry whose key is at least the argument and reducing a count by six, then stores the new list end.
- `advance_list_until_visible`: Steps through 12-byte entries while their first word exceeds the argument and a counter is in range.
- `insert_sorted_list_entry`: Finds the insertion point for a key in a sorted list of six-byte entries, increments the list count, moves the later entries with a block-move routine, and returns the address of the new slot.
- `build_entry_projection_buffer`: Converts each entry of a depth-sorted list into a three-word output record holding two global values and a perspective scale of 25600 divided by depth plus 600, and draws each record when the argument is nonzero.
- `update_particle_list_expire`: Moves each entry of a particle list by subtracting a speed, applying two velocity words to its coordinates with wrapping within a 4096 range, then removes entries that have passed the depth or vertical limits by calling a removal routine.
- `draw_six_point_ring_shape`: Derives three scaled offsets from a rotation-style table and draws a six-point ring of segments around a centre point, drawing each segment through called plotting routines; a negative argument selects a variant that sets a colour for each segment.
- `update_difficulty_parameters`: Derives three parameters from a level counter, capping them at fixed values once the counter reaches seven, then calls one routine and increments the counter up to 99.
- `examine_undecompiled_routine_b`: No pseudo-code is available because the decompiler timed out, so this 10-instruction routine's behaviour cannot be stated.
- `send_word_sequence_to_routine`: Passes each 16-bit word of a table to a called routine in turn, advancing the table pointer and stopping after the count supplied in a data register, then returns the next table address.
- `plot_value_pair_via_jumps`: Passes a word and a long argument to two indirect routines in sequence, one per argument.
- `call_eleven_routines_in_sequence`: Calls one routine eleven times in a fixed sequence with no arguments and returns.
- `run_main_action_loop`: Clears four state variables and runs a loop until a state changes or 1500 frames pass.
- `run_action_frame_loop`: Runs the per-frame action loop until a state changes or 1500 frames pass.
- `wait_for_pending_items_clear`: Clears a flag, repeatedly calls a routine until it returns zero and the flag is zero, then makes one final call with a global argument.
- `draw_zigzag_marks_scaled`: Draws a zigzag pattern of short segments whose length scales with its argument, moving between fixed offsets from a centre point through called plotting routines.
- `draw_shield_status_display`: Draws the shield status by choosing one of three bar settings from the shield value, drawing either the shield text or the shield gone text, decrementing a blink counter, and then drawing the remaining status element.
- `adjust_shield_value`: When a state variable equals one, adds the argument to the shield value and redraws the status.
- `set_shield_from_parameter`: Copies the current shield value into a second state variable, sets a timer to ten, adds a word from the argument block to the shield value, and calls a routine to redraw it.
- `dispatch_pause_and_flag_commands`: Dispatches on a command code: code 64 pauses by waiting for input to clear, drawing the 'Game Paused' text, and resuming on the next input.
- `draw_blinking_status_markers`: Draws a set of marker shapes at positions taken from a stored x value, using one pattern for state one and an alternating pattern for state three that flips a toggle each call.
- `draw_alternating_marker_pattern`: Draws an alternating marker pattern followed by two blinking counters and a fixed marker shape.
- `draw_marker_shape_at_offset`: Draws a marker shape at an offset held in a register, then the two blinking counters and a fixed shape at the stored x value.
- `draw_marker_with_counter`: Draws one marker and one blinking counter, then a fixed shape at the stored x value.
- `draw_outline_store_result`: Draws a fixed symbol and a fixed outline at positions relative to a base row, then stores a called routine's result in a record and calls another routine when it is nonzero.
- `update_ship_motion_and_flash`: Updates two motion values from a target difference, doubling them each frame and clamping them to plus or minus 270 and plus or minus 320.
- `update_motion_offsets_from_block`: Computes two offsets from a stored value and the difference between two others, then updates the motion values with the same clamping and smoothing as its neighbour.
- `smooth_motion_tail_update`: Clamps one motion value at 270, doubles and clamps a second at plus or minus 320, and smooths both offsets to three quarters of their previous values.
- `smooth_offsets_and_clear_flag`: Clamps one motion value at 320, smooths two offsets to three quarters of their previous values, and when a flag is set it clears it, toggles a bit and sets a counter to seven.
- `set_counter_seven_and_call`: Sets a counter to seven and calls another routine with the argument zero.
- `draw_packed_digit_string`: Draws up to eight digits taken from successive four-bit groups of a 32-bit value, calling a digit routine for each one and placing a separator before every fourth digit.
- `tick_timer_flash_message`: Decrements a countdown timer and, when it reaches zero, draws a message at a fixed position twice with a display buffer swap in between, then calls another routine.
- `draw_timed_message_block`: Draws two fixed text items on a fixed row, starts a countdown of ten, then draws a further fixed-size block at a fixed position through a buffer copy routine.
- `draw_count_symbols_block`: Draws one or two copies of a symbol depending on a count byte, then draws a fixed-size block at a position in the display area.
- `draw_two_digit_count_symbols`: Draws one or two copies of a symbol depending on whether its argument is at least ten, then draws a fixed-size block at a fixed position.
- `draw_five_offset_markers`: Computes two scaled values from the differences between pairs of global positions, then calls a routine five times with offsets derived from them.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `build_angle_lookup_tables`: Advances a base angle by 120 and fills several 16-bit tables from two indirect lookup calls: six entries at successive offsets of 120 plus a few fixed entries, with the second table taking the other lookup's results.
- `plot_points_decreasing_steps`: Plots points at a fixed height of 250 across the horizontal range, with the horizontal step shrinking through the sequence 46, 36, 25, 18, 11, 7 and 4, calling a plot routine for each point.
- `draw_glyph_shape_by_code`: Selects one of several small shape layouts by a numeric code and draws each part through a drawing routine.
- `execute_glyph_sequence_pattern_a`: Stores d4 and d5 into a table at offsets -25346 and -25344 relative to a4, clears offset -25338, then performs four calls to another routine with specific stack-pushed values derived from d4 and d5, updates the table with d4 and d5 plus 5, and performs one final call before branching.
- `execute_glyph_sequence_pattern_b`: Stores d4 plus 1 and d5 plus 2 into a table at offsets -25346 and -25344 relative to a4, clears offset -25338, performs two calls to another routine with values derived from d4 and d5, updates the table with d4 plus 1 and d5 plus 5, and performs one final call before branching.
- `execute_glyph_sequence_pattern_c`: Stores d4 and d5 into a table at offsets -25346 and -25344 relative to a4, clears offset -25338, performs five calls to another routine with values derived from d4 and d5, and then branches.
- `execute_glyph_sequence_pattern_d`: Stores d4 and d5 into a table at offsets -25346 and -25344 relative to a4, clears offset -25338, performs three calls to another routine with values derived from d4 and d5, updates the table with d4 plus 1 and d5 plus 2, and performs one final call before branching.
- `execute_glyph_sequence_pattern_e`: Stores d4 and d5 into a table at offsets -25346 and -25344 relative to a4, clears offset -25338, performs four calls to another routine with values derived from d4 and d5, and then branches.
- `execute_glyph_sequence_pattern_f`: Stores d4 plus 5 and d5 into a table at offsets -25346 and -25344 relative to a4, clears offset -25338, performs five calls to another routine with values derived from d4 and d5, and then branches.
- `execute_glyph_sequence_2`: Stores two 16-bit values into a table relative to a4 and clears a word at a specific offset, then performs four calls to another routine using modified versions of the second stored value as arguments on the stack.
- `execute_glyph_sequence_pattern_h`: Stores d4 and d5 into a table at offsets -25346 and -25344 relative to a4, clears offset -25338, performs two calls to another routine with values derived from d4 and d5, and then branches.
- `execute_glyph_sequence_pattern_i`: Stores d4 and d5 into a table at offsets -25346 and -25344 relative to a4, clears offset -25338, performs four calls to another routine with values derived from d4 and d5, updates the table with d4 and d5 plus 2, and performs one final call before branching.
- `execute_glyph_sequence`: Stores two values into a table at offsets -25346 and -25344 relative to a4, then performs a sequence of four calls to another routine using values from d4 and d5, followed by a conditional jump based on a comparison.
- `draw_vector_text_string`: Draws a null-terminated string one character at a time.
- `render_vector_string_with_glyphs`: Updates a structure in a4 with coordinate and length data, then calls draw_vector_text_string multiple times to render specific character shapes or glyphs based on a string loop.
- `render_vector_string_sequence`: Updates a structure in a4 with coordinate offsets and calls draw_vector_text_string multiple times to render specific character glyphs.
- `render_vector_text_string_2`: Updates a structure in a4 with coordinate offsets and calls draw_vector_text_string multiple times to render characters, then enters a loop that processes a string by checking for space characters and drawing glyph shapes based on a lookup table.
- `render_vector_string_glyphs`: Updates a structure in a4 with coordinates and character data, then calls draw_vector_text_string multiple times to render specific glyph shapes based on character codes.
- `render_vector_string_with_glyphs_2`: Updates a structure in a4 with coordinate offsets and calls draw_vector_text_string multiple times to render specific character shapes.
- `render_vector_text_string_3`: Updates a structure in a4 with coordinate offsets and calls draw_vector_text_string multiple times to render specific character glyphs, then enters a loop that processes a string by checking character codes and drawing shapes.
- `render_vector_string_with_glyphs_3`: Updates a structure in a4 with coordinate offsets and calls render_vector_text_string multiple times to draw specific character components, then enters a loop that iterates through a string to draw individual glyph shapes based on character codes and spacing rules.
- `render_vector_text_string_4`: Updates a structure in a4 with coordinate offsets and calls draw_vector_text_string multiple times to render specific characters or glyph shapes based on a string of character codes.
- `render_vector_text_string_5`: Updates a structure in a4 with coordinate offsets and calls draw_vector_text_string multiple times to render specific character glyphs or spacing, then enters a loop that processes a string of characters by checking a table for glyph properties and drawing them.
- `render_vector_text_string_6`: Updates a structure in a4 with coordinate offsets and calls draw_vector_text_string multiple times to render specific character glyphs.
- `render_vector_string_sequence_2`: Updates a structure in a4 with coordinate offsets and calls render_vector_text_string multiple times with varying parameter values, then enters a loop that processes a string by checking character codes and calling draw_glyph_shape_by_code.
- `render_vector_text_string`: Updates a structure in a4 with coordinates and calls draw_vector_text_string multiple times to render characters, then enters a loop that processes a string by checking character codes, handling spaces, and calling a glyph drawing routine for specific character types.
- `render_text_coordinates`: Updates coordinate values in memory, calls a graphics library function multiple times with different parameters, and branches based on loop conditions.
- `update_render_parameters`: Sets up rendering parameters by updating memory locations with calculated values, calls a graphics library function with specific parameters, and branches based on loop conditions.
- `draw_text_glyphs`: Updates coordinate values in memory, calls a graphics library function multiple times with varying parameters, and increments a counter before branching back to the start.
- `update_text_coordinates`: Updates text rendering coordinates by calculating new values based on input parameters and storing them in memory locations relative to a4.
- `render_text_glyphs_2`: Processes text rendering by updating coordinates, calling a graphics library function multiple times with different parameters, and handling the results.
- `draw_text_glyphs_2`: Draws text glyphs by calculating coordinate values and making calls to a graphics library function with specific parameter combinations.
- `render_text_glyphs`: Processes text rendering by updating coordinates, calling a graphics library function multiple times with different parameters, and handling conditional jumps based on comparison results.
- `read_text_entry_character`: Polls an input routine up to 30 times until it returns a value in the valid range, then stores the matched character code in a buffer.
- `append_character_to_entry_buffer`: Appends a character to a short text buffer of up to three characters.
- `draw_counter_text_item`: Derives a horizontal position from a counter, draws a text item through a lookup call, then clears a flag and calls one routine when the state flag was set.
- `draw_high_score_table`: Draws a ten-row high score table with a rank, three-character initials and a score on each row, highlighting the row matching the argument.
- `insert_high_score_entry`: Sums values from a lookup routine into a score, then inserts it into a ten-entry sorted table, shifting lower entries down.
- `insert_score_with_shifted_total`: Accumulates lookup values into a score while shifting a second value right by four bits on each pass.
- `insert_entry_in_sorted_table`: Scans the ten-entry table for the first entry the score is at least as large as, moves the entries below it down one place, stores the score there and calls another routine.
- `open_system_libraries_setup`: Opens system libraries and creates device and timer request structures through library vector calls, setting their fields and issuing requests; it calls an error routine whenever an open or allocation returns zero.
- `clear_flag_and_call_library`: Clears a global variable to zero and calls one routine with a fixed 32-bit constant, which is a library vector call at a fixed offset from a loaded library base.
- `read_disk_track_sync`: Configures the disk controller to read a track, then waits for the read-complete flag with a bounded countdown.
- `reset_level_state_draw_hints`: Resets scoring, timer and motion globals for a new round, sets a speed-dependent value from the level counter, and when a flag is set draws the Shoot Fireballs and Shoot Tie-Fighters hint text at fixed positions.
- `advance_records_by_rotation_offsets`: Moves thirty-one three-word records along depth by subtracting a fixed step, flipping velocity signs when a record wraps, rotating its two position words by offsets masked to a 4096 range, and draws each record through a called routine.
- `randomize_object_position_fields`: Fills three position fields of an object record with values from two lookup calls, each shifted right by two bits, after applying a fixed offset to a size field.
- `spawn_random_object_slot`: When the object count is below its limit and a timer threshold is met, claims the next record, fills its position and velocity from random values, sets its lifetime and flags, and draws a lookup entry for that lifetime.
- `update_active_object_list`: Updates each active object in a list: counts down its timers, moves it by its velocity, applies random speed and shot adjustments when timers expire, and removes it from the list when it passes the lower depth limit, then updates the list-level state.
- `launch_object_projectiles`: For each active object inside the target bounds, when a random roll passes, claims a free projectile record and sets its position, a direction flag and velocity components scaled by the object's distance.
- `call_alternating_pair_sequence`: Makes a fixed sequence of thirteen calls that alternate between two routines, with no other work, and returns the incoming data registers unchanged.
- `draw_record_outline_shape`: Draws a fixed outline shape by stepping through points taken from an object record's coordinate fields, plotting them with two routines, and then draws a short second stroke.
- `draw_object_sprite_strokes`: Draws an object's sprite from flags in its record: one or two strokes offset from a base position, then, when a further flag is set, four blocks of five values and five more entries through called routines.
- `check_object_hits_and_draw`: Checks each active object against target bounds and a random chance; on a hit it reduces the object count, plays a hit effect through a call and adjusts its timers, then updates the list pointers and draws each object.
- `remove_random_object_in_range`: Scans the object list for the first record within the depth and screen bounds that passes two random tests, removes it by moving the rest of the list down, decrements the count and calls a routine.
- `update_hud_counters_and_flags`: Derives display values from two status globals and sets two lookup values; once the level counter reaches 100 it subtracts scaled rates from two running counters, and when a flag is set it toggles a byte, resets a countdown and calls a routine.
- `draw_timed_marker_blink`: While a flag is set and a frame counter is below 320, draws a small marker whose vertical position depends on a status bit, then advances the counter.
- `draw_score_readout_values`: Draws a score or status readout: below level 111 it draws a value from a lookup with a decreasing offset, and otherwise it converts two running totals into lookup values and draws the resulting figure at a fixed position.
- `draw_active_object_markers`: Draws one marker for each active object at a fixed level of 300, using each object's stored value for position and stepping through the object records.
- `run_round_until_end`: Runs frames of a round while a state flag is zero and a timer stays non-negative, waiting for each frame to pass; when the state flag is set it performs an end-of-round action, clears a pending flag, and returns the state flag value.
- `scale_lookup_by_shift`: Passes its argument to one lookup call, takes a second lookup of the constant 10000, shifts that result right by 13 bits, and returns the value.
- `forward_call_no_arguments`: Calls another routine once with no arguments and returns, doing nothing else.
- `append_word_pair_to_buffer`: Stores two 16-bit values at the current position of a shared output buffer and advances the buffer pointer by eight bytes.
- `build_geometry_table_entries`: Fills a table of longword pairs from lookup calls: thirty-one pairs stepped by 48, ten further entries, then sixteen pairs stepped by 96 that receive offsets of 7500 and minus 10000, followed by twenty-one routine calls with fixed constants.
- `initialise_random_record_table_spread`: Initialises thirty-one three-word records with a horizontal position starting at minus 259 and stepping by 483 per record, and random vertical and depth values each shifted right by 12 bits.
- `delay_after_ten_calls`: Calls one routine ten times with the same global argument, then spins in a countdown loop of two million iterations before returning.
- `clear_and_load_shape_records`: Clears the first longword of six records, then calls a loader six times with the addresses of those records; the referenced file names are laser, nose and star shape files.
- `load_resource_into_record`: Looks up a resource by identifier through a library call, stores the returned handle and a word argument in a record, obtains the resource size, and calls another routine to load it.
- `load_sound_assets_pack_digits`: Loads the sound and music resources by name, including the Death Star, exhaust, hit, laser and missile sounds and the music file, clears an eleven-entry table, and converts an eight-character number into four packed-decimal bytes.
- `allocate_buffers_init_tables`: Clears a set of global pointers, allocates buffers of 32000, 4000, 1000 and 800 bytes through a memory routine, and fills a sixteen-word table with fixed values that include pairs of repeated nibbles.
- `show_return_key_prompt`: Shows a prompt asking the user to press the Return key, with a list heading.
- `reset_game_state_globals`: Sets a large set of game globals to defaults, including speed and position values, a wave value of 17 and a timer of eight, clears a 31-entry table, then calls routines to reset the display area.
- `draw_score_wave_headers`: Sets game flags and resets two counters, then draws the score and wave headers through called routines, clearing a status area and drawing two further labels at a fixed position.
- `wait_for_input_event_loop`: Loops reading input events through called routines until one of them returns zero, then calls a finishing routine and returns, polling a second set of inputs while it waits.
- `load_image_record_from_file`: Opens a resource by identifier, reads a ten-byte header to derive width, height and data size, allocates a buffer, reads the image data into it, closes the resource, and fills a record with the size, offsets and buffer pointers.
- `load_sprite_planes_with_masks`: Loads a sprite resource and rearranges its rows into interleaved bitplane buffers, writing an all-ones mask word before each row and filling the mask and plane buffers for every sprite row.
- `blit_clipped_masked_sprite`: Clips a sprite against the screen bounds, then programs the blitter control and size registers for a masked copy of its bitplanes with the computed modulo values, waiting for the blitter to be free before each start.
- `load_sound_sample_tables`: Loads the trumpet sound resource, builds five sample pointer and length tables, fills a table with twelve note period values and twelve random values, and fills a 120-entry table with scaled lookup results.
- `locate_sample_chunks_in_file`: Reads a chunked resource and walks its chunk headers, skipping odd-length padding, to record the data pointers and sizes of two sample chunks.
- `play_music_stream_step`: Advances the first music stream on each tick by reading note bytes, choosing periods from a note table and loading the next delay from a lookup.
- `step_audio_channel_zero`: Advances the stream for audio channel zero: when its note timer expires it selects a period and length from tables, writes the AUD0LCH, AUD0LEN, AUD0PER and AUD0VOL registers, and enables the channel through DMACON. It then reads the next pair of stream bytes and sets the next delay.
- `step_second_music_stream`: Steps the second music stream: when its timer expires it reads two bytes and, for notes without the high bit set, enables a DMA channel.
- `start_audio_channel_one_note`: Starts a note on audio channel one by selecting a period from a table and writing the AUD1LCH, AUD1LEN, AUD1PER and AUD1VOL registers.
- `refresh_audio_channel_one_pointer`: When the second stream's delay is below three, writes the channel's address register from a stored base plus 120 and sets its length register to two.
- `initialise_music_playback`: Resets both music sequence pointers to their starts, clears the timer and duration globals, enables the audio DMA channels and interrupts, and marks playback as active.
- `set_state_three_clear_flag`: Sets a global value to 3 and clears a 16-bit flag.
- `set_flag_one`: Sets a 16-bit flag to 1 and returns.
- `return_flag_value`: Returns the current value of a 16-bit flag.
- `map_code_to_routine_result`: Takes a code and calls one routine for the codes 0, 2, 4, 6, 8, 12 and 19, returning that routine's result; for any other code it returns the code minus 19 without calling anything.
- `initialise_round_state_and_layout`: Resets round state, derives scoring values from a level counter, fills 26 records with random positions, loads a level layout from a table, counts marker entries, and for later levels draws the tower-clearing bonus text and status shapes at fixed positions.
- `update_and_compact_entry_list`: Moves each entry in a list by a speed and an acceleration, adds a random jitter to some entries, then removes entries that fall below a threshold by compacting the list.
- `scroll_entry_ring_respawn`: Scrolls a ring of records by a random step, appends a fresh record when the leading record passes a threshold, rotates a five-entry group between two sets, and periodically refreshes a pattern table from a stored list.
- `generate_row_entries_both_sides`: Generates entries for five rows by scanning from each side of the screen and placing an entry wherever a random test passes, storing its position, type and a value derived from its depth.
- `draw_wave_object_by_type`: Draws a wave object according to its type code.
- `spawn_marked_entries_from_list`: For each entry of a type below three that is not already marked, when a random test passes, marks it and creates a new entry at an offset position within the list's range.
- `check_entry_hits_and_draw`: Checks the entries of a list against a target position and type, and on a hit marks the entry, plays a sound effect through a call and sets a flag; it then draws the entries at their positions.
- `claim_nearby_entry_when_clear`: Walks the list of records and removes the first one ahead of a threshold that passes two random tests, starting a timer; when a flag is clear it also scans for a secondary condition on the remaining records.
- `update_scroll_offset_and_lookup`: Adjusts a scroll offset that eases toward a target or accelerates while a flag is active, then looks up two values at that offset and stores them as scaled offsets.
- `update_scroll_velocity_damped`: Sets motion globals from a level counter, damps a velocity value toward a target, and when a flag is set toggles a byte, resets a countdown and calls a routine.
- `draw_blinking_indicator`: Draws a blinking indicator at a fixed position: when a timer is not running it draws a symbol on alternate frames, otherwise it chooses one of two symbols from a status bit, and it advances the frame counter.
- `draw_frame_with_optional_overlay`: Draws the background and foreground layers through called routines, then draws two overlay items when the level is above two, a counter is below 500 and a flag is clear, and finishes with a final call.
- `run_descent_scroll_until_position`: Returns zero on the first level.
- `project_two_depth_offsets`: Divides two stored 32-bit values by two depth-dependent denominators offset by 470 and 730 units, and stores the four 16-bit quotients in globals.
- `project_offset_pair_by_depth`: Projects two horizontal offsets of minus and plus 30720 by dividing each by a depth value offset by 470, then again by 730.
- `project_triple_values_by_depth`: Divides three stored 32-bit values by two depth-dependent denominators offset by 450 and 750 units, storing the six quotients in globals.
- `project_offset_triple_wide`: Divides the argument by denominators derived from a depth value to compute two quotients offset by plus and minus 46080 and a third quotient, storing the three results in globals.
- `draw_tactical_hint_text`: Draws hint text lines chosen by the level, including Use the Force, Exhaust Port Ahead, Exhaust Port Missed and Avoid Catwalks, then draws a block of cells that cycles through three marker values.
- `initialise_column_positions`: Resets scroll and count state, points two list pointers at their buffers, and fills eleven column slots with increasing positions stepped by 1900, each paired with a second value 950 further on.
- `scroll_column_list_tick`: Scrolls eleven column positions and a set of records, recycling the first column off the left edge by shifting the list and appending a new column 1900 further along, updates two projection values from a rotation global, and compacts records that have left the screen.
- `draw_column_tile_pattern`: Draws a vertical column of tiles between two rows derived from a mode value, plotting sixteen-entry tile patterns through lookup and plot calls for each row.
- `show_bonus_score_screen`: Draws the end-of-wave bonus screen with the referenced lines about the Death Star being destroyed, starting bonus points, shield bonus and shield strength, builds a bonus line from the shield count, flashes the display over several timed frames, then clears it.
- `test_shot_hit_region`: Tests whether a shot lies within a target box for the flagged regions, and on a hit clears the active flag, toggles a status byte, calls a hit routine and starts a sound effect.
- `draw_shape_by_selector`: Draws one of three point sequences chosen by a selector value.
- `draw_masked_nibble_markers`: Walks the four-bit groups of a mask and draws a marker pair for each group with its low bits set, moving down the column by a fixed step per group and returning the last drawn value.
- `save_positions_and_set_limit`: Copies four position words into backup globals and calls an unnamed routine with a value taken from a table indexed by a counter, or the fixed value 18400 once the counter passes eight.
- `check_trigger_target_hits`: Checks the target flags of the current entry against a range test and a random chance; when a flag bit matches and the position is inside the shot window, it sets a state value, plays a sound through a call and marks the entry as hit, then updates the active flag.
- `draw_moving_target_sprites`: Draws moving target sprites and their trailing strokes at computed positions, advancing their timers, playing a sound effect and spawning a new marker when a random test passes.
- `process_entries_below_threshold`: Repeatedly calls one routine for each list entry whose key is below the argument, advancing the list pointers past each one.
- `spawn_lane_entries_check_hits`: Spawns new list entries in left and right lanes when random tests pass and the state allows, rebuilds the table of entry positions, then checks each entry for a hit within a window and, on a hit, clears the flag and plays a sound effect.
- `draw_periodic_marker_sprites`: Draws marker sprites at fixed positions chosen by a status flag and level counters, using a timing counter so the markers appear on a rhythm, with a third marker drawn when a flag is set.
- `draw_trench_frame_entries`: Draws the trench frame: plots two rows of marker strokes, draws lane markers from a counter, then walks the list of six entries drawing hits and each entry in range through called routines, and rebuilds the list pointers.
- `draw_projected_wireframe_frame`: Projects a wireframe of fifty-seven vertex pairs from stored rotation values into screen coordinates, scaling each vertex by depth, then plots the wireframe segments through called routines.
- `animate_sweep_steps`: Steps an animation parameter from minus 720 up to zero, advancing by forty, twenty or twelve as it passes thresholds, and in each step sets a value from a random routine, draws a frame and waits for a frame to pass.
- `run_frames_until_flag`: Runs frames, each drawing through called routines and waiting for a frame, until a hit flag or a status flag is set; it then clears the sequence state and sets the end flag when no further hit is pending.
- `run_display_loop_until_flag`: Repeats a display and wait cycle, alternating between two display routines according to a level counter, until an input or status flag is set; it then clears a pending flag and returns the status value.
- `return_global_block_address`: Returns the address of a fixed offset within the global data block without reading or writing it.
- `execute_indirect_call_3`: Performs an indirect call to a function pointer retrieved from an offset of a register.
- `clear_table_and_open_libraries`: Zeroes a long block of longwords, records the exec library base in a global, and checks a flag bit in a library structure before calling a library vector.
- `open_library_and_allocate`: Handles library initialization by calling system routines to allocate memory, storing results in global variables, and performing conditional branching based on success checks.
- `stub_return_no_action`: Does nothing and returns immediately.
- `allocate_and_fill_file_record`: Allocates a block sized from a stored index multiplied by six, sets its header fields and writes a four-character tag into it.
- `tiny_move_2`: Small routine of 1 instruction that copies d0 to d5.
- `parse_text_file_tokens`: Splits a text buffer into tokens: whitespace is skipped, double-quoted strings are copied with doubled quotes read as one, and other tokens end at a space, tab, newline or null.
- `copy_string_pad_zeros`: Copies bytes from a source to a destination up to a count or until a null terminator is found, then fills any remaining bytes of the count with zeros.
- `copy_string_pad_zeros_2`: Copies bytes from a source to a destination up to a count or until a null terminator is found, then fills any remaining bytes of the count with zeros.
- `append_string_bounded`: Appends a source string to the end of a destination string, copying up to about 32767 characters and writing a terminating zero when the source ends first.
- `copy_string_with_limit`: Copies bytes from a source pointer to a destination pointer, stopping at a null terminator or when a counter reaches negative one, and ensures a null terminator is written at the next destination byte if the counter expires first.
- `copy_string_to_buffer`: Copies bytes from a source pointer to a destination pointer until a zero byte is copied, including the terminator.
- `multiply_32_bit_values`: Computes the full 64-bit product of two 32-bit values using the cross terms of their 16-bit halves.
- `open_icon_library_for_window`: Opens icon.library by name, finds a window-related structure through a library call, and loads resource 1005 into a field of the window record.
- `format_string_into_buffer`: Stores a destination pointer, passes the argument list on the stack to a formatting routine, and then clears the first byte of the destination buffer.
- `format_into_buffer_short`: Stores a destination pointer in a global, runs a formatting routine that emits characters through the byte-writing callback, then writes a terminating zero at the destination.
- `store_byte_and_advance_pointer`: Writes the low byte of its argument to the global destination pointer, advances that pointer by one and returns the byte.
- `forward_format_call`: Passes its argument and the stack argument block to a formatting routine together with a callback, and returns nothing.
- `invoke_two_subroutines`: A routine consisting of 48 instructions that calls two other routines and returns a 64-bit value.
- `emit_formatted_string`: Walks a format string, passing literal bytes to a character-output callback and expanding each percent conversion.
- `perform_signed_division_2`: Records whether the two signed input registers have opposite signs, calls another routine to do the division, and negates that result when the signs differed.
- `negate_result_if_negative`: Calls another routine, then negates the value it returns when the first input was negative.
- `call_and_return_concatenated`: Calls another routine and returns a 64-bit value built from the original second input and the value the call leaves in its result register.
- `call_self_recursively`: Calls itself and then returns, with no other work, so it would recurse without end if reached.
- `perform_32bit_division`: Divides a 32-bit dividend by a 32-bit divisor.
- `compute_string_length`: Walks a zero-terminated byte string from the given pointer until it reaches the terminating zero, then returns the number of bytes before that terminator.
- `call_routine_and_return`: Calls one other routine and returns without changing any data itself.
- `execute_callback_sequence`: A 21-instruction routine that calls other routines to store a byte from a fixed offset and write a byte to a buffer.
- `store_and_advance_byte`: Reads a byte from a fixed offset of a base register, writes it to a pointer, and advances that pointer.
- `walk_record_array`: Walks an array of 22-byte records from a start address up to a fixed end address, calling another routine with each record's address.
- `reset_buffer_descriptor_state`: Returns a failure value when given no descriptor.
- `reset_buffer_descriptor_inline`: Performs the same reset as its sibling routine but reads the descriptor directly from the address register instead of an argument.
- `write_byte_to_buffer`: Stores a handler routine in a global slot, then writes one byte into a buffer descriptor and returns it.
- `find_free_table_entry`: Scans a table of 22-byte records from a computed base and returns the first record whose flag byte is zero, after clearing its three leading words.
- `claim_free_entry_from_position`: Searches forward from the current record pointer through 22-byte records for one whose flag byte is zero, clears its three leading words and returns it.
- `clear_record_header_words`: Zeroes the first two longwords and the third longword of the record referenced by the address register.
- `initialize_buffer_record`: Initializes a buffer record passed by pointer.
- `release_all_list_nodes`: Walks a singly linked list whose head is held in a global slot, calling a helper with each node and its stored size plus eight.
- `process_record_list_from_pointer`: Walks a singly linked list of records starting at the address held in A2, calling another routine on each record with a size taken from its second longword plus eight.
- `allocate_and_link_node`: Stores a handler routine in a global slot, then allocates a node of the requested size through a helper.
- `forward_low_word_argument`: Forwards the low 16 bits of its argument to another routine and then returns.
- `remove_node_from_list`: Searches a global linked list for the node whose data area matches the argument, unlinks it when found, and passes it to a helper with its stored size plus eight before returning zero.
- `remove_node_from_list_inline`: Searches the global list for the node matching the record in the address register, unlinks it, releases it through a helper using its size plus eight, and returns zero.
- `unlink_node_from_list`: Removes a node from a global linked list by pointing its predecessor, or the list head, at the node's successor.
- `pop_list_head_node`: Sets the head of a global list to the successor of the node in the address register, makes one helper call, and returns zero.
- `invoke_table_entry_handler`: Validates a 16-bit index against a stored table count and checks that the table entry at that index is set.
- `handle_io_result`: Calls another routine and, if the result is zero, calls a second routine to store its return value in a global variable before returning a specific value.
- `return_zero`: An empty routine that simply returns zero.
- `handle_write_error_2`: A 19-instruction routine that calls routines to check a signal mask bit and process write errors.
- `check_signal_mask_bit`: Calls a helper with zero and a mask value, then tests the returned bits against that mask.
- `execute_output_and_callback`: Performs an output operation and then calls a function through a pointer stored in a table.
- `conditionally_call_resource_release`: Compares a byte from a pointer in a2 to a value in d1, and if they are not equal, calls a routine via a pointer stored at a negative offset from a4 before calling release_all_global_resources.
- `release_all_global_resources`: Works through the global resources in turn: it calls a helper for each entry of a counted table and then for the table itself, runs an optional handler, and calls a helper on each stored pointer that is set.
- `release_global_resources_with_supervisor`: Performs the same global sequence as its counterpart: a helper for each table entry and for the table itself, followed by the optional handler and helper calls on the stored pointers that are set.
- `tiny_rte`: Small routine of 1 instruction that returns from the exception.
- `release_paired_buffers`: When a stored primary pointer is unset, it calls a helper with a second stored pointer and a size scaled by four, provided that pointer is set.
- `call_helper_then_release_pointer`: Calls one helper, then passes a stored pointer to a second helper, and returns the value saved in the stack frame.
- `tiny_move_unlk_rts`: Small routine of 3 instructions that copies (a7)+ to d4, then removes the stack frame held in a5, then returns.
- `release_table_entry_by_index`: Validates a 16-bit index against the stored table count and checks that the entry is in use.
- `release_and_clear_entry`: Checks a bit in a 16-bit value, calls a close routine if a condition is met, and clears a pointer in a table.
- `call_close_handler`: Executes an indirect call to a routine located at an offset within a table.
- `call_close`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `call_current_dir`: Wrapper that calls the dos library function CurrentDir and returns its result to the caller.
- `call_delay`: Wrapper that calls the dos library function Delay and returns its result to the caller.
- `call_delete_file`: Wrapper that calls the dos library function DeleteFile and returns its result to the caller.
- `execute_indirect_function`: Fetches a pointer from a nested memory structure and executes the code located at that address.
- `call_input`: Wrapper that calls the dos library function Input and returns its result to the caller.
- `call_io_err`: Wrapper that calls the dos library function IoErr and returns its result to the caller.
- `call_is_interactive`: Wrapper that calls the dos library function IsInteractive and returns its result to the caller.
- `execute_indirect_function_pointer`: Fetches a pointer from a nested structure within a global table and executes the function located at that address.
- `execute_indirect_function_2`: Fetches a function pointer from a nested structure within a data table and executes it.
- `call_open`: Wrapper that calls the dos library function Open and returns its result to the caller.
- `call_output`: Wrapper that calls the dos library function Output and returns its result to the caller.
- `execute_indirect_function_pointer_2`: Retrieves a function pointer from a nested table structure and executes it.
- `execute_indirect_call_4`: Performs an indirect call to a function pointer retrieved through multiple levels of pointer indirection.
- `execute_write_call`: Executes a function call via a pointer located at a specific offset within a data structure.
- `call_write`: Wrapper that calls the dos library function Write and returns its result to the caller.
- `call_library_vector_168`: Library stub: loads a library base from a global variable and calls the library function at offset minus 168 of that base, returning its result to the caller.
- `call_library_vector_108`: Calls a library entry at a fixed offset of minus 108 from a stored library base, passing the caller's registers.
- `call_library_vector_216`: Calls a library entry at a fixed offset of minus 216 from a stored library base, passing the caller's registers.
- `call_library_vector_450`: Calls a library entry at a fixed offset of minus 450 from a stored library base, passing the caller's registers.
- `call_library_vector_414`: Calls one helper in a library at a fixed offset of minus 414 from a stored library base, passing the caller's registers.
- `call_library_vector_414_2`: Calls a library entry at a fixed offset of minus 414 from a stored library base, passing the caller's registers.
- `allocate_cleared_record_block`: Returns zero if an earlier check fails.
- `release_record_block`: Clears the record's marker byte and two longword sentinels, calls another routine on the record's byte field when its pointer field is set, and then frees the record block through a library call.
- `call_library_vector_354`: Calls a library entry at a fixed offset of minus 354 from a stored library base, passing the caller's registers.
- `call_library_vector_330`: Calls a library entry at a fixed offset of minus 330 from a stored library base, passing the caller's registers.
- `call_helper_with_value_48`: Calls one helper, passing its argument together with the constant 48, and returns nothing.
- `forward_argument_to_helper`: Passes its argument to one helper and returns nothing.
- `allocate_typed_record`: Returns zero when the first argument is null.
- `release_typed_record`: Returns zero when its argument is null.
- `call_library_vector_198`: Calls a library entry at a fixed offset of minus 198 from a stored library base, passing the caller's registers.
- `call_library_vector_198_2`: Calls a library entry at a fixed offset of minus 198 from a stored library base, passing the caller's registers.
- `call_library_vector_456`: Library stub: loads a library base from a global variable and calls the library function at offset minus 456 of that base, returning its result to the caller.
- `call_library_vector_294`: Calls a library entry at a fixed offset of minus 294 from a stored library base, passing the caller's registers.
- `call_library_vector_294_2`: Calls a library entry at a fixed offset of minus 294 from a stored library base, passing the caller's registers.
- `call_library_vector_132`: Calls a library entry at a fixed offset of minus 132 from a stored library base, passing the caller's registers.
- `call_library_vector_132_2`: Calls a library entry at a fixed offset of minus 132 from a stored library base, passing the caller's registers.
- `call_library_vector_210`: Calls a library entry at a fixed offset of minus 210 from a stored library base, passing the caller's registers.
- `call_library_vector_210_2`: Calls a library entry at a fixed offset of minus 210 from a stored library base, passing the caller's registers.
- `call_library_vector_336`: Calls a library entry at a fixed offset of minus 336 from a stored library base, passing the caller's registers.
- `call_library_vector_372`: Calls a library entry at a fixed offset of minus 372 from a stored library base, passing the caller's registers.
- `setup_pointer_chain`: Stores the block's own address plus four in its first word, clears its second word, and stores the block's original address in its third word.
- `call_library_vector_444`: Calls a library entry at a fixed offset of minus 444 from a stored library base, passing the caller's registers.
- `call_library_vector_552`: Calls a library entry at a fixed offset of minus 552 from a stored library base, passing the caller's registers.
- `call_library_vector_552_2`: Calls a library entry at a fixed offset of minus 552 from a stored library base, passing the caller's registers.
- `call_library_vector_138`: Library stub: loads a library base from a global variable and calls the library function at offset minus 138 of that base, returning its result to the caller.
- `call_library_vector_174`: Library stub: loads a library base from a global variable and calls the library function at offset minus 174 of that base, returning its result to the caller.
- `call_library_vector_360`: Calls a library entry at a fixed offset of minus 360 from a stored library base, passing the caller's registers.
- `call_library_vector_378`: Calls a library entry at a fixed offset of minus 378 from a stored library base, passing the caller's registers.
- `call_library_vector_306`: Calls a library entry at a fixed offset of minus 306 from a stored library base, passing the caller's registers.
- `call_library_vector_384`: Calls a library entry at a fixed offset of minus 384 from a stored library base, passing the caller's registers.
- `call_library_vector_222`: Library stub: loads a library base from a global variable and calls the library function at offset minus 222 of that base, returning its result to the caller.
- `call_library_vector_270`: Library stub: loads a library base from a global variable and calls the library function at offset minus 270 of that base, returning its result to the caller.
- `call_library_vector_96`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_library_vector_90`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_78`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `initialize_shared_state_and_buffer`: Clears a large block of shared memory and initializes several global variables and pointers.

### Star Wars (1988)(System Breaker)(PD).adf:cat

- `run_numbered_picture_loop`: Program entry point: copies a text argument into a global name buffer of up to 51 characters and appends the literal text 00.pic.
- `signal_task_if_flags_clear`: Signals a task through the library's Signal entry when two flag bits in a global word are both clear, then returns zero.
- `write_packed_iff_picture_body`: Converts a block of 32 16-bit words into bytes, run-length encodes the result with PackBits-style count bytes, and writes it to an open file as an IFF FORM with a BODY chunk.

### Star Wars (1988)(System Breaker)(PD).adf:bootblock

- `boot_allocate_and_launch_block`: Allocates memory through a library call and returns two if that fails.
- `unpack_and_initialize_display`: Copies a value from a global variable to a new location, adds a constant to it, and calls unpack_packbits_stream.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `start_copper_list_display`: Opens the graphics library through a library call and returns one on failure.
- `unpack_packbits_stream`: Decodes a PackBits-style run-length stream into a buffer until a remaining-length counter reaches zero.
- `unpack_packbits_stream_variant`: Decodes a PackBits-style stream from a source pointer into a destination pointer while counting down a total length.
- `tiny_clr_rts`: Small routine of 2 instructions that clears d0, then returns.
- `rotate_eight_byte_entry_fields`: Writes the DMA control register value and decrements a frame counter.

### logged disk load from Star Wars (1988)(System Breaker)(PD).adf boot-block load

- `jump_to_offset_address`: Sets a byte at an offset via a4, performs a conditional branch, writes a word and clears a long at an offset via a1, calls a routine via a6, and finally jumps to an address stored in a global variable plus an offset.
- `return_constant_3`: Returns the constant an address in d0 to the caller without any other effect.
- `return_constant_4`: Returns the constant an address in d0 to the caller without any other effect.
- `initialize_system_resources_2`: Stores two memory addresses into global variables, calls another routine, and if the result is zero, calls two library routines and then updates a pointer in a structure in a0.
- `return_constant_5`: Returns the constant an address in d0 to the caller without any other effect.
- `return_constant_6`: Returns the constant an address in d0 to the caller without any other effect.
- `initialize_audio_and_dma`: Calls two library routines, updates a global variable with the result, and configures DMA and audio hardware registers including AUD0LCH, AUD0LEN, AUD0PER, AUD0VOL, COP1LCH, and COPJMP1.
- `copy_conditional_block`: Loads a 16-bit count from a table at an offset of 1008 from a pointer in a0, then enters a loop that either copies bytes from one memory location to another or performs a different copy operation based on the sign of a byte read from the source, using a second count derived from that byte.
- `transfer_and_decrement_byte`: Negates a byte in d0, moves a byte from the address in a0 to the address in a1, decrements a word in d2, and performs a loop using d0.
- `clear_d0_and_return`: Clears the d0 register and returns immediately.
- `update_linked_list_elements`: Decrements a byte in a global variable and, if it reaches zero, updates it to three and enters a loop that moves elements within a list structure using a counter from a global variable.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_3`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_4`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_5`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_6`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_7`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_15`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_27`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_28`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_16`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_17`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_18`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_29`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_30`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_31`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_19`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_8`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_9`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_32`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_10`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_11`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_20`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_21`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_22`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_33`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_23`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_24`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_25`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_26`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_12`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_27`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_28`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_34`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_29`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_35`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_36`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_37`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_38`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_39`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_30`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_40`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_13`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_31`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_32`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_41`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_33`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_4`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_5`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_14`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_15`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_6`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_16`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_7`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_17`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_18`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_8`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_19`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_20`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_21`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_22`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_23`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_9`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_24`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_10`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_25`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_11`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_26`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_12`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
