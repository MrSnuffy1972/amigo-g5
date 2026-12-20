# Game 2214 (tv sports basketball (1990)(cinemaware)[cr pna][a3]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02214). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1828624 top-level bytes in 60 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 33 of 33 units identical (bytes and relocations), 10 raw-word lines |
| Functions named and described | pass, 1045 of 1045 named (0 author symbols), 1045 of 1045 described (303 by rule, 652 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 4620 of 4620 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 412683 bytes, 6 functions |
| Independent decoder cross-check (Ghidra against capstone) | 23280 of 23280 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 627183 |
| code | 78338 |
| data | 765607 |
| padding | 12920 |
| unused | 344576 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| More | 19 | 2321 | 79 |
| Type | 2 | 434 | 12 |
| Assign | 2 | 456 | 9 |
| EndCLI | 2 | 208 | 3 |
| Dir | 2 | 982 | 33 |
| Echo | 2 | 241 | 10 |
| Lab | 1 | 2 | 1 |
| Execute | 2 | 495 | 11 |
| Copy | 2 | 2383 | 88 |
| Makedir | 2 | 211 | 4 |
| CD | 2 | 494 | 12 |
| EndIf | 1 | 2 | 1 |
| If | 2 | 480 | 17 |
| IconX | 12 | 806 | 37 |
| Disk-Validator | 1 | 10 | 2 |
| paranoimia | 2 | 83 | 3 |
| TV Sports Basketball (1990)(Cinemaware)[cr PNA][a3](Disk 1 of 2).adf:bb | 3 | 8490 | 446 |
| TV Sports Basketball (1990)(Cinemaware)[cr PNA][a3](Disk 1 of 2).adf:bootblock | 1 | 11 | 1 |
| TV Sports Basketball (1990)(Cinemaware)[cr PNA][a3](Disk 2 of 2).adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 120 | 120 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 220 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 492 | 11 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3565 | 110 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1076 | 16 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| paranoimia#unpacked | 1 | 220 | 4 |
| TV Sports Basketball (1990)(Cinemaware)[cr PNA][a3](Disk 1 of 2).adf:pgame.BOLT (raw code file, load address unknown) | 1 | 0 | 0 |
| TV Sports Basketball (1990)(Cinemaware)[cr PNA][a3](Disk 2 of 2).adf:Fluff.BOLT (raw code file, load address unknown) | 1 | 95 | 2 |
| TV Sports Basketball (1990)(Cinemaware)[cr PNA][a3](Disk 2 of 2).adf:pgame.BOLT (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- extended reference run ignored: it does not re-execute 49 of the 4590 PCs the canonical run logged (4544 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- 1 first-execution byte records contradict the logged opcode word (first an address): bad captures, the opcode word is used
- runtime segment an address: 48 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 205 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 193 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 533 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 668 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 13 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 4 first-run image unit(s) in 1 version group(s); 100 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- tv sports basketball (1990)(cinemaware)[cr pna][a3](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][a3](Disk 1 of 2).adf:S/paranoimia: crunched executable unpacked with ancient scan (ByteKiller 1.3 (xfd), 6920 -> 12322 bytes), 5 of 5 windows confirmed in reference RAM, loaded at an address: recovered as u29
- tv sports basketball (1990)(cinemaware)[cr pna][a3](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][a3](Disk 1 of 2).adf:pgame.BOLT: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- tv sports basketball (1990)(cinemaware)[cr pna][a3](disk 2 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][a3](Disk 2 of 2).adf:Fluff.BOLT: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- tv sports basketball (1990)(cinemaware)[cr pna][a3](disk 2 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][a3](Disk 2 of 2).adf:pgame.BOLT: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate
- tv sports basketball (1990)(cinemaware)[cr pna][a3](disk 2 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][a3](Disk 2 of 2).adf: blocks 940-940 (bytes 481280-481792) outside the filesystem hold data, not code (opcode density 0.020, entropy 7.17)
- 3 never-loaded region(s), 400361 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 1 packed track region(s), 1536 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `execute_function_pointer_2` (More): Calls a routine with a global variable, calls another routine with no arguments, and then invokes a function pointer stored in an address register. Kind: indirect function call/control flow obfuscation. Pass path: the branch taken by the dereferenced pointer unaff_A3.

## Functions


### More

- `initialize_resource_loader`: Initializes a global data structure by calling routines to restore patch states and load file metadata.
- `restore_patch_state`: Retrieves a pointer from a global structure and saves a parameter into a slot within a structure pointed to by that pointer.
- `load_and_initialize_file_data`: Parses a file header to populate a structure with metadata and then loads associated data into memory.
- `iterate_table_with_function`: Iterates through a table of four values, passing a pointer from a structure and each value from the table to another routine.
- `validate_input_buffer`: Calls another routine twice with arguments derived from an input pointer and then scans a range of bytes to check if they fall within certain allowed ranges.
- `process_entity_state_logic`: Evaluates an entity's state byte against specific constant values to determine branching logic.
- `process_entity_logic`: Checks if a counter at offset 60 of a structure is positive, and if so, calls two functions: one to dispatch by flag and another to update entity state and increment a counter.
- `execute_function_pointer_2`: Calls a routine with a global variable, calls another routine with no arguments, and then invokes a function pointer stored in an address register.
- `initialize_entity_state`: Initializes fields in a structure and invokes another routine with values or pointers from that structure, conditionally calling further routines or looping based on certain structure fields.
- `update_entity_and_increment_counter`: Calls another routine twice with arguments derived from the input pointer, stores the second result into a field of the pointed-to structure, and if a flag field is zero it increments a short located at an offset from a pointer stored in the structure.
- `parse_buffer_content`: Uses another routine to check a buffer, updates a size field, and scans for a newline or form-feed character while potentially modifying a flag or string content.
- `process_entity_list`: Determines a loop limit based on fields in a passed structure and iterates to call another routine using a pointer to a table and a global variable.
- `handle_search_loop`: Uses a flag in an argument block to select a global variable and repeatedly calls another routine, updating a counter and looping while a search result is zero.
- `initialize_handler`: Runs a sequence of calls to another routine using arguments from a parameter block and a global variable, returning the result of one of those calls.
- `check_flag_and_call`: Calls another routine with two arguments, then checks a short value at an offset from a pointer and conditionally calls another routine with one argument.
- `draw_scroll_window_bounds`: The routine calls a drawing routine using a pointer and a certain value, then calls another routine using a value or offset from a pointer-based structure.
- `draw_text_window_range`: The routine calls a drawing routine with a fixed or zeroed argument, then calls another routine with a decremented value derived from a pointer-based structure.
- `draw_text_line`: Uses a handler pointer to call drawing primitives while iterating over a text buffer, tracking line count and stopping if a certain character or flag is encountered.
- `dispatch_recursive_pointer`: The routine calls another routine with a single argument, then calls another routine using a pointer from a structure and a global variable.
- `set_flag_and_forward`: Checks a field in a passed structure, optionally sets a flag in a remote structure, and calls another routine using a global variable.
- `dispatch_by_flag`: Selects two pointers based on a flag in a parameter block and calls another routine using either a global variable or a table entry.
- `dispatch_handler_by_flag`: Reads a flag from a parameter block and calls another routine with either three references to a global variable or a value from a table entry.
- `clamp_negative_result`: The routine calls another routine twice with the same first argument and different third arguments, then clamps a negative return value to zero before returning it.
- `consume_from_buffer`: Checks a size field in a structure and, if a certain condition or partial way is met, updates several offset or remaining size fields and calls another routine with a pointer derived from the structure.
- `recursively_process_buffer_segments`: The routine recursively calls another routine using a pointer and a size derived from a structure field, potentially updating that field with a positive return value.
- `update_scroll_window`: Calculates a target position based on provided offsets and compares it against a window's current bounds.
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
- `call_helper_return_register`: Saves register d2 on the stack, shifts d1 into d2 and d0 into d1, calls the helper routine, copies d1 into d0 as the return value, then restores d2 and returns.
- `negate_result_on_flag`: Calls a helper for a value and negates that value when the flag the helper leaves in an address register is nonzero.
- `call_and_negate_on_flag`: Calls a helper, then returns its first result, or the negation of that result when the second result left in an address register is nonzero.
- `invoke_table_entry`: The library code invokes a function pointer retrieved from an offset within a global variable.
- `store_byte_to_pointer`: Stores a byte from a register into the memory location pointed to by a register.
- `call_library_vector_276`: Library stub: loads a library base from a global variable and calls the library function at offset minus 276 of that base, returning its result to the caller.
- `allocate_message_entry`: The routine attempts to allocate a message buffer, and if successful, populates several fields of that buffer with parameters and a value from another routine before dispatching it.
- `delete_port`: The routine removes the port from a global list if a specific field is non-zero, sets status fields to indicate deletion, frees the associated signal bit, and releases the memory block.
- `compare_strings_with_wrap`: Compares two null-terminated strings byte by byte, skipping the check if the first string contains a newline character.
- `setup_pointer_chain`: Stores the address of its pointer argument into the memory location pointed to by the argument, adds four to that stored value, clears the next word in the pointed-to block, and stores the original pointer value into the following word.

### Type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `transfer_and_branch`: Moves a long value from one register to another and performs a relative branch.
- `initialize_ball_behavior`: Initializes ball-related data structures and sets up pointers for game object behavior, including clearing counters and configuring jump table entries based on object states.
- `branch_forward_2`: Unconditionally branches to another location without performing any other operations.
- `set_global_flag`: Sets a 32-bit global variable to -1, stores that value at an offset in a structure, then branches to another location in the code.
- `update_structure_offset_2`: Sets a 32-bit field in a structure to -1, stores -1 at an offset in another structure, then branches to another location in the code.
- `process_input_buffer`: Calculates an index from two 32-bit values in a structure, reads a byte from a buffer using that index, calls a routine with specific parameters, then branches to another location.
- `process_input_buffer_2`: Calculates an index from two 32-bit values in a structure, reads a byte from a buffer using that index, compares the value against specific constants, and branches based on the comparison results.
- `update_and_execute`: Increments a counter in memory, reads byte values from a table using shifted indices, compares them with another value, and updates multiple global variables based on the comparison results.
- `loop_continuation_2`: Sets up a loop that continues until certain conditions are met, calls library functions with parameters, updates memory locations, and branches to different code paths based on comparisons.
- `loop_continuation`: Contains only a branch instruction that loops back to another location in the code, effectively creating an infinite loop or continuation point.
- `execute_indirect_call_3`: Loads a specific value into a register, sets up an address pointer, makes a function call through a register, then jumps to another address through a register.

### Assign

- `find_max_and_prepare_buffer_2`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `transfer_register_and_branch_3`: Moves a longword from one data register to another and then performs a short relative branch to another location.
- `initialize_assignment`: Sets up assignment state variables including counters and flags based on input conditions and table lookups, managing data through conditional branches and memory operations.
- `update_assign_state`: Updates assignment state variables based on input conditions and table lookups, managing counters and flags through conditional branches and hardware operations.
- `update_assign_state_2`: Updates assignment state by copying data between array elements, performing hardware register operations, and managing flags based on conditional checks.
- `update_input_state`: Updates input state by copying data between array elements, performing hardware register operations, and managing flags based on conditional checks.
- `update_sprite_data`: Copies sprite position and state data between arrays, clears certain flags, and performs multiple hardware register operations with different parameters based on conditional checks.
- `allocate_and_initialize_entry`: Calls a routine via function code 20 with parameters from the structure in a1 (offsets 32, 4, 20) and stores the result at offset 8.
- `indirect_jump_stub_10`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.

### EndCLI

- `find_max_and_prepare_buffer_3`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `transfer_register_and_branch_4`: Copies the contents of one data register to another and then performs a short relative branch to another location.
- `update_game_state`: Sets specific bits in a hardware register, updates array indices, calls multiple functions with different parameters, and performs conditional operations based on array element values.

### Dir

- `populate_resource_metadata_table_2`: Iterates through a linked list to determine a maximum value and then populates a table with incremental data.
- `transfer_register_and_branch_5`: Moves the contents of one data register into another and performs a short unconditional branch to another location.
- `allocate_and_store_entity_handles`: Clears the long at offset 12 of the structure in a1, computes an index from d2 by adding one, shifting left two bits, and subtracting one, then stores it at offset 16.
- `frag_addq_move_cmp_bge_moveq_jmp`: Short code fragment that adds 1 to the memory at an offset from a1, then copies the memory at an offset from a1 to d1, then compares d1 with the memory at an offset from a1, then branches if the comparison was greater or equal, then loads 255 into d1, then jumps to the address in a6.
- `initialize_and_spawn_entity`: Writes two bytes from the structure in a1 into chip memory at indexed positions, calls an allocator via function pointer at offset 216 of a2 to get a value stored at offset 8, then branches based on whether that value equals 10 or minus one.
- `allocate_entry_and_check_existence`: Copies values from offsets 0 and 4 of the structure in a1 into offsets 40 and 44 respectively.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bne_moveq_jmp`: Short code fragment that branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `frag_move_lsl_moveq_cmp_ble_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then loads 0 into d2, then copies an indexed entry from a0 to d2, then copies d2 to the memory at an offset from a1, then loads 1 into d1, then copies d1 to the memory at an offset from a1, then compares d1 with the memory at an offset from a1, then branches if the comparison was less or equal, then jumps to another point in the code.
- `frag_moveq_jmp`: Short code fragment that loads 255 into d1, then jumps to the address in a6.
- `scan_buffer_for_special_characters`: Computes an index by shifting the long at a1 left by 2 and adding the value at offset 8 of a1, then reads a byte from the buffer in a0 at that computed position.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_moveq_jmp_2`: Short code fragment that loads 0 into d1, then jumps to the address in a6.
- `iterate_table_entries_calling_handler`: Reads a byte from a table in a0 indexed by d1 scaled by 4, stores it at offset 4 of the structure in a1, then enters a loop starting with counter 1 stored at offset 8.
- `frag_moveq_move_bra`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_moveq_move_bra_3`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_move_lea_lsr_moveq_movea_jsr_bra`: Short code fragment that copies the memory at an offset from a1 to d2, then loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then loads 28 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `dispatch_command_by_character_code`: Reads a long value from offset 12 of the structure in a1 and compares it against three constants: 65, 68, and 73 (ASCII characters A, D, I).
- `frag_moveq_add_bra_2`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `indirect_jump_stub_11`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.
- `update_ball_counters`: Updates multiple counters and status fields within a structure based on conditions derived from global variables and structure offsets.
- `process_structure_data_4`: Tests a long value at offset 332 of the structure in a1, and if it is zero, branches to address 5928.
- `check_and_clear_counter`: Tests a 32-bit value at offset 224 of the structure in a1, branches to another routine if zero, clears that value and then branches to yet another routine.
- `update_and_check_counter`: Updates a counter in a structure based on global variable conditions, then performs conditional operations including clearing another counter and branching based on the updated value.
- `execute_indirect_calls_2`: Performs several indirect calls via a5 using values derived from a structure in a1 and a table in a0, and modifies a byte in a table based on a comparison.
- `update_ball_position`: Updates ball position and related state variables based on game logic conditions, then performs conditional jumps to other routines.
- `check_and_update_counter_2`: Tests multiple conditions in global variables and updates a counter in a structure, then calls a function with calculated parameters before branching to another routine.
- `load_and_calculate`: Loads a value from a memory location, adds it to another value, stores the result in a register, calculates an address using a table offset, and calls a function through a pointer.
- `handle_sprite_animation`: Calls a function to retrieve animation data, decrements a counter, and then calls another function with calculated parameters while performing conditional jumps based on the counter value.
- `parse_path_entry_and_allocate_child`: Stores a value into a table indexed by a doubled register, then calls function code 72 with argument -1 to query or allocate an entry.
- `scan_buffer_for_delimiters`: Checks a count at offset 56 of the structure in a1; if nonzero it stores that count plus 1 into a table in a0 indexed by offset 4.
- `validate_entry_and_allocate_child`: Calls a routine via function code 72 to allocate or query an entry, stores zero at offset 0 of table a0 indexed by offset 4 of a1.

### Echo

- `populate_resource_metadata_table_3`: Iterates through a linked list to determine a maximum value and then populates a table with incrementing data.
- `transfer_register_and_branch_6`: Moves a longword from one data register to another and performs a short relative branch to another location.
- `update_ball_assignment_2`: Updates assignment state variables based on input conditions and table lookups, managing counters and flags through conditional branches and.
- `update_ball_assignment`: Updates assignment state variables based on input conditions and table lookups, managing counters and flags through conditional branches and arithmetic operations.
- `copy_ball_data`: Reads a longword from a global variable at offset 150 of a structure and stores it to another global variable at offset 148 of the same structure.
- `update_state_and_process`: Initializes a global variable at offset 840 of a structure through a register, performs conditional operations on values at offsets 852 and 856 of the same structure, and updates another global variable at offset 852 with a calculated result.
- `copy_data_word`: Reads a 32-bit value from a global variable at offset 150 of the structure in a1, then stores that value to another global variable at offset 14c of the same structure.
- `load_and_process_data`: Copies data between offsets in a structure, performs comparisons and shifts, loads a byte from a table using calculated address, and calls functions with specific parameters based on the loaded value.
- `check_and_call`: Loads a value from memory, shifts it left by two bits, checks if another value at an offset is non-zero, and branches to a specific address if the condition is met before calling a function.
- `initialize_and_call`: Checks a global variable at offset 584 of a2, and if non-zero, executes three function calls through a5.

### Lab

- `tiny_eor_rts`: Small routine of 2 instructions that exclusive-ors d0 into d0, then returns.

### Execute

- `populate_resource_metadata_table_4`: Iterates through a linked list to determine a maximum value and then populates a table with incrementing data.
- `transfer_and_branch_2`: Moves a longword from one data register to another and then performs a short unconditional branch to another location.
- `initialize_directory_records`: Calls a copy routine with command code 816 to load directory records into two buffers, stores the returned sizes at offsets 628 and 656 of the structure in a2, clears several fields, sets four dimension constants (60, 62, 36, 46), copies values from a1 into the structure, zeroes one byte indexed by a count, then calls the copy routine again with command code 816 and count 20 to load another record.
- `load_directory_records`: Calls a copy routine repeatedly with various command codes (816, 820, 828, 832, 836) to load directory records into buffers pointed to by fields of the structure in a2.
- `copy_directory_record_bytes`: Computes a record count by dividing a pointer at offset 1504 of the structure in a4 by four, stores it at offset 784 of the structure in a1, then calls a routine with function code 816.
- `refresh_directory_state_fields_3`: Reads two directory records via offsets 832 and 816 of a global structure, stores the first result into a field at offset 804 and initializes a counter at offset 808 to 16.
- `refresh_directory_state_fields_2`: Compares two directory entries by reading bytes at offsets 0 and 12 of an indexed record, toggles a flag byte (XOR with 1) into another entry's offset-12 field when the first byte is at least 13, then performs a sequence of file-system operations via a dispatch function pointer using operation codes 816 and 820 to open, read, and query directory entries.
- `frag_move_cmp_bne_lea_jsr_bra`: Short code fragment that copies the memory at an offset from a2 to d1, then compares d1 with the memory at an offset from a2, then branches if the last result was not zero, then copies 816 to d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `refresh_directory_state_fields`: Calls a routine via function code 816 against an address at offset 2444 of a4, then checks whether the value at offset 616 of the global structure in a2 equals -1.
- `copy_directory_entries_with_validation`: Calls several routines via function code 816 to read directory information, stores a result at offset 792 of the structure in a1.
- `frag_move_movea_jsr_jmp`: Short code fragment that copies the memory at an offset from a2 to d1, then copies 816 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then copies the memory at an offset from a2 to d1, then copies 816 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.

### Copy

- `find_max_and_prepare_buffer_4`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `transfer_register_and_branch_7`: Copies a longword from one data register to another and then performs a short relative branch.
- `initialize_graphics_data_2`: Initializes graphics-related data by setting up pointers and clearing counters, then processes character data from a table using a loop that updates multiple global variables based on table lookups.
- `load_character_data`: Reads 32-bit values from a global structure, uses them as offsets to load bytes from memory, and stores the loaded bytes into another global structure.
- `load_and_process_data_2`: Reads a 32-bit value from a global structure at offset 150, stores it to another global variable, then performs a series of data operations using values from global arrays and variables.
- `initialize_graphics_data_3`: Reads a 32-bit value from a global structure at offset 150, stores it to another global variable, then performs a series of operations involving table lookups and conditional jumps based on byte values from a data buffer.
- `process_character_data`: Reads a 32-bit value from a global structure at offset 150, compares it against specific constants, and branches to different handlers based on the comparison results.
- `validate_character_data`: Increments a counter in memory, compares values from global structures, loads bytes from memory using calculated offsets, and branches based on comparison results.
- `check_data_condition`: Tests a long value at a specific memory address and branches to a different location if the test fails, otherwise clears a register and jumps to another routine.
- `update_character_data`: Loads a byte from a calculated memory address into a global variable, then compares it with several constant values and branches based on the result.
- `branch_to_offset_3`: Unconditionally branches to an address calculated as 524 plus a constant value loaded from memory, then returns.
- `load_and_compare_byte`: Loads a byte from a calculated memory address into a global variable, then compares it with another value from memory and branches if they differ.
- `check_character_codes`: Loads a byte from a calculated memory address into a global variable, then compares it with several constant values and branches based on the comparison results.
- `increment_and_branch`: Loads a constant value into a register, adds it to a value from memory, and then branches unconditionally to another address.
- `jump_to_init`: Unconditionally branches to address 82 which is located in the middle of another routine, effectively transferring control to that location.
- `clear_and_store`: Clears a global variable and sets a specific byte in a structure to negative one, then branches to another location.
- `compare_and_copy`: Loads a value from memory, increments a counter, compares the loaded value with data at a calculated offset, and copies data if the values match before jumping to an indirect address.
- `increment_and_copy`: Increments a counter in a global variable, calculates an offset using two other global values, copies a word from a1 to a0 at that calculated address, and then jumps to an indirect address.
- `validate_and_set`: Loads a value from memory, compares it with another value, branches to a specific location if the condition is met, sets a global variable to negative one, and then branches unconditionally.
- `increment_and_load`: Increments a counter in a global variable, calculates an offset using another global value, loads a byte from a0 at that offset into a register, and stores the result in another global variable before jumping to an indirect address.
- `compare_and_execute`: Compares a global variable with a constant value, and if they match, executes two function calls through a5.
- `copy_and_execute`: Copies data from a global structure to a buffer, initializes a counter, adjusts a stack pointer, calls a function, and then branches to another location.
- `set_negative_one`: Sets a global variable to negative one, loads a word from a1 into a register, and then jumps to an indirect address.
- `execute_and_load`: Executes two function calls through a5 with different parameters, loads a word from a1 into a register, and then jumps to an indirect address.
- `process_and_branch`: Loads a word from a1 into a register, executes a function call through a5 with specific parameters, stores the loaded value back to a1, compares a global variable with a constant, and if they match, sets another global variable before executing another function call and jumping to an indirect address.
- `branch_on_value`: Loads a value from memory, compares it with several constants, branches to different locations based on the comparison results, and then jumps to an indirect address.
- `initialize_and_copy`: Initializes a global variable to zero, then performs a series of conditional checks on a value from memory.
- `calculate_and_copy`: Loads a value from a global structure, shifts it left by two bits, adds another value to it, uses the result as an offset to store a byte, copies data from a global structure to a buffer, initializes a counter, adjusts a stack pointer, calls a function, and then branches to another location.
- `initialize_and_call_2`: Loads values from global variables, calculates an address using a table offset, calls a function through a pointer, and then branches unconditionally to another location.
- `skip_and_branch`: Skips the next instruction and then branches unconditionally to address 3e4 in the code segment.
- `copy_and_loop`: Copies bytes between memory locations using calculated offsets, stores the copied value in a location, copies another byte from a specific offset, stores it at a different location, and continues looping until the stored value is zero.
- `forward_and_jump`: Stores a value in memory at a calculated offset, tests the value, branches if it's not zero, copies another value to the first, and jumps to an address in a register.
- `branch_forward`: Branches unconditionally to another address without performing any other operations.
- `load_and_loop`: Loads bytes from memory locations using calculated offsets, stores them in a register, and continues looping while the loaded byte is not zero.
- `initialize_and_loop`: Clears several global variables, loads a byte from memory, stores it in a global variable, initializes loop counters, and then performs a loop that writes zero bytes to memory locations before calling functions and jumping to an indirect address.
- `execute_and_invert`: Executes three function calls through a5 with different parameters, loads a global variable into a register, inverts its value, and then jumps to an indirect address.
- `copy_data_elements_2`: Reads two 32-bit values from a structure, shifts one by two bits, uses it as an offset to store a byte from the second value at a memory location.
- `copy_data_elements`: Reads two 32-bit values from a structure, shifts one by two bits, uses it as an offset to store a byte from the second value at a memory location, then jumps to another routine.
- `process_data_sequence`: Copies data between memory locations based on indexed offsets, updates counters and values in a structure, calls another routine multiple times in a loop, then jumps to an indirect location.
- `indirect_jump_stub_9`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.
- `update_structure_fields_2`: Loads a 32-bit value from a global memory location, stores it at an offset in a buffer using an index, loads another value from the same global location and stores it at a different offset.
- `update_structure_fields`: Loads a 32-bit value from a global memory location, stores it at an offset in a buffer using an index, loads another value from the same global location and stores it at an offset in the buffer, then updates the global location with the index.
- `frag_move_add_lsr_bra`: Short code fragment that copies 636 to d2, then adds a2 to d2, then shifts d2 right by 2, then copies d2 to the memory at an offset from a1, then copies the memory at an offset from a2 to the memory at an offset from a1, then jumps to another point in the code.
- `copy_linked_list_entry`: Compares the value at offset 0 of the structure in a1 with an entry from a table indexed by the value at offset 8, and if they match calls a routine via a5 then copies one table entry to another position before calling again and tail-jumping.
- `walk_linked_list_with_fallback`: Copies the value at offset 8 into offset 4 of the structure in a1, then uses that value scaled by 4 to read the next pointer from a table in a0 back into offset 8.
- `perform_two_dispatch_calls`: Reads a long from the structure in a1, shifts it left by 2, stores it at offset 40 and copies the next long to offset 44, then loads a value from a table indexed by that shifted index into d2 and calls through a5 with function code 20 and argument -1.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `allocate_zeroed_entry_and_store_result`: Calls a routine via function code 16 to allocate an entry, stores zero at offset 4 of the structure in a1.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_clr_bra_2`: Short code fragment that clears the memory at an offset from a1, then jumps to another point in the code.
- `frag_tst_bne_moveq_jmp`: Short code fragment that tests the memory at a1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `process_next_data_entry`: Reads a byte from a table indexed by the value at offset 0 of the structure in a1, stores it at offsets 4 and 16, sets offset 20 to one, then compares offset 16 against one and branches away if greater.
- `increment_counter_and_branch`: Compares the long at offset 24 of a1 against 39; if they differ it branches away.
- `frag_tst_beq_moveq_move_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was zero, then loads 1 into d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `scan_and_shift_text_line`: Scans a byte array for the apostrophe character (39), reads the next byte, calls a function via pointer in a5 with d0 set to 32, and if the result is zero or the read byte was also 39, shifts remaining bytes left by one position and decrements a count at offset 4 of the structure in a1.
- `decrement_index_and_store_byte`: Decrements the long at offset 4 of a1 by one and increments the long at offset 8 by one.
- `compute_size_and_clamp_index`: Shifts d5 left by 2, reads a byte from a table in a0 at that index into d6, subtracts d4, and stores the difference at offset 16 of the structure in a1.
- `frag_move_lsl_cmp_bge_moveq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then copies the memory at a1 to d2, then shifts d2 left by 2, then copies d1 to an indexed entry from a0, then copies the memory at an offset from a1 to d1, then compares d1 with the memory at an offset from a1, then branches if the comparison was greater or equal, then loads 0 into d1, then jumps to the address in a6.
- `frag_move_lsl_add_moveq_cmp_bne_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then adds the memory at an offset from a1 to d1, then loads 0 into d2, then copies an indexed entry from a0 to d2, then compares d2 with the memory at an offset from a1, then branches if the last result was not zero, then loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to the address in a6.
- `copy_byte_advance_index`: Checks whether the value at offset 20 of the structure in a1 is less than 255; if so, reads a byte from the buffer in a0 at the address formed by scaling offset 8 by 4 and adding offset 24, then writes that byte into the same buffer at the address formed by scaling offset 0 by 4 and adding offset 20 plus 1, increments the counter at offset 20 by 1, and branches to a shared continuation block.
- `process_directory_operations_multi_state`: A large multi-branch routine that checks flags at offsets 256, 260, 248, and 252 of the structure in a1 to select among several operation paths.
- `allocate_and_link_entity_node`: Calls an allocator via function pointer at offset 432 of a2 to obtain memory stored at offset 8, returns early if zero.
- `frag_moveq_jmp_3`: Short code fragment that loads 0 into d1, then jumps to the address in a6.
- `frag_moveq_move_tst_beq_lsl_bra`: Short code fragment that loads 255 into d4, then copies d4 to the memory at an offset from a1, then tests d3, then branches if the last result was zero, then copies d3 to d5, then shifts d5 left by 2, then copies an indexed entry from a0 to the memory at an offset from a1, then copies d3 to the memory at an offset from a1, then jumps to another point in the code.
- `initialize_entity_with_resources`: Calls multiple allocator routines through function pointers loaded from various offsets in a2 to obtain memory for fields at offsets 12, 16, and 20 of the structure in a1.
- `compute_disk_block_count`: Computes the disk block count by adding 24 to the value at offset 24 of the structure in a1, shifting right by 2, and storing the result back at offset 20.
- `copy_and_format_date_string_2`: Calls a system function with code 296 to retrieve date information, then copies bytes from a source table indexed by day and month into a destination buffer, scanning for delimiters such as colon and slash characters to format the resulting date string.
- `copy_and_format_date_string`: Calls a system function with function code 296 to retrieve date information, then copies bytes from a source table indexed by day and month values into a structure at offsets 284 through 296.
- `parse_time_string_2`: Scans backward through a source buffer for a colon delimiter, extracts the preceding number as a value at offset 292, then copies that many characters forward into a destination buffer while inserting a slash separator.
- `parse_time_string`: Scans backward through a source buffer for a colon delimiter, extracts the preceding number as a value at offset 292, then copies that many bytes from the source into a destination buffer indexed by offset 284 of the structure in a1.
- `store_byte_and_copy_block`: Stores a byte from offset 287 of the structure in a1 into a buffer at a0 indexed by the value at offset 20 of a1 multiplied by 4, then calls a routine via function code 304 to copy a block using fields from the structure.
- `copy_block_and_check_result`: Calls a routine via function code 296 with the value at offset 12 of the structure in a1 as d1 and an address from offset 372 of the global structure in a2, then calls again with function code 296 using fields at offsets 0, 4, and 8 of that structure and an address adjusted back by 1108.
- `allocate_two_resource_blocks`: Calls an allocator routine twice via function pointers, first with parameters derived from the structure in a1 and then again with different parameters.
- `check_type_byte_and_allocate_block`: Tests a global flag at offset 632 and branches to another routine if zero.
- `allocate_block_and_clear_global_flag`: Computes a value from a base address at offset 296 of a4 by shifting right two bits and stores it at offset 20 of the structure in a1.
- `allocate_resource_block_for_structure`: Calls an allocator via a function pointer with d0 set to 28 and parameters derived from field 4 of the structure in a1 and a base address at offset 316 of a4.
- `allocate_single_resource_block`: Calls an allocator routine via a function pointer with d0 set to 28 and d2 loaded from field 4 of the structure in a1, storing the result at offset 12.
- `initialize_structure_from_source_entry`: Copies the long at offset 12 of a0 (indexed by d4 shifted left by 2) into offset 12 of a1, sets offset 16 to -1, reads a byte from the buffer in a0 using that index into offset 20 of a1, clears offset 24, and computes a pointer value at offset 28.
- `copy_block_with_computed_size`: Adds 2 to the value at offset 4 of the structure in a1 to form d1, loads fields from offsets 0 and 8 into d1 and d3 respectively, then calls a routine via function code 28 with an address adjusted back by 1308 from a4.
- `allocate_team_match_resources`: Initializes sub-structure fields at offsets 0, 260, 280, and 544 of the team match state structure in a1 by storing encoded pointer values derived from a1 plus fixed byte offsets.
- `initialize_team_match_state`: Initializes team match state by copying roster pointers and identifiers into a global structure, allocating a player list via a subroutine call, and setting three boolean flags based on table entries at offsets 20, 24, and 28.
- `initialize_team_entry_resources`: Reads three flag fields at offsets 24, 28, and 32 of a table entry indexed by the value in a1, stores their negated values into global flags at offsets 664, 668, and 672 of a2, then OR-combines them into offset 660.
- `allocate_blocks_with_fallback_defaults`: Calls a routine with function code 608 using the value at offset 544 of the structure in a1 and stores the result at offset 652 of a global area; if that result is zero, it calls the same routine again with a pointer derived from offset 1464 of a previously loaded base shifted right by 2 and then with a size of 20, using different base pointers from offsets 292 and 336 of the global area.
- `allocate_bitmap_block`: Looks up a block size from a table indexed by a value in a1, then calls a copy-multiple-blocks routine with function code 608 to allocate it; if the result is zero, allocates two additional blocks of fixed sizes (1500 and 20 bytes) via the same mechanism.
- `copy_multiple_blocks_conditionally`: Performs a sequence of up to six block copy calls via function code 608, using indices from a table in a0 scaled by 4 and destination addresses computed with offsets into a workspace pointed to by a register loaded from offset 436 of the structure in a2.
- `copy_multiple_blocks_and_validate`: Performs a sequence of block copy calls via function codes 608 and 844, using indices from a table in a0 scaled by 4 and fields at offsets 596, 600, 260, and 280 of the structure in a1.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `traverse_linked_list_to_end`: Loops by reading an index from offset 636 of the global structure in a2, scaling it by 4 to look up two values from a table in a0, storing one at offset 4 of the structure in a1 and calling with function code 20 against an address from offset 436 of the global structure.

### Makedir

- `populate_resource_metadata_table_5`: Iterates through a linked list to determine a maximum value and then populates a table with incrementing data.
- `transfer_register_and_branch_8`: Moves a longword from a source data register to a destination data register before executing a relative branch.
- `initialize_structure_data_2`: Initializes fields in a structure with various values, performs conditional checks on results, updates memory locations, and calls multiple routines to set up structure data.
- `initialize_structure_data`: Calls several routines to initialize fields in a structure with various values, performs conditional checks on results, and updates memory locations based on those checks before jumping to another routine.

### CD

- `find_max_and_prepare_buffer_5`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `transfer_register_and_branch`: Moves the contents of one data register into another and then performs a short relative branch to another location.
- `update_game_state_2`: Updates various game state variables including flags, pointers, and counters stored in memory structures referenced by a1 and a2.
- `check_and_call_2`: Loads a value from memory, shifts it left by two bits, checks if another value at an offset is non-zero, and branches to a specific address when the condition is met.
- `initialize_graphics_data`: Performs multiple graphics-related operations including loading data from memory locations, making several function calls through a register, and handling conditional logic based on memory values.
- `clear_byte_and_allocate_resource`: Tests a global flag in d4 and branches if nonzero, otherwise clears a byte at an indexed position in a0 using d2 shifted left by two as the index.
- `initialize_entity_from_parent_chain`: Copies field at offset 0 into offset 12 and branches to another routine if nonzero.
- `allocate_and_initialize_entity`: Calls the allocator three times via function pointers from a2 to obtain memory for fields at offsets 16, 20, and 28 of the structure in a1, storing results.
- `frag_move_moveq_movea_jsr_tst_bne_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then loads 48 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then tests the memory at an offset from a1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `check_resource_availability`: Calls an allocator routine via function pointer with d0 set to 48 and returns if the result is zero.
- `fill_row_with_terminator_byte`: Reads a byte from chip memory at an index formed from field 4 shifted left by 2 plus offset 32; if it equals 58, skips ahead.
- `frag_move_lsl_moveq_add_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then loads 0 into d2, then copies an indexed entry from a0 to d2, then adds the memory at an offset from a1 to d2, then copies the memory at an offset from a1 to d3, then shifts d3 left by 2, then copies d2 to an indexed entry from a0, then loads 255 into d1, then jumps to the address in a6.

### EndIf

- `return_zero`: This routine is empty and simply returns a value of zero to the caller.

### If

- `find_max_and_prepare_buffer_6`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `transfer_register_and_branch_2`: Moves the contents of one data register into another and performs a short relative branch to another location.
- `update_ball_state`: Updates ball-related state fields in a structure based on conditions and calculations involving pointers and offsets, then calls another routine multiple times depending on various checks.
- `check_ball_condition`: Loads a long value from memory location pointed by a1 into d1, shifts it left by two bits, tests a long value at offset 8 of address (a0,d1), and if the test result is zero, branches to address 182.
- `load_and_compare`: Loads a long value from a memory location, shifts it left by two bits, tests a long value at an offset calculated from the shifted value, and branches to address 210 if the tested value is zero.
- `update_ball_behavior`: Loads values from a table using an index from a structure, stores them in fields of the same structure, then calls routines to update those fields based on character comparisons.
- `validate_ball_state`: Reads values from a table using indices from a structure, compares them with a constant, and updates fields in the structure based on the comparisons.
- `jump_to_table_entry`: Reads a value from a table using an index from a structure, stores it in another field of the same structure, then jumps to an address from a table based on that value.
- `test_and_branch_2`: Loads a long value from a memory location, shifts it left by two bits, tests a long value at an offset calculated from the shifted value, and branches to address 316 if the tested value is zero.
- `jump_to_table_entry_2`: Reads a value from a table using an index from a structure, stores it in another field of the same structure, then jumps to the address stored in that field.
- `validate_structure_flag`: Loads a long value from offset 356 of the structure in a1, compares it with the immediate value 1, and branches to address 366 if they are equal.
- `update_structure_field`: Loads a value from a table using an index from a structure, stores it in another field of the same structure, then calls a routine to update additional fields based on conditional logic.
- `initialize_structure_fields`: Initializes several fields in a structure with values from routine calls, performs comparisons and conditional branches based on those values.
- `evaluate_conditions`: Initializes several fields in a structure with values from routine calls, performs comparisons and conditional branches based on those values, updates flags in the structure, and continues processing until certain conditions are met.
- `evaluate_conditions_2`: Initializes several fields in a structure with values from routine calls, performs comparisons and conditional branches based on those values, and updates memory locations accordingly.
- `parse_token_stream_records`: Loops reading tokens via command 20 through a function pointer, skipping whitespace (token value 32) into a global variable at offset 600.
- `read_tokens_skipping_whitespace`: Calls a routine through a5 with command 20 using a pointer from global offset 216 of a2, storing the result at global offset 600.

### IconX

- `initialize_environment_and_parse_args`: Initializes system libraries and allocates memory for a state structure.
- `restore_patch_state_2`: Retrieves a pointer from a global structure and saves a parameter into a slot within a structure pointed to by that pointer.
- `dispatch_cli_or_workbench_start`: Chooses between a command-line start and a Workbench start by referencing text for Workbench-only use and utilizing the icon library.
- `build_wait_and_endcli_command`: Builds a command string from a template and the given name, including a wait command with a long timeout and an endcli redirected to NIL, after checking whether the name starts with a dot.
- `install_library_functions`: Creates and installs a library from a descriptor: it makes the library structure, sets up its function table, and returns the result.
- `scan_ram_entries_for_names`: Allocates a 260-byte buffer and walks a linked list of entries, copying the entries whose name bytes are above the control range into it and passing them to helper routines.
- `concatenate_strings_and_call_helper`: Copies a null-terminated string into a destination buffer, appends a second null-terminated string to that buffer, and then calls another routine with the buffer pointer and the total length of the combined strings.
- `count_string_length`: The routine receives a pointer to a zero-terminated byte string and returns the number of bytes before the terminating zero.
- `copy_null_terminated_string_2`: As part of library code, this routine copies bytes from a source pointer to a destination pointer until a null terminator is encountered.
- `append_string_end_and_call`: Advances a pointer to the terminating zero of a string, then passes that position and a second argument to a helper routine.
- `parse_signed_decimal_2`: Converts a null-terminated string representing a signed decimal integer into a numeric value.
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
- `invoke_recursive_stack_parameter`: Calls another routine while passing two parameters and a pointer to a specific stack location.
- `call_library_vector_198_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_318`: Library stub: loads a library base from a global variable and calls the library function at offset minus 318 of that base, returning its result to the caller.
- `call_library_vector_414_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_552_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_78`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_90`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_96`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_global_and_checksum_buffer_2`: Invokes a function pointer stored in a global variable, then computes a rolling checksum over a stack buffer until a null terminator is found.
- `store_byte_indirect`: Stores a byte from a register through a pointer.
- `invoke_table_entry_2`: The library code invokes a function pointer retrieved from an offset within a global variable.
- `store_byte_via_pointer`: Stores a byte from a data register into a memory location pointed to by a register.

### Disk-Validator

- `perform_decryption_loop`: Performs a loop that XORs bytes from a memory location with a constant and decrements a counter.
- `copy_word_from_offset`: Copies a word from one offset in a data structure to another offset within the same structure.

### paranoimia

- `intro_bytekiller_depack`: Unpacks a compressed stream by reading bits from its end and copying back-referenced runs backward into memory, then checks a checksum.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### TV Sports Basketball (1990)(Cinemaware)[cr PNA][a3](Disk 1 of 2).adf:bb

- `initialize_system`: Clears a block of memory and then executes several function pointers retrieved from a global structure.
- `update_string_metadata`: Compares two values, copies a sequence of words from a source to a destination, and updates a string or buffer with a length and certain characters.
- `swap_linked_list_nodes`: Checks a pointer against a global value, swaps two adjacent pointers in a linked list, and updates a global pointer to point to the new head or a node.
- `process_and_delay_nodes`: Iterates through a list of pointers, calls a routine for non-zero entries, clears the entries, and applies a delay to two global pointers.
- `allocate_and_initialize_buffer_chains`: Allocates memory for two separate sequences of data, populates them with incrementing values, and manages linked lists of nodes.
- `copy_data_table`: Copies thirty-two words from a table into a destination buffer pointed to by a parameter.
- `update_buffer_recursively`: Recursively updates a buffer or a table entry with a value from a parameter, or updates a pointer-based destination if a certain condition is met.
- `create_stack_frame_and_branch`: Creates a new stack frame and performs a short relative branch to another routine.
- `update_table_recursively`: Recursively updates a table by incrementing a counter and modifying values through a pointer until a termination condition is met.
- `validate_comparison`: Compares a word value at offset 12 of a structure with the decimal constant 98 and branches if the result is less than or equal to zero, otherwise it returns.
- `compare_and_set_value`: Compares two word values and sets a specific value based on the comparison result, then branches conditionally.
- `dma_control_setup_2`: Compares a word value at a fixed memory location with a constant, branches if the comparison result is less than or equal, moves a word value from memory to a register, and continues execution.
- `dma_control_setup`: Sets a word value to a fixed memory location, compares a value from another memory location with a constant, branches if the comparison is less than or equal, stores another value from memory, then branches to another location.
- `set_dma_control_flag`: Writes a specific word value to a memory location at a fixed offset from a pointer, then returns immediately without additional processing.
- `wait_for_value_match`: Enters a loop that continues until the contents of two memory locations are equal.
- `rotate_bits_in_memory`: Calls a library function, stores the result in a global variable, adds a constant, and then performs a bitwise rotation or shift-based update to that global variable.
- `calculate_leading_zeros`: Determines the number of leading zeros in a value and uses it to index into a table for bitwise operations.
- `get_stack_pointer`: Returns a value from an offset relative to a pointer.
- `branch_to_subroutine`: Calls a subroutine and then performs a short branch to another location.
- `decrement_and_execute_list`: Decrements two global short values, updates a third global short based on a subtraction, and executes a series of functions via a linked list.
- `update_global_state`: Copies a value from one global variable to another and updates several global shorts or bytes with constant values.
- `insert_linked_node`: Inserts a new node into a linked list if the second element of the provided structure is zero.
- `update_pointer_table_2`: Checks a value at a memory offset and conditionally moves a longword from one location to another.
- `update_pointer_table`: Moves a longword from a memory offset to a destination, compares a value at an offset to zero, and conditionally updates a pointer in a table.
- `assign_pointer_and_clear`: Copies a pointer from one location to another and then clears the value at the offset of that pointer.
- `reset_global_pointer`: Calls another routine with specific arguments if a global variable is non-zero, then clears that global variable.
- `update_blt_registers`: Updates several bitplane-related registers and a DMA controller register using values or calculated bitmasks while checking a global flag.
- `nop_padding`: This routine is empty and performs no operations.
- `calculate_blit_parameters`: Calls a routine that calculates blitter area dimensions and source or destination offsets based on a data structure.
- `calculate_blit_area_parameters`: Calculates blitter area dimensions and source/destination offsets based on a data structure.
- `configure_blit_parameters`: Calculates and writes various values to hardware blitter registers and memory locations based on a data structure and a loop.
- `update_blit_parameters`: Iterates through a data structure to calculate and update values used for Blitter operations.
- `setup_blitter_area_transfer`: Calculates source and destination coordinates and dimensions for a Blitter operation.
- `return_immediately`: This routine performs an immediate return from a subroutine.
- `initialize_input_state`: Sets certain memory or hardware registers to a fixed value and fills a buffer with a constant value using a loop.
- `execute_indirect_call_2`: Performs an indirect call to a routine using a pointer or address stored in a register or memory.
- `call_indirect_function`: Calls a function pointer located at an offset from a global pointer.
- `clear_and_combine_bytes`: Clears certain bytes in a table and returns a value constructed from those bytes and a third byte.
- `setup_stack_frame`: Sets up a stack frame and initializes two registers before branching to another routine.
- `iterate_and_clear_table`: Iterates through a table, clearing bytes and calculating a bit-shifted value based on table contents.
- `clear_table_bytes`: Clears certain bytes in a table and returns a value constructed from those bytes.
- `setup_stack_frame_alt`: Initializes a stack frame and registers before performing a short branch to another location.
- `clear_and_shift_bit_table`: Iterates through a table, clearing bytes to zero and updating a bit-shifted value in a secondary or adjacent memory location.
- `process_linked_list_nodes`: Iterates through a linked list, calling a function with certain parameters and potentially calling it a second time if a bit or a global flag is set.
- `initialize_buffer_structure`: Calls a function to get a pointer, then populates a buffer with values from a global variable and a parameter.
- `calculate_and_call_function`: Retrieves data from a linked structure, performs bit shifting and arithmetic operations on word values, and calls another function with calculated parameters.
- `process_buffer_data`: Processes byte values from a buffer using bit manipulation operations and stores the results at calculated memory locations.
- `store_processed_data`: Processes byte values from a buffer using bit manipulation operations and stores the results at calculated memory locations.
- `setup_and_store_result`: Pushes a word value of 1 onto the stack, copies two long values from offsets -18 and -10 of a5, calls a routine at a fixed address, adjusts the stack pointer, extends the return value to a long, and stores the result at offset -22 of a5.
- `load_and_process_value`: Loads a long value from offset -10 of a5 onto the stack, calls a routine at a fixed address, adjusts the stack pointer by 4, loads another long value from offset -14 of a5 into a register, unlinks the frame pointer, and returns that value.
- `assemble_word_from_bytes`: Extracts bytes from a linked structure at specific offsets, shifts them into appropriate positions using arithmetic left shifts, combines them with bitwise OR operations, and returns the resulting word value.
- `write_color_components`: Reads a word value from a linked structure, splits it into three separate components using bit shifting and masking, and writes each component to different memory locations pointed to by other addresses.
- `execute_loop_calls`: Iterates through a range defined by a parameter and calls a function using a value constructed from bit-shifted components.
- `transform_nibble_data`: Iterates through a table of words to perform bitwise manipulations on nibbles and stores the results in a local buffer.
- `execute_sequence_with_checks`: Calls a routine repeatedly until a certain value is returned, then updates a global variable with a constant value.
- `parse_compressed_data_stream`: Iterates through a data buffer using a state machine to decode variable-length instructions.
- `parse_compressed_data_stream_2`: Decodes a sequence of bytes from a pointer-based table by interpreting control bits to determine how many subsequent bytes to extract or skip.
- `increment_counter_value`: Loads a longword from an offset of a pointer, increments it by two, and stores the result back into a different offset of a pointer.
- `execute_sequence_loop`: Increments a value in a table, checks if it is greater than zero, and calls another routine if it is.
- `parse_compressed_data_stream_3`: Decodes a variable-length bitstream by extracting bytes and using specific bit patterns to determine the length and type of subsequent data sequences.
- `decode_compressed_data_stream`: Parses a custom bitstream by extracting bytes from a table and using a state machine to interpret variable-length sequences.
- `pop_data_stream_sequence`: Extracts a sequence of bytes from a pointer-based table into a local buffer and calculates a loop counter based on an input value.
- `decode_variable_length_data_stream`: Processes a data stream using a state machine that reads bytes and performs conditional transitions.
- `parse_data_stream_sequence`: Iterates through a data buffer and performs state transitions based on byte values.
- `process_data_stream_sequence`: Iterates through a data buffer using an index and a counter, performing a series of conditional state transitions based on byte values retrieved from a table.
- `process_entity_state_updates`: Iterates through a list of structures to update internal state values based on specific command bytes.
- `search_data_structure`: Iteratively searches through a data structure by calling nested functions and comparing values.
- `execute_conditional_function`: Checks a value from a global offset, and if it is non-zero, calls a function pointer retrieved from that value.
- `iterate_entity_state_flags`: Iterates through a list of entity structures, checking a specific bit in a flag field and calling another routine if the bit is set.
- `increment_and_store_pointer`: Increments a global counter and, if it wraps to zero, calls a function to update a pointer, potentially resetting that pointer to a new value from a table.
- `update_animation_table`: An eighteen instruction routine that updates a pointer in a table by adding a bit-shifted value from a register to an existing value.
- `update_animation_pointer_offset`: Decodes a data stream and stores the result in a structure field, then increments that field by eight if it is non-zero.
- `update_animation_pointer_indirect`: Decodes a data stream and stores the result in a structure field, then adds twelve to the value pointed to by that field if it is non-zero.
- `allocate_and_load_asset_array`: Allocates a memory block and populates an array of pointers by loading multiple data segments.
- `process_recursive_data`: Decodes a data stream and, if the result is non-zero, stores it in a local variable and recursively calls itself with several offsets from that value.
- `decode_conditional_stream`: Decodes a data stream and, depending on specific bits in a byte, either sets a value to zero or two, then potentially executes a loop that calls another routine multiple times.
- `execute_data_subroutine`: Pushes several values onto the stack, calls a subroutine, and then stores the returned value into a table via a pointer.
- `execute_data_subroutine_cleared`: Clears the stack, pushes a value from a memory location, calls a subroutine, and stores the result into a table via a pointer.
- `render_compressed_sprite_animation`: Decodes a compressed data stream to update animation pointers and performs bit-blt operations using hardware registers to draw graphics.
- `update_animation_frame_data`: Fetches a data block from a table based on a calculated index and copies it to a destination buffer.
- `update_animation_pointer`: Updates a pointer in a table by adding a bit-shifted value from a register to an existing value.
- `process_entity_state_updates_2`: Iterates through a list of structures to update internal state values based on specific command bytes.
- `update_clamped_input_vectors`: Splits a 16-bit input value into two 8-bit components and calculates the difference from their previous values.
- `update_clamped_values`: Updates two values in a structure by retrieving data from tables based on an index, applying clamping logic to ensure the results stay within specified minimum and maximum bounds.
- `call_empty_routine`: Calls another routine with a constant value of fifteen.
- `execute_conditional_callbacks`: Checks several global pointers and, if they are non-zero, executes the routines or library functions they point to.
- `execute_recursive_calls`: The routine calls itself repeatedly before returning.
- `initialize_library_pointers`: Loads library base addresses into global variables and checks if certain library functions return zero, potentially triggering a routine that clears an array or updates a global variable.
- `invoke_copy_data_table_with_offset`: Calculates a source address by adding an offset to a global variable and passes this address and a parameter to a routine that copies a table of words into a destination buffer.
- `iterate_and_call_function`: Iterates thirty-two times, calling a function with a global pointer and a value retrieved from a pointer-indexed table.
- `clear_global_pointer_target`: Clears a byte at a location derived from a global pointer and a pointer-indexed table, then calls another routine.
- `execute_loop_calls_2`: Calls a routine twice using a range or certain values, passing a destination buffer and a range or certain values.
- `call_function_with_split_parameter`: Calls a function with a constant value and calls another function using a value split from a single parameter and a constant.
- `process_string_table_entry`: Uses a parameter to calculate an offset into a table, retrieves a pointer, and calls a library function using a value from a global variable.
- `update_pointer_from_string`: Retrieves a pointer or identifier from a string-based table and stores the result in a global variable, with a conditional check for a zero return.
- `traverse_entity_list`: Recursively calls another routine if a certain bit is set in a field within a list of structures.
- `empty_c_function`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `call_function_with_global_pointer`: Calls a function using a value stored at a global pointer location.
- `call_function_with_global_pointer_alt`: Calls a function using a value stored at a global pointer location using a different function pointer.
- `call_function_with_swapped_arguments`: Calls a routine using two values retrieved from memory locations pointed to by global variables, potentially swapping the order of the arguments based on a byte value.
- `call_function_with_indirect_values`: Calls a function using two values retrieved from memory locations pointed to by global variables.
- `call_function_with_parameter`: Calls a function using a global pointer and a provided parameter.
- `empty_c_function_2`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `draw_parameterized_object`: Calls a routine to draw an object using provided parameters and handles conditional logic for setting attributes or bounds.
- `update_structure_values_2`: Performs a series of function calls using values from a structure and updates a local variable with a returned result.
- `update_structure_values_3`: Retrieves data from a structure to pass into several function calls and stores a result in a local variable.
- `branch_on_subtraction`: Subtracts a constant from a register and branches based on the result.
- `update_structure_values`: Retrieves a value from a structure, updates a local variable, and performs a sequence of conditional function calls to modify or copy data within a structure.
- `perform_multiple_function_calls`: Executes a sequence of four function calls that manipulate values stored in a structure, including clearing a value and copying data between locations.
- `set_structure_bounds_and_clear`: Calls a library function to create a structure, clears a memory range, and then calls another routine using a pointer or identifier retrieved from that structure.
- `update_global_with_sum`: Calculates a sum involving a global variable and a value from a library call, then stores a bit-manipulated version of that sum into a global variable.
- `accumulate_global_value`: Performs a complex arithmetic loop that accumulates values from a global variable and other memory locations into a global variable.
- `return_uninitialized_stack_value`: This routine returns an uninitialized value from the stack.
- `increment_global_with_sum`: Calculates a sum involving a global variable and certain memory locations, then adds a repeated global variable value and that sum to a global variable.
- `initialize_system_state_2`: Resets several global variables to zero or a constant and executes a sequence of indirect function calls and conditional branches.
- `execute_callback_list_callback`: Executes a routine or a sequence of routines retrieved from a table or a global pointer-based list.
- `call_wrapper_routine_2`: Calls another routine and returns.
- `load_and_call_function`: Loads two 32-bit values from a table into global variables and then calls a function pointer.
- `initialize_animation_parameters`: Calls a routine with a specific constant, executes an indirect function call, and then calls another routine with a different constant.
- `initialize_system_state`: Resets several global flags or counters and executes a sequence of library or internal routines before calling another routine with a global variable.
- `reset_global_flags`: Calls a routine with a constant, resets a global word to zero, executes two indirect calls, resets another global byte to one, and calls a final routine.
- `trigger_replay`: Calls another routine with a specific address and a global variable.
- `execute_multiple_initializations`: Calls a routine with a constant, then executes two subsequent indirect routine calls.
- `conditionally_initialize_state`: Checks a global value and, if zero, executes a sequence of functions and calls another routine with a global variable.
- `set_half_state_flag`: Checks a parameter, calls a routine with a constant if non-zero, sets a global byte to zero, executes an indirect call, and calls another routine with a constant.
- `initialize_memory_tables`: Sets certain memory locations to specific constant values using a loop.
- `sum_table_bytes`: Iteratively calls a function to fetch values from a table and accumulates certain bytes into a local variable.
- `update_tables_with_calculated_offsets`: Writes certain values to a table, calculates and stores new pointer-based offsets into a table, and calls a routine with a pointer from a table.
- `initialize_game_state`: Resets several memory-mapped or global arrays to zero and configures a table of parameters based on a specific or previously set value.
- `check_and_combine_bytes`: Checks if two consecutive routine calls return zero, then either stores a value from a function call into a global variable or sets a global variable to one.
- `execute_sequence_of_function_pointers`: Executes a series of indirect function calls using addresses or offsets derived from a global pointer, and writes a constant value to a memory location.
- `execute_conditional_callback`: Checks a global value and either executes a sequence of function pointers using data from a table or calls a single alternative function.
- `update_conditional_state`: Calls a routine with a constant, conditionally sets a global byte, and updates a global word or pointer based on the result of an indirect call or a comparison.
- `call_offset_routine`: Calls another routine using a value calculated from a pointer and an offset.
- `recurse_with_parameter`: Checks a parameter and calls itself recursively with that parameter and a global variable.
- `call_library_with_parameters`: Calls a library function using a pointer and certain values retrieved from a table.
- `update_conditional_table_entry`: Initializes a memory range to a constant value and then conditionally updates a table entry based on a comparison with a library function return value.
- `compare_and_branch_on_value`: Compares a word at a specific offset to a constant and branches based on whether the value is greater than or equal to that constant or is less than or equal to zero.
- `copy_word_to_memory`: Stores a word from a pointer into a memory location.
- `recursively_call_routine`: Checks if a parameter is non-zero and, if so, calls itself with that parameter.
- `empty_c_function_3`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `update_table_data`: Iterates through a loop to copy or update several values in a table based on conditional checks and pointer-based lookups.
- `test_and_branch_zero`: Tests a word at a specific memory offset and branches if it is zero.
- `test_memory_byte`: Loads a byte from a table using an offset, tests the value at a calculated memory location, and branches based on the result.
- `update_conditional_data`: Iterates through a table to modify bytes based on a comparison and a function return value.
- `process_data_loop`: Iterates through a structure to modify bytes based on conditional comparisons and function return values.
- `modify_byte_via_offset_2`: Calculates a value from a byte at an offset, negates it, and stores the result into a memory location using a word-based offset.
- `compare_and_branch`: Increments a word at a location relative to a pointer, compares it to a value, and branches based on the result.
- `initialize_array_bounds`: Clears a range of memory and then populates a secondary table with index-based offsets.
- `initialize_local_data`: Sets a word at a specific offset, compares a byte to a word, and conditionally stores a word into a local stack area.
- `search_and_initialize_array`: Iterates through a range of memory to find a null byte, then populates a secondary table with calculated values and conditionally updates a word based on a byte comparison.
- `clear_and_call_routine`: Clears several bytes and a word at offsets relative to a pointer, calls another routine, and then conditionally stores a word into a memory location.
- `clear_word_at_offset`: Stores a zero word into a specific memory location.
- `update_index_with_function_results`: Iterates through a loop, calling a function via a pointer and storing the result or its negation into a table.
- `load_and_call_pointers`: Calls two library functions, clears a table, loads several values from a library-referenced structure, and calls another routine for each loaded pointer.
- `execute_callback_list`: Iterates through a table of pointers and calls another routine for any non-zero pointer, then calls two library functions.
- `process_recursive_parameters`: Executes a function call using a value from a pointer and then calls itself recursively with modified parameters.
- `dispatch_indirect_calls`: Calls three different routines using a pointer from a table, passing various combinations of provided parameters.
- `dispatch_recursive_handler`: Calls a routine and then conditionally executes further routines or a loop of eight calls based on the value of a parameter.
- `toggle_object_state`: Calls a function via a pointer to modify an object's state using incremented coordinate or dimension values, then calls the same function again with the original values.
- `loop_parameterized_calls`: Calls a routine eight times in a loop using values retrieved from two separate tables and a structure, then performs two additional calls.
- `decrement_and_branch`: Decrements a register multiple times and branches to different locations depending on the value.
- `execute_parameterized_calls`: Calls a routine via a pointer using a value from a table, then calls another routine using four values retrieved from a structure.
- `call_wrapper_routine`: Calls a function via a pointer with three parameters, calls a second function via a pointer, and then calls another routine using the first parameter, the fourth parameter, and the result of the second function.
- `increment_offset_word_pairs`: Increments two word values located at offsets relative to a pointer and then returns.
- `increment_and_loop`: Increments two word values at offsets relative to a pointer and branches back to a previous instruction.
- `return_word_from_offset`: Returns a word from a memory location using an offset.
- `call_with_offset_parameters`: Calls a routine via a pointer using a single parameter, then calls another routine using four parameters where two are sums of input values.
- `call_via_offset_table`: Retrieves bytes from a table using an offset and calls a routine twice if a specific byte in the table is non-zero.
- `dispatch_table_entry_values`: Extracts multiple fields from a structured table entry based on an index and applies conditional offsets to those values.
- `update_table_data_2`: Extracts multiple values from a table using an index and offsets, then calls three different routines with these values and updated pointers.
- `call_subroutine_via_pointer`: Calls a routine through a pointer stored in a global table using a passed parameter.
- `execute_indirect_call`: Fetches a function pointer from a table using an offset from a base address and calls it with a parameter.
- `execute_indirect_function_call`: Fetches a function pointer from a memory location and calls it using a value passed as an argument.
- `clear_memory_buffer`: Uses nested loops to set a range of memory or a multi-dimensional array or buffer to zero.
- `update_table_entry_values`: Updates three consecutive short integer values in a table by adding a provided value to the existing contents.
- `add_to_table_value`: Calculates an address in a table using an index and an offset, then adds a value from a register to the memory at that address.
- `update_state_variables`: Modifies several values in a global structure and calls other routines using pointers.
- `update_status_flag`: Tests a long value at an offset and either clears a memory location or sets it to one based on the result.
- `negate_and_call_routine`: Negates a long value from a structure and calls another routine using values from that structure.
- `execute_multiple_callbacks`: Calls several function pointers using values from a structure and updates a global variable.
- `store_and_call_concatenated`: Calls a routine, stores a returned value in a global variable, and calls another routine using a concatenated 32-bit value.
- `dispatch_function_calls`: Sets a global variable and calls two different function pointers using values from a structure.
- `decrement_and_branch_5`: Decrements a long value twice and branches based on whether the value reaches zero.
- `pop_and_or_register`: Pops three longwords from a stack into a register and performs a bitwise OR operation on the result.
- `tiny_move`: Small routine of 1 instruction that copies d0 to -(a2).
- `tiny_move_2`: Small routine of 1 instruction that copies d0 to -(a7).
- `clear_and_branch_on_test`: Clears a word at an offset, tests a word at another offset, and branches based on the result.
- `update_player_attribute_table`: Iterates through a structured data table to update specific attribute values based on a comparison with a secondary lookup table.
- `initialize_global_state`: Calls a routine with two arguments, stores the return value in a global variable, and then clears a small array of four or more words to zero.
- `call_routine_with_constant`: Calls a routine using a value stored in a global variable and a constant integer as an argument.
- `enable_dma_channel`: An 18-instruction routine that modifies the DMA controller register to enable a DMA channel.
- `update_dma_config`: Writes a value from a memory location to a hardware register and sets another hardware register to a constant value.
- `update_coprocessor_hardware`: Writes a longword and a word into hardware registers using an offset calculated from a provided parameter.
- `enable_dma_channels`: Sets a global variable to a value that enables DMA channels via the DMACON register.
- `write_hardware_registers`: Writes two word-sized values into a hardware register or a memory-mapped area using an offset derived from a parameter.
- `lookup_table_index`: Calculates an index by shifting a word from a stack offset and tests a value in a table at that index.
- `execute_table_switch`: Retrieves a pointer from a table and performs different operations, including updating global variables, based on a switch index.
- `update_table_entry_and_call_2`: Stores a word into a memory location calculated using a base address, an index from a table, and a multiplier.
- `initialize_dma_parameters`: Sets up DMA control values in a local stack area, calculates a sum of two values, writes specific word values to multiple hardware registers, and then branches to another routine.
- `check_and_update_dma_state`: Writes a word value to a memory location, checks a condition based on another memory location's value, and branches to different addresses depending on the comparison result.
- `update_table_entry_and_call`: Stores a word into a memory location calculated using a base address, an index from a table, and a multiplier.
- `execute_indirect_branch`: Performs a short branch to a memory address retrieved from a pointer in a data table.
- `dispatch_indirect_jump`: Compares a value in a register against a constant and performs an indirect jump to an address retrieved from a table using a modified offset.
- `branch_to_address`: Performs a short branch to a specific memory address.
- `clear_and_set_pointers`: Clears a range of memory, calls a library function, and stores return values from other routines into a global variable.
- `setup_stack_and_branch`: Sets up a stack frame, moves a word from a memory location, and performs a short branch.
- `update_table_from_lookup`: Iterates through a table to update a destination memory area using values fetched from a secondary lookup table.
- `call_function_conditionally`: Checks a global variable and calls a function pointer with a specific value if that variable is non-zero, then calls the same function pointer with a different constant.
- `decrement_bounded_counters`: Decrements a global counter and uses a loop to decrement several other values while updating limits based on specific conditions.
- `update_pointer_and_call`: Calls a function pointer, calls another function pointer with zero, and copies a value from a memory location to a global variable.
- `reset_function_and_copy`: Calls a function pointer with zero and copies a value from a memory location to a global variable.
- `reset_state_and_call_subroutines`: Clears a value in a global memory location and then executes two previously stored function pointers, passing a zero or no argument to the first.
- `execute_function_pointer`: Calls a function through a pointer stored at a specific offset from a base address.
- `configure_dma_and_clear_flag`: Clears a global flag and calls a routine to enable a specific number of DMA channels, followed by a routine that writes a value to a memory location.
- `test_and_branch`: Tests a long word at a memory location and branches if it is not zero.
- `call_routine_with_parameter`: Calls another routine twice using values fetched from a memory location.
- `format_numeric_digits`: Decomposes a value into individual decimal digits stored in a local array and executes a series of function calls based on the resulting digits and specific conditional flags.
- `process_conditional_list`: Iterates through a list of elements, marking specific entries with a flag before executing a function pointer for each entry that does not match a condition.
- `process_conditional_list_callback`: Iterates through a list of elements, marking specific entries with a flag before executing a function pointer for each entry that does not match that flag.
- `iterate_and_call_on_condition`: Iterates through a list and calls a function pointer with a value from a memory location if a certain condition in a lookup table is met.
- `negate_and_return`: Checks if a word at a memory offset is negative, and if so, negates it and returns.
- `move_and_branch`: Moves a word from a memory location into a register and performs a short branch.
- `initialize_and_branch`: Sets up a stack frame, clears a word in memory, and performs a short branch.
- `copy_byte_sequence`: Copies a sequence of bytes from one memory area to another using a loop and returns the final index.
- `execute_callback_loop`: Clears specific memory locations and enters a loop that calls a routine and updates a global variable based on the result.
- `clear_and_call_subroutine`: Clears a byte at an offset from a pointer, clears a word at an offset from another pointer, pushes a value from a table onto the stack, calls a subroutine, adjusts the stack, and performs conditional branching based on a word value.
- `tiny_unlk_rts`: Small routine of 2 instructions that removes the stack frame held in a5, then returns.
- `update_position_and_clear_byte`: Calculates a new coordinate using a pointer-based offset and calls a routine with the result, then potentially clears a byte in a buffer if a certain condition is met.
- `decompose_and_render_value`: Decomposes a numeric parameter into individual digits stored in a local array, then iterates through that array to call another routine using a certain value.
- `parse_and_load_file`: Copies a string up to a colon or null terminator into a global buffer and attempts to open the specified file.
- `process_data_loop_2`: Executes a loop that compares values in a table and conditionally calls routines or performs indirect function calls based on those values.
- `call_write_table`: Calls a routine that writes values from a table into a destination.
- `execute_conditional_subroutine`: Stores a word in a global variable, calls another routine, and then conditionally calls a third routine based on the result in register d0.
- `process_nested_loops`: Executes a series of nested loops that call other routines and update a global variable based on specific comparison results.
- `decrement_and_branch_3`: Subtracts values from a register and branches based on whether the result is zero.
- `branch_to_offset`: Performs a short relative branch to a different location in the code.
- `branch_to_previous_instruction`: Performs a short relative branch to the instruction immediately preceding this one.
- `handle_state_transition`: Checks a parameter to determine a return value, otherwise calls a routine and performs a sequence of operations including writing table values and calling a library function.
- `handle_disk_swap_and_state_transition`: Checks a flag to determine if a disk swap or state change is required, then updates a global state variable and executes a sequence of conditional routine calls or an infinite loop.
- `execute_function_sequence`: Calls an indirect function with multiple specific parameters, updates data in a table through another function call, and clears a word value at a fixed memory location.
- `conditional_execute_function`: Calls an indirect function with a specific parameter, checks a condition, and calls another function if the condition is met before branching to a specific address.
- `handle_input_and_transition`: Calls an indirect function with specific parameters, updates data in a table through another function call, clears a word value at a fixed memory location, and enters an infinite loop if a condition is met.
- `write_table_values`: Iterates up to five times to write values from a table into a destination via a routine call, then resets a global variable if certain conditions are met.
- `execute_indirect_function`: Loads a function pointer from a memory location and calls it using a constant argument.
- `get_and_return_value`: Calls a routine and returns a value stored in a global variable.
- `test_and_branch_on_offset`: Tests a long word at a specific offset from a pointer and branches if it is non-zero; otherwise, it clears a register and returns.
- `initialize_global_table`: Writes several word values to various offsets in a global structure and copies a value from a table into another location.
- `update_counters_and_limits`: Decrements a global counter and, if it reaches zero, modifies several other global values and performs arithmetic to update bounded limits.
- `conditional_execute_routines`: Checks several global conditions and, if satisfied, executes two different routines based on a returned value and a counter check.
- `update_game_state_parameters`: Updates a set of state variables and timer values in a global structure based on an input parameter.
- `update_status_values`: Stores two specific word values into a table and branches to another routine.
- `update_status_values_alt`: Stores two different word values into a table and branches to another routine.
- `copy_table_data_2`: Calculates an index and copies several values from a table into a global variable structure based on a condition.
- `copy_table_data`: If a value in a table is greater than two, it copies several values from a table into another location using an index.
- `update_table_value`: Fetches a word from a table using a calculated index and stores it in a global variable, then conditionally updates other table entries.
- `set_fixed_parameters`: Stores four specific word values into a table and branches to another routine.
- `decrement_and_branch_2`: Decrements a value in register d0 multiple times, branching to different locations if the value reaches specific constants.
- `call_output`: Wrapper that calls the dos library function Output and returns its result to the caller.
- `copy_string_to_buffer`: Copies bytes from a source pointer to a destination pointer until a zero byte is encountered, including the terminator.
- `compute_string_length`: Walks forward through a zero-terminated byte string and returns the number of bytes before the terminator.
- `fill_buffer_with_count`: The routine iterates a specified number of times, writing the current loop counter value as a byte to a destination buffer and incrementing the pointer.
- `initialize_and_branch_2`: Sets up a stack frame, saves registers, and clears a word in a global variable before branching to another routine.
- `branch_with_data`: Moves a word from a table into a register and branches to another routine.
- `execute_looping_call`: Calls another routine and enters a loop that continues as long as the returned word is not equal to all ones.
- `update_data_and_loop`: Stores a byte into a memory location, increments the pointer, and decrements a counter to manage a loop.
- `clear_and_check`: Clears bit 3 of a byte at offset 12 of a structure, tests bit 2 of the same byte, and branches to address 24266 if that bit is clear.
- `jump_to_handler`: Unconditionally branches to address 24266 in the current section.
- `process_memory_operations_2`: Clears two memory locations, moves data from a register to the stack, calls another routine with parameters, adjusts the stack pointer, and returns a specific value based on the result of that call.
- `clear_and_branch`: Sets a register to zero and branches unconditionally to another location without performing any other operations.
- `update_and_compare`: Moves a value from memory to the stack, calls another routine, stores the result in memory, checks a bit in another memory location, and performs arithmetic operations based on that check before returning.
- `subtract_array_difference`: If the first element of an array is non-zero, subtracts the difference between the first two elements from a stored longword and returns it.
- `compare_pointer_and_branch`: Compares a longword at a pointer with a value stored in a structure and calls another routine if the longword is greater than or equal to that value.
- `increment_pointer_and_mask`: Increments a pointer, loads a byte from the original address, and masks it before branching to another routine.
- `check_bitmask_status`: Loads a byte from a structure and checks if specific bits are set.
- `process_structure_data_3`: Clears a bit in a byte within a structure and conditionally iterates through a table to call another routine based on bitwise checks.
- `apply_bitmask`: Performs a bitwise OR operation on a byte in a table using a constant value and branches to another routine.
- `update_accumulated_value`: Adds a value to a longword stored in a table, increments a pointer, and performs a bitwise mask on a byte before branching to another routine.
- `initialize_and_check_result`: Sets up a stack frame, calls a library function that returns a pointer, loads that pointer into a register, tests if it's zero, and branches to another routine if not zero.
- `prepare_and_call_validation`: Pushes registers onto the stack, pushes values from structure offsets onto the stack, calls a validation routine, adjusts the stack pointer, and branches back to an earlier location.
- `initialize_and_validate`: Initializes registers and stack frame, calls another routine, loads a pointer from memory, tests the value at that pointer, and branches to another routine if not zero.
- `compare_byte_sequences`: Compares byte values from two memory locations, branches on mismatch, tests for zero byte, and continues comparing until a match or end condition is found.
- `handle_library_result`: Pushes word and long values onto the stack, calls a library function, stores the result in a register, compares it with a fixed value, and branches based on the comparison result.
- `write_byte_to_structure`: Writes a byte value to a specific offset in a structure pointed to by a register, then writes a fixed byte value to another offset before branching back to an earlier location.
- `traverse_and_modify_linked_structures`: Validates a header, traverses a list of pointers, and for each entry, performs memory operations involving pointer redirection and calls a routine via a global pointer.
- `compare_and_decrement_pointer`: Compares a byte from a pointer to a value and, if they match, returns a decremented version of that pointer.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `return_immediately_2`: This routine is empty and performs no operations before returning to its caller.
- `execute_indirect_jump`: Performs an indirect jump to an address stored in a memory location.
- `process_memory_operations`: Clears multiple memory locations, moves data from a register to the stack, calls a library function with parameters, adjusts the stack pointer.
- `seek_and_cleanup_2`: Clears multiple memory locations, moves data from a register to the stack, calls a library function with parameters, adjusts the stack pointer, and handles error conditions by calling an error routine.
- `seek_and_cleanup`: Clears multiple memory locations, moves data from a register to the stack, calls a library function with parameters, and adjusts the stack pointer before branching back.
- `pass_argument_to_table_search`: Pushes its argument onto the stack, calls the table-searching routine, cleans up the stack, and returns.
- `setup_and_execute_2`: Sets up registers and stack frame, calls a library function, then loads a fixed value from memory into another register before branching to the end of the routine.
- `iterate_and_check_condition`: Moves a word value from a register to another register, multiplies it by 6, tests a long value at an address calculated from a3 and the multiplied result, branches to a specific address if the test fails, increments the original register, compares it with a value from a global variable, and continues looping while the comparison is less than.
- `process_file_operations`: Tests a bit in a byte at offset 12 of a structure, and if it is set, calls routines to handle file operations including deletion, error handling, and closing files.
- `process_file_operation`: Pushes a word value from memory location 1006 onto the stack, moves a pointer from a2 to the stack, calls a library routine with that pointer, stores the return value in d6, adjusts the stack pointer by adding 8, and then branches to address 25544 if the value in d6 is not zero.
- `open_and_process_file`: Prepares parameters for a library call to open a file, handles the return value, and calls another routine with the result if it is not zero.
- `write_and_update_globals`: Writes data to a file and updates global variables with specific values based on file operations.
- `check_and_close_file`: Checks a condition based on a word value, closes a file if the condition is met, updates a global variable with a specific value, and returns a negative one.
- `check_and_close_file_2`: Checks a condition based on a word value, closes a file if the condition is met, updates a global variable with a specific value, and returns control to the caller.
- `execute_conditional_logic`: This routine calls a bitmask extraction routine and a library function, conditionally executing another routine based on a bit in the library return value.
- `check_bit_mask`: Extracts a bitmask from a word, compares it to a value, and stores a constant in a global variable if the comparison fails.
- `handle_io_error`: Checks the result of a routine and, if it indicates an error, calls another routine to store a result in a global variable.
- `move_register_and_branch`: Moves a longword from a register to another register and branches to another routine.
- `adjust_pointer_offset`: Compares a value at a pointer to a constant and either branches or increments that pointer by four.
- `update_table_entries`: Iterates through a table to find non-zero values and updates a secondary list by writing specific values and incrementing pointers.
- `manage_library_resources`: Interacts with library structures to check status, execute functions, and update a pointer in a table.
- `safe_memory_copy`: The routine copies a specified number of bytes from a source to a destination, handling overlapping memory regions by copying backwards if the destination address is higher than the source.
- `clear_memory_and_call_function`: Clears a block of memory using a loop and then calls a function pointer retrieved from a global variable.
- `return_from_subroutine`: This routine is empty and performs no operations before returning.
- `parse_quoted_string_tokens`: Parses a source string into individual tokens, handling whitespace and quoted substrings.
- `tiny_move_3`: Small routine of 1 instruction that copies d0 to d0.
- `load_short_and_branch`: Loads a word into a register and performs a short branch to another location.
- `copy_string_with_limit`: Copies bytes from a source pointer to a destination pointer, stopping at a null terminator or when a counter reaches negative one, and ensures a null terminator is written at the next destination byte if the counter expires first.
- `copy_string_pad_zeros`: Copies bytes from a source to a destination up to a specified count or until a null terminator is found, then fills any remaining bytes in the count with zeros.
- `multiply_32_bit_values`: Computes the full 64-bit product of two 32-bit values using the cross terms of their 16-bit halves.
- `call_library_function`: Calls a library function using a pointer from a stack-based structure and stores the result in a global variable.
- `process_window_data`: Retrieves data from a nested structure through multiple pointer dereferences and updates a global table with the results.
- `tiny_move_4`: Small routine of 1 instruction that copies d0 to d5.
- `perform_signed_division`: The routine reads two signed inputs, flips the sign flag based on their signs, calls another routine and optionally negates its result, then combines that result with the second input into a 32-bit value.
- `prepare_signed_operands`: Checks the signs of two registers and negates them if necessary before calling another routine.
- `call_and_return_concatenated`: The routine calls another routine and returns a 64-bit value formed by concatenating the original D1 contents with the value left in D1 by the call.
- `recursive_call`: The routine calls another routine and then returns.
- `perform_word_math`: Performs complex arithmetic involving word swapping, doubling, and conditional subtraction based on input values.
- `swap_and_rotate_words`: Swaps the high and low words of a value, then repeatedly doubles a pair of words while propagating carry and performing conditional subtractions fifteen times.
- `execute_short_sequence`: A short routine consisting of fifteen instructions that calls two other routines to increment values and check structure flags.
- `increment_and_copy_byte`: Increments a value at a pointer, copies a byte from an offset of a register to a destination, and performs bitwise masking before branching.
- `iterate_memory_range`: Links the frame pointer with a local area of 0 bytes, saves a2 onto the stack, loads an address from a global variable minus 21430, copies that address to a2, copies a2 to a0, increments a2 by 22, pushes a0 onto the stack, calls another routine, adjusts the stack pointer, loads another address from a global variable minus 20990 into a0, compares a2 with a0, and branches if a2 is less than a0.
- `initialize_and_test`: Initializes a register with zero, loads a pointer from a structure, and branches to address 27342 if the loaded value is not zero.
- `update_structure_fields_3`: Tests a byte at offset 12 of the structure in a2, and if it is zero, branches to address 27342.
- `check_structure_flag`: Saves registers, updates a global variable with a local address, and branches based on a bit test in a structure.
- `process_structure_data_2`: Performs complex conditional logic involving pointer arithmetic, bitwise flag manipulation, and recursive calls to manage data structures.
- `clear_structure_fields`: Compares a word at an offset from a pointer to a specific value and branches if they are not equal.
- `process_structure_data`: Modifies fields within a structure, updates a pointer, and performs bitwise operations on a byte based on conditional checks.
- `update_pointer_and_byte`: Updates a pointer and a value in a table, sets a bit in a byte, and writes a byte from a register to the memory location pointed to by the updated pointer.
- `initialize_structure`: Initializes a structure by clearing its first three longwords and setting a byte at offset 12 to zero, then returns a pointer to the structure.
- `branch_to_previous_location`: Unconditionally branches to an earlier location in the code without performing any other operations.
- `clear_memory_locations`: Clears multiple memory locations pointed to by a register and then branches back to an earlier location without performing any other operations.
- `update_parameter_structure`: Calls a routine and modifies various fields within a structure based on the returned value.
- `modify_memory_and_call`: This routine writes a word and a bit to a memory location, moves a long value to an offset, calls another routine, and then modifies a byte in memory based on a comparison.
- `setup_and_branch`: Sets up stack frame, moves data from a global table to a register, and branches to another location without calling any functions.
- `process_linked_list`: Traverses a linked list structure pointed to by a2, calling a function with the current node and its next pointer as arguments, then updates the current pointer to the next node until reaching a null pointer.
- `store_pointer_to_list`: Calls a routine to obtain a pointer, then stores a value and a new pointer into a linked structure.
- `move_and_offset_pointer`: Moves a longword from an offset of a register to a pointer, updates a table entry, and performs an addition on a register before branching.
- `forward_parameter_field`: The routine forwards the second field of its parameter structure to another routine and then returns.
- `setup_and_branch_2`: Sets up registers and memory locations, loads a pointer from a global variable, and branches to another location without performing any other operations.
- `validate_pointer_chain`: Checks if a pointer chain is valid by comparing addresses and following links until a null pointer is found, returning -1 if the chain is broken or 0 if it's valid.
- `copy_pointer_value`: Copies a value from a memory location pointed to by a2 into a memory location pointed to by a3, but only if a3 is not zero.
- `process_linked_list_node`: Moves data from a structure to a global variable, calculates a value based on the structure's contents, calls a function with calculated parameters, and adjusts the stack pointer before branching back.
- `validate_table_index`: Checks if an index is within bounds and if a value at a scaled table offset is non-zero, then recursively calls itself.
- `execute_scaled_call`: Multiplies a word by six, uses the result to push a value from a table onto the stack, and calls another routine.
- `clear_d0_and_branch`: Clears the D0 register and performs a short branch.
- `handle_io_operation`: Calls an I/O function and checks its result, then calls another function if the result is non-zero, and finally stores a value in a global variable before returning.
- `initialize_and_branch_3`: Sets a register to zero and then branches unconditionally to another location, effectively acting as a no-op with a jump.
- `process_flag_and_library`: This routine performs a bitwise check on a word and calls a library function, which may trigger a conditional call to another routine.
- `test_and_set_flag`: Performs a bitwise AND on a word and, if the result is non-zero, stores a constant in a global variable.
- `process_io_result`: Evaluates a routine result and, if it is negative, calls another routine to update a global variable.
- `move_and_branch_2`: Moves the contents of a long register into a data register and then performs a short branch to another location.
- `call_library_function_2`: Calls a library routine and, if a specific bit is set in the return value, conditionally calls another routine.
- `branch_after_call`: Calls another routine and then performs a short branch.
- `execute_write_sequence`: Calls a function via a pointer to process a global variable and then executes two subsequent routine calls.
- `execute_indirect_functions`: Checks a global pointer and, if non-zero, executes the routine pointed to by that address, followed by another indirect function call.
- `traverse_and_clear_linked_list`: Validates an index against a table and, if valid, recursively calls another routine through a pointer found in the table before clearing the entry by setting it to zero.
- `call_library_vector_18`: Library stub: loads a library base from a global variable and calls the library function at offset minus 18 of that base, returning its result to the caller.
- `call_library_vector_6`: Library stub: loads a library base from a global variable and calls the library function at offset minus 6 of that base, returning its result to the caller.
- `call_library_vector_12`: Library stub: loads a library base from a global variable and calls the library function at offset minus 12 of that base, returning its result to the caller.
- `call_close_indirect`: Calls a routine through an indirect pointer located within a table.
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
- `execute_indirect_function_2`: Retrieves a function pointer from a nested table structure using an offset from a base address and executes it.
- `call_read`: Wrapper that calls the dos library function Read and returns its result to the caller.
- `call_seek`: Wrapper that calls the dos library function Seek and returns its result to the caller.
- `call_seek_2`: Wrapper that calls the dos library function Seek and returns its result to the caller.
- `call_un_load_seg`: Wrapper that calls the dos library function UnLoadSeg and returns its result to the caller.
- `call_un_lock`: Wrapper that calls the dos library function UnLock and returns its result to the caller.
- `call_un_lock_2`: Wrapper that calls the dos library function UnLock and returns its result to the caller.
- `execute_indirect_function_pointer`: Fetches a function pointer from a nested structure within a global data block and executes it.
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
- `execute_indirect_function_pointer_2`: Retrieves a function pointer from a nested structure within a table and executes it.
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

### TV Sports Basketball (1990)(Cinemaware)[cr PNA][a3](Disk 1 of 2).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### TV Sports Basketball (1990)(Cinemaware)[cr PNA][a3](Disk 2 of 2).adf:bootblock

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

- `setup_copper_and_clear_memory`: Opens a library through the exec base, copies a table of words into a block of memory and clears a 1920-byte region.
- `service_pending_interrupt_flags`: Tests an interrupt flag bit and, when it is set, checks a second interrupt request bit and calls up to three helper routines.
- `write_next_table_entry`: Reads the byte at the current table pointer, wrapping the pointer back to a base address when its value is negative.
- `build_frame_copper_list`: Computes per-frame display geometry from state fields and fills a copper-style list of word pairs in memory.
- `program_hardware_copy_block`: Waits until a hardware busy bit clears, then writes control words and address pointers into hardware registers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant_2`: Returns the constant -1 in d0 to the caller without any other effect.
- `call_library_vector_144`: Library stub: loads a library base from a global variable and calls the library function at offset minus 144 of that base, returning its result to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `execute_indirect_calls`: Calls two different routines through pointers stored in memory.
- `modify_byte_via_offset`: Decrements a value from a memory location, shifts it left by one bit, and stores the result back into a different memory location.
- `update_sprite_attribute_table`: Iterates through a range of memory to update or duplicate sprite or object attribute data, including updating or clearing associated word-sized or byte-sized metadata or secondary attribute buffers.
- `initialize_memory_blocks`: Sets several global variables or memory locations to specific values and clears a series of byte-sized memory locations using a loop.
- `clear_memory_blocks`: Clears or zeros out a series of word-sized memory locations using a loop.
- `update_memory_tables`: Copies word-sized values from a source table to a destination table, using an offset or a value from a global variable to determine the source address.
- `initialize_grid_table`: Initializes a two-dimensional grid table by copying byte values from one memory location to another, clearing corresponding entries in a second table, and incrementing counters until reaching predefined limits.
- `initialize_string_buffer`: Allocates a memory buffer and initializes it with a specific header, then updates several global state pointers and flags.
- `move_data_register`: Copies the contents of one data register to another.
- `process_callback_list`: Iterates through a list of function pointers and executes them, followed by a routine that passes a calculated size or pointer to another function.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `manage_game_state_transitions`: Resets a large block of global state variables and counters before executing a sequence of state-dependent function pointers.
- `update_sprite_attributes`: Iterates through a table of object descriptors to modify specific attribute bytes, such as color and flags, and calls a routine to update the display or position.
- `calculate_offset_from_byte`: Extracts a byte from a word and compares it against a series of constants to calculate a subtraction-based offset.
- `perform_no_operation`: This routine is empty and performs no actions.
- `perform_no_operation_2`: This routine is empty and contains only instructions that perform no operation.
- `check_value_range`: Compares a value in a register against a series of constants and returns a calculated offset if no match is found.
- `nop_padding_sequence`: This routine is empty and consists of two instructions that perform no operation.
- `clear_global_byte`: stores a zero byte into a global variable.
- `update_global_pointers`: executes a function pointer and then copies values from a table or structure into several global variables.
- `call_subroutines`: calls two subroutines via pointers, passing zero as an argument to the first one.
- `update_state_counters`: Increments or decrements several global short integers based on nested conditional checks.
- `set_conditional_values`: sets certain global bytes or words based on the value of a parameter and then executes a function pointer.
- `update_sprite_attributes_2`: Sets certain global words, then enters a loop that calls another routine and updates a global word with a modulo-reduced value.
- `call_with_table_value`: executes a function pointer using a value retrieved from a table.
- `reset_and_configure_game_state`: Initializes a table with a constant value and resets several state-related flags or counters.
- `initialize_and_update`: Checks a word value at offset -19426 of a4, branches if zero, otherwise calls a routine with specific parameters and clears the checked value.
- `setup_and_execute`: Clears a word on the stack, moves a constant value to the stack, calls a routine with that parameter, adds to the stack pointer, clears another word on the stack, calls a second routine, adjusts the stack pointer, and then branches unconditionally.
- `setup_and_dispatch`: Initializes several values on the stack, calls multiple routines with different parameters, and then uses a lookup table to determine a jump target based on a counter value.
- `fill_array_with_parameter`: executes a function pointer and then loops to assign a parameter value and a constant to a table.
- `update_structure_offset`: Copies a word from a structure to a memory location, then checks a value in that structure to determine whether to increment a field by a constant and store the result back, or simply copy a word to a different offset within the same structure.
- `update_entity_attribute_loop`: Iterates through a range of an array to update a memory-mapped attribute or pointer, and if a certain condition is met, updates a secondary table and calls two function pointers with a new coordinate or state.
- `transform_data_table`: iterates through a nested loop to scale values from one table and store them in another.
- `process_state_transition_index`: Evaluates an input index against a table of values and executes specific logic branches based on the result.
- `copy_table_entry`: Copies a word from a table into a destination location using an index derived from another table.
- `frag_cmpi_bne_jsr_moveq_bra`: Short code fragment that compares the memory at an offset from a4 with 17, then branches if the last result was not zero, then calls handle_and_update_counter, then loads 8 into d0, then jumps to another point in the code.
- `process_selection_logic_2`: Checks a word at an offset in a structure, retrieves a byte from a table using an index derived from another word in the structure, and calls three different routines to modify bytes and handle selection logic.
- `process_selection_logic`: Calls two different indirect functions, compares values from a global variable, and clears two specific words in a global structure if a comparison condition is met.
- `frag_moveq_bra`: Short code fragment that loads 8 into d0, then jumps to another point in the code.
- `process_selection_update`: Fetches a byte from a lookup table based on a decremented counter, stores it to another location, updates a counter value with fixed parameters, and then sets several flags in memory.
- `reset_sprite_attributes`: Sets specific hardware registers to predefined values, initializes a counter, and clears sprite attribute flags while incrementing the counter until reaching a maximum value.
- `calculate_and_loop`: Loads a word value from offset -20056 of a4, subtracts 32, extends to long, divides by 8, stores the result at offset -2 of a5.
- `increment_and_compare`: Compares a word value with a constant, branches if greater or equal, otherwise updates the value and copies it to another memory location.
- `empty_c_function_6`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `calculate_sprite_position`: Calls two functions to retrieve position data, performs arithmetic operations on the results, and then calls another function with calculated parameters including a precomputed value.
- `search_table_for_pattern`: iterates through a table to find a specific pattern or value, returning a calculated index or pointer.
- `empty_c_function_7`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `update_counter_value`: Loads a byte from a table using a counter value as index, stores it as a word in memory, and branches to another routine if the loaded value is non-zero.
- `pop_ten_longs_from_stack`: Pops ten 32-bit values sequentially off the stack pointed to by a0, discarding each into d0, then copies the last popped value from d0 back into d0 as a no-op before falling through.
- `execute_until_zero`: executes a function pointer repeatedly while certain global shorts are non-zero, then executes two more function pointers.
- `process_scaled_table_entries`: Performs several initial calls, then enters a loop that reads a byte from a table at offset -31368 of a4, performs multiple calculations involving multiplication by 34 and addition of various constants to determine indices, and calls a routine multiple times with these calculated values.
- `parse_string_delimiters`: Searches through a buffer for a specific character and replaces a delimiter character with a null terminator.
- `handle_and_update_counter`: Links the frame pointer with a local area of 0 bytes, loads a word value from offset -19988 of a4 into a register, extends it to a long, and branches to another address.
- `update_counters`: Loads a byte from offset -19262 of the data segment, extends it to a word, pushes that value onto the stack, calls a library routine with that value, adjusts the stack pointer by adding 2, loads a byte from offset -19258 of the data segment into d1, compares d1 with d0, and if d1 is less than or equal to d0, branches to address 2462.
- `calculate_and_store_value`: Loads a word from offset -20052 of the data segment into d0, subtracts 3 from it, multiplies the result by 180, and stores the final value in a word at offset -17848 of the data segment.
- `jump_table_lookup`: Compares a long value with four, branches to address 3628 if the comparison fails, shifts the value left by one bit, uses it as an index into a table, and jumps to an address calculated from the table entry.
- `call_other_routine`: Calls another routine and then returns immediately without modifying any registers or memory.
- `process_render_loop`: Processes a loop that calls rendering functions with calculated parameters based on a counter value, then updates structure offsets and returns.
- `process_counter`: Processes a counter value by multiplying and adding constants, then stores the result in memory and continues looping until reaching a maximum.
- `process_and_loop`: Processes a counter value by multiplying and adding constants, then stores the result in memory and continues looping until reaching a maximum limit.
- `copy_player_sprite_attributes`: Copies sprite attribute data from a source table to a destination buffer using nested loops to duplicate specific byte sequences.
- `search_byte_table`: Iterates through a table to find a specific byte and returns a signed value based on its position or presence.
- `decrement_and_branch_4`: This routine compares a word against a constant, and if the value is not lower than three, subtracts four from it and branches to another location.
- `fetch_conditional_word`: Compares a value against a bitmask in a byte and returns a word from a table if the condition is met.
- `nop_padding_sequence_2`: This routine is empty and consists only of two no-operation instructions.
- `fetch_indexed_word`: Compares a register to a constant, shifts the register, and uses it to load a word from a table.
- `fetch_word_from_offset`: Loads a two-byte value from a memory location calculated by subtracting four from a value held in a register.
- `check_and_update_counter`: Links a5 with a stack frame of size 65528, compares a word value at offset -19128 of a4 with 3, branches if less than or equal.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `update_counter_and_check`: Checks a word value against a constant, increments another word value if they match, then compares that incremented value with another constant to determine further execution.
- `update_collision_flag`: Reads a word from memory, uses it as an index to access another memory location, performs an exclusive OR operation with a stored value, and updates the memory location with the result.
- `process_state_transition_logic`: Evaluates conditional flags and table values to manage state transitions, updating various global pointers and counters.
- `calculate_bit_offset_and_index`: Subtracts a constant from an input value to determine a byte index and a bit position within that byte.
- `update_buffer_offset`: Updates a global variable or pointer offset based on a calculated value and checks it against certain bounds.
- `update_index_and_clamp_value`: Updates a global index by scanning a table for duplicate adjacent values, then clamps a secondary global value within a fixed range.
- `update_global_values`: Copies several dwords or words from a source table or pointer-based memory to a set of global variables and clears two or certain global variables to zero or one.
- `call_with_calculated_offset`: Adds a parameter to a value from a global variable, uses the low word of that sum as an index into a table to read a byte, multiplies it by four, adds the high word of the parameter, and calls the function pointer obtained from another global variable with the parameter and that computed value, then returns.
- `update_pointer_and_state`: Updates a pointer or a global word with a value from another memory location and conditionally sets certain global words based on a parameter.
- `clear_memory_and_assign`: Clears a range of bytes in a memory block, then calls another routine and stores its return value into a global variable.
- `execute_multiple_calls`: Executes a sequence of function calls, some of which pass a value retrieved from a global table or pointer-based memory.
- `set_constant_recursively`: Writes a constant value to a memory location and calls another routine recursively if a certain condition is met.
- `conditional_function_execution`: Calls a function, then checks if two global shorts are non-zero before calling another function that writes a constant to a memory location and passing a value from a global variable.
- `execute_set_constant`: Executes a function call, then calls another function to write a constant value to a global memory location, followed by a final function call.
- `empty_c_function_4`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `update_table_with_parameter`: Calls another routine with a constant, then performs a series of word-sized copies between a table and a global variable.
- `process_game_state`: Checks specific word values in a structure and clears them if they equal 64, then calls rendering functions with calculated parameters based on those values and other data from memory.
- `handle_series_state`: Loads a word value from memory, tests it against specific constants, and calls rendering functions with calculated parameters based on the comparison results.
- `call_hardware_with_string`: Pushes several values onto the stack including a string address and calls a hardware function, then cleans up the stack and branches to another location.
- `calculate_and_render`: Calculates a value based on input parameters, performs arithmetic operations to determine a final value, and calls hardware functions to render objects with calculated coordinates.
- `calculate_and_render_same`: Performs identical calculations and hardware function calls as routine R8, using the same input parameters and processing logic.
- `conditional_decrement`: Tests a long register d0, branches to an address if zero.
- `call_hardware_function`: Pushes a word value onto the stack, calls a hardware function, removes the pushed value from the stack, and returns immediately.
- `frag_link_move_cmp_bls_bra`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to d0, then compares d0 with the memory at an offset from a5, then branches if the comparison was lower or same (unsigned), then copies 30 to the memory at an offset from a5, then copies 25 to the memory at an offset from a5, then jumps to another point in the code.
- `update_structure_parameters_and_call`: Stores two 16-bit values into a structure at offsets negative 2 and negative 4 from a5, then performs three consecutive calls to indirect functions using values from that structure and other global memory locations.
- `update_status_byte`: Multiplies a word from a structure by 34 to index into a table, calls an indirect routine, and if a specific global word equals 1, calculates a new index and stores a byte in a table.
- `call_indirect_routines`: Pushes several values onto the stack to call an indirect routine, then checks a word at offset 10 of a structure and calls another indirect routine if that word is not zero.
- `add_and_call_routine`: Compares a global word to a constant, and if not equal, calculates a sum from three different sources and calls an indirect function with that sum twice before returning a value from a structure.
- `frag_link_move_bra`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to the memory at an offset from a5, then jumps to another point in the code.
- `update_tile_index_byte`: Compares a word at an offset from a5 with ten, and if not less than ten, calculates an index by adding values from a5 and a4, then stores a decremented byte into a table using that index.
- `update_tile_and_trigger_event`: Updates a tile state in a global array and reads four consecutive bytes from a tile data table into a structure.
- `validate_and_update_tile_state`: Compares a byte from a structure against a value in a table, then updates a status field in the structure and writes a value to a global array based on a calculated index.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `update_tile_data_and_loop`: Calculates an index into a table to write a byte, calls another routine twice to update a value in a structure, calls a third routine using a calculated address, and then enters a loop that reads bytes from a memory-mapped table to update several fields in a structure until a counter reaches a limit.
- `clear_and_set_memory_table`: Saves registers, enters a loop to clear eight 16-bit words in a table at an offset, and then conditionally enters a second loop to either set those words to a specific value or a different value based on input parameters.
- `frag_tst_beq_move_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then copies 4 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_clr_move_bra`: Short code fragment that clears the memory at an offset from a5, then copies 7 to the memory at an offset from a4, then copies the memory at an offset from a5 to the memory at an offset from a5, then jumps to another point in the code.
- `fill_memory_table`: Calculates an offset using a word from a structure and a value from another structure, then enters a loop that writes the value 249 to eight consecutive 16-bit words in a table.
- `update_buffer_from_table`: Clears a local buffer, then iterates through a range, reading values from a table and incrementing a byte in a buffer based on certain comparison logic.
- `compare_series_data_2`: Compares byte values from two tables using counter values as indices, stores the counter values in memory if the first is less than or equal.
- `setup_and_call`: Moves word values from offsets -17782 and -17780 of a4 to offset -2 and -4 of a5 respectively.
- `compare_series_data`: Compares byte values from two tables using counter values as indices, stores the counter values in memory if the first is less than or equal to the second, then returns.
- `update_series_data`: Updates series win data and calls rendering functions based on game state, then returns the current series index.
- `process_and_call_functions`: Processes two counter values through lookup tables to retrieve memory addresses, calls functions with various parameters including strings and calculated values, then performs arithmetic operations before branching.
- `update_data_structures`: Performs several memory operations and conditional writes to a destination based on input parameters and a global value.
- `branch_to_offset_2`: Performs a relative branch to another location.
- `fetch_and_store_values`: Retrieves three values from a source using specific offsets and stores them into a single destination location.
- `perform_conditional_memory_operations`: Calls a function to check a condition and, if successful, performs several memory operations using different offsets and values via a function pointer.
- `copy_buffer_with_offset`: Copies dwords from a pointer-based table, calls another routine, and conditionally writes incremented bytes to a calculated memory offset.
- `accumulate_table_values`: Iterates through a nested loop to add values from one table into another table at calculated offsets.
- `update_table_with_max_value`: Iterates through a loop to compare values in a table and updates a global table with a new value if it is larger.
- `parse_and_copy_data`: Copies several values from a table to local variables, searches a buffer for delimiters, and performs conditional memory operations if a condition is met.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `find_marker_and_call`: Iterates through a table until a specific byte value is found, then calls another routine multiple times using the discovered offset or an incremented offset.
- `populate_buffer_from_table`: If a certain condition is met, copies bytes from a table into a destination buffer using an offset, or otherwise checks a table and updates a local counter.
- `swap_array_elements`: Searches a table for a matching value and swaps two adjacent elements in that table if a certain condition is met.
- `map_buffer_indices`: Iterates through a buffer and, if a certain byte is non-zero, copies a byte from a source table to a destination table at a calculated offset.
- `empty_c_function_5`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `empty_c_function_8`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `initialize_and_reorder_pixel_buffer`: Clears a secondary buffer and reorders pixel-related data into two separate destination tables based on whether a value is below or above a specific threshold.
- `compare_and_recurse_table`: Iterates through a table and calls another routine if certain adjacent or nearby values in the table match.
- `compare_table_elements`: Compares two word-sized values from a table and calls another routine based on whether the values are equal or follow a specific order.
- `calculate_index_offsets_and_reorder_table`: This routine clears a counter array, then iterates through a range of indices to compare values in a table and increment counters if certain conditions are met.
- `swap_table_values`: Reads two word-sized values from a table and writes them back to a different index in the same table, effectively swapping or overwriting values.
- `update_table_with_sum`: Calculates the sum of two short values from a table and passes this sum, along with a pointer and a constant, to a series of called subroutines.
- `process_pixel_value_differences`: Clears a memory buffer and iterates through a table of byte values, comparing adjacent bytes and updating or decrementing values in separate memory areas based on the comparison results and a call to another routine.
- `find_matching_differences`: Iterates through a table and compares two values, storing an index and a difference into a destination table if a match is found.
- `unknown_routine`: The routine contains eighteen instructions but no specific logic is provided.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_subroutine`: Performs a word-sized subroutine call to another routine.
- `call_subroutine_at_offset`: Performs a word-sized branch with link to a specific address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_movem_rts`: Short code fragment that copies an address to a fixed memory address, then copies several registers to or from memory, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_library_vector_144_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 144 of that base, returning its result to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_and_btst_beq_rts`: Short code fragment that copies a fixed memory address to d1, then masks d1 with a fixed memory address, then tests bit 4 of d1, then branches if the last result was zero, then copies an indexed entry from a0 to d3, then returns.

### paranoimia#unpacked

- `setup_copper_and_clear_memory_2`: Opens a library through the exec base, copies a table of words into a block of memory and clears a 1920-byte region.
- `write_next_table_entry_2`: Reads a byte from a pointer, wraps the pointer to a base address if the value is negative, stores a word built from that byte and a constant into a table, and advances the pointer by four.
- `build_frame_copper_list_2`: Computes per-frame display geometry from state fields and fills a copper-style list of word pairs in memory.
- `update_copper_and_refresh_display`: Tests bit 14 of the custom chip's vertical beamstart register and returns if set.

### TV Sports Basketball (1990)(Cinemaware)[cr PNA][a3](Disk 2 of 2).adf:Fluff.BOLT (raw code file, load address unknown)

- `clear_and_set_byte_values`: Clears a byte at a calculated memory location and sets another byte to a specific value based on a conditional check, then returns immediately.
- `clear_memory_and_reset_hardware`: Loops d0 times writing a zero word through a0 and incrementing a0 each iteration.
