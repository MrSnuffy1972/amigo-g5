# Game 6288 (jocky wilson's darts challenge (1988)(zeppelin)[cr qtx]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06288). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 15 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 10 raw-word lines |
| Functions named and described | pass, 355 of 355 named (0 author symbols), 355 of 355 described (146 by rule, 131 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2255 of 2255 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 393120 bytes, 85 functions |
| Independent decoder cross-check (Ghidra against capstone) | 12653 of 12654 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 636 |
| code | 43658 |
| data | 453799 |
| padding | 4179 |
| unused | 398848 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| type | 2 | 401 | 15 |
| Wait | 2 | 392 | 12 |
| Disk-Validator | 1 | 386 | 1 |
| Jocky Wilson's Darts Challenge (1988)(Zeppelin)[cr QTX].adf:preferences | 45 | 8675 | 239 |
| Jocky Wilson's Darts Challenge (1988)(Zeppelin)[cr QTX].adf:LOADER | 2 | 39 | 2 |
| Jocky Wilson's Darts Challenge (1988)(Zeppelin)[cr QTX].adf:bootblock | 1 | 10 | 1 |
| Jocky Wilson's Darts Challenge (1988)(Zeppelin)[cr QTX].adf:JOCKYS (raw code file, load address unknown) | 1 | 2751 | 85 |

## Cases handled

- jocky wilson's darts challenge (1988)(zeppelin)[cr qtx]/Jocky Wilson's Darts Challenge (1988)(Zeppelin)[cr QTX].adf:JOCKYS: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- 1 never-loaded region(s), 393120 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_turn_state_and_process_input`: Clears several fields in the structure pointed to by a1 (offsets 212, 216, 984, 604, 608, 612, 616) and queries input or game state via repeated calls through a function pointer in a5.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `advance_step_counter_and_check_bounds_2`: Increments the long at offset 220 of the structure in a1, multiplies the value at offset 216 by 4 to index into a byte table pointed to by a0, and reads that byte.
- `read_key_and_dispatch_response`: Computes an index by shifting the long at offset 216 of a1 left by 2 and adding the long at offset 220, reads a byte from that position in the table pointed to by a0, then calls through a5 with command code 236 using a pointer from offset 300 of a2 shifted right by 2.
- `advance_step_counter_and_check_bounds`: Increments the long at offset 220 of the structure in a1, multiplies the value at offset 216 by 4 to index into a byte table pointed to by a0, and compares that byte against the counter; if the counter exceeds the bound it branches away.
- `initialize_game_state_and_load_resources`: Stores 1 at offset 616 of the structure in a2, then repeatedly calls the routine at a5 with d0 set to 228 and various pointers from offsets in a2 (216, 220, 148, 248, 292) as source data.
- `frag_bra_15`: Short code fragment that jumps to another point in the code.
- `frag_move_movea_jsr_jmp`: Short code fragment that copies 228 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `process_input_character_codes_2`: Tests the long at offset 612 of a2 and if nonzero calls through a5 three times with command code 16 to read values from different offsets (296, 216, 148) of a2.
- `process_input_character_codes`: Reads a long from the address in a1 and passes it with d0 set to 16 and a pointer from offset 224 of a2 to the routine at a5.
- `release_allocated_resource_handles`: Tests the long values at offsets 604 and 608 of the structure in a2; if nonzero, passes each value as d1 with d0 set to 12 and pointers from offsets 244/252 or 248/256 in a2 to the routine at a5, releasing paired resources.

### Wait

- `find_max_and_prepare_buffer_2`: Walks a linked list of entries starting from a pointer at offset 356 of the structure in a2, tracking the maximum value found at an indexed field across all nodes.
- `frag_move_bra_2`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `parse_scoreboard_entry_data`: Initializes scoreboard fields at offsets 208 through 232 of the structure in a1, then reads digit characters from an indexed table via a helper routine, converting each to its numeric value and accumulating them into offset 216.
- `parse_digit_string_from_table`: Reads a base index from the structure at a1, looks up a length byte and then individual bytes from the indexed table in a0, converting each byte between decimal 48 and 57 into a numeric digit by subtracting 48.
- `frag_move_lsl_tst_beq_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then copies the memory at an offset from a1 to the memory at an offset from a1, then jumps to another point in the code.
- `compute_timing_intervals_from_counter`: Reads a longword from offset 216 of the structure in a1, halves it, and passes it with a constant of 30 to a library routine via a jump table call.
- `initialize_dart_score_state`: Stores the current player index scaled by four into offset 232 of the structure in a1, clears offsets 224 and 228, then reads a character from a table indexed by that value and compares it to five.
- `validate_score_digits_and_advance`: Checks whether two consecutive bytes at computed offsets in the character buffer pointed to by a0 are both ASCII digits (between 48 and 57); if either fails the check, calls a routine via a function pointer with parameters 3 and 252 after adjusting a4 by 868, then increments a counter at offset 236 of the structure in a1 by one and branches back to an earlier point in the caller's loop.
- `parse_dart_positions_and_draw_grid`: Reads two BCD-encoded digit pairs from a table indexed by a player index at offset 220 of the structure in a1, converts them to decimal values stored at offsets 224 and 228, and calls a display routine with parameters (3, 248) when either value exceeds its threshold (24 or 60).
- `iterate_display_rows_and_columns`: Initializes a row counter to 60 and a column counter to 1 at offsets 228 and 232 of the structure in a1, then loops through rows calling through the dispatch table in a5 with various parameters loaded from pointers stored in a2.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.

### Disk-Validator

- `initialize_dartboard_state`: Initializes dartboard state by converting a numeric value into an ASCII character, storing it alongside another digit in a display buffer at calculated offsets.

### Jocky Wilson's Darts Challenge (1988)(Zeppelin)[cr QTX].adf:preferences

- `parse_command_line_arguments`: Parses a command line by stripping trailing whitespace, splitting tokens on spaces or tabs, handling double-quoted strings with escape sequences for newline and escape characters, and building an argument vector in a global buffer.
- `close_library_and_reply_message`: Closes a library handle stored in a global variable by calling CloseLibrary if it is non-null, then calls Forbid and ReplyMsg on a message pointer from another global variable if that pointer is also non-null, restoring the saved stack frame before returning.
- `frag_lea_jsr_rts`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then calls another routine, then loads the address of the memory at an offset from a4 into a0, then calls another routine, then returns.
- `frag_lea_moveq_jsr_move_beq_rts`: Short code fragment that loads the address of a location in the code into a1, then loads 0 into d0, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `initialize_preference_data`: Initializes several global variables by calling setup routines, copies up to 28 bytes from a table into a buffer at offset 144 and trims trailing spaces, then copies 30 bytes from another table into the buffer at offset 202.
- `initialize_preference_system`: Initializes the preference management system by setting up internal structures, loading library vectors, and configuring a task for handling user settings.
- `initialize_preference_system_2`: Allocates a preference handle via a table pointer, clears bits 0-4 of a global status word, then opens a secondary structure and validates it against the handle's sub-object at offset 50.
- `cleanup_preferences`: The routine performs a sequence of calls to other routines with pointers to global variables and integer arguments, then returns without further processing.
- `iterate_preference_table_entries`: Calls another routine twice with different first arguments, passing a calculated address derived from a global variable and a constant offset as the second argument and the input parameter as the third.
- `decode_input_words`: The routine selects one of two offsets from a base pointer depending on a flag and then loops four times calling another routine with a constant, an index and a word read from the selected offset.
- `decode_input_word`: Checks if a 16-bit value exceeds four and clears the first argument if so, then forwards the arguments to another routine after splitting the third argument into three 4-bit fields.
- `initialize_preference_structures`: The routine builds a table of 112 entries, each 44 bytes, linking each entry to the next and copying six 16-bit fields from a source table into fixed offsets.
- `dispatch_via_jump_table`: Uses a value from a structure to index into a jump table, and if the value is within a specific range, it performs a single byte write and calls another routine.
- `initialize_preference_handlers`: If the second parameter is nonzero, calls another routine with the first parameter.
- `update_semaphore_and_table_values`: Calls three different routines to manage state, then performs a series of additions and subtractions using values from multiple tables to update a series of memory locations.
- `update_control_parameters_from_structure`: Reads multiple fields from a structure passed on the stack, combines pairs of words using shifts and logical operations to compute coordinate or dimension values, then makes four calls through a function pointer to update entries in separate global descriptor structures, followed by three additional subroutine calls passing the original structure and constants.
- `clamp_and_update_control_values`: The routine clamps two signed byte parameters to a range, optionally stores them into a structure and updates two short fields in a structure obtained from another routine.
- `call_library_vector_42`: Library stub: loads a library base from a global variable and calls the library function at offset minus 42 of that base, returning its result to the caller.
- `call_library_vector_66`: Library stub: loads a library base from a global variable and calls the library function at offset minus 66 of that base, returning its result to the caller.
- `call_library_vector_72`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.
- `call_library_vector_90`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_126`: Library stub: loads a library base from a global variable and calls the library function at offset minus 126 of that base, returning its result to the caller.
- `call_library_vector_132`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `call_library_vector_156`: Library stub: loads a library base from a global variable and calls the library function at offset minus 156 of that base, returning its result to the caller.
- `call_library_vector_162`: Library stub: loads a library base from a global variable and calls the library function at offset minus 162 of that base, returning its result to the caller.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_204`: Library stub: loads a library base from a global variable and calls the library function at offset minus 204 of that base, returning its result to the caller.
- `call_library_vector_222`: Library stub: loads a library base from a global variable and calls the library function at offset minus 222 of that base, returning its result to the caller.
- `call_library_vector_228`: Library stub: loads a library base from a global variable and calls the library function at offset minus 228 of that base, returning its result to the caller.
- `call_library_vector_276`: Library stub: loads a library base from a global variable and calls the library function at offset minus 276 of that base, returning its result to the caller.
- `call_library_vector_294`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_324`: Library stub: loads a library base from a global variable and calls the library function at offset minus 324 of that base, returning its result to the caller.
- `call_library_vector_384`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.
- `call_library_vector_396`: Library stub: loads a library base from a global variable and calls the library function at offset minus 396 of that base, returning its result to the caller.
- `call_library_vector_408`: Library stub: loads a library base from a global variable and calls the library function at offset minus 408 of that base, returning its result to the caller.
- `call_forbid`: Library stub: loads its arguments and the exec library base, calls Forbid and returns its result to the caller.
- `call_permit`: Library stub: loads its arguments and the exec library base, calls Permit and returns its result to the caller.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_add_tail`: Library stub: loads its arguments and the exec library base, calls AddTail and returns its result to the caller.
- `call_add_task`: Library stub: loads its arguments and the exec library base, calls AddTask and returns its result to the caller.
- `call_rem_task`: Library stub: loads its arguments and the exec library base, calls RemTask and returns its result to the caller.
- `call_find_task`: Library stub: loads its arguments and the exec library base, calls FindTask and returns its result to the caller.
- `call_wait`: Library stub: loads its arguments and the exec library base, calls Wait and returns its result to the caller.
- `call_signal`: Library stub: loads its arguments and the exec library base, calls Signal and returns its result to the caller.
- `call_alloc_signal`: Library stub: loads its arguments and the exec library base, calls AllocSignal and returns its result to the caller.
- `call_free_signal`: Library stub: loads its arguments and the exec library base, calls FreeSignal and returns its result to the caller.
- `call_add_port`: Library stub: loads its arguments and the exec library base, calls AddPort and returns its result to the caller.
- `call_rem_port`: Library stub: loads its arguments and the exec library base, calls RemPort and returns its result to the caller.
- `call_get_msg`: Library stub: loads its arguments and the exec library base, calls GetMsg and returns its result to the caller.
- `call_reply_msg`: Library stub: loads its arguments and the exec library base, calls ReplyMsg and returns its result to the caller.
- `call_find_port`: Library stub: loads its arguments and the exec library base, calls FindPort and returns its result to the caller.
- `call_close_library`: Library stub: loads its arguments and the exec library base, calls CloseLibrary and returns its result to the caller.
- `call_open_device`: Library stub: loads its arguments and the exec library base, calls OpenDevice and returns its result to the caller.
- `call_close_device`: Library stub: loads its arguments and the exec library base, calls CloseDevice and returns its result to the caller.
- `call_do_i_o`: Library stub: loads its arguments and the exec library base, calls DoIO and returns its result to the caller.
- `call_send_i_o`: Library stub: loads its arguments and the exec library base, calls SendIO and returns its result to the caller.
- `call_abort_i_o`: Library stub: loads its arguments and the exec library base, calls AbortIO and returns its result to the caller.
- `call_open_library`: Library stub: loads its arguments and the exec library base, calls OpenLibrary and returns its result to the caller.
- `call_init_semaphore`: Library stub: loads its arguments and the exec library base, calls InitSemaphore and returns its result to the caller.
- `call_obtain_semaphore`: Library stub: loads its arguments and the exec library base, calls ObtainSemaphore and returns its result to the caller.
- `call_release_semaphore`: Library stub: loads its arguments and the exec library base, calls ReleaseSemaphore and returns its result to the caller.
- `call_attempt_semaphore`: Library stub: loads its arguments and the exec library base, calls AttemptSemaphore and returns its result to the caller.
- `call_dispatch`: Library stub: loads its arguments and the exec library base, calls Dispatch and returns its result to the caller.
- `call_exception`: Library stub: loads its arguments and the exec library base, calls Exception and returns its result to the caller.
- `call_init_code`: Library stub: loads its arguments and the exec library base, calls InitCode and returns its result to the caller.
- `call_init_struct`: Library stub: loads its arguments and the exec library base, calls InitStruct and returns its result to the caller.
- `call_deallocate`: Library stub: loads its arguments and the exec library base, calls Deallocate and returns its result to the caller.
- `call_add_head`: Library stub: loads its arguments and the exec library base, calls AddHead and returns its result to the caller.
- `call_add_tail_2`: Library stub: loads its arguments and the exec library base, calls AddTail and returns its result to the caller.
- `call_rem_task_2`: Library stub: loads its arguments and the exec library base, calls RemTask and returns its result to the caller.
- `call_set_signal`: Library stub: loads its arguments and the exec library base, calls SetSignal and returns its result to the caller.
- `call_wait_2`: Library stub: loads its arguments and the exec library base, calls Wait and returns its result to the caller.
- `call_signal_2`: Library stub: loads its arguments and the exec library base, calls Signal and returns its result to the caller.
- `call_alloc_trap`: Library stub: loads its arguments and the exec library base, calls AllocTrap and returns its result to the caller.
- `call_free_trap`: Library stub: loads its arguments and the exec library base, calls FreeTrap and returns its result to the caller.
- `call_add_port_2`: Library stub: loads its arguments and the exec library base, calls AddPort and returns its result to the caller.
- `store_encoded_value_and_forward`: Stores an encoded word derived from three parameters (one shifted left by eight bits, one by four, plus the third) into a global table indexed by a parameter minus 15, then calls another routine passing all original parameters through.
- `decode_parameter_and_update_tables`: The routine extracts nibbles from a word taken from a global table using an input parameter, stores the nibbles in global variables, computes a 32-bit product via a helper, and updates three separate data structures using library calls.
- `process_preference_grid_entries`: Iterates through three nested loops over multiple data tables indexed by a counter derived from a parameter, extracting word values at offsets multiplied by constants of 10, 6, and 4, adding offset 20 to certain coordinates, and calling drawing or layout subroutines for each entry; when the outer loop counter reaches zero it calls two finalization routines.
- `frag_movea_bra_addq_tst_bne_suba_move_r`: Short code fragment that copies the memory at an offset from a7 to a1, then copies a1 to a0, then jumps to another point in the code, then adds 1 to a0, then tests the memory at a0, then branches if the last result was not zero, then subtracts a1 from a0, then copies a0 to d0, then returns.
- `frag_move_jsr_lea_rts`: Short code fragment that copies the memory at an offset from a7 to d0, then copies an address to the stack, then copies d0 to the stack, then copies a fixed memory address to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then returns.
- `configure_trap_with_computed_offsets`: Adjusts a byte parameter by subtracting 15, then makes several calls to a function pointer loaded from a table, passing computed coordinate pairs derived from the adjusted parameter using multiplications by constants such as 34 and additions of fixed offsets like 43, 46, and 48, after first initializing three values with small constant arguments.
- `apply_preference_masks`: The routine calls another routine repeatedly with arguments derived from a mask in the third parameter and bits of the second parameter, using different constant offsets for each mask bit.
- `return_value_by_param`: Returns zero when the short parameter equals nine and returns eight otherwise.
- `return_value_by_param_2`: Returns zero when the short parameter equals one and returns sixteen otherwise.
- `call_other_routines_with_params`: Calls another routine repeatedly with different combinations of the four short parameters and values derived from a global variable.
- `frag_move_tst_beq_pea_bra`: Short code fragment that copies the memory at an offset from a7 to d0, then tests d0, then branches if the last result was zero, then pushes the address of a fixed memory address onto the stack (4 times in a row), then jumps to another point in the code.
- `call_routine_with_constants`: The routine calls another routine once with four constant short arguments and then returns.
- `format_number_to_ascii_string`: Converts a 16-bit unsigned value into an ASCII decimal string at a character pointer from the caller's parameters, writing a hundreds digit when the value exceeds 99 using a multiplication helper to compute the remainder, then a tens digit when the remainder exceeds 9, optionally inserting a zero-padding character, and finally storing the ones digit followed by a null terminator.
- `divide_32bit_by_16bit_or_shift_divide`: Divides the 32-bit value in d1 by d2 using divu when d2 fits 16 bits, otherwise performs a 16-step shift-and-subtract division, returning quotient and remainder in d0.
- `multiply_32_bit_integers`: The library code computes the 32-bit product of two 32-bit registers using 16-bit partial products.
- `frag_move_bsr_rts`: Short code fragment that copies d2 to the stack, then copies d1 to d2, then copies d0 to d1, then calls another routine, then copies the top of the stack to d2, then returns.
- `frag_move_bsr_rts_2`: Short code fragment that copies d2 to the stack, then copies d1 to d2, then copies d0 to d1, then calls another routine, then copies d1 to d0, then copies the top of the stack to d2, then returns.
- `negate_result_on_flag`: Calls a helper for a value and negates that value when the flag the helper leaves in an address register is nonzero.
- `call_and_negate_on_flag`: Calls a helper, then returns its first result, or the negation of that result when the second result left in an address register is nonzero.
- `frag_movem_move_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to d2, then copies the memory at an offset from a7 to d3, then jumps to another point in the code.
- `iterate_and_process_entries`: The routine loops over a range defined by two registers, building a pointer from a global variable and an index and calling another routine with a constant and that pointer on each iteration.
- `frag_movem_move_bra_2`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to d2, then copies the memory at an offset from a7 to d3, then jumps to another point in the code.
- `iterate_and_clear_entries`: The routine loops over a range defined by two registers, building a pointer from a global variable and an index and calling another routine with a constant, that pointer and an all-ones argument on each iteration.
- `dispatch_preference_updates`: The routine dispatches based on a global selector.
- `format_two_values`: The routine reads a global variable, calls another routine and combines the result with the variable to form two decimal digit pairs, stores the resulting characters into global variables and returns zero.
- `find_and_format_index`: Initializes a counter and reads a global total, then loops over entries calling another routine with computed offsets.
- `format_three_values_as_digits`: Converts three integer parameters into pairs of decimal ASCII digit characters by dividing each by 10 for the tens digit and computing the remainder for the ones digit, then stores six bytes sequentially into a global buffer starting at offset 5192.
- `initialize_system_resources`: Calls three different routines with a pointer from the stack, then performs arithmetic to calculate an index into a table and calls a routine using a pointer from that table, followed by two more calls to different routines using values and pointers from the stack.
- `calculate_and_adjust_display_value`: Reads pairs of ASCII digit characters from multiple global byte locations, converts them to numeric values by subtracting 48 and combining tens and ones digits, then performs conditional arithmetic adding constants such as 31, 28, 30, or 1 based on comparisons and decrements of intermediate counters.
- `increment_date_and_check_month`: Increments a sequence of ASCII digit characters stored across multiple global byte addresses, carrying from ones to tens to higher digits when each exceeds its maximum (57, 53, or 50 decimal).
- `write_constants_to_pointer_fields`: Writes immediate byte values through post-increment and pre-decrement addressing on a0, setting fields at successive offsets to constants 40, 32, 32, 24, 24, and 24.
- `frag_moveq_cmp_bge_bra`: Short code fragment that loads 30 into d0, then compares d0 with d2, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `advance_wrapped_date_fields`: Tests d4 twice, conditionally advances d2, d3 and d4 with wrapping limits, passes all three values for formatting, restores registers and returns.
- `decrement_and_clamp_display_digits`: Decrements a multi-digit decimal counter stored as ASCII bytes across several global locations, borrowing between digits when a digit drops below the character zero.
- `frag_moveq_cmp_bge_bra_2`: Short code fragment that loads 30 into d0, then compares d0 with d2, then branches if the comparison was greater or equal, then loads 30 into d2, then jumps to another point in the code.
- `frag_moveq_move_jsr_bne_cmp_bge_bra`: Short code fragment that loads 4 into d1, then copies d4 to d0, then calls negate_result_on_flag, then copies d0 to d0, then branches if the last result was not zero, then loads 29 into d0, then compares d0 with d2, then branches if the comparison was greater or equal, then loads 29 into d2, then jumps to another point in the code.
- `decrement_wrapped_date_fields`: Limits d2 to 28, wraps d3 below one to 12 while decrementing d4, wraps negative d4 to 99, formats the fields and returns.
- `setup_timer_message`: The routine attempts to allocate a message entry, populates fields of the allocated buffer with parameters and a computed value, and returns a status flag indicating success.
- `manage_system_resources`: Clears two stack slots, calls a routine to obtain a resource handle stored in one global pointer, then conditionally acquires a second resource and allocates a signal mask from bit fields at offset 15 of the first structure and offset 3 of the second.
- `setup_preference_task`: Initializes message ports and adds a task to the system using a global variable as a parameter.
- `cleanup_resources`: The routine conditionally calls another routine based on a bit mask from a global variable, clears several global variables and calls other routines to release resources.
- `send_io_request`: Populates an I/O request structure with a value from the stack, a value from the stack, and a pointer from the stack, then calls a routine to process the request.
- `build_preferences_list`: The routine initializes a few globals, opens a DOS lock on a device and examines its directory entries, copying each name into a temporary buffer and printing it.
- `compare_two_strings_lexicographic`: Takes two string pointers from the stack, walks both bytes comparing them, and returns 1 when the second string ends first or is smaller, otherwise 0.
- `initiate_preferences_buffer`: Allocates a memory block of 64 kilobytes with type flag 34 via an allocation stub, stores the returned pointer into a global variable after writing the previous global value into the new block's first word, then copies 30 bytes from a caller-supplied source buffer into the allocated block starting at offset 4 in a byte-by-byte loop.
- `free_linked_list_entries`: Iterates through a linked list of memory blocks pointed to by a global variable, freeing each block by calling another routine, and finally resets the global list pointers to zero.
- `iterate_table_and_compare`: Clears an index word at a fixed address, then loops over a table of pointers indexed by that counter, calling each pointer's target routine until one returns nonzero.
- `compare_padded_string`: Builds a 30-byte stack buffer filled with spaces and a null terminator, copies up to 29 characters from a global table into it, then compares the buffer byte-for-byte with the input string pointer and returns one on a full match or zero otherwise.
- `setup_display_and_event_loop`: Saves registers, loads a global structure pointer, calls a routine with a value from a global variable, then sets two global words to one less than another global word.
- `frag_clr_movea_moveq_cmp_bne_jsr_bra`: Short code fragment that clears d2, then copies a fixed memory address to a0, then loads 16 into d0, then compares d0 with the memory at an offset from a0, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_jsr_move_addq_cmpi_bcs_bhi_bra`: Short code fragment that calls another routine, then copies d0 to d2, then copies a fixed memory address to the stack, then calls another routine, then copies d2 to d0, then adds 4 to a7, then compares d0 with 1, then branches if the carry flag is set, then branches if the comparison was higher (unsigned), then jumps to another point in the code.
- `frag_subq_bne_bra`: Short code fragment that subtracts 2 from d0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_pea_jsr_moveq_addq_bra_2`: Short code fragment that pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then loads 0 into d0, then adds 8 to a7, then jumps to another point in the code.
- `frag_pea_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack (2 times in a row), then jumps to another point in the code.
- `frag_movea_move_jsr_addq_beq_bra`: Short code fragment that copies the memory at a2 to a0, then copies the memory at an offset from a0 to the stack, then calls another routine, then copies d0 to a fixed memory address, then adds 4 to a7, then branches if the last result was zero, then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `copy_word_fields`: Copies four 16-bit words from offsets 168, 170, 172, and 174 of the second argument to the same offsets in the first argument.
- `dispatch_preference_selector_switch`: Reads a word selector at offset 38 of a structure reached through a global pointer and uses a jump table to branch on values from 70 to 79.
- `frag_pea_jsr_moveq_addq_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then calls another routine, then loads 1 into d0, then adds 4 to a7, then jumps to another point in the code.
- `conditionally_reset_global_flag`: The routine checks a global variable and a global byte for specific constant values and, if they match, calls another routine with a constant argument and clears the global variable.
- `frag_move_subq_bne_moveq_bra`: Short code fragment that copies the memory at an offset from a7 to d0, then subtracts 1 from d0, then branches if the last result was not zero, then loads 0 into d0, then jumps to another point in the code.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_move_rts`: Short code fragment that copies the memory at an offset from a7 to d0, then returns.
- `set_signal_and_store_byte`: Calls another routine twice with arguments derived from a global pointer and a parameter, storing a byte value of one through a pointer at offset 24 before the second call, then stores a byte value of 255 through the same pointer afterward.
- `frag_move_clr_bra`: Short code fragment that copies d2 to the stack, then copies the memory at an offset from a7 to d1, then clears d2, then jumps to another point in the code.
- `frag_addq_move_add_movea_cmp_bhi_tst_bn`: Short code fragment that adds 1 to d2, then copies d2 to d0, then adds d0 to d0, then copies 52 to a0, then compares d1 with an indexed entry from a0, then branches if the comparison was higher (unsigned), then tests d2, then branches if the last result was not zero, then loads 0 into d0, then jumps to another point in the code.
- `decrement_register_value`: Returns the word in the data register minus one, with no other effect.
- `initialize_table_and_copy_data`: Clears a global variable, loops over a table of six entries to allocate memory and copy word data from source records into it, then copies several global values into other globals and inverts a block of 258 words in a global array.
- `free_preference_buffer_block`: Pushes the values one and the preference buffer address onto the stack, calls the memory free routine, discards eight stack bytes and returns.
- `call_open`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_close`: Library stub: loads its arguments and the dos library base, calls Close and returns its result to the caller.
- `call_read`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `call_write`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `call_input`: Library stub: loads its arguments and the dos library base, calls Input and returns its result to the caller.
- `call_output`: Library stub: loads its arguments and the dos library base, calls Output and returns its result to the caller.
- `call_delete_file`: Library stub: loads its arguments and the dos library base, calls DeleteFile and returns its result to the caller.
- `call_rename`: Library stub: loads its arguments and the dos library base, calls Rename and returns its result to the caller.
- `call_lock`: Library stub: loads its arguments and the dos library base, calls Lock and returns its result to the caller.
- `call_un_lock`: Library stub: loads its arguments and the dos library base, calls UnLock and returns its result to the caller.
- `call_examine`: Library stub: loads its arguments and the dos library base, calls Examine and returns its result to the caller.
- `call_ex_next`: Library stub: loads its arguments and the dos library base, calls ExNext and returns its result to the caller.
- `call_date_stamp`: Library stub: loads its arguments and the dos library base, calls DateStamp and returns its result to the caller.
- `call_delay`: Library stub: loads its arguments and the dos library base, calls Delay and returns its result to the caller.
- `frag_movea_move_addq_clr_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to the memory at a0, then adds 4 to the memory at a0, then clears the memory at an offset from a0, then copies a0 to the memory at an offset from a0, then returns.
- `manage_system_files`: Opens and closes files using several library calls, performs a write operation, and conditionally calls a routine to delete a file.
- `write_system_configuration_file`: Attempts to open the file named DEVS:system-configuration for writing using library stubs, writes 232 bytes from an input pointer, and closes the file.
- `allocate_and_init_message_node`: Allocates a node via the memory routines, fills its type, size, flags and data pointer fields from the arguments, links it into a list or queue, and returns the node pointer.
- `delete_port`: Removes the block from a global list when its stored pointer is non-zero, sets a status byte to 255 and a longword to all ones, frees the signal bit recorded in the block, then frees the 34-byte memory block.
- `setup_message_ports`: The routine calls another routine twice with the first argument and different constants, stores the results, and if either result is zero it calls another routine with the first argument and 1 and returns zero.
- `wait_for_signal_completion`: Checks a global pointer for non-zero, sets bit 0 of a global variable, then calls another routine with the pointer and a signal mask derived from a shift of a global byte.
- `initialize_preference_screen`: Copies 30 bytes from a global data table into a display buffer, then initializes preference values by copying stored settings (difficulty, sound volumes, game options) into working variables and formatting them as strings.
- `dispatch_preference_command_2`: Reads the command code at offset 20 of the structure pointed to by a4 and dispatches based on its value: for command 64 or 32 it calls another routine, then branches on the returned result.
- `frag_subq_bne_bra_2`: Short code fragment that subtracts 2 from d0, then branches if the last result was not zero, then jumps to another point in the code.
- `clear_buffers_after_check`: Pushes two addresses onto the stack and calls two subroutines; if the second call returns zero, it loops 30 times writing zero bytes to two separate global buffers indexed by a counter, then returns zero.
- `copy_or_clear_name_buffers`: Tests a global word flag; if zero, it loops 30 times copying bytes from one global buffer to two other global buffers at the same index, otherwise it branches away to a different code path that zeroes three buffers.
- `clear_name_buffers_and_apply`: Loops 30 times writing zero bytes to three separate global buffers indexed by the loop counter.
- `frag_movea_move_jsr_addq_beq_bra_2`: Short code fragment that copies the memory at a2 to a0, then copies the memory at an offset from a0 to the stack, then calls another routine, then copies d0 to the memory at a4, then adds 4 to a7, then branches if the last result was zero, then jumps to another point in the code.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `copy_struct_fields_and_clear_flag`: Copies several word and byte fields at specific offsets between two memory blocks pointed to by its arguments, copies a block of 30 bytes starting at offset 128 from the source to the destination, and clears a global variable.
- `dispatch_preference_command`: Reads a command code at offset 38 of a structure reached through two global pointers, validates it falls between 45 and 69 decimal, then uses a jump table to dispatch to one of several preference-handling cases.
- `frag_moveq_bra_2`: Short code fragment that loads 1 into d0, then jumps to another point in the code.
- `copy_signed_preference_values`: Copies three 16-bit values from source offsets in a global structure to destination offsets, negating each one if the corresponding sign byte at offset 452, 458, or 464 equals decimal 45 (hyphen).
- `cycle_option_and_check_trigger_code`: Sends a global value through a function pointer, then reads a word from a structure at offset 38, subtracts 47, masks with 3, shifts left by 10, and stores the result.
- `toggle_bit_and_update_display`: Pushes a size constant of 8 and a global variable value onto the stack, loads a field at offset 50 from a structure pointed to by a2, and calls through a function pointer in a4.
- `toggle_bit_shift_and_call_twice`: Reads a 16-bit field at offset 38 from a structure pointed to by a global pointer, subtracts 52, masks with 1, and stores the result shifted left by 9 into a global variable.
- `toggle_masked_value_and_display`: Pushes a size constant of 2 and a global variable value onto the stack, loads a field at offset 50 from a structure pointed to by a2, and calls through a function pointer in a4.
- `toggle_bit_and_refresh_display`: Sends the current value at a global offset through a function pointer to update a display field, then reads a word from a structure at offset 38, subtracts 59, masks with 1, shifts left by 7, and stores the result back.
- `copy_bytes_and_refresh_gadgets`: Loops 30 times copying one byte from a source table at offset 5252 to two separate destination tables using indexed addressing.
- `store_value_and_index_table_entry`: Copies a word from one global variable to another.
- `store_value_check_and_compute_code`: Copies a word from one global variable to another, computes an index by multiplying a global counter by 44 using two 16-bit multiplies, adds it to a table base address, and calls another routine with that entry.
- `store_value_and_refresh_gadget`: Copies a 16-bit value from one global offset to another, then computes an index by multiplying a stored word by 44 in two halves and combining the results.
- `frag_moveq_move_cmp_bcc_addq_bra`: Short code fragment that loads 0 into d0, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the carry flag is clear, then adds 1 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then jumps to another point in the code.
- `frag_tst_bls_subq_bra`: Short code fragment that tests a fixed memory address, then branches if the comparison was lower or same (unsigned), then subtracts 1 from a fixed memory address, then jumps to another point in the code.
- `check_packed_value_and_call_handler`: Reads a packed 32-bit value from a global pointer in a3, checks that the upper and lower 16-bit halves are equal and match 54098.
- `toggle_flag_and_dispatch_event`: Checks that a global byte is not 1 and that a field at offset 20 of a structure pointed to by a global pointer is not 32.
- `process_key_and_check_special_code`: Checks if a global byte is nonzero and a structure field at offset 20 is not 32, then calls another routine twice with the byte value and zero while clearing the byte in between.
- `initialize_preference_outputs`: Initializes preference indices and masks, replies to a message, configures a grid and selected record, sends five stored settings through indirect calls, dispatches operations and returns zero.
- `dispatch_multiple_gadget_operations`: Saves registers a2 through a4, reads a parameter word from the stack, and loads a global structure pointer, a helper routine address, and a global index.
- `frag_move_moveq_rts`: Short code fragment that copies the memory at an offset from a7 to d0, then loads 0 into d0, then returns.
- `update_display_bounds_high`: Compares global variables to update a specific global value and calls another routine to update display fields.
- `update_display_fields`: The routine calls another routine with a pointer to a global structure and a global variable, stores a global value into a global variable, calls another routine with a global variable and a global value, calls another routine with a global structure and a global variable and a constant, and calls another routine with an offset address and a global structure.
- `clamp_value_and_update_display`: Loads the address of a global word and checks if it is less than 1; if so, sets it to 1.
- `update_display_fields_2`: The routine calls another routine with a pointer to a global structure and a global variable, stores a global value into a global variable, calls another routine with a global variable and a global value, calls another routine with a global structure and a global variable and a constant, and calls another routine with an offset address and a global structure.
- `frag_moveq_cmp_ble_move_jsr_rts`: Short code fragment that loads 1 into d0, then compares d0 with a fixed memory address, then branches if the comparison was less or equal, then copies 1 to a fixed memory address, then calls another routine, then returns.
- `update_display_fields_3`: Calls a routine with a pointer to a global structure and a global buffer address.
- `wait_for_port_message_event`: Calls a wait function with a signal mask computed by shifting 1 left by the value of a byte at offset 15 of a structure pointed to from a global variable, then branches back into a loop that checks message type fields at offset 20 and dispatches accordingly.
- `frag_clr_moveq_movea_cmp_bne_jsr_move_b`: Short code fragment that clears d3, then loads 1 into d2, then copies the memory at a2 to a0, then loads 16 into d0, then compares d0 with the memory at an offset from a0, then branches if the last result was not zero, then calls another routine, then copies d0 to d2, then jumps to another point in the code.
- `dispatch_preference_update_handler`: Loads a pointer from the address in a2, compares the word at offset 20 of that structure against constants 64 and 32 to select a handler path, calls a subroutine when the type matches 32, optionally passes the pointer to another routine if a register is nonzero, then branches based on whether the returned value is less than, equal to, or greater than 1.
- `frag_subq_bne_bra_3`: Short code fragment that subtracts 2 from d0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_pea_jsr_moveq_addq_bra_3`: Short code fragment that pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then loads 0 into d0, then adds 8 to a7, then jumps to another point in the code.
- `frag_pea_bra_2`: Short code fragment that pushes the address of a fixed memory address onto the stack (2 times in a row), then jumps to another point in the code.
- `frag_movea_move_jsr_addq_beq_bra_3`: Short code fragment that copies a fixed memory address to a0, then copies the memory at an offset from a0 to the stack, then calls another routine, then copies d0 to the memory at a2, then adds 4 to a7, then branches if the last result was zero, then jumps to another point in the code.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `copy_preference_struct_fields`: Copies three word fields at offsets 102, 104, and 106, two byte fields at offsets 100 and 101, and a loop of 36 word entries starting at offset 28 from a source structure in a1 to a destination structure in a0, then conditionally calls another routine when a global byte equals 3, followed by three more calls with fixed global data pointers.
- `initialize_preference_structures_2`: Initializes and populates preference data structures by copying values from a table and performing iterative processing.
- `dispatch_preference_updates_2`: Dispatches preference updates by selecting a handler from a table based on a value at offset 38 of a structure, then executes a series of subroutines that include setting preference values, managing message queues, and updating signal handlers based on specific range checks of values at offsets 12 and 14 of a structure.
- `frag_movem_move_movea_cmpi_bne_moveq_br`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to d0, then copies 8 to a3, then compares a fixed memory address with 3, then branches if the last result was not zero, then loads 0 into d0, then jumps to another point in the code.
- `process_preference_tables`: The routine reads a word from a table using an index, splits it into four nibbles into a global variable and then calls another routine three times with data from three different tables and a computed value.
- `store_computed_word_and_delegate`: Computes a 16-bit value by combining three short parameters through shifts and additions (multiplying one by 256, another by 16, and adding the third), stores it as a word into a global table at an offset derived from the second parameter minus 4, then calls another routine with the first parameter and the second parameter incremented by 4.
- `set_preference_values`: The routine repeatedly calls another routine with arguments derived from a global variable table and a fixed data table, using the same handler pointer stored in a global variable.
- `call_other_routines_with_constants`: Calls another routine three times with the same arguments derived from a global variable and a constant using a library vector call.
- `execute_conditional_callbacks`: Performs arithmetic on values from the stack to calculate several longwords, then calls various routines multiple times based on conditional checks and loop branches.
- `handle_preference_signal`: The routine calls a library vector function and then loops over a 16 by 16 grid, calling another routine with values derived from two words in a global variable.
- `modify_two_word_bits`: Clears a bit in two words of a global variable selected by the short parameter and then sets bits in those words based on the ushort parameter.
- `set_preferences_signal_handler`: The routine configures a signal handler for a preferences structure by invoking another routine with offsets derived from a global variable, checks the returned status, and if a specific condition is met updates the handler with a value obtained from the same helper.
- `configure_preference_screen`: Saves registers, loads a global structure pointer, calls a setup routine with a value from a global variable, then calls another routine with constants 94 and 111 decimal.
- `handle_preference_event_dispatch`: Clears a word register, then checks whether a field at offset 20 of the structure pointed to by a4 equals 64 or 32 decimal.
- `frag_subq_bne_bra_4`: Short code fragment that subtracts 2 from d0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_pea_jsr_moveq_addq_bra_4`: Short code fragment that pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then loads 0 into d0, then adds 8 to a7, then jumps to another point in the code.
- `frag_pea_bra_3`: Short code fragment that pushes the address of a fixed memory address onto the stack (2 times in a row), then jumps to another point in the code.
- `frag_movea_move_jsr_addq_beq_bra_4`: Short code fragment that copies the memory at a2 to a0, then copies the memory at an offset from a0 to the stack, then calls another routine, then copies d0 to the memory at a4, then adds 4 to a7, then branches if the last result was zero, then jumps to another point in the code.
- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `copy_struct_fields`: Copies a 16-bit value from offset 2 of the second argument to offset 2 of the first argument and copies three bytes from offsets 182, 183 and 184 of the second argument to the same offsets in the first argument.
- `dispatch_joystick_port_input`: Reads a command code from offset 38 of a structure pointed to by a global pointer, validates it falls between 94 and 111 inclusive, then jumps through a table to handle the case.
- `frag_moveq_bra`: Short code fragment that loads 1 into d0, then jumps to another point in the code, then loads 2 into d0, then jumps to another point in the code.
- `frag_bra_moveq_movem_rts`: Short code fragment that jumps to another point in the code, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `configure_library_vector_settings`: Makes five library vector calls using a base pointer from a global variable, with constants and a value looked up by a table index, stores the table index into a global variable, and returns zero.
- `update_library_vector_flags`: Makes five library vector calls with a base pointer from a global variable and different constants, then ORs a global variable with its own bits masked by 240 and returns zero.
- `frag_move_pea_jsr_addq_rts`: Short code fragment that copies d2 to the stack, then copies the memory at an offset from a7 to d2, then pushes the address of a fixed memory address onto the stack, then copies d2 to the stack, then calls another routine, then adds 8 to a7, then copies the top of the stack to d2, then returns.
- `delete_std_io`: The routine receives a pointer argument and forwards it unchanged to another routine that deletes an extended I/O. It performs no other work and then returns.
- `create_ext_io`: Allocates a cleared memory block of a given size for an I/O request, marks its type, stores its size and attaches it to a port.
- `delete_ext_io`: The routine clears specific fields in the I/O request structure and frees the memory block using the size stored within the structure, performing no operation if the pointer is zero.

### Jocky Wilson's Darts Challenge (1988)(Zeppelin)[cr QTX].adf:LOADER

- `boot_load_and_jump`: Disables DMA and interrupts by writing to the DMACON and INTENA hardware registers, sets the stack pointer to address 65536, calls SupState from the exec library to enter supervisor mode, then calls another library function with a constant.
- `load_file_or_flash_screen`: Opens the dos library using a filename string from a global buffer, opens that file in read mode, reads up to an address bytes into chip memory at address a fixed address, and closes the file.

### Jocky Wilson's Darts Challenge (1988)(Zeppelin)[cr QTX].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### Jocky Wilson's Darts Challenge (1988)(Zeppelin)[cr QTX].adf:JOCKYS (raw code file, load address unknown)

- `initialize_system_and_load_resources`: Disables tasks, sets DMACON to reset chip state, saves the supervisor stack pointer, switches to a custom stack at address 14000 in chip memory, opens a library by name from a global string, reads its negative size to locate an embedded resource block, copies 21760 longwords from that block into chip memory starting at address 2800, stores the resource pointer, restores DMACON and stack, then re-enables tasks.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code (2 times in a row).
- `frag_bra_10`: Short code fragment that jumps to another point in the code (2 times in a row).
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `decode_sprite_data_commands`: Reads command bytes from a data stream in a1, branching on values such as 255 (end), 254, 253, and 240 to select among several decoding modes.
- `copy_interleaved_sprite_rows`: Selects one of two source base addresses depending on bit 8 of d1, then copies 21 rows of four interleaved byte planes from the source to the destination pointed to by a1.
- `copy_sprite_data_to_chip_memory`: Loops 149 times copying one byte per iteration from three separate planes of a source buffer (offset by 0, 2560, and 5120) into three destination bitplanes in chip memory at offsets 0, 8000, and 16000, zeroing a fourth plane at offset 24000.
- `copy_200_longwords_and_set_registers`: Copies 200 longwords from the source buffer in a0 to the destination in a1, advancing both pointers by one longword each iteration via a loop controlled by d0.
- `frag_move_lea_clr_dbra_rts`: Short code fragment that copies 8191 to d0, then loads the address of a fixed memory address into a1, then clears the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `copy_chip_memory_blocks`: Calls another routine, then copies 600 groups of six longwords each from a fixed source address to a destination at offset 10240 with a 12-byte gap between groups.
- `initialize_state_structure_fields`: Loads the address of a structure at a fixed memory location into a0, clears multiple byte and word fields at various offsets including 9, 11, 14, 17, 26, 30, 52, 53, 60, 62, and 64.
- `copy_sprite_data_blocks`: Clears the byte at offset 64 of the structure in a0, then loops 20 times copying interleaved longword and word blocks from a source table at chip memory address a fixed address to a destination at 10240 with a stride of 40 bytes per iteration and a source stride of 28 bytes, clearing the last longword and word of each block.
- `frag_move_andi_cmp_bne_dbra_bsr_rts`: Short code fragment that copies the memory at an offset from a5 to d1, then masks d1 with 65280, then compares d0 with d1, then branches if the last result was not zero, then copies 10 to d6, then loops back while counting down d6, then calls another routine, then returns.
- `frag_move_cmpi_btst_rts`: Short code fragment that copies 49160 to the memory at an offset from a5, then compares the memory at an offset from a0 with 70, then tests bit 6 of a fixed memory address, then returns.
- `frag_move_cmp_beq_cmpi_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then copies the memory at an offset from a0 to d1, then compares d1 with d0, then branches if the last result was zero, then copies d0 to the memory at an offset from a0, then compares d0 with 69, then branches if the last result was zero, then returns.
- `run_turn_state_machine`: Processes the current turn by calling multiple helper routines to initialize state, update sprite positions, and manage display fields on a structure in a0.
- `initialize_object_display_fields`: Clears d0 and calls three helper routines in sequence, passing string addresses from fixed locations along with word constants.
- `store_text_pointer_and_clear`: Stores the longword value from d0 into offset 128 of the structure pointed to by a5, clears the word at offset 136, and zeroes the byte at offset 46.
- `configure_display_from_state_byte`: Calls another routine, clears a buffer at a fixed address via a third routine, then reads byte 46 of the structure in a0, adds 49 to it, and stores the result at a global address.
- `advance_animation_frame_counter`: Tests the low two bits of the byte at offset 0 of the structure in a0.
- `update_sprite_position_and_direction`: Stores 4 at offset 7 of the structure in a0, then tests bit 4 of the byte at offset 2; if set, it clears offset 10, masks the low nibble into offset 8, and based on bits 0 through 3 of offset 8, either decrements or increments the bytes at offsets 6 and 5 within bounded ranges (52 to 232 for offset 6, 29 to 220 for offset 5).
- `update_position_from_table`: Tests bit 0 of the byte at offset 0 in the structure pointed to by a0 and returns if set.
- `increment_bcd_clock_counter`: Increments a byte at offset 17 in the structure pointed to by a0 and checks if it reached 50.
- `convert_and_store_display_digits`: Returns immediately if reached at entry.
- `frag_move_andi_lea_lsr_rts`: Short code fragment that copies d0 to d1, then masks d1 with 15, then loads the address of a fixed memory address into a1, then copies an indexed entry from a1 to d2, then shifts d0 right by 4, then copies d0 to d1, then copies an indexed entry from a1 to d3, then returns.
- `compute_distance_and_select_sprite`: Reads two signed byte coordinates from offsets 5 and 6 of the structure in a0, computes their squared distance, stores a quadrant value at offset 20 and a range category from 1 through 5 at offset 19 based on threshold comparisons.
- `advance_throw_animation_state`: Decrements a countdown at offset 24 of the structure in a0, reloading it from a table and setting offset 7 from another table when it reaches zero; also adds a table-sourced value to offset 13 if that offset is below 44.
- `reset_object_state_and_call_helper`: Clears multiple fields in the structure pointed to by a0 including offsets 26, 30, 9, 50, and 62, sets offset 32 to 2 and offsets 5 and 6 to fixed initial values of 124 and 150 respectively, clears offset 64, calls another routine via bsr, then toggles bit 0 of the byte at offset 42.
- `frag_tst_bne_lea_beq_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not zero, then loads the address of a fixed memory address into a1, then tests the memory at an offset from a0, then branches if the last result was zero, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `check_object_state_and_select_table`: Tests the byte at offset 120 of the structure in a0 and branches away if nonzero.
- `process_bcd_score_update`: Performs BCD addition of two bytes at offsets 51 and 66 of the structure in a0, then subtracts stored BCD values from offset 39 plus an index derived from offset 42 using SBCD.
- `delay_loop_and_process_state`: Reads a byte at offset 52 of the structure in a0, uses it as an outer loop count calling a helper with value 65024 and an inner delay loop of 20 iterations.
- `frag_clr_move_asl_bra`: Short code fragment that clears d0, then copies the memory at an offset from a0 to d0, then shifts d0 left by 1, then copies the memory at an offset from a0 to the memory at an offset from a0, then copies the memory at an offset from a0 to d0, then jumps to another point in the code.
- `subtract_bcd_values_at_index`: Performs a BCD subtraction of two byte pairs indexed by d0 within the structure in a0: subtracts the byte at offset 3d+d0 from offset 39+d0 with borrow, then subtracts the byte at offset 3c from offset 38+d0 with borrow, storing both results back.
- `check_leg_completion_display_score`: Checks whether a flag at offset 64 of the structure in a0 is clear and whether the player index at offset 1 has changed from the stored value at offset 132; if unchanged or the flag is set, it returns.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies 8192 to d0, then calls another routine, then copies 384 to the memory at an offset from a5, then returns.
- `frag_move_bsr_rts_3`: Short code fragment that copies 8192 to d0, then calls another routine, then copies 33664 to the memory at an offset from a5, then returns.
- `configure_display_and_clamp_values`: Calls two setup routines, then reads bytes at offsets 40 and 41 of the structure in a0, clamping each to a maximum of 17 by calling another routine if the value exceeds that threshold.
- `copy_sprite_planes_from_rom`: Computes a source address by subtracting 17 from the byte in d0 and adding it to a fixed base, then loops 8 times copying three bytes per iteration from that source into three chip-memory bitplanes at offsets 0, 8000, and 16000 from a2, advancing both pointers by 40 each pass.
- `frag_move_andi_bne`: Short code fragment that copies the memory at an offset from a0 to d0, then masks d0 with 3, then branches if the last result was not zero.
- `write_sprite_word_to_chip_memory`: Writes fixed values to three global word locations, increments a global counter and wraps it at 28.
- `copy_bitplane_and_font_data`: Calls a helper routine, then copies chip memory blocks in two loops: the first iterates 640 times copying three longwords per iteration from a source at offset 5ed80 to destinations starting at 2800 and 3200, and the second iterates 19 times copying word pairs from a table at 71a90 into a structure at 18280 with stride 40.
- `update_animation_frame_counter`: Checks bit 4 of the flags byte at offset 2 of the structure in a0; if clear, it toggles a state byte at offset 10 and branches to additional animation logic.
- `compute_chip_addresses_from_byte`: Reads a byte from offset 74 of the structure in a0, adds 126 to it, and uses the result shifted left by 24 bits combined with the value plus 20 shifted left by 8 bits to form a 32-bit address stored at a global location.
- `initialize_round_and_load_sprites`: Calls several subroutines to set up display state, then checks the byte at offset 16 of the structure in a0 against 3; if equal it sets a global byte to 255 and loads sprite data from one table address, otherwise it selects among three different sprite table addresses based on whether offset 16 is zero, one, or another value.
- `format_and_display_leg_score`: Calls another routine, then checks the state byte at offset 14 of the structure in a0; if it equals 2, it performs BCD adjustment on the value at offset 33 minus 1 and writes two ASCII digit characters to global variables, replacing a zero tens digit with a space.
- `select_offset_and_copy_bitplanes`: Reads bytes at offsets 44, 45, and 46 of the structure in a0, selecting one based on whether the byte at offset 54 is zero or one, adding a small constant to each candidate value, then stores the result at offset 71.
- `copy_bitplane_data`: Loops 32 times copying three longwords per iteration from a source table at an offset derived from d0 to a destination buffer at an offset derived from d1, advancing both pointers by 40 bytes each pass.
- `clear_sprite_planes_and_update_color`: Reads a byte from offset 76 of the structure in a0, uses it to index into a table at a fixed address, then loops three times clearing four sprite plane words at offsets 0, 8000, 16000, and 24000 for each iteration advancing by 40 bytes.
- `update_dart_throw_state`: Updates the throw state for an object by decrementing or incrementing a counter at offset 76 using a table at a fixed address, then copies eight bytes from that table into a buffer indexed by the value at offset 77.
- `fill_sprite_data_from_random_and_table`: Increments two counters at offsets 102 and 103 of the structure in a0, reads a byte from address a fixed address indexed by the second counter, adds a computed offset derived from the first counter masked to three bits shifted left and ORed with 1, masks the result to four bits, and stores it into bytes at offsets 86 through 95.
- `frag_cmpi_bne_move_rts`: Short code fragment that compares the memory at an offset from a0 with 4, then branches if the last result was not zero, then copies 16 to the memory at an offset from a0, then returns.
- `search_object_pattern_table_downward`: Reads a byte from offset 75 of the structure in a0 and uses it as an index into a lookup table to obtain a starting value stored in a global variable.
- `check_sprite_pair_collision_flags`: Reads a byte from offset 75 of the structure in a0, uses it to index into a lookup table, then loops downward by 2 checking pairs of bytes at offsets 86 and 87.
- `render_object_sprites_from_pattern_table`: Reads a byte from offset 75 of the structure in a0 and uses it to index into a table at a fixed address, loading a word into d1 and a byte into d2.
- `copy_sprite_pattern_and_call_handler`: Reads a byte from offset 86 of the structure in a0 indexed by d0, multiplies it by 8, then copies eight bytes from a table at a fixed address into a buffer at a fixed address.
- `find_active_pair_and_copy_patterns`: Scans from the index at offset 77 of the structure in a0 looking for an entry at offset 78 that is not negative; once found it stores the index back.
- `process_turn_state`: Checks if the turn index at offset 42 of the structure in a0 is valid against a limit, then initializes fields including offsets 104 through 131 and loads data from a table into offsets 124 and 125.
- `decrement_turn_timer_advance_phase`: Decrements a countdown byte at offset 117 of the structure in a0; if it reaches zero, increments a phase counter at offset 118.
- `apply_hit_score_and_update_timer`: Checks a flag byte at offset 119 of the structure in a0; if set, it reads a target index from offset 121, increments a counter at offset 130, and compares it against a lookup table entry.
- `update_score_and_check_turn`: Copies the byte at offset 126 of the structure in a0 to offset 66, then calls three subroutines.
- `redraw_screen_and_copy_display_data`: Calls a helper routine, then copies 1820 rows of four interleaved longwords from a fixed source into chip memory across four bitplane offsets.
- `clear_display_and_convert_digit`: Calls another routine with a value in d0, then clears bytes at four offsets (0, 8000, 16000, 24000) across a nested loop of 15 outer and 5 inner iterations starting from an absolute address.
- `clear_screen_and_format_single_digit`: Calls another routine with a value in d0, then clears bytes at four offsets (0, 8000, 16000, 24000) across a nested loop of 15 outer and 5 inner iterations starting from an absolute address.
- `compose_bitplane_display_data`: Reads an index from offset 42 of the structure in a0, uses it to look up a value at offset 40 plus that index, selects one of two base addresses depending on whether the value is below 9, then loops 33 times combining four longwords from a source table (OR-ing offsets 0, 2448, 4896, and 7344 together) into a mask.
- `frag_move_asl_or_rts`: Short code fragment that copies the memory at a2 to d2, then shifts d2 left by 8, then merges the memory at an offset from a2 into d2, then shifts d2 left by 8, then merges the memory at an offset from a2 into d2, then shifts d2 left by 8, then merges the memory at an offset from a2 into d2, then returns.
- `frag_move_lsr_rts`: Short code fragment that copies d2 to the memory at an offset from a2, then shifts d2 right by 8, then copies d2 to the memory at an offset from a2, then shifts d2 right by 8, then copies d2 to the memory at an offset from a2, then shifts d2 right by 8, then copies d2 to the memory at a2, then returns.
- `copy_bitplane_columns_to_screen`: Reads a byte from offset 116 of the structure in a0, doubles it, and uses it as an index into an absolute source table.
- `build_sprite_word_pairs_from_table`: Loops four times reading two bytes from a table at an absolute address, subtracts 5 from the second byte and shifts it left by 8 to form a word with offset added, increments and halves the first byte setting bit 0 if odd.
- `compute_dart_throw_outcome`: Computes the difference between the current and target leg scores stored at offsets 56/60 and 57/61 of the structure in a0, indexed by a player index from offset 42, then selects a result byte from one of two lookup tables based on whether the score difference is below a threshold.
- `frag_clr_addq_lea_move_rts`: Short code fragment that clears d6, then clears d7, then adds 2 to the memory at an offset from a0, then loads the address of a fixed memory address into a1, then copies the memory at an offset from a0 to d6, then copies d6 to d7, then adds 1 to d7, then copies an indexed entry from a1 to d6, then copies an indexed entry from a1 to d7, then returns.
- `initialize_round_state`: Checks a state byte at offset 53 of the structure in a0, and if not equal to 2, copies a large block of data from a fixed source address to a destination using a loop of 1741 iterations with stride-7000 offsets, then calls several sub-routines to decompress or load additional data into memory at offset 33664 from the base in a5.
- `frag_move_rts_2`: Short code fragment that copies 255 to the memory at an offset from a0, then copies 1 to the memory at an offset from a5, then returns.
- `load_entity_properties_from_tables`: Stores 1 at offset 150 of the structure in a5, saves d0 as a byte at offset 134 of the structure in a0, and looks up a byte from an absolute table indexed by d0 into offset 135.
- `frag_clr_move_cmpi_beq_subq_bne_st_bra`: Short code fragment that clears d0, then copies the memory at an offset from a0 to d0, then compares d0 with 255, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a0, then branches if the last result was not zero, then sets the memory at an offset from a0 to all ones, then copies 1 to the memory at an offset from a5, then jumps to another point in the code.
