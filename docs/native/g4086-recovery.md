# Game 4086 (Jocky Wilson's Darts Challenge): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04086). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 15 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 10 raw-word lines |
| Functions named and described | pass, 342 of 342 named (0 author symbols), 342 of 342 described (149 by rule, 101 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2255 of 2255 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 393120 bytes, 85 functions |
| Independent decoder cross-check (Ghidra against capstone) | 12652 of 12654 instructions identical in start and length, 0 mismatches |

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
| type | 2 | 401 | 2 |
| Wait | 2 | 392 | 12 |
| Disk-Validator | 1 | 386 | 1 |
| Jocky Wilson's Darts Challenge.adf:preferences | 45 | 8675 | 239 |
| Jocky Wilson's Darts Challenge.adf:LOADER | 2 | 39 | 2 |
| Jocky Wilson's Darts Challenge.adf:bootblock | 1 | 10 | 1 |
| Jocky Wilson's Darts Challenge.adf:JOCKYS (raw code file, load address unknown) | 1 | 2751 | 85 |

## Cases handled

- Jocky Wilson's Darts Challenge/Jocky Wilson's Darts Challenge.adf:JOCKYS: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- 1 never-loaded region(s), 393120 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Wait

- `find_max_and_prepare_buffer_2`: Walks a linked list of entries starting from a global pointer at offset 356 of the structure in a2, tracking the maximum value found at an indexed field across all nodes.
- `frag_move_bra_2`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `parse_scoreboard_text_entry`: Parses a scoreboard text entry by reading a base index from the structure in a1, looking up successive bytes from a table indexed through a0, and converting each digit character to its numeric value in a loop.
- `parse_digit_string_from_table`: Reads a base index from the structure in a1, looks up successive bytes from a byte table indexed through a0, and converts each byte between decimal 48 and 57 into a numeric digit by subtracting 48.
- `frag_move_lsl_tst_beq_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then copies the memory at an offset from a1 to the memory at an offset from a1, then jumps to another point in the code.
- `compute_timing_values_from_counter`: Reads a longword from offset 216 of the structure in a1, shifts it right by one bit, and passes it with a constant 30 to a library function via a5.
- `validate_and_decode_score_entry`: Reads a score index from a table using the value at offset 0 of the structure in a1, stores it at offset 220, then validates each digit character in the entry against ASCII ranges (48-57), calling an error routine via a function pointer when invalid.
- `validate_digit_pair_in_buffer`: Reads two bytes from a 4-byte-stride table at a base offset stored in a1, checking whether each byte falls within the ASCII digit range (48 to 57).
- `decode_digits_compute_difference`: Reads pairs of ASCII digit bytes from a table indexed by a counter at offset 220 of the structure in a1, converts them to numeric values by subtracting 48, and stores the results into fields at offsets 236, 224, and 228.
- `delay_loop_with_timed_waits`: Stores 60 into a countdown field at offset 228 of the structure in a1 and 1 into an index at offset 232, then enters a loop that calls through a dispatch table in a5 multiple times per iteration (passing constants such as 50, 1, and 10 with command code 248 in d0) to perform timed waits or screen operations.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.

### Disk-Validator

- `initialize_scoreboard_display`: Formats a two-digit score string into a display buffer by converting a global counter value to ASCII digits, then initializes a bitmask-based scoreboard structure by computing shift amounts, word offsets, and bit masks for each entry in a loop bounded by a count stored at offset 8 of the structure.

### Jocky Wilson's Darts Challenge.adf:preferences

- `parse_startup_command_tail`: Saves the stack pointer, argument length, and argument pointer, then obtains the current task via FindTask.
- `close_library_and_reply_message`: Switches to a saved stack pointer, then closes the library referenced by a global variable if it is non-null by calling CloseLibrary.
- `frag_lea_jsr_rts`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then calls another routine, then loads the address of the memory at an offset from a4 into a0, then calls another routine, then returns.
- `frag_lea_moveq_jsr_move_beq_rts`: Short code fragment that loads the address of a location in the code into a1, then loads 0 into d0, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `initialize_system_preferences`: Saves registers, calls several routines, performs a loop to copy bytes from one table to another, updates several longwords in a structure, and calls multiple routines using pointers from the stack.
- `initialize_preference_system`: Initializes the preference management system by setting up internal structures, loading library vectors, and configuring a task for handling user settings.
- `dispatch_preference_data`: Executes a sequence of subroutine calls, bitwise operations on a global variable, and arithmetic involving a table to manage system resources and data.
- `cleanup_preferences`: The routine performs a sequence of calls to other routines with pointers to global variables and integer arguments, then returns without further processing.
- `iterate_preference_table_entries`: Calls another routine twice with different first arguments, passing a calculated address derived from a global variable and a constant offset as the second argument and the input parameter as the third.
- `decode_input_words`: The routine selects one of two offsets from a base pointer depending on a flag and then loops four times calling another routine with a constant, an index and a word read from the selected offset.
- `decode_input_word`: Checks if a 16-bit value exceeds four and clears the first argument if so, then forwards the arguments to another routine after splitting the third argument into three 4-bit fields.
- `initialize_preference_structures`: The routine builds a table of 112 entries, each 44 bytes, linking each entry to the next and copying six 16-bit fields from a source table into fixed offsets.
- `handle_preferences_input`: Dispatches on a selector taken from a global structure to perform preference-related updates, writing values to global variables and fields, and calling another routine with arguments derived from those globals.
- `process_preference_data`: Saves a2 to the stack, performs several subroutine calls using values from the stack and a table, and uses bitwise operations to test and process data before returning a pointer in a2.
- `update_semaphore_and_table_values`: Calls three different routines to manage state, then performs a series of additions and subtractions using values from multiple tables to update a series of memory locations.
- `process_coordinate_updates`: Performs multiple calculations involving bit shifts and logical operations on values from a structure, calls several subroutines with parameters pushed from the stack, and updates various fields in a structure based on the results.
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
- `calculate_and_store_index`: Calculates a value using several stack-based inputs and bit shifts, stores the result in a location pointed to by a2, and calls another routine with multiple arguments from the stack.
- `decode_parameter_and_update_tables`: The routine extracts nibbles from a word taken from a global table using an input parameter, stores the nibbles in global variables, computes a 32-bit product via a helper, and updates three separate data structures using library calls.
- `process_preference_tables`: Saves registers, performs a series of calls to other routines using values derived from multiple tables and offsets, and includes a loop that decrements a value in d3 and branches back to an earlier instruction.
- `frag_movea_bra_addq_tst_bne_suba_move_r`: Short code fragment that copies the memory at an offset from a7 to a1, then copies a1 to a0, then jumps to another point in the code, then adds 1 to a0, then tests the memory at a0, then branches if the last result was not zero, then subtracts a1 from a0, then copies a0 to d0, then returns.
- `frag_move_jsr_lea_rts`: Short code fragment that copies the memory at an offset from a7 to d0, then copies an address to the stack, then copies d0 to the stack, then copies a fixed memory address to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then returns.
- `calculate_and_call_routines`: Performs a series of arithmetic operations involving multiplication and bit shifts on values from the stack and calls several different routines using a pointer from a table and various stack-passed arguments.
- `apply_preference_masks`: The routine calls another routine repeatedly with arguments derived from a mask in the third parameter and bits of the second parameter, using different constant offsets for each mask bit.
- `return_value_by_param`: Returns zero when the short parameter equals nine and returns eight otherwise.
- `return_value_by_param_2`: Returns zero when the short parameter equals one and returns sixteen otherwise.
- `call_other_routines_with_params`: Calls another routine repeatedly with different combinations of the four short parameters and values derived from a global variable.
- `frag_move_tst_beq_pea_bra`: Short code fragment that copies the memory at an offset from a7 to d0, then tests d0, then branches if the last result was zero, then pushes the address of a fixed memory address onto the stack (4 times in a row), then jumps to another point in the code.
- `call_routine_with_constants`: The routine calls another routine once with four constant short arguments and then returns.
- `calculate_and_store_offsets`: Calculates various offsets using signed multiplication and division, stores bytes into a destination pointed to by a2, and calls another routine multiple times.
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
- `process_table_indices`: Performs arithmetic on a value from a table, calls another routine multiple times based on conditional checks, and eventually calls another routine with three values from the stack.
- `calculate_table_indices`: Performs a series of divisions and arithmetic operations on four input values to calculate and store five bytes into a table at specific offsets.
- `initialize_system_resources`: Calls three different routines with a pointer from the stack, then performs arithmetic to calculate an index into a table and calls a routine using a pointer from that table, followed by two more calls to different routines using values and pointers from the stack.
- `calculate_complex_offsets`: Performs multiple arithmetic operations using signed bytes from various memory locations to update registers, then calls several routines and finally calls another routine with a value derived from subtracting a constant from a register.
- `advance_wrapped_date_fields_2`: Increments a chain of ASCII digit fields (tenths, seconds, minutes) stored as bytes in global variables, resetting each to the character zero when it exceeds its maximum and carrying into the next field.
- `or_immediate_bytes_to_buffer`: Writes five OR-modified bytes through pointer a0 using post-increment addressing with values 40, 32, 32, 24 and 24, then writes two more bytes via pre-decrement addressing with value 24.
- `frag_moveq_cmp_bge_bra`: Short code fragment that loads 30 into d0, then compares d0 with d2, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `advance_wrapped_date_fields`: Tests d4 twice, conditionally advances d2, d3 and d4 with wrapping limits, passes all three values for formatting, restores registers and returns.
- `decrement_wrapped_date_fields_2`: Decrements a set of ASCII-encoded date fields (day, month, year) stored in global variables, wrapping each field when it drops below its minimum: day wraps from 1 to 31, month wraps from 1 to 12 while decrementing the year, and year wraps from 0 to 99.
- `frag_moveq_cmp_bge_bra_2`: Short code fragment that loads 30 into d0, then compares d0 with d2, then branches if the comparison was greater or equal, then loads 30 into d2, then jumps to another point in the code.
- `frag_moveq_move_jsr_bne_cmp_bge_bra`: Short code fragment that loads 4 into d1, then copies d4 to d0, then calls another routine, then copies d0 to d0, then branches if the last result was not zero, then loads 29 into d0, then compares d0 with d2, then branches if the comparison was greater or equal, then loads 29 into d2, then jumps to another point in the code.
- `decrement_wrapped_date_fields`: Limits d2 to 28, wraps d3 below one to 12 while decrementing d4, wraps negative d4 to 99, formats the fields and returns.
- `setup_timer_message`: The routine attempts to allocate a message entry, populates fields of the allocated buffer with parameters and a computed value, and returns a status flag indicating success.
- `manage_preference_task_loop`: Calls two initialization routines with zero arguments, storing results in global pointers; if either fails it calls a cleanup routine and returns.
- `setup_preference_task`: Initializes message ports and adds a task to the system using a global variable as a parameter.
- `cleanup_resources`: The routine conditionally calls another routine based on a bit mask from a global variable, clears several global variables and calls other routines to release resources.
- `send_io_request`: Populates an I/O request structure with a value from the stack, a value from the stack, and a pointer from the stack, then calls a routine to process the request.
- `build_preferences_list`: The routine initializes a few globals, opens a DOS lock on a device and examines its directory entries, copying each name into a temporary buffer and printing it.
- `compare_two_strings_lexicographic`: Takes two string pointers from the stack, walks both bytes comparing them, and returns 1 when the second string ends first or is smaller, otherwise 0.
- `allocate_and_populate_list`: Allocates memory, updates a global pointer to point to the new memory, and enters a loop to copy bytes from a source to the new memory for 30 iterations.
- `free_linked_list_entries`: Iterates through a linked list of memory blocks pointed to by a global variable, freeing each block by calling another routine, and finally resets the global list pointers to zero.
- `validate_preference_data`: Iterates through a loop to compare bytes from two tables and calls another routine to validate a sequence, returning 1 if a condition is met or 0 otherwise.
- `validate_byte_array`: Iterates through a sequence of bytes, comparing them against values in a table and checking a condition at a specific offset, returning 1 if all checks pass.
- `initialize_preference_outputs_2`: Initializes preference output state by writing a player count minus one into two global 16-bit fields, then calls a routine with six arguments derived from a table structure at offsets zero through eight and a computed offset based on the player count.
- `frag_clr_movea_moveq_cmp_bne_jsr_bra`: Short code fragment that clears d2, then copies a fixed memory address to a0, then loads 16 into d0, then compares d0 with the memory at an offset from a0, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_jsr_move_addq_cmpi_bcs_bhi_bra`: Short code fragment that calls another routine, then copies d0 to d2, then copies a fixed memory address to the stack, then calls another routine, then copies d2 to d0, then adds 4 to a7, then compares d0 with 1, then branches if the carry flag is set, then branches if the comparison was higher (unsigned), then jumps to another point in the code.
- `frag_subq_bne_bra`: Short code fragment that subtracts 2 from d0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_pea_jsr_moveq_addq_bra_2`: Short code fragment that pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then loads 0 into d0, then adds 8 to a7, then jumps to another point in the code.
- `frag_pea_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack (2 times in a row), then jumps to another point in the code.
- `frag_movea_move_jsr_addq_beq_bra`: Short code fragment that copies the memory at a2 to a0, then copies the memory at an offset from a0 to the stack, then calls another routine, then copies d0 to a fixed memory address, then adds 4 to a7, then branches if the last result was zero, then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `copy_word_fields`: Copies four 16-bit words from offsets 168, 170, 172, and 174 of the second argument to the same offsets in the first argument.
- `dispatch_preference_menu_actions`: Reads a word at offset 38 of a structure reached through two levels of global pointers, then uses a jump table to dispatch on values from 70 to 79.
- `frag_pea_jsr_moveq_addq_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then calls another routine, then loads 1 into d0, then adds 4 to a7, then jumps to another point in the code.
- `conditionally_reset_global_flag`: The routine checks a global variable and a global byte for specific constant values and, if they match, calls another routine with a constant argument and clears the global variable.
- `frag_move_subq_bne_moveq_bra`: Short code fragment that copies the memory at an offset from a7 to d0, then subtracts 1 from d0, then branches if the last result was not zero, then loads 0 into d0, then jumps to another point in the code.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_move_rts`: Short code fragment that copies the memory at an offset from a7 to d0, then returns.
- `update_port_status`: Calls a routine using a pointer from a2, sets a byte at offset 24 of a structure in a0 to 1, performs several calculations involving a table at a3 and writes results back to a0, then calls another routine and sets a byte at offset 24 of a0 to 255.
- `frag_move_clr_bra`: Short code fragment that copies d2 to the stack, then copies the memory at an offset from a7 to d1, then clears d2, then jumps to another point in the code.
- `frag_addq_move_add_movea_cmp_bhi_tst_bn`: Short code fragment that adds 1 to d2, then copies d2 to d0, then adds d0 to d0, then copies 52 to a0, then compares d1 with an indexed entry from a0, then branches if the comparison was higher (unsigned), then tests d2, then branches if the last result was not zero, then loads 0 into d0, then jumps to another point in the code.
- `decrement_register_value`: Returns the word in the data register minus one, with no other effect.
- `copy_and_modify_table`: Clears a long word at a global address, calls a routine, and then enters a loop that copies words from a table to a destination, potentially updating several global pointers and performing bitwise negation on values from a table at a3.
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
- `load_and_process_file`: Opens a file, reads its contents, and if successful, calls a routine to allocate memory and then calls another routine to process the data.
- `allocate_and_init_message_node`: Allocates a node via the memory routines, fills its type, size, flags and data pointer fields from the arguments, links it into a list or queue, and returns the node pointer.
- `delete_port`: Removes the block from a global list when its stored pointer is non-zero, sets a status byte to 255 and a longword to all ones, frees the signal bit recorded in the block, then frees the 34-byte memory block.
- `setup_message_ports`: The routine calls another routine twice with the first argument and different constants, stores the results, and if either result is zero it calls another routine with the first argument and 1 and returns zero.
- `signal_and_delay_handler`: Checks a pointer in a global variable; if non-zero, it sets a bit in a global variable, calls a routine with a pointer from the global variable, and then calls another routine with a value from a global variable and a pointer from the stack; otherwise, it calls a routine with a value from the stack and then calls another routine with a value from the stack.
- `apply_preference_settings`: Copies 30 bytes from one global table to another, calls an initialization routine, then propagates several word-sized preference values (from offsets in a global data block) into other globals and display or widget structures via repeated helper calls with tag-like constants.
- `dispatch_preference_gadget_events`: Clears a result word, sets a global flag to one, then checks whether the IntuiMessage class at offset 20 of the structure pointed to by a4 equals 64 or 32; if it is 32 it calls another routine and stores the return value.
- `frag_subq_bne_bra_2`: Short code fragment that subtracts 2 from d0, then branches if the last result was not zero, then jumps to another point in the code.
- `validate_and_clear_preference_tables`: Pushes two global addresses onto the stack and calls a validation routine, then calls another routine to check a condition.
- `initialize_preference_tables`: Checks a global flag; if the flag is zero, it loops 30 times copying one byte from a source table into two destination tables at the same index.
- `clear_preference_tables_and_save`: Loops 30 times writing zero bytes into three separate global tables indexed by the loop counter.
- `frag_movea_move_jsr_addq_beq_bra_2`: Short code fragment that copies the memory at a2 to a0, then copies the memory at an offset from a0 to the stack, then calls another routine, then copies d0 to the memory at a4, then adds 4 to a7, then branches if the last result was zero, then jumps to another point in the code.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `copy_preference_table`: Copies several 16-bit and 8-bit values from one structure to another, then enters a loop that copies bytes from one table to another until a counter reaches 30, finally clearing a long value in a global variable.
- `dispatch_preferences_gadget_events`: Reads an IntuiMessage code from offset 38 of the message structure obtained via a global pointer, validates it falls between decimal 45 and 69, then dispatches through a jump table to handle preference gadget events.
- `frag_moveq_bra`: Short code fragment that loads 1 into d0, then jumps to another point in the code.
- `copy_and_negate_preference_values`: Copies three 16-bit words from a source table at offsets 2178, 2214, and 2250 into display variables at offsets 194, 180, and 182, negating each destination value if the corresponding sign byte in a control table equals 45.
- `update_preference_and_check_reset`: Calls a preference handler function pointer with a global value at offset 196 and constant 32, then reads an IntuiMessage code from offset 38 of a structure, subtracts 47, masks the low two bits, and stores the result shifted left by 10 into a global word.
- `toggle_single_bit_preference`: Calls a preference handler function pointer with a global word at offset 196 and constant 8, then reads an IntuiMessage code from offset 38 of a structure pointed to by a global pointer, subtracts 50, masks the lowest bit, and stores the result shifted left by 8 into that same global word.
- `toggle_nine_bit_preference`: Calls a preference handler function pointer with a global word at offset 196 and constant 16, then reads an IntuiMessage code from offset 38 of a structure pointed to by a global pointer, subtracts 52, masks the lowest bit, and stores the result shifted left by 9 into that same global word.
- `toggle_three_bit_preference`: Calls a preference handler function pointer with a global word at offset 196 and constant 2, then reads an IntuiMessage code from offset 38 of a structure pointed to by a global pointer, subtracts 54, masks the low three bits, and stores the result shifted left by 4 into that same global word.
- `toggle_bitfield_via_preference_handler`: Calls a preference handler function pointer twice with a global value at offset 196 and constant 4, toggling bit 7 of that value between calls by reading a word from another structure at offset 38, subtracting 59, masking with 1, and shifting left by 7.
- `copy_preference_bytes_to_two_buffers`: Loops 30 times copying each byte from a source table into two separate destination buffers at offsets 202 and 206 using indexed addressing.
- `copy_value_and_compute_table_entry`: Copies a 16-bit word from a global variable into another global display variable, then reads an index from a third global variable and multiplies it by 44 to compute a byte offset into a table based at a fixed address.
- `copy_record_and_check_word_pair`: Copies a 44-byte word from a global index into a table at a fixed address, calls another routine with the pointer, then checks whether the upper and lower 16-bit halves of a value in a3 are equal and match a specific constant; if so it loads a byte value and adds 127 to d0 before branching to shared code.
- `store_value_and_update_record_entry`: Copies a 16-bit word from offset 2250 of a source table into a display variable at offset 182.
- `frag_moveq_move_cmp_bcc_addq_bra`: Short code fragment that loads 0 into d0, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the carry flag is clear, then adds 1 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then jumps to another point in the code.
- `frag_tst_bls_subq_bra`: Short code fragment that tests a fixed memory address, then branches if the comparison was lower or same (unsigned), then subtracts 1 from a fixed memory address, then jumps to another point in the code.
- `validate_preference_word_pair`: Reads a 32-bit value from the address in a3 and checks whether its upper 16 bits equal its lower 16 bits; if so, it further checks that the upper half equals 53970.
- `toggle_flag_and_validate_pair`: Tests a global byte flag against 1 and a field at offset 20 of a structure against 32, exiting early if either condition is met; otherwise it calls another routine twice with the flag value (setting it to 1 between calls), then checks whether both halves of a value in a3 equal a specific constant and branches to shared code with an adjusted value if they do.
- `validate_preference_word_pair_2`: Tests a global byte flag and exits if zero or if a field at offset 20 of a structure equals 32; otherwise it calls another routine twice with the global byte value, clears that byte, then checks whether the upper and lower 16 bits of the word at a3 are equal and match the constant 41120.
- `initialize_preference_outputs`: Initializes preference indices and masks, replies to a message, configures a grid and selected record, sends five stored settings through indirect calls, dispatches operations and returns zero.
- `initialize_system_resources_2`: Performs a series of calls to various routines using parameters from a table, including several calls that use values derived from a global table and bit-shifted constants.
- `frag_move_moveq_rts`: Short code fragment that copies the memory at an offset from a7 to d0, then loads 0 into d0, then returns.
- `update_display_bounds_high`: Compares global variables to update a specific global value and calls another routine to update display fields.
- `update_display_fields`: The routine calls another routine with a pointer to a global structure and a global variable, stores a global value into a global variable, calls another routine with a global variable and a global value, calls another routine with a global structure and a global variable and a constant, and calls another routine with an offset address and a global structure.
- `update_preference_value`: Compares a word at a memory location to 1; if it is 1, it writes 1 to a different memory location, otherwise it compares a value to a longword in a global variable and, if the value is not lower, writes it to a global variable before calling another routine.
- `update_display_fields_2`: The routine calls another routine with a pointer to a global structure and a global variable, stores a global value into a global variable, calls another routine with a global variable and a global value, calls another routine with a global structure and a global variable and a constant, and calls another routine with an offset address and a global structure.
- `frag_moveq_cmp_ble_move_jsr_rts`: Short code fragment that loads 1 into d0, then compares d0 with a fixed memory address, then branches if the comparison was less or equal, then copies 1 to a fixed memory address, then calls another routine, then returns.
- `update_display_fields_from_preferences`: Calls another routine with a pointer to a global structure and a global variable, stores a 16-bit value from offset 194 into a long at offset 2176 of another structure, calls two more routines passing that value and a sign byte, then computes a record offset by multiplying a global index by 44 and calls a final routine with the resulting address.
- `wait_for_and_dispatch_event`: Calls a routine to wait for an event, then reads a structure from a global pointer at offset 86 of a global base.
- `frag_clr_moveq_movea_cmp_bne_jsr_move_b`: Short code fragment that clears d3, then loads 1 into d2, then copies the memory at a2 to a0, then loads 16 into d0, then compares d0 with the memory at an offset from a0, then branches if the last result was not zero, then calls another routine, then copies d0 to d2, then jumps to another point in the code.
- `handle_preference_selection_event`: Reads a pointer from a2 into a0 and compares the value at offset 20 of that structure against 64 and 32.
- `frag_subq_bne_bra_3`: Short code fragment that subtracts 2 from d0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_pea_jsr_moveq_addq_bra_3`: Short code fragment that pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then loads 0 into d0, then adds 8 to a7, then jumps to another point in the code.
- `frag_pea_bra_2`: Short code fragment that pushes the address of a fixed memory address onto the stack (2 times in a row), then jumps to another point in the code.
- `frag_movea_move_jsr_addq_beq_bra_3`: Short code fragment that copies a fixed memory address to a0, then copies the memory at an offset from a0 to the stack, then calls another routine, then copies d0 to the memory at a2, then adds 4 to a7, then branches if the last result was zero, then jumps to another point in the code.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `copy_and_call_structures`: Copies several 16-bit and 8-bit values from one structure to another using a loop, then calls three different routines.
- `initialize_preference_structures_2`: Initializes and populates preference data structures by copying values from a table and performing iterative processing.
- `dispatch_preference_updates_2`: Dispatches preference updates by selecting a handler from a table based on a value at offset 38 of a structure, then executes a series of subroutines that include setting preference values, managing message queues, and updating signal handlers based on specific range checks of values at offsets 12 and 14 of a structure.
- `frag_movem_move_movea_cmpi_bne_moveq_br`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to d0, then copies 8 to a3, then compares a fixed memory address with 3, then branches if the last result was not zero, then loads 0 into d0, then jumps to another point in the code.
- `process_preference_tables_2`: The routine reads a word from a table using an index, splits it into four nibbles into a global variable and then calls another routine three times with data from three different tables and a computed value.
- `calculate_and_store_offset`: Calculates a value based on three input words from the stack and a constant, stores the result in a memory location pointed to by a calculated address, and calls another routine.
- `set_preference_values`: The routine repeatedly calls another routine with arguments derived from a global variable table and a fixed data table, using the same handler pointer stored in a global variable.
- `call_other_routines_with_constants`: Calls another routine three times with the same arguments derived from a global variable and a constant using a library vector call.
- `execute_conditional_callbacks`: Performs arithmetic on values from the stack to calculate several longwords, then calls various routines multiple times based on conditional checks and loop branches.
- `handle_preference_signal`: The routine calls a library vector function and then loops over a 16 by 16 grid, calling another routine with values derived from two words in a global variable.
- `modify_two_word_bits`: Clears a bit in two consecutive words of a global table selected by the short parameter at stack offset 30, using a mask derived from the byte parameter at offset 26.
- `set_preferences_signal_handler`: The routine configures a signal handler for a preferences structure by invoking another routine with offsets derived from a global variable, checks the returned status, and if a specific condition is met updates the handler with a value obtained from the same helper.
- `apply_preference_masks_to_display`: Saves registers, reads several preference bytes from offsets 198 through 200, extracts high and low nibbles, and passes each nibble-derived value along with a unique bitmask constant (4096, 8192, 16384, 32768, 65536) through a handler function pointer.
- `dispatch_joystick_preference_events`: Clears a result word, then checks whether the IntuiMessage class at offset 20 of the structure pointed to by a4 equals 64 or 32; if it is 32 it calls another routine and stores the return value.
- `frag_subq_bne_bra_4`: Short code fragment that subtracts 2 from d0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_pea_jsr_moveq_addq_bra_4`: Short code fragment that pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then loads 0 into d0, then adds 8 to a7, then jumps to another point in the code.
- `frag_pea_bra_3`: Short code fragment that pushes the address of a fixed memory address onto the stack (2 times in a row), then jumps to another point in the code.
- `frag_movea_move_jsr_addq_beq_bra_4`: Short code fragment that copies the memory at a2 to a0, then copies the memory at an offset from a0 to the stack, then calls another routine, then copies d0 to the memory at a4, then adds 4 to a7, then branches if the last result was zero, then jumps to another point in the code.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `copy_struct_fields`: Copies a 16-bit value from offset 2 of the second argument to offset 2 of the first argument and copies three bytes from offsets 182, 183 and 184 of the second argument to the same offsets in the first argument.
- `dispatch_joystick_button_events`: Reads a command code from offset 38 of a structure pointed to by a global pointer, validates it falls between 94 and 111 inclusive, then jumps through a jump table.
- `frag_moveq_bra_2`: Short code fragment that loads 1 into d0, then jumps to another point in the code, then loads 2 into d0, then jumps to another point in the code.
- `frag_bra_moveq_movem_rts`: Short code fragment that jumps to another point in the code, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `configure_library_vector_settings`: Makes five library vector calls using a base pointer from a global variable, with constants and a value looked up by a table index, stores the table index into a global variable, and returns zero.
- `update_library_vector_flags`: Makes five library vector calls with a base pointer from a global variable and different constants, then ORs a global variable with its own bits masked by 240 and returns zero.
- `frag_move_pea_jsr_addq_rts`: Short code fragment that copies d2 to the stack, then copies the memory at an offset from a7 to d2, then pushes the address of a fixed memory address onto the stack, then copies d2 to the stack, then calls another routine, then adds 8 to a7, then copies the top of the stack to d2, then returns.
- `frag_move_jsr_addq_rts`: Short code fragment that copies d2 to the stack, then copies the memory at an offset from a7 to d2, then copies d2 to the stack, then calls another routine, then adds 4 to a7, then copies the top of the stack to d2, then returns.
- `create_ext_io`: Allocates a cleared memory block of a given size for an I/O request, marks its type, stores its size and attaches it to a port.
- `delete_ext_io`: The routine clears specific fields in the I/O request structure and frees the memory block using the size stored within the structure, performing no operation if the pointer is zero.

### Jocky Wilson's Darts Challenge.adf:LOADER

- `initialize_and_jump_to_loaded_code`: Disables DMA and interrupts by writing to the DMACON and INTENA registers, sets the stack pointer to a fixed address, calls two Exec library functions (SuperState and UserState), then calls a subroutine that loads a file into chip memory.
- `load_file_or_flash_screen`: Opens the dos library, opens a file named JOCKYS with mode 1005 (read), reads up to a fixed address bytes into chip memory at address a fixed address, and closes the file.

### Jocky Wilson's Darts Challenge.adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### Jocky Wilson's Darts Challenge.adf:JOCKYS (raw code file, load address unknown)

- `init_display_and_load_bitplane`: Disables tasks, switches to a temporary stack, sets copper jump and DMA control registers, opens a library by name from a global string pointer, reads a chip-memory address from offset 50 of the returned structure, then copies 21760 longwords from fixed chip memory at address a fixed address into fast RAM at 10240.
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
- `decode_sprite_data_and_read_joystick`: A multi-purpose routine reached by branching.
- `copy_sprite_data_rows`: Selects one of two source base addresses (a fixed address or a fixed address) depending on bit 8 of d1, then copies 21 rows of four interleaved byte planes from the source to the destination pointed to by a1.
- `clear_and_copy_bitplane_data`: Loops 149 times copying longwords from a source computed as an absolute address plus d0 multiplied by 600 to a destination in chip memory at offset 2800 plus d1 multiplied by 40, writing the source longword to offset 0 of the destination and also to offsets 8000 and 16000, while zeroing offset 18000 of each destination.
- `copy_block_and_configure_display`: Loops 200 times copying longwords from a source address to a destination address using pointer post-increment.
- `frag_move_lea_clr_dbra_rts`: Short code fragment that copies 8191 to d0, then loads the address of a fixed memory address into a1, then clears the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `copy_chip_memory_blocks`: Calls another routine, then copies 600 groups of six longwords (24 bytes each) from source address a fixed address to destination 10240 with a 12-byte gap between groups.
- `initialize_player_state_structure`: Loads the address of a structure at a fixed address into a0, clears multiple byte and word fields at various offsets (including offsets 9, 11, 14, 17, 26, 30, 52, 53, 60, 62, and 64), sets bytes at offsets 5-7 to values 124, 150, and 4, calls another routine, then sets offset 8 and 10 to 255, offset 32 to 2, and writes the long value a fixed address at offset 56.
- `copy_display_blocks_and_run_frame`: Loops 20 times copying longwords and words from a source at a fixed address to three separate destination regions in chip memory with stride offsets, clearing padding; then sets up interrupt masks via hardware registers, waits using a decremented counter, and runs a main loop that increments a global byte counter, calls multiple sub-routines for updates, and triggers a delay routine before looping back.
- `frag_move_andi_cmp_bne_dbra_bsr_rts`: Short code fragment that copies the memory at an offset from a5 to d1, then masks d1 with 65280, then compares d0 with d1, then branches if the last result was not zero, then copies 10 to d6, then loops back while counting down d6, then calls another routine, then returns.
- `frag_move_cmpi_btst_rts`: Short code fragment that copies 49160 to the memory at an offset from a5, then compares the memory at an offset from a0 with 70, then tests bit 6 of a fixed memory address, then returns.
- `frag_move_cmp_beq_cmpi_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then copies the memory at an offset from a0 to d1, then compares d1 with d0, then branches if the last result was zero, then copies d0 to the memory at an offset from a0, then compares d0 with 69, then branches if the last result was zero, then returns.
- `run_main_game_frame_cycle`: Initializes hardware and display state, copies sprite data from a fixed address to chip memory via a block-copy routine, then enters a main loop that checks bit 4 of the flag at offset 2 of the structure in a0.
- `initialize_display_text_and_state`: Clears d0 and calls a helper subroutine, then loads two different text addresses with word values 7701 and 7798 respectively, calling a display-writing helper for each.
- `store_display_source_address`: Clears the byte at offset 46 of the structure in a5, stores the longword from d0 into offset 128 of that structure, and clears the word at offset 136.
- `configure_display_from_state`: Calls another routine, clears a buffer at a fixed address via a third routine, then reads byte 46 of the structure in a0, adds 49 to it, and stores the result at global address a fixed address.
- `animate_sprite_frame_from_table`: Reads the low two bits of the byte at offset 0 of the structure in a0.
- `update_sprite_position_bounds`: Stores the constant 4 at offset 7 of the structure in a0, then tests bit 4 of the byte at offset 2; if set it clears offset 10 and extracts the low nibble into offset 8.
- `update_animated_position_from_table`: Tests bit 0 of the byte at offset 0 in the structure pointed to by a0 and returns if set.
- `increment_bcd_clock_counter`: Increments a byte at offset 17 in the structure pointed to by a0 and checks if it reached 50 (decimal).
- `convert_and_store_display_digits`: Returns immediately if reached at entry, otherwise reads bytes from offsets 52, 61, 52 again, and 122 of the structure in a0, calling a conversion routine on each to produce two result bytes in d2 and d3.
- `frag_move_andi_lea_lsr_rts`: Short code fragment that copies d0 to d1, then masks d1 with 15, then loads the address of a fixed memory address into a1, then copies an indexed entry from a1 to d2, then shifts d0 right by 4, then copies d0 to d1, then copies an indexed entry from a1 to d3, then returns.
- `compute_distance_and_select_sprite`: Reads two signed byte coordinates from offsets 5 and 6 of the structure in a0, computes their squared distance, stores a quadrant value at offset 20 and a range category (1 through 5) at offset 19 based on threshold comparisons.
- `advance_throw_animation_and_score`: Decrements a countdown at offset 24 of the structure in a0, reloading it from a table and setting offset 7 each time it reaches zero; while the countdown is nonzero it also decrements a sub-counter at offset 25, adding a value from a second table to the byte at offset 13 when that sub-counter expires.
- `reset_object_state_and_call_helper`: Clears multiple fields in the structure pointed to by a0 including offsets 26, 30, 9, 50, and 62, sets offset 32 to 2 and offsets 5 and 6 to fixed initial values, clears offset 64, calls another routine via bsr, then toggles bit 0 of the byte at offset 42.
- `frag_tst_bne_lea_beq_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not zero, then loads the address of a fixed memory address into a1, then tests the memory at an offset from a0, then branches if the last result was zero, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `check_object_state_and_branch`: Tests the byte at offset 120 of the structure in a0 and branches away if nonzero.
- `process_bcd_score_and_turn`: Performs BCD addition and subtraction on score values stored at offsets 51, 66, 60, 61, 57, 56, and 39 of the structure in a0, then calls a sound or animation routine based on specific score thresholds (96, 256, 320, and 384) before decrementing a turn counter at offset 32.
- `run_nested_delay_loop`: Reads a byte from offset 52 of the structure in a0 into d2, calls another routine with the constant 65024 in d0, then executes a nested loop: an inner loop of 20 iterations controlled by d3 and an outer loop controlled by d2, both using dbra.
- `frag_clr_move_asl_bra`: Short code fragment that clears d0, then copies the memory at an offset from a0 to d0, then shifts d0 left by 1, then copies the memory at an offset from a0 to the memory at an offset from a0, then copies the memory at an offset from a0 to d0, then jumps to another point in the code.
- `subtract_bcd_values_at_index`: Performs a BCD subtraction of two byte pairs indexed by d0 within the structure in a0: subtracts the byte at offset 3d+d0 from offset 39+d0 with borrow, then subtracts the byte at offset 3c from offset 38+d0 with borrow, storing both results back.
- `check_leg_completion_display_score`: Checks whether a flag at offset 64 of the structure in a0 is clear and whether the player index at offset 1 has changed from the stored value at offset 132; if unchanged or the flag is set, it returns.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies 8192 to d0, then calls another routine, then copies 384 to the memory at an offset from a5, then returns.
- `frag_move_bsr_rts_3`: Short code fragment that copies 8192 to d0, then calls another routine, then copies 33664 to the memory at an offset from a5, then returns.
- `configure_display_and_clamp_values`: Calls two setup routines, then reads bytes at offsets 40 and 41 of the structure in a0, clamping each to a maximum of 17 by calling another routine if the value exceeds that threshold.
- `copy_interleaved_bitplane_rows`: Computes a source address from the low byte of d0 offset into an absolute table at a fixed address, then loops 8 times copying three bytes per iteration from that source to three destinations in chip memory pointed to by a2 (at offsets 0, 8000, and 16000), advancing both pointers by 40 each pass.
- `frag_move_andi_bne`: Short code fragment that copies the memory at an offset from a0 to d0, then masks d0 with 3, then branches if the last result was not zero.
- `update_display_register_from_table`: Writes three fixed values to global hardware registers starting at address a fixed address, increments a global counter and wraps it at 28, reads a byte from a table indexed by that counter, shifts it left based on the value at offset 54 of the structure in a0, and writes the result to a word-sized slot in the same register area.
- `copy_chip_bitplane_data`: Calls a helper, then copies chip memory to another region in two loops: the first loop iterates 640 times copying longwords from a source at a fixed address to a destination starting at a fixed address using post-increment pointers with offsets of 8000 and 16000 bytes; the second loop iterates 1360 times with similar strided copies at offsets up to 24000.
- `update_player_turn_state`: Checks bit 4 of the flags byte at offset 2 of the structure in a0; if set, clears the byte at offset 10 and adjusts a signed counter at offset 74 by minus 2 or plus 2 depending on bits 0 and 1 of the flags, clamping at zero and at 84.
- `configure_display_and_initialize_round`: Reads a byte from offset 74 of the structure in a0, adds 126 to it, and combines it with 20 into a packed value that is stored at four offsets (0, 88, 264, and 176) relative to a base address in chip memory, setting or clearing bit 7 for some of those stores.
- `setup_round_and_start_timer`: Calls subroutines to configure display elements based on the game mode byte at offset 16 of the structure in a0, then initializes a timer by storing 300 at offset 48 and calls another routine.
- `format_score_display_digits`: Checks a status byte at offset 14 of the structure in a0; if it equals 2, converts a BCD value from offset 33 into two ASCII digit characters stored to a global variable, replacing a zero with a space.
- `compute_sprite_offset_and_copy_planes`: Reads bytes at offsets 44, 45, and 46 of the structure in a0, selecting an offset value based on whether the byte at offset 54 is zero or one; stores the result at offset 71, then calls another routine three times with that offset and two different word constants to copy sprite plane data.
- `copy_sprite_planes_and_initialize`: Loops 32 times copying three longwords per iteration from a source at a fixed address plus an offset derived from d0, to a destination at another fixed address plus an offset from d1, advancing both pointers by 40 bytes each pass.
- `clear_sprite_planes_and_update_color`: Reads a byte from offset 76 of the structure in a0, uses it to index into a table at 16852, then loops three times clearing four sprite plane words (at offsets 0, 8000, 16000, 24000) for each iteration.
- `update_dart_throw_animation_state`: Manages the dart-throwing animation state machine for an object at offset 76 (a step counter from 0 to 8) using a global table at a fixed address with entries that increment or decrement and wrap between 0 and 27.
- `fill_sprite_data_from_random_and_table`: Increments two counters at offsets 102 and 103 of the structure in a0, reads a byte from address a fixed address indexed by the second counter, adds a computed offset derived from the first counter, masks to four bits, and stores the result into bytes at offsets 86 through 95.
- `frag_cmpi_bne_move_rts`: Short code fragment that compares the memory at an offset from a0 with 4, then branches if the last result was not zero, then copies 16 to the memory at an offset from a0, then returns.
- `iterate_object_subitems_by_priority`: Reads a byte from offset 75 of the structure in a0 and uses it as an index into a lookup table to obtain a starting index stored in d0.
- `check_sprite_pair_collision_flags`: Reads a byte from offset 75 of the structure in a0, uses it to index into a lookup table, then loops downward by 2 checking pairs of bytes at offsets 86 and 87.
- `render_object_sprites_from_pattern_table`: Reads a byte from offset 75 of the structure in a0 and uses it to index into a table at a fixed address, loading a word into d1 and a byte into d2.
- `copy_sprite_pattern_and_call_handler`: Reads a byte from offset 86 of the structure in a0 indexed by d0, multiplies it by 8, then copies eight bytes from a table at a fixed address into a buffer at a fixed address.
- `find_active_pair_and_copy_patterns`: Scans from the index at offset 77 of the structure in a0 looking for an entry at offset 78 that is not negative; once found it stores the index back.
- `initialize_player_turn_state`: Checks whether the current player index at offset 42 of the structure in a0 selects a valid entry (value less than 17) from a table at offset 40, returning otherwise.
- `update_turn_timer_and_cycle`: Decrements a countdown byte at offset 117 of the structure in a0; when it reaches zero, increments a turn counter at offset 118 and if that equals 3 writes two marker bytes into a player-indexed area, clears a flag, sets another byte to one, and calls a subroutine.
- `process_dart_throw_scoring`: Checks a byte at offset 119 of the structure in a0 for nonzero; if set, it reads a player index from offset 32 and a dart value from offset 121, then increments a counter at offset 130 and compares it against a table entry at an indexed position from a global table starting at address 36974.
- `update_score_and_check_turn`: Copies the byte at offset 126 of the structure in a0 to offset 66, then calls three subroutines.
- `redraw_screen_and_copy_display_data`: Calls a helper routine, then copies 1820 rows of four interleaved longwords from a source at a fixed address into chip memory across four bitplane offsets.
- `clear_screen_and_display_bcd_number`: Calls another routine with value 65024, then clears a 16-by-5 grid of bytes across four sprite planes starting at address 10261.
- `clear_display_and_convert_digit`: Calls another routine with a value in d0, then clears bytes at four offsets (0, 8000, 16000, 24000) across a nested loop of 15 outer and 5 inner iterations starting from an absolute address.
- `compose_bitplane_display_data`: Reads an index from offset 42 of the structure in a0, uses it to look up a value at offset 40 plus that index, selects one of two base addresses depending on whether the value is below 9, then loops 33 times combining four longwords from a source table (OR-ing offsets 0, 2448, 4896, and 7344 together) into a mask.
- `frag_move_asl_or_rts`: Short code fragment that copies the memory at a2 to d2, then shifts d2 left by 8, then merges the memory at an offset from a2 into d2, then shifts d2 left by 8, then merges the memory at an offset from a2 into d2, then shifts d2 left by 8, then merges the memory at an offset from a2 into d2, then returns.
- `frag_move_lsr_rts`: Short code fragment that copies d2 to the memory at an offset from a2, then shifts d2 right by 8, then copies d2 to the memory at an offset from a2, then shifts d2 right by 8, then copies d2 to the memory at an offset from a2, then shifts d2 right by 8, then copies d2 to the memory at a2, then returns.
- `copy_bitplane_columns_to_screen`: Reads a byte from offset 116 of the structure in a0, doubles it, and uses it as an index into an absolute source table.
- `build_sprite_word_pairs_from_table`: Loops four times reading two bytes from a table at absolute address with base offset 12268.
- `compute_dart_throw_outcome`: Reads two BCD values from indexed offsets in the structure pointed to by a0, adjusts them with a BCD subtraction helper, and compares the results against thresholds of 2 and 105.
- `frag_clr_addq_lea_move_rts`: Short code fragment that clears d6, then clears d7, then adds 2 to the memory at an offset from a0, then loads the address of a fixed memory address into a1, then copies the memory at an offset from a0 to d6, then copies d6 to d7, then adds 1 to d7, then copies an indexed entry from a1 to d6, then copies an indexed entry from a1 to d7, then returns.
- `convert_bcd_and_copy_display_data`: Masks d6 with 255, splits it into nibbles, multiplies the high nibble by 10, adds the low nibble, and stores the result in d5 (a BCD-to-binary conversion).
- `frag_move_rts_2`: Short code fragment that copies 255 to the memory at an offset from a0, then copies 1 to the memory at an offset from a5, then returns.
- `load_entity_properties_from_tables`: Stores 1 at offset 150 of the structure in a5, saves d0 as a byte at offset 134 of the structure in a0, and looks up a byte from an absolute table indexed by d0 into offset 135.
- `frag_clr_move_cmpi_beq_subq_bne_st_bra`: Short code fragment that clears d0, then copies the memory at an offset from a0 to d0, then compares d0 with 255, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a0, then branches if the last result was not zero, then sets the memory at an offset from a0 to all ones, then copies 1 to the memory at an offset from a5, then jumps to another point in the code.
