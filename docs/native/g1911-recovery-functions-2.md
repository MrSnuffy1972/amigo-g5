# Game 1911 (indiana jones and the fate of atlantis (1992)(lucasarts)(sp)): code recovery summary

## Functions (part 2 of 2)

### Indiana Jones and the Fate of Atlantis (1992)(LucasArts)(Sp)(Disk 01 of 11).adf:atlantis
(continued)

- `process_tile_data_loop_2`: Iterates through a data structure using a global table offset by 38, updating pointers and checking conditions against stack variables.
- `process_tile_table_entries`: Iterates through a table of entries using a global offset, updating pointers and calling another routine based on offset calculations.
- `check_bitmask_table_2`: The routine iterates over 128 bit positions using a counter and an index, merging bytes from a source buffer into a local buffer using bitwise OR if a flag is set, and calling another routine for each set bit.
- `merge_bits_and_dispatch`: The routine clears a local buffer, merges bytes from a source buffer into the local buffer using bitwise OR if a flag is set, and then iterates over 128 bit positions calling another routine for each set bit.
- `merge_byte_arrays_and_call`: Merges bytes from a source buffer into a destination buffer using bitwise OR if a flag is set, then iterates through bits to call another routine when specific bits are active.
- `merge_and_check_bits`: The routine merges bytes from a source buffer into a destination buffer using bitwise OR if a flag is set.
- `check_bitmask_table`: The routine iterates over 128 bit positions using a counter and an index.
- `parse_script_bitfield_stream_3`: Initializes a bitfield table and recursively parses a bytecode stream to update flag states based on conditional opcodes and variable-length integers.
- `parse_script_bitfield_stream_2`: Iterates through a bytecode stream to interpret opcodes that manipulate a global bitfield table, handling conditional flags and recursive calls.
- `parse_script_bitfield_stream`: Iterates through a bytecode stream to interpret opcodes that manipulate a global bitfield table, handling conditional flags and recursive calls to sub-routines.
- `parse_script_bytecode`: Iterates through a bytecode stream, interpreting opcodes to manipulate a bitfield state and control flow.
- `decode_script_byte_stream`: Parses a byte stream using a pointer offset, interpreting opcodes to manipulate a bitfield table or recurse into sub-routines.
- `parse_script_bytecode_2`: Iterates through a bytecode stream, interpreting opcodes to manipulate bitmasks in a global table and recursively calling another routine for nested structures.
- `parse_script_opcodes`: Iterates through a byte stream to decode script opcodes, handling variable-length integers and conditional flags.
- `decode_script_stream`: Iterates through a byte stream to parse script opcodes, handling variable-length integers and conditional flags.
- `parse_script_commands`: Iterates through a script buffer, interpreting opcodes to manipulate state flags and control flow.
- `decode_script_byte_stream_2`: Parses a byte stream using a variable-length integer decoder, interpreting opcodes to manipulate a global bitfield or advance the stream pointer.
- `decode_tilemap_data_19`: Parses a compressed data stream using a pointer offset by 12, interpreting opcodes to populate a global tilemap buffer.
- `decode_script_bitfield_stream`: Parses a bytecode stream to update a global bitfield table, handling variable-length integers, conditional flags, and recursive calls.
- `initialize_imuse_timer_resources`: The routine attempts to open the ciab.resource via Exec.OpenResource and, on success, configures two Imuse Amiga timer structures by writing values into global variables and storing pointers to them and to another routine.
- `reset_flag_and_call_helpers`: The routine clears a byte in a global variable, calls another routine, and if a flag byte in a global variable is non-zero it clears the flag and calls another routine with a constant, a pointer to a global variable and an immediate value.
- `set_atlantis_flag_and_write_bytes`: The routine calls two functions via a global table, sets a bit in a global byte and flag variable, and conditionally calls another routine to derive a byte value.
- `clear_flag_and_reset_state`: The routine checks a global variable and, if non-zero, calls another routine with two arguments and clears a global variable.
- `call_cause`: Library stub: loads its arguments and the exec library base, calls Cause and returns its result to the caller.
- `check_scale_table_flag`: The routine checks two global variables; if the first is non-zero and the second is zero, it sets the second variable, calls another routine twice, and then clears the flag.
- `tiny_moveq_rts_3`: Small routine of 2 instructions that loads 1 into d0, then returns.
- `return_immediately_17`: The routine is empty and returns immediately without executing any instructions or modifying any data.
- `return_without_effect`: The routine consists of a single return instruction and performs no work.
- `do_nothing_stub_6`: The routine is empty and performs no operations.
- `copy_byte_to_table_and_increment`: The routine copies a byte from an input structure at a fixed offset into a global circular table indexed by a global counter, writes a constant word value into another field of the input structure, then increments the global counter with wrap-around at a fixed limit.
- `call_indirect_handler`: The routine loads a handler address from a global variable table and calls the handler indirectly.
- `do_nothing_stub_7`: The routine is empty and performs no operations.
- `return_immediately_18`: This routine is empty and returns immediately without performing any operations or modifying data.
- `check_and_fetch_resource`: The routine calls another routine to obtain a pointer, checks a flag byte in the pointed structure and conditionally calls another routine, then calls another routine with a short value taken from the structure.
- `parse_format_specifier`: Parses a format string for a printf-like operation, handling flags, width, precision, and length modifiers, then retrieves a variable argument from a pointer and converts it to a string buffer using helper routines.
- `parse_format_string`: The routine iterates through a format string character by character until a null terminator is found.
- `check_and_update_state`: The routine calls a function pointer stored in a global variable and, if the call returns zero, it calls a second function pointer from the same global variable, stores the returned word into two locations in a global structure and writes a constant word into another location in that structure, then returns a constant.
- `process_item_table`: The routine reads a count from a global variable and iterates backward through a table of entries.
- `parse_quoted_tokens`: The routine parses a text buffer into up to 32 separate tokens, skipping whitespace and handling quoted strings by inserting a null terminator at each token boundary.
- `dispatch_interrupt_handlers`: Checks a function pointer in a structure and invokes it if present, then calls several other routines based on flags in the structure.
- `invoke_game_state_update`: Calls the main game state update handler routine.
- `convert_string_case`: The routine walks through a null-terminated byte string pointed to by its argument and modifies each character in place.
- `compare_two_byte_arrays`: The routine compares two byte arrays byte by byte while a counter is non-zero, returning the signed difference of the first mismatching bytes.
- `calculate_string_length`: The routine receives a pointer to a zero-terminated byte string and advances a pointer until it finds the terminating zero byte.
- `copy_c_string_2`: The routine copies bytes from a source pointer to a destination pointer until a zero byte is encountered, writing the terminating zero byte as well.
- `copy_string_to_buffer`: The routine finds the terminating zero byte of the destination buffer pointed to by param_1 and then copies bytes from the source pointer param_2 into that location until a zero byte is copied, returning the original destination pointer.
- `skip_flagged_bytes`: The routine increments a byte pointer while the byte at a global table offset by the pointed value has bit 3 set.
- `reverse_integer_string_buffer`: The routine repeatedly calls another routine to generate digits, storing them as ASCII characters into a local buffer.
- `frag_moveq_clr_move_bra`: Short code fragment that loads 97 into d0, then clears d0, then copies the memory at an offset from a7 to d0, then jumps to another point in the code.
- `reverse_engineer`: The routine repeatedly calls another routine, stores a byte from a register through a pointer, and then reverses a 12-byte buffer in place before terminating it with a null byte.
- `frag_clr_move_bra_2`: Short code fragment that clears d0, then copies the memory at an offset from a7 to d0, then jumps to another point in the code.
- `convert_number_to_ascii`: The routine converts an integer parameter into ASCII decimal digits by repeatedly extracting base-128 digits and writing them into a temporary stack buffer, then copies the digits in reverse order into the caller-supplied buffer and terminates the string with a null byte.
- `parse_nibble_or_ascii_integer`: The routine checks a condition to decide between two parsing methods.
- `reverse_nibbles_from_table`: The routine expands a packed nibble value using a global lookup table and reverses the resulting bytes in place.
- `parse_ascii_to_integer_2`: The routine iterates through a null-terminated ASCII string, converting digit characters into an integer value by accumulating the result.
- `parse_ascii_to_integer`: The routine iterates through a null-terminated ASCII string, converting each digit character into an integer value by accumulating the result.
- `increment_counter_store_byte`: The routine increments a 16-bit counter stored in a global variable and then stores a byte from the argument through a pointer held in another global variable.
- `clear_and_fetch_handler`: The routine clears a two-byte field in a global variable, stores a four-byte argument into another field of the same global variable, calls another routine with the argument and a stack slot, then clears the four-byte field and returns the two-byte field.
- `store_registers_to_pointer`: The routine copies the contents of D1, D2, D3, D4, D5, D6, D7, A1, A2, A3, A4, A5 and A6 and the value from the stack into successive entries of the pointer passed in A0, and then returns.
- `set_first_element_and_return_concat`: The routine reads a field from the second argument, forces a zero value to one, stores the first word of the first argument into an element of the first argument, and returns a 32-bit value formed by concatenating the adjusted field with the read word.
- `insert_memory_block`: The routine inserts a memory block into a linked list of blocks managed via a global variable and a global size counter.
- `copy_memory_block_2`: The routine copies a block of bytes from one memory area to another using the count in the third argument.
- `clear_handler_chain`: The routine walks a linked list of handler pointers stored via a global variable and calls another routine for each entry until the list is empty.
- `clear_pending_handler_and_chain_short`: The routine clears a pending handler pointer stored in a global variable by calling another routine with the pointer and its value and then zeroing the global.
- `check_flag_and_return_value`: The routine calls another routine and checks its result; if zero, it returns all bits set.
- `link_list_nodes`: This routine calls another routine to obtain a pointer and, if non-null, initializes fields of the returned block, links it into lists referenced via a global variable and a register-based base address, and returns a pointer offset from the block.
- `absolutize_signed_integer`: The routine receives a signed integer parameter and, if it is negative, replaces it with its negation before returning it.
- `allocate_memory_block`: The routine searches a linked list of memory blocks for one that fits the requested size.
- `iterate_linked_list_and_call`: The routine walks a linked list via a pointer stored in a global variable.
- `check_and_update_state_4`: The routine checks a global flag and if set calls another routine.
- `adjust_file_offset`: The routine clears a flag in a global variable and calls a function through a pointer stored in a global variable.
- `check_flag_and_call_handler`: The routine checks a global variable and, if it is non-zero, calls another routine.
- `compute_fixed_point_product`: The routine takes two 32-bit fixed-point values in registers and returns their product as a 32-bit fixed-point value.
- `normalize_fixed_point_divide_2`: The routine divides a 32-bit dividend in d0 by a 32-bit divisor in d1 using a normalized fixed-point method.
- `normalize_fixed_point_divide`: The routine divides a 32-bit dividend in d0 by a 32-bit divisor in d1 using a normalized fixed-point method.
- `clear_flag_and_lookup_entry`: The routine clears a global word and checks a parameter against a global short and a table entry.
- `check_signal_and_process`: The routine checks for specific signal bits and a non-zero pointer in a global variable, calls a function through that pointer, and if the result is non-zero, clears the pointer and calls another routine.
- `call_check_signal_and_process`: Call stub: calls check_signal_and_process, then returns to its own caller.
- `handle_recursive_undefined`: Returns a zero word when its integer parameter is zero, otherwise calls another routine with the parameter, passes the result to a second routine along with a stack slot, and returns the word stored in that slot.
- `call_indirect_table_entry`: The routine calls a function pointer obtained from a global variable table.
- `call_indirect_handler_2`: The routine calls a function pointer taken from a global variable table.
- `call_library_vector_18`: Library stub: loads a library base from a global variable and calls the library function at offset minus 18 of that base, returning its result to the caller.
- `call_library_vector_6`: Library stub: loads a library base from a global variable and calls the library function at offset minus 6 of that base, returning its result to the caller.
- `call_library_vector_12`: Library stub: loads a library base from a global variable and calls the library function at offset minus 12 of that base, returning its result to the caller.

### Indiana Jones and the Fate of Atlantis (1992)(LucasArts)(Sp)(Disk 01 of 11).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_9`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
