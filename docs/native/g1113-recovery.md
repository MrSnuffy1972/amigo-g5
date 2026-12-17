# Game 1113 (tv sports basketball (1990)(cinemaware)[a]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01113). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1827236 top-level bytes in 52 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 28 of 28 units identical (bytes and relocations), 10 raw-word lines |
| Functions named and described | pass, 1057 of 1057 named (0 author symbols), 1057 of 1057 described (372 by rule, 532 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 4266 of 4266 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 400361 bytes, 2 functions |
| Independent decoder cross-check (Ghidra against capstone) | 23047 of 23047 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 626903 |
| code | 77646 |
| data | 750560 |
| padding | 12191 |
| unused | 359936 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| More | 19 | 2321 | 79 |
| Type | 2 | 434 | 15 |
| Assign | 2 | 456 | 9 |
| EndCLI | 2 | 208 | 3 |
| Dir | 2 | 911 | 46 |
| Echo | 2 | 241 | 10 |
| Lab | 1 | 2 | 1 |
| Execute | 2 | 495 | 11 |
| Copy | 2 | 2183 | 101 |
| Makedir | 2 | 211 | 4 |
| CD | 2 | 494 | 12 |
| EndIf | 1 | 2 | 1 |
| If | 2 | 480 | 17 |
| IconX | 12 | 806 | 37 |
| Disk-Validator | 1 | 386 | 1 |
| TV Sports Basketball (1990)(Cinemaware)[a](Disk 1 of 2).adf:bb | 3 | 8490 | 446 |
| TV Sports Basketball (1990)(Cinemaware)[a](Disk 1 of 2).adf:bootblock | 1 | 11 | 1 |
| TV Sports Basketball (1990)(Cinemaware)[a](Disk 2 of 2).adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 120 | 120 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 492 | 11 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3565 | 110 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1071 | 15 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 2 |
| TV Sports Basketball (1990)(Cinemaware)[a](Disk 1 of 2).adf:pgame.BOLT (raw code file, load address unknown) | 1 | 0 | 0 |
| TV Sports Basketball (1990)(Cinemaware)[a](Disk 2 of 2).adf:Fluff.BOLT (raw code file, load address unknown) | 1 | 95 | 2 |
| TV Sports Basketball (1990)(Cinemaware)[a](Disk 2 of 2).adf:pgame.BOLT (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- extended reference run ignored: it does not re-execute 5 of the 4318 PCs the canonical run logged (4313 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- runtime segment an address: 48 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 183 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 520 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 711 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 2 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 92 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- tv sports basketball (1990)(cinemaware)[a](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[a](Disk 1 of 2).adf:pgame.BOLT: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- tv sports basketball (1990)(cinemaware)[a](disk 2 of 2)/TV Sports Basketball (1990)(Cinemaware)[a](Disk 2 of 2).adf:Fluff.BOLT: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- tv sports basketball (1990)(cinemaware)[a](disk 2 of 2)/TV Sports Basketball (1990)(Cinemaware)[a](Disk 2 of 2).adf:pgame.BOLT: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate
- 3 never-loaded region(s), 400361 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `execute_callback_and_return` (More): Calls another routine, then calls a second routine, and finally calls a function pointer stored in a register before returning. Kind: callback-based integrity or environment check. Pass path: the instruction following the indirect call (*unaff_A3)().

## Functions


### More

- `parse_command_string`: Parses a command string by iterating through characters to extract tokens, handling quoted strings and converting specific character sequences into newline or escape characters, then stores the resulting tokens into a structure.
- `restore_patch_state`: Retrieves a pointer from a global structure and saves a parameter into a slot within a structure pointed to by that pointer.
- `load_and_initialize_file_data`: Parses a file header to populate a structure with metadata and then loads associated data into memory.
- `iterate_table_with_function`: Iterates through a table of four values, passing a pointer from a structure and each value from the table to another routine.
- `validate_input_buffer`: Calls another routine twice with specific parameters and then loops through a buffer to check if each byte falls within several allowed ranges, returning 0 if a byte is invalid or the loop exceeds 79 iterations.
- `process_entity_input_state`: Sets a field at offset 60 of the structure to 1 and enters a loop that calls another routine until it returns a non-zero value.
- `dispatch_entity_update_actions`: Tests a long at offset 60 of the entity in a2 and branches to an exit if non-positive; otherwise calls a flag dispatcher and then an entity updater with the entity pointer.
- `execute_callback_and_return`: Calls another routine, then calls a second routine, and finally calls a function pointer stored in a register before returning.
- `initialize_entity_state`: Sets a 32-bit field at offset 60 and a 16-bit field at offset 94 of a structure to 1 and 0 respectively, calls another routine with a pointer and zeroed arguments, stores the result in a field at offset 76, calls itself recursively if a field at offset 100 is non-zero, and enters a loop that calls another routine while certain conditions regarding a field at offset 60 and values within a table are met.
- `update_entity_and_increment_counter`: Calls another routine twice with arguments derived from the input pointer, stores the second result into a field of the pointed-to structure, and if a flag field is zero it increments a short located at an offset from a pointer stored in the structure.
- `parse_buffer_content`: Calls another routine twice to check a buffer, then scans the buffer for a newline or form-feed character, and if a form-feed is found, modifies the buffer content and sets a flag at offset 94 of a structure.
- `process_entity_list`: Determines a loop limit based on fields at offset 164 and offset 102 of a structure, then iterates to call another routine, a loop that calls another routine using a pointer from a table and a global variable, and calls another routine using a global variable and the structure.
- `handle_search_loop`: Uses a flag in an argument block to select a global variable and repeatedly calls another routine, updating a counter and looping while a search result is zero.
- `initialize_handler`: Runs a sequence of calls to another routine using arguments from a parameter block and a global variable, returning the result of one of those calls.
- `check_flag_and_call`: Calls another routine with two arguments, then checks a short value at offset 98 from a pointer and conditionally calls another routine with one argument.
- `draw_scroll_window_bounds`: The routine calls a drawing routine using a pointer and a certain value, then calls another routine using a value or offset from a pointer-based structure.
- `draw_text_window_range`: The routine calls a drawing routine with a fixed or zeroed argument, then calls another routine with a decremented value derived from a pointer-based structure.
- `draw_text_line`: Uses a handler pointer to call drawing primitives while iterating over a text buffer, tracking line count and stopping if a certain character or flag is encountered.
- `dispatch_recursive_pointer`: The routine calls another routine with a single argument, then calls another routine using a pointer from a structure and a global variable.
- `set_flag_and_forward`: Checks a field in a passed structure, optionally sets a flag in a remote structure, and calls another routine using a global variable.
- `dispatch_by_flag`: Selects two pointers based on a flag in a parameter block and calls another routine using either a global variable or a table entry.
- `dispatch_handler_by_flag`: Reads a flag from a parameter block and calls another routine with either three references to a global variable or a value from a table entry.
- `clamp_negative_result`: The routine calls another routine twice with the same first argument and different third arguments, then clamps a negative return value to zero before returning it.
- `consume_from_buffer`: Checks a size field in a structure and, if a certain condition or partial way is met, updates several offset or remaining size fields and calls another routine with a pointer derived from the structure.
- `recursively_process_buffer_segments`: If a field at offset 120 is non-zero and a field at offset 116 is not 4096, it calls itself recursively with a pointer into the structure and a size from offset 120.
- `update_scroll_window`: Calculates a target position for a window based on provided offsets and compares it against the current window bounds.
- `read_line_from_buffer`: Repeatedly calls another routine to read bytes from a source buffer into a destination buffer, stopping at a newline or a fixed limit, and appends a null terminator.
- `copy_null_terminated_string`: As part of library code, this routine copies bytes from a source pointer to a destination pointer until a null terminator is encountered.
- `convert_string_to_uppercase`: Iterates through a null-terminated string and converts any lowercase ASCII letters to uppercase by subtracting a constant.
- `parse_signed_decimal`: Parses a signed decimal integer from a null-terminated character string, handling an optional leading sign.
- `call_library_function_with_mask`: Checks if a pointer in a structure or table is non-null, then calls a library function using a base address from a global variable and a provided mask.
- `process_message`: Recursively processes a structure by invoking another routine on certain fields and string arguments, then conditionally updates structure fields and invokes further routines.
- `build_message_buffer`: The routine obtains a pointer from another routine and then calls another routine with that pointer, a constant, a stack-allocated buffer containing the input parameter, and a size of one.
- `copy_entity_data`: The routine obtains a handle from another routine and, if valid, reads a value from that handle, passes it to another routine together with a small stack buffer, and copies two fields from the handle into the caller-provided structure.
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
- `extract_byte_from_call`: Calls another routine with a pointer to a small stack buffer and a constant, returning a byte from that buffer if the call returns certain a value, otherwise returning negative one.
- `call_global_and_checksum_buffer`: Invokes a function pointer stored in a global variable, then computes a rolling checksum over a stack buffer until a null terminator is found.
- `tiny_move_rts`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `modular_inverse_32bit`: The routine performs a 32-bit modular reduction or a 16-bit modulo operation depending on the size of an input value, using repeated doubling and subtraction, and returns a combined 32-bit result.
- `multiply_32_bit_integers`: The library code computes the 32-bit product of two 32-bit registers using 16-bit partial products.
- `forward_call_to_helper`: Calls one helper and returns, with no other work.
- `frag_move_bsr_rts`: Short code fragment that copies d2 to the stack, then copies d1 to d2, then copies d0 to d1, then calls another routine, then copies d1 to d0, then copies the top of the stack to d2, then returns.
- `negate_result_on_flag`: Calls a helper for a value and negates that value when the flag the helper leaves in an address register is nonzero.
- `call_and_negate_on_flag`: Calls a helper, then returns its first result, or the negation of that result when the second result left in an address register is nonzero.
- `invoke_table_entry`: The library code invokes a function pointer retrieved from an offset within a global variable.
- `store_byte_and_increment`: Stores a byte from register d0 into the memory location pointed to by a3 and increments a3.
- `call_library_vector_276`: Library stub: loads a library base from a global variable and calls the library function at offset minus 276 of that base, returning its result to the caller.
- `allocate_message_entry`: The routine attempts to allocate a message buffer, and if successful, populates several fields of that buffer with parameters and a value from another routine before dispatching it.
- `delete_port`: The routine removes the port from a global list if a specific field is non-zero, sets status fields to indicate deletion, frees the associated signal bit, and releases the memory block.
- `compare_strings_with_wrap`: Compares two null-terminated strings byte by byte, skipping the check if the first string contains a newline character.
- `setup_pointer_chain`: Stores the address of its pointer argument into the memory location pointed to by the argument, adds four to that stored value, clears the next word in the pointed-to block, and stores the original pointer value into the following word.

### Type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `move_and_branch_2`: Copies a longword from d1 to d0 and then branches to another location.
- `initialize_type_from_table`: Initializes a type structure by reading indexed entries from a table in a0 (using offsets 0, 4, 8, 12, 16, 20 as sub-pointers) and loading corresponding resources via repeated calls through a5 with a priority of 232.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `compute_sprite_offset_and_call_handler`: Reads a longword from offset 220 of the structure in a1, shifts it left by 2, adds the longword at offset 224, then uses that sum as an index into a byte table pointed to by a0.
- `dispatch_sprite_event_code`: Computes an index from a longword at offset 220 of the structure in a1 shifted left by 2 plus the longword at offset 224, reads a byte from a table in a0 at that computed offset, loads it into d1 along with command 240 in d0 and a pointer from offset 300 of a2 into a4, then calls through a5.
- `advance_frame_and_check_type_flags`: Increments a frame counter at offset 224 of the structure in a1, then compares it against a byte value from the table at a0 indexed by the long at offset 220 of a1, branching out if the counter is greater or equal.
- `initialize_allocation_blocks_sequentially`: Sets a long at offset 616 of the structure in a2 to 1, then repeatedly calls an allocator function through a5 with size 232 and destination pointers from offsets 216, 220, 248, 292, and 148 of a2.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_move_movea_jsr_jmp`: Short code fragment that copies 232 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `read_line_with_newline_check`: Reads characters one at a time through a dispatch routine via indirect call, storing each character result into the pointer in a1.
- `read_characters_until_newline_or_form`: Calls a routine through a5 with command 16 to read a character from the input source at global offset 224 of a2.
- `free_resource_handles_conditionally`: Tests two global variables at offsets 604 and 608 in the structure pointed to by a2; if either is nonzero, it passes that value as d1 along with command code 12 in d0 and a handle from the structure (offsets 244/252 or 248/256) in a4, calling through a5 twice per nonzero variable.

### Assign

- `find_max_and_prepare_buffer_4`: Walks a linked list to find the maximum value in a field, then writes a header and fills a buffer with sequential words.
- `transfer_register_and_branch_3`: Moves a longword from register d1 to register d0 and then performs a short branch to another routine.
- `initialize_team_structure`: Initializes a team/player structure pointed to by a1: stores its element count, computes sub-table pointers at offsets 208 and 244, clears counters at offsets 472 and 476, allocates buffers via dispatch calls with type code 502, then conditionally loads additional data from indexed tables based on flags in a descriptor array pointed to by a0.
- `initialize_type_from_table_2`: Reads type descriptor entries from a table indexed by values stored in a structure pointed to by a1, allocating buffers via a dispatch call for each entry.
- `allocate_and_initialize_table_entry`: Reads an index from offset 492 of the structure in a1, scales it by four, and loads a pointer from the table in a0 into offset 496.
- `swap_table_entries_and_allocate_buffers_2`: Swaps long values between indexed positions in a table using indices from offsets 472 and 492 of the structure in a1, then calls an allocator through a5 with size 516 for entries at offset 500 and at offset 40 plus the shifted index, and swaps the two indices when the entry at offset 4 of the indexed position is nonzero.
- `swap_table_entries_and_allocate_buffers`: Swaps long values between indexed positions in a table using indices from offsets 472 and 492 of a1, then calls an allocator through a5 with size 502.
- `allocate_and_initialize_entry`: Calls a routine via function code 20 with parameters from the structure in a1 (offsets 32, 4, 20) and stores the result at offset 8.
- `indirect_jump_stub_10`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.

### EndCLI

- `find_max_and_prepare_buffer_5`: Walks a linked list to find the maximum value in a field, then writes a header and fills a buffer with sequential words.
- `transfer_register_and_branch_4`: Copies the contents of register d1 into register d0 and then performs a short branch to another location.
- `initialize_graphics_resources`: Sets flags in a structure pointed to by a2, computes addresses by shifting and adding, then repeatedly calls a routine through a5 with operation codes loaded into d0 and data in d1/d2/d3 to allocate or configure graphics bitmaps and buffers; conditionally clears a word, decrements a counter, and jumps to a6 at the end.

### Dir

- `find_max_and_prepare_buffer_6`: Walks a linked list to find the maximum value in a field, then writes a header and fills a buffer with a sequence of incrementing words.
- `transfer_register_and_branch_5`: Moves the contents of register d1 into register d0 and then performs an unconditional short branch to another location.
- `process_animation_frame_sequence`: Iterates over animation frame data indexed by a counter at offset 536 of the structure, reading byte values from a lookup table via an index stored at offset 4 and dispatching on specific byte codes (35, 37, 39, 40, 124) through a function pointer.
- `advance_animation_frame_pointer`: Computes a pointer into a data table by adding a frame index stored at offset 536 of the structure in a1 to a base value from offset 640 of the structure in a2, scaling the sum by four, and stores the resulting long word at offset 540.
- `update_structure_pointers_2`: Loads a value from an offset of a structure into a register, calls another routine, then loads a second value from a different offset of the same structure into a register and calls that same routine again before branching back.
- `update_structure_pointer`: Loads a pointer from an offset in a structure into a register, calls another routine, then checks a second offset in the same structure; if that value is non-zero, it loads that value into the register and calls the same routine again before branching.
- `dispatch_entity_type_id`: Loads a value from offset 544 of a structure in a1 and compares it against several constant values.
- `check_frame_and_byte_counters`: Increments a counter at offset 536 of the structure in a1, compares it against a limit from offset 644 of a2, and branches if not exceeded.
- `frag_tst_bne_moveq_jmp_2`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `advance_event_queue_and_dispatch`: Increments a counter at offset 532 of the structure in a1, reads a byte from a table indexed by that counter and the value at offset 8 of the structure, stores it at offset 660 of the structure in a2, then copies and clears fields at offsets 644 and 648 of a2 into offsets 536, 540, and 544 of the a1 structure.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `compare_byte_with_global_value`: Reads a byte from a table indexed by the word at offset 0 of the structure in a1 plus one, combined with the long at offset 548, and stores it at offset 552.
- `compare_longword_against_constants`: Compares a longword from offset 552 of a1 against several constant values, branching to different locations depending on the comparison results.
- `frag_moveq_add_bra_2`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `copy_bytes_between_table_entries`: Reads two bytes from table a0 at indices d1 and d2 (scaled by 4), stores them into offsets 8, 12, and 16 of the structure in a1, then loops copying bytes from one region of table a0 to another region offset by the value at offset 8, incrementing a counter at offset 20 until it exceeds the limit at offset 16.
- `add_and_store_byte`: Adds the values at offset 8 and offset 12 of a structure in a1, then stores the resulting byte at an offset in a0 calculated from the value at offset 4 of the structure in a1 shifted left by two.
- `indirect_jump_stub_11`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.
- `conditional_fill_and_call`: Calls a routine, stores the result in a1, and if the result is not zero, performs an indirect jump; otherwise, it calls two more routines with specific d0 and a4 values.
- `push_value_onto_stack_frame`: Reads the index from offset 4 of a1, shifts it left by 2 to form a byte offset, stores the long at global offset 632 into the buffer in a0 at that offset, then stores the first long from a1 into the buffer four bytes higher.
- `frag_bne_moveq_jmp`: Short code fragment that branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `frag_move_lsl_moveq_cmp_ble_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then loads 0 into d2, then copies an indexed entry from a0 to d2, then copies d2 to the memory at an offset from a1, then loads 1 into d1, then copies d1 to the memory at an offset from a1, then compares d1 with the memory at an offset from a1, then branches if the comparison was less or equal, then jumps to another point in the code.
- `frag_moveq_jmp`: Short code fragment that loads 255 into d1, then jumps to the address in a6.
- `scan_buffer_for_special_characters`: Computes an index by shifting the long at a1 left by 2 and adding the value at offset 8 of a1, then reads a byte from the buffer in a0 at that computed position.
- `frag_moveq_add_bra_3`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_moveq_jmp_2`: Short code fragment that loads 0 into d1, then jumps to the address in a6.
- `iterate_table_entries_calling_handler`: Reads a byte from a table in a0 indexed by d1 scaled by 4, stores it at offset 4 of the structure in a1, then enters a loop starting with counter 1 stored at offset 8.
- `frag_moveq_move_bra_3`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_moveq_move_bra_4`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_moveq_move_bra_5`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_move_lea_lsr_moveq_movea_jsr_bra`: Short code fragment that copies the memory at an offset from a1 to d2, then loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then loads 28 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `dispatch_command_by_character_code`: Reads a long value from offset 12 of the structure in a1 and compares it against three constants: 65, 68, and 73 (ASCII characters A, D, I).
- `frag_moveq_add_bra_4`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `indirect_jump_stub_12`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.
- `process_player_state_transitions`: Decrements several countdown timers stored as bytes at negative offsets from registers a5 and a0, then initializes fields in the structure pointed to by a1 including zeroing longwords at offsets 320 through 348 and storing values from a table indexed by d1.
- `check_flag_call_with_368`: Tests a longword at offset 332 of the structure in a1, branching forward if it is zero; otherwise loads values from offsets 88, 48 and 8 into d3, d2 and d1, sets d0 to 368, adjusts a4 by subtracting 4088, calls the function at a5, stores d1 into offset 320 of the structure in a1, then branches forward.
- `frag_tst_beq_clr_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was zero, then clears the memory at an offset from a1, then jumps to another point in the code.
- `allocate_field_goal_slot`: Calls a function pointer with constant 368 and an offset from a base pointer derived from offset 432 of the structure in a2, storing the returned value at offset 320 of the object in a1.
- `update_field_goal_state`: Checks whether a field value at offset 324 of the structure in a1 is zero; if nonzero, reads a pointer from a table indexed by the first element of the structure, calls a helper routine (function ID 376) to clear it, then checks two adjacent bytes from another table for the value 58 and decrements the first byte if not equal.
- `check_field_goal_state`: Checks if a field value equals 2, then updates several state fields via helper calls using function IDs 368, 376, and 392, storing results back into the structure at offsets 356, 360, 340, 328, and 363.
- `process_queue_entries_conditionally`: Checks three global flags at offsets 620, 600 of the structure in a2 and offset 344 of the object in a1, exiting early if any indicate an inactive state.
- `frag_moveq_add_move_lea_lsr_movea_jsr_b`: Short code fragment that loads 2 into d1, then adds the memory at an offset from a1 to d1, then copies d1 to d2, then loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then copies 368 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `query_move_queue_twice`: Calls a routine via a5 with command 360 and a pointer from offset 272 of the structure in a2, then calls it again with command 360 and a pointer decremented by 2944 bytes.
- `parse_path_entry_and_allocate_child`: Stores a value into a table indexed by a doubled register, then calls function code 72 with argument -1 to query or allocate an entry.
- `scan_buffer_for_delimiters`: Checks a count at offset 56 of the structure in a1; if nonzero it stores that count plus 1 into a table in a0 indexed by offset 4.
- `validate_entry_and_allocate_child`: Calls a routine via function code 72 to allocate or query an entry, stores zero at offset 0 of table a0 indexed by offset 4 of a1.

### Echo

- `find_max_and_prepare_buffer_7`: Walks a linked list to find the maximum value in a field, then writes this value to a structure and fills a buffer with sequential words.
- `transfer_register_and_branch_6`: Moves a 32-bit value from register d1 to register d0 and then performs a short branch to another location.
- `initialize_queue_from_descriptor_2`: Looks up a type descriptor entry indexed by the value at offset 0 of the structure in a1, allocates buffers via dispatch calls (command code 340), conditionally queries with command codes, and tests a long at offset 584 of the structure in a2 before exiting if zero.
- `initialize_queue_from_descriptor`: Looks up a type descriptor entry indexed by the value at offset 0 of the structure in a1, allocates buffers via dispatch calls (command codes 340 and 344), then computes and stores queue parameters: a count at offset 328, a start index at offset 332, and an end index at offset 336, clamping both indices within valid bounds.
- `frag_move_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `clamp_queue_index_within_bounds`: Sets a counter at offset 328 of the object in a1 to 1, then uses the value at offset 0 of a1 as an index (shifted left by 2) into a table in a0 to check a flag at offset 12.
- `frag_move_bra_2`: Short code fragment that copies the memory at an offset from a1 to d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `iterate_queue_entries_and_call`: Copies the value at offset 336 of the object in a1 to offsets 332 and 340, loads the counter from offset 328 into d1 and stores it at offset 344, then enters a loop while that counter does not exceed the bound at offset 340.
- `frag_move_lsl_tst_bne_moveq_movea_jsr_b`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was not zero, then loads 10 into d1, then copies 352 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `conditionally_query_with_command_codes`: Tests a long at offset 584 of the structure in a2 and exits if zero.

### Lab

- `tiny_eor_rts`: Small routine of 2 instructions that exclusive-ors d0 into d0, then returns.

### Execute

- `find_max_and_prepare_buffer_8`: Walks a linked list of entries to find the maximum value stored in a field, then writes this value to a structure and fills a buffer with sequential words starting from a constant.
- `transfer_register_to_register`: Moves a 32-bit value from register d1 to register d0 and branches to another routine.
- `initialize_directory_records`: Calls a copy routine with command code 816 to load directory records into two buffers, stores the returned sizes at offsets 628 and 656 of the structure in a2, clears several fields, sets four dimension constants (60, 62, 36, 46), copies values from a1 into the structure, zeroes one byte indexed by a count, then calls the copy routine again with command code 816 and count 20 to load another record.
- `load_directory_records`: Calls a copy routine repeatedly with various command codes (816, 820, 828, 832, 836) to load directory records into buffers pointed to by fields of the structure in a2.
- `copy_directory_record_bytes`: Computes a record count by dividing a pointer at offset 1504 of the structure in a4 by four, stores it at offset 784 of the structure in a1, then calls a routine with function code 816.
- `refresh_directory_state_fields_3`: Reads two directory records via offsets 832 and 816 of a global structure, stores the first result into a field at offset 804 and initializes a counter at offset 808 to 16.
- `refresh_directory_state_fields_2`: Compares two directory entries by reading bytes at offsets 0 and 12 of an indexed record, toggles a flag byte (XOR with 1) into another entry's offset-12 field when the first byte is at least 13, then performs a sequence of file-system operations via a dispatch function pointer using operation codes 816 and 820 to open, read, and query directory entries.
- `frag_move_cmp_bne_lea_jsr_bra`: Short code fragment that copies the memory at an offset from a2 to d1, then compares d1 with the memory at an offset from a2, then branches if the last result was not zero, then copies 816 to d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `refresh_directory_state_fields`: Calls a routine via function code 816 against an address at offset 2444 of a4, then checks whether the value at offset 616 of the global structure in a2 equals -1.
- `copy_directory_entries_with_validation`: Calls several routines via function code 816 to read directory information, stores a result at offset 792 of the structure in a1.
- `frag_move_movea_jsr_jmp_2`: Short code fragment that copies the memory at an offset from a2 to d1, then copies 816 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then copies the memory at an offset from a2 to d1, then copies 816 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.

### Copy

- `find_max_and_prepare_buffer_9`: Walks a linked list of entries to find the maximum value stored in a field and, if a condition is met, writes a small header and fills a buffer with sequential words.
- `move_longword`: Copies a longword from register d1 to register d0 and then branches to another location.
- `process_play_call_input`: Processes game controller input by reading button states from a lookup table indexed by player number, then iterates through a command list stored in a global structure to execute actions based on specific command codes (35, 37, 39, 40, 63, 124), updating play state variables and calling sub-routines via a function pointer.
- `load_animation_frame_events`: Computes an animation frame pointer by adding a base offset from the structure in a2 to a frame index at offset 536 of the structure in a1, then reads two event-type bytes from the data table in a0 at that frame and stores them at offsets 544 and 548 of the structure in a1.
- `copy_two_fields_via_temp`: Adds the value at offset 540 of the structure in a1 to 1, stores the result as d1, sets d0 to 564 and adjusts a4 by offset 536, then calls through a5.
- `copy_animation_frame_data`: Adds one to the value at offset 536 of the structure in a1, loads constant 564 into d0 as a copy size, sets a4 to the address at offset 536 of the structure in a4, and calls through a5.
- `dispatch_animation_frame_event`: Reads the event type at offset 544 of the structure in a1 and branches on it: for values 35 or 37 it jumps to one shared handler, for values 40 or 124 it jumps to another handler, otherwise it falls through.
- `check_frame_and_event_bounds`: Increments a 32-bit counter at offset 536 of the structure in a1 and compares it against a limit at offset 684 of the structure in a2, branching forward if the limit is reached or greater.
- `frag_tst_bne_moveq_jmp`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `advance_event_stream_and_dispatch`: Increments an event counter at offset 532 of the structure in a1, reads a byte from a table pointed to by a0 using that counter and the element size stored at offset 8 of the structure as index, stores it at offset 700 of the global data area in a2, then copies a value from offset 684 into offsets 536 and 540 while clearing offsets 684 and 688.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `check_next_event_matches_current`: Computes an index by adding one to the value at offset 548 of the structure in a1, multiplying the longword at that structure's base address by four, and summing them, then reads a byte from the table in a0 at that computed offset and stores it into offset 552 of the structure.
- `dispatch_event_type_codes`: Reads the event type code at offset 552 of the structure in a1 and compares it against six specific values (35, 37, 39, 40, 63, 124), branching to different handler routines depending on which value matches.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_nop_tst_bne_moveq_move_bra`: Short code fragment that pauses for one no-operation step, then tests d1, then branches if the last result was not zero, then loads 255 into d2, then copies d2 to the memory at an offset from a2, then jumps to another point in the code.
- `search_table_for_matching_entry`: Loops from index 1 up to a limit loaded from offset 684 of the structure in a2, comparing the long at (a1) against entries in a table indexed by a global base at offset 680 plus the loop counter times 4.
- `frag_addq_move_add_lsl_jmp`: Short code fragment that adds 1 to the memory at an offset from a2, then copies the memory at an offset from a2 to d1, then adds the memory at an offset from a2 to d1, then shifts d1 left by 2, then copies the memory at a1 to an indexed entry from a0, then jumps to the address in a6.
- `frag_move_cmp_bgt_moveq_bra`: Short code fragment that copies the memory at an offset from a2 to d1, then compares d1 with the memory at an offset from a2, then branches if the comparison was greater, then loads 255 into d2, then copies d2 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_addq_move_lsl_add_moveq_jmp`: Short code fragment that adds 1 to the memory at an offset from a2, then copies the memory at an offset from a2 to d1, then shifts d1 left by 2, then adds the memory at an offset from a2 to d1, then loads 0 into d2, then copies an indexed entry from a0 to d2, then copies d2 to the memory at an offset from a2, then jumps to the address in a6.
- `conditionally_invoke_handler_twice`: Compares the value at offset 700 of the structure in a2 against 39; if equal, it calls a routine via a5 with d0 set to 12 and a4 adjusted by minus 48, then unconditionally calls the same routine again with identical arguments before jumping through a dispatch table in a6.
- `frag_move_moveq_lea_jsr_bra`: Short code fragment that copies the memory at an offset from a2 to the memory at a1, then copies the memory at an offset from a2 to the memory at an offset from a1, then loads 20 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_moveq_move_jmp`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then copies the memory at a1 to d1, then jumps to the address in a6.
- `frag_moveq_lea_jsr_move_jmp`: Short code fragment that loads 32 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies the memory at a1 to d2, then loads 20 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies the memory at a1 to d1, then jumps to the address in a6.
- `save_value_and_conditionally_reset_field`: Calls a routine via a5 with d0 equal to 20 and a4 offset by 132, then stores the returned d1 into (a1).
- `dispatch_message_by_type_code`: Reads a long from offset 4 of the structure in a1 and compares it against constants -1, 35, 40, 41, and 124 to select a branch.
- `initialize_and_query_state_fields`: Clears the long at offset 4 of the structure in a1, then calls a handler via a5 with d0 equal to 20 and a4 adjusted by minus 132, storing the returned d1 into offset 8.
- `store_byte_into_indexed_table`: Reads the long at offset 696 of the structure in a2, shifts it left by 2, adds the pointer in (a1) to form an index, and stores the byte from offset 707 of that structure into the byte at that computed position in the table pointed to by a0.
- `frag_move_moveq_lea_jsr_bra_2`: Short code fragment that copies the memory at an offset from a2 to d2, then copies the memory at an offset from a1 to d1, then loads 24 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_nop_bra`: Short code fragment that pauses for one no-operation step, then jumps to another point in the code.
- `swap_bytes_through_table_loop`: Loops by reading a byte from the table at a0 using an index derived from offset 696 of the structure in a2 shifted left by 2 plus (a1), saving it to offset 8 of the record, then writing the byte at offset 7 of the record back into that same table position.
- `frag_nop_move_tst_bne_jmp`: Short code fragment that pauses for one no-operation step, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then copies d2 to d1, then jumps to the address in a6.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `follow_chain_until_null_terminator`: Loops reading a byte from the table at a0 indexed by offset 696 of the structure in a2 shifted left by 2 plus (a1), storing it into (a1), and repeating while that byte is nonzero.
- `clear_structure_and_zero_table_entries`: Clears longs at offsets 680, 684, 700, 688, and 704 of the structure in a2, stores d1 into offset 692 and d2 into offset 696.
- `invoke_three_handlers_sequentially`: Calls a routine via a5 three times in sequence: first with d0 equal to 20 and a4 adjusted by minus 456, then with d1 equal to 0 and d0 equal to 32 and a4 adjusted by minus 248, then with d2 equal to 0 and d0 equal to 20 and a4 adjusted by minus 120.
- `copy_bytes_between_table_positions`: Reads two bytes from the table at a0 using indices derived from d1 and d2 each shifted left by 2, stores them at offsets 8, 12, and 16 of the record in a1, then loops from index 1 up to the value at offset 16 copying a byte from one table position (indexed by offset 4 of the record plus the counter) to another (indexed by (a1) plus an accumulating offset).
- `frag_move_add_lsl_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then adds the memory at an offset from a1 to d1, then copies the memory at a1 to d2, then shifts d2 left by 2, then copies d1 to an indexed entry from a0, then jumps to the address in a6.
- `copy_and_process_table_entries_in_loop`: Copies a byte from the table at a0 indexed by d1 shifted left by 2 to the position indexed by d2 shifted left by 2, then reads a byte from (a1) shifted left by 2 into offset 8 of the record.
- `indirect_jump_stub_9`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.
- `allocate_slot_or_update_existing`: Calls a routine via a5 with d0 equal to 16 and a4 loaded from offset 116 of the structure in a2, storing the returned value at offset 4 of the record in a1.
- `frag_move_lsl_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies the memory at an offset from a2 to an indexed entry from a0, then copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies the memory at a1 to an indexed entry from a0, then copies the memory at an offset from a1 to the memory at an offset from a2, then jumps to the address in a6.
- `frag_move_add_lsr_bra`: Short code fragment that copies 636 to d2, then adds a2 to d2, then shifts d2 right by 2, then copies d2 to the memory at an offset from a1, then copies the memory at an offset from a2 to the memory at an offset from a1, then jumps to another point in the code.
- `copy_linked_list_entry`: Compares the value at offset 0 of the structure in a1 with an entry from a table indexed by the value at offset 8, and if they match calls a routine via a5 then copies one table entry to another position before calling again and tail-jumping.
- `walk_linked_list_with_fallback`: Copies the value at offset 8 into offset 4 of the structure in a1, then uses that value scaled by 4 to read the next pointer from a table in a0 back into offset 8.
- `allocate_entry_and_check_existence`: Copies values from offsets 0 and 4 of the structure in a1 into offsets 40 and 44 respectively.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `allocate_zeroed_entry_and_store_result`: Calls a routine via function code 16 to allocate an entry, stores zero at offset 4 of the structure in a1.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a1, then jumps to another point in the code.
- `frag_tst_bne_moveq_jmp_3`: Short code fragment that tests the memory at a1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `process_next_data_entry`: Reads a byte from a table indexed by the value at offset 0 of the structure in a1, stores it at offsets 4 and 16, sets offset 20 to one, then compares offset 16 against one and branches away if greater.
- `increment_counter_and_branch`: Compares the long at offset 24 of a1 against 39; if they differ it branches away.
- `frag_tst_beq_moveq_move_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was zero, then loads 1 into d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `scan_and_shift_text_line`: Scans a byte array for the apostrophe character (39), reads the next byte, calls a function via pointer in a5 with d0 set to 32, and if the result is zero or the read byte was also 39, shifts remaining bytes left by one position and decrements a count at offset 4 of the structure in a1.
- `decrement_index_and_store_byte`: Decrements the long at offset 4 of a1 by one and increments the long at offset 8 by one.
- `compute_size_and_clamp_index`: Shifts d5 left by 2, reads a byte from a table in a0 at that index into d6, subtracts d4, and stores the difference at offset 16 of the structure in a1.
- `frag_move_lsl_cmp_bge_moveq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then copies the memory at a1 to d2, then shifts d2 left by 2, then copies d1 to an indexed entry from a0, then copies the memory at an offset from a1 to d1, then compares d1 with the memory at an offset from a1, then branches if the comparison was greater or equal, then loads 0 into d1, then jumps to the address in a6.
- `frag_move_lsl_add_moveq_cmp_bne_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then adds the memory at an offset from a1 to d1, then loads 0 into d2, then copies an indexed entry from a0 to d2, then compares d2 with the memory at an offset from a1, then branches if the last result was not zero, then loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to the address in a6.
- `copy_byte_advance_index`: Checks whether the value at offset 20 of the structure in a1 is less than 255; if so, reads a byte from the buffer in a0 at the address formed by scaling offset 8 by 4 and adding offset 24, then writes that byte into the same buffer at the address formed by scaling offset 0 by 4 and adding offset 20 plus 1, increments the counter at offset 20 by 1, and branches to a shared continuation block.
- `indirect_jump_stub_13`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.
- `free_team_slot_fields`: Tests a longword at offset 256 of the structure in a1 and jumps ahead if it is zero; otherwise frees two fields of size 284 bytes each (pointers from offsets 8 and 12 of the structure) via a routine dispatched through a5, then tail-jumps through a6 with d1 set to -1.
- `allocate_team_structure_block`: Tests the longword at offset 260 of the structure in a1 and skips ahead if it is zero; otherwise loads three field values from offsets 16, 12 and 8 into d3, d2 and d1 respectively, sets d0 to 284, adjusts a4 downward by 636 bytes, calls the resource-allocation routine via a5, stores the returned pointer at offset 248 of the structure in a1, then branches forward.
- `frag_tst_beq_clr_bra_2`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was zero, then clears the memory at an offset from a1, then jumps to another point in the code.
- `allocate_team_slot_resources`: Loads a field value from offset 8 of the structure in a1, calls a resource-allocation routine via a5 with size 284 and a base pointer derived from offset 432 of a global table in a2, and stores the returned handle at offset 248 of the structure.
- `allocate_team_slot_resources_2`: Checks whether the type field at offset 252 of the structure in a1 is zero, branching to a separate path if so; otherwise reads a pointer from a table indexed by the value at offset 0 of the structure and stores it at offset 272, then calls a dispatch routine with function code 18 (288) passing the value at offset 264 as an argument.
- `initialize_team_slot_fields`: Checks whether a type field at offset 120 of a table indexed by a value at offset 16 of the structure in a1 equals 2, and if so calls a dispatch routine multiple times to initialize fields at offsets 256, 272, 276, and 279 of that structure, writing byte values into sub-table entries and storing results back into the structure.
- `store_value_and_test_buffer_entry`: Calls a routine through a5 with command 20 using a pointer from global offset 236 of a2, then stores the returned d1 into the buffer in a0 at an index computed from offset 4 of a1 shifted left by 2.
- `initialize_entity_state_fields`: Initializes entity state fields at offsets 12 through 60 of the structure in a1 by calling a sprite allocation routine three times with constants 24, 28, and 32, clearing several other fields, storing a shifted value from offset 644 of the global data in a2, and computing a pointer-based value at offset 60.
- `initialize_entity_state_fields_2`: For an entity in a1, conditionally performs a series of blitter operations via function pointer in a5 with constant 301 to copy or transform sprite data from various source buffers (at offsets relative to a4 and fields in the global structure in a2) into destination areas, storing results at offsets 288 and 28 within the entity.
- `clear_entity_state_and_reset_timer`: Calls the blitter routine via function pointer with constant 301 three times using different source/destination addresses derived from offsets in a2, then stores zero at offset 40 of the entity structure in a1 and sets the timer field at offset 28 to negative two before branching to another routine.
- `update_entity_sprite_and_direction_2`: For each entity in a1, conditionally calls a blitter routine via function pointer in a5 with constant 301 for up to four sprite slots (offsets 248, 160, 40 and another from the global structure in a2), then stores the returned direction value at offset 28 of the entity.
- `frag_moveq_move_movea_jsr_tst_beq_bra`: Short code fragment that loads 1 into d1, then copies 304 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then tests d1, then branches if the last result was zero, then loads 255 into d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `update_entity_sprite_frame`: Loads the current frame index at offset 28 of the entity structure in a1, calls a sprite-frame lookup routine (function pointer in a5, task 301) with the animation table at offset 172 of a2, and stores the result at offset 292.
- `frag_move_bra_3`: Short code fragment that copies the memory at an offset from a1 to the memory at an offset from a1, then jumps to another point in the code.
- `update_entity_sprite_and_direction`: For each entity in a1, conditionally calls a blitter routine via function pointer in a5 with constant 301 for up to four sprite slots (offsets 24, 8, 16, 20) using source addresses from offsets 244-256 of the structure in a2.
- `frag_lea_move_lsr_movea_jsr_bra`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then copies d1 to d2, then copies the memory at an offset from a1 to d1, then copies 304 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `update_entity_direction_flags`: Tests the direction field at offset 32 of the entity structure in a1, calls a blitter operation via function pointer in a5 with constant 301 and a source address derived from a4 plus offset 1064 when nonzero, then computes a combined flag into offset 56 by OR-ing the direction with all-ones if the type field at offset 28 is negative.
- `frag_clr_moveq_move_bra`: Short code fragment that clears the memory at an offset from a1, then loads 255 into d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `clear_two_buffer_regions_conditionally`: Checks that the long at global offset 660 of a2 is nonzero and the long at offset 288 of a1 is nonzero; if either is zero it skips ahead.
- `compute_disk_block_count`: Computes the disk block count by adding 24 to the value at offset 24 of the structure in a1, shifting right by 2, and storing the result back at offset 20.
- `copy_and_format_date_string_2`: Calls a system function with code 296 to retrieve date information, then copies bytes from a source table indexed by day and month into a destination buffer, scanning for delimiters such as colon and slash characters to format the resulting date string.
- `copy_and_format_date_string`: Calls a system function with function code 296 to retrieve date information, then copies bytes from a source table indexed by day and month values into a structure at offsets 284 through 296.
- `parse_time_string_2`: Scans backward through a source buffer for a colon delimiter, extracts the preceding number as a value at offset 292, then copies that many characters forward into a destination buffer while inserting a slash separator.
- `parse_time_string`: Scans backward through a source buffer for a colon delimiter, extracts the preceding number as a value at offset 292, then copies that many bytes from the source into a destination buffer indexed by offset 284 of the structure in a1.
- `store_byte_and_copy_block`: Stores a byte from offset 287 of the structure in a1 into a buffer at a0 indexed by the value at offset 20 of a1 multiplied by 4, then calls a routine via function code 304 to copy a block using fields from the structure.
- `copy_block_and_check_result`: Calls a routine via function code 296 with the value at offset 12 of the structure in a1 as d1 and an address from offset 372 of the global structure in a2, then calls again with function code 296 using fields at offsets 0, 4, and 8 of that structure and an address adjusted back by 1108.
- `parse_date_string_entry`: Initializes an entry structure pointed to by a1, retrieves a date string via command 68, stores it into a buffer at a0 indexed by the entry number in d1, then scans the stored string for slash and colon delimiters replacing them with a byte from offset 63 of the entry structure while counting remaining delimiters.
- `parse_date_separators_in_buffer`: Scans a byte buffer pointed to by a0 for slash (47) and colon (58) delimiter characters, replacing found delimiters with a byte from offset 63 of the structure in a1 and decrementing a remaining-count field at offset 56.
- `initialize_entry_and_check_delimiters`: Calls a routine through a5 with command 72 to get a value, stores zero into the buffer in a0 at an index from offset 0 of a1 shifted left by 2, then calls again with command 88 using the value at offset 52 of a1.
- `initialize_structure_from_source_entry`: Copies the long at offset 12 of a0 (indexed by d4 shifted left by 2) into offset 12 of a1, sets offset 16 to -1, reads a byte from the buffer in a0 using that index into offset 20 of a1, clears offset 24, and computes a pointer value at offset 28.
- `copy_block_with_computed_size`: Adds 2 to the value at offset 4 of the structure in a1 to form d1, loads fields from offsets 0 and 8 into d1 and d3 respectively, then calls a routine via function code 28 with an address adjusted back by 1308 from a4.
- `allocate_team_match_resources`: Initializes sub-structure fields at offsets 0, 260, 280, and 544 of the team match state structure in a1 by storing encoded pointer values derived from a1 plus fixed byte offsets.
- `initialize_team_match_state`: Initializes team match state by copying roster pointers and identifiers into a global structure, allocating a player list via a subroutine call, and setting three boolean flags based on table entries at offsets 20, 24, and 28.
- `initialize_team_entry_resources`: Reads three flag fields at offsets 24, 28, and 32 of a table entry indexed by the value in a1, stores their negated values into global flags at offsets 664, 668, and 672 of a2, then OR-combines them into offset 660.
- `allocate_blocks_with_fallback_defaults`: Calls a routine with function code 608 using the value at offset 544 of the structure in a1 and stores the result at offset 652 of a global area; if that result is zero, it calls the same routine again with a pointer derived from offset 1464 of a previously loaded base shifted right by 2 and then with a size of 20, using different base pointers from offsets 292 and 336 of the global area.
- `allocate_bitmap_block`: Looks up a block size from a table indexed by a value in a1, then calls a copy-multiple-blocks routine with function code 608 to allocate it; if the result is zero, allocates two additional blocks of fixed sizes (1500 and 20 bytes) via the same mechanism.
- `copy_multiple_blocks_conditionally`: Performs a sequence of up to six block copy calls via function code 608, using indices from a table in a0 scaled by 4 and destination addresses computed with offsets into a workspace pointed to by a register loaded from offset 436 of the structure in a2.
- `copy_multiple_blocks_and_validate`: Performs a sequence of block copy calls via function codes 608 and 844, using indices from a table in a0 scaled by 4 and fields at offsets 596, 600, 260, and 280 of the structure in a1.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `traverse_linked_list_to_end`: Loops by reading an index from offset 636 of the global structure in a2, scaling it by 4 to look up two values from a table in a0, storing one at offset 4 of the structure in a1 and calling with function code 20 against an address from offset 436 of the global structure.

### Makedir

- `find_max_and_prepare_buffer_10`: Walks a linked list of entries to find the maximum value stored in a field and, if a condition is met, writes a header and fills a buffer with sequential words.
- `transfer_longword`: Moves a 32-bit value from register d1 into register d0 and performs a short branch.
- `initialize_object_with_dispatch_calls`: Pushes a word onto the stack pointed to by a4, computes an index from a1 and d1 shifted right by 2, stores it at offset 0 of a1, and clears offsets 208 and 212.
- `initialize_object_via_dispatch_table`: Reads an index from the structure in a1, shifts it left by two to look up a pointer in the table at a0, then repeatedly calls through a5 with command code 232 and various handler addresses loaded from offsets of a2 to initialize fields at offsets 216, 212, and 208 of the structure in a1.

### CD

- `find_max_and_prepare_buffer_2`: Walks a linked list of entries to find the maximum value stored in a field and, if a condition is met, writes a header and fills a buffer with sequential words.
- `transfer_register_and_branch`: Moves the contents of register d1 into register d0 and then performs a short branch to another location.
- `initialize_entity_substructures`: Toggles a bit at a3, computes word-offset pointers into the entity structure pointed by a1 (storing values derived from offsets 4, 216, and 448), then calls an allocator routine multiple times with size 736 to load data into buffers referenced through a2.
- `load_entity_data_via_allocator`: Calls an allocator routine through a5 with size 720 to load data from offsets in the structure pointed by a4 into buffers at offsets 292 and 336 of a2.
- `process_entity_state_transitions`: Calls an allocator routine through a5 with size 720 using the value at offset 608 of a2, then conditionally loads data from indexed tables in a0 into buffers at offsets 296 and 336.
- `decrement_counter_and_clear_buffer_byte`: Tests d4 for nonzero and branches away if set.
- `initialize_queue_entry_and_write_marker`: Copies the first longword of the structure in a1 into offset 12, then if that value is zero branches to another routine.
- `initialize_structure_fields_from_table`: Calls a function pointer three times with different command codes (28, 32, and 40) to populate fields at offsets 16, 20, and 28 of the structure in a1, computing an intermediate value from offset 488 of another table.
- `frag_move_moveq_movea_jsr_tst_bne_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then loads 48 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then tests the memory at an offset from a1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `check_queue_space_before_enqueue`: Calls a function pointer with command 48 and checks if the result is zero, branching forward if so.
- `scan_and_copy_byte_values_in_buffer`: Reads a byte from the global buffer at an index derived from field 4 shifted left by 2 plus offset 32, and if it equals 58 increments that offset and writes byte 47 into the buffer.
- `frag_move_lsl_moveq_add_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then loads 0 into d2, then copies an indexed entry from a0 to d2, then adds the memory at an offset from a1 to d2, then copies the memory at an offset from a1 to d3, then shifts d3 left by 2, then copies d2 to an indexed entry from a0, then loads 255 into d1, then jumps to the address in a6.

### EndIf

- `clear_d0_register`: Returns immediately after clearing register d0.

### If

- `find_max_and_prepare_buffer_3`: Walks a linked list of entries to find the maximum value stored in a field, then if a condition is met, writes a header and fills a buffer with sequential words.
- `transfer_register_and_branch_2`: Moves the contents of register d1 into register d0 and performs a relative branch to another routine.
- `initialize_event_state_flags_2`: Clears fields at offsets 208 through 232 of the structure in a1, then repeatedly calls a helper routine to look up indexed entries from a table pointed to by a0, storing results into fields at offsets 208, 212, 216, and 224 of the structure while checking for special marker values and comparing against thresholds stored at offsets 548 and 564 of a global data area.
- `frag_move_lsl_tst_beq_moveq_cmp_bgt_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then loads 10 into d2, then compares d2 with the memory at an offset from a2, then branches if the comparison was greater, then loads 255 into d1, then jumps to another point in the code.
- `frag_move_lsl_tst_beq_moveq_cmp_bgt_bra_2`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then loads 20 into d2, then compares d2 with the memory at an offset from a2, then branches if the comparison was greater, then loads 255 into d1, then jumps to another point in the code.
- `resolve_event_pair_pointers`: Selects an event pair by checking table entries at offsets 28, 24, and 20 (in priority order) indexed by a scaled structure field, storing the result in offset 340 of the structure in a1.
- `check_team_foul_limits`: Checks whether any of three team indices (at offsets 348, 336, and 340 of the structure in a1) have a type byte equal to 36 in a table indexed by those values times four, calling a helper routine at offset 372 of a2 for each match.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_move_lsl_tst_beq_moveq_cmp_bne_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then loads 1 into d2, then compares d2 with the memory at an offset from a1, then branches if the last result was not zero, then loads 255 into d1, then jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_moveq_cmp_beq_tst_bne_bra`: Short code fragment that loads 1 into d1, then compares d1 with the memory at an offset from a1, then branches if the last result was zero, then tests the memory at an offset from a1, then branches if the last result was not zero, then loads 255 into d1, then jumps to another point in the code.
- `load_event_pair_and_set_flag`: Reads an index from the structure in a1, scales it by 4, and looks up a table entry at offset 36 of the table in a0; if nonzero, calls two routines via pointers stored at offsets 432 and 436 of a2 (with constants 372 and 376) to load an event pair, storing the first result at offset 360 of the structure in a1.
- `initialize_event_state_flags`: Clears the longword at offset 328 of the structure in a1, then tests the longword at offset 0 of a table indexed by the value at offset 0 of a1 shifted left by 2; if that entry is nonzero it sets the flag at offset 328 to all-ones and exits early.
- `poll_input_and_update_flags`: Loops calling a function pointer to poll input, storing the result into a global variable at offset 600 of a2 and retrying while it equals 32.
- `poll_input_and_dispatch_result`: Calls a handler with command 380 using a pointer from offset 216 of a2, stores the returned value into a global at offset 600, then compares it against 10 and -1.
- `parse_token_stream_records`: Loops reading tokens via command 20 through a function pointer, skipping whitespace (token value 32) into a global variable at offset 600.
- `read_tokens_skipping_whitespace`: Calls a routine through a5 with command 20 using a pointer from global offset 216 of a2, storing the result at global offset 600.

### IconX

- `parse_command_line_arguments`: Parses a string of command-line arguments by iterating through characters to identify space-separated tokens or quoted strings, handling escape sequences for newlines and escape characters, and populates a structure with the resulting pointers and metadata.
- `restore_patch_state_2`: Retrieves a pointer from a global structure and saves a parameter into a slot within a structure pointed to by that pointer.
- `dispatch_cli_or_workbench_start`: Chooses between a command-line start and a Workbench start by checking a parameter and a byte in a structure, then proceeds to allocate memory, parse decimal values, and perform various library calls including icon and exec functions.
- `build_wait_and_endcli_command`: Builds a command string from a template and the given name, including a wait command with a long timeout and an endcli redirected to NIL, after checking whether the name starts with a dot.
- `install_library_functions`: Creates and installs a library from a descriptor: it makes the library structure, sets up its function table, and returns the result.
- `scan_ram_entries_for_names`: This routine allocates a 260-byte buffer and walks a linked list of entries, copying the entries whose name bytes are above 31 into it and passing them to helper routines.
- `concatenate_strings_and_call_helper`: Copies a null-terminated string into a destination buffer, appends a second null-terminated string to that buffer, and then calls another routine with the buffer pointer and the total length of the combined strings.
- `count_string_length`: The routine receives a pointer to a zero-terminated byte string and returns the number of bytes before the terminating zero.
- `copy_null_terminated_string_2`: As part of library code, this routine copies bytes from a source pointer to a destination pointer until a null terminator is encountered.
- `append_string_end_and_call`: Advances a pointer to the terminating zero of a string, then passes that position and a second argument to another routine.
- `parse_signed_decimal_2`: Parses a signed decimal integer from a null-terminated character string by checking for an optional leading plus or minus sign and iterating through numeric characters to calculate the value.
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
- `call_compare_strings_with_stack_pointer`: Passes two values and a pointer to a stack location to compare_strings_with_wrap and then returns.
- `call_library_vector_198_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_318`: Library stub: loads a library base from a global variable and calls the library function at offset minus 318 of that base, returning its result to the caller.
- `call_library_vector_414_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_552_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_78`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_90`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_96`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_global_and_checksum_buffer_2`: Invokes a function pointer stored in a global variable, then computes a rolling checksum over a stack buffer until a null terminator is found.
- `store_byte_and_increment_2`: Stores a byte from register d0 into the memory location pointed to by a3 and increments the pointer by one before returning.
- `invoke_table_entry_2`: The library code invokes a function pointer retrieved from an offset within a global variable.
- `write_byte_to_pointer`: Writes the byte contained in register d0 to the address held in a3, increments a3, and then returns.

### Disk-Validator

- `format_and_populate_string_table`: Converts a numeric value into a character representation and stores it in a table, then enters a loop to initialize a bitmask array and performs bitwise operations to populate a data structure based on values retrieved from a global variable.

### TV Sports Basketball (1990)(Cinemaware)[a](Disk 1 of 2).adf:bb

- `branch_to_initialization`: Performs a short branch to another routine.
- `update_string_metadata`: Compares two values, copies a sequence of words from a source to a destination, and updates a string or buffer with a length and certain characters.
- `swap_linked_list_nodes`: Checks a pointer against a global value, swaps two adjacent pointers in a linked list, and updates a global pointer to point to the new head or a node.
- `process_queue_and_delay`: Iterates up to two times to call a function via a pointer, checks a value at an offset from the result, calls another routine with a specific value, and clears a memory location before calling a library function with a constant.
- `allocate_and_initialize_audio_buffers`: Allocates two memory blocks using a library function, populates a table with incrementing values, and initializes a sequence of data structures by writing specific constants and a global variable pointer into a buffer.
- `copy_data_table`: Copies thirty-two words from a table into a destination buffer pointed to by a parameter.
- `update_buffer_recursively`: Recursively updates a buffer or a table entry with a value from a parameter, or updates a pointer-based destination if a certain condition is met.
- `setup_stack_frame`: Sets up a stack frame and branches to another location.
- `update_table_recursively`: Recursively updates a table by incrementing a counter and modifying values through a pointer until a termination condition is met.
- `frag_link_cmpi_bls_move_bra`: Short code fragment that creates a stack frame in a5, then compares the memory at an offset from a5 with 98, then branches if the comparison was lower or same (unsigned), then copies the memory at an offset from a5 to d0, then jumps to another point in the code.
- `frag_moveq_move_cmp_bcc_bra`: Short code fragment that loads 98 into d0, then copies 130 to d1, then compares d1 with d0, then branches if the carry flag is clear, then copies 130 to d0, then jumps to another point in the code.
- `frag_cmpi_bls_move_bra`: Short code fragment that compares the memory at an offset from a5 with 98, then branches if the comparison was lower or same (unsigned), then copies the memory at an offset from a5 to d0, then jumps to another point in the code.
- `frag_moveq_move_cmpi_bls_bra`: Short code fragment that loads 98 into d0, then copies d0 to the memory at an offset from a4, then compares the memory at an offset from a5 with 25, then branches if the comparison was lower or same (unsigned), then copies the memory at an offset from a5 to d0, then jumps to another point in the code.
- `write_constant_to_memory`: Sets d0 to 25, writes this word to an offset of -12906 from a4, unlinks a5, and returns.
- `wait_for_value_match`: Enters a loop that continues until the contents of two memory locations are equal.
- `rotate_bits_in_memory`: Calls a library function, stores the result in a global variable, adds a constant, and then performs a bitwise rotation or shift-based update to that global variable.
- `calculate_bit_shift_count`: Calculates the number of leading zeros in a 32-bit value using a loop, then uses that count to index into a table and performs a bitwise AND with the result of another routine.
- `return_offset_value`: Returns a 32-bit value stored at an offset of minus eight from a pointer in a stack frame.
- `branch_to_subroutine`: Calls a subroutine and then branches to another location.
- `decrement_and_execute_list`: Decrements two global short values, updates a third global short based on a subtraction, and executes a series of functions via a linked list.
- `update_global_state`: Copies a 32-bit value from one global variable to another and updates three global shorts or bytes with constant values.
- `insert_linked_node`: Inserts a new node into a linked list if the second element of the provided structure is zero.
- `update_pointer_from_table`: Checks if a value at an offset of a pointer in a5 is zero; if not, it compares a value at an offset of a4 with the pointer in a5, and if they match, it copies a longword from the location pointed to by a5 into a location relative to a4.
- `transfer_pointer_and_clear_source`: Copies a longword from a location relative to a4 into a location relative to a5, then checks if the value at the new pointer matches a value at offset 8 of the structure in a5; if they are not equal, it copies the value at the new pointer back to the source location and branches to another routine, otherwise it branches to another routine.
- `assign_pointer_and_clear`: Copies a pointer from one location to another and then clears the value at the offset of that pointer.
- `reset_global_pointer`: Calls another routine with specific arguments if a global variable is non-zero, then clears that global variable.
- `update_blt_registers`: Updates several bitplane-related registers and a DMA controller register using values or calculated bitmasks while checking a global flag.
- `restore_registers_and_return`: Restores registers d4 through d6 and a2 through a3 from the stack, unlocks a semaphore in a5, and returns.
- `calculate_blit_parameters_2`: Calls a routine that updates several fields in a structure pointed to by a5, including a bit-shifted value, a counter, and a value calculated from offset 4.
- `calculate_blit_parameters`: Updates several fields in a structure pointed to by a5, including a bit-shifted value, a counter, and a calculated value based on offsets 4, 10, 12, 14, 16, and 18, then enters a loop that iterates through a table pointed to by a5 plus 8.
- `update_blit_parameters_2`: Iterates through a data structure to calculate and update values used for Blitter operations.
- `update_blit_parameters`: Iterates through a data structure to calculate and update values used for Blitter operations.
- `configure_blt_area_transfer`: Calculates source and destination dimensions and offsets to configure the Amiga Blitter hardware registers for a block transfer.
- `restore_registers_and_return_2`: Restores registers from the stack, unlinks a5, and returns.
- `initialize_input_state`: Sets certain memory or hardware registers to a fixed value and fills a buffer with a constant value using a loop.
- `execute_indirect_call_2`: Performs an indirect call to a routine using a pointer or address stored in a register or memory.
- `call_indirect_function`: Calls a function pointer located at an offset from a global pointer.
- `clear_and_combine_bytes`: Clears two bytes at specific offsets within a table entry and returns a value constructed from those bytes and a third byte.
- `setup_table_iteration`: Saves registers to the stack, initializes two registers with zero and three, and branches to another routine.
- `iterate_and_clear_table`: Iterates through a table, clearing bytes and calculating a bit-shifted value based on table contents.
- `clear_table_bytes`: Clears certain bytes in a table and returns a value constructed from those bytes.
- `save_registers_and_jump`: Saves registers d4 through d5 and a5 onto the stack, clears d4 and d5 with small constants, and performs a short branch to another routine.
- `clear_and_shift_bit_table`: Iterates through a table, clearing bytes to zero and updating a bit-shifted value in a secondary or adjacent memory location.
- `process_linked_list_nodes`: Iterates through a linked list, calling a function with certain parameters and potentially calling it a second time if a bit or a global flag is set.
- `initialize_buffer_structure`: Calls a function to get a pointer, then populates a buffer with values from a global variable and a parameter.
- `call_routine_with_offset`: If offset 8 of a5 is non-zero, it calculates a value by shifting and adding to a word from offset 2 of a structure in a0, then calls another routine using a pointer from a5 and the calculated value.
- `unpack_form_cmmp_chunk_data`: Reads four bytes from the input data via a structure-state query, checks for a FORM identifier, then loops reading eight-byte chunks looking for a CMMP chunk.
- `unpack_packed_frame_data`: Reads three consecutive bytes from a packed buffer at offset -118 of the frame, unpacks them into a 16-bit word (first byte shifted left by 4, second byte split into high and low nibbles), and stores the result as a word into a table indexed by a counter.
- `frag_move_jsr_lea_ext_bra`: Short code fragment that copies 1 to the stack, then copies the memory at an offset from a5 to the stack (2 times in a row), then calls another routine, then loads the address of the memory at an offset from a7 into a7, then sign-extends d0, then copies d0 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_jsr_addq_unlk_rts`: Short code fragment that copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then copies the memory at an offset from a5 to d0, then removes the stack frame held in a5, then returns.
- `combine_bitfields`: Reads three bytes from offsets 9, 11, and 13 of the stack frame, shifts them by 8, 4, and 0 bits respectively, and combines them into a single word in d0.
- `split_word_into_three_destinations`: Extracts three different bit-shifted or masked segments from a word at offset 8 of a structure in a5 and writes each segment to three different pointers located at offsets 10, 14, and 18 of a5.
- `execute_loop_calls`: Iterates through a range defined by a parameter and calls a function using a value constructed from bit-shifted components.
- `transform_nibble_data`: Iterates through a table of words to perform bitwise manipulations on nibbles and stores the results in a local buffer.
- `execute_sequence_with_checks`: Calls a routine repeatedly until a certain value is returned, then updates a global variable with a constant value.
- `parse_data_stream_subsequences`: Iterates through a data buffer using a pointer and a counter, implementing a state machine that reads bytes to determine subsequence types.
- `parse_compressed_data_stream`: Reads a byte from a table via a pointer, checks its high bit to determine a command type, and executes a switch-case logic that extracts multiple subsequent bytes or increments a data length counter.
- `increment_sequence_index`: Loads a longword from an offset of negative 4 from a5, adds 2 to it, stores the result at an offset of negative 18666 from a4, clears a byte at an offset of negative 19528 from a4, and branches to another routine.
- `update_and_process_sequence`: Increments a longword at an offset of negative 19450 from a4, checks if a longword at an offset of negative 19466 from a4 is greater than zero, calls another routine if it is not, decrements the value at offset negative 19466 from a4, moves a pointer from offset negative 19450 from a4 into a0, copies a byte from the address in a0 to an offset of negative 19464 from a4, and branches to another routine.
- `parse_data_stream_sequence`: Iterates through a data stream by reading bytes from a table using an incrementing index and stores them into a structure at specific offsets.
- `parse_compressed_data_stream_2`: Reads a sequence of bytes from a table using an incrementing index and uses a state machine to decode them into a structure.
- `extract_data_stream_sequence`: Reads a sequence of bytes from a table using an incrementing index and stores them into a structure at specific offsets, while managing a recursion depth counter and a loop that processes data based on a state machine.
- `decode_bitstream_sequence`: Iterates through a data stream using a state machine to decode variable-length bit patterns.
- `parse_data_stream_state_machine`: Iterates through a data buffer using a pointer and a counter, processing bytes through a state machine that updates various control values and calls another routine to fetch more data when a counter reaches zero.
- `process_data_stream_sequence`: Iterates through a data buffer using a counter and a pointer, then enters a state machine that reads bytes from a table to determine subsequent actions, including calling another routine to fetch more data.
- `process_entity_state_updates`: Iterates through a list of structures to update internal state values based on specific command bytes.
- `process_data_stream`: Enters a loop that clears a global variable, calls a routine to retrieve data, and if successful, performs several nested calls to manipulate and validate the retrieved data against a specific constant.
- `call_entity_flag_callback`: Loads a pointer from an offset of minus 19504 from a4, checks if it is zero, and if not, pushes a value from that pointer onto the stack and calls another routine using that value as a pointer.
- `iterate_entity_state_flags`: Iterates through a list of entity structures, checking if bit 0 is set in a flag field at offset 8 of each structure, and calls another routine if the bit is set.
- `increment_and_store_pointer`: Increments a global counter and, if it wraps to zero, calls a function to update a pointer, potentially resetting that pointer to a new value from a table.
- `update_animation_pointer_2`: Calls another routine to update a pointer in a table.
- `update_animation_pointer_subsequence`: Calls another routine with a pointer and two zero arguments, stores the result in a field at offset 8 of a structure pointed to by a value at offset 68 of another structure, and if that field is non-zero, sets a field at offset 4 of that same structure to the value of the field at offset 8 plus 8.
- `update_animation_frame_pointer`: Calls parse_data_stream_subsequences to retrieve a value, stores it in a table, and if the value is non-zero, increments the data at the address pointed to by that value by twelve.
- `allocate_and_load_subsequence_assets`: Calls parse_data_stream_subsequences to populate a data buffer, then iterates through a bitmask to allocate memory for individual components.
- `process_data_subsequences`: Calls a routine with a value from a global variable, stores the result in a structure at offset -76 of a pointer in a5, and if the result is non-zero, stores it in a table at offset 8 of a structure and calls another routine three times with values from offsets 4, 8, and 24 of the result.
- `process_subsequence_data_stream`: Calls parse_data_stream_subsequences to evaluate a data buffer, then uses the result to update a value in a structure and optionally executes a loop calling another routine with incrementing values.
- `transfer_data_to_table`: Pushes a value onto the stack, calls a routine with a value from a global variable, and then stores the returned value at offset 8 of a structure pointed to by a value at offset -68 of a5 before branching.
- `clear_and_transfer_data`: Clears two stack slots, calls a routine with a value from a global variable, and then stores the returned value at offset 8 of a structure pointed to by a value at offset -68 of a5 before branching.
- `render_blt_animation_sequence`: Processes a data stream to determine animation types and updates a pointer table, then performs a series of Blitter operations to draw graphics using parameters such as source, destination, and size.
- `update_subsequence_buffer_and_timer`: Determines a subsequence type based on a bit flag, copies a data block to a local buffer, and calculates a new timer value by subtracting a calculated duration from an existing value.
- `update_animation_pointer`: Updates a pointer in a table by adding a bit-shifted value from a register to an existing value.
- `update_entity_state_and_animations`: Iterates through an entity list to update internal state values and animation pointers based on command bytes.
- `update_clamped_input_vectors`: Splits a 16-bit input value from a global variable into two 8-bit components and calculates the difference from their previous values stored in a structure.
- `update_clamped_values`: Updates two values in a structure by retrieving data from tables based on an index, applying clamping logic to ensure the results stay within specified minimum and maximum bounds.
- `call_empty_routine`: Calls another routine with a constant value of fifteen.
- `execute_conditional_callbacks`: Checks several global pointers and, if they are non-zero, executes the routines or library functions they point to.
- `execute_recursive_calls`: Calls three different routines via pointers on the stack, then calls a fourth routine, clears a longword on the stack, and calls a fifth routine before returning.
- `initialize_library_pointers`: Loads library base addresses into global variables and checks if certain library functions return zero, potentially triggering a routine that clears an array or updates a global variable.
- `invoke_copy_data_table_with_offset`: Calculates a source address by adding an offset to a global variable and passes this address and a parameter to a routine that copies a table of words into a destination buffer.
- `iterate_and_call_function`: Iterates thirty-two times, calling a function with a global pointer and a value retrieved from a pointer-indexed table.
- `clear_global_pointer_target`: Clears a byte at a location derived from a global pointer and a pointer-indexed table, then calls another routine.
- `execute_loop_calls_2`: Calls a routine twice using a range or certain values, passing a destination buffer and a range or certain values.
- `call_function_with_split_parameter`: Calls a function with the constant value 10 and calls another function using a value split from a single parameter and a constant.
- `process_string_table_entry`: Uses a parameter to calculate an offset into a table, retrieves a pointer, and calls a library function using a value from a global variable.
- `update_pointer_from_string`: Retrieves a pointer or identifier from a string-based table and stores the result in a global variable, with a conditional check for a zero return.
- `traverse_entity_list`: Recursively calls another routine if a certain bit is set in a field within a list of structures.
- `empty_c_function`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `call_function_with_global_pointer`: Calls a function using a value stored at a global pointer location.
- `call_function_with_global_pointer_alt`: Calls a function using a value stored at a global pointer location using a different function pointer.
- `call_function_with_indirect_values_2`: Calls a function using a global pointer and then calls another function using two values retrieved from memory locations pointed to by global variables, with the order of arguments depending on a bit in the first parameter.
- `call_function_with_indirect_values`: Calls a function using two values retrieved from memory locations pointed to by global variables.
- `call_function_with_parameter`: Calls a function using a global pointer and a provided parameter.
- `empty_c_function_2`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `execute_conditional_draw`: Calls a routine with a parameter and a constant, then conditionally calls another routine to perform drawing or data operations based on the return value.
- `execute_single_function_call`: Pushes a constant, a pointer from offset 8 of a5, and a pointer from offset minus 24736 of a4 onto the stack, then calls a routine at offset minus 32384 from a4.
- `update_structure_member_values`: Pushes three values onto the stack to call a function using data from a structure in a5 and a table in a4.
- `branch_conditionally`: Subtracts a constant from d0, and if the result is zero, branches to one location, otherwise it branches to another location.
- `perform_multiple_function_calls_2`: Executes a sequence of four function calls that manipulate values stored in a structure, including clearing a value and copying data between.
- `perform_multiple_function_calls`: Executes a sequence of four function calls that manipulate values stored in a structure, including clearing a value and copying data between locations.
- `set_structure_bounds_and_clear`: Calls a library function to create a structure, clears a memory range, and then calls another routine using a pointer or identifier retrieved from that structure.
- `update_global_with_sum`: Calculates a sum involving a global variable and a value from a library call, then stores a bit-manipulated version of that sum into a global variable.
- `accumulate_global_value`: Performs a complex arithmetic loop that accumulates values from a global variable and other memory locations into a global variable.
- `return_uninitialized_stack_value`: This routine returns an uninitialized value from the stack.
- `increment_global_with_sum`: Calculates a sum involving a global variable and certain memory locations, then adds a repeated global variable value and that sum to a global variable.
- `initialize_system_state_2`: Resets several global variables to zero or a constant and executes a sequence of indirect function calls and conditional branches.
- `execute_callback_list_callback`: Executes a routine or a sequence of routines retrieved from a table or a global pointer-based list.
- `call_wrapper_routine`: Calls another routine and returns.
- `load_and_call_function`: Loads two 32-bit values from a table into global variables and then calls a function pointer.
- `initialize_animation_parameters`: Calls a routine with a specific constant, executes an indirect function call, and then calls another routine with a different constant.
- `initialize_system_state`: Resets several global flags or counters and executes a sequence of library or internal routines before calling another routine with a global variable.
- `reset_global_flags`: Calls a routine with a constant, resets a global word to zero, executes two indirect calls, resets another global byte to one, and calls a final routine.
- `trigger_replay`: Calls another routine with a specific address and a global variable.
- `execute_multiple_initializations`: Calls a routine with a constant, then executes two subsequent indirect routine calls.
- `conditionally_initialize_system`: Checks if a 16-bit value at an offset in a structure is zero, then calls several routines, potentially calling another routine with a calculated value, and finally calls itself recursively.
- `set_half_state_flag`: Checks a parameter, calls a routine with a constant if non-zero, sets a global byte to zero, executes an indirect call, and calls another routine with a constant.
- `initialize_memory_tables`: Sets certain memory locations to specific constant values using a loop that runs four times.
- `sum_table_bytes`: Iteratively calls a function to fetch values from a table and accumulates certain bytes into a local variable based on provided parameters.
- `update_tables_with_calculated_offsets`: Writes certain values to a table, calculates and stores new pointer-based offsets into a table, and calls a routine with a pointer from a table.
- `initialize_game_state`: Resets several memory-mapped or global arrays to zero and configures a table of parameters based on a specific or previously set value.
- `check_and_combine_bytes`: Calls a routine twice to check if returned values are zero, then either calls another routine with two parameters or sets a byte in a global variable and returns.
- `execute_sequence_of_function_pointers`: Executes a series of indirect function calls using addresses or offsets derived from a global pointer, and writes a constant value to a memory location.
- `dispatch_conditional_pointers`: Checks a 16-bit value at an offset from a pointer; if it is zero, it calls four different routines via pointers in a structure, otherwise it calls a single routine via a pointer.
- `update_conditional_state`: Calls a routine with a constant, conditionally sets a global byte, and updates a global word or pointer based on the result of an indirect call or a comparison.
- `call_offset_routine`: Calls another routine using a value calculated from a pointer and an offset.
- `recurse_with_parameter`: Checks a parameter and calls itself recursively with that parameter and a global variable.
- `call_library_with_parameters`: Calls a library function using a pointer and certain values retrieved from a table.
- `update_conditional_table_entry`: Initializes a memory range to a constant value and then conditionally updates a table entry based on a comparison with a library function return value.
- `validate_range_and_branch`: Compares a 16-bit word at a negative offset from a pointer against 32 and 0, then branches to another routine if the value is outside that range, otherwise it branches to another instruction within the routine.
- `store_word_to_offset`: Stores a 16-bit word from an offset of 8 in a structure into a memory location at a negative offset from a pointer.
- `recursively_call_routine`: Checks if a parameter is non-zero and, if so, calls itself with that parameter.
- `empty_c_function_3`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `update_table_data`: Iterates through a loop to copy or update several values in a table based on conditional checks and pointer-based lookups.
- `test_byte_in_table_and_return`: Tests a word at a negative offset from a pointer in a4; if the value is zero, it branches to another routine, otherwise it clears d0 and returns.
- `check_byte_and_branch`: Loads a byte from an offset of a structure in a5, uses it as an index to test a byte in a table at an offset from a4, and branches based on the result.
- `process_data_loop_2`: Increments a 16-bit value at an offset from a pointer, compares it to decimal 4, and loops to perform data operations involving a table and a function call until the counter reaches 4.
- `process_data_loop`: Performs a loop that increments a 16-bit value at an offset from a pointer, compares it to decimal 4, and either writes a negated byte to memory or calls a routine via a pointer.
- `write_negated_byte_to_memory`: Calculates a byte value by adding 1 to a byte from offset 9 of a5, negating it, and storing it at a memory location determined by adding a byte from offset minus 8 of a5 to an offset of minus 18750 from a4.
- `increment_and_branch_on_counter`: Increments a 16-bit value at an offset from a pointer, compares it to decimal 4, and branches to another routine or loops back to itself.
- `initialize_array_bounds`: Clears a range of memory and then populates a secondary table with index-based offsets.
- `initialize_bounds_logic`: Compares a word from a table in a4 with a byte from a4, and if the comparison condition is met, writes two values to a structure in a5 before branching to another routine.
- `initialize_array_bounds_3`: Iterates through a loop, checking a byte at an offset from a4 against a value at an offset from a5, and performs memory writes and routine calls based on comparison results.
- `initialize_array_bounds_2`: Clears two bytes and a word at specific offsets from a pointer, calls another routine, and then either sets a word in a global variable or branches to another routine based on a byte check.
- `clear_word_at_offset`: Clears a 16-bit word at a specific offset from a pointer.
- `update_index_with_function_results`: Iterates through a loop, calling a function via a pointer and storing the result or its negation into a table.
- `load_and_call_pointers`: Calls two library functions, clears a table, loads several values from a library-referenced structure, and calls another routine for each loaded pointer.
- `execute_callback_list`: Iterates through a table of four pointers and calls another routine for any non-zero pointer, then calls two library functions.
- `process_recursive_parameters`: Executes a function call using a value from a pointer and then calls itself recursively with modified parameters.
- `dispatch_indirect_calls`: Calls three different routines using a pointer from a table, passing various combinations of provided parameters.
- `dispatch_handler_chain`: Calls a routine, then conditionally performs further calls or a loop of eight calls based on values in a structure and a table, finally calling another routine and a third routine.
- `toggle_structure_bounds_via_pointer`: Calls a routine via a pointer using a value from a structure, then calls another routine twice with incremented values from offsets 10 and 12 of a structure, followed by a call via a pointer using a value from offset 22 of that structure, and finally calls the second routine again with the original values from offsets 10 and 12.
- `execute_parameterized_calls_loop`: Calls a routine via a pointer using a value from a table, then executes a loop eight times calling another routine with parameters derived from a structure and two tables, before calling two more routines.
- `decrement_and_branch`: Decrements d0 multiple times, branching to different locations depending on whether d0 reaches zero after subtracting one, one, or six.
- `execute_parameterized_calls`: Calls a routine via a pointer using a value from a table, then calls another routine using four values retrieved from a structure.
- `call_wrapper_routine_2`: Calls a function via a pointer with three parameters, calls a second function via a pointer, and then calls another routine using the first parameter, the fourth parameter, and the result of the second function.
- `call_stack_manipulation_routines`: Calls a routine that increments two 16-bit values at specific offsets relative to a6 and then calls a routine that loads a 16-bit word from an offset of minus four from a pointer in a5.
- `increment_stack_values`: Increments two 16-bit values at specific offsets relative to a6 and then branches to another location.
- `return_value_from_stack`: Loads a 16-bit word from an offset of minus four from a pointer in a5, then returns.
- `call_with_offset_parameters`: Calls a routine via a pointer using a single parameter, then calls another routine using four parameters where two are sums of input values.
- `call_via_offset_table`: Retrieves bytes from a table using an offset and calls a routine twice if a specific byte in the table is non-zero.
- `dispatch_table_attribute_updates`: Reads a 10-byte entry from a table using an index and extracts various byte and word values to pass as arguments to three different function pointers.
- `update_table_data_2`: Extracts multiple values from a table using an index and offsets, then calls three different routines with these values and updated pointers.
- `call_subroutine_via_pointer`: Calls a routine through a pointer stored in a global table using a passed parameter.
- `execute_indirect_call`: Fetches a function pointer from a table using an offset from a base address and calls it with a parameter.
- `execute_indirect_function_call`: Fetches a function pointer from a memory location and calls it using a value passed as an argument.
- `clear_memory_buffer`: Uses nested loops to set a range of memory to zero.
- `update_table_values_via_index`: Calculates a value from a table using a byte index and an offset, then adds this value to three separate 16-bit locations within a structured data block.
- `add_to_table_value`: Calculates an address in a table using an index and an offset, then adds a value from a register to the memory at that address.
- `call_external_function`: Calls a routine through a pointer at an offset of negative 32386 from a6, stores a byte from offset 23 of a5 into a global variable at offset negative 13962 from a4, and then branches to another location after extending a word from offset 24 of a5 into a longword in d0.
- `test_and_clear_longword`: Tests a longword at an offset of a5; if it is non-zero, it branches to another routine, otherwise it clears a longword at an offset of a5 and sets a longword at an offset of a5 to one.
- `negate_and_call_callback`: Tests a longword at an offset in a structure, negates it if it is not zero, calls a routine using a pointer from the structure, and stores the negated result of that call back into the structure.
- `execute_callback_chain`: Calls several routines via pointers stored in a table, stores a returned value in a structure, and performs conditional calls based on values in that structure.
- `store_and_call_concatenated`: Calls a routine, stores a returned value in a global variable, and calls another routine using a concatenated 32-bit value.
- `call_parameterized_routines`: Sets a byte in a table, calls two routines via pointers using values from a structure, and conditionally updates a byte in a table.
- `decrement_and_branch_on_d0`: Decrements a longword in d0 and branches based on whether the result is zero or one, otherwise it branches to another location.
- `pop_and_or_registers`: Pops three 32-bit words from the stack into d0 and performs a bitwise OR operation on d0 with zero.
- `tiny_move`: Small routine of 1 instruction that copies d0 to -(a2).
- `tiny_move_2`: Small routine of 1 instruction that copies d0 to -(a7).
- `transfer_stack_and_branch`: Clears a 16-bit value at offset minus 2 of the structure in a5, checks the value at offset 12 of a5, and if it is not zero, moves the cleared value to offset minus 4 of a5 before branching to another routine; otherwise it branches to a different location.
- `calculate_interpolated_values`: Iterates through a nested loop structure to perform calculations based on values retrieved from a table.
- `initialize_global_state`: Calls a routine with two arguments, stores the return value in a global variable, and then clears two small arrays of four words each to zero.
- `call_routine_with_constant`: Calls a routine using a value stored in a global variable and a constant integer as an argument.
- `enable_dma_channel`: Modifies the DMA controller register to enable a DMA channel.
- `update_dma_config`: Writes a value from a memory location to a hardware register and sets another hardware register to a constant value.
- `update_coprocessor_hardware`: Calls three separate routines to write a value from a memory location to a hardware register and set another hardware register to a constant value.
- `enable_dma_channels`: Sets a global variable to a value that enables DMA channels via the DMACON register.
- `write_hardware_registers`: Writes two word-sized values into a hardware register or a memory-mapped area using an offset derived from a parameter.
- `lookup_table_entry`: Loads a word from an offset of a5, extends it to a longword, shifts it left by two, and tests a byte in a table at an offset from a4.
- `lookup_and_call_function`: Clears a word, sets a word to decimal 40, fetches a pointer from a table using a value from a structure, and calls that routine.
- `write_configuration_values`: Writes three 16-bit values to a table in a4 and two 16-bit values to a structure in a5, then branches to another routine.
- `frag_move_add_bra`: Short code fragment that copies 512 to the memory at an offset from a5, then copies the memory at an offset from a5 to d0, then adds d0 to the memory at an offset from a5, then copies 1 to the memory at an offset from a5, then copies 1 to the memory at an offset from a4, then copies 40 to the memory at an offset from a4 (2 times in a row), then jumps to another point in the code.
- `frag_move_tst_bne_bra`: Short code fragment that copies 1 to the memory at an offset from a5, then tests the memory at an offset from a4, then branches if the last result was not zero, then copies 1 to the memory at an offset from a5, then copies 120 to the memory at an offset from a5, then jumps to another point in the code.
- `write_and_call_routine`: Writes the value 2 to a memory location calculated using a value from a structure in a5 and then calls another routine with a value from offset minus 4 of a5.
- `branch_to_offset_target`: Performs a short branch to another instruction offset.
- `jump_via_table`: Compares d0 to decimal 18, and if it is not less than 18, shifts d0 left by one and jumps to an address from a table using the new d0 value.
- `branch_to_offset`: Performs a short branch to a specific instruction offset.
- `clear_and_set_pointers`: Clears a range of memory, calls a library function, and stores return values from other routines into a global variable.
- `setup_stack_and_branch`: Sets up a stack frame and branches to another routine.
- `update_table_from_lookup`: Iterates through a table to update a destination memory area using values fetched from a secondary lookup table.
- `call_function_conditionally`: Checks a global variable and calls a function pointer with a specific value if that variable is non-zero, then calls the same function pointer with a different constant.
- `decrement_counters_and_bounds`: Decrements a global counter and, if it reaches zero, updates a loop count and decrements values in a table based on conditional checks of other table entries.
- `update_pointer_and_call`: Calls a function pointer, calls another function pointer with zero, and copies a value from a memory location to a global variable.
- `reset_function_and_copy`: Calls a function pointer with zero and copies a value from a memory location to a global variable.
- `reset_state_and_call_subroutines`: Clears a value in a global memory location and then executes two previously stored function pointers, passing a zero or no argument to the first.
- `execute_function_pointer`: Calls two routines and then calls a function through a pointer stored at a specific offset from a base address in a6.
- `configure_dma_and_clear_flag`: Clears a global flag and calls a routine to enable a specific number of DMA channels, followed by a routine that writes a value to a memory location.
- `check_and_return`: Checks a long value at offset minus 18790 of a4 and returns if the value is not zero; otherwise it returns.
- `call_routine_with_pointer`: Calls another routine twice using values fetched from a pointer stored in a structure.
- `format_numeric_digits_and_dispatch`: Converts a signed integer into individual decimal digits stored in a local array, then iterates backward through the array to call a routine using values from a table, unless a specific condition sets the digits to 10 or 32.
- `modify_table_and_dispatch_callback`: Iterates backward through a list to update short values in a table with 10 or 32 based on specific conditions, then iterates through the list again to call a function pointer with two arguments for every entry whose table value is not 32.
- `iterate_and_call_on_condition_2`: Iterates through a list to update values in a table and then calls a function pointer with two arguments if a value in the table does not match a specific constant.
- `iterate_and_call_on_condition`: Iterates through a list and calls a function pointer with a value from a memory location if a certain condition in a lookup table is met.
- `negate_and_move_word`: Checks a word at offset 8 of the structure in a5 and if it is negative, moves the negated value into d0 and returns; otherwise it returns.
- `move_and_branch`: Moves a word from an offset of a5 into d0 and branches to another routine.
- `initialize_and_branch`: Sets up a stack frame, clears a word at a negative offset from a5, and branches to another routine.
- `copy_byte_sequence`: Copies a sequence of bytes from one memory area to another using a loop and returns the final index.
- `process_and_update_byte`: Clears a byte at offset 17706 of the structure in a4, enters a loop that calls another routine and updates a global variable with the result, and conditionally updates a byte in a4 based on values from a structure pointed to by a global variable.
- `clear_and_branch`: Clears a byte at offset 17706 of the structure in a4 and a word at offset 2 of the structure in a5, pushes a long value from offset 13418 of the structure in a4 onto the stack, calls another routine, adjusts the stack pointer, and branches to another routine if the word at offset 2 of the structure in a5 is zero, otherwise it branches to a different location.
- `tiny_unlk_rts`: Small routine of 2 instructions that removes the stack frame held in a5, then returns.
- `update_position_and_clear_byte`: Calculates a new coordinate using a pointer-based offset and calls a routine with the result, then potentially clears a byte in a buffer if a certain condition is met.
- `decompose_and_render_value`: Calls a routine with a parameter, then enters a loop that iterates six times to call another routine and a third routine using values from a table or a global variable.
- `parse_and_open_file`: Copies a string from a buffer into a global structure until a colon or null terminator is reached, then attempts to open the file.
- `execute_nested_loops_2`: Performs a series of nested loops that compare values in a table, update a global variable, and execute indirect function calls.
- `call_and_unlk`: Calls another routine, sets d0 to 1, removes the stack frame held in a5, and returns.
- `update_status_and_call_routine`: Writes a word to an offset in a structure pointed to by a4, calls another routine, pushes a pointer to a stack, copies a longword from an offset in a5 to the stack, and calls another routine.
- `execute_nested_loops`: Executes a series of nested loops that call other routines and perform conditional updates to a global variable and a library function call based on comparisons of values in a table.
- `decrement_and_branch_2`: Subtracts decimal 80 from d0, branches if d0 is zero, otherwise subtracts decimal 2 from d0, branches if d0 is zero, otherwise branches to an earlier instruction.
- `branch_to_offset_5766`: Performs a short branch to a location within another routine.
- `branch_to_middle_of_routine`: Performs a short branch into the middle of another routine.
- `evaluate_state_condition`: Checks a parameter, calls another routine, and updates a global variable with the result.
- `handle_disk_swap_and_state_transition`: Checks a flag to determine if a disk swap or state change is required, then updates a global state variable and executes a sequence of conditional routine calls or an infinite loop.
- `display_write_protect_messages`: Pushes four message constants and text pointers onto the stack in sequence, calling an indirect function via pc-relative jsr for each one to display them.
- `show_unplayable_error_message`: Pushes constant 95 and a pointer to text, then calls a pc-relative routine to display it.
- `display_continue_prompt_and_dispatch`: Pushes the constant 105 and a pointer to the text 'PRESS BUTTON TO CONTINUE' on the stack, calls an indirect function to display it, then compares d0 against 6.
- `write_table_values`: Iterates up to five times to write values from a table into a destination via a routine call, then resets a global variable if certain conditions are met.
- `execute_indirect_function`: Loads a function pointer from a memory location and calls it using a constant argument.
- `get_and_return_value`: Calls a routine and returns a value stored in a global variable.
- `check_and_return_immediately`: Sets up a stack frame, tests a longword at an offset in a structure, and if it is zero, clears d0 and returns; otherwise it returns.
- `initialize_structure_values`: Writes several words to various offsets in a structure in a4, including copying a word from a structure in a5 to a structure in a4, and sets several specific word values at offsets within that structure.
- `update_counters_and_bounds`: Decrements a global counter and, if it reaches zero, sets two specific values; otherwise, it updates a value by adding it to another, clamping the result between two other values and storing the result in two different locations.
- `conditional_execute_routines`: Checks several global conditions and, if satisfied, executes two different routines based on a returned value and a counter check.
- `update_game_state_parameters`: Reads a value from a global structure, adds seven to it, and uses the result to perform various conditional updates to multiple fields within the same structure.
- `update_status_values`: Stores the word 1 at offset -13348 and the word 20 at offset -13350 of the structure in a4, then branches to another routine.
- `update_status_values_alt`: Stores the word 1 at offset -13348 and the word 40 at offset -13350 of the structure in a4, then branches to another routine.
- `update_structure_fields`: Calculates a value based on a division of a word from a structure, then conditionally writes several words to different offsets of a structure using values from a table.
- `update_structure_from_table`: If a value at offset -15444 of the structure in a4 is greater than 2, it updates several fields in the structure in a4 using values from a table indexed by a value from a structure in a5.
- `modify_structure_values`: Writes a word to an offset in a structure, calculates an offset using a value from a structure, moves a word from a table to a structure, and conditionally writes several other values to the structure.
- `set_structure_constants`: Stores the word 1 at offsets -13356 and -13352, and the word 388 at offsets -13354 and -13350 of the structure in a4, then branches to another routine.
- `decrement_and_test_d0`: Tests d0 and performs a series of conditional subtractions of various amounts, branching to other routines if d0 reaches specific values, otherwise it unlinks a5 and returns.
- `call_output`: Wrapper that calls the dos library function Output and returns its result to the caller.
- `copy_string_to_buffer`: Copies bytes from a source pointer to a destination pointer until a zero byte is encountered, including the terminator.
- `compute_string_length`: Walks forward through a zero-terminated byte string and returns the number of bytes before the terminator.
- `fill_buffer_with_count`: The routine iterates a specified number of times, writing the current loop counter value as a byte to a destination buffer and incrementing the pointer.
- `initialize_structure_state`: Loads a pointer from an offset of 8 in a5 into a2, clears a word at offset -2 of the structure in a5, and branches to another routine.
- `branch_with_data_move`: Moves a word from offset 12 of the structure in a5 into d5 and then branches to another routine.
- `execute_pointer_loop`: Pushes a value from an offset of 16 in a5 onto the stack, calls another routine, and then enters a loop that continues as long as the returned value is not equal to 65535.
- `update_data_and_branch`: Stores a byte from d4 into a2, increments a2, and enters a loop that decrements d5 and repeats the process if d5 is not zero, eventually performing comparisons on a value from a stack offset and branching based on the result.
- `clear_bit3_and_test_bit2`: Loads a structure pointer from offset 8 of the frame in a5, clears bit 3 of the status byte at offset 12 of that structure, then tests bit 2 of the same byte.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `finalize_buffer_and_validate_entry`: Checks whether the word at offset 16 of the frame in a5 equals 1 and the longword at offset 0 of the structure in a2 is nonzero; if both hold, it subtracts the difference between the pointer at offset 4 and the count at offset 0 from the longword at offset 12 of the frame.
- `frag_moveq_bra`: Short code fragment that loads 0 into d0, then jumps to another point in the code.
- `compute_adjusted_buffer_size`: Sets up a stack frame, loads a pointer from offset 8 of the frame into a2, pushes three arguments (1, 0, and a sign-extended byte from offset 13 of the structure) and calls another routine to get an initial value stored in a local.
- `subtract_array_difference`: If the first element of an array is non-zero, subtracts the difference between the first two elements from a stored longword and returns it.
- `process_pointer_stream_2`: Loads a pointer from an offset of 8 in a5 into a2, compares a word at offset 4 of that pointer with a word at offset 0, and if the comparison fails, calls another routine before updating a2 and returning.
- `process_pointer_stream`: Loads a pointer from a2 into a0, increments the pointer in a2, extracts a byte from the address in a0 into d0, and branches to an earlier instruction in this routine.
- `check_bitmask_status`: Loads a pointer from an offset of 8 in a5 into a2, checks if bits 3 or 4 of a byte at offset 12 of that pointer are set, and otherwise returns.
- `process_data_structure_list`: Clears bit 2 of a byte at offset 3 of a structure in a2, then iterates through a list of structures starting from a calculated pointer until a limit is reached, calling another routine for each entry that matches a specific bit pattern.
- `apply_bitmask_to_byte`: Sets the lower 5 bits of a byte at offset 12 of the structure in a2 to 16 and then branches to an earlier instruction in this routine.
- `calculate_and_process_pointer`: Extends d4 to a longword, adds it to a value at offset 8 of the structure in a2, stores the result at offset 4 of the structure in a2, updates a0 from the new pointer at offset 8, increments the pointer in a2, and branches to an earlier instruction in this routine.
- `frag_link_move_jsr_movea_tst_bne_moveq`: Short code fragment that creates a stack frame in a5, then copies a2 to the stack, then calls another routine, then copies d0 to a2, then tests d0, then branches if the last result was not zero, then loads 0 into d0, then copies the top of the stack to a2, then removes the stack frame held in a5, then returns.
- `frag_move_bsr_lea_bra`: Short code fragment that copies a2 to the stack, then copies the memory at an offset from a5 to the stack (2 times in a row), then calls another routine, then loads the address of the memory at an offset from a7 into a7, then jumps to another point in the code.
- `search_string_table_for_match`: Sets up a stack frame, calls a helper routine, then loads a pointer to a global string table at offset -21484 from a4.
- `compare_bytes_from_two_pointers`: Copies a2 into a0 and loads a pointer from offset 12 of a5 into a1, then reads a byte from each pointer and compares them.
- `frag_move_jsr_cmp_addq_bne_moveq_bra`: Short code fragment that copies the memory at an offset from a2 to the stack, then copies the memory at an offset from a5 to the stack, then calls another routine, then copies d0 to d4, then compares d0 with 65535, then adds 6 to a7, then branches if the last result was not zero, then loads 0 into d0, then jumps to another point in the code.
- `frag_movea_move_bra`: Short code fragment that copies the memory at an offset from a5 to a0, then copies d4 to the memory at an offset from a0, then copies the memory at an offset from a5 to a0, then copies 1 to the memory at an offset from a0, then copies the memory at an offset from a5 to d0, then jumps to another point in the code.
- `traverse_and_modify_linked_structures`: Validates a header, traverses a list of pointers, and for each entry, performs memory operations involving pointer redirection and calls a routine via a global pointer.
- `compare_and_decrement_pointer`: Compares a byte from a buffer with a value in a register, and if they match, decrements the pointer in a register and returns.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `jump_to_address_with_stack_save`: Pops an address into a0, pushes d2, d3, and a4 onto the stack, pushes a0 onto the stack, and jumps to the address in a0.
- `execute_indirect_jump`: Restores registers from the stack and performs an indirect jump using a pointer retrieved from the stack.
- `validate_index_and_check_table_entry`: Reads a word from offset 8 of the stack frame into d4, calls a library routine, then multiplies d4 by 6 to compute an offset and adds it to a base pointer loaded from offset -17296 of a4.
- `seek_file_and_handle_error`: Reads a word at offset 14 of a5, decrements it by one, and pushes it along with the word at offset 10 and the value pointed to by a2 onto the stack.
- `frag_clr_move_jsr_lea_bra`: Short code fragment that clears the stack (2 times in a row), then copies the memory at a2 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then jumps to another point in the code.
- `pass_argument_to_table_search`: It pushes its argument onto the stack, calls the table-searching routine, cleans up the stack, and returns.
- `frag_link_movem_movea_jsr_moveq_bra`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies the memory at an offset from a5 to a2, then calls call_library_and_branch, then copies the memory at an offset from a4 to a3, then loads 0 into d4, then jumps to another point in the code.
- `frag_move_muls_tst_beq_addq_cmp_blt_mov`: Short code fragment that copies d4 to d0, then multiplies d0 by 6 (signed), then tests an indexed entry from a3, then branches if the last result was zero, then adds 1 to d4, then compares d4 with the memory at an offset from a4, then branches if the comparison was less, then loads 6 into d5, then jumps to another point in the code.
- `lock_create_and_register_file_entry`: Tests bit 1 of the word at offset 12 of the structure in a5; if set it locks a file, then deletes it via another routine, calling an error handler on failure.
- `frag_pea_move_jsr_addq_bne_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then copies a2 to the stack, then calls call_io_err, then copies d0 to d6, then adds 8 to a7, then branches if the last result was not zero, then calls another routine, then copies d0 to d5, then jumps to another point in the code.
- `frag_pea_jsr_move_addq_beq_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then pushes the address of a location in the code onto the stack, then calls call_library_vector_552_3, then copies d0 to d7, then adds 8 to a7, then branches if the last result was zero, then copies d7 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `write_and_seek_with_table_store`: Pushes a value of 1, a pointer to a two-character string, and d6 onto the stack then calls a write routine, followed by pushing -1, 0, and d6 and calling a seek wrapper.
- `close_file_on_delete_flag_set`: Tests bits 8 and 10 of the word at offset 12 of a5 by masking with 1280; if both are set it pushes d6 and calls a close routine, then stores error code 4 into a global at offset -13328 from a4 and returns -1.
- `store_entry_and_seek_optionally`: Multiplies d4 by 6 to compute an index, stores the value of d6 into a longword at that offset in a table pointed to by a3, and writes a word from offset 12 of a5 into the word at offset 4 of the same table entry.
- `execute_conditional_library_call`: Calls check_status_bit and call_library_and_branch.
- `check_status_bit`: Masks a word from an offset in a2, compares it to one, and if it does not match, writes a word to an offset in a4 and branches.
- `execute_io_operation`: Calls another routine with three parameters, and if the result is negative one, calls a second routine and stores its result in a structure at a specific offset.
- `branch_with_register_move`: Moves the longword in d5 into d0 and then branches to another routine.
- `check_pointer_value`: Saves registers to the stack, compares a word at a pointer to a constant, and either branches to a specific location or increments the pointer and branches elsewhere.
- `update_table_entries`: Iterates through a table to find non-zero values and updates a secondary list by writing specific values and incrementing pointers.
- `manage_library_resources`: Interacts with library structures to check status, execute functions, and update a pointer in a table.
- `safe_memory_copy`: The routine copies a specified number of bytes from a source to a destination, handling overlapping memory regions by copying backwards if the destination address is higher than the source.
- `clear_memory_and_call_function`: Clears a block of memory using a loop and then calls a function pointer retrieved from a global variable.
- `load_address_into_a4`: Loads a constant value into register a4 and returns.
- `parse_quoted_string_tokens`: Parses a string into individual tokens by handling whitespace and quoted substrings, then stores the resulting pointers into a newly allocated array.
- `tiny_move_3`: Small routine of 1 instruction that copies d0 to d0.
- `set_limit_and_branch`: Sets register d0 to 32767 and branches to another routine.
- `copy_string_with_limit`: Copies bytes from a source pointer to a destination pointer, stopping at a null terminator or when a counter reaches negative one, and ensures a null terminator is written at the next destination byte if the counter expires first.
- `copy_string_pad_zeros`: Copies bytes from a source to a destination up to a specified count or until a null terminator is found, then fills any remaining bytes in the count with zeros.
- `multiply_32_bit_values`: Computes the full 64-bit product of two 32-bit values using the cross terms of their 16-bit halves.
- `call_library_function`: Saves registers, loads a pointer from a structure, calls a routine via a pointer on the stack, stores the result in a structure, and restores registers before returning.
- `process_window_data`: Calls several routines to retrieve data, updates a structure at offset 96 and 100 with values from a library call, and then clears a global variable at offset 52.
- `tiny_move_4`: Small routine of 1 instruction that copies d0 to d5.
- `perform_signed_division`: The routine reads two signed inputs, flips the sign flag based on their signs, calls another routine and optionally negates its result, then combines that result with the second input into a 32-bit value.
- `prepare_signed_operands`: Saves registers, clears a register, and checks the sign of two longwords, negating them and setting a counter if they are negative before calling another routine.
- `call_and_return_concatenated`: The routine calls another routine and returns a 64-bit value formed by concatenating the original D1 contents with the value left in D1 by the call.
- `recursive_call`: The routine calls another routine and then returns.
- `swap_rotate_and_divide`: Performs a series of word swaps, rotations, and conditional subtractions in a loop, or performs division and modulo operations on words if a specific bit is set.
- `swap_and_rotate_words`: Swaps the high and low words of a value, then repeatedly doubles a pair of words while propagating carry and performing conditional subtractions fifteen times.
- `update_structure_elements`: Calls another routine to copy a byte from offset 9 of a structure in a5 to a location in a0 and increments a2, then calls a third routine that loads a pointer from offset 8 of a5 into a2 and performs a bitwise check on a byte at offset 12.
- `update_byte_at_pointer`: Copies a byte from an offset of 9 in a structure pointed to by a5 to a location pointed to by a0, increments the pointer in a2, and branches to an earlier instruction.
- `iterate_memory_range`: Sets up a loop that calls another routine while incrementing a pointer by 22, comparing the pointer against a value derived from a global variable, and returns a pointer from a2 if the comparison condition is met.
- `frag_link_movem_movea_moveq_move_bne_un`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies the memory at an offset from a5 to a2, then loads 0 into d4, then copies a2 to d0, then branches if the last result was not zero, then loads 255 into d0, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `close_file_and_clear_handle`: Tests a byte at offset 12 of a2; if nonzero it checks bit 2 to conditionally call a check-and-branch routine, then calls a system routine via a jump table in a4.
- `check_bit_and_branch`: Saves registers, loads a pointer from offset 8 of a5 into a2, writes a constant to an offset in a4, and if bit 4 of a byte at offset 12 of a2 is not set, branches to another routine; otherwise it sets d0 to negative 1 and returns.
- `process_structure_data`: Compares a word at offset 12 of a structure in a5 with negative 1, and if they are not equal, clears bit 2 of a byte at offset 12 of a2, clears a longword, and calls another routine.
- `clear_data_on_condition`: Compares a word at offset 12 of a5 with negative 1, and if they are not equal, clears bit 2 of a byte at offset 12 of a2, clears a longword at a2, clears a longword at offset 4 of a2, sets d0 to zero, and branches to another location.
- `update_structure_and_return_value`: Updates a structure by setting its first two longwords to the value of a third longword, or alternatively updates its first two longwords and a byte at offset 3 using values from a third longword and a short at offset 4, then returns a 16-bit value.
- `update_structure_and_write_byte`: Updates a 32-bit value in a structure by adding a 16-bit value to a 16-bit component, sets bit 2 of a byte at offset 3, increments a pointer, and writes a byte from an offset of 13 in a structure to the new pointer location.
- `scan_entry_array_for_active_flag`: Loads the address of a global array from offset -21430 relative to a4 into a2, then tests byte at offset 12 of that entry.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_clr_move_bra`: Short code fragment that clears the memory at a2, then clears the memory at an offset from a2 (2 times in a row), then copies a2 to d0, then jumps to another point in the code.
- `update_structure_fields_2`: Calls another routine and, if the return value is zero, sets a 16-bit value at offset 16 and a 32-bit value at offset 8 of a structure in param_1; otherwise, it sets a 16-bit value at offset 16, sets bit 1 of a byte at offset 12, and sets a 32-bit value at offset 8.
- `update_structure_and_call_handler`: Writes a 16-bit constant to offset 16 of a structure, sets bit 1 of a byte at offset 12, and copies a longword from a stack location to offset 8 of the structure.
- `frag_link_movem_movea_bra`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies the memory at an offset from a4 to a2, then jumps to another point in the code.
- `loop_and_call_routine`: Stores a pointer from a2 in a3, increments a 32-bit value from offset 4 of a2 by 8, pushes the new value and the original pointer onto the stack, calls a routine using a pointer from a4, and loops if the value in d0 is not zero until it clears a 32-bit value at offset -20114 from a4.
- `allocate_and_link_node`: Calls a function pointer with two parameters, and if the result is not zero, stores a longword from a structure into the new memory, links it to a global variable, and updates a pointer in a structure.
- `move_and_offset_pointer`: Moves a longword from an offset of negative 20114 in a4 to a location in a2, updates a structure at offset 4 with a value from offset 8 in a5, and branches to an earlier instruction.
- `forward_parameter_field`: The routine forwards the second field of its parameter structure to another routine and then returns.
- `frag_link_movem_suba_movea_bra`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then subtracts a3 from a3, then copies the memory at an offset from a4 to a2, then jumps to another point in the code.
- `walk_linked_list_checking_pointers`: Computes a target address by subtracting 8 from the value at offset 8 of a5 and compares it to a2.
- `frag_move_beq_bra`: Short code fragment that copies a3 to d0, then branches if the last result was zero, then copies the memory at a2 to the memory at a3, then jumps to another point in the code.
- `frag_move_addq_jsr_moveq_bra`: Short code fragment that copies the memory at a2 to the memory at an offset from a4, then copies the memory at an offset from a2 to d0, then adds 8 to d0, then copies d0 to the stack, then copies a2 to the stack, then calls another routine, then loads 0 into d0, then adds 8 to a7, then jumps to another point in the code.
- `validate_scaled_index`: Checks if a parameter is within certain bounds and if a value at a scaled index in a structure is non-zero; if the check fails, it writes a word to a structure in a4 and returns a specific value, otherwise it calls another routine and returns a boolean result.
- `process_scaled_index`: Multiplies a word from a structure by six, uses the result to push a longword from a table onto the stack, calls another routine, and sets d0 based on the result.
- `clear_d0_and_branch`: Sets d0 to zero and branches to an earlier instruction.
- `delete_file_and_store_error_code`: Pushes the value at offset 8 of a5 onto the stack and calls a delete-file routine via pc-relative jsr.
- `frag_moveq_bra_2`: Short code fragment that loads 0 into d0, then jumps to another point in the code.
- `mask_word_and_call_library`: Masks a word from a structure at an offset in a2 and, if the result is non-zero, writes a word to an offset in a4 and calls a routine at a relative offset.
- `test_and_set_status`: Masks a word from an offset in a2 and, if the result is non-zero, writes a word to an offset in a4 and branches.
- `handle_io_error_and_write`: Calls a routine with three arguments, and if the result is negative, calls another routine and stores its return value into a global variable at a negative offset from a pointer.
- `move_long_and_branch`: Moves a 32-bit value from register d5 to d0 and then performs a short branch.
- `call_library_and_branch`: Calls a routine at a relative offset, clears register d0, and then performs a short branch.
- `call_routine_and_branch`: Calls a routine at a relative offset, clears register d0, and then performs a short branch.
- `execute_write_sequence`: Calls a function via a pointer to process a global variable and then executes two subsequent routine calls.
- `execute_indirect_functions`: Checks a global pointer and, if non-zero, executes the routine pointed to by that address, followed by another indirect function call.
- `process_table_entry`: Checks if an index is within the bounds of a table, and if the entry is valid and not marked, calls another routine and clears the entry; otherwise, it sets a global variable to 2 and returns -1.
- `call_library_vector_18`: Library stub: loads a library base from a global variable and calls the library function at offset minus 18 of that base, returning its result to the caller.
- `call_library_vector_6`: Library stub: loads a library base from a global variable and calls the library function at offset minus 6 of that base, returning its result to the caller.
- `call_library_vector_12`: Library stub: loads a library base from a global variable and calls the library function at offset minus 12 of that base, returning its result to the caller.
- `jump_to_close_handler`: Jumps to a routine located at an offset from a pointer stored in a global variable.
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
- `dispatch_indirect_call`: Performs an indirect jump to a function pointer retrieved from a table located at an offset from a value in a register.
- `call_read`: Wrapper that calls the dos library function Read and returns its result to the caller.
- `call_seek`: Wrapper that calls the dos library function Seek and returns its result to the caller.
- `call_seek_2`: Wrapper that calls the dos library function Seek and returns its result to the caller.
- `call_un_load_seg`: Wrapper that calls the dos library function UnLoadSeg and returns its result to the caller.
- `call_un_lock`: Wrapper that calls the dos library function UnLock and returns its result to the caller.
- `call_un_lock_2`: Wrapper that calls the dos library function UnLock and returns its result to the caller.
- `execute_indirect_function_2`: Loads a pointer from a structure located via an offset from a value in a register and jumps to the address stored at a fixed offset within that pointed-to structure.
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
- `execute_indirect_function_3`: Performs an indirect jump to a function address retrieved from a pointer located at an offset within a structure pointed to by a value in a register.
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

### TV Sports Basketball (1990)(Cinemaware)[a](Disk 1 of 2).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### TV Sports Basketball (1990)(Cinemaware)[a](Disk 2 of 2).adf:bootblock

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

- `frag_move_and_btst_beq_movea_jmp_rts`: Short code fragment that copies a fixed memory address to d1, then masks d1 with a fixed memory address, then tests bit 4 of d1, then branches if the last result was zero, then copies 16600 to a5, then jumps to the address in a5, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_initialization_routines`: Calls a routine that initializes memory blocks and clears a series of byte-sized memory locations, then calls two other routines using pointers stored in a structure.
- `shift_and_store_byte`: Loads a byte from an offset of a structure in a4, shifts it left by one bit, stores the result back to a different offset in the same structure, clears a 16-bit value at an offset of a5, and performs a short branch.
- `update_sprite_attribute_table`: Iterates through a range of memory defined by a counter and a limit, updating multiple attribute buffers including byte-sized and word-sized metadata and secondary attribute data based on an index.
- `initialize_memory_blocks`: Sets several global variables or memory locations to specific values and clears a series of byte-sized memory locations using a loop.
- `clear_memory_blocks`: Clears or zeros out a series of word-sized memory locations using a loop that runs 6 times.
- `update_memory_tables`: Copies word-sized values from a source table to a destination table, using an offset or a value from a global variable to determine the source address.
- `loop_and_write_bytes`: Calculates an address using a5 and a4, reads a byte, and enters a loop that writes bytes to an address calculated from a5 and a4, decrementing two counters in the stack frame until they reach specific limits.
- `initialize_string_buffer`: Allocates a memory buffer and initializes it with a specific header, then updates several global state pointers and flags.
- `move_register_value`: Moves the contents of register d0 into register d5.
- `process_callback_list`: Iterates through a list of function pointers and executes them, followed by a routine that passes a calculated size or pointer to another function.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `manage_state_machine_and_counters`: Updates a complex state machine by checking a status flag in a global structure, resetting multiple 16-bit and 32-bit values, and executing various function pointers based on conditional checks of counters and flags.
- `update_sprite_attributes`: Iterates through a table of object descriptors to modify specific attribute bytes, including color and flags, and calls a routine to update the display or position.
- `extract_byte_and_branch`: Loads a byte from an offset of 9 relative to a5 into d0 and branches to another routine.
- `branch_to_offset_five_hundred_and_ten`: Performs a short branch to an instruction at a relative offset of five hundred and ten.
- `branch_to_offset_1502`: Performs a short branch to an instruction located 1502 bytes ahead.
- `calculate_offset_from_value`: Compares a value in d0 against several constants and, if no match is found, subtracts 217 from that value and returns it; otherwise it returns 0.
- `unlock_address_register_5`: Unlocks address register 5 and returns immediately.
- `clear_global_byte`: Clears a zero byte into a global variable.
- `update_global_pointers`: Executes a function pointer and then copies values from a table or structure into several global variables.
- `call_subroutines`: Calls two subroutines via pointers, passing zero as an argument to the first one.
- `update_state_counters`: Updates several 16-bit counters and status values within a structure pointed to by a register through a series of nested conditional checks.
- `set_conditional_values`: Sets certain global bytes or words based on the value of a parameter and then executes a function pointer.
- `update_sprite_attributes_2`: Sets certain global words, then enters a loop that calls another routine and updates a global word with a modulo-reduced value.
- `call_with_table_value`: Executes a function pointer using a value retrieved from a table.
- `reset_and_configure_game_state`: Initializes a table with eight entries of the value nine, resets two 16-bit values to zero, and calls another routine with zero.
- `initialize_game_state_variables`: Tests a global word at offset -19426 from a4; if nonzero it calls a routine via a function pointer in a4 and clears that word.
- `frag_clr_move_jsr_addq_bra`: Short code fragment that clears the stack, then copies 41 to the stack, then calls execute_multiple_calls, then adds 4 to a7, then clears the stack, then calls modify_offset_and_branch, then adds 2 to a7, then jumps to another point in the code.
- `initialize_game_state_parameters`: Pushes zero and the constant 26 onto the stack and calls a modification routine, then pushes values 10, 7, and 1 and calls a table transformation routine.
- `fill_array_with_parameter`: Executes a function pointer and then loops to assign a parameter value and a constant to a table.
- `modify_offset_and_branch`: Moves a word from an offset of a5 to a negative offset of a4, tests a word at an offset of a5, and if it is zero, adds 30 to a word from an offset of a5, stores it at that offset, moves a word to a different offset of a5, and branches to another routine.
- `update_entity_attribute_loop`: Iterates through a range of an array to update a memory-mapped attribute or pointer, and if a certain condition is met, updates a secondary table and calls two function pointers with a new coordinate or state.
- `transform_table_data`: Loops through a table to multiply values by six and add thirty-one, or sets them to zero, based on a source table.
- `update_game_state_logic`: Processes a state machine based on an input value, performing conditional checks against a table and global variables to update various status flags, counters, and pointers.
- `copy_value_from_table`: Copies a 16-bit value from a table location, calculated using an index from a global word, to a destination at an offset from a pointer in a5, then calls another routine.
- `frag_cmpi_bne_jsr_moveq_bra`: Short code fragment that compares the memory at an offset from a4 with 17, then branches if the last result was not zero, then calls frag_link_move_ext_bra, then loads 8 into d0, then jumps to another point in the code.
- `handle_joystick_two_opponent_selection`: Tests a global word for zero and branches to another routine if set.
- `handle_joystick_one_team_selection`: Displays text referencing joystick 1 team selection by pushing string pointers and coordinates onto the stack and calling a text-drawing routine, then reads a byte from a global variable and compares it against a limit.
- `frag_moveq_bra_3`: Short code fragment that loads 8 into d0, then jumps to another point in the code.
- `process_game_state_selection_index`: Reads a word from a global variable at offset minus 17996 from a4, decrements it by 1, uses it as an index into a byte table to load a value into a global word, then calls a routine with arguments 24 and 1.
- `initialize_and_loop_clear`: Writes three words to specific offsets from a4, enters a loop that clears a word at offset 336 from an address calculated using a5 and a4, and repeats this eight times.
- `search_backward_for_free_slot`: Loops by subtracting 8 from a global counter in a4, computing an index divided by 8 and shifted left by 4 to address a table base from a4, checking whether the word at offset 14 of each entry is zero and the index is non-negative; exits the loop when either condition fails.
- `frag_cmpi_bge_move_bra`: Short code fragment that compares the memory at an offset from a4 with 38, then branches if the comparison was greater or equal, then copies 42 to the memory at an offset from a4, then copies the memory at an offset from a4 to the memory at an offset from a4, then jumps to another point in the code.
- `empty_c_function_6`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `perform_math_and_call_routines`: Calls three different routines using offsets from a4, performs arithmetic involving multiplication and subtraction on values from the stack, and stores a result in a stack offset before returning.
- `search_table_for_pattern`: Iterates through a table to find a specific pattern or value, returning a calculated index or pointer.
- `empty_c_function_7`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `read_byte_from_indexed_table`: Decrements a global counter in a4 by one, uses it as an index into a byte table at offset -31368 from a4, and stores the fetched byte into another global word; if the result is zero it returns 10, otherwise it branches to additional processing.
- `pop_ten_longs_from_stack`: Pops ten longwords sequentially from the stack pointed to by a0 into d0, discarding each previous value, then copies d0 to itself as the final instruction.
- `execute_until_zero`: Executes a function pointer repeatedly while certain global shorts are non-zero, then executes two more function pointers.
- `process_scaled_table_entries`: Performs several initial calls, then enters a loop that reads a byte from a table at offset -31368 of a4, performs multiple calculations involving multiplication by 34 and addition of various constants to determine indices, and calls a routine multiple times with these calculated values.
- `parse_string_delimiters`: Searches through a buffer for a specific character and replaces a delimiter character with a null terminator.
- `frag_link_move_ext_bra`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a4 to d0, then sign-extends d0, then jumps to another point in the code.
- `compare_bounds_and_adjust_limits`: Calls a routine through a function pointer in a4 to get a value, compares it against a byte at offset -19258 from a4; if the first value exceeds the second, it negates a global word at offset -20052, subtracts 3 and stores it as a new lower bound, then adds 2 and stores it as a new upper bound.
- `frag_move_subq_muls_bra`: Short code fragment that copies the memory at an offset from a4 to d0, then subtracts 3 from d0, then multiplies d0 by 180 (signed), then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_cmp_bcc_asl_move_jmp`: Short code fragment that compares d0 with 4, then branches if the carry flag is clear, then shifts d0 left by 1, then copies a location in the code to d0, then jumps to another point in the code.
- `frag_bsr_unlk_rts`: Short code fragment that calls another routine, then removes the stack frame held in a5, then returns.
- `draw_sprite_entries_in_loop_2`: Transforms table data with parameters 18, 17, and 23, then modifies an offset by 36.
- `draw_sprite_entries_in_loop`: Stores 9 into a local word at offset -6 of a5, then computes an index from the counter at offset -2 by adding 2, sign-extending, and shifting left by 2 to index into a table at offset -25348 from a4.
- `loop_draw_four_sprite_entries`: Stores 9 into a local word at offset -6 of a5, then enters a loop controlled by the counter at offset -2 of a5.
- `copy_player_sprite_attributes`: Uses nested loops to copy sprite attribute data from a source table to a destination buffer, specifically transferring 14 bytes of data in one loop and 18 bytes in another.
- `search_table_entry`: Checks if a value provided in a register exists within a table structure located via a pointer in a global variable, using a loop that increments by 4 and returns a signed value based on the match found.
- `modify_offset_value`: Links a5 with an offset of -4, clears a word at offset -6 of a5, moves 21 to offset -4 of a5, compares a word at offset -11704 of a4 to 3, and if the value is less than or equal to 3 moves the value from offset -11704 of a4 to offset -2 of a5 before branching to another location; otherwise it branches to another location.
- `modify_and_branch_data`: Copies a word from a location offset by a negative value from a pointer in a4 to a location offset by negative 2 from a pointer in a5, subtracts 32 from a word in d0, and then branches to another routine.
- `unstack_a5`: Returns immediately after unlocking register a5.
- `load_word_and_branch_2`: Compares d0 to 9, and if it is less than 9, shifts d0 left by 1 and jumps to a location determined by a table lookup using the modified d0.
- `load_word_and_branch`: Loads a word from an offset of negative four from a pointer in a5 into d0 and then branches to another location.
- `decrement_counter_and_store_offset`: Checks if a global word at offset -19128 from a4 is greater than 3; if so, subtracts 4 from it, then tests whether another global word at offset -18000 from a4 lies between 16 and 19 inclusive, storing that value minus 10 into a local stack slot.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `frag_cmpi_bne_addq_bcs_subi_bra`: Short code fragment that compares the memory at an offset from a5 with 1, then branches if the last result was not zero, then adds 8 to the memory at an offset from a4, then compares the memory at an offset from a4 with 24, then branches if the carry flag is set, then subtracts 24 from the memory at an offset from a4, then jumps to another point in the code.
- `xor_table_entry_with_counter`: Reads a local stack value, shifts it left by 1, uses it as an index into a word table at offset -30256 from a4, XORs the fetched word with a global counter at offset -19128, writes the result back to that counter, then adds 4 and branches onward.
- `process_state_machine_and_update_pointers`: Checks a flag in a global structure to conditionally execute a sequence of routines and reset specific word values.
- `extract_bitfield`: Calculates a 32-bit value by extracting a bit index and a word index from a 16-bit input value using division and modulo operations.
- `update_buffer_offset`: Updates a global variable or pointer offset based on a calculated value and checks it against certain bounds.
- `update_index_and_clamp_value`: Updates a global index by scanning a table for duplicate adjacent values, then clamps a secondary global value within a fixed range.
- `update_global_values`: Copies several dwords or words from a source table or pointer-based memory to a set of global variables and clears two or certain global variables to zero or one.
- `call_with_calculated_offset`: Adds a parameter to a value from a global variable, uses the low word of that sum as an index into a table to read a byte, multiplies it by four, adds the high word of the parameter, and calls the function pointer obtained from another global variable with the parameter and that computed value, then returns.
- `update_pointer_and_state`: Updates a pointer or a global word with a value from another memory location and conditionally sets certain global words based on a parameter.
- `clear_memory_and_assign`: Clears a range of 28 bytes in a memory block, sets a global word to 0, calls two routines, and stores the return value of the second call into a global word.
- `execute_multiple_calls`: Executes a sequence of function calls, some of which pass a value retrieved from a global table or pointer-based memory.
- `set_constant_recursively`: Calls a routine to write a constant value to a memory location, then calls another routine with two arguments, and finally calls itself recursively if a word at a specific offset in a structure is non-zero.
- `conditional_function_execution`: Calls a function, then checks if two global shorts are non-zero before calling another function that writes a constant to a memory location and passing a value from a global variable.
- `execute_set_constant`: Executes a function call, then calls another function to write a constant value to a global memory location, followed by a final function call.
- `empty_c_function_4`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `update_table_with_parameter`: Calls another routine with the constant 21, performs several word-sized copies between a table and a global variable, and calls the same routine again with 21.
- `draw_scoreboard_entries_conditionally`: Clears two parameter words if they equal 64, calls a routine through a function pointer in a4 with coordinates and a color constant, then compares a parameter word against a global value; depending on the result it calls another routine or proceeds to draw text using computed positions from a table at offset -19106 from a4.
- `frag_move_jsr_addq_moveq_bra`: Short code fragment that copies 8 to the stack, then calls another routine, then adds 2 to a7, then loads 0 into d0, then copies the memory at an offset from a4 to d0, then jumps to another point in the code.
- `display_versus_text_string`: Pushes arguments including a pointer to the string 'WEST  VS  EAST', a global value, a word from the stack frame, color constant 116, and mode 1 onto the stack, then calls a drawing routine through a function pointer at offset -3250 from a4.
- `draw_two_scoreboard_numbers`: Computes positions by multiplying words at offsets 8 and 10 of the stack frame by 34 and adding a table base from a4, calls a routine to fetch a digit, converts it via subtracting from 13, multiplying by 6, and adding 71, then draws two numbers at computed screen positions using drawing routines through function pointers in a4.
- `draw_scoreboard_pair_variant`: Identical logic to the previous routine: multiplies stack-frame words at offsets 8 and 10 by 34, adds a table base from a4 for positions, fetches and converts a digit value, then draws two numbers at those positions via drawing calls through function pointers in a4.
- `frag_tst_beq_subq_bra`: Short code fragment that tests d0, then branches if the last result was zero, then subtracts 1 from d0, then branches if the last result was zero, then subtracts 7 from d0, then branches if the last result was zero, then jumps to another point in the code.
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
- `frag_clr_bra_2`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `update_ball_position`: Updates ball position coordinates by processing movement values and storing results in local variables.
- `initialize_grid_data`: Initializes grid data by clearing memory locations in a table, then conditionally sets specific values based on input parameters and loop iterations.
- `frag_tst_beq_move_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then copies 4 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_clr_move_bra_2`: Short code fragment that clears the memory at an offset from a5, then copies 7 to the memory at an offset from a4, then copies the memory at an offset from a5 to the memory at an offset from a5, then jumps to another point in the code.
- `update_grid_entry`: Writes the value 249 to a memory location in a table, then increments a counter until it reaches 8.
- `update_buffer_from_table`: Clears a local buffer, then iterates through a range, reading values from a table and incrementing a byte in a buffer based on certain comparison logic.
- `compare_team_win_counts_2`: Compares the win counts of two teams indexed by global variables at offsets -17782 and -17780 from a4, using a lookup table at offset -19167.
- `frag_move_pea_jsr_addq_bra`: Short code fragment that copies the memory at an offset from a4 to the memory at an offset from a5 (2 times in a row), then pushes the address of a location in the code onto the stack, then copies the memory at an offset from a4 to the stack, then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `compare_team_win_counts`: Loads two team indices from global variables into local stack slots at offsets -2 and -4 of the frame pointer.
- `display_series_result_message`: Stores two team indices from a global variable into local stack slots, then looks up the first team's win count from a byte table indexed by team number and compares it to half the series length; if wins exceed half, prints one text string and increments a counter, otherwise prints another.
- `display_series_lead_message`: Prints a team name string, the text "LEADS SERIES", and the opposing team name string using a text-output routine via a library call table.
- `update_structure_via_indirect_calls`: Calls several routines using a pointer from a4 to fetch a value, then conditionally performs a sequence of calls to write data to specific offsets within a structure.
- `branch_to_offset_2`: Performs a short branch to an instruction at a relative offset of 26.
- `fetch_and_store_values`: Calls three different routines to fetch values using a pointer from a5 and a constant, stores the result in a location at offset negative 14 of a5, and sets a byte at offset negative 74 of a4 to 1 if certain conditions are met.
- `perform_conditional_memory_operations`: Calls a function with four parameters and, if the result is non-zero, performs three additional function calls with varying arguments before returning the result.
- `copy_buffer_with_offset`: Copies dwords from a pointer-based table, calls another routine, and conditionally writes incremented bytes to a calculated memory offset.
- `accumulate_table_values`: Calls two routines, then enters a nested loop that iterates 20 times and 14 times respectively to add values from two different source tables into a destination table at calculated offsets.
- `update_table_with_max_value`: Iterates through a loop to compare values in a table and updates a global table with a new value if it is larger.
- `parse_string_delimiters_2`: Copies several values from a structure into local variables, calls a routine to parse a buffer, and if the result is non-zero, calls a routine to perform a memory operation and then calls two other routines.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `find_marker_and_call`: Iterates through a table until a specific byte value is found, then calls another routine multiple times using the discovered offset or an incremented offset.
- `populate_buffer_from_table`: If a parameter's upper word is 6, it loops through a table to copy bytes into a destination buffer at an offset determined by a parameter; otherwise, if the upper word is 7 or 0, it calls another routine and then loops through a table to update a local counter based on comparisons.
- `swap_array_elements`: Searches a table for a matching value and swaps two adjacent elements in that table if a certain condition is met, repeating this process in a loop.
- `map_buffer_indices`: Determines an initial offset based on a parameter, then enters a loop that iterates through a buffer and, if a byte is non-zero, copies two bytes from a source table to a destination table at calculated offsets.
- `empty_c_function_5`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `empty_c_function_8`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `initialize_and_reorder_pixel_buffer`: Clears a secondary buffer by iterating through a 29 by 29 grid of 16-bit values.
- `compare_and_recurse_table`: Iterates through a table in a loop and calls another routine if certain adjacent or nearby values in the table match.
- `compare_and_swap_indices`: Reads two word values from a table using indices derived from a parameter, compares values in a second table at those indices, and calls another routine or returns a modified parameter based on the comparison.
- `calculate_index_offsets_and_reorder_table`: Clears a counter array of 29 elements in a structure, then iterates through a range of indices to compare calculated differences between values in a table and increments counters based on those comparisons.
- `swap_table_values`: Reads two word-sized values from a table at offsets 116 and 174 and writes them back to a different index in the same table, effectively swapping or overwriting values.
- `update_table_with_sum`: Calculates the sum of two short values from a table and passes this sum, along with a pointer and a constant, to a series of called subroutines.
- `process_pixel_value_differences`: Clears a memory buffer and then iterates through a table of byte values, comparing adjacent bytes and updating or decrementing values in a separate memory area based on the comparison results and a call to another routine.
- `find_matching_differences`: Iterates through a table and compares two values, storing an index and a difference into a destination table if a match is found.
- `transfer_data_block`: Copies a block of data from a source address to a destination address using a loop that decrements a counter and increments the pointers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `branch_and_set_bit`: Calls another routine, then conditionally sets bit 4ef9 of the byte at the address in d0 using a6.
- `call_subroutine_at_offset_1f0`: Calls a subroutine located at offset 1f0.

### TV Sports Basketball (1990)(Cinemaware)[a](Disk 2 of 2).adf:Fluff.BOLT (raw code file, load address unknown)

- `clear_indexed_entry_field`: Computes an address by adding the sign-extended word in d0 multiplied by 22 to a base offset of 62 from a6, then clears the byte at that address minus 32757.
- `clear_memory_and_reset_hardware`: Loops d0 times writing a zero word through a0 and incrementing a0 each iteration.
