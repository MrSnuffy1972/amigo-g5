# Game 1114 (tv sports basketball (1990)(cinemaware)[cr pna]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01114). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1827184 top-level bytes in 55 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 29 of 29 units identical (bytes and relocations), 10 raw-word lines |
| Functions named and described | pass, 1015 of 1015 named (0 author symbols), 1015 of 1015 described (329 by rule, 481 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 4259 of 4259 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 400361 bytes, 2 functions |
| Independent decoder cross-check (Ghidra against capstone) | 21831 of 21831 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 626671 |
| code | 73826 |
| data | 766128 |
| padding | 12911 |
| unused | 347648 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| More | 19 | 2321 | 79 |
| Type | 2 | 434 | 15 |
| Assign | 2 | 435 | 7 |
| EndCLI | 2 | 208 | 3 |
| Dir | 2 | 764 | 35 |
| Echo | 2 | 241 | 10 |
| Lab | 1 | 2 | 1 |
| Execute | 2 | 117 | 2 |
| Copy | 2 | 1436 | 72 |
| Makedir | 2 | 211 | 4 |
| CD | 2 | 494 | 12 |
| EndIf | 1 | 2 | 1 |
| If | 2 | 480 | 17 |
| IconX | 12 | 806 | 37 |
| Disk-Validator | 1 | 386 | 1 |
| paranoimia | 2 | 83 | 3 |
| TV Sports Basketball (1990)(Cinemaware)[cr PNA](Disk 1 of 2).adf:bb | 3 | 8495 | 448 |
| TV Sports Basketball (1990)(Cinemaware)[cr PNA](Disk 1 of 2).adf:bootblock | 1 | 11 | 1 |
| TV Sports Basketball (1990)(Cinemaware)[cr PNA](Disk 2 of 2).adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 120 | 120 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 492 | 11 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3621 | 114 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1071 | 15 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| TV Sports Basketball (1990)(Cinemaware)[cr PNA](Disk 1 of 2).adf:pgame.BOLT (raw code file, load address unknown) | 1 | 0 | 0 |
| TV Sports Basketball (1990)(Cinemaware)[cr PNA](Disk 2 of 2).adf:Fluff.BOLT (raw code file, load address unknown) | 1 | 95 | 2 |
| TV Sports Basketball (1990)(Cinemaware)[cr PNA](Disk 2 of 2).adf:pgame.BOLT (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- extended reference run ignored: it does not re-execute 5 of the 4311 PCs the canonical run logged (4306 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- runtime segment an address: 48 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 183 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 522 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 702 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 7 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 2 first-run image unit(s) in 1 version group(s); 100 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- tv sports basketball (1990)(cinemaware)[cr pna](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA](Disk 1 of 2).adf:S/paranoimia: ByteKiller 1.3 (xfd) stream found by ancient scan (6920 -> 12322 bytes) but only 0 of 5 sampled windows are in reference RAM: not used
- tv sports basketball (1990)(cinemaware)[cr pna](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA](Disk 1 of 2).adf:pgame.BOLT: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- tv sports basketball (1990)(cinemaware)[cr pna](disk 2 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA](Disk 2 of 2).adf:Fluff.BOLT: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- tv sports basketball (1990)(cinemaware)[cr pna](disk 2 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA](Disk 2 of 2).adf:pgame.BOLT: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate
- 3 never-loaded region(s), 400361 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### More

- `initialize_structure_from_globals`: Fetches a pointer from a global variable and stores the D0 register value and an address stack parameter into consecutive fields of the pointed structure, then branches to 20 if that pointer is null.
- `restore_patch_state`: Reads a pointer from a global variable, stores the parameter at offset negative eight of the pointed structure, and conditionally invokes cleanup callbacks from a table while writing different marker values to offset negative twelve before returning the previously stored parameter.
- `load_and_initialize_file_data`: Allocates a structure from a global pool, initializes its fields, and reads a file header to populate metadata.
- `iterate_table_with_function`: Loops four times, each time passing a pointer from offset 16 of the structure and the next four-byte value from a table to another routine, then returns.
- `validate_input_buffer`: Calls a routine twice with arguments derived from the input pointer, then scans up to 79 bytes checking each value against several allowed ranges and returns 1 if all pass or 0 if the counter exceeds 79.
- `process_input_byte_and_update_state`: Sets a flag at offset 60 of the structure to one and clears offset 94, then repeatedly calls a routine with the pointer at offset 12 and the value an address until it returns non-zero.
- `dispatch_entity_actions`: Checks a longword at offset 60 of a structure in a2; if non-zero, it calls a flag dispatcher and an entity updater, otherwise it calls a text window drawer and another routine via a pointer at offset 52 of a2.
- `call_sequence_and_return`: Calls a routine with a pointer to a global variable, calls a routine with no arguments, then invokes a function pointer loaded from a register before returning.
- `initialize_structure_fields_2`: Stores one at offset 60 of the structure in param_1 and stores zero at offset 94, then calls another routine with the value at offset 52 and stores the returned value at offset 76.
- `update_entity_and_increment_counter`: Calls another routine twice with arguments derived from the parameter block, stores the second result into the field at offset 68, and when the flag at offset 4 is zero it increments the short at offset 40 of the pointed-to structure.
- `parse_buffer_content`: Calls a routine twice to compute a length, then loops through the input stopping at a newline or form-feed character, and if a form-feed is found writes a caret and L, replaces the character with a caret, and sets a flag before returning the count.
- `process_entity_list`: Computes a loop limit from the byte at offset 100 and offset 96 of the structure in param_1, then loops calling another routine with the pointer at offset 16 and a global variable slot, followed by another routine with the global variable and the structure.
- `handle_search_loop`: Selects a global variable from a flag in the parameter block, performs several setup calls, then loops calling another routine until it returns nonzero, returning one when the search succeeds and zero otherwise.
- `initialize_handler`: Performs a sequence of calls using arguments from the parameter block and a global variable, makes an extra call when the flag at offset 4 is nonzero, and returns the result of one of those calls.
- `check_flag_and_call`: Calls another routine with two arguments, then checks a short value at an offset from a pointer and conditionally calls another routine with one argument.
- `draw_scroll_window_bounds`: Calls another routine with pointers from the parameter block, then calls another routine using the short at offset 44 of the structure pointed to by offset 8.
- `draw_text_window_range`: Calls another routine with a zeroed argument and a flag, then calls another routine using the short at offset 44 of the structure pointed to by offset 8 decremented by one.
- `draw_text_line`: Uses a handler pointer to call drawing primitives while iterating over a text buffer, tracking line count and stopping if a certain character or flag is encountered.
- `dispatch_recursive_pointer`: Calls another routine with a single argument, then calls another routine using a pointer from a structure and a global variable.
- `set_flag_and_forward`: Checks a field in a passed structure, optionally sets a flag in a remote structure, and calls another routine using a global variable.
- `dispatch_by_flag`: Checks a flag at offset four of the parameter block and selects a second pointer from a table entry when the flag is nonzero, then calls another routine with a structure pointer and the two selected pointers, otherwise it returns.
- `dispatch_handler_by_flag`: Reads a flag at offset four of the parameter block and calls another routine with a structure pointer plus three references to a global variable when the flag is zero, otherwise it passes a value from a table entry, then returns.
- `clamp_negative_result`: Calls another routine twice with the same first argument and third arguments of one and negative one, clamps the second result to zero when negative, then returns the clamped value.
- `consume_from_buffer`: Checks a size field in a structure and, if a certain condition or partial way is met, updates several offset or remaining size fields and calls another routine with a pointer derived from the structure.
- `recursively_process_buffer_segments`: If a field at offset 120 is non-zero and a field at offset 116 is not 4096, it calls itself recursively with a pointer into the structure and a size from offset 120.
- `update_scroll_window`: Calculates a target position based on provided offsets and compares it against the current window bounds.
- `read_line_from_buffer`: Repeatedly calls another routine to read bytes from a source buffer into a destination buffer, stopping at a newline or a fixed limit, and appends a null terminator.
- `copy_null_terminated_string`: As part of library code, this routine copies bytes from a source pointer to a destination pointer until a null terminator is encountered.
- `convert_string_to_uppercase`: Loops through a null-terminated string, subtracting a constant from any lowercase letter before storing it back and advancing the pointer until the end marker is reached, then returns.
- `parse_signed_decimal`: Skips an optional leading sign character, then loops accumulating each digit into a running total multiplied by ten until a non-digit is found, negates the total when a minus sign was present, and returns the result.
- `call_library_function_with_mask`: Checks that both the first argument and a flag at offset four of the second argument are nonzero, then calls a library function using a base address from a global variable and the provided mask, otherwise it returns.
- `process_message`: Recursively invokes another routine on fields of the parameter structure and a string argument, then conditionally updates several fields and loops calling another routine until it returns ten.
- `build_message_buffer`: Retrieves a pointer from a global variable, stores the input parameter on the stack, calls another routine with that pointer, a constant of 994, the stack buffer, and a size of one, then returns the produced value.
- `copy_entity_data`: Requests a handle from another routine and returns zero when it is invalid, otherwise reads a value from the handle, passes it to another routine with a small stack buffer, copies two fields from the handle into the caller-provided structure, releases the handle, and returns the intermediate result.
- `initialize_object_from_template`: Obtains a template identifier, allocates an object, links its fields to a template and source block, and copies words from a source address into the new object.
- `call_supervisor`: Library stub: loads its arguments and the exec library base, calls Supervisor and returns its result to the caller.
- `call_exit_intr`: Library stub: loads its arguments and the exec library base, calls ExitIntr and returns its result to the caller.
- `call_schedule`: Library stub: loads its arguments and the exec library base, calls Schedule and returns its result to the caller.
- `call_reschedule`: Library stub: loads its arguments and the exec library base, calls Reschedule and returns its result to the caller.
- `call_switch`: Library stub: loads its arguments and the exec library base, calls Switch and returns its result to the caller.
- `call_dispatch`: Library stub: loads its arguments and the exec library base, calls Dispatch and returns its result to the caller.
- `call_exception`: Library stub: loads its arguments and the exec library base, calls Exception and returns its result to the caller.
- `call_enable`: Library stub: loads its arguments and the exec library base, calls Enable and returns its result to the caller.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_alloc_abs`: Library stub: loads its arguments and the exec library base, calls AllocAbs and returns its result to the caller.
- `call_alloc_entry`: Library stub: loads its arguments and the exec library base, calls AllocEntry and returns its result to the caller.
- `call_library_vector_132`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `call_library_vector_138`: Library stub: loads a library base from a global variable and calls the library function at offset minus 138 of that base, returning its result to the caller.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_294`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_306`: Library stub: loads a library base from a global variable and calls the library function at offset minus 306 of that base, returning its result to the caller.
- `call_library_vector_330`: Library stub: loads a library base from a global variable and calls the library function at offset minus 330 of that base, returning its result to the caller.
- `call_library_vector_336`: Library stub: loads a library base from a global variable and calls the library function at offset minus 336 of that base, returning its result to the caller.
- `call_library_vector_354`: Library stub: loads a library base from a global variable and calls the library function at offset minus 354 of that base, returning its result to the caller.
- `call_library_vector_360`: Library stub: loads a library base from a global variable and calls the library function at offset minus 360 of that base, returning its result to the caller.
- `call_library_vector_366`: Library stub: loads a library base from a global variable and calls the library function at offset minus 366 of that base, returning its result to the caller.
- `call_library_vector_372`: Library stub: loads a library base from a global variable and calls the library function at offset minus 372 of that base, returning its result to the caller.
- `call_library_vector_384`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.
- `call_library_vector_414`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_552`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_624`: Library stub: loads a library base from a global variable and calls the library function at offset minus 624 of that base, returning its result to the caller.
- `recurse_with_stack_slot`: Calls another routine passing two parameters and a pointer to a specific location on the stack.
- `extract_byte_from_call`: Calls another routine with a pointer to a small stack buffer and the constant one, then returns the first byte of that buffer when the result equals one, otherwise returns negative one.
- `call_global_and_checksum_buffer`: Invokes a function pointer stored at a fixed offset in a global variable, then scans a stack buffer byte by byte until it finds a null terminator while computing a running checksum, and passes the buffer and inverted checksum to another routine when that value is non-zero.
- `tiny_move_rts`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `modular_inverse_32bit`: Performs a 32-bit modular reduction by repeated doubling and subtraction when the divisor exceeds 15, otherwise splits the dividend into its high and low halves and returns the combined 32-bit remainder and quotient.
- `multiply_32_bit_integers`: The library code computes the 32-bit product of two 32-bit registers using 16-bit partial products.
- `forward_call_to_helper`: Calls one helper and returns, with no other work.
- `call_helper_return_register`: Saves register d2 on the stack, shifts d1 into d2 and d0 into d1, calls the helper routine, copies d1 into d0 as the return value, then restores d2 and returns.
- `negate_result_on_flag`: Calls a helper for a value and negates that value when the flag the helper leaves in an address register is nonzero.
- `call_and_negate_on_flag`: Calls a helper, then returns its first result, or the negation of that result when the second result left in an address register is nonzero.
- `invoke_table_entry`: The library code invokes a function pointer retrieved from an offset within a global variable.
- `store_byte_advance_pointer`: Stores the byte in d0 through the pointer in a3, advancing that pointer by one, then returns.
- `call_library_vector_276`: Library stub: loads a library base from a global variable and calls the library function at offset minus 276 of that base, returning its result to the caller.
- `allocate_message_entry`: Allocates a message buffer and, on success, fills several fields with the parameters and a value from another routine, records a value from yet another routine, then dispatches the buffer to a caller-selected slot before returning it.
- `delete_port`: Removes the port from a global list if a specific field is non-zero, sets status fields to indicate deletion, frees the associated signal bit, and releases the memory block.
- `compare_strings_with_wrap`: Compares two strings byte by byte while the second is non-empty and the first does not start with a newline, returning one when the second string ends first and zero otherwise, advancing the first pointer when characters match.
- `setup_pointer_chain`: Stores the address of its pointer argument into the memory location pointed to by the argument, adds four to that stored value, clears the next word in the pointed-to block, and stores the original pointer value into the following word.

### Type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `move_d1_to_d0`: Copies the 32-bit value from the d1 register into the d0 register, then branches into the middle of another routine without returning.
- `update_game_state_and_process_tables`: Increments a 32-bit value in a structure, clears several offsets, and performs a sequence of calls to another routine using values derived from tables and offsets.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `fetch_table_byte_3`: Calculates an index by adding a value from a structure in a1 to a value at offset 224 of a1, shifts it left by 2, and fetches a byte from a table at a0 using this index, then calls a routine and branches to another location.
- `fetch_and_compare_byte`: Fetches a byte from a table using an index calculated from offsets 220 and 224 of a structure in a1, calls a routine with a pointer from a2 and a constant in d0, and compares the result to 72 or 78.
- `process_data_table_2`: Increments a 32-bit value at offset 224 of a1, compares a byte from a table to that value, and if certain conditions are met, calls a routine in a5 multiple times while updating values at offsets 212 of a1 and 612 of a2.
- `execute_conditional_calls`: Performs a series of calls via a5 using pointers from offsets 216, 220, 148, 248, and 292 of a2, updating various offsets in a1 and a2 based on the results and conditional branches.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_move_movea_jsr_jmp`: Short code fragment that copies 232 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `read_line_with_newline_check`: Reads characters one at a time through a dispatch routine via indirect call, storing each character result into the pointer in a1.
- `read_characters_until_newline_or_form`: Calls a routine through a5 with command 16 to read a character from the input source at global offset 224 of a2.
- `free_resource_handles_conditionally`: Tests two global variables at offsets 604 and 608 in the structure pointed to by a2; if either is nonzero, it passes that value as d1 along with command code 12 in d0 and a handle from the structure (offsets 244/252 or 248/256) in a4, calling through a5 twice per nonzero variable.

### Assign

- `find_max_and_prepare_buffer_4`: Walks a linked list of entries to find the maximum value stored in the field at offset 4 of each node, then, if a condition is met, writes that maximum at offset 50 of a structure, fills sixteen consecutive words with sequential odd values, copies sixteen words between a temporary area and a global buffer, installs a function pointer, and returns success or failure depending on the conditions checked during the loop.
- `move_d1_to_d0_2`: Copies the value in register d1 into register d0 and then branches into another routine.
- `update_entity_index_and_process_data`: Updates an entity index within a structure, calculates and stores two new pointer-based offsets at offsets 208 and 244, and calls another routine to process data.
- `update_entity_table_indices`: Updates an entity index in a structure and calls another routine to process data at a specific offset.
- `reorder_entity_table_and_update_state`: Swaps an index in a table with a value from a secondary table, then conditionally updates structure members and calls another routine to process state changes.
- `update_entity_state_and_process_events`: Swaps two indices in a table, executes conditional function calls based on structure offsets, and performs a loop that updates table entries and calls a subroutine until specific conditions are met.
- `process_data_and_call_subroutines_3`: Moves data between offsets in structures using values from a1 and a0, then performs a series of conditional calls to a function pointer in a5 using various parameters and offsets before jumping to a location in a6.

### EndCLI

- `find_max_and_prepare_buffer_5`: Walks a linked list of entries to find the maximum value stored in the field at offset 4, then writes that maximum at offset 50 of the structure pointed to by a global variable.
- `transfer_d1_to_d0_2`: Copies the value in d1 into d0 and then jumps into the middle of another routine without returning.
- `process_data_structure`: Modifies a value at a location in a2, calls several routines via a pointer in a5 with various arguments, and decrements a value at an offset in a0 if a condition is met before jumping to a location in a6.

### Dir

- `find_max_and_prepare_buffer_6`: Walks a linked list of entries to find the maximum value stored in the field at offset 4, then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `transfer_d1_to_d0_3`: Copies the value from register d1 into register d0 and then branches into the middle of another routine.
- `process_animation_frame_sequence`: Iterates over animation frame data indexed by a counter at offset 536 of the structure, reading byte values from a lookup table via an index stored at offset 4 and dispatching on specific byte codes (35, 37, 39, 40, 124) through a function pointer.
- `advance_animation_frame_pointer`: Computes a pointer into a data table by adding a frame index stored at offset 536 of the structure in a1 to a base value from offset 640 of the structure in a2, scaling the sum by four, and stores the resulting long word at offset 540.
- `update_structure_pointers_2_2`: Loads a value from an offset of a structure into a register, calls another routine, then loads a second value from a different offset of the same structure into a register and calls that same routine again before branching back.
- `update_structure_pointer_2`: Loads a pointer from an offset in a structure into a register, calls another routine, then checks a second offset in the same structure; if that value is non-zero, it loads that value into the register and calls the same routine again before branching.
- `dispatches_animation_frame_event`: Reads a command type byte at offset 136 of the structure in a1 and dispatches on it: type 35 or 37 call one handler, while types 40 or 124 call that handler and then conditionally call a second handler if a flag at offset 137 is nonzero.
- `check_frame_and_byte_counters`: Increments a counter at offset 536 of the structure in a1, compares it against a limit from offset 644 of a2, and branches if not exceeded.
- `frag_tst_bne_moveq_jmp_2`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `advance_event_queue_and_dispatch`: Increments a counter at offset 532 of the structure in a1, reads a byte from a table indexed by that counter and the value at offset 8 of the structure, stores it at offset 660 of the structure in a2, then copies and clears fields at offsets 644 and 648 of a2 into offsets 536, 540, and 544 of the a1 structure.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `compare_byte_with_global_value`: Reads a byte from a table indexed by the word at offset 0 of the structure in a1 plus one, combined with the long at offset 548, and stores it at offset 552.
- `dispatch_event_type_codes`: Reads a long value at offset 552 of the structure in a1 and compares it against six constant codes (35, 37, 39, 40, 63, 124), branching to different handlers based on which code matches.
- `frag_moveq_add_bra_2`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `initialize_structure_with_random_values`: Clears offset 12 of the structure in a1, computes a value from d2 shifted left by 2 minus 1 and stores it at offset 16.
- `frag_addq_move_cmp_bge_moveq_jmp`: Short code fragment that adds 1 to the memory at an offset from a1, then copies the memory at an offset from a1 to d1, then compares d1 with the memory at an offset from a1, then branches if the comparison was greater or equal, then loads 255 into d1, then jumps to the address in a6.
- `initialize_and_fill_data_structure`: Writes bytes from offsets 11 and 15 of the structure in a1 into the buffer at a0 using an index from offset 12 of a1.
- `invoke_library_functions_with_constants`: Sets d1 to 1 and d0 to 16, loads a pointer from offset 116 of a2 into a4, and calls through a5.
- `push_value_onto_stack_frame`: Reads the index from offset 4 of a1, shifts it left by 2 to form a byte offset, stores the long at global offset 632 into the buffer in a0 at that offset, then stores the first long from a1 into the buffer four bytes higher.
- `frag_bne_moveq_jmp`: Short code fragment that branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `frag_move_lsl_moveq_cmp_ble_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then loads 0 into d2, then copies an indexed entry from a0 to d2, then copies d2 to the memory at an offset from a1, then loads 1 into d1, then copies d1 to the memory at an offset from a1, then compares d1 with the memory at an offset from a1, then branches if the comparison was less or equal, then jumps to another point in the code.
- `frag_moveq_jmp`: Short code fragment that loads 255 into d1, then jumps to the address in a6.
- `scan_buffer_for_special_characters`: Computes an index by shifting the long at a1 left by 2 and adding the value at offset 8 of a1, then reads a byte from the buffer in a0 at that computed position.
- `frag_moveq_add_bra_3`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_moveq_jmp_2`: Short code fragment that loads 0 into d1, then jumps to the address in a6.
- `process_entity_state_flags`: Iterates over entities, checking status flags at offsets 200, 208, and 212 within each entity structure.
- `update_entity_state_4`: Tests a longword at offset 332 from a1, and if not zero, loads three longwords from offsets 88, 48, and 8 of a1 into d1, d2, and d3, pushes a constant and a pointer onto the stack to call a routine via a5, and then stores d1 at offset 320 of a1.
- `frag_tst_beq_clr_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was zero, then clears the memory at an offset from a1, then jumps to another point in the code.
- `update_entity_state_and_counters_11`: Fetches a value from offset 8 of a structure into a register, calls a subroutine, and stores the result at offset 320 of the same structure.
- `execute_indirect_calls_2`: Performs several indirect calls via a5 using values derived from a structure in a1 and a table in a0, and modifies a byte in a table based on a comparison.
- `update_game_state_and_call_subroutines_6`: Checks a value in a table at offset 120 using an index from offset 88 of a structure; if it equals 2, it calls several subroutines to update values at offsets 356, 360, 328, and 363 of the structure, while also performing various pointer-based writes and reads using offsets 12, 8, and 4 from a table in a0.
- `update_entity_count_and_loop`: Checks status flags in a structure, then if a specific condition is met, decrements a value in a structure and executes a loop that calls another routine multiple times while updating a counter.
- `frag_moveq_add_move_lea_lsr_movea_jsr_b`: Short code fragment that loads 2 into d1, then adds the memory at an offset from a1 to d1, then copies d1 to d2, then loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then copies 368 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `execute_indirect_calls_3`: calls a routine via a pointer in a5 twice, performs arithmetic on values from a1, and if a value in d1 is zero, stores 20 in a global variable at an offset from a2 before jumping to a location in a6.

### Echo

- `find_max_and_prepare_buffer_7`: Walks a linked list of structures to find the maximum value in the field at offset 4, then, if a condition is met, writes that value and a sequence of sixteen words into a buffer, installs a function pointer, and copies sixteen words between a temporary area and a global buffer.
- `transfer_d1_to_d0_4`: Copies the value from register d1 into register d0 and then branches into another routine.
- `update_entity_range_indices_2`: Updates a structure by performing a bitwise OR on a value, then uses an index to fetch data from a table via two separate calls.
- `update_entity_range_indices`: Fetches two values from a table using an index stored in a structure, calls another routine twice to retrieve data, and updates the structure with the new values and a calculated range.
- `frag_move_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `clamp_list_index_value`: Sets a value at offset 528 of a structure to 1, then checks a table using an index derived from that structure; if certain conditions are met, it clamps a value at offset 532 between a minimum and maximum range before storing the result at offset 532 and 533.
- `frag_move_bra_2`: Short code fragment that copies the memory at an offset from a1 to d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `update_list_elements`: Shifts values within a list in memory, then enters a loop that fetches a byte from a table using an index, calls another routine, and continues until a condition is met.
- `frag_move_lsl_tst_bne_moveq_movea_jsr_b`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was not zero, then loads 10 into d1, then copies 352 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `execute_conditional_echo`: Checks a value in a2, and if non-zero, calls a routine via a5 with different arguments and offsets, then jumps to a location in a6.

### Lab

- `tiny_eor_rts`: Small routine of 2 instructions that exclusive-ors d0 into d0, then returns.

### Execute

- `find_max_and_prepare_buffer_8`: Walks a linked list of entries to find the maximum value stored in the field at offset 4, then writes that maximum into the structure field at offset 50 and fills sixteen consecutive words at offset 12 with incrementing values starting at an address.
- `transfer_d1_to_d0_5`: Copies the value from register d1 into register d0 and then branches into another routine to continue execution there.

### Copy

- `find_max_and_prepare_buffer_9`: Walks a linked list of entries to find the maximum value stored in a field, then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_d1_to_d0`: Copies the 32-bit value from register d1 into register d0, then branches to another routine.
- `update_sprite_metadata`: Calculates a value based on a pointer in a1, stores it in a structure at offset 12, and clears several fields in a structure pointed to by a2.
- `copy_bytes_from_table`: Calculates an index by adding values from a1 and a2, fetches a byte from a table at a0 using that index, stores it in a1, repeats this for a second byte, and stores both bytes into a1 before branching.
- `update_structure_pointers_2`: Loads a value from an offset of a structure into a register, calls another routine, then loads a second value from a different offset of the same structure into a register and calls that same routine again before branching back.
- `update_structure_pointer`: Loads a pointer from an offset in a structure into a register, calls another routine, then checks a second offset in the same structure; if that value is non-zero, it loads that value into the register and calls the same routine again before branching.
- `dispatch_entity_type_id`: Loads a value from offset 544 of a structure in a1 and compares it against several constant values.
- `compare_and_jump`: Increments a longword at an offset of a1, compares it to a longword at an offset of a2, and branches if the first is greater than or equal to the second.
- `frag_tst_bne_moveq_jmp`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `update_state_and_process_table`: Increments a value at offset 532 of a structure in a1, fetches a byte from a table using an index derived from a1 and a0, and stores it in a structure in a2.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `update_state_from_table_5`: Fetches a byte from a table using an index derived from a structure in a1, stores it in a structure at offset 552, and compares it to a value at offset 700 of a2; if they match, it fetches a second byte from the table using a different index and calls another routine.
- `compare_longword_against_constants`: Compares a longword from offset 552 of a1 against several constant values, branching to different locations depending on the comparison results.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_nop_tst_bne_moveq_move_bra`: Short code fragment that pauses for one no-operation step, then tests d1, then branches if the last result was not zero, then loads 255 into d2, then copies d2 to the memory at an offset from a2, then jumps to another point in the code.
- `update_indexed_value`: Copies a longword from an offset of a2 to an offset of a1, then enters a loop that compares a value at an offset of a1 with a value in a table indexed by a calculated offset from a0, and if they are not equal, updates a value in the table and increments a counter.
- `frag_addq_move_add_lsl_jmp`: Short code fragment that adds 1 to the memory at an offset from a2, then copies the memory at an offset from a2 to d1, then adds the memory at an offset from a2 to d1, then shifts d1 left by 2, then copies the memory at a1 to an indexed entry from a0, then jumps to the address in a6.
- `compare_and_set_byte`: Compares a value at offset 2c4 of a2 with a value at offset 2c0 of a2, and if the first is not greater, stores -1 in offset 2bc of a2 before branching.
- `frag_addq_move_lsl_add_moveq_jmp`: Short code fragment that adds 1 to the memory at an offset from a2, then copies the memory at an offset from a2 to d1, then shifts d1 left by 2, then adds the memory at an offset from a2 to d1, then loads 0 into d2, then copies an indexed entry from a0 to d2, then copies d2 to the memory at an offset from a2, then jumps to the address in a6.
- `execute_conditional_calls_8`: Compares a longword at an offset of a2 with 39, and if they are equal, calls a routine twice with d0 set to 12 and a4 pointing to an offset from its original value, then performs an indirect jump.
- `frag_move_moveq_lea_jsr_bra`: Short code fragment that copies the memory at an offset from a2 to the memory at a1, then copies the memory at an offset from a2 to the memory at an offset from a1, then loads 20 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_moveq_move_jmp`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then copies the memory at a1 to d1, then jumps to the address in a6.
- `frag_moveq_lea_jsr_move_jmp`: Short code fragment that loads 32 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies the memory at a1 to d2, then loads 20 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies the memory at a1 to d1, then jumps to the address in a6.
- `copy_and_verify_value`: Calls a routine via a5, stores the result back into a1, compares d2 with a value in a2, and if they do not match, stores -1 in a2 and calls the routine again via a5 before jumping to a location in a6.
- `branch_on_value`: Loads a value from memory, compares it with several constants, branches to different locations based on the comparison results, and then jumps to an indirect address.
- `update_structure_fields_4`: Clears a longword at offset 4 of a1, calls another routine, stores a longword from d1 into offset 8 of a1, and performs conditional checks against a longword at offset 700 of a2 before calling another routine and jumping to a location in a6.
- `write_byte_to_offset_2`: Calculates an offset by shifting a longword from an offset of a2 and adding a value from a1, writes a byte from an offset of a2 to that offset in a0, stores a longword from an offset of a2 into an offset of a1, and calls a routine.
- `frag_move_moveq_lea_jsr_bra_2`: Short code fragment that copies the memory at an offset from a2 to d2, then copies the memory at an offset from a1 to d1, then loads 24 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_nop_bra`: Short code fragment that pauses for one no-operation step, then jumps to another point in the code.
- `loop_and_copy_bytes`: Enters a loop that reads a byte from a table at an offset calculated from a0 and a1, stores it in a1, and then writes a byte from an offset of a1 into the table at a calculated offset, repeating until the value in a1 is zero.
- `frag_nop_move_tst_bne_jmp`: Short code fragment that pauses for one no-operation step, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then copies d2 to d1, then jumps to the address in a6.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `copy_bytes_until_zero`: Copies a byte from a table to the start of a structure in a1, then repeats this process while the byte just copied is not zero, finally copying a byte from offset 7 of the structure to the table.
- `clear_and_set_table_values`: Clears several longwords at offsets 680, 684, 700, 688, 704, and 712 of a2, stores d1 and d2 into offsets 692 and 696 of a2, reads a byte from a table using d1 as an index, and enters a loop that writes bytes to a table based on values in a1 and a2.
- `perform_multiple_calls`: Calls a routine three times with different d0 values and a4 offsets, then performs an indirect jump after bitwise inverting a longword from an offset of a2.
- `copy_and_increment_table`: Reads two bytes from a table at offsets calculated from a0, stores them in a1, and enters a loop that copies bytes from a table into another location using an offset from a1, then writes a sum of two values into a table at a calculated offset.
- `add_and_store_byte`: Adds the values at offset 8 and offset 12 of a structure in a1, then stores the resulting byte at an offset in a0 calculated from the value at offset 4 of the structure in a1 shifted left by two.
- `copy_and_call_in_loop`: Copies a byte from a table to another location in the table, then enters a loop that calls a routine and writes a byte from the returned value into a table at a calculated offset.
- `indirect_jump_stub_9`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.
- `conditional_fill_and_call`: Calls a routine, stores the result in a1, and if the result is not zero, performs an indirect jump; otherwise, it calls two more routines with specific d0 and a4 values.
- `frag_move_lsl_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies the memory at an offset from a2 to an indexed entry from a0, then copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies the memory at a1 to an indexed entry from a0, then copies the memory at an offset from a1 to the memory at an offset from a2, then jumps to the address in a6.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_tst_bne_moveq_jmp_3`: Short code fragment that tests the memory at a1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `process_next_data_entry`: Reads a byte from a table indexed by the value at offset 0 of the structure in a1, stores it at offsets 4 and 16, sets offset 20 to one, then compares offset 16 against one and branches away if greater.
- `increment_counter_and_branch`: Compares the long at offset 24 of a1 against 39; if they differ it branches away.
- `frag_tst_beq_moveq_move_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was zero, then loads 1 into d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `scan_and_shift_text_line`: Scans a byte array for the apostrophe character (39), reads the next byte, calls a function via pointer in a5 with d0 set to 32, and if the result is zero or the read byte was also 39, shifts remaining bytes left by one position and decrements a count at offset 4 of the structure in a1.
- `decrement_index_and_store_byte`: Decrements the long at offset 4 of a1 by one and increments the long at offset 8 by one.
- `free_team_slot_fields`: Tests a longword at offset 256 of the structure in a1 and jumps ahead if it is zero; otherwise frees two fields of size 284 bytes each (pointers from offsets 8 and 12 of the structure) via a routine dispatched through a5, then tail-jumps through a6 with d1 set to -1.
- `allocate_team_structure_block`: Tests the longword at offset 260 of the structure in a1 and skips ahead if it is zero; otherwise loads three field values from offsets 16, 12 and 8 into d3, d2 and d1 respectively, sets d0 to 284, adjusts a4 downward by 636 bytes, calls the resource-allocation routine via a5, stores the returned pointer at offset 248 of the structure in a1, then branches forward.
- `frag_tst_beq_clr_bra_2`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was zero, then clears the memory at an offset from a1, then jumps to another point in the code.
- `allocate_team_slot_resources`: Loads a field value from offset 8 of the structure in a1, calls a resource-allocation routine via a5 with size 284 and a base pointer derived from offset 432 of a global table in a2, and stores the returned handle at offset 248 of the structure.
- `process_team_slot_state`: Reads a type field at offset 120 of a table indexed by offset 16 of the structure in a1; if it equals 2, calls initialize_team_slot_fields and stores the result at offset 272.
- `initialize_team_slot_fields`: Checks whether a type field at offset 120 of a table indexed by a value at offset 16 of the structure in a1 equals 2, and if so calls a dispatch routine multiple times to initialize fields at offsets 256, 272, 276, and 279 of that structure, writing byte values into sub-table entries and storing results back into the structure.
- `store_value_and_test_buffer_entry`: Calls a routine through a5 with command 20 using a pointer from global offset 236 of a2, then stores the returned d1 into the buffer in a0 at an index computed from offset 4 of a1 shifted left by 2.
- `initialize_entity_state_fields`: Initializes entity state fields at offsets 12 through 60 of the structure in a1 by calling a sprite allocation routine three times with constants 24, 28, and 32, clearing several other fields, storing a shifted value from offset 644 of the global data in a2, and computing a pointer-based value at offset 60.
- `update_entity_sprite_and_direction_2_3`: Updates sprite state for entities pointed to by a1, calling update_entity_sprite_and_direction_2 and update_entity_sprite_and_direction via function pointers in a5 with constant 301, then conditionally updates additional entity fields based on values at offsets 8 and 660 of the global structure in a2.
- `update_entity_sprite_and_direction_2_2`: Updates sprite state for entities pointed to by a1, calling update_entity_sprite_and_direction_2 and update_entity_sprite_and_direction via a function pointer in a5 with constant 301 for up to four sprite slots.
- `update_entity_sprite_and_direction_2`: For each entity in a1, conditionally calls a blitter routine via function pointer in a5 with constant 301 for up to four sprite slots (offsets 248, 160, 40 and another from the global structure in a2), then stores the returned direction value at offset 28 of the entity.
- `frag_moveq_move_movea_jsr_tst_beq_bra`: Short code fragment that loads 1 into d1, then copies 304 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then tests d1, then branches if the last result was zero, then loads 255 into d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `update_entity_sprite_frame`: Loads the current frame index at offset 28 of the entity structure in a1, calls a sprite-frame lookup routine (function pointer in a5, task 301) with the animation table at offset 172 of a2, and stores the result at offset 292.
- `frag_move_bra_4`: Short code fragment that copies the memory at an offset from a1 to the memory at an offset from a1, then jumps to another point in the code.
- `update_entity_sprite_and_direction`: For each entity in a1, conditionally calls a blitter routine via function pointer in a5 with constant 301 for up to four sprite slots (offsets 24, 8, 16, 20) using source addresses from offsets 244-256 of the structure in a2.
- `frag_lea_move_lsr_movea_jsr_bra`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then copies d1 to d2, then copies the memory at an offset from a1 to d1, then copies 304 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `update_entity_direction_flags`: Tests the direction field at offset 32 of the entity structure in a1, calls a blitter operation via function pointer in a5 with constant 301 and a source address derived from a4 plus offset 1064 when nonzero, then computes a combined flag into offset 56 by OR-ing the direction with all-ones if the type field at offset 28 is negative.
- `frag_clr_moveq_move_bra`: Short code fragment that clears the memory at an offset from a1, then loads 255 into d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `clear_two_buffer_regions_conditionally`: Checks that the long at global offset 660 of a2 is nonzero and the long at offset 288 of a1 is nonzero; if either is zero it skips ahead.
- `parse_date_string_entry`: Initializes an entry structure pointed to by a1, retrieves a date string via command 68, stores it into a buffer at a0 indexed by the entry number in d1, then scans the stored string for slash and colon delimiters replacing them with a byte from offset 63 of the entry structure while counting remaining delimiters.
- `parse_date_separators_in_buffer`: Scans a byte buffer pointed to by a0 for slash (47) and colon (58) delimiter characters, replacing found delimiters with a byte from offset 63 of the structure in a1 and decrementing a remaining-count field at offset 56.
- `initialize_entry_and_check_delimiters`: Calls a routine through a5 with command 72 to get a value, stores zero into the buffer in a0 at an index from offset 0 of a1 shifted left by 2, then calls again with command 88 using the value at offset 52 of a1.
- `initialize_structure_from_source_entry`: Copies the long at offset 12 of a0 (indexed by d4 shifted left by 2) into offset 12 of a1, sets offset 16 to -1, reads a byte from the buffer in a0 using that index into offset 20 of a1, clears offset 24, and computes a pointer value at offset 28.

### Makedir

- `find_max_and_prepare_buffer_10`: Walks a linked list of entries to find the maximum value stored in a field, then writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `transfer_d1_to_d0_6`: Copies the value in register d1 into register d0 and then jumps into the middle of another routine to continue its execution.
- `perform_system_calls`: Calculates a value based on a1, stores it in a1, and then executes a sequence of calls to a5 using pointers from a2 at offsets 312, 40, and 292 with various parameters in d0 and d1.
- `perform_multiple_system_calls`: Executes a sequence of calls to a routine in a5 using various values from a1 and a2, including conditional branches based on the results.

### CD

- `find_max_and_prepare_buffer_2`: Walks a linked list of entries to find the maximum value stored in the field at offset 4, then writes that maximum at offset 50 of a structure and fills sixteen consecutive words starting at offset 3 with the sequential values 3, 5, 7, up to the maximum plus 71.
- `transfer_byte_to_d0`: Copies the signed byte in d1 into d0 and then branches into the middle of another routine.
- `initialize_and_update_entity_data`: Calculates and stores several word-aligned offsets into a structure pointed to by a1, then performs a series of calls to a routine in a5 using various offsets and parameters from a1 and a2 to update state and check table values.
- `process_indexed_data_2`: Performs several calls to a routine in a5 using offsets from a2 and a4, and uses an index from a1 to access and store a value from a table into offset 608 of a2.
- `update_state_and_jump`: Performs multiple calls to a routine in a5 using offsets from a2 and a4, updates offset 600 of a2 with the value from offset 608 of a2, and then jumps to the address in a6.
- `clear_buffer_and_finalize_structure`: Tests d4 and branches if nonzero, otherwise writes zero into the buffer in a0 at an index from d2 shifted left by 2.
- `setup_structure_from_parent_chain`: Copies the value at address a1 into offset 12, then if that value is zero loads three linked values by shifting and indexing into global data at a0 through offsets 16 and 20 of the structure.
- `initialize_structure_from_tables`: Calls a helper three times via function pointer in a5 to load values into offsets 16, 20, and 28 of the structure pointed by a1 from tables at offsets 140, 40, and 0 of a2.
- `frag_move_moveq_movea_jsr_tst_bne_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then loads 48 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then tests the memory at an offset from a1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `validate_and_compare_buffer_values`: Calls a helper via function pointer in a5 with type 48 using an a4 offset of -84, then if the result is nonzero adds 2 to a global at offset 612 of a2 and stores it at offset 24 of the structure.
- `fill_structure_with_byte_values`: Reads a byte from the buffer in a0 at an index computed from offsets 4 and 32 of the structure in a1, compares it to 58, and if not equal increments offset 32 and writes byte 47 into the buffer.
- `frag_move_lsl_moveq_add_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then loads 0 into d2, then copies an indexed entry from a0 to d2, then adds the memory at an offset from a1 to d2, then copies the memory at an offset from a1 to d3, then shifts d3 left by 2, then copies d2 to an indexed entry from a0, then loads 255 into d1, then jumps to the address in a6.

### EndIf

- `return_zero_value`: Clears register d0 and returns immediately.

### If

- `find_max_and_prepare_buffer_3`: Walks a linked list of entries to find the maximum value stored in the field at offset 4, then writes that value into the structure at offset 50 and fills sixteen consecutive words starting at offset 3 with the repeating sequence 3, 5, 7, 9.
- `transfer_d1_to_d0`: Copies the value in register d1 into register d0 and then branches into the middle of another routine.
- `update_entity_status_and_attributes`: Clears several fields in a structure pointed to by a1, including a longword at offset 328, and then performs a series of conditional checks against a table to update various offsets in the structure based on values found at specific offsets within the table entries.
- `frag_move_lsl_tst_beq_moveq_cmp_bgt_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then loads 10 into d2, then compares d2 with the memory at an offset from a2, then branches if the comparison was greater, then loads 255 into d1, then jumps to another point in the code.
- `frag_move_lsl_tst_beq_moveq_cmp_bgt_bra_2`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then loads 20 into d2, then compares d2 with the memory at an offset from a2, then branches if the comparison was greater, then loads 255 into d1, then jumps to another point in the code.
- `process_nested_table_indices`: Fetches longwords from a table in a0 using an index from a1, stores them in a1, and if certain bytes in the table match 36, calls a routine in a5 with a parameter in d0 and updates several offsets in a1.
- `validate_and_update_status`: Checks a sequence of three character values in a table using indices stored in a structure, and if specific conditions are met, calls another routine to update status values and writes to a structure at offset 356.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_move_lsl_tst_beq_moveq_cmp_bne_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then loads 1 into d2, then compares d2 with the memory at an offset from a1, then branches if the last result was not zero, then loads 255 into d1, then jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_moveq_cmp_beq_tst_bne_bra`: Short code fragment that loads 1 into d1, then compares d1 with the memory at an offset from a1, then branches if the last result was zero, then tests the memory at an offset from a1, then branches if the last result was not zero, then loads 255 into d1, then jumps to another point in the code.
- `process_entity_event_sequence`: Fetches an index from a structure in a1, uses it to look up a value in a table in a0, and if non-zero, calls another routine with a constant and a pointer from a2, then updates the structure in a1 with the returned value.
- `update_status_and_call_4`: Sets a longword at offset 328 of a1 to zero, checks a value in a table at an offset derived from a1, and if non-zero, sets offset 600 of a2 to 10 and calls a routine with a constant in d0 and a pointer from a4.
- `execute_conditional_logic_sequence`: Calls a routine with 380 in d0 and a pointer from a2, stores the result in a global variable, and loops if the result is 32.
- `execute_conditional_logic`: Calls a routine with a constant in d0 and a pointer from a2, stores the result in a global variable at offset 600 of a2, and loops if the result is 10 or -1, otherwise it performs further conditional checks and calls other routines before jumping to a location in a6.
- `parse_token_stream_records`: Loops reading tokens via command 20 through a function pointer, skipping whitespace (token value 32) into a global variable at offset 600.
- `read_tokens_skipping_whitespace`: Calls a routine through a5 with command 20 using a pointer from global offset 216 of a2, storing the result at global offset 600.

### IconX

- `parse_command_line_arguments`: Parses a command-line string stored in a global variable, splitting it into space-separated tokens and converting asterisk escape sequences such as *N and *E into a newline and an escape character, then stores the resulting token pointers and text in a structure.
- `restore_patch_state_2`: Retrieves a pointer from a global structure and saves the parameter into a slot within that structure, then conditionally invokes several cleanup callbacks stored in a table while setting specific values before each call, and finally returns the saved parameter.
- `dispatch_cli_or_workbench_start`: Chooses between a command-line start and a Workbench start by checking the first parameter and a byte at offset 28 of the structure in a4, then allocates 1536 bytes of memory, parses a decimal value from the environment, and performs icon.library and exec.library calls to build and run a console command.
- `build_wait_and_endcli_command`: Clears a byte in the destination buffer, builds a command string from a template and a name, and if that name starts with a dot it appends a wait command with a long timeout and an endcli redirected to NIL before running the command through the DOS library, otherwise it discards the buffer and returns.
- `install_library_functions`: Returns zero when no descriptor is given, otherwise creates a library structure, sets up its function table, enables the library, and returns the resulting library base.
- `scan_ram_entries_for_names`: Allocates a two-hundred-and-four-byte buffer, walks a linked list of entries copying those whose name byte exceeds thirty-one into the buffer, converts the first slash to a colon, and returns the resulting string or zero when the allocation fails.
- `concatenate_strings_and_call_helper`: Copies a null-terminated string into a destination buffer, appends a second null-terminated string to that buffer, and then calls another routine with the buffer pointer and the total length of the combined strings.
- `count_string_length`: The routine receives a pointer to a zero-terminated byte string and returns the number of bytes before the terminating zero.
- `copy_null_terminated_string_2`: As part of library code, this routine copies bytes from a source pointer to a destination pointer until a null terminator is encountered.
- `append_string_end_and_call`: Advances a pointer to the terminating zero of a string, then passes that position and a second argument to another routine.
- `parse_signed_decimal_2`: Parses a signed decimal integer from a null-terminated character string, handling an optional leading sign, and returns the accumulated value.
- `call_supervisor_2`: Library stub: loads its arguments and the exec library base, calls Supervisor and returns its result to the caller.
- `call_exit_intr_2`: Library stub: loads its arguments and the exec library base, calls ExitIntr and returns its result to the caller.
- `call_schedule_2`: Library stub: loads its arguments and the exec library base, calls Schedule and returns its result to the caller.
- `call_reschedule_2`: Library stub: loads its arguments and the exec library base, calls Reschedule and returns its result to the caller.
- `call_dispatch_2`: Library stub: loads its arguments and the exec library base, calls Dispatch and returns its result to the caller.
- `call_exception_2`: Library stub: loads its arguments and the exec library base, calls Exception and returns its result to the caller.
- `call_make_library`: Library stub: loads its arguments and the exec library base, calls MakeLibrary and returns its result to the caller.
- `call_make_functions`: Library stub: loads its arguments and the exec library base, calls MakeFunctions and returns its result to the caller.
- `call_init_resident`: Library stub: loads its arguments and the exec library base, calls InitResident and returns its result to the caller.
- `call_enable_2`: Library stub: loads its arguments and the exec library base, calls Enable and returns its result to the caller.
- `call_alloc_mem_2`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_alloc_entry_2`: Library stub: loads its arguments and the exec library base, calls AllocEntry and returns its result to the caller.
- `recurse_with_stack_slot_2`: Pushes a pointer to a location on the stack, calls another routine passing the two parameters and that stack slot, then restores the stack pointer and returns.
- `call_library_vector_198_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_318`: Library stub: loads a library base from a global variable and calls the library function at offset minus 318 of that base, returning its result to the caller.
- `call_library_vector_414_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_552_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_78`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_90`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_96`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_global_and_checksum_buffer_2`: Invokes a function pointer stored in a global variable, then computes a rolling checksum over a stack buffer until a null terminator is found, and passes the buffer and inverted checksum to another routine when the checksum is nonzero.
- `store_byte_via_pointer`: Stores the byte in register d0 through the pointer in a3 and advances that pointer by one byte, then returns.
- `invoke_table_entry_2`: The library code invokes a function pointer retrieved from an offset within a global variable.
- `store_byte_via_pointer_2`: Stores the low byte of register d0 into the byte pointed to by a3, then returns.

### Disk-Validator

- `write_digit_and_process_table`: Writes a space character or a digit into a screen buffer at a position derived from a counter in the structure in a2, then decrements two counters, copies a 32-bit value, and clears several fields.

### paranoimia

- `intro_bytekiller_depack`: Unpacks a compressed stream by reading bits from its end and copying back-referenced runs backward into memory, then checks a checksum.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### TV Sports Basketball (1990)(Cinemaware)[cr PNA](Disk 1 of 2).adf:bb

- `initialize_memory_and_dispatch`: Fills a block of 1918 words starting at the address in a4 minus 20978 with zero using a decrementing loop, writes the value from register 0 at offset 17804 and 19650 in the same a4-based structure, then reads a function pointer from a global variable and calls it passing the value returned by another routine.
- `update_string_metadata`: Compares two pointers and, when they differ, copies five words from a source to a destination through a structure, then updates several byte fields at offsets 208, 216, 135, 147, 151, and 159 of that structure with transformed values, and returns.
- `swap_linked_list_nodes`: Checks a pointer against a global value, swaps two adjacent pointers in a linked list, and updates a global pointer to point to the new head or a node.
- `process_table_entries_in_loop`: When the parameter is nonzero it loops up to twice, repeatedly calling a routine from a table and, if the resulting index points to a nonzero entry, calling another routine with a computed value.
- `initialize_library_and_store_values`: Initializes a library, then repeatedly reads a value from it and stores a running total plus a sequence of queued items into a structure, updating several byte and word fields along the way.
- `copy_data_table`: Copies thirty-two words from a table into a destination buffer pointed to by a parameter.
- `update_buffer_recursively`: If the second parameter's low byte is zero it writes the low word into a structure field, then stores the low word into a table entry indexed by that byte.
- `empty_routine`: This routine is empty, containing only a link instruction and a branch to another address.
- `update_table_recursively`: Loops while a counter at offset twelve is nonzero, incrementing a value at offset twelve, reading a word from a table through a pointer at offset twelve, and recursing with the pointed-to value before decrementing the counter.
- `frag_link_cmpi_bls_move_bra`: Short code fragment that creates a stack frame in a5, then compares the memory at an offset from a5 with 98, then branches if the comparison was lower or same (unsigned), then copies the memory at an offset from a5 to d0, then jumps to another point in the code.
- `frag_moveq_move_cmp_bcc_bra`: Short code fragment that loads 98 into d0, then copies 130 to d1, then compares d1 with d0, then branches if the carry flag is clear, then copies 130 to d0, then jumps to another point in the code.
- `frag_cmpi_bls_move_bra`: Short code fragment that compares the memory at an offset from a5 with 98, then branches if the comparison was lower or same (unsigned), then copies the memory at an offset from a5 to d0, then jumps to another point in the code.
- `frag_moveq_move_cmpi_bls_bra`: Short code fragment that loads 98 into d0, then copies d0 to the memory at an offset from a4, then compares the memory at an offset from a5 with 25, then branches if the comparison was lower or same (unsigned), then copies the memory at an offset from a5 to d0, then jumps to another point in the code.
- `write_constant_to_memory`: Sets d0 to 25, writes this word to an offset of -12906 from a4, unlinks a5, and returns.
- `wait_for_value_match`: Enters a loop that spins until the value at a global offset equals the value at another global offset, then returns.
- `rotate_bits_in_memory`: Calls a routine from a table, stores the result into a global variable, adds a constant to it, and saves the original value.
- `count_and_loop_until_satisfied`: Returns zero when the input is zero, otherwise counts the leading zero bits of the input by shifting it left in a loop, then repeatedly calls another routine and ANDs the result with a saved value until the result is not less than the input, and returns that value.
- `return_saved_value`: Loads a value from the location just below the return address into a register and returns it.
- `call_and_jump_forward`: Calls the routine at offset six hundred and ninety and then jumps to the code at offset seven hundred and seventy-eight.
- `decrement_and_execute_list`: Decrements two 16-bit counters at offsets -30574 and -30572 of the structure in a4, sets the first counter to six when it reaches zero, subtracts a value at offset -30568 from it, then walks a linked list of function pointers calling each one in turn, and returns zero.
- `update_global_state`: Copies a 32-bit value from a structure field to another field in the same structure, then stores the constants zero, one, and sixty into three consecutive byte and word fields.
- `insert_linked_node`: If the second element of the passed structure is zero it links the structure into a global list by copying the current head pointer into its first field, storing the parameter as its second field, and updating the global head pointer to point at it, then returns.
- `check_and_store_pointer`: Loads a pointer from a stack slot and checks whether the longword it references is zero, returning immediately when it is.
- `load_pointer_or_update`: Loads a pointer from a global variable, compares the value it points to with another stored pointer, and returns immediately when they match, otherwise overwrites the pointer with the pointed-to value and jumps back to the start.
- `assign_pointer_and_clear`: Copies a pointer from one location to another, then clears the value at offset four of the copied pointer's target before returning.
- `reset_global_pointer`: Calls another routine with specific arguments if a global variable is non-zero, then clears that global variable.
- `update_blt_registers`: Calls a routine, computes a bitmask from a parameter, and waits for a global flag to clear.
- `restore_registers_and_return`: Restores the caller's registers from the stack and returns.
- `setup_and_wait_for_flag_2`: Calls a routine that computes a 16-bit value from a register offset, stores a shifted version of it, decrements a counter at another offset, and fills the remaining data.
- `setup_and_wait_for_flag`: Computes a 16-bit value from a register offset and stores a shifted version of it, then decrements a counter at another offset and fills three adjacent words with initial values.
- `configure_blit_parameters`: Decrements a counter, sets up blit mask values, waits for a blitter flag, then loops over a table computing blit parameters and storing them through a pointer while a flag byte is set.
- `update_blit_parameters`: Loops over a table of byte flags, skipping entries whose bit is clear.
- `clip_rectangle_bounds`: Clips a rectangle defined by coordinates and dimensions in the structure at a6, adjusting its bounds when they fall outside the visible area and computing a 16-bit mask word and shift from the horizontal offset, then returns.
- `restore_registers_and_return_2`: Restores the caller's registers and stack frame, then returns.
- `initialize_input_state`: Writes the value one at offset -30532 of the structure in a4, calls a routine with a pointer at offset -19626, then loops four times writing the words 319 and 199 at offsets -19602 and -19598 plus a per-index stride of 30 bytes.
- `execute_indirect_call_2`: Performs an indirect call to a routine using a pointer or address stored in a register or memory.
- `call_indirect_function`: Calls a function pointer located at an offset from a global pointer.
- `clear_and_combine_bytes`: Clears two bytes at specific offsets within a table entry and returns a value constructed from those bytes and a third byte.
- `prepare_and_branch_table`: Sets up an empty stack frame, saves registers d4 and d5 on the stack, loads the value three into d5 and the value zero into d4, then branches into another routine without starting a loop of its own.
- `iterate_and_clear_table`: Loops through a table from a positive index down to zero, clearing two bytes per entry and accumulating a bit-shifted combination of the read values, then returns the accumulated value.
- `clear_table_bytes`: Reads two bytes from a table entry selected by a parameter, clears one of them, and returns a value combining the two bytes with a bit-shifted offset.
- `reset_frame_counter`: Initializes the frame counter in d4 to zero and the shift amount in d5 to three, then jumps into another routine to begin processing.
- `clear_and_shift_bit_table`: Loops through a table from a positive index down to zero, clearing one byte per entry and accumulating a bit-shifted combination of the read values, then returns the accumulated value.
- `process_linked_list_nodes`: Calls a routine if a global flag is set, then iterates through a linked list calling a routine for each node and a second time when a bit and a global flag are both set, and finally calls another routine if the flag is set and returns its result.
- `initialize_buffer_structure`: Calls a routine to obtain a buffer pointer, clears a global variable, and if the pointer is non-zero stores a byte from a global variable, another byte, a parameter, and a self-referential pointer into the buffer, then stores that pointer back into the global variable and returns it.
- `call_routine_with_offset`: If offset 8 of a5 is non-zero, it calculates a value by shifting and adding to a word from offset 2 of a structure in a0, then calls another routine using a pointer from a5 and the calculated value.
- `process_buffer_data`: Processes byte values from a buffer using bit manipulation operations and stores the results at calculated memory locations.
- `update_packed_word_buffer`: Reads three bytes from a buffer at an offset from a structure, packs them into a 16-bit word by shifting and ORing, and stores the result into a table at an offset determined by a counter.
- `frag_move_jsr_lea_ext_bra`: Short code fragment that copies 1 to the stack, then copies the memory at an offset from a5 to the stack (2 times in a row), then calls another routine, then loads the address of the memory at an offset from a7 into a7, then sign-extends d0, then copies d0 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_jsr_addq_unlk_rts`: Short code fragment that copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then copies the memory at an offset from a5 to d0, then removes the stack frame held in a5, then returns.
- `assemble_word_from_bytes`: Extracts bytes from a linked structure at specific offsets, shifts them into appropriate positions using arithmetic left shifts, combines them with bitwise OR operations, and returns the resulting word value.
- `write_color_components`: Reads a word value from a linked structure, splits it into three separate components using bit shifting and masking, and writes each component to different memory locations pointed to by other addresses.
- `execute_loop_calls_2`: iterates through a range defined by a parameter and calls a function using a value constructed from bit-shifted components.
- `transform_nibble_data`: Calls a routine with a table pointer and a stack buffer, then loops over table entries applying nibble-wise comparisons and shifts to build a combined word that it stores back into the buffer and passes to another routine.
- `execute_sequence_with_checks`: Calls a routine with two structure fields and the value 512, and repeats calling a no-op routine while that call returns negative one, then stores the value 512 and the second structure field into adjacent fields before returning.
- `decode_length_prefixes`: Resolves a source pointer from a global table when none is provided, then repeatedly reads a control byte and copies the corresponding number of bytes from the source to the destination, advancing both pointers and decrementing the remaining count until the loop is exhausted.
- `decode_stream_byte`: Increments a counter in a global variable and calls another routine when a second counter is below one, then decodes a byte from a stream buffer by reading its high bits to select a case that advances a source pointer and adjusts a destination length accordingly.
- `increment_and_store_value`: Loads a 16-bit value from a global variable, adds two to it, stores the result back into another global variable, clears a byte at offset 4912 of the structure in a4, and then jumps to a shared routine.
- `advance_stream_position`: Advances a 16-bit position in a global variable by two and stores it back, then increments a byte at offset 1217 and branches away if the byte at offset 1206 is greater than zero.
- `decode_compressed_stream_2`: Decodes a compressed byte stream by reading a control byte, then copying a variable number of literal bytes and calling another routine for each byte, branching back to repeat while more data remains.
- `decode_compressed_stream_3`: Decodes a compressed stream by reading bytes from a source buffer through a circular index and writing them to a destination buffer, interpreting a leading bit pattern to determine whether to copy one, two, or more bytes.
- `copy_and_decode_stream_2`: Copies the next bytes from a source buffer into a destination buffer using a circular index, decrementing the remaining count each iteration and calling another routine when the index underflows, then decodes the stream.
- `clamp_and_advance_decode_stream`: Clamps a decoded value between the source and destination remaining counts, decrements those counts and the source pointer by the clamped amount, then reads the next byte and dispatches based on its high bits.
- `decode_compressed_stream`: Clamps a stored value against a limit and subtracts it from two counters, then calls copy_and_decode_stream and fill_buffer_with_counter before decoding a compressed byte stream whose header bits select which of several copy patterns to execute.
- `copy_and_decode_stream`: Copies bytes from a source buffer into a destination buffer using a circular index, decrementing the remaining count each iteration, then decodes a stream of length-prefixed commands that copy one, two, or three bytes and invoke another routine when a command counter reaches zero.
- `process_entity_state_updates`: Iterates through a list of 12-byte structures, clearing a flag bit and dispatching each non-skipped entry to a handler pointer stored at offset 16, interpreting command bytes at offset 12 to compute the argument passed to that handler.
- `dispatch_via_indirect_table`: Clears a 32-bit value in a global variable at offset -3414 and uses it as an index into a table at offset -42, then jumps to the routine found there.
- `save_d4_and_branch`: Saves the value in d4 to a global variable, checks that same global variable, and otherwise branches to a routine whose address is stored there.
- `iterate_entity_state_flags`: Iterates through a list of 12-byte structures, checking bit 0 of the flag field at offset 8 and calling a handler pointer at offset 8 of another structure when the bit is set.
- `increment_and_store_pointer`: If a global word equals negative three hundred and eighty-eight, it increments that word and, when it wraps to zero, calls a routine with a shifted global pointer and stores the result, resetting the counter if the result is zero.
- `accumulate_shifted_value_2`: Reads a 16-bit value from offset 26 of a structure in a5, adds to it the value at offset 22 of the same structure shifted right by one, and stores the result.
- `store_decoded_pointer`: Calls another routine with a pointer derived from a4 and stores the returned value at offset 8 of a structure reached through a5, then stores a computed pointer at offset 4 when the stored value is nonzero.
- `store_decoded_pointer_variant`: Calls another routine with a pointer derived from a4 and the constant two, stores the returned value at offset 8 of a structure reached through a5, then stores a computed pointer at offset 0 when the stored value is nonzero.
- `allocate_and_transfer_memory_block`: Allocates a block of memory and, if a flag byte at offset 33 of the structure in a5 is set, copies the pointer and size of that block into a global variable before releasing the block and clearing the stored pointers.
- `store_and_recursively_call`: Reads a value from a global table using a pointer at offset 7680 of the structure in a4, stores the result at offset 76 of the structure in a5, and if that stored value is nonzero it writes the value to offset 8 of a structure pointed to by the field at offset 68 and then calls another routine three times with the stored value plus 4, 8, and 24.
- `init_linked_list_node`: Initializes a linked list node by setting its type field based on a status byte, then recursively links child nodes and copies their data.
- `push_constants_and_call`: Pushes the constant 2 and a cleared stack slot, pushes the value at offset 7680 of the structure in a4, calls the routine at offset 356, adjusts the stack pointer, loads a structure pointer from offset 68 of the structure in a5, stores the result in offset 8 of that structure, and branches to the routine at offset 6022.
- `push_clears_and_call`: Pushes two cleared stack slots and the value at offset 7680 of the structure in a4, calls the routine at offset 356, adjusts the stack pointer, loads a structure pointer from offset 68 of the structure in a5, stores the result in offset 8 of that structure, and branches to the routine at offset 6022.
- `decode_and_store_sprite_pointer`: Checks bit 3 of a status byte in the structure in a5 and, if clear, calls the length-prefix decoder to read a source pointer, then stores two bytes from the source into offsets 32 and 33.
- `process_and_store_computed_value`: Calls another routine to build a value from a table, then stores it in a structure field and copies a block of bytes from one location to another.
- `update_animation_pointer`: Updates a pointer in a table by adding a bit-shifted value from a register to an existing value.
- `process_entity_state_updates_2`: Writes the value 32767 to a 16-bit field at offset 20686 of the global variable and, if the structure pointer at offset 19492 is non-zero and its length field at offset 4 exceeds the second parameter, iterates over a list of twelve-byte entries, calling a handler routine for each entry whose flag at offset 8 is set.
- `update_clamped_input_vectors`: Splits a 16-bit input value from a global variable into two 8-bit components and calculates the difference from their previous values stored in a structure.
- `update_clamped_values`: Reads a byte from a table indexed by a passed value and, if negative, clears a word at offset eight of the structure in a0.
- `call_empty_routine`: Sets up a stack frame, pushes the constant fifteen and two cleared words, calls a routine with the value fifteen, cleans up the stack, removes the frame, and returns without doing any work.
- `execute_conditional_callbacks`: Checks several global pointers and, if they are non-zero, executes the routines or library functions they point to.
- `execute_recursive_calls`: Calls three different routines via pointers on the stack, then calls a fourth routine, clears a longword on the stack, and calls a fifth routine before returning.
- `initialize_library_pointers`: Loads library base addresses into global variables and checks if certain library functions return zero, potentially triggering a routine that clears an array or updates a global variable.
- `invoke_copy_data_table_with_offset`: Reads a pointer from a global variable at offset minus 6366, adds it to the passed parameter, and calls a routine that copies thirty-two words from a table into a destination buffer.
- `iterate_and_call_function`: Initializes a local counter to zero, then loops thirty-two times calling a routine from a global table with a value from a pointer-indexed table and incrementing the counter, otherwise it returns.
- `clear_global_pointer_target`: Clears a longword at offset minus 773c of a structure, clears a byte at a location derived from a pointer-indexed table, then calls another routine.
- `execute_loop_calls`: Calls a routine from a table using a global pointer with a range from zero to thirty-one, then calls it again with that range reversed.
- `call_function_with_split_parameter`: Calls a routine with the constant ten, then calls another routine using a value split from a single parameter and a constant, otherwise it returns.
- `process_string_table_entry`: Uses a parameter to calculate an offset into a table, retrieves a pointer, and calls a library function using a value from a global variable.
- `update_pointer_from_string`: Retrieves a pointer or identifier from a string-based table and stores the result in a global variable, with a conditional check for a zero return.
- `traverse_entity_list`: Recursively calls another routine if a certain bit is set in a field within a list of structures.
- `empty_c_function`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `call_function_with_global_pointer`: Calls a function using a value stored at a global pointer location.
- `call_function_with_global_pointer_alt`: Calls a function using a value stored at a global pointer location using a different function pointer.
- `call_with_swapped_arguments`: Calls a routine with a global pointer, then calls another routine with two values retrieved from memory locations pointed to by global variables, swapping their order depending on a passed flag, otherwise it returns.
- `call_function_with_indirect_values`: Calls a function using two values retrieved from memory locations pointed to by global variables.
- `call_function_with_parameter`: Calls a function using a global pointer and a provided parameter.
- `empty_c_function_2`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `subtract_and_branch_on_zero_2`: Subtracts 1005 from a value in a register and branches to a location depending on whether the result is zero.
- `push_params_and_call`: Pushes a constant, a structure value and a global pointer onto the stack, then calls a routine through a pointer at offset -32352 of a4.
- `store_routine_return_value`: Calls a routine with two 16-bit values read from a global variable and stores the returned 16-bit result four bytes before a structure, then returns.
- `subtract_and_branch_on_zero`: Subtracts 1005 from the value in d0, then branches to one of two locations depending on whether the result is zero.
- `conditional_store_and_call`: Reads a value from a routine's return through a pointer, stores it at offset minus four of a structure, and if nonzero branches on a flag to call a routine with different arguments before making two further calls.
- `perform_multiple_function_calls`: Performs a sequence of four function calls that manipulate values stored in a structure, including clearing a value and copying data between locations, then returns.
- `set_structure_bounds_and_clear`: Calls a library function to create a structure, clears a memory range, and then calls another routine using a pointer or identifier retrieved from that structure.
- `update_global_with_sum`: Calls a routine with a global pointer, then runs a loop that decrements a local counter from five thousand to zero, sums values from global variables and a library call, and stores a bit-manipulated version of that sum into a global variable.
- `accumulate_global_value`: Calls a routine with a global pointer, combines values from global variables, then runs a loop that accumulates a computed value into a running total fifty times before storing the result into a global variable.
- `return_uninitialized_stack_value`: This routine returns an uninitialized value from the stack.
- `increment_global_with_sum`: Sums values from global variables and a passed value, runs a loop that decrements a counter derived from that sum, then adds five copies of a global variable and the sum into a global variable, otherwise it returns.
- `initialize_system_state_2`: Resets several global variables to zero or a constant and executes a sequence of indirect function calls and conditional branches.
- `execute_callback_list_callback`: Executes a routine or a sequence of routines retrieved from a table or a global pointer-based list.
- `call_wrapper_routine`: Calls another routine and returns.
- `load_and_call_function`: Loads two 32-bit values from a table into global variables and then calls a function pointer.
- `initialize_animation_parameters`: Calls a library function with a constant, executes an indirect call through a global pointer, then calls another library function with a different constant.
- `initialize_system_state`: Resets two 16-bit counters in a global variable, sets the counter at offset 44da to one, then calls three routines in sequence.
- `reset_global_flags`: Calls a library function with a constant, clears a global word at offset 4586, executes two indirect calls through global pointers, sets a global byte at offset 44da to one, and calls a final library function.
- `trigger_replay`: Calls another routine with a specific address and a global variable.
- `execute_multiple_initializations`: Calls a library function with a constant, then executes two subsequent indirect calls through global pointers.
- `conditionally_update_state`: Checks a 16-bit value in a global variable and, if it is zero, calls two routines in sequence.
- `set_half_state_flag`: Checks if a parameter is non-zero and, if so, calls a library function with a constant, sets a global byte at offset 452a to zero, executes an indirect call through a global pointer, and calls another library function with a different constant.
- `initialize_memory_tables`: Initializes a local variable to zero, then loops four times writing one to a location and zero to four other locations in a structure using an incrementing index.
- `sum_table_bytes`: Iteratively calls a function to fetch values from a table and accumulates certain bytes into a local variable based on provided parameters.
- `update_tables_with_calculated_offsets`: Writes ones into a byte range of a table via a global pointer, computes a value from a routine's return, stores its complement in a second table, then builds two pointer tables from a global array and calls a routine with that array.
- `initialize_game_state`: Resets several memory-mapped or global arrays to zero and configures a table of parameters based on a specific or previously set value.
- `conditional_flag_and_return`: Reads a value from a routine and, if it is zero, reads another value and returns it after setting and clearing a flag, otherwise sets a different flag and returns one.
- `execute_sequence_of_function_pointers`: Executes a series of indirect function calls using addresses or offsets derived from a global pointer, and writes a constant value to a memory location.
- `store_indexed_value`: Reads a byte from a table indexed by a global variable, multiplies it by two, and uses the result as an offset into a second table to store a value returned by a routine.
- `update_conditional_state`: Calls a library function with a constant, sets a global byte at offset 4b3d if a global word at offset 4b94 is nonzero, executes an indirect call, then reads a value from a library function and stores its low bit into a global word at offset 3c6e.
- `call_offset_routine`: Calls another routine using a value calculated from a pointer and an offset.
- `recurse_with_parameter`: Reads a global variable and passes it as an argument to itself, recursing until the value becomes zero.
- `call_library_with_parameters`: Loads a library base from a global variable and calls its function at offset 270, passing a table entry, an offset plus eight, a value from that entry, and a value six bytes later.
- `update_conditional_table_entry`: Fills a two-entry table with the value 65535, then loops over four entries and, when a flag is set, calls a routine and stores the entry at an index chosen by comparing another value.
- `compare_global_bounds`: Compares a global 16-bit value against thirty-two and, if not greater or equal, compares it against zero and, if not less than or equal, jumps to another routine.
- `copy_structure_value`: Copies a 16-bit value from offset eight of a structure into a global variable and returns.
- `recursively_call_routine`: Checks if a parameter is non-zero and, if so, calls itself with that parameter.
- `empty_c_function_3`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `update_table_data`: Loops over four entries, copying values between tables, zeroing fields when a flag is clear, incrementing and indexing into tables when set, and storing an XOR of two values.
- `test_global_word_and_maybe_return`: Sets up a stack frame, tests a global word at offset 47720, and returns immediately when that value is zero, otherwise falling through to the next instruction.
- `index_and_check_byte`: Loads a byte from offset nine of the structure in a5 into d0, indexes a byte from a table at offset 4b92 using it, and returns zero when that byte is zero, otherwise it branches to a routine at offset 4024.
- `load_and_index_routine`: Clears a word at offset minus six of the structure in a5, then loads a byte from offset nine of that structure and a byte from offset minus 14686 of the structure in a4 to index a routine pointer, storing the result back at offset minus six.
- `increment_until_table_done`: Clears a 16-bit field at offset minus four of a5, then repeatedly increments a counter at offset minus two until it exceeds three or a table entry at offset 9 of a5 indicates completion.
- `compute_index_and_store`: Loads a byte from offset 9 of a5 into d0, increments it, negates the result and adds a value from offset -8 of a5.
- `increment_and_compare`: Increments a 16-bit value at offset minus two of a structure, compares it against four and jumps accordingly, otherwise jumping to a different routine.
- `initialize_array_bounds`: Clears a byte range sized by a global variable, then loops over four flags and writes index-based offsets into the range depending on whether each flag is negative or positive.
- `compare_global_byte_values`: Initializes a 16-bit value at offset minus four of a5 to seven, loads a byte from a global variable into d0, compares it with a word from another global variable, and branches if they differ.
- `loop_and_update_flags`: Loops while a byte read from a table at offset -14494 of a4 indexed by a structure value is zero, writing a negated incremented value into a table at offset -19262 and calling a routine.
- `clear_flags_and_call`: Clears two bytes and a global 16-bit value, calls a routine, and if the cleared byte is nonzero writes one into a global 16-bit variable.
- `clear_global_value`: Clears a 16-bit value in a global variable and returns.
- `update_index_with_function_results`: Loops over four entries, calling a routine and, when the result is non-zero, storing its negation and the negation of a second result into indexed table positions.
- `load_and_call_pointers`: Calls two routines, zeroes a four-entry table of 32-bit values, loads four pointers from a library-referenced structure, and calls a routine for each non-zero pointer.
- `execute_callback_list`: Iterates through a table of four pointers and calls another routine for any non-zero pointer, then calls two library functions.
- `process_recursive_parameters`: Executes a function call using a value from a pointer and then calls itself recursively with modified parameters.
- `dispatch_indirect_calls`: Reads a pointer from a global variable at offset -30842 and passes it to a routine looked up in a table, then calls a routine through a pointer at offset -32052 passing that pointer and a fifth value, and finally calls another routine through the same table pointer passing the base pointer and three additional values.
- `dispatch_and_adjust_stack`: Reads a pointer from offset minus 30842 of the structure in a4 and calls it, then branches on a word at offset minus 15524 to invoke a routine using parameters and adjust a value at offset minus two of the stack frame.
- `call_parameterized_pair`: Calls a routine through a pointer at offset -32052 of a4 with a global pointer and zero, then calls another routine with that pointer plus incremented structure values.
- `loop_and_call_parameterized`: Calls a routine through a pointer at offset -32052 of a4 with a global pointer and zero, then initializes a counter to zero.
- `decrement_and_select_branch`: Decrements d0 three times, branching to one of three different locations each time the value reaches zero.
- `execute_parameterized_calls`: Calls a routine via a pointer using a value from a table, then calls another routine using four values retrieved from a structure.
- `call_wrapper_routine_2`: Calls a function via a pointer with three parameters, calls a second function via a pointer, and then calls another routine using the first parameter, the fourth parameter, and the result of the second function.
- `increment_and_return_sp`: Increments the 16-bit values at offsets -2 and -4 of a5, then branches to another routine.
- `increment_and_branch`: Increments the 16-bit value at offset -2 of a5 and the 16-bit value at offset -4 of a5, then branches to another routine.
- `return_stack_pointer_word`: Loads the 16-bit word located at offset -4 from the value in a5 into d0, restores the stack pointer from a5, and returns.
- `call_with_offset_parameters`: Calls a routine through a pointer using a value from a global variable and a parameter, then calls another routine through a pointer using that same value plus four parameters derived from the inputs, two of which are sums of input pairs.
- `call_via_offset_table`: Reads two bytes from offsets 4 and 8 of a table entry selected by multiplying a value by 10 and adding offsets to a base, calls a routine through a pointer passing those two bytes, and if the byte at offset 9 of the entry is non-zero calls the same routine again with the same two bytes.
- `update_table_entry_fields`: Reads a 10-byte table entry selected by an index, copies its two 16-bit fields into two local variables depending on a flag byte, then calls three routines to update a structure pointed to by a global offset.
- `update_table_data_2`: Reads several values from a table using an index and offsets, stores some of them in local variables, calls three different routines through pointers with those values, and calls a further routine when a byte read at offset nine is not zero.
- `call_subroutine_via_pointer`: Calls a routine through a pointer stored in a global table using a passed parameter.
- `execute_indirect_call`: Fetches a function pointer from a table using an offset from a base address and calls it with a parameter.
- `execute_indirect_function_call`: Fetches a function pointer from a memory location and calls it using a value passed as an argument.
- `clear_memory_buffer`: Uses three nested loops to write zero into each 16-bit slot of a multi-dimensional table, iterating four times, then twenty times, then twice over the base address.
- `add_to_table_value_2`: Adjusts a parameter using a global byte, looks up a value in a table, and adds that parameter to 16-bit words at three nearby offsets in a table addressed by an index.
- `add_to_table_value`: Calculates an address in a table using an index and an offset, then adds a value from a register to the memory at that address.
- `dispatch_on_counter_value`: Saves a stack pointer, pushes a fixed longword, and calls a dispatch routine using a value from a table.
- `test_and_negate_long`: Tests the long at offset eight of the structure in a5 and jumps away when it is nonzero, otherwise clears that long, stores the value one at offset twelve, and branches to a routine at offset 4abe.
- `test_negate_and_call`: Tests a long at offset eight of the structure in a5 and jumps away when it is zero, otherwise negates it, loads a long from offset twelve into d1 and a long from offset eight into d0, calls a routine through a pointer in a4, negates d0, stores it at offset minus four, and jumps to a fixed address.
- `call_and_store_result_chain`: Calls a routine through a pointer in a4, stores the result at offset minus four of a5, sets a global byte to zero, then calls two more routines using a value at offset 16 of a5.
- `store_and_call_concatenated`: Calls a routine, then loads a value through a pointer at offset -32494 of a4 and stores it at offset -4 of a5.
- `conditionally_set_global_byte`: Sets a global byte to zero, checks a word at offset minus 17778 of a4, sets another global byte to four if it equals four, then calls two routines using values from a5.
- `decrement_long_and_dispatch`: Tests the long in d0 and subtracts one from it twice, branching away to different locations whenever the value becomes zero after each test, and finally branches unconditionally to another routine.
- `discard_stack_longwords`: Pops three longwords off the stack pointed to by a0, discarding them, then reads a longword from the top of the stack into d0.
- `tiny_move`: Small routine of 1 instruction that copies d0 to -(a2).
- `tiny_move_2`: Small routine of 1 instruction that copies d0 to -(a7).
- `clear_frame_and_test`: Clears a 16-bit value at offset -2 of the frame in a5, tests a word at offset 12 of that frame, and if that word is zero it returns without using the value it just stored.
- `store_table_lookup_values`: Initializes a two-element loop counter and, for each iteration, scans a table of 12 entries to find the first value greater than a stored value, then stores the matching index, value, and a computed ratio into the structure in a4, adjusting the loop counter and repeating until the second iteration completes.
- `initialize_global_state`: Calls a library function through a pointer using two constants, stores the returned value in a global variable, then clears four 16-bit words in two nearby arrays of that global variable to zero.
- `call_routine_with_constant`: Pushes a constant onto the stack, pushes a value read from a global variable, calls a routine through a pointer using those two arguments, then restores the stack and returns.
- `enable_dma_channel`: An 18-instruction routine that modifies the DMA controller register to enable a DMA channel.
- `write_dma_registers`: Multiplies a parameter by sixteen, stores the result at a hardware register base, copies a 32-bit value from a global variable into that register, and sets the following register to one.
- `update_coprocessor_hardware`: Writes a longword and a word into hardware registers using an offset calculated from a provided parameter.
- `enable_dma_channels_2`: Writes the value fifteen into the DMA control register to enable DMA channels and returns.
- `write_hardware_registers`: Multiplies a parameter by sixteen, then stores two 16-bit parameters into two consecutive hardware registers using the computed offset and returns.
- `check_indexed_byte`: Loads a word from offset eight of the structure in a5, scales it as a table index, and returns zero when the indexed byte is zero, otherwise it clears d0, unwinds the stack frame, and returns.
- `index_jump_table_routine`: Clears a word at offset minus eleven, stores the value 40 at offset minus ten, loads a long from a table indexed by a word at offset eight into offset minus four, then loads a word from offset eight, extends it to a long, shifts it left by two, and indexes a jump table to load a routine address.
- `store_constants_and_call`: Stores the values one and eighty into global words and into fields of a5, then stores two into a table indexed by that field and calls a routine with a value from a5.
- `frag_move_add_bra`: Short code fragment that copies 512 to the memory at an offset from a5, then copies the memory at an offset from a5 to d0, then adds d0 to the memory at an offset from a5, then copies 1 to the memory at an offset from a5, then copies 1 to the memory at an offset from a4, then copies 40 to the memory at an offset from a4 (2 times in a row), then jumps to another point in the code.
- `write_status_values`: Writes a word to an offset of negative 14 from a5, checks a word at a negative 5298 offset from a4, and if not equal to zero, writes a word to an offset of negative 14 from a5 and a word to an offset of negative 10 from a5 before branching.
- `store_two_and_call`: Stores the value two into a word computed from a5, then calls a routine passing a word read from offset -4 of a5 and returns.
- `branch_to_routine`: A one-instruction stub that unconditionally branches to another routine and never executes any instruction of its own.
- `dispatch_via_jump_table`: Compares d0 with one, branches if it is at least one, doubles d0, loads a word from a jump table into d0, and jumps to the address computed from it.
- `jump_to_4efe`: Unconditionally jumps to the routine starting at offset 4efe and never executes any instruction of its own, so it does nothing before transferring control.
- `clear_and_set_pointers`: Clears a 17-word range of a structure in a4, calls a library function, then stores return values from two other routines into a global variable and branches into a library call when a stored value is nonzero.
- `copy_frame_and_branch`: Copies the word at offset 8 from the frame pointer into the local variable at offset -2, then unconditionally branches to the routine at offset 50ec.
- `update_table_from_lookup`: Loops while a counter is below a limit, fetching a value from a lookup table to index a second table and storing each fetched value into a destination memory area, then increments the counter.
- `call_function_conditionally`: Checks a global variable and calls a stored function pointer with a value if that variable is non-zero, then calls the same function pointer with a different constant.
- `decrement_and_update_counters`: Decrements a 16-bit counter at offset -13354 of the structure in a4, then if the counters at offsets -13444 and -13462 are both zero it runs a two-iteration loop that decrements paired counters and clears them when they reach zero, otherwise it runs a single-iteration loop.
- `update_pointer_and_call`: Calls a stored function pointer, calls another stored function pointer with zero, then copies a value from a memory location to a global variable.
- `reset_function_and_copy`: Calls a function pointer with zero and copies a value from a memory location to a global variable.
- `reset_state_and_call_subroutines`: Clears a value in a global memory location, then executes two stored function pointers, passing zero to the first and no argument to the second.
- `call_reset_and_function`: Calls two stored routines with no arguments, then invokes the function pointer at offset -32378 of the base in a4 with no argument and returns.
- `configure_dma_and_clear_flag`: Clears a global flag and calls a routine to enable a specific number of DMA channels, followed by a routine that writes a value to a memory location.
- `test_dma_base_branch`: Tests a long at offset -19334 of the structure in a4 and, unless that value is zero, branches to another routine before restoring the stack frame and returning.
- `pass_dma_base_twice`: Loads the 32-bit value stored at offset -19334 of the structure in a4 and passes it twice to the DMA channel enabler, then returns.
- `format_decimal_digits`: Splits a positive integer into its decimal digits and calls a routine for each digit using a table of pointers, skipping leading zero digits.
- `process_and_dispatch`: Loops while a counter at offset -14 exceeds one, clearing entries and decrementing the counter, then runs two similar loops and dispatches through a table when a counter is nonzero.
- `process_and_call_dispatch`: Loops while a counter at offset -14 is greater than one, clearing entries at offset -10 and decrementing the counter, then loads a byte from offset 15 into that counter and loops again calling the function pointer at offset -32292 with a computed table index until the counter reaches zero.
- `iterate_and_call_on_condition`: Loops while a counter is not zero, comparing a value from a lookup table to a constant and calling a stored function pointer with a value from a memory location when the condition is met, then decrements the counter.
- `negate_frame_value`: Tests a word at offset 8 of the frame in a5, and when that value is non-negative it negates the value in d0 before restoring the stack frame and returning.
- `load_frame_to_d0`: Copies the word at offset 8 from the frame pointer into register d0, then unconditionally branches to the routine at offset 5460.
- `init_local_and_branch`: Initializes a local variable at offset -2 to zero, then unconditionally branches to the routine at offset 5492 without executing any further instruction of its own.
- `copy_byte_sequence`: Loops while an index is below a limit, copying a byte from one memory area to another using the index, then increments the index and returns it.
- `loop_clear_flags`: Clears a byte at offset -17782 of the structure in a4, then loops calling a routine, storing its result, and updating that byte based on flag bits until the routine returns zero.
- `clear_flags_call_return`: Clears a byte at offset -17782 of the structure in a4 and a 16-bit value at offset -2 of the structure in a5, then calls the routine at 28912 and adds four bytes back to the stack.
- `tiny_unlk_rts`: Small routine of 2 instructions that removes the stack frame held in a5, then returns.
- `update_position_and_clear_byte`: Calculates a new coordinate using a pointer-based offset and calls a routine with the result, then potentially clears a byte in a buffer if a certain condition is met.
- `decompose_and_render_value`: Calls a routine with a parameter, then enters a loop that iterates six times to call another routine and a third routine using values from a table or a global variable.
- `copy_string_and_dispatch`: Copies the null-terminated string from the first argument into a buffer in a global structure, stopping at a colon or end marker, then null-terminates it.
- `loop_until_value_130`: Stores the value an address at offset 342c, then loops while that value is not 130, repeatedly calling routines, updating the stored value, setting a byte at offset 3462 to three, and draining a queue of values.
- `call_setup_return_one`: Calls the routine at 23346, loads the value one into register d0, removes the stack frame held in a5, and returns.
- `store_and_call_with_offsets`: Stores the value 3 at offset -3462 of the structure in a4, then calls another routine.
- `process_structure_entries`: Reads a 16-bit value from offset 8 of the structure in a5 and a 16-bit value from offset 12, calls another routine with them, then reads a 16-bit value from offset 1318 of the structure in a4 and a 16-bit value from offset 1338 and calls another routine with them.
- `compare_and_branch_d0`: Compares the value in d0 against the constants 80 and 2, branching to different code depending on which comparison matches, and otherwise falling through to a third branch.
- `jump_to_routine`: Unconditionally transfers control to the routine at 22374, so this routine does nothing on its own.
- `branch_into_routine`: A one-instruction stub that unconditionally branches into the middle of another routine and never executes any instruction of its own.
- `handle_disk_swap_branch`: If the byte argument equals 2 it stores 1 in the return register and returns, otherwise it calls a routine with a negative argument, stores the result in a global variable at offset -13404, and either runs a loop that repeats until the routine returns zero or invokes a function pointer stored at offset -3244 of the structure in a4.
- `handle_disk_swap_and_state_transition`: Checks a flag to determine if a disk swap or state change is required, then updates a global state variable and executes a sequence of conditional routine calls or an infinite loop.
- `call_indirect_functions_3`: Pushes three different values onto the stack and calls an indirect function three times with different arguments, then performs a tail branch to another routine.
- `call_indirect_functions`: Pushes four different words onto the stack and calls an indirect function four times with each word and a pointer from a4.
- `call_error_messages`: Calls a routine with 95 in d0, checks a value at an offset from a4, and if it is not 5, calls another routine with 105 in d0.
- `update_state_and_clear_flag`: Calls a routine with a constant, then performs a pointer assignment and clears a byte at an offset from a global variable, otherwise it enters an infinite loop if a specific value is five.
- `write_table_values`: Iterates up to five times to write values from a table into a destination via a routine call, then resets a global variable if certain conditions are met.
- `call_indirect_function_160`: It loads the function pointer at offset -32490 and calls it with the constant 160 as its argument, then returns.
- `get_and_return_value`: Calls a routine and returns a value stored in a global variable.
- `test_and_return_zero`: Tests a long at offset -19334 of the structure in a4 and jumps away when it is nonzero, otherwise loads zero into d0, removes the stack frame, and returns.
- `initialize_structure_fields`: Writes the constants 6, 1, 1, 5, 5, and 0 into several word fields of the structure in a4, then copies a 16-bit value from offset 8 of the structure in a5 into offset -3426.
- `update_clamped_counters`: If the 16-bit global at offset -13334 is zero it checks the 16-bit global at offset -13352, decrementing it and, when it reaches zero, setting the value at offset -13348 to 65535 and the one at offset -13340 to one.
- `conditional_execute_routines`: Checks several global conditions and, if satisfied, executes two different routines based on a returned value and a counter check.
- `increment_and_dispatch_counter`: Loads a 16-bit counter from a global variable, adds 7 to it, and stores both the incremented counter and another global 16-bit value onto the stack, then branches to a dispatch routine passing a value read from the stack.
- `store_values_branch`: Stores the value 1 at offset -3424 of the structure in a4 and the value 20 at offset -3422 of the same structure, then branches to the routine at 24254.
- `store_values_branch_2`: Stores the value 1 at offset -3424 of the structure in a4 and the value 40 at offset -3422 of the same structure, then branches to the routine at 24254.
- `fill_structure_from_index`: Computes a short from a field at offset -15444 of the structure in a4, stores it at offset -2 of the structure in a5, clears the word at offset -4, and then writes a set of constants and copied table values into fields of the structure in a4 depending on whether that cleared word is zero or the source field exceeds 2.
- `conditionally_fill_structure`: If the short at offset -3c54 of the structure in a4 is greater than 2, it writes a series of constants and copied values into fields at offsets -3416 through -3428 of that structure, using a value from offset -2 of the structure in a5 to index into tables at offsets -5428, -540a and -5446, then returns.
- `index_table_and_store`: Clears a 16-bit value at offset 13348 of the structure in a4, loads a short from offset 2 of the structure in a5, extends it to a long, and doubles it to index a table at offset 21514 of the structure in a4, storing the fetched short at offset 13344.
- `store_values_branch_3`: Stores the value 1 at offsets -341c and -3428 of the structure in a4 and the value 404 at offsets -341a and -3418 of the same structure, then branches to the routine at 24254.
- `dispatch_by_d0_value`: Tests the value in d0 against the constants 1, 7, 2, 9, and 9 using successive decrements, branching to a different label after each match.
- `call_output`: Wrapper that calls the dos library function Output and returns its result to the caller.
- `copy_string_to_buffer`: Copies bytes from a source pointer to a destination pointer until a zero byte is encountered, including the terminator.
- `compute_string_length`: Walks forward through a zero-terminated byte string and returns the number of bytes before the terminator.
- `fill_buffer_with_counter`: It copies the 16-bit loop counter from the stack into d0 and the destination pointer into a0, then loops writing the current counter value as a byte to the location pointed to by a0 and incrementing that pointer until the counter reaches zero.
- `clear_word_and_branch`: Clears the word at offset -2 of the structure in a5 and then branches into another routine.
- `load_word_branch`: Loads the word at offset 12 of the structure in a5 into d5 and then branches to the routine at 24380.
- `call_loader_and_check_result`: Calls the pointer-checking routine, saves its result in d4, and returns immediately if that result is not the value -1.
- `store_bytes_in_loop`: Writes the byte in d4 to the location pointed to by a2, advances that pointer, and decrements the counter in d5, repeating the write until the counter reaches zero.
- `update_circular_buffer_status`: Clears bit 3 of a byte at offset 12 of a structure, checks bit 2, and if bit 2 is set, calls load_structure_and_check using the structure as a pointer.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `calculate_and_clear_offset`: If a bit is set in a value at offset 16 of a5 and a pointer in a2 is non-zero, subtracts the difference between two elements in a2 from a value at offset 12 of a5, clears the first two words of the structure in a2, and calls another routine.
- `frag_moveq_bra`: Short code fragment that loads 0 into d0, then jumps to another point in the code.
- `compute_array_difference`: Calls another routine, then if bit 2 of a byte at offset 12 of a2 is clear, subtracts the difference between the second and first elements of an array in a2 from the returned value; otherwise, it adds the difference between the first and third elements to the returned value.
- `calculate_pointer_difference`: Checks if a2 is null, otherwise it moves a pointer from offset 4 of a2 to a0, subtracts a2 from a0, stores the result in d0, subtracts d0 from a 16-bit value at offset -4 from a5, and stores the result back into offset -4 from a5 before returning.
- `compare_pointers_and_call_loader`: Copies the long pointer stored at the address in a2 into a0, compares it with the pointer at offset 4, and calls the byte-loading routine if the copied pointer is less than or equal to the stored one.
- `increment_pointer_read_byte`: Copies the long pointer stored at the address in a2 into a0, increments that pointer, reads the byte it points to into d0, sign-extends it to a word and masks it to the low byte, then branches to the routine at 24628.
- `check_masked_byte_flags`: Reads the byte at offset 12 of the structure in a2, masks off all but bits 4, 5 and 6, and returns immediately if that masked value is zero, otherwise it discards its work and returns.
- `clear_flag_and_scan_table`: Clears bit 2 of the byte at offset 3 of the structure in a2, then returns immediately if the 16-bit value at offset 8 is zero or if bit 7 of that same byte is set.
- `set_bit_branch`: Sets d0 to 16, sets bit 4 of the byte at offset 12 of the structure in a2, sets d0 to 255, then branches to the routine at 24672.
- `accumulate_and_read_byte`: Copies d4 into d0, sign-extends it to a long, adds the long at offset 8 of the structure in a2 to it, stores the result at offset 4 of that structure, then reads a byte through the pointer in a2 (which it increments), masks it to a byte, and branches to the routine at 24672.
- `frag_link_move_jsr_movea_tst_bne_moveq`: Short code fragment that creates a stack frame in a5, then copies a2 to the stack, then calls another routine, then copies d0 to a2, then tests d0, then branches if the last result was not zero, then loads 0 into d0, then copies the top of the stack to a2, then removes the stack frame held in a5, then returns.
- `push_and_branch`: Pushes two values from a5 onto the stack, calls another routine, adjusts the stack pointer, and branches to another location.
- `call_and_test_pointer`: Saves registers to the stack, calls a routine using a pointer from offset 16 of a5, tests a byte at the address in a2, and branches to another routine if the byte is non-zero.
- `compare_and_modify_bytes`: Compares bytes from a table in a2 with a table in a1, and if they match and are non-zero, subtracts a byte from a1 and branches to another routine or increments a pointer in a2.
- `frag_move_jsr_cmp_addq_bne_moveq_bra`: Short code fragment that copies the memory at an offset from a2 to the stack, then copies the memory at an offset from a5 to the stack, then calls another routine, then copies d0 to d4, then compares d0 with 65535, then adds 6 to a7, then branches if the last result was not zero, then loads 0 into d0, then jumps to another point in the code.
- `frag_movea_move_bra`: Short code fragment that copies the memory at an offset from a5 to a0, then copies d4 to the memory at an offset from a0, then copies the memory at an offset from a5 to a0, then copies 1 to the memory at an offset from a0, then copies the memory at an offset from a5 to d0, then jumps to another point in the code.
- `traverse_and_modify_linked_structures`: Checks whether the pointed-to word equals the ROM signature, then walks a list of entries, resolving each pointer through a table and zeroing table slots while copying values and filling a structure with fixed constants and computed offsets, and frees memory on exit.
- `compare_byte_and_return_pointer`: It loads the destination pointer into a0 and the comparison value into d0, then reads successive bytes from that pointer.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `restore_registers_jump`: Pops a return address from the stack into a0, pushes d2, d3 and a4 onto the stack, pushes a0 back onto the stack, then jumps to the routine at 26232.
- `jump_to_popped_pointer`: It pops a pointer off the stack into a0, restores registers d2, d3 and a4 from the stack, and jumps to the function pointer in a0.
- `calculate_offset_and_check`: Creates a stack frame, saves registers, calls another routine, multiplies a word from the stack by 6, and uses the result to calculate an address via a global variable and a constant from a4; it then performs comparisons and branches based on the value in d4.
- `perform_seek_with_error_check`: Calculates a value from a14 of a5, pushes it and other values onto the stack, calls a routine, and if the result is not negative one, calls an error handler and writes the result to a global variable.
- `call_seek_wrapper`: Clears two 32-bit values on the stack, pushes the 32-bit value from a2 onto the stack, calls another routine, restores the stack pointer, and branches to another routine.
- `pass_argument_to_table_search`: It pushes its argument onto the stack, calls the table-searching routine, cleans up the stack, and returns.
- `frag_link_movem_movea_jsr_moveq_bra`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies the memory at an offset from a5 to a2, then calls check_flag_and_call_2, then copies the memory at an offset from a4 to a3, then loads 0 into d4, then jumps to another point in the code.
- `loop_and_compare_d4`: Multiplies d4 by 6, tests a value in a table using the result as an index, and if non-zero, enters a loop that increments d4 and compares it against a value from a4 until the condition is met.
- `handle_file_operations`: Checks bit 1 of a word at offset 12 of a5, calls a routine with a pointer in a2, and if successful, calls a routine to delete a file, calls an error handler, and potentially calls a routine at an offset from a4.
- `frag_pea_move_jsr_addq_bne_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then copies a2 to the stack, then calls call_io_err, then copies d0 to d6, then adds 8 to a7, then branches if the last result was not zero, then calls another routine, then copies d0 to d5, then jumps to another point in the code.
- `frag_pea_jsr_move_addq_beq_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then pushes the address of a location in the code onto the stack, then calls call_library_vector_552_3, then copies d0 to d7, then adds 8 to a7, then branches if the last result was zero, then copies d7 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `perform_file_operations`: Pushes two arguments onto the stack, calls a routine, pushes a third argument, pushes a zero, pushes a value from d6, and calls another routine before branching to a nearby location.
- `close_file_if_flag_set`: Checks if bit 10 and 11 are set in a 16-bit word at offset 12 of a5; if they are, it pushes d6 onto the stack, calls another routine, sets d5 to 4, stores d5 at offset -13328 from a4, sets d0 to -1, restores registers from the stack, unlinks a5, and returns.
- `update_table_entry_3`: Calculates an offset using d4, loads a value from a table at a3, and if bit 3 of a byte at offset 12 of a5 is set, calls a routine with a pointer from d6.
- `check_and_dispatch_error`: Checks a 16-bit value at offset 4 of the structure in a2, and if its low two bits equal 1 it calls check_and_store_error.
- `check_and_store_error`: Loads a 16-bit value from offset 4 of the structure in a2 and masks its low bits with 3, then compares the result with 1.
- `read_file_and_report`: Calls a routine with a pointer from a global variable and two values from the structure in a5, and if the result is -1 it stores the error code from another routine at offset -13328 of the structure in a4 before returning that -1.
- `copy_register_branch`: Copies d5 into d0 and then branches to the routine at 25752.
- `check_library_signature`: Pushes several registers on the stack, loads a pointer from the stack, checks whether the word it points at equals the library signature, and if so adds 4 to that pointer and branches away to a dispatcher routine.
- `update_table_entries`: It computes offsets from a global base, calls a helper routine, then walks a table of short pairs.
- `manage_library_resources`: It calls the function pointer at offset -552 and, when the result is nonzero, repeatedly calls the function pointer at offset -66 until it returns a negative value, then calls the one at offset -150.
- `safe_memory_copy`: The routine copies a specified number of bytes from a source to a destination, handling overlapping memory regions by copying backwards if the destination address is higher than the source.
- `clear_memory_and_call_function`: Clears a block of memory using a loop and then calls a function pointer retrieved from a global variable.
- `execute_library_calls`: Performs an exception return, calls an indirect function via a pointer in a6, and then calls another indirect function via a pointer in a4 before returning.
- `load_pointer_register`: It loads the address of a fixed data location into a pointer register and then returns.
- `tokenize_string_buffer`: Parses a text buffer into individual null-terminated tokens, skipping whitespace and handling quoted strings, then stores pointers to each token in a table of 32-bit entries.
- `tiny_move_3`: Small routine of 1 instruction that copies d0 to d0.
- `load_seventeen_bit_branch`: Stores the decimal value 32767 into register d0 and then branches to continue execution inside another routine.
- `copy_string_with_limit`: Copies bytes from a source pointer to a destination pointer, stopping at a null terminator or when a counter reaches negative one, and ensures a null terminator is written at the next destination byte if the counter expires first.
- `copy_string_pad_zeros`: Copies bytes from a source to a destination up to a specified count or until a null terminator is found, then fills any remaining bytes in the count with zeros.
- `multiply_32_bit_values`: Computes the full 64-bit product of two 32-bit values using the cross terms of their 16-bit halves.
- `open_icon_library`: Links the a5 register, pushes a stack frame, loads a library base from a5, pushes a library name, calls the library open routine, stores the returned base at offset -13326 of the structure in a4, and returns if the open failed.
- `store_library_results`: Chains a series of library calls and, when they succeed, stores returned pointers and values into a structure at offsets 156, 152, 160 and 154, then clears a flag and returns.
- `tiny_move_4`: Small routine of 1 instruction that copies d0 to d5.
- `perform_signed_division`: Reads two signed inputs, flips the sign flag based on their signs, calls another routine and optionally negates its result, then combines that result with the second input into a 32-bit value.
- `prepare_signed_division`: Pushes two registers, clears a high word, negates the d0 and d1 inputs when they are negative while counting the negations, calls a division routine, and copies the result from d1 into d0 before branching away.
- `call_and_return_concatenated`: Calls another routine and returns a 64-bit value formed by concatenating the original D1 contents with the value left in D1 by the call.
- `recursive_call`: Calls another routine and then returns.
- `compute_64bit_division`: Splits a 64-bit value into 32-bit halves and, when the upper half is nonzero, repeatedly doubles a pair of words while propagating carry and conditionally subtracting a divisor.
- `swap_and_rotate_words`: Swaps the high and low words of a value, then repeatedly doubles a pair of words while propagating carry and performing conditional subtractions fifteen times.
- `copy_byte_and_branch_2`: Copies a byte from a global variable to a pointed-to location, increments the source counter, masks the value to a byte, and branches away.
- `copy_byte_and_branch`: Copies a value from a global byte into a pointed-to location, increments the source counter, masks the value to a byte and then branches away.
- `iterate_memory_range`: Sets up a loop that calls another routine while incrementing a pointer by 22, comparing the pointer against a value derived from a global variable, and returns a pointer from a2 if the comparison condition is met.
- `check_pointer_and_return`: Loads a pointer from offset 8 of a5 into a2, moves the value at that pointer into d0, and branches if d0 is non-zero; otherwise it sets d0 to 255 and returns.
- `process_buffer_and_callbacks`: Checks bits in a byte at offset 12 of a2, calls a circular buffer manager, calls a routine using a pointer from a2, and conditionally calls other routines using pointers at offsets 8 and 18 of a2 before clearing several fields in the structure at a2.
- `load_structure_and_check`: Sets up its stack frame, saves d4 and a2, loads the pointer from offset 8 of the stack and the address of a table at offset 6a50, stores that table address at offset 34 of a4, and returns immediately if bit 2 of the byte at offset 12 of the loaded structure is clear.
- `compare_structure_fields`: Checks bit 2 of the byte at offset 3 of the structure in a2 and, if it is clear, compares the word at offset 0 with the word at offset 4 of that structure.
- `reset_structure_and_branch`: Compares a word at offset 12 of the structure in a5 to -1 and returns without effect if it is not -1.
- `dispatch_on_structure_fields`: Checks a word at offset eight of the structure in a2 and calls a routine when it is zero, then compares a word at offset four and branches based on whether it equals one, storing values and setting status bits along the way before returning a computed value.
- `add_words_and_append_byte`: Adds two words stored in a structure, stores the sum back, sets bit 2 of a status byte, appends a byte from a global location to a buffer and increments the buffer pointer.
- `validate_pointer_range`: Checks if a byte at offset 12 of a structure pointed to by a2 is non-zero, and if so, verifies if a pointer incremented by 22 is within a specific range before returning zero.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_clr_move_bra`: Short code fragment that clears the memory at a2, then clears the memory at an offset from a2 (2 times in a row), then copies a2 to d0, then jumps to another point in the code.
- `set_flag_and_store`: Calls a routine and, if the result is zero, stores one at offset 16 and the address at offset 8 of the parameter structure, otherwise stores 1024 at offset 16, sets bit 1 of the byte at offset 12, and possibly sets bit 7.
- `set_flag_and_call_routine`: Sets bit 1 of the byte at offset 12 of the structure in a2, then loads a pointer from the stack into offset 8 of that structure.
- `frag_link_movem_movea_bra`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies the memory at an offset from a4 to a2, then jumps to another point in the code.
- `loop_and_call_routine`: Stores a pointer from a2 in a3, increments a 32-bit value from offset 4 of a2 by 8, pushes the new value and the original pointer onto the stack, calls a routine using a pointer from a4, and loops if the value in d0 is not zero until it clears a 32-bit value at offset -20114 from a4.
- `allocate_and_store_pointer`: Stores the address of a global variable at offset -17272 of the structure in a4, calls a constructor routine with an offset and zero, and if the returned pointer is non-null stores a value and the parameter into its fields before returning an incremented pointer.
- `store_pointer_and_branch`: Stores a pointer from a global variable, copies a global pointer into a structure, saves the structure pointer to a global location and then branches away.
- `forward_parameter_field`: The routine forwards the second field of its parameter structure to another routine and then returns.
- `frag_link_movem_suba_movea_bra`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then subtracts a3 from a3, then copies the memory at an offset from a4 to a2, then jumps to another point in the code.
- `traverse_and_update_list`: Compares a value to a pointer, and if not equal, enters a loop that updates a pointer to the next item in a list and copies data using another routine.
- `frag_move_beq_bra`: Short code fragment that copies a3 to d0, then branches if the last result was zero, then copies the memory at a2 to the memory at a3, then jumps to another point in the code.
- `frag_move_addq_jsr_moveq_bra`: Short code fragment that copies the memory at a2 to the memory at an offset from a4, then copies the memory at an offset from a2 to d0, then adds 8 to d0, then copies d0 to the stack, then copies a2 to the stack, then calls another routine, then loads 0 into d0, then adds 8 to a7, then jumps to another point in the code.
- `validate_and_call_indexed`: Checks whether the parameter is negative, greater than a field at offset -5182 of the structure in a4, or indexes a zero entry in a table at offset -5192.
- `check_interactive_entry`: Loads a value from a5, multiplies it by 6, indexes a table at offset -17296 of the structure in a4, pushes the fetched pointer, calls a routine, and returns 1 when that routine reports the value is non-zero.
- `set_zero_then_branch`: Loads the value zero into register d0 and then branches to another routine.
- `handle_io_error`: Calls a routine, and if the result is non-zero, calls another routine and writes the result to a global variable before returning.
- `frag_moveq_bra_2`: Short code fragment that loads 0 into d0, then jumps to another point in the code.
- `check_and_dispatch_zero`: Checks a 16-bit value at offset 4 of the structure in a2, and if its low two bits equal 0 it calls check_and_store_zero.
- `check_and_store_zero`: Loads a 16-bit value from offset 4 of the structure in a2 and masks its low bits with 3, then compares the result with 0.
- `write_file_and_report`: Calls a routine with a pointer from a global variable and two values from the structure in a5, and if the result is -1 stores the error code from another routine at offset -13328 of the structure in a4 before returning that -1.
- `transfer_and_branch`: Copies the 32-bit value in d0 into d0 and then branches to another routine, passing control onward without returning.
- `check_flag_and_call_2`: Calls a routine via a global pointer with two arguments, then if bit 12 of the result is set it checks a signed word at offset -13542 of the structure in a4 and, when that word is nonzero, calls another routine before returning the result.
- `call_then_branch_zero`: Calls a routine via a global pointer, then loads zero into d0 and branches to another routine.
- `execute_write_sequence`: Links the frame pointer, pushes a size argument and a routine address onto the stack, and calls a function via a global pointer to process a global variable.
- `execute_indirect_functions`: Checks a global pointer and, if non-zero, executes the routine pointed to by that address, followed by another indirect function call.
- `validate_and_close_entry`: Indexes into a table using a parameter and checks whether the value is out of range or the entry is empty, storing a failure code and returning negative in that case.
- `call_library_vector_18`: Library stub: loads a library base from a global variable and calls the library function at offset minus 18 of that base, returning its result to the caller.
- `call_library_vector_6`: Library stub: loads a library base from a global variable and calls the library function at offset minus 6 of that base, returning its result to the caller.
- `call_library_vector_12`: Library stub: loads a library base from a global variable and calls the library function at offset minus 12 of that base, returning its result to the caller.
- `dispatch_via_jumptable`: Looks up a routine address in a table indexed by a global variable and jumps to it to dispatch the call.
- `call_close`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `call_create_proc`: Library stub: loads its arguments and the dos library base, calls CreateProc and returns its result to the caller.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a4, so the target is only known at run time.
- `call_current_dir`: Wrapper that calls the dos library function CurrentDir and returns its result to the caller.
- `call_date_stamp`: Wrapper that calls the dos library function DateStamp and returns its result to the caller.
- `call_delay`: Wrapper that calls the dos library function Delay and returns its result to the caller.
- `call_delete_file`: Wrapper that calls the dos library function DeleteFile and returns its result to the caller.
- `call_dup_lock`: Wrapper that calls the dos library function DupLock and returns its result to the caller.
- `call_info`: Wrapper that calls the dos library function Info and returns its result to the caller.
- `call_input`: Wrapper that calls the dos library function Input and returns its result to the caller.
- `call_io_err`: Wrapper that calls the dos library function IoErr and returns its result to the caller.
- `call_is_interactive`: Wrapper that calls the dos library function IsInteractive and returns its result to the caller.
- `call_lock`: Wrapper that calls the dos library function Lock and returns its result to the caller.
- `call_lock_2`: Wrapper that calls the dos library function Lock and returns its result to the caller.
- `indirect_jump_stub_2`: Jump stub: passes control to an address held in or computed from register a4, so the target is only known at run time.
- `call_open`: Wrapper that calls the dos library function Open and returns its result to the caller.
- `jump_via_indirect_table`: Reads a 32-bit value from a global variable at offset -3414, indexes a table using that value at offset -42, and jumps to the routine found there.
- `call_read`: Wrapper that calls the dos library function Read and returns its result to the caller.
- `call_seek`: Wrapper that calls the dos library function Seek and returns its result to the caller.
- `call_seek_2`: Wrapper that calls the dos library function Seek and returns its result to the caller.
- `call_un_load_seg`: Wrapper that calls the dos library function UnLoadSeg and returns its result to the caller.
- `call_un_lock`: Wrapper that calls the dos library function UnLock and returns its result to the caller.
- `call_un_lock_2`: Wrapper that calls the dos library function UnLock and returns its result to the caller.
- `call_indexed_routine`: Reads a pointer from a table indexed by a value stored in a global variable, then calls the routine at that address and returns.
- `call_write`: Wrapper that calls the dos library function Write and returns its result to the caller.
- `call_library_vector_168`: Library stub: loads a library base from a global variable and calls the library function at offset minus 168 of that base, returning its result to the caller.
- `call_library_vector_108`: Library stub: loads a library base from a global variable and calls the library function at offset minus 108 of that base, returning its result to the caller.
- `call_library_vector_216`: Library stub: loads a library base from a global variable and calls the library function at offset minus 216 of that base, returning its result to the caller.
- `indirect_jump_stub_3`: Jump stub: passes control to an address held in or computed from register a4, so the target is only known at run time.
- `call_library_vector_414_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `indirect_jump_stub_4`: Jump stub: passes control to an address held in or computed from register a4, so the target is only known at run time.
- `call_library_vector_198_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `indirect_jump_stub_5`: Jump stub: passes control to an address held in or computed from register a4, so the target is only known at run time.
- `call_library_vector_294_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_132_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `indirect_jump_stub_6`: Jump stub: passes control to an address held in or computed from register a4, so the target is only known at run time.
- `call_library_vector_210_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `indirect_jump_stub_7`: Jump stub: passes control to an address held in or computed from register a4, so the target is only known at run time.
- `call_library_vector_372_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 372 of that base, returning its result to the caller.
- `invoke_library_function_552`: Resolves a library base from a global variable and invokes the library function located at offset 552 of that base, then returns.
- `call_library_vector_552_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_498`: Library stub: loads a library base from a global variable and calls the library function at offset minus 498 of that base, returning its result to the caller.
- `call_library_vector_174`: Library stub: loads a library base from a global variable and calls the library function at offset minus 174 of that base, returning its result to the caller.
- `indirect_jump_stub_8`: Jump stub: passes control to an address held in or computed from register a4, so the target is only known at run time.
- `call_library_vector_378`: Library stub: loads a library base from a global variable and calls the library function at offset minus 378 of that base, returning its result to the caller.
- `call_library_vector_306_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 306 of that base, returning its result to the caller.
- `call_library_vector_384_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.
- `call_library_vector_480`: Library stub: loads a library base from a global variable and calls the library function at offset minus 480 of that base, returning its result to the caller.
- `call_library_vector_462`: Library stub: loads a library base from a global variable and calls the library function at offset minus 462 of that base, returning its result to the caller.
- `call_library_vector_246`: Library stub: loads a library base from a global variable and calls the library function at offset minus 246 of that base, returning its result to the caller.
- `call_library_vector_390`: Library stub: loads a library base from a global variable and calls the library function at offset minus 390 of that base, returning its result to the caller.
- `call_library_vector_198_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_360_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 360 of that base, returning its result to the caller.
- `call_library_vector_222`: Library stub: loads a library base from a global variable and calls the library function at offset minus 222 of that base, returning its result to the caller.
- `call_library_vector_240`: Library stub: loads a library base from a global variable and calls the library function at offset minus 240 of that base, returning its result to the caller.
- `call_library_vector_456`: Library stub: loads a library base from a global variable and calls the library function at offset minus 456 of that base, returning its result to the caller.
- `call_library_vector_306_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 306 of that base, returning its result to the caller.
- `call_library_vector_486`: Library stub: loads a library base from a global variable and calls the library function at offset minus 486 of that base, returning its result to the caller.
- `call_library_vector_342`: Library stub: loads a library base from a global variable and calls the library function at offset minus 342 of that base, returning its result to the caller.
- `call_library_vector_348`: Library stub: loads a library base from a global variable and calls the library function at offset minus 348 of that base, returning its result to the caller.
- `call_library_vector_354_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 354 of that base, returning its result to the caller.
- `call_library_vector_66`: Library stub: loads a library base from a global variable and calls the library function at offset minus 66 of that base, returning its result to the caller.
- `call_library_vector_288`: Library stub: loads a library base from a global variable and calls the library function at offset minus 288 of that base, returning its result to the caller.
- `call_library_vector_60`: Library stub: loads a library base from a global variable and calls the library function at offset minus 60 of that base, returning its result to the caller.
- `call_library_vector_54`: Library stub: loads a library base from a global variable and calls the library function at offset minus 54 of that base, returning its result to the caller.
- `call_library_vector_228`: Library stub: loads a library base from a global variable and calls the library function at offset minus 228 of that base, returning its result to the caller.
- `call_library_vector_96_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_library_vector_90_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_78_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_60_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 60 of that base, returning its result to the caller.
- `call_library_vector_66_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 66 of that base, returning its result to the caller.
- `call_library_vector_72`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.
- `call_library_vector_78_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_96_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_library_vector_198_5`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_204`: Library stub: loads a library base from a global variable and calls the library function at offset minus 204 of that base, returning its result to the caller.
- `call_library_vector_384_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.
- `call_library_vector_270`: Library stub: loads a library base from a global variable and calls the library function at offset minus 270 of that base, returning its result to the caller.

### TV Sports Basketball (1990)(Cinemaware)[cr PNA](Disk 1 of 2).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### TV Sports Basketball (1990)(Cinemaware)[cr PNA](Disk 2 of 2).adf:bootblock

- `boot_entry_2`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_3`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_4`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_5`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_6`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_4`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_36`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_5`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_7`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_6`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_7`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_8`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_8`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_38`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_9`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_9`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_10`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_11`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_12`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_39`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_10`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_13`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_37`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_40`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_41`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_11`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_14`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_12`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_13`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_38`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_42`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_39`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_40`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_41`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_43`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_15`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_14`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_15`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_16`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_44`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_42`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_43`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_44`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_45`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_45`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_46`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_46`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_47`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_47`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_48`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_16`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_17`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_49`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_48`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_50`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_49`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_51`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_50`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_52`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_53`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_51`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_54`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_52`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_17`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_18`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_55`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_53`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_56`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_18`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_19`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_20`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_21`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_54`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_57`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_22`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_23`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_55`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_58`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_19`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_20`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_21`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_22`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_23`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_59`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_24`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_24`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_25`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_26`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_25`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_26`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_27`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_56`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_28`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_29`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_30`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_31`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_27`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_28`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_29`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_30`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_31`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_32`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_33`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_57`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_60`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_34`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_35`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_61`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_32`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_36`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_62`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_63`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_33`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_34`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_35`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_37`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_library_vector_144`: Library stub: loads a library base from a global variable and calls the library function at offset minus 144 of that base, returning its result to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `init_and_call_routines`: Initializes a structure via a5, then calls two routines referenced from function pointers stored at offsets -32536 and -32548 of the structure in a4, and returns zero.
- `double_and_store_byte`: Reads a byte from a structure, doubles its value, stores the result back into the same structure, clears a word at the top of its stack frame, and branches to another routine.
- `update_sprite_attribute_table`: Iterates a counter from zero up to a byte-sized limit stored at offset 74 of the structure in a4, copying a 16-bit value from offset 74 of the structure in a5 into several attribute tables and clearing their secondary metadata.
- `initialize_memory_blocks`: Sets several global variables or memory locations to specific values and clears a series of byte-sized memory locations using a loop.
- `clear_memory_blocks`: Zeros out six word-sized memory locations in a global variable using a loop that increments a counter and repeats while the counter is less than six.
- `update_memory_tables`: Copies a byte from a source table indexed by a parameter into a global variable, forces a comparison byte to seven, and then copies four word-sized entries from two source tables into two destination tables using a loop.
- `loop_and_write_bytes`: Calculates an address using a5 and a4, reads a byte, and enters a loop that writes bytes to an address calculated from a5 and a4, decrementing two counters in the stack frame until they reach specific limits.
- `initialize_string_buffer`: Allocates a memory buffer and initializes it with a specific header, then updates several global state pointers and flags.
- `copy_d0_to_d5`: Copies the 32-bit value in register d0 into register d5 and returns.
- `process_callback_list`: Iterates through a list of function pointers and executes them, then passes a calculated size to another routine.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_state_and_update_flags`: Initializes a block of state fields in the structure in a4 to fixed values, then calls a routine and invokes the function pointer at offset 32622.
- `update_sprite_attributes`: Calls three other routines to initialize state, then loops through a table of sprite descriptors, setting color and flag bytes and invoking a routine to update each sprite's display position and attributes.
- `map_byte_to_offset`: Sets up the stack frame, loads the constant 0 into d0, then reads a byte from offset 9 of the structure in a5 into d0.
- `jump_to_other_routine`: Jumps to another routine and returns without doing anything else.
- `empty_return_routine`: It is an empty routine that returns immediately.
- `compute_offset_from_value`: Compares the byte in d0 against a fixed set of values and, when it does not match any of them, stores the signed difference from 217 into the return register, otherwise it returns zero.
- `restore_stack_and_return`: Restores the stack pointer from a5 and returns without doing anything else.
- `clear_global_word`: Clears the 16-bit value at offset -19348 of the structure in a4 by writing a zero word there, then returns.
- `update_global_pointers`: Executes a function pointer and then copies values from a table or structure into several global variables.
- `call_subroutines`: Calls two subroutines via pointers, passing zero as an argument to the first one.
- `update_match_timer_state`: Maintains a small state machine that counts down or up a timer field by three per call until it reaches its target, then sets a flag byte and decrements a counter, and when a separate five-step counter reaches zero it invokes another routine.
- `set_conditional_values`: Sets certain global bytes or words based on the value of a parameter and then executes a function pointer.
- `update_sprite_attributes_2`: Sets certain global words, then enters a loop that calls another routine and updates a global word with a modulo-reduced value.
- `call_with_table_value`: Reads a 32-bit argument from a table at an index derived from the upper word of the parameter, then calls the function pointer at offset -32418 with that value and returns.
- `reset_and_configure_game_state`: Clears eight 16-bit slots in a table by storing the value nine, zeroes two adjacent 16-bit fields, and resets several state variables and counters.
- `reset_global_state_3`: Checks if a 16-bit value at offset -19474 of the structure in a4 is non-zero, and if so, calls a routine via a pointer at offset -7786, clears that value, and then calls three other routines.
- `execute_callback_sequence_3`: Clears the stack, pushes 39 onto the stack, calls a routine, adjusts the stack, clears the stack, calls another routine, adjusts the stack, and branches to another routine.
- `initialize_game_state_parameters`: Pushes zero and the constant 26 onto the stack and calls a modification routine, then pushes values 10, 7, and 1 and calls a table transformation routine.
- `fill_array_with_parameter`: Calls the function pointer at offset -32460, then loops from the start value to the end value, writing a 32-bit value from offset -31494 and the parameter word into a table, and calling the function pointer at offset -32490 with 31 each iteration, then returns.
- `adjust_word_and_branch`: Sets up a stack frame, stores a word from the parameter structure into a global location, and returns immediately when a second word is zero, otherwise adding thirty to it, storing the result back, decrementing the original, and branching to another routine.
- `update_entity_attribute_loop`: Loops over a table using a 16-bit index, copying a 16-bit value from a computed offset into a slot four bytes before the index, and increments the index until it reaches the value ten bytes past the index.
- `scale_table_entries`: If the second parameter word is zero it stores zero, otherwise it loops over the range and for each of eight slots writes either zero or the source value scaled by six plus 31 into a destination table, then returns the loop counter.
- `resolve_state_index_by_table`: Looks up a value in a table indexed by a counter in the structure in a4 and, if it matches the argument and is less than 8, returns it unchanged.
- `store_indexed_word`: Reads a word from a table indexed by a value at offset -17940 of the structure in a4 and stores it into the word at offset -2 of the structure in a5, then returns.
- `frag_cmpi_bne_jsr_moveq_bra`: Short code fragment that compares the memory at an offset from a4 with 17, then branches if the last result was not zero, then calls frag_link_move_ext_bra, then loads 8 into d0, then jumps to another point in the code.
- `handle_opponent_selection_input`: Tests a global word and branches if zero, then reads a byte from a table indexed by a decremented global word into another global.
- `display_team_selection_screen`: Pushes string pointers and coordinates onto the stack and calls a text-drawing routine via a4 to display two messages.
- `frag_moveq_bra_3`: Short code fragment that loads 8 into d0, then jumps to another point in the code.
- `process_state_from_table_index`: Reads a word from a global variable at offset -17996 of a4, decrements it by 1, uses it as an index into a byte table at offset -31368 to load a value into a global word.
- `initialize_and_loop_clear`: Writes three words to specific offsets from a4, enters a loop that clears a word at offset 336 from an address calculated using a5 and a4, and repeats this eight times.
- `clamp_and_decrement_value_2`: Calculates a value by subtracting 32 from a 16-bit word at offset -20104 of a4 and dividing by 8, then uses this to index into a table at a4; if a specific byte at that index is zero and the calculated value is non-negative, it decrements the value at offset -20104 of a4 and loops.
- `frag_cmpi_bge_move_bra`: Short code fragment that compares the memory at an offset from a4 with 38, then branches if the comparison was greater or equal, then copies 42 to the memory at an offset from a4, then copies the memory at an offset from a4 to the memory at an offset from a4, then jumps to another point in the code.
- `empty_c_function_6`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `calculate_and_call_routines`: Calls a routine using a pointer from a stack-allocated word, calculates a value based on a word from a structure and a constant, stores a result in a local variable, and then calls another routine with several parameters including a calculated value and a pointer.
- `search_table_for_pattern`: Walks a table of 60-byte records, inspecting the first byte and scanning inner bytes until it finds a matching slot, then returns a combined value of the found index and a pointer offset.
- `empty_c_function_7`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `modify_byte_from_table`: Subtracts 1 from a word at offset -17996 of a4, uses that value to index into a table at offset -31368 of a4, and writes the resulting byte to offset -20074 of a4.
- `discard_stack_longwords_2`: Pops ten 32-bit values from the address register a0 into d0, discarding each one, then performs a no-op move of d0 to itself and falls through without returning.
- `execute_until_zero`: Calls the function pointer at offset -32532 while two global shorts are non-zero, then calls the function pointer at offset -32712 and the one at offset -32214 with 100, then returns.
- `process_scaled_table_entries`: Performs several initial setup calls, then enters a loop that reads a byte from a table at offset -31368 of a4, performs multiple calculations involving multiplication by 34 and addition of various constants to determine indices, and calls a routine multiple times with these calculated values.
- `parse_string_delimiters`: Scans a buffer of 64-byte records, returning early if it finds byte 2, and otherwise replacing each semicolon delimiter with a null terminator while skipping past any byte 2, then loops forever over the records.
- `frag_link_move_ext_bra`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a4 to d0, then sign-extends d0, then jumps to another point in the code.
- `execute_subroutine_and_unlk_2`: Pushes a byte from a4 to the stack, calls a routine via a pointer from a4, and then updates two bytes at offsets in a4 based on the result in d0 and a comparison.
- `frag_move_subq_muls_bra`: Short code fragment that copies the memory at an offset from a4 to d0, then subtracts 3 from d0, then multiplies d0 by 180 (signed), then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_cmp_bcc_asl_move_jmp`: Short code fragment that compares d0 with 4, then branches if the carry flag is clear, then shifts d0 left by 1, then copies a location in the code to d0, then jumps to another point in the code.
- `frag_bsr_unlk_rts`: Short code fragment that calls another routine, then removes the stack frame held in a5, then returns.
- `transform_and_iterate_attributes`: Pushes three words onto the stack and calls a routine, then pushes 24 and calls another routine.
- `calculate_and_call_routine`: Sets a word at offset -6 of a5, pushes it to the stack, calculates an index from a word at offset -2 of a5, loads a long from a table at offset -25348 of a4, pushes several values to the stack, and calls another routine.
- `loop_and_call_with_calculated_index`: Calculates an index using a value from offset -2 of a5, loads a long from a table using that index, calls another routine, increments the value at offset -2 of a5, and loops while that value is less than 4.
- `copy_player_sprite_attributes`: Copies sprite attribute bytes from two source tables into a destination table using two nested loops, indexing the sources by two player indices, then clears a block of 16-bit values and stores player-derived values into a structure.
- `find_table_entry_match`: Checks a condition on a global structure and returns 1 if it fails, otherwise searches a table of 12-byte records for a matching entry and returns the product of a stored byte and a sign flag, or 0 when no record matches.
- `dispatch_indexed_routine`: Allocates stack space, clears a word on the stack, and pushes the constant 21.
- `adjust_and_dispatch_from_table`: Copies a 16-bit word from a table indexed by offset -17620 in a4 into the word at offset -2 of the structure in a5, then subtracts 32 from a value read at offset 8 of that structure.
- `restore_frame_and_return`: Restores the previous frame pointer and returns immediately, performing no other work.
- `dispatch_from_table`: Compares d0 with nine and, when it is less, doubles d0 and uses it to index a jump table, then branches to the selected entry without returning.
- `load_word_and_jump`: Loads a 16-bit word from offset -4 of the pointer in a5 into d0, then jumps to the routine at 10424 without returning.
- `adjust_counter_with_bounds`: Compares a 16-bit word at offset -18632 of a4 to 3, and if it is not less than 3, decrements it; it then checks if a word at offset -18524 of a4 is between 16 and 20, and if so, subtracts 16 from that word and stores the result at offset -8 of a5.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `adjust_counter_value`: Compares a word at a negative offset of a5 to one and, if not equal, adds eight to a word at a negative offset of a4 and performs a wrap-around subtraction of eighteen if the result is less than eighteen before branching.
- `xor_and_update_global`: Calculates an offset using a value from the stack, performs an XOR operation between a byte from a table and a global word, stores the result back in the global word, and branches to another routine.
- `manage_state_buffer_update`: Clears a flag at offset 19420 of the structure in a4 and, if it was already set, runs a sequence of state and buffer updates that swap two 32-bit values through a global pointer, loops a handler while a per-player flag is set, and stores a computed state index.
- `pack_division_result`: Takes a signed value, subtracts 32 from it, and packs the remainder and quotient of division by 8 into a single 32-bit result, returning 0 when the value is below 32.
- `update_buffer_offset`: Copies a stored value into a working slot, adds a scaled table lookup to it, and loops adjusting the value by a step until it leaves the valid range or a table entry is found, then stores the final value and its shifted index.
- `update_index_and_clamp_value`: Multiplies a global index by six, adds the product to a value at offset 19034 of the structure in a4, and stores the result back.
- `update_global_values`: Copies several dwords or words from a source table or pointer-based memory to a set of global variables and clears two or certain global variables to zero or one.
- `call_with_calculated_offset`: Adds a parameter to a value from a global variable, uses the low word of that sum as an index into a table to read a byte, multiplies it by four, adds the high word of the parameter, and calls the function pointer obtained from another global variable with the parameter and that computed value, then returns.
- `update_pointer_and_state`: Updates a pointer or a global word with a value from another memory location and conditionally sets certain global words based on a parameter.
- `clear_memory_and_assign`: Clears a range of 28 bytes in a memory block, sets a global word to 0, calls two routines, and stores the return value of the second call into a global word.
- `execute_multiple_calls`: Calls a sequence of function pointers from a global table, storing some return values and passing values retrieved from a structure field to later calls, then returns.
- `set_constant_recursively`: Calls a routine to write a constant value to a memory location, then calls another routine with two arguments, and finally calls itself recursively if a word at a specific offset in a structure is non-zero.
- `conditional_function_execution`: Calls a function, then if two global shorts are non-zero writes a constant to a memory location and calls another function with a value from a global variable, and always makes a final call, then returns.
- `execute_set_constant`: Calls a function, then calls another function to write a constant value to a memory location, followed by a final function call, then returns.
- `empty_c_function_4`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `update_table_with_parameter`: Calls another routine with the constant 21, performs several word-sized copies between a table and a global variable, and calls the same routine again with 21.
- `compare_and_call_routines`: Clears offsets 8 and 10 of a structure in a5 if they equal 64, then pushes several values onto the stack to call a routine, and potentially calls another routine based on a comparison with a value from a4.
- `branch_on_offset_value`: Pushes a word onto the stack, calls a routine, and then loads a word from offset -4b22 of a4 into d0 before branching to another location.
- `call_routine_with_text_and_parameters`: Pushes a word and a pointer to a string containing the text WEST VS EAST onto the stack, pushes values from a5 and other constants, calls another routine, and branches to an earlier instruction.
- `execute_triple_calculation`: Calculates a value based on a word from offset 8 of a5, calls a routine, performs arithmetic on the result, and then calls another routine using a value from offset 10 of a5.
- `execute_triple_calculation_branch`: Calculates a value based on a word from offset 8 of a5, calls a routine, performs arithmetic on the result, and then calls another routine using a value from offset 10 of a5, before branching to another routine.
- `branch_on_register_values`: Checks if d0 is zero, if it is one, or if it is seven, and branches to different locations based on these checks; otherwise it branches to another routine.
- `frag_move_jsr_addq_unlk_rts_2`: Short code fragment that copies 1 to the stack, then calls another routine, then adds 2 to a7, then removes the stack frame held in a5, then returns.
- `frag_link_move_cmp_bls_bra`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to d0, then compares d0 with the memory at an offset from a5, then branches if the comparison was lower or same (unsigned), then copies 30 to the memory at an offset from a5, then copies 25 to the memory at an offset from a5, then jumps to another point in the code.
- `setup_render_parameters`: Configures rendering parameters by setting up stack values, calling drawing functions with various coordinates and parameters, and then performs cleanup operations.
- `process_movement_values_2`: Processes movement calculations by performing arithmetic operations on values from memory, calling a function with computed results, and setting specific flags based on conditions.
- `calculate_position_offset_2`: Performs arithmetic calculations on position values from memory locations, adds constants to results, and calls a function with these computed values.
- `calculate_position_offset`: Performs arithmetic calculations on position values from memory locations, adds constants to results, and calls a function with these computed values before returning a stored value.
- `frag_link_move_bra`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to the memory at an offset from a5, then jumps to another point in the code.
- `update_ball_grid`: Reads ball position data from local variables, performs arithmetic operations on the coordinates, and stores the result into a grid table using the modified coordinates as an index.
- `update_ball_collision_data`: Updates collision-related data for a ball by reading from a grid table and storing results in local variables.
- `check_ball_collision`: Tests if a ball's horizontal position exceeds a calculated threshold based on a global table, and updates a local counter accordingly.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `update_ball_position`: Updates ball position coordinates by processing movement values and storing results in local variables.
- `initialize_grid_data`: Initializes grid data by clearing memory locations in a table, then conditionally sets specific values based on input parameters and loop iterations.
- `frag_tst_beq_move_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then copies 4 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_clr_move_bra_2`: Short code fragment that clears the memory at an offset from a5, then copies 7 to the memory at an offset from a4, then copies the memory at an offset from a5 to the memory at an offset from a5, then jumps to another point in the code.
- `update_grid_entry`: Writes the value 249 to a memory location in a table, then increments a counter until it reaches 8.
- `display_win_percentage_label`: Calls a routine via a4 to draw text at fixed coordinates, then checks the sum of two words at offsets 8 and 10 of a5; if zero it branches to render a zero-percent string, otherwise it branches to compute and display the percentage value.
- `compute_percentage_display_value`: Calls a routine via a4 passing the sum of two words at offsets 8 and 10 of a5 along with the value at offset 8 multiplied by 100, then compares those two words and stores either 25 or 30 into the word at offset -2 of a5 depending on which is larger.
- `frag_move_bra_3`: Short code fragment that copies 25 to the memory at an offset from a5, then jumps to another point in the code.
- `render_text_with_coordinates`: Calls a text rendering function with a string pointer from the program counter and a global value, then calls another routine via a4 passing fixed coordinates 190 and 184 along with the word at offset -2 of a5 as a color or style parameter, before unlinking the stack frame and returning.
- `update_buffer_from_table`: Clears a local buffer of 29 bytes, then iterates through a range reading values from a table and incrementing a byte in the buffer based on comparison logic, then returns.
- `compare_table_bytes`: Calls a routine using a pointer from a4, then compares a byte from a table at offset -19167 of a4 using indices from offsets -17782 and -17780 of a4, and performs a final test on a byte from the table.
- `push_data_and_call`: Moves two words from offsets -18134 and -18132 of a4 to offsets -2 and -4 of a5, pushes a pointer to a string to the stack, pushes a long from offset -25322 of a4 to the stack, calls another routine, and then branches to another routine.
- `compare_and_store_properties`: Compares a byte from a table at offset -4adf of a4 using indices from offsets -4576 and -4574 of a4.
- `process_series_and_properties`: Calculates an address using a word at offset -2 of a5 multiplied by 34, pushes it to the stack, and calls another routine.
- `process_series_data`: Calls a routine three times using various offsets and values from a5, performs a multiplication and subtraction, and then calls a routine with the result before branching to another routine.
- `invoke_and_branch_into_routines`: Invokes a routine stored at offset -17620 in a4 with a value from offset -24608, then calls a routine at offset -17660 with the result.
- `branch_into_routine_2`: Unconditionally branches forward into the middle of another routine and does not return.
- `store_routine_results`: Calls three stored routines with different arguments, storing each return value at offset -14 of the structure in a5, then calls a fourth stored routine with a single argument and sets a byte at offset -19426 to 1 if a table value is below 25 and a field at offset 24 is zero.
- `conditional_call_sequence`: Calls a function with two parameters and two constants, and if the return value is non-zero makes two more calls with different arguments before returning the final result, otherwise returns zero.
- `copy_buffer_with_offset`: Copies dwords from a pointer-based table, calls another routine, and conditionally writes incremented bytes to a calculated memory offset.
- `accumulate_table_values`: Calls two stored routines with no arguments, then runs a nested loop that adds word values from two regions of a table into a destination table at computed offsets, repeating 14 times for the outer loop and 14 times for the inner loop.
- `update_table_with_max_value`: Iterates through a loop comparing values in a table and updates a global table with a new value if it is larger, storing the source index, then returns.
- `copy_values_and_call`: Copies six 32-bit values from various offsets of a table into a global variable, then calls a routine with four arguments and, if the return value is non-zero, calls two more stored routines before returning the same non-zero flag.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `find_marker_and_call`: Loops through a table, incrementing an index while the byte at each position is not six, then calls a routine three times with the found index, the index, and the index plus one before returning.
- `populate_buffer_from_table`: When the high word of the first parameter is six it copies two bytes from a table into a destination buffer using an offset, otherwise it checks a table and updates a local counter.
- `swap_array_elements`: Searches a table for a matching value and swaps two adjacent elements in that table if a certain condition is met, repeating this process in a loop.
- `map_buffer_indices`: Sets a stack value based on a conditional call when a parameter byte equals 2, initializes two loop counters, then loops 30 times copying bytes from a source table to a destination table at computed offsets whenever a read byte is non-zero.
- `empty_c_function_5`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `empty_c_function_8`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `initialize_and_reorder_pixel_buffer`: Clears a secondary buffer by iterating through a 29 by 29 grid of 16-bit values.
- `compare_and_recurse_table`: Loops through a table of 16-bit values, and whenever two adjacent entries are equal it calls another routine with the following index, then advances by 14 and repeats until the counter reaches 16.
- `compare_and_swap_values`: Reads two word values from offsets 116 and 174 of a table indexed by the parameter, then compares entries in another table and either calls itself with the high byte, calls itself without returning, or masks the parameter to its low word before returning.
- `calculate_index_offsets_and_reorder_table`: Clears a counter array of 29 elements in a structure, then iterates through a range of indices to compare calculated differences between values in a table and increments counters based on those comparisons.
- `swap_table_values`: Reads two word-sized values from offsets 116 and 174 of a table indexed by the parameter, then swaps them back into the same two offsets of that table.
- `update_table_with_sum`: Reads two adjacent short values from a table indexed by the parameter, adds them together, and passes the sum along with a pointer and the decimal constant 65539 to a routine, then calls a second routine twice.
- `process_pixel_value_differences`: Clears an array of 28 rows by 4 short counters, then, while any row's first byte is greater than 1, compares pairs of adjacent bytes in that row and increments counters and calls another routine based on whether each byte is larger or smaller than its neighbor.
- `find_matching_differences`: Iterates through a table and compares two values, storing an index and a difference into a destination table if a match is found.
- `short_processing_routine`: A short routine of fifteen instructions that performs its work and then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `branch_and_set_system_bit`: Branches to a subroutine, returns when the carry flag is clear, and then sets a bit in a system byte.
- `call_subroutine_only`: A single instruction that branches to a subroutine and does not return.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_and_btst_beq_movea_jmp_rts`: Short code fragment that copies a fixed memory address to d1, then masks d1 with a fixed memory address, then tests bit 4 of d1, then branches if the last result was zero, then copies 36528 to a5, then jumps to the address in a5, then returns.

### TV Sports Basketball (1990)(Cinemaware)[cr PNA](Disk 2 of 2).adf:Fluff.BOLT (raw code file, load address unknown)

- `clear_indexed_entry_field`: Computes an address by adding the sign-extended word in d0 multiplied by 22 to a base offset of 62 from a6, then clears the byte at that address minus 32757.
- `clear_memory_and_reset_hardware`: Loops d0 times writing a zero word through a0 and incrementing a0 each iteration.
