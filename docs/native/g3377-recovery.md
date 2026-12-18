# Game 3377 (diamond fever v1.81 (1999)(brainwave dezign)[wb]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03377). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 38 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 20 of 20 units identical (bytes and relocations), 5 raw-word lines |
| Functions named and described | pass, 696 of 696 named (0 author symbols), 696 of 696 described (330 by rule, 224 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 962 of 962 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 13664 of 13664 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 124749 |
| code | 45060 |
| data | 180438 |
| padding | 10201 |
| unused | 540672 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Ask | 2 | 183 | 5 |
| type | 2 | 434 | 12 |
| endcli | 2 | 208 | 2 |
| echo | 2 | 241 | 10 |
| Execute | 1 | 1343 | 33 |
| EndIf | 1 | 2 | 1 |
| If | 2 | 480 | 17 |
| IconX | 2 | 404 | 8 |
| LoadWB | 12 | 535 | 30 |
| Disk-Validator | 1 | 386 | 1 |
| d | 1 | 3 | 1 |
| Diamond Fever v1.81 (1999)(Brainwave Dezign)[WB].adf:diamondfever | 1 | 1338 | 47 |
| mathtrans.library | 17 | 848 | 106 |
| icon.library | 10 | 1421 | 110 |
| info.library | 25 | 3000 | 181 |
| version.library | 2 | 41 | 7 |
| diskfont.library | 15 | 1040 | 76 |
| Diamond Fever v1.81 (1999)(Brainwave Dezign)[WB].adf:Execute | 1 | 1343 | 40 |
| Diamond Fever v1.81 (1999)(Brainwave Dezign)[WB].adf:IconX | 2 | 404 | 8 |
| Diamond Fever v1.81 (1999)(Brainwave Dezign)[WB].adf:bootblock | 1 | 10 | 1 |

## Cases handled

- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 immediate

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Ask

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_node_and_query_state`: Stores a self-referential pointer computed from a1 and d1 at offset 0 of the structure in a1, stores another derived pointer at offset 328, and clears the longword at offset 588.
- `check_flag_and_call_twice`: Tests a longword at offset 0 of the table indexed by the value in a1 through a0; if nonzero, calls a routine via a5 twice with different parameters (one using offset 236 of a4 and one using offset 244), then tests the result and loops back or branches based on whether it is zero.
- `check_flag_set_state_delay`: Reads a 32-bit index at offset 328 of the structure in a1, shifts it left by two, and tests the corresponding longword entry in the table pointed to by a0; if non-zero, stores the value 5 into offset 588 of that structure.

### type

- `find_max_and_prepare_buffer_2`: Walks a linked list of entries starting from a global pointer at offset 356, tracking the maximum value found in a field at offset 4 of each node.
- `frag_move_bra_2`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_level_resources`: Initializes a level structure pointed to by a1 by computing its index, clearing counters at offsets 208 and 212, then repeatedly calls a resource-loading function (via a5) with type code 232 (232) to load graphics or data resources for the level.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `compute_sprite_offset_and_dispatch`: Computes an index by shifting a longword at offset 224 of the structure in a1 left by 2 and adding the value at offset 228, reads a byte from a table indexed by that result into d2, then loads a pointer from offset 576 of a4 into a3 and shifts it right by 2.
- `compute_sprite_index_and_dispatch`: Computes an index by shifting the longword at offset 220 of a1 left by 2 and adding the value at offset 224 of a1, then reads a byte from that index into a0.
- `increment_counter_and_check_limits`: Increments a counter at offset 224 of the structure in a1, compares it against a byte value from a table indexed by offset 220, then conditionally sets flags at offsets 212 and 612 based on entries at offsets 16 and 20 of another table, calls a routine via a5 with size 232 when both flags are set, stores 20 at offset 632, and performs further conditional calls.
- `initialize_level_data`: Sets a global flag at offset 616 of the structure in a2 to 1, then repeatedly calls a routine through a5 with size 232 and various source pointers from offsets within the a2 structure.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_move_movea_jsr_jmp`: Short code fragment that copies 232 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.

### endcli

- `find_max_and_prepare_buffer_3`: Walks a linked list of entries starting from a table at offset 356 of the structure in a2, tracking the maximum value found at each entry's indexed field.
- `frag_move_bra_3`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### echo

- `find_max_and_prepare_buffer_4`: Walks a linked list of entries starting from a table at offset 356 of the structure in a2, tracking the maximum value found at an indexed field across all nodes.
- `frag_move_bra_4`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `compute_scroll_viewport_bounds_2`: Reads node data indexed by the value at offset 0 of the structure in a1, queries two properties via callback IDs 340 and 348, and stores results into the viewport bounds fields (offsets 328 through 344) of that structure.
- `compute_scroll_viewport_bounds`: Reads node data indexed by the value at offset 0 of the structure in a1, queries two properties via callback IDs 340 and 348, and stores results into offsets 328, 332, and 336 of that structure.
- `frag_move_bra_5`: Short code fragment that copies the memory at an offset from a1 to d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `advance_scroll_viewport_index`: Sets a counter at offset 328 of the structure in a1 to one, then checks whether the entry indexed by the value at offset 0 of that structure (multiplied by four) has a nonzero field at offset 12 of the table in a0 and whether offset 332 is also nonzero; if either check fails it copies the value from offset 336 into offset 332.
- `frag_move_bra_6`: Short code fragment that copies the memory at an offset from a1 to d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `process_indexed_entries_with_callback`: Copies a value from offset 336 of the structure in a1 to offsets 332 and 340, then reads a counter from offset 328 into d1.
- `frag_move_lsl_tst_bne_moveq_movea_jsr_b`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was not zero, then loads 10 into d1, then copies 352 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `conditionally_invoke_callbacks_via`: Tests a long at offset 584 of the structure in a2; if zero, skips ahead.

### Execute

- `initialize_command_execution_environment`: Allocates and initializes a data structure for command processing by populating it with function pointers and clearing internal buffers.
- `process_key_directive_command`: Reads an input line into a buffer, parses it as a KEY directive, then based on the parsed command type either opens and reads a file (cases 0-1), appends data to a parameter table at offset 800 of the structure (cases 2-3), or stores a single byte value at offsets 12 through 15 of the structure (cases 4-7).
- `process_input_buffer`: Iterates through input characters, comparing them against boundary values and updating a data structure.
- `read_input_line_into_buffer`: Allocates an 80-byte buffer at offset 120 of the structure in a3 via library calls for memory allocation and file reading.
- `check_single_char_string_length`: Calculates the length of a null-terminated string and, if the length is exactly one, returns a byte from a table at offset 120 of a structure passed via a pointer in a3.
- `initialize_and_branch_to_shared`: Sets up a stack frame, saves registers d2, d4-d7, a2-a3, and a6 on the stack, loads argument pointers from offsets 8 (into a3) and 12 (into a0), reads a long from offset 16 into d0, and zeroes local variables at offsets -24 and -28 as well as registers d0, d1, and d4.
- `clear_buffer_check_input_device`: Clears a byte buffer by writing the low byte of d1 into each element pointed to by a0 for d0 iterations, then opens intuition.library via the pointer at offset 4 of the structure in a3 and queries the input device type.
- `process_input_event_dispatch`: Checks whether a stored event type at offset 12 of the structure in a3 matches a global value in d7, then opens two libraries via function pointers from offset 4 of that structure to retrieve identifiers.
- `frag_jsr_move_moveq_tst_bne_bra`: Short code fragment that calls another routine, then copies d0 to d1, then loads 255 into d2, then calls another routine, then tests d6, then branches if the last result was not zero, then jumps to another point in the code.
- `process_key_via_gfx_library`: Increments a counter at d5 and displays an error message referencing a string about a key being too long if it exceeds 21, then stores the character in d7 as a byte at offset 120 of the structure in a3.
- `save_registers_and_call_helper_2`: Saves data register d0, two longwords from the stack frame at offsets 12 and 16 in a5, and address register a3 onto the stack, then calls another routine via bsr.
- `frag_moveq_move_cmp_bne_movea_jsr_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a3 to d0, then compares d7 with d0, then branches if the last result was not zero, then copies the memory at an offset from a3 to a6, then calls another routine, then copies d0 to d1, then calls another routine, then copies d0 to d7, then jumps to another point in the code.
- `frag_moveq_move_cmp_bne_tst_beq_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a3 to d0, then compares d0 with d7, then branches if the last result was not zero, then tests d4, then branches if the last result was zero, then loads 0 into d4, then jumps to another point in the code.
- `frag_tst_beq_moveq_cmp_bne_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then loads 34 into d0, then compares d7 with d0, then branches if the last result was not zero, then loads 2 into d0, then jumps to another point in the code.
- `check_asterisk_key_escape`: If d7 equals 42, reads a byte from one library in a3 and compares it with 69 ('E'); if equal, sets d7 to 27 (escape key code), otherwise falls through to the next routine.
- `frag_move_jsr_moveq_cmp_bne_bra`: Short code fragment that copies d7 to d0, then calls another routine, then loads 78 into d1, then compares d0 with d1, then branches if the last result was not zero, then loads 10 into d7, then jumps to another point in the code.
- `check_input_device_and_dispatch_key`: Compares d7 against constants 59, 32, and 61; if none match, pushes a local buffer address and two fields from offsets 12 and 16 of the structure in a5 along with d7 onto the stack and calls another routine, returning negative one if that call yields zero.
- `check_input_device_type_2`: Opens intuition.library via the library pointer at offset 4 of the structure in a3, retrieves the input device type with a library call, and stores the result in a global variable.
- `frag_tst_bne_moveq_cmp_jsr_move_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was not zero, then loads 61 into d0, then compares d7 with d0, then branches if the last result was not zero, then calls another routine, then copies d0 to d1, then calls another routine, then loads 254 into d0, then jumps to another point in the code.
- `frag_moveq_bra`: Short code fragment that loads 0 into d0, then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `compare_counter_against_limit_2`: Saves registers d5 through d7 and a2 through a3 on the stack, then loads four values from the saved frame at offsets 24, 28, 32, and 36.
- `store_and_increment`: Stores the byte from d0 at the address in a3 plus the offset in d5, then increments a value in a2 and returns.
- `frag_link_movem_movea_move_moveq_bra`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies the memory at an offset from a5 to a3, then copies the memory at an offset from a5 to d7, then copies the memory at an offset from a5 to a2, then loads 0 into d6, then jumps to another point in the code.
- `count_nonzero_bytes_with_callback`: Reads a byte from the address in a3 indexed by d6 into d0, pushes d0, a2, d7, and a value at offset 24 of a5 onto the stack, then calls another routine via bsr.
- `count_nonzero_bytes_in_block`: Increments a counter in d6 for each byte starting at the address in a3, skipping zero bytes via a backward branch that forms a loop.
- `execute_callback_pair`: Extracts a pointer from offset 4 of a structure, calls a routine at an offset within that pointer, and then calls a second routine using the original structure and a pointer located at offset 16.
- `execute_callback_pair_2`: Extracts a pointer from a structure and calls several different routines through pointers found at various offsets within that structure.
- `frag_movem_movea_jsr_move_moveq_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to a3, then copies a3 to a6, then calls another routine, then copies d0 to d1, then loads 0 into d2, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movea_movem_move_moveq_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies several registers to or from memory, then copies the memory at an offset from a7 to the memory at an offset from a0, then loads 0 into d0, then returns.
- `frag_move_bne_addq_movea_movem_rts`: Short code fragment that copies the memory at an offset from a7 to d0, then branches if the last result was not zero, then adds 1 to d0, then copies the memory at an offset from a7 to a0, then copies several registers to or from memory, then copies the memory at an offset from a0 to the memory at an offset from a7, then returns.
- `divide_with_sign_correction`: Tests the signs of the dividend in d0 and divisor in d1, negating either or both as needed so that both are positive before calling a normalized fixed-point divide routine.
- `normalize_fixed_point_divide`: The routine divides a 32-bit dividend in d0 by a 32-bit divisor in d1 using a normalized fixed-point method.

### EndIf

- `tiny_eor_rts`: Small routine of 2 instructions that exclusive-ors d0 into d0, then returns.

### If

- `find_max_and_prepare_buffer_5`: Walks a linked list of entries starting from a table at offset 356 of the structure in a2, tracking the maximum value found across all entries.
- `frag_move_bra_7`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_object_from_node_table`: Clears several fields at offsets 208 through 232 of the structure in a1, then repeatedly calls a helper routine to look up entries from a node table indexed by a counter.
- `frag_move_lsl_tst_beq_moveq_cmp_bgt_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then loads 10 into d2, then compares d2 with the memory at an offset from a2, then branches if the comparison was greater, then loads 255 into d1, then jumps to another point in the code.
- `frag_move_lsl_tst_beq_moveq_cmp_bgt_bra_2`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then loads 20 into d2, then compares d2 with the memory at an offset from a2, then branches if the comparison was greater, then loads 255 into d1, then jumps to another point in the code.
- `resolve_adjacent_node_handles`: Reads a slot index from the structure in a1, shifts it left by two, and searches three table entries at offsets 28, 24, and 20 of the array in a0 to find a non-zero adjacent node handle stored at offset 340.
- `check_node_type_and_store_result`: Queries node types at offsets 336, 340, and 344 of the structure in a1 using command 372, checks if they match type 36, and stores the result in offset 356.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_move_lsl_tst_beq_moveq_cmp_bne_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then loads 1 into d2, then compares d2 with the memory at an offset from a1, then branches if the last result was not zero, then loads 255 into d1, then jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_moveq_cmp_beq_tst_bne_bra`: Short code fragment that loads 1 into d1, then compares d1 with the memory at an offset from a1, then branches if the last result was zero, then tests the memory at an offset from a1, then branches if the last result was not zero, then loads 255 into d1, then jumps to another point in the code.
- `allocate_two_handles_for_slot`: Reads the slot index from the structure in a1, shifts it left by two, and checks the table entry at offset 36 of the array in a0; if zero it returns with d1 cleared.
- `query_node_and_dispatch_command_380`: Clears the flag at offset 328 of the structure in a1, then tests the word indexed by the value at offset 0 of that structure in a table pointed to by a0; if nonzero it sets the flag to all-ones and branches away.
- `query_resources_and_set_flags`: Repeatedly calls a routine via a5 with command code 380 to retrieve resource handles, storing results at offsets 600, 360, 368, and 364 of structures pointed to by a2 and a1.
- `query_resources_and_dispatch`: Calls through a5 with command code 380 using a handle from offset 216 of a2, storing the result at offset 600 of a2.
- `poll_input_and_process_game_state`: Loops calling a function pointer in a5 with command 20 to read an input value, storing it into a global variable at offset 600 of the structure in a2, repeating while the value equals 32.
- `poll_input_and_dispatch_actions`: Loops calling a function pointer in a5 with command 20 to read an input value, storing the result into a global variable at offset 600 of the structure in a2.

### IconX

- `run_command_with_template_options`: Program entry of 243 instructions that calls about eighteen Amiga library functions from the dos and icon libraries.
- `call_library_entry_point`: Calls one Amiga library function through the library base passed in as its only argument, then returns.
- `build_linked_entry_list`: Allocates a memory block through an Amiga library call, stores a count derived from register D0 in it, and walks a linked list of entries, allocating a node for each entry with a non-zero field and copying a value into it.
- `frag_movem_movea_lea_jsr_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to a3, then copies the memory at an offset from a7 to a0, then loads the address of the memory at an offset from a7 into a1, then loads the address of a location in the code into a2, then copies a fixed memory address to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `tiny_move_rts`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `copy_bytes_with_termination`: Copies bytes from one pointer to another until a zero byte is copied, then writes zero bytes to fill the rest of a count of positions.
- `append_zero_terminated_string`: Moves a0 forward to the terminating zero of the string it points to, then copies the bytes from a1 over that point, including the zero terminator, and returns.
- `compute_fixed_point_product`: The routine takes two 32-bit fixed-point values from registers and returns their product as a 32-bit fixed-point value.

### LoadWB

- `load_workbench_shell`: Allocates a 412-byte block for the shell state, opens dos.library (alerting with code an address on failure), and stores the library pointer in a global variable.
- `restore_patch_state`: Retrieves a pointer from a global structure and saves a parameter into a slot within a structure pointed to by that pointer.
- `start_tool_from_resident_tag`: Decodes the global string by XOR with a fixed key, allocates a 160-byte block, and calls a series of library functions to load and run a tool named by that string.
- `frag_movea_bra`: Short code fragment that copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to a0, then jumps to another point in the code.
- `build_linked_list_from_table`: Walks a table of pairs, allocating a 16-byte node for each entry, storing a looked-up value in the node and linking consecutive nodes through their first longword, and returns the head of the list or a partial list if an allocation or lookup fails.
- `call_library_vector_96`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_library_vector_132`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `call_library_vector_138`: Library stub: loads a library base from a global variable and calls the library function at offset minus 138 of that base, returning its result to the caller.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_294`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_366`: Library stub: loads a library base from a global variable and calls the library function at offset minus 366 of that base, returning its result to the caller.
- `call_library_vector_372`: Library stub: loads a library base from a global variable and calls the library function at offset minus 372 of that base, returning its result to the caller.
- `call_library_vector_384`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.
- `call_library_vector_414`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_420`: Library stub: loads a library base from a global variable and calls the library function at offset minus 420 of that base, returning its result to the caller.
- `call_library_vector_552`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_624`: Library stub: loads a library base from a global variable and calls the library function at offset minus 624 of that base, returning its result to the caller.
- `call_reschedule`: Library stub: loads its arguments and the exec library base, calls Reschedule and returns its result to the caller.
- `call_dispatch`: Library stub: loads its arguments and the exec library base, calls Dispatch and returns its result to the caller.
- `call_find_resident`: Library stub: loads its arguments and the exec library base, calls FindResident and returns its result to the caller.
- `call_forbid`: Library stub: loads its arguments and the exec library base, calls Forbid and returns its result to the caller.
- `call_permit`: Library stub: loads its arguments and the exec library base, calls Permit and returns its result to the caller.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_with_stack_argument_pointer`: Passes its two parameters on to another routine together with a pointer to a fixed offset in the caller's stack frame, then returns.
- `format_string_and_checksum_buffer`: Saves registers a2-a4/a6, retrieves three arguments from the stack, allocates a 140-byte buffer on the stack, then calls exec.RawDoFmt to format a string into that buffer using a callback routine.
- `tiny_move_rts_2`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `compare_buffer_against_template_bytes`: Checks whether a2 is minus one and returns if so, otherwise saves registers a0-a1, reads the byte at offset 20 of the structure pointed to by a2, and branches away if it is not 50.
- `frag_move_bra_8`: Short code fragment that copies 46 to the memory at an offset from a2, then copies 32 to the memory at an offset from a2 (4 times in a row), then jumps to another point in the code.
- `frag_movea_lea_tst_beq_cmpm_bne_bra`: Short code fragment that copies a2 to a0, then loads the address of a location in the code into a1, then tests the memory at a1, then branches if the last result was zero, then compares the memory at a1 (advancing a1) with the memory at a0 (advancing a0), then branches if the last result was not zero, then jumps to another point in the code.
- `frag_lea_movem_move_rts`: Short code fragment that loads the address of a location in the code into a2, then restores saved registers from the stack, then copies a location in the code to the stack, then returns.

### Disk-Validator

- `reset_grid_and_clear_tiles`: Initializes a grid-based game state by computing row indices, clearing tile entries to -1 in a loop bounded by a global counter, setting sentinel values (32 and -1) for boundary tracking, and building bitmask arrays with shift operations across multiple rows using nested loops.

### d

- `fall_through_entry`: Entry point part-way through straight-line code: runs three instructions (ori.b, ori.b, ori.b) and then falls through into the code that follows, with no return of its own.

### Diamond Fever v1.81 (1999)(Brainwave Dezign)[WB].adf:diamondfever

- `initialize_game_startup`: Saves the stack pointer, finds the current task and waits for a message if needed, then disables DMA by writing 15 to DMACON.
- `initialize_game_state_and_run`: Sets the level counter to 6, converts it to two ASCII digit characters stored at offsets 4812 and 4813, fills a score buffer with zeros, frees a sprite via the graphics library, brings a screen to front via intuition, then resets numerous global state variables including timers, flags, and grid coordinates.
- `check_global_state_and_update_flag`: Tests a global byte at an absolute address; if nonzero it returns immediately.
- `process_joy1_directional_input`: Reads joystick port 1 data from CIAA to detect directional input (up, down, left, right) and updates a two-bit state field in a global byte at offset 104.
- `process_state_machine_transitions`: Reads a global byte value, uses it to index into a table with a computed offset (value divided by 3 plus half the value times 12), then branches on the resulting state: handles states 36 and 255 by calling another routine, swaps two globals for state 2, resets counters for state 3, and for other low-nibble values calls helper routines and updates the global state accordingly.
- `decrement_countdown_timer`: Checks two global flags; if both conditions are met, it clears one flag, decrements a byte counter at offset 1a77, and when that counter reaches zero resets it to 1.
- `tiny_andi_lsr_rts`: Small routine of 3 instructions that masks d0 with 240, then shifts d0 right by 4, then returns.
- `load_color_palette_entry`: Computes an index from the value in d0 by adding 1, multiplying by 3, adding 2, and doubling, then copies a long word and a word from a source table at that offset into a destination buffer.
- `frag_movea_move_moveq_bsr_clr_rts`: Short code fragment that copies a fixed memory address to a6, then copies 296 to d2, then copies 240 to d3, then loads 22 into d4, then loads 14 into d5, then copies 193 to d0, then loads 17 into d1, then calls another routine, then clears a fixed memory address, then returns.
- `draw_sprite_by_index`: Stores the value in d0 as a byte into a global variable, then computes an offset by subtracting 1 from d0, multiplying by 24, and adding 1.
- `frag_movea_move_moveq_sub_bra`: Short code fragment that copies a fixed memory address to a6, then copies 141 to d2, then copies 243 to d3, then loads 125 into d4, then loads 8 into d5, then copies 248 to d1, then copies 125 to d0, then subtracts a fixed memory address from d0, then jumps to another point in the code.
- `frag_moveq_bra_2`: Short code fragment that loads 5 into d0, then jumps to another point in the code.
- `frag_moveq_bsr`: Short code fragment that loads 4 into d0, then calls another routine.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `increment_digit_string`: Increments a digit stored as an ASCII character in a global buffer at the index given by d0.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (addi.b) and then falls through into the code that follows, with no return of its own.
- `draw_counter_sprite`: Reads a byte from a global variable at offset 1a76, clamps it to a maximum of 6, multiplies by 10, then subtracts the result from 252 to compute an x-coordinate.
- `frag_lea_moveq_movea_bra`: Short code fragment that loads the address of a fixed memory address into a5, then loads 45 into d2, then loads 9 into d3, then copies a fixed memory address to a1, then jumps to another point in the code.
- `draw_sprites_with_string_data`: Loads a string address into a5, sets d2 to 244 and d3 to 197, loads a pointer from a global variable at offset 195E into a1, calls a drawing routine via bsr, then reads a byte from a global variable, multiplies it by 3 to compute an offset, adds 75 or 90 to that offset for two separate draw calls with color values 209 and 192 respectively.
- `read_joy1_direction`: Reads the JOY1DAT hardware register and tests individual bits to determine joystick direction.
- `open_window_capture_name`: Opens a window via intuition.OpenWindow, creates two graphical elements through a helper, then enters a keyboard-driven name entry loop reading joystick port data and fire button from CIAA_PRA to build an uppercase character buffer (up to 20 characters).
- `open_window_run_countdown`: Opens a window via the graphics library, then loops calling WaitTOF and three sub-routines for a number of frames stored in a global byte at offset 1a77, decrementing it each iteration.
- `draw_four_score_entries_and_name`: Loops 5 times (counter from 4 down to 0), each iteration computing an offset by multiplying the counter by 38, setting d2 to 57 and d3 to counter times 16 plus 93, then calls a string-drawing routine via a pointer loaded from a global at offset 195E; after the loop it draws a name string with d2 set to 276 and d3 to 9 using a pointer from offset 195A.
- `reset_state_copy_level_data`: Sets a state flag, clears four adjacent global bytes, copies 67 words from a level data table indexed by a byte counter into a working buffer, stores two more bytes from globals, then calls subroutines to draw sprites and load palette entries before branching onward.
- `fill_tile_grid_from_map`: Iterates over a 10-by-11 grid reading bytes from a map table at offset 1c64.
- `frag_movem_movea_move_jsr_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a0, then copies the memory at an offset from a0 to a0, then copies a fixed memory address to a1, then copies the memory at an offset from a1 to a1, then copies 202 to d6, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_movea_moveq_move_jsr_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a0, then copies the memory at an offset from a0 to a0, then copies the memory at an offset from a1 to a1, then loads 6 into d4, then loads 11 into d5, then copies 202 to d6, then calls another routine, then restores saved registers from the stack, then returns.
- `call_library_vector_552_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_552_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `compare_two_bitmaps`: Saves registers, loads two pointers from global variables at offsets 1956 and 195e, dereferences each at offset 50 to get bitmap data pointers, then calls a graphics library function at offset -552 with parameters including dimensions 30 by 3 and color value 202.
- `parse_string_draw_sprites`: Loops through a null-terminated string pointed to by a5, reading each byte.
- `call_set_pointer`: Library stub: loads its arguments and the intuition library base, calls SetPointer and returns its result to the caller.
- `frag_btst_beq_bsr_bne_bra`: Short code fragment that tests bit 7 of a fixed memory address, then branches if the last result was zero, then calls another routine, then tests bit 7 of a fixed memory address, then branches if the last result was not zero, then calls another routine, then tests bit 7 of a fixed memory address, then branches if the last result was zero, then jumps to another point in the code.
- `frag_movem_moveq_move_cmp_beq_dbra_rts`: Short code fragment that saves registers on the stack, then loads 3 into d2, then copies a fixed memory address to d0, then copies a fixed memory address to d1, then compares d1 with d0, then branches if the last result was zero, then loops back while counting down d2, then restores saved registers from the stack, then returns.
- `update_audio_dma_channel`: Checks a global flag and returns immediately if zero; otherwise toggles a channel index, computes an offset into the audio DMA registers at a fixed address, copies length, period, and volume from a source table entry into the appropriate audio channel slot, writes DMACON to start or stop DMA for that channel, and optionally sets a second frequency value when two global variables differ.
- `initialize_audio_channels_two_three`: Stops all DMA by writing 15 to DMACON, then configures audio channels 2 and 3 with length, period, and volume values from a source table and a global frequency variable, and re-enables DMA with the value 33292.
- `frag_move_cmpi_beq_dbra`: Short code fragment that copies 63 to d0, then copies d0 to a fixed memory address (2 times in a row), then compares d0 with 15, then branches if the last result was zero, then copies 10000 to d1, then loops back while counting down d1, then loops back while counting down d0.
- `frag_move_cmpi_beq_dbra_addi_bra_rts`: Short code fragment that copies 16 to d0, then copies d0 to a fixed memory address (2 times in a row), then compares d0 with 64, then branches if the last result was zero, then copies 10000 to d1, then loops back while counting down d1, then adds 1 to d0, then jumps to another point in the code, then returns.
- `decompress_run_length_data`: Reads a count byte from a source buffer pointed to by a2; if non-negative it copies that many bytes verbatim to destination pointers, and if negative it reads one byte and repeats it as a run-length-encoded fill.
- `frag_movea_move_jsr_rts_jmp`: Short code fragment that copies a fixed memory address to a6, then copies 1005 to d2, then calls another routine, then copies d0 to a fixed memory address, then returns, then copies a fixed memory address to a6, then copies a fixed memory address to d1, then jumps to another point in the code.
- `call_read`: Wrapper that calls the dos library function Read and returns its result to the caller.
- `frag_lea_movea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to a1, then copies 55334 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_move_jsr_beq_bsr_bra`: Short code fragment that copies 6276 to d1, then calls another routine, then branches if the last result was zero, then copies a fixed memory address to d2, then copies 13600 to d3, then calls another routine, then jumps to another point in the code.
- `open_and_read_scores_file`: Calls another routine to open a file; on success it stores the returned handle in a global variable, then calls the DOS Write function through a library base pointer to write 190 bytes from a buffer to that file.
- `load_resource_file_into_memory`: Calls a read subroutine, then reads four bytes into a global buffer at offset 1990 and compares them against the ASCII tag 'MRSO'. If the tag matches, it reads another four bytes as a 16-bit size, calls exec.AllocMem with that size and memory type 1, stores the returned pointer into a global variable at offset 1976, then reads additional data into the allocated buffer.
- `initialize_display_resources`: Copies four longs from a source buffer into a global table, sets a global variable to 256, loads 32 RGB palette entries via graphics.LoadRGB4, calls a decompression subroutine, then tail-calls exec.FreeMem.
- `poll_keyboard_move_sprite`: Reads the CIAA keyboard serial data register, inverts and rotates the byte to decode a scancode, then dispatches on it: sets or clears a flag when the decoded value is 85 or 86, writes to DMACON for values 80 and 81, toggles a global byte for values 82, 83 and 69, and sets direction-and-step counters for values 88 and 89.

### mathtrans.library

- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (illegal) and then falls through into the code that follows, with no return of its own.
- `frag_move_rts`: Short code fragment that copies a0 to a fixed memory address, then returns.
- `free_library_node_memory`: Library code that checks a word at offset 32 of the structure in a6; if zero it unlinks the node from a doubly linked list by patching forward and backward pointers, then calls Exec FreeMem to release the memory block computed from offsets 16 and 18 of the structure, and returns a value from a global variable.
- `frag_bset_moveq_rts`: Short code fragment that sets bit 3 of the memory at an offset from a6, then loads 0 into d0, then returns.
- `open_mathffp_sublibrary`: Library code that tests bit 3 at offset 14 of the structure in a6; if clear it increments a word at offset 32, and when that counter reaches 1 it saves the ExecBase pointer to a global variable, calls another routine with a descriptor pointing to a name string, stores the result in a second global variable, and returns the library base.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `decrement_counter_and_call`: Library code that decrements the 16-bit counter at offset 32 of the structure at A6.
- `frag_andi_bsr_ori_rts`: Short code fragment that masks d0 with 127, then calls another routine, then merges 2 into the condition codes, then returns.
- `convert_integer_to_float_bits`: Library code that takes a 32-bit integer in d0 and converts it to IEEE 754 single-precision floating-point format; it handles zero and negative inputs by branching elsewhere, normalizes the positive value by shifting and counting exponent bits, then iteratively builds the mantissa and assembles the final float result.
- `adjust_bitfield_value`: Library code that sets the bit selected by register D1 in D0, then repeatedly shifts a running difference with a doubling accumulator until a termination condition is met.
- `frag_move_tst_jsr_bset_bclr_bra`: Short code fragment that copies d0 to d7, then tests d7, then calls another routine, then sets bit 1 of d0, then clears bit 3 of d0, then jumps to another point in the code.
- `call_jump_table_entries`: Library code that saves d6 on the stack, then calls a sequence of nine function pointers at fixed negative offsets from a5 in an alternating pattern between two entries, passing constant immediates and intermediate results as arguments, before restoring d6 and returning.
- `frag_clr_bra`: Short code fragment that clears d1, then jumps to another point in the code.
- `compute_math_transform_with_branches`: Library code that saves registers d2 through d6 and a5, loads a library base from a global variable into a5, then calls several library functions via negative offsets from a5.
- `compute_conditional_math_transform`: Library code that copies d6 into d4, passes d5 and zero as arguments to a library function at offset minus 42 from a5, and branches if the result is less than or equal to zero.
- `compute_trig_with_sign_correction`: Computes an angle using two library function calls with a constant near an address (approximately 180/pi in fixed-point), then calls a third library function with the angle and a sign parameter from d7.
- `compute_and_store_trig_value`: Library code that calls a function through a pointer at offset minus 48 from a5 with d7 as input, checks the sign of the result, and if a global flag in d4 is nonzero loads a constant into d0, calls two more library functions through pointers at offsets minus 72 and minus 66 from a5, stores the final result in d2, and branches onward.
- `frag_move_jsr_bra`: Short code fragment that copies d2 to d0, then calls another routine, then copies d0 to d2, then jumps to another point in the code.
- `frag_move_tst_bne_bra`: Short code fragment that copies d2 to d0, then tests d4, then branches if the last result was not zero, then copies an address to d2, then jumps to another point in the code.
- `mask_return_value`: The library code calls a function through a pointer stored in a global variable twice, then calls another routine and returns its result with certain bits cleared.
- `call_library_vector_414_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_528`: Library stub: loads a library base from a global variable and calls the library function at offset minus 528 of that base, returning its result to the caller.
- `call_library_vector_552_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `normalize_and_convert_float_exponent`: Library code that saves registers, masks d7 with 7F, compares it against the constant an address; if greater it negates a stack byte and swaps values before calling another routine via jsr, then subtracts 67 from d7, negates it, and if the result is at most 31 enters a loop that shifts right by incrementing amounts, accumulating into a running total while decrementing a counter from 24 until it reaches negative one.
- `frag_lsr_moveq_move_lea_bra`: Short code fragment that shifts d7 right by d7, then loads 0 into d6, then copies an address to d5, then loads the address of a fixed memory address into a0, then loads 24 into d1, then loads 1 into d2, then jumps to another point in the code.
- `execute_loop_with_branching`: The library code executes a loop that performs bit-shifting and decrementing, potentially calling other routines if a counter reaches a certain value.
- `frag_move_bra_9`: Short code fragment that copies 65534 to the stack, then jumps to another point in the code.
- `frag_move_bra_10`: Short code fragment that copies 65535 to the stack, then jumps to another point in the code.
- `frag_move_bra_11`: Short code fragment that copies 1 to the stack, then jumps to another point in the code.
- `frag_cmpi_bhi_addq_tst_rts`: Short code fragment that compares d7 with 184, then branches if the comparison was higher (unsigned), then adds 2 to a7, then tests d7, then returns.
- `dispatch_math_operation_by_code`: Library dispatch routine that reads an operation code from d7, pushes a zero word on the stack, and tests whether the code is negative or less than 56, returning early if so.
- `compute_trigonometric_value_via_cordic`: Computes a trigonometric value from the angle in d2 using two successive CORDIC-style calls with fixed-point constants, then applies a scaling loop that shifts and subtracts a constant to normalize the result before calling further library routines for final adjustment.
- `divide_fixed_point_by_shift_loop`: Library code that negates a byte value from d2, compares it against 31, and if greater, clears d7, shifts right by the shift amount, and negates the result.
- `divide_fixed_point_by_power_of_two`: Library code that initializes accumulators d5 and d6 with constants 0 and a large fixed-point value, shifts d7 left by 3 and negates the constants if the sign bit is set.
- `accumulate_fixed_point_transform`: Loops over a count in d1, adding values from registers d4 and d3 into accumulators d5 and d6 while summing longwords through pointer a0 into d7.
- `frag_move_bra_12`: Short code fragment that copies an address to d7, then jumps to another point in the code.
- `frag_beq_move_bsr_tst_movem_addq_rts`: Short code fragment that branches if the last result was zero, then copies d5 to d6, then calls another routine, then copies d6 to d7, then tests d7, then restores saved registers from the stack, then adds 2 to a7, then returns.
- `frag_move_bsr_bra`: Short code fragment that copies d5 to the stack, then calls another routine, then copies d6 to the memory at an offset from a7, then copies the top of the stack to d6, then jumps to another point in the code.
- `frag_move_bmi_cmpi_bhi_moveq_rts`: Short code fragment that copies d6 to d4, then branches if the last result was negative, then compares d6 with 255, then branches if the comparison was higher (unsigned), then loads 0 into d6, then returns.
- `frag_asr_addq_beq_jmp`: Short code fragment that shifts d4 right by 8, then adds 1 to d4, then branches if the last result was zero, then jumps to another point in the code.
- `convert_and_round_fixed_point_value`: Library code that saves d6 on the stack, masks d7 to 7 bits, and calls a conversion routine.
- `convert_round_and_restore_fixed_point`: Library code that saves d6, calls a conversion routine on the masked value in d7, and exits on overflow.
- `convert_increment_and_finalize_fixed`: Library code that saves d6, tests d7 for zero and exits if so.
- `frag_move_roxr_bra`: Short code fragment that copies an address to d7, then rotates d7 right through the extend flag by 1, then jumps to another point in the code.
- `frag_move_bra_13`: Short code fragment that copies an address to d7, then jumps to another point in the code.
- `frag_move_tst_bpl_moveq_bra`: Short code fragment that copies the top of the stack to d6, then tests d6, then branches if the last result was not negative, then loads 0 into d7, then jumps to another point in the code.
- `frag_moveq_lsr_ori_movem_rts`: Short code fragment that loads 255 into d7, then shifts d7 right by 1, then merges 2 into the condition codes, then restores saved registers from the stack, then returns.
- `frag_move_lea_tst_rts`: Short code fragment that copies an address to d7, then loads the address of the memory at an offset from a7 into a7, then tests d7, then returns.
- `convert_fixed_point_to_double`: Takes a fixed-point value in d7, masks it to 7 bits, and calls a helper with constant an address as the multiplier.
- `convert_fixed_point_to_float`: Computes a shift amount by subtracting 67 from d2 and negating it, then calls a helper three times with counts of 3, 9, and 10 while advancing through a lookup table in a0.
- `compute_fixed_point_product_3`: Library code that loops over a count in d1, repeatedly shifting two values right by a shared shift amount in d2 and accumulating them into separate accumulators while subtracting words from a table pointed to by a0.
- `frag_sub_add_dbra_rts`: Short code fragment that subtracts d4 from d5, then subtracts d3 from d6, then adds the memory at a0 (advancing a0) to d7, then loops back while counting down d1, then returns.
- `frag_tst_beq_bpl_andi_bsr_ori_rts`: Short code fragment that tests d7, then branches if the last result was zero, then branches if the last result was not negative, then masks d7 with 127, then calls another routine, then merges 2 into the condition codes, then returns.
- `frag_moveq_bra_3`: Short code fragment that loads 255 into d7, then jumps to another point in the code.
- `convert_float_to_fixed_point`: Saves registers d1-d6 and a0, then calls three helper routines in sequence to process a value from d7.
- `perform_scaled_arithmetic_loop`: Library code that runs an inner loop shifting values right by a counter in d2 while subtracting from d5 and comparing against d7, then after the outer loop finishes reads a byte from the stack, subtracts 65 to classify it, optionally negates and rotates it through a 71-iteration doubling loop, combines a sign bit, and calls two other routines with the result before restoring registers.
- `frag_jsr_move_rts`: Short code fragment that calls another routine (2 times in a row), then copies an address to d6, then calls another routine, then copies d0 to the condition codes, then returns.
- `frag_tst_bpl_andi_bsr_ori_rts`: Short code fragment that tests d7, then branches if the last result was not negative, then masks d7 with 127, then calls another routine, then merges 2 into the condition codes, then returns.
- `frag_jsr_movem_jmp`: Short code fragment that calls another routine, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.
- `frag_add_beq_eori_asr_subi_swap_rol_rts`: Short code fragment that adds d7 to d7, then branches if the last result was zero, then exclusive-ors 128 into d7, then shifts d7 right by 1, then subtracts 130 from d7, then swaps the halves of d7, then rotates d7 left by 7, then returns.
- `frag_swap_ror_eori_add_bvs_addq_rts`: Short code fragment that swaps the halves of d7, then rotates d7 right by 7, then exclusive-ors 128 into d7, then adds d7 to d7, then branches if the overflow flag is set, then adds 5 to d7, then branches if the overflow flag is set, then exclusive-ors 128 into d7, then rotates d7 right by 1, then returns.
- `frag_bcc_cmpi_beq_bne_addi_ror_tst_bra`: Short code fragment that branches if the carry flag is clear, then compares d7 with 124, then branches if the last result was zero, then compares d7 with 126, then branches if the last result was not zero, then adds 133 to d7, then rotates d7 right by 1, then tests d7, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_andi_tst_beq_moveq_bra`: Short code fragment that masks d7 with 65279, then tests d7, then branches if the last result was zero, then tests d7, then loads 0 into d7, then jumps to another point in the code.
- `frag_cmpi_bne_lsr_bra`: Short code fragment that compares d7 with 254, then branches if the last result was not zero, then shifts d7 right by 8, then shifts d7 right by 1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_lsl_moveq_roxr_ori_bra`: Short code fragment that shifts d7 left by 8, then loads 255 into d7, then rotates d7 right through the extend flag by 1, then merges 2 into the condition codes, then jumps to another point in the code.
- `frag_moveq_bra_4`: Short code fragment that loads 0 into d7, then jumps to another point in the code.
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
- `normalize_fixed_point_value`: The library code normalizes a signed 32-bit fixed-point value in D6 by swapping its high and low words, adjusting a shift count based on sign and magnitude, then left-shifting the value while decrementing the count until the count reaches zero or the value overflows, returning early on overflow.

### icon.library

- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `increment_counter_clear_bit`: Library code that increments a 16-bit value at a specific offset from a base pointer and clears a single bit in a byte at another offset from the same pointer.
- `decrement_library_refcount`: The library code decrements a reference counter in a global structure.
- `deallocate_icon_structure`: Library code that checks a word at offset 32 of the structure in a6; if zero it unlinks the structure from a doubly-linked list using pointers at offsets 0 and 4, computes a memory region from words at offsets 16 and 18, then calls the library function at negative 210 through the base stored at offset 34 to free that region.
- `frag_bset_moveq_rts_2`: Short code fragment that sets bit 3 of the memory at an offset from a6, then loads 0 into d0, then returns.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `init_icon_instance_open_library`: Stores the input pointer at offset 42 and the current library base from a6 at offset 34 of the structure in d0, then calls the function at offset -408 of the library base with a string referencing dos.library as argument, storing the result at offset 38.
- `copy_two_pointers_from_table`: Library code that copies two 32-bit values from an address derived from a register into two global variables.
- `frag_move_jsr_addq_rts`: Short code fragment that copies a0 to the stack, then copies a6 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_movem_move_jsr_lea_rts`: Short code fragment that saves registers on the stack, then copies a6 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then returns.
- `frag_movem_move_jsr_lea_rts_2`: Short code fragment that saves registers on the stack, then copies a6 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then returns.
- `frag_movem_move_jsr_lea_rts_3`: Short code fragment that saves registers on the stack, then copies a6 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then returns.
- `frag_move_jsr_addq_rts_2`: Short code fragment that copies a0 to the stack, then copies a6 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_move_jsr_addq_rts_3`: Short code fragment that copies a0 to the stack, then copies a6 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_move_jsr_addq_rts_4`: Short code fragment that copies a6 to the stack, then calls another routine, then adds 4 to a7, then returns.
- `frag_movem_move_jsr_lea_rts_4`: Short code fragment that saves registers on the stack, then copies a6 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then returns.
- `push_args_and_call_init`: Pushes a0 and a6 onto the stack, calls a library initialization routine, removes the two pushed longwords, and returns.
- `icon_library_call_vector_at_7fc`: Pushes a0 and a6 on the stack, calls the library vector at offset 2044, then discards both saved registers and returns to the caller.
- `frag_movem_jsr_addq_rts`: Short code fragment that saves registers on the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_movem_jsr_addq_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_movem_jsr_addq_rts_3`: Short code fragment that saves registers on the stack, then calls another routine, then adds 8 to a7, then returns.
- `update_data_field`: Library code that calls another routine via a function pointer table using a passed parameter, then stores a second parameter into a memory location at an offset from the returned pointer.
- `open_icon_from_class_data`: Library routine that reads a class pointer from offset 8 and an attribute value from offset 12 of its input structure, then calls an allocation routine with the class pointer to obtain an instance in d0.
- `copy_local_variables_to_structure`: Library code that copies 10 longwords from local variables on the frame in a6 into fields starting at offset 96 of the structure in a2 using a loop, then individually stores a byte and seven more longwords from specific negative offsets of a6 to fixed offsets in a2.
- `frag_moveq_movem_unlk_rts`: Short code fragment that loads 0 into d0, then copies several registers to or from memory, then removes the stack frame held in a6, then returns.
- `copy_icon_data_to_stack`: This library routine copies ten longwords from an offset within a structure pointed to by the third argument into a local array on the stack, then copies several additional fields from the same structure into other stack slots and finally calls another routine with the first two arguments and a pointer to a stack-resident header.
- `open_icon_instance`: Allocates an icon instance by first calling three sub-functions with a local buffer, then validates the class identifier (IClass) and version tag in the passed structure before allocating bitmap memory of 65538 bytes.
- `initialize_icon_instance`: Handles an icon library open request by validating the message tag (class identifier and action), then allocates a bitmap buffer of 65538 bytes via CreateBrushGFX, initializes it with a memory-fill call, stores the pointer at offset 100 of the instance structure, and conditionally loads two resource handles into offsets 18 and 22 of the icon resource structure in a4 by calling a helper routine for each.
- `initialize_icon_resource_handles`: Calls a helper routine twice to obtain two handles stored at offsets 18 and 22 of a structure in a4, checking each result against negative one for failure.
- `allocate_and_link_four_entries`: Library code that loops four times, each iteration calling a function pointer in a3 to allocate memory, then another routine to initialize it, storing the result through pointer a4 and advancing both the pointer and a stack counter.
- `frag_moveq_bra_5`: Short code fragment that loads 0 into d4, then jumps to another point in the code.
- `frag_move_movem_unlk_rts`: Short code fragment that copies d4 to d0, then copies several registers to or from memory, then removes the stack frame held in a6, then returns.
- `allocate_icon_resource_memory`: Allocates memory for an icon resource structure of 260 bytes, then initializes it by copying icon data from a source pointer, setting up mask bitmap fields at offsets 22 and 26, and populating color table entries from a null-terminated pointer array at offset 54.
- `load_icon_from_resource`: Loads an icon resource by opening the icon library, obtaining the base icon pointer, then conditionally loading a mask bitmap (when offset 66 of the structure in a2 is nonzero) and a color map or extra data via a secondary loader when bit 2 of the flags byte at offset 17 is set.
- `release_icon_resource_handles`: Calls a helper routine twice using values at offsets 22 and 26 of the structure in a2, then conditionally frees resources at offsets 50, 54, and 70 by calling through a function pointer in a4.
- `advance_past_null_table_entry`: Library code that advances pointer a3 by 4 bytes and increments a counter on the stack until it finds a null entry in the table.
- `iterate_icon_table_entries`: Library code that walks a null-terminated table of pointers, calling a routine for each entry, updating a counter, and invoking a callback while potentially processing a secondary entry.
- `frag_move_movea_lea_bra`: Short code fragment that copies a2 to the stack, then copies the memory at an offset from a7 to a0, then loads the address of the memory at an offset from a0 into a2, then jumps to another point in the code.
- `iterate_linked_list_nodes`: The routine traverses a linked list structure by following pointers stored at an offset from the current node.
- `increment_param_and_recurse`: Library code that calls another routine with the same first argument and the second argument increased by a constant, then returns.
- `allocate_icon_node_block`: Allocates a block of 65536 bytes by calling an allocation routine with a type tag, then if successful calls a validation routine on the field at offset 142 and another routine with the caller-supplied parameter and the field at offset 140.
- `validate_and_decrement_icon_entry`: Pushes a constant and the pointer in a2 along with a field at offset 140 of that structure onto the stack, then calls another routine to validate or process the entry.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `decrement_counter_and_store_pair_2`: Decrements a short counter through the pointer in a2; if the counter reaches zero or was already non-positive it calls an allocation routine to replenish resources.
- `decrement_counter_and_store_pair`: The routine decrements a short counter through a pointer, then uses the counter value as an index into a table pointed to by a global variable.
- `allocate_and_initialize_icon_instance`: Allocates a 65536-byte block of type 96, initializes an icon instance structure at offset 78 within it, and calls three sub-routines to set up the instance; if any step fails it cleans up by freeing or resetting the allocated resources.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `call_library_routine_and_return_zero`: Library code that calls another routine and then returns zero.
- `perform_incremental_recursion`: Library code that performs a recursive call with an incremented parameter until the callee stops the recursion.
- `frag_movem_movea_move_jsr_addq_beq_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to a2, then copies the memory at an offset from a7 to d2, then copies d2 to the stack, then calls another routine, then copies d0 to d3, then copies a2 to d4, then adds 4 to a7, then branches if the last result was zero, then jumps to another point in the code.
- `find_equals_sign_in_string`: Calls a comparison routine via jsr, then scans forward through memory at a3 looking for a byte equal to 61 (the ASCII equals sign).
- `frag_movea_move_bne_moveq_movem_rts`: Short code fragment that copies the memory at a2 (advancing a2) to a3, then copies a3 to d0, then branches if the last result was not zero, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `frag_movem_move_jsr_addq_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to d2, then copies the memory at an offset from a7 to d3, then copies d3 to the stack, then calls another routine, then copies d0 to d5, then adds 4 to a7, then jumps to another point in the code.
- `frag_pea_move_jsr_addq_beq_sub_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then copies d2 to the stack, then calls another routine, then copies d0 to d4, then adds 8 to a7, then branches if the last result was zero, then copies d4 to d0, then subtracts d2 from d0, then jumps to another point in the code.
- `validate_entry_with_two_checks`: Calls a helper routine with the value in d2 and compares the result to d5; if they do not match it branches away.
- `frag_tst_beq_move_addq_bra`: Short code fragment that tests d4, then branches if the last result was zero, then copies d4 to d2, then adds 1 to d2, then jumps to another point in the code.
- `frag_moveq_tst_bne_movem_rts`: Short code fragment that loads 0 into d2, then tests d2, then branches if the last result was not zero, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `parse_icon_attribute_string`: Clears the byte at offset 30 of the structure in a2, then calls a comparison routine to match a five-byte constant against the input string.
- `parse_and_compare_icon_attribute`: Advances the string pointer in a4 by 5 bytes, pushes three arguments including two constants and the advanced pointer onto the stack, then calls another routine to compare or look up an attribute.
- `frag_moveq_bra_6`: Short code fragment that loads 0 into d3, then jumps to another point in the code.
- `parse_decimal_string_to_value`: Loops through a null-terminated string pointed to by a4, converting each digit character into an accumulating decimal value in d3 by multiplying the accumulator by ten and adding the digit; the per-digit conversion calls a helper that returns a negative value when the character is not a valid digit.
- `clamp_value_to_byte_range`: Loads a 32-bit value from offset 4 of the stack frame and clamps it to the range 48 through 57 inclusive, returning the original value if already in range or the nearest boundary otherwise.
- `tiny_moveq_rts_3`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `call_library_vector_198_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_228`: Library stub: loads a library base from a global variable and calls the library function at offset minus 228 of that base, returning its result to the caller.
- `call_library_vector_246`: Library stub: loads a library base from a global variable and calls the library function at offset minus 246 of that base, returning its result to the caller.
- `call_library_vector_264`: Library stub: loads a library base from a global variable and calls the library function at offset minus 264 of that base, returning its result to the caller.
- `call_library_vector_30`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `call_library_vector_36`: Library stub: loads a library base from a global variable and calls the library function at offset minus 36 of that base, returning its result to the caller.
- `call_library_vector_42`: Library stub: loads a library base from a global variable and calls the library function at offset minus 42 of that base, returning its result to the caller.
- `call_library_vector_48`: Library stub: loads a library base from a global variable and calls the library function at offset minus 48 of that base, returning its result to the caller.
- `propagate_icon_change`: The library routine forwards a set of four parameters to another routine, checks the returned value, and if non-zero calls the same routine again with a modified argument list.
- `allocate_and_initialize_node`: Library code that allocates a block of 65536 bytes with type 96 by calling another routine, then if successful writes the value 10 as a word at offset 14 of the new block and at the address in the caller's parameter, pushes both onto the stack, calls another routine to link them, and returns 1.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `invoke_library_vector_minus_42`: Library code that retrieves two longwords from the caller's stack frame, pushes three values onto the stack, calls a library function at offset negative 42 through a global base pointer, then compares the result against a value at offset 28 on the stack.
- `tiny_move_rts_3`: Small routine of 2 instructions that copies d1 to d0, then returns.
- `invoke_library_vector_minus_48`: Library code that retrieves two longwords from the caller's stack frame, pushes three values onto the stack, calls a library function at offset negative 48 through a global base pointer, then compares the result against a value at offset 28 on the stack.
- `tiny_move_rts_4`: Small routine of 2 instructions that copies d1 to d0, then returns.
- `divide_packed_16bit_pair`: When the divisor in d2 is at most 65535, splits the 32-bit value in d1 into two unsigned 16-bit halves and divides each by the divisor using divu, packing the high half remainder into the upper word of d0 and the low half remainder into the lower word.
- `rotate_32bit_value`: The library code rotates a 32-bit value left by one bit per iteration for sixteen iterations, using a carry flag to move bits between the high and low halves.
- `multiply_32_bit_integers`: The library code computes the 32-bit product of two 32-bit registers using 16-bit partial products.
- `frag_move_bsr_rts`: Short code fragment that copies d2 to the stack, then copies d1 to d2, then copies d0 to d1, then calls another routine, then copies the top of the stack to d2, then returns.
- `frag_move_bsr_rts_2`: Short code fragment that copies d2 to the stack, then copies d1 to d2, then copies d0 to d1, then calls another routine, then copies d1 to d0, then copies the top of the stack to d2, then returns.
- `negate_result_on_flag`: Calls a helper for a value and negates that value when the flag the helper leaves in an address register is nonzero.
- `call_and_negate_on_flag`: Calls a helper, then returns its first result, or the negation of that result when the second result left in an address register is nonzero.
- `icon_library_format_string_via_rawdofmt`: Saves a2-a4/a6, loads format string and argument pointer from the stack, loads a format template from pc-relative memory, calls exec RawDoFmt through a6, then restores registers and returns.
- `tiny_move_rts_5`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `compute_string_checksum`: The library code iterates through a null-terminated byte string, updating a 32-bit accumulator with a decrementing 1s-complement-style pattern for each character.
- `frag_movea_move_beq_cmp_bne_subq_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d0, then copies the memory at a0 (advancing a0) to d1, then branches if the last result was zero, then compares d1 with d0, then branches if the last result was not zero, then subtracts 1 from a0, then copies a0 to d0, then returns.
- `frag_moveq_bra_7`: Short code fragment that loads 0 into d0, then jumps to another point in the code.
- `frag_movem_move_bne_rts`: Short code fragment that copies several registers to or from memory, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then branches if the last result was not zero, then returns.
- `frag_movem_tst_bne_subq_bra`: Short code fragment that copies several registers to or from memory, then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then subtracts 1 from a0, then jumps to another point in the code.
- `compare_byte_strings_for_equality`: Compares two null-terminated byte strings pointed to by a0 and a1 byte-by-byte, returning immediately with zero in d0 when a matching pair of bytes is found or when the count at offset 12 of the stack frame is negative.
- `frag_moveq_bgt_rts`: Short code fragment that loads 1 into d0, then branches if the comparison was greater, then loads 255 into d0, then returns.
- `frag_movem_move_tst_beq_subq_bgt_bra`: Short code fragment that copies several registers to or from memory, then copies the memory at an offset from a7 to d0, then tests the memory at a0 (advancing a0), then branches if the last result was zero, then subtracts 1 from d0, then branches if the comparison was greater, then jumps to another point in the code.
- `frag_subq_bsr_rts`: Short code fragment that subtracts 1 from a0, then calls another routine, then returns.
- `frag_subq_blt_move_bne_ble_clr_bra`: Short code fragment that subtracts 1 from d0, then branches if the comparison was less, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then branches if the last result was not zero, then subtracts 1 from d0, then branches if the comparison was less or equal, then clears the memory at a0 (advancing a0), then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movea_move_addq_clr_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to the memory at a0, then adds 4 to the memory at a0, then clears the memory at an offset from a0, then copies a0 to the memory at an offset from a0, then returns.
- `process_icon_request`: Library code that validates a parameter, calls another routine to check a return value, and if successful, performs further calls using a value from a pointer.
- `frag_movem_move_movea_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to d2, then copies the memory at an offset from a7 to d3, then copies the memory at an offset from a7 to a2, then jumps to another point in the code.
- `validate_linked_list_entries`: Loops through a linked structure by calling a validation routine twice per node: once with the node pointer itself and once with data from offsets 7 and 8 of the node.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `allocate_and_initialize_icon_entry`: Allocates a block of 65536 bytes via a library call using parameters from the stack, then allocates a second buffer for another pointer argument.
- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `frag_movem_move_moveq_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to d2, then copies the memory at an offset from a7 to d3, then copies the memory at an offset from a7 to d4, then loads 0 into d6, then jumps to another point in the code.
- `allocate_icon_node_entry`: Library code that pushes a 64-bit value and two arguments from d3 and d2 onto the stack, then calls through a zero-address pointer (likely a library vector).
- `allocate_linked_icon_chain`: Loops by storing a pointer from the stack at offset 12 of a node in a2, then allocates memory for the next link using a size derived from a byte at offset 7 of a structure.
- `function_epilogue_6`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.

### info.library

- `fall_through_entry_5`: Entry point part-way through straight-line code: runs one instruction (illegal) and then falls through into the code that follows, with no return of its own.
- `store_library_state`: Stores the a6 register and the d0 register into two global variables, writes the a0 pointer into the field at offset 34 of the structure pointed to by d0, and then stores the a0 pointer into a third global variable and returns.
- `frag_move_jsr_addq_rts_5`: Short code fragment that copies a6 to the stack, then calls another routine, then adds 4 to a7, then returns.
- `frag_move_jsr_addq_rts_6`: Short code fragment that copies a6 to the stack, then calls another routine, then adds 4 to a7, then returns.
- `frag_move_jsr_addq`: Short code fragment that copies a6 to the stack, then calls another routine, then adds 4 to a7.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_jsr_addq_rts_7`: Short code fragment that copies a1 to the stack, then copies a6 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `clear_flag_and_increment_counter_2`: Clears bit 3 of the byte at offset 14 of the structure whose pointer is passed on the stack, adds 1 to the 16-bit word at offset 32 of that structure, and returns the pointer in d0.
- `frag_movem_movea_jsr_tst_bls_ori_moveq`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to a2, then calls another routine, then tests the memory at an offset from a2, then branches if the comparison was lower or same (unsigned), then merges 8 into the memory at an offset from a2, then calls another routine, then loads 0 into d0, then jumps to another point in the code.
- `call_library_functions_with_offset_args`: Saves a value from a global variable at offset 192 of a data area, pushes a2 onto the stack, calls a function through a library vector, then computes two arguments from 16-bit fields at offsets 16 and 18 of the structure in a2 and passes them to two more library function calls before restoring registers and returning the saved value.
- `frag_movea_subq_bne_btst_beq_move_jsr_a`: Short code fragment that copies the memory at an offset from a7 to a0, then subtracts 1 from the memory at an offset from a0, then branches if the last result was not zero, then tests bit 3 of the memory at an offset from a0, then branches if the last result was zero, then copies a0 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `info_lib_release_queued_resources`: Saves d2 and a2, then conditionally calls cleanup routines for the argument pointers and for global pointers at offsets 124, 80, 72, 76 and 84, freeing each non-null resource before returning.
- `allocate_and_initialize_info_data`: Allocates 976 bytes of memory via a library call with tag type 2 and size 976, stores the returned pointer into a global variable, then branches to a second routine that populates multiple sub-structures at fixed offsets within the allocated block by copying data from a template table and setting cross-references between them.
- `initialize_info_library_struct`: Initializes a structure or table by calculating and storing several offsets or pointers derived from a base address.
- `open_file_and_store_handle`: Saves registers a2-a3, loads a library stub into a2 and a base pointer into a3, then calls through a2 with zero arguments and the address of a global data area pushed on the stack.
- `frag_clr_pea_jsr_move_addq_bne_bra`: Short code fragment that clears the stack, then pushes the address of a fixed memory address onto the stack, then calls the routine whose address is in a2, then copies d0 to a fixed memory address, then adds 8 to a7, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_clr_pea_jsr_move_addq_bne_bra_2`: Short code fragment that clears the stack, then pushes the address of a fixed memory address onto the stack, then calls the routine whose address is in a2, then copies d0 to a fixed memory address, then adds 8 to a7, then branches if the last result was not zero, then clears the stack (2 times in a row), then pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `open_file_or_return_zero`: Calls a function through a2 with a pointer from a global variable and stores the result in another global variable.
- `function_epilogue_7`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `frag_move_movea_tst_bne_bra`: Short code fragment that copies a2 to the stack, then copies 88 to a1, then tests the memory at a1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_movea_cmpi_bne_bra`: Short code fragment that copies the memory at a1 to a0, then compares the memory at an offset from a0 with 7, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_movea_tst_beq_move_bra`: Short code fragment that copies the memory at a1 to a0, then copies the memory at an offset from a0 to a2, then tests the memory at an offset from a0, then branches if the last result was zero, then copies the memory at a1 to a0, then copies the memory at an offset from a0 to d0, then jumps to another point in the code.
- `frag_movea_cmpi_bne_move_bra`: Short code fragment that copies the memory at a1 to a0, then compares the memory at an offset from a0 with 1, then branches if the last result was not zero, then copies the memory at a1 to a0, then copies the memory at an offset from a0 to a0, then copies the memory at an offset from a0 to d0, then jumps to another point in the code.
- `frag_move_beq_movea_bra`: Short code fragment that copies a2 to d0, then branches if the last result was zero, then copies the memory at an offset from a2 to a0, then jumps to another point in the code.
- `function_epilogue_8`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `initialize_info_structure_from_disk`: Links a stack frame, saves d2-d3 and a2, then calls a helper routine passing a global pointer in a2.
- `check_library_status_and_set_flag`: Calls two library functions using a buffer on the stack and a pointer from offset 64 of a structure.
- `allocate_and_populate_entry_buffers`: Links a stack frame, saves d2-d4 and a2-a5, loads arguments from offsets 8 and 12 of the frame into d3 and d2.
- `frag_move_pea_jsr_lea_bne_bra`: Short code fragment that copies 65536 to the stack, then pushes the address of a fixed memory address onto the stack, then copies d3 to the stack, then calls another routine, then copies d0 to the memory at a4, then loads the address of the memory at an offset from a7 into a7, then branches if the last result was not zero, then jumps to another point in the code.
- `check_flag_and_call_with_global`: Copies d4 into a1, dereferences it into a0, then compares byte at offset 61 of that structure to 1.
- `frag_tst_beq_move_jsr_addq_bne_bra`: Short code fragment that tests d2, then branches if the last result was zero, then copies the memory at a4 to the stack, then copies d2 to the stack, then calls another routine, then copies d0 to d0, then adds 8 to a7, then branches if the last result was not zero, then jumps to another point in the code.
- `allocate_entry_and_store_result`: Copies strings between structures pointed to by a3 and a4, counts entries via a function using a field at offset 72 of a structure, and stores the incremented count at offset 100.
- `copy_library_strings_and_data`: This library routine copies a string using a library function and then copies certain dwords or even dwords from one structure to another.
- `initialize_info_library_object_2`: Clears five global long variables at offsets 72, 76, 80, 84 and 84 of a data block, stores the third argument into a global at offset 88, then calls an initialization routine.
- `initialize_info_object_via_library`: Library routine that pushes a constant value of 65538 and two addresses onto the stack, then calls a library vector to perform an operation.
- `frag_pea_jsr_tst_addq_bne_move_bra`: Short code fragment that pushes the address of the memory at an offset from a6 onto the stack, then calls another routine, then tests d0, then adds 4 to a7, then branches if the last result was not zero, then copies a3 to the stack, then pushes the address of the memory at an offset from a6 onto the stack, then pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `frag_jsr_movea_move_bne_bra`: Short code fragment that calls another routine, then copies d0 to a3, then copies a3 to d2, then branches if the last result was not zero, then jumps to another point in the code.
- `allocate_info_entry_via_library`: Library routine that pushes a constant address of 68 onto the stack and calls a library vector to allocate or retrieve an object, storing the returned pointer into the location pointed to by a4.
- `initialize_info_entry_from_template`: Copies a template pointer from offset 50 of the input structure in a3, calls an initialization routine on it, then checks a global flag; depending on that flag it either calls a library vector through a2 with value 1 or proceeds to call additional setup routines before invoking the same library vector.
- `frag_jsr_move_beq_pea_tst_addq_bne_bra`: Short code fragment that calls another routine, then copies d0 to d2, then branches if the last result was zero, then copies d2 to the stack, then pushes the address of the memory at an offset from a6 onto the stack, then calls another routine, then tests d0, then adds 8 to a7, then branches if the last result was not zero, then jumps to another point in the code.
- `initialize_info_library_object`: Checks a global word variable for zero and tests a register value for non-zero, then calls a sequence of five routines in succession: one with the register value, one with a pointer argument, one clearing a stack slot, one passing a local buffer address, and finally an indirect call through a2 with two arguments.
- `call_library_vector_132_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `call_library_vector_138_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 138 of that base, returning its result to the caller.
- `call_library_vector_198_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_234`: Library stub: loads a library base from a global variable and calls the library function at offset minus 234 of that base, returning its result to the caller.
- `call_library_vector_246_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 246 of that base, returning its result to the caller.
- `call_library_vector_252`: Library stub: loads a library base from a global variable and calls the library function at offset minus 252 of that base, returning its result to the caller.
- `call_library_vector_294_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_318`: Library stub: loads a library base from a global variable and calls the library function at offset minus 318 of that base, returning its result to the caller.
- `call_library_vector_372_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 372 of that base, returning its result to the caller.
- `call_library_vector_378`: Library stub: loads a library base from a global variable and calls the library function at offset minus 378 of that base, returning its result to the caller.
- `call_library_vector_414_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_552_5`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_42_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 42 of that base, returning its result to the caller.
- `call_library_vector_72`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.
- `call_library_vector_96_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_library_vector_204`: Library stub: loads a library base from a global variable and calls the library function at offset minus 204 of that base, returning its result to the caller.
- `call_library_vector_222`: Library stub: loads a library base from a global variable and calls the library function at offset minus 222 of that base, returning its result to the caller.
- `call_library_vector_228_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 228 of that base, returning its result to the caller.
- `call_library_vector_270`: Library stub: loads a library base from a global variable and calls the library function at offset minus 270 of that base, returning its result to the caller.
- `call_library_vector_276`: Library stub: loads a library base from a global variable and calls the library function at offset minus 276 of that base, returning its result to the caller.
- `call_library_vector_354`: Library stub: loads a library base from a global variable and calls the library function at offset minus 354 of that base, returning its result to the caller.
- `call_library_vector_366_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 366 of that base, returning its result to the caller.
- `call_library_vector_396`: Library stub: loads a library base from a global variable and calls the library function at offset minus 396 of that base, returning its result to the caller.
- `call_library_vector_408`: Library stub: loads a library base from a global variable and calls the library function at offset minus 408 of that base, returning its result to the caller.
- `call_library_vector_462`: Library stub: loads a library base from a global variable and calls the library function at offset minus 462 of that base, returning its result to the caller.
- `call_library_vector_60`: Library stub: loads a library base from a global variable and calls the library function at offset minus 60 of that base, returning its result to the caller.
- `call_library_vector_66`: Library stub: loads a library base from a global variable and calls the library function at offset minus 66 of that base, returning its result to the caller.
- `call_library_vector_72_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.
- `call_library_vector_78`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_234_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 234 of that base, returning its result to the caller.
- `call_library_vector_240`: Library stub: loads a library base from a global variable and calls the library function at offset minus 240 of that base, returning its result to the caller.
- `call_library_vector_270_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 270 of that base, returning its result to the caller.
- `call_library_vector_306`: Library stub: loads a library base from a global variable and calls the library function at offset minus 306 of that base, returning its result to the caller.
- `call_library_vector_342`: Library stub: loads a library base from a global variable and calls the library function at offset minus 342 of that base, returning its result to the caller.
- `call_library_vector_354_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 354 of that base, returning its result to the caller.
- `build_structure_and_invoke_functions`: Builds a 48-byte structure on the stack with hardcoded dimension values (604 by 190), color and flag fields, and a pointer to a global variable.
- `dispatch_info_node_type_handler`: Reads a word at offset 38 of the structure pointed to by offset 28 of the input node in a2, bounds-checks it between 0 and 17, then uses a jump table indexed by that value doubled to dispatch to one of many handler cases.
- `function_epilogue_9`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `dispatch_bitmask_by_type_code`: Reads a word at offset 38 of the structure in a2 and checks whether it is between 6 and 19 inclusive.
- `frag_ori_moveq_bra`: Short code fragment that merges 32 into the memory at a4 (advancing a4), then merges 40 into the memory just below a4 (moving a4 down), then merges 56 into a fixed memory address (2 times in a row), then merges 44 into a fixed memory address, then merges 8 into an indexed entry from a4, then loads 4 into d0, then jumps to another point in the code.
- `frag_moveq_bra_8`: Short code fragment that loads 2 into d0, then jumps to another point in the code.
- `frag_moveq_bra_9`: Short code fragment that loads 1 into d0, then jumps to another point in the code.
- `frag_moveq_bra_10`: Short code fragment that loads 16 into d0, then jumps to another point in the code.
- `frag_moveq_bra_11`: Short code fragment that loads 32 into d0, then jumps to another point in the code.
- `xor_store_and_call_template`: Library code that exclusive-ORs d0 with d1, stores the result at offset 112 of a global structure, and calls another routine with a longword read from offset 44 of the structure in a1, then returns.
- `process_info_node_type`: Processes an info-library node by dispatching on its type byte at offset 61: for types 3 or 4 it copies a field from the parent structure to offset 160 and validates via a sub-routine; for other types it attempts to allocate or retrieve a buffer of size 1 (falling back from the default), stores the result into offset 72, then formats a string using two format strings and validates attributes against a global table.
- `frag_movea_cmpi_bne_pea_bra`: Short code fragment that copies the memory at a3 to a0, then compares the memory at an offset from a0 with 1, then branches if the last result was not zero, then pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `process_string_and_attributes`: Copies a string from offset 64 of a structure into a local buffer, then calls several library functions to validate or query attributes against that buffer and other data.
- `query_object_with_fallbacks`: Saves registers d2-d3 and a2, retrieves an argument from the stack, then calls a vector routine with that argument, a global pointer, and negative one.
- `frag_moveq_move_jsr_cmp_lea_bne_bra`: Short code fragment that loads 255 into d3, then copies d3 to the stack, then copies a fixed memory address to the stack, then copies d2 to the stack, then calls the routine whose address is in a2, then loads 255 into d1, then compares d1 with d0, then loads the address of the memory at an offset from a7 into a7, then branches if the last result was not zero, then jumps to another point in the code.
- `invoke_vector_with_negative_one`: Pushes negative one in d3, a value from a global variable at offset 316, and the current d2 onto the stack, then calls the routine pointed to by a2.
- `call_vector_and_check_result`: Calls the routine pointed to by a2 with three arguments: a global longword, negative one in d3, and the current value of d2.
- `call_114_vector_return_one`: Pushes d2, calls the routine whose vector is at address 276, sets d0 to one, discards the pushed d2, restores d2, d3 and a2 and returns.
- `initialize_info_library_tables`: Loads a pointer from offset 50 of the input structure and calls an initialization routine with it.
- `execute_list_of_library_calls`: Loads a pointer from offset 12 on the stack into d2, then calls another routine eight times passing that pointer along with constant word arguments.
- `initialize_display_palette_entries`: Loads a pointer from offset 12 on the stack into d2, then calls another routine eight times passing that pointer with varying constant arguments.
- `register_info_table_entries`: Loads a pointer from the input structure into d2, then calls another routine ten times passing that pointer with a fixed set of integer constants that vary each time, zeroing the stack for some of the calls, and returns.
- `set_info_table_entries`: Loads a pointer from the input structure into d2, then calls another routine ten times passing that pointer with a fixed set of six integer constants that vary each time, zeroing the stack for some of the calls, and returns.
- `frag_movem_movea_move_cmpi_beq_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to a2, then copies the memory at an offset from a7 to d2, then copies 100 to a3, then copies a fixed memory address to a0, then compares the memory at an offset from a0 with 4, then branches if the last result was zero, then copies 131 to d1, then jumps to another point in the code.
- `allocate_node_and_initialize`: Loads constant 154 into d1, reads a pointer from offset 234 of the structure pointed to by a3, and compares it with that pointer plus 4.
- `execute_multiple_library_calls`: Library code that calls a library function or routine multiple times using a pointer from a structure.
- `allocate_info_entry_block`: Saves registers, retrieves a base pointer from a global variable at offset 100, and calls an allocation routine requesting 65536 bytes with attribute 14, storing the returned pointer at offset 234 of that structure.
- `initialize_info_entry_pointers`: Sets the pointer at offset 4 of the structure pointed to by a3's dereferenced base to point 4 bytes past the entry at offset 234, then stores that same entry address at offset 8.
- `frag_move_pea_jsr_movea_lea_bne_bra`: Short code fragment that copies 65536 to the stack, then pushes the address of a fixed memory address onto the stack, then copies d2 to the stack, then calls another routine, then copies d0 to a2, then copies a2 to d3, then loads the address of the memory at an offset from a7 into a7, then branches if the last result was not zero, then jumps to another point in the code.
- `allocate_and_link_entries_loop`: Loops by allocating memory of 65536 bytes with an attribute of 128 via a routine called through a2, stores the returned pointer at offset 10 of the current entry, copies a string into it, then calls another routine passing a field from offset 234 of a global structure.
- `update_node_from_global_list`: Saves a2-a3, loads a2 from the stack and reads a global pointer.
- `update_pointer_from_structure`: Library code that calls a routine with a pointer from a structure, then updates that structure member with a value from another pointer.
- `update_node_with_offset_check`: Saves a2-a3, loads a2 from the stack and reads a global pointer.
- `update_pointer_dereference`: Library code that calls a routine and then replaces a structure member with a value retrieved by dereferencing a pointer.
- `allocate_node_and_insert_into_list`: Sets a global flag at offset 242 to 1, checks whether the current pointer at offset 238 has reached the end of the list starting at offset 234, and if not calls two routines with data from those structures.
- `process_info_entry_removal`: Sets a flag at offset 242 to 1, then checks whether the current entry pointer at offset 234 plus 4 equals the head pointer.
- `remove_head_node_from_list`: Reads the first word from the node pointed to by the global pointer at offset 238, then calls a routine with that node as argument.
- `execute_sequential_callbacks`: Calls one routine, then calls two more routines with fields read from the structure at offsets 46 and 62.
- `frag_movem_move_movea_tst_bne_bra`: Short code fragment that saves registers on the stack, then copies 100 to d3, then copies 88 to a4, then copies d3 to a1, then copies the memory at a1 to a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then jumps to another point in the code.
- `validate_entry_list_pointer`: Loads a base object from a pointer in d3, reads the address stored at offset 234 twice, and compares the value at offset 4 of that address against itself.
- `copy_string_and_prepare_entry_list`: Library routine that loads a global pointer, dereferences through d3 to reach an object, then reads a field at offset 238 of that object and pushes it on the stack before calling a string-copy routine.
- `count_linked_entries_and_allocate_table`: Walks a linked list via pointer dereferences in a3, incrementing a counter d4 for each non-null node until the end is reached, then multiplies the count by 4 and allocates that many bytes; on success it stores the allocated pointer at offset 92 of the structure in a4, otherwise it returns zero.
- `copy_linked_entry_strings`: Copies a string from offset 92 of the structure pointed to by a4 into a buffer at offset 140 of that same structure via a copy routine, then zeroes d4 and walks a linked list starting from offset 234 of another global structure.
- `allocate_entry_blocks_in_loop`: Calls a routine with the value at offset 10 of the structure in a3, defaulting to 4 if zero.
- `copy_strings_into_entry_blocks`: Loops over linked entries starting from offset 234 of a global structure, copying a string from each entry's table at offset 92 into a buffer at offset 140 via a copy routine, then copies another string from offset 10 of the current entry.
- `call_library_vector_84`: Library stub: loads a library base from a global variable and calls the library function at offset minus 84 of that base, returning its result to the caller.
- `call_library_vector_90`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_102`: Library stub: loads a library base from a global variable and calls the library function at offset minus 102 of that base, returning its result to the caller.
- `call_library_vector_114`: Library stub: loads a library base from a global variable and calls the library function at offset minus 114 of that base, returning its result to the caller.
- `call_library_vector_180`: Library stub: loads a library base from a global variable and calls the library function at offset minus 180 of that base, returning its result to the caller.
- `call_library_vector_186`: Library stub: loads a library base from a global variable and calls the library function at offset minus 186 of that base, returning its result to the caller.
- `dispatch_info_layout_by_type`: Reads a one-byte type field at offset 61 of a global structure pointer, validates it as between 1 and 6, and uses a jump table to dispatch to one of six layout-handling cases.
- `register_info_table_entries_2`: Pushes multiple sets of integer constants and string-table pointers onto the stack and calls a function pointer in a3 ten times to register info entries, then loads a pointer from d2 into a5 and dereferences it to read fields at offsets 8, 12, 16, and 20, passing those values through a4 four more times.
- `frag_movea_bra_2`: Short code fragment that copies 96 to a0, then jumps to another point in the code.
- `frag_movea_bra_3`: Short code fragment that copies 106 to a0, then jumps to another point in the code.
- `frag_movea_bra_4`: Short code fragment that copies 118 to a0, then jumps to another point in the code.
- `frag_movea_move_pea_bra`: Short code fragment that copies 130 to a0, then copies a0 to the stack, then pushes the address of a fixed memory address onto the stack (2 times in a row), then jumps to another point in the code.
- `register_drawer_tool_types`: Pushes four string pointers from a table along with integer constants (44, 90, 1) onto the stack and calls through a3 to register entries.
- `register_tool_types_with_palette`: Pushes multiple string pointers from a table with integer constants onto the stack and calls through a3 to register tool type entries.
- `register_project_tool_types`: Pushes seven string pointers from a table with various integer constants onto the stack and calls through a3 to register tool type entries.
- `register_drawer_tool_type_entries`: Pushes string pointers from a table along with integer constants (such as 44, 90, 1 and 28, 90, 2) onto the stack and calls through a3 three times to register tool-type entries.
- `frag_pea_move_jsr_lea_movem_rts`: Short code fragment that pushes the address of a fixed memory address onto the stack, then copies a2 to the stack, then calls the routine whose address is in a3, then loads the address of the memory at an offset from a7 into a7, then restores saved registers from the stack, then returns.
- `resolve_object_handles_by_type_2`: Resolves four object handles by type code into global variables using a helper routine with flags 65538, then based on a byte at offset 61 of a configuration structure, calls another routine with the resolved handles and hardcoded coordinates to position or configure objects.
- `resolve_object_handles_by_type`: Calls through a3 four times with constant 65538 and different type codes (44, 36, 116, 116), storing each result into global variables at offsets 3928, 3932, 3936, and into the pointer in a4.
- `frag_movea_moveq_move_cmpi_blt_bgt_add`: Short code fragment that copies a fixed memory address to a0, then loads 0 into d0, then copies the memory at an offset from a0 to d0, then compares d0 with 1, then branches if the comparison was less, then compares d0 with 5, then branches if the comparison was greater, then adds d0 to d0, then copies a location in the code to d0, then jumps to another point in the code.
- `frag_movem_unlk_rts`: Short code fragment that copies several registers to or from memory, then removes the stack frame held in a6, then returns.
- `frag_movem_move_movea_tst_bne_clr_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to d2, then copies a fixed memory address to a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies a fixed memory address to a0, then clears the memory at a0, then jumps to another point in the code.
- `format_and_dispatch_message`: Reads a field at offset 104 from a global structure pointed to by a global variable, pushes it along with a format string pointer and another global value onto the stack, and calls a formatting routine.
- `function_epilogue_10`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `reset_window_attribute_codes`: Checks byte 61 of a global structure for the value 4; if not equal it writes word values 118, 125, 119, and 119 into offset 6 of four separate global structures.
- `dispatch_negative_one_argument`: Pushes negative one, a value from offset 372 of a global variable, and the current d2 onto the stack, then calls through a2.
- `dispatch_with_negative_one_arg`: Pushes negative one in d3, a value from a global variable at offset 340, and the current d2 onto the stack, then calls through a2.
- `invoke_dispatch_with_negative_one`: Pushes negative one as three arguments (a constant negative one, a value from a global variable at offset 158, and d2) onto the stack and calls through a2.
- `function_epilogue_11`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `iterate_and_validate_subnodes`: Saves registers d2-d4 and a2, reads a pointer from offset 86 of the structure in a2, and extracts a byte at offset 15 to compute a bitmask by shifting one left by that value.
- `function_epilogue_12`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `dispatch_by_message_class`: Saves registers d2-d3 and a2, reads the message class from offset 20 of the message structure in a2 and stores offset 44 into d3.
- `frag_move_jsr_addq_bra`: Short code fragment that copies d2 to the stack, then copies a2 to the stack, then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `frag_move_jsr_moveq_bra`: Short code fragment that copies a2 to the stack, then calls another routine, then loads 0 into d0, then jumps to another point in the code.
- `call_b8_then_d4_return_one`: Pushes d3, calls the routine at offset b8, discards the argument, pushes a2, calls the routine at offset d4, sets d0 to one, restores d2-d3/a2 and returns.
- `execute_multiple_callbacks`: Library code that calls another routine or a global function pointer multiple times based on a condition checked against a global variable, then calls another routine with a specific pointer and constant, and finally calls another routine with a certain pointer and a constant.
- `format_attribute_flags_string`: Saves registers d2-d3 and a2, reads a value from offset 112 of a global structure, masks it with 31, then XORs with 240 to produce a bitmask.
- `format_string_with_prefix`: Links a stack frame of 32608 bytes, saves registers d2-d6, and reads parameters from offsets 8, 15, 16, and 20 of the frame.
- `format_string_arguments`: prepares a pointer-based argument list or a temporary buffer for a string-formatting routine that uses a pattern or template string and multiple string arguments.
- `frag_move_moveq_movea_bra`: Short code fragment that copies the memory at an offset from a7 to d0, then loads 0 into d1, then copies d1 to a1, then jumps to another point in the code.
- `advance_pointer_to_null_byte`: Increments a1 until the byte at the address formed by a1 plus d0 is zero, then returns the final value of a1 in d0.
- `copy_cstring_to_buffer`: Copies bytes from the source pointer at offset 8 on the stack to the destination pointer at offset 4, advancing both, until a zero byte has been copied.
- `frag_movea_move_moveq_bra`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to d0, then loads 0 into d1, then jumps to another point in the code.
- `copy_byte_block`: Copies bytes one at a time from the pointer in a0 to the pointer in a1, advancing both and incrementing d1, and repeats while d1 is below d0, then returns.
- `frag_movea_bra_5`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to a1, then jumps to another point in the code.
- `compare_strings`: Library code that compares two null-terminated strings and returns true if they are equal.
- `count_string_bytes`: Reads the string pointer from the stack at offset 4 and counts bytes from its start until a zero byte is found, returning the count, which includes the terminator, in d0.
- `execute_library_operations`: Library code that calls several other library functions, including a routine that initializes a structure array and routines that use conditional logic or call library vectors.
- `call_string_formatter`: Library code that calls another routine using a pointer to a global variable and a local buffer.
- `copy_bytes_with_terminator_2`: Saves registers d2 and a2-a3, reads a pointer from offset 16 of the stack into a0 and an offset value from offset 20 into d0.
- `copy_bytes_with_terminator`: Copies bytes from the source pointed to by a2 (offset by a3) to the destination pointed to by a0 (offset by d0), looping while the source pointer is at or below the limit in d1.
- `initialize_and_register_node`: Saves registers d2-d3 and a2-a3, reads multiple parameters from the stack, and populates two output structures: one pointed to by a0 receives values at offsets 0, 4, 8, 10, and 12, while the structure in a2 is filled with fields including a value decremented by 10 at offset 6, constants 10, 1, and 4 at offsets 10, 14, and 16, and several zeroed longwords.
- `call_library_function_fixed`: Pushes a zero longword and the library base in a3, then pushes a pointer loaded from a global structure at offset 62 and calls the library vector at offset minus 168.
- `execute_library_calls`: Library code that calls a library function or another routine multiple times using a pointer retrieved from a structure member.
- `icon_library_format_string_via_rawdofmt_2`: Saves a2-a4/a6, loads format string and argument pointer from the stack, loads a format template from pc-relative memory, calls exec RawDoFmt through a6, then restores registers and returns.
- `tiny_move_rts_6`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `call_library_vector_36_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 36 of that base, returning its result to the caller.
- `call_library_vector_72_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.

### version.library

- `return_constant_3`: Returns the constant an address in d0 to the caller without any other effect.
- `store_library_pointers`: Stores the 32-bit value from register a6 at offset 34 of the structure pointed to by register d0 and stores the 32-bit value from register a0 at offset 38 of the same structure, then returns.
- `increment_counter_and_clear_flag`: Increments the 16-bit value at offset 32 of the structure pointed to by register a6 and clears bit 3 of the byte at offset 42 of the same structure, then returns the structure pointer in register d0.
- `frag_moveq_subq_bne_btst_beq_bsr_rts`: Short code fragment that loads 0 into d0, then subtracts 1 from the memory at an offset from a6, then branches if the last result was not zero, then tests bit 3 of the memory at an offset from a6, then branches if the last result was zero, then calls another routine, then returns.
- `frag_movem_movea_tst_beq_bset_moveq_bra`: Short code fragment that saves registers on the stack, then copies a6 to a5, then copies the memory at an offset from a5 to a6, then tests the memory at an offset from a5, then branches if the last result was zero, then sets bit 3 of the memory at an offset from a5, then loads 0 into d0, then jumps to another point in the code.
- `get_library_value`: Reads a 32-bit value from offset 60 of the structure pointed to by register a5 into register d2, then calls two library functions via pointers at offsets -252 and -210 of register a6, then returns that value.
- `return_constant_4`: Returns the constant an address in d0 to the caller without any other effect.

### diskfont.library

- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `check_and_set_font_handle`: This library routine calls a routine via a table entry using a library base.
- `open_diskfont_libraries_and_init`: Stores the library base and saves d0, then opens two libraries by name using OpenLibrary through the saved base.
- `close_library_and_free_memory`: Loads a global base pointer into a1, saves the current library base from another global, calls CloseLibrary through that base, then computes an adjusted pointer by subtracting offset 16 from the base and adding offset 18 to get a size.
- `unload_font_segments_and_cleanup`: Iterates through a linked list starting at offset 42 of the structure in a6.
- `close_font_and_free_buffers`: Checks two fields in the font structure at offset 38 and 40; if either indicates the font is still open or has pending data, it jumps away.
- `fall_through_entry_6`: Entry point part-way through straight-line code: runs two instructions (bset.b, moveq) and then falls through into the code that follows, with no return of its own.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `clear_flag_and_increment_counter`: Library code that clears the most significant bit of a byte at a fixed offset and increments a short integer at another fixed offset.
- `frag_subq_bne_btst_beq_jmp`: Short code fragment that subtracts 1 from the memory at an offset from a6, then branches if the last result was not zero, then tests bit 7 of the memory at an offset from a6, then branches if the last result was zero, then jumps to another point in the code.
- `return_constant_5`: Returns the constant an address in d0 to the caller without any other effect.
- `enumerate_diskfont_entries`: Enumerates font entries into a caller-supplied output buffer, writing 10-byte descriptors consisting of a type word (1 for system fonts from an internal linked list at offset 140 of a global structure, or 2 for disk-based fonts found by scanning directory entries), a data offset, and attribute bytes.
- `frag_movea_moveq_bra`: Short code fragment that copies the memory at an offset from a4 to a1, then loads 1 into d4, then jumps to another point in the code.
- `scan_directory_build_font_entries_2`: Scans a directory listing by skipping null-terminated filename strings, counting entries in d4, and for each entry copies its name bytes into an output buffer pointed to by d5 while writing a 10-byte font descriptor (type set to 1, offset, and attributes from offsets 10, 20, 22, and 23 of the linked structure in a4) into the table at a2.
- `scan_directory_build_font_entries`: Copies bytes from a source buffer into an output buffer until a count is reached, writing 10-byte font descriptors (type, offset, and attribute fields) for each entry from a linked structure.
- `open_and_parse_diskfont_directory`: Opens the disk font file by calling the library open stub with the filename ".font" and the directory lock from offset 8 of the structure in a4, then parses directory entries to find a matching font entry.
- `parse_diskfont_directory_entry`: Scans forward through a null-terminated string at a1, counting its length in d4, then subtracts that length from the output offset in d5 and compares it against a size limit in d2.
- `copy_bytes_and_read_disk`: Copies bytes one at a time from a source buffer pointed to by a1 into a destination buffer at a3 plus an offset in d5, incrementing both pointers until the count in d4 is reached.
- `read_directory_and_build_font_entries`: Reads 260 bytes of directory data into a local buffer, and for each valid entry writes a 10-byte font descriptor consisting of type 2, a pointer, a word, two bytes with flags ORed with 2, then advances the output pointer by 10 and increments an entry counter until all requested entries are processed.
- `frag_moveq_movem_unlk_rts_2`: Short code fragment that loads 0 into d0, then copies several registers to or from memory, then removes the stack frame held in a6, then returns.
- `compute_diskfont_bitmask_offset`: Computes an initial offset of 32767 adjusted by a scaled difference between two word values from the input structures, then iterates over 7 bytes comparing XORed bitmask bytes at offsets 102 and 103 against another structure's bytes at offsets 6 and 7, subtracting corresponding table entries for each set bit that differs.
- `accumulate_bitmask_table_subtractions`: Subtracts the high byte at offset 6 of the structure in a0 scaled by 256 from d2, then XORs bytes at offsets 6 and 7 of a0 with bytes at offsets 258 and 259 of a1 to form two bitmask values.
- `accumulate_table_entries_by_flags`: Loops over up to seven entries indexed by d4, subtracting values from two global tables (at offsets 8 and 104) into d2 based on bitmask tests of d3 against d6, d5, and a byte at offset 259 of the structure in a1, selecting which table to read depending on whether the flag bits match.
- `frag_move_asl_movea_sub_add_addq_cmpi_b`: Short code fragment that copies d4 to d0, then shifts d0 left by 2, then copies 72 to a0, then subtracts an indexed entry from a0 from d2, then adds d3 to d3, then adds 1 to d4, then compares d4 with 7, then branches if the comparison was less, then jumps to another point in the code.
- `return_constant_value`: This library routine returns a constant value without using any arguments or registers.
- `open_font_and_get_glyph`: Copies two words from its argument structure into a local buffer, opens a font via a helper routine, then retrieves glyph metrics for character code 47 (slash) from the opened font.
- `frag_moveq_move_pea_jsr_addq_bne_bra`: Short code fragment that loads 254 into d2, then copies d2 to the stack, then pushes the address of a fixed memory address onto the stack, then calls another routine, then copies d0 to the memory at an offset from a6, then adds 8 to a7, then branches if the last result was not zero, then jumps to another point in the code.
- `load_and_parse_diskfont_file`: Opens a font file by locking it, reading its 4-byte disk-font header, verifying the magic type value of 3840, then allocating and reading the entire font data (size from the header multiplied by 260) into memory.
- `frag_clr_moveq_bra`: Short code fragment that clears d4, then loads 255 into d2, then clears d3, then jumps to another point in the code.
- `scan_and_load_font_entries`: Loops over font table entries indexed by a counter multiplied by 260, calling a comparison routine on each entry and tracking the one with the highest score.
- `clear_font_cache_entry_field`: Saves register d4 on the stack, then branches into another routine that clears a 16-bit field at offset 256 of a font cache entry indexed by the word value in d2 multiplied by 260 and frees associated memory blocks.
- `free_font_cache_entries`: Clears a 16-bit field at offset 256 of a font entry indexed by a word value multiplied by 260, then frees associated memory blocks via helper routines and optionally calls another routine to remove a cached entry when two pointers differ.
- `load_disk_font_table_2`: Opens a font file by name, reads its glyph entries one by one, and builds an in-memory disk font table with a header recording the total size and glyph count.
- `load_disk_font_table`: As library code, this routine builds a table for a disk font.
- `frag_movea_move_jsr_addq_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory just below a0 (moving a0 down) to the stack, then copies a0 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `call_forbid_2`: Library stub: loads its arguments and the exec library base, calls Forbid and returns its result to the caller.
- `call_permit_2`: Library stub: loads its arguments and the exec library base, calls Permit and returns its result to the caller.
- `call_alloc_mem_2`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_add_tail`: Library stub: loads its arguments and the exec library base, calls AddTail and returns its result to the caller.
- `call_open`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_close`: Library stub: loads its arguments and the dos library base, calls Close and returns its result to the caller.
- `call_read_2`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `call_lock`: Library stub: loads its arguments and the dos library base, calls Lock and returns its result to the caller.
- `call_un_lock`: Library stub: loads its arguments and the dos library base, calls UnLock and returns its result to the caller.
- `call_examine`: Library stub: loads its arguments and the dos library base, calls Examine and returns its result to the caller.
- `call_ex_next`: Library stub: loads its arguments and the dos library base, calls ExNext and returns its result to the caller.
- `call_current_dir`: Library stub: loads its arguments and the dos library base, calls CurrentDir and returns its result to the caller.
- `call_io_err`: Library stub: loads its arguments and the dos library base, calls IoErr and returns its result to the caller.
- `call_load_seg`: Library stub: loads its arguments and the dos library base, calls LoadSeg and returns its result to the caller.
- `call_un_load_seg`: Library stub: loads its arguments and the dos library base, calls UnLoadSeg and returns its result to the caller.
- `call_parent_dir`: Library stub: loads its arguments and the dos library base, calls ParentDir and returns its result to the caller.
- `frag_movea_move_tst_bne_rts`: Short code fragment that copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to a0, then copies the memory at a0 to the memory at a1 (advancing a1), then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then returns.
- `frag_movea_move_bra`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d0, then jumps to another point in the code.
- `frag_addq_tst_bne_move_jsr_rts`: Short code fragment that adds 1 to a0, then tests the memory at a0, then branches if the last result was not zero, then copies d0 to the stack, then copies a0 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_movea_moveq_bra_2`: Short code fragment that copies the memory at an offset from a7 to a0, then loads 0 into d0, then jumps to another point in the code.
- `frag_addq_tst_bne_rts`: Short code fragment that adds 1 to d0, then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then returns.
- `compare_two_null_terminated_strings`: Loads two pointers from the stack (offsets 4 and 8) into a1 and a0, then branches to a shared routine that compares them byte by byte until a null terminator is reached, returning negative if the first string is less, positive if greater, or zero if equal.
- `frag_tst_bne_moveq_bra`: Short code fragment that tests the memory at a0 (advancing a0), then branches if the last result was not zero, then loads 0 into d0, then jumps to another point in the code.
- `frag_move_cmp_beq_bge_moveq_bra`: Short code fragment that copies the memory at a0 to d0, then compares d0 with the memory at a1 (advancing a1), then branches if the last result was zero, then copies the memory just below a1 (moving a1 down) to d0, then compares d0 with the memory at a0, then branches if the comparison was greater or equal, then loads 255 into d0, then jumps to another point in the code.
- `return_constant_6`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_movea_move_bra_2`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d0, then jumps to another point in the code.
- `frag_cmp_bne_move_bra`: Short code fragment that compares d1 with d0, then branches if the last result was not zero, then copies a0 to d0, then jumps to another point in the code.
- `frag_addq_move_bne_moveq_rts`: Short code fragment that adds 1 to a0, then copies the memory at a0 to d1, then branches if the last result was not zero, then loads 0 into d0, then returns.
- `find_resident_and_advance`: Saves registers d2-d3, retrieves a pointer from offset 12 of the stack frame and a byte from offset 19, then calls another routine passing the pointer as an argument.
- `frag_cmp_bne_move_bra_2`: Short code fragment that compares d2 with the memory at a0, then branches if the last result was not zero, then copies a0 to d0, then jumps to another point in the code.
- `frag_subq_cmpa_bge_moveq_movem_rts`: Short code fragment that subtracts 1 from a0, then compares a0 with d3, then branches if the comparison was greater or equal, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `try_find_two_glyph_codes`: Saves d2, retrieves a pointer from the stack frame into d2, then calls another routine with that pointer and character code 47 (slash); if the result is nonzero it increments d0 by one and returns.
- `frag_addq_move_rts`: Short code fragment that adds 1 to d0, then copies d0 to d2, then copies d2 to d0, then copies the top of the stack to d2, then returns.
- `call_open_font`: Library stub: loads its arguments and the graphics library base, calls OpenFont and returns its result to the caller.
- `call_close_font`: Library stub: loads its arguments and the graphics library base, calls CloseFont and returns its result to the caller.
- `call_add_font`: Library stub: loads its arguments and the graphics library base, calls AddFont and returns its result to the caller.
- `frag_movem_move_jsr_adda_rts`: Short code fragment that saves registers on the stack, then copies a0 to the stack, then calls another routine, then adds 12 to a7, then returns.
- `frag_move_jsr_addq_rts_8`: Short code fragment that copies a0 to the stack, then calls another routine, then adds 4 to a7, then returns.
- `frag_movem_jsr_addq_rts_4`: Short code fragment that saves registers on the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_move_jsr_addq_rts_9`: Short code fragment that copies a1 to the stack, then calls another routine, then adds 4 to a7, then returns.

### Diamond Fever v1.81 (1999)(Brainwave Dezign)[WB].adf:Execute

- `initialize_command_execution_2`: Allocates and initializes a data structure for command processing by populating it with function pointers and clearing internal buffers.
- `read_command_line_and_dispatch`: Reads characters from an input stream via library calls, skipping whitespace, tab, newline, and EOF, accumulating them into an 80-byte buffer at offset 120 of the structure in a3.
- `load_key_file_from_buffer`: Reads a line from an input stream into a 200-byte buffer at offset 200 of the structure in a3, allocates memory via the library function at offset -810, copies the buffer content into the new allocation, then stores the result pointer at offset 8.
- `read_key_file_entry`: Opens a key file via the library at offset 4 of the structure in a3, reads lines into a 500-byte buffer at offset 800 using a cursor stored at offset 36, and stores a pointer to the parsed entry at the slot indexed by the line number (offset 400 within each 4-byte-per-entry table).
- `advance_past_null_terminated_string`: Computes a pointer into a data area at offset 800 of the structure in a3 using an index stored at offset 36, stores that pointer at offset 400 of the structure in a2, then scans forward byte-by-byte until it finds a null terminator.
- `frag_move_bsr_addq_bra`: Short code fragment that copies a3 to the stack, then calls another routine, then adds 4 to a7, then copies d0 to the memory at an offset from a3, then jumps to another point in the code.
- `frag_move_bsr_addq_bra_2`: Short code fragment that copies a3 to the stack, then calls another routine, then adds 4 to a7, then copies d0 to the memory at an offset from a3, then jumps to another point in the code.
- `frag_move_bsr_addq_bra_3`: Short code fragment that copies a3 to the stack, then calls another routine, then adds 4 to a7, then copies d0 to the memory at an offset from a3, then jumps to another point in the code.
- `read_line_from_input_stream`: Calls a helper to fill an input buffer via the structure in a3, stores the resulting byte at offset 15 of that structure, then enters a loop reading characters from a file stream obtained through two library calls (offsets -54 and -306).
- `process_input_buffer_2`: Iterates through input characters, comparing them against boundary values and updating a data structure.
- `open_file_and_read_byte`: Clears a 128-byte buffer at offset 120 of the passed structure, then opens a file via two library calls (one to get a name, one to open with mode -1).
- `check_single_char_string_length_2`: Calculates the length of a null-terminated string and, if the length is exactly one, returns a byte from a table at offset 120 of a structure passed via a pointer in a3.
- `initialize_buffer_clear_parameters`: Sets up a stack frame, saves registers d2, d4 through d7, a2, a3, and a6, then loads a pointer from argument offset 8 into a3 and zeroes several local variables and d0, d1, and d4.
- `fill_buffer_check_input_device`: Fills a byte loop writing d1b into successive bytes at a0 while decrementing d0, then opens intuition.library via the pointer at offset 4 of the structure in a3 and retrieves the input device type.
- `process_keyboard_input_event`: Reads a keyboard event type from offset 12 of the structure in a3, compares it with a stored value in d7, and if they match retrieves two library function pointers from offset 4 of that structure to read additional key data.
- `frag_jsr_move_moveq_tst_bne_bra_2`: Short code fragment that calls another routine, then copies d0 to d1, then loads 255 into d2, then calls another routine, then tests d6, then branches if the last result was not zero, then jumps to another point in the code.
- `process_key_input_event`: Increments a key counter, checks it against 21 and calls a helper with the string 'Key too long' if exceeded.
- `save_registers_and_call_helper`: Saves d0, a3, and two values from the stack frame at offsets 12 and 16 of a5 onto the stack, then calls another routine via bsr.
- `check_input_device_and_branch`: Reads a byte at offset 14 of the structure in a3 into d0 and compares it with a global variable in d7; if they differ, branches to a shared continuation.
- `frag_moveq_move_cmp_bne_tst_beq_bra_2`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a3 to d0, then compares d0 with d7, then branches if the last result was not zero, then tests d4, then branches if the last result was zero, then loads 0 into d4, then jumps to another point in the code.
- `frag_tst_beq_moveq_cmp_bne_bra_2`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then loads 34 into d0, then compares d7 with d0, then branches if the last result was not zero, then loads 2 into d0, then jumps to another point in the code.
- `check_star_key_escape`: Checks whether the current key code in d7 equals 42 (asterisk); if so, reads a character from the input device via two library calls on the structures pointed to by offsets 4 and 0 of a3, and if that character equals 'E' (69), replaces d7 with 27 (escape key code).
- `frag_move_jsr_moveq_cmp_bne_bra_2`: Short code fragment that copies d7 to d0, then calls another routine, then loads 78 into d1, then compares d0 with d1, then branches if the last result was not zero, then loads 10 into d7, then jumps to another point in the code.
- `check_input_device_type_3`: Checks whether the key code in d7 matches 59, 32, or 61; if none match, pushes a pointer to a local buffer and two fields from the structure at a5 along with the key code onto the stack, calls another routine, and returns negative one if that call yields zero.
- `check_input_device_type`: Opens dos.library via the library pointer at offset 4 of the structure in a3, retrieves the current input device type, and branches based on whether it equals 10 or -1; if the type is -1 it opens icon.library and queries for an icon named -1, then tests a flag at offset -28 from a5 to decide the return value.
- `frag_tst_bne_moveq_cmp_jsr_move_bra_2`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was not zero, then loads 61 into d0, then compares d7 with d0, then branches if the last result was not zero, then calls another routine, then copies d0 to d1, then calls another routine, then loads 254 into d0, then jumps to another point in the code.
- `frag_moveq_bra_12`: Short code fragment that loads 0 into d0, then jumps to another point in the code.
- `function_epilogue_13`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `compare_counter_against_limit`: Saves registers d5-d7, a2, and a3 on the stack, then loads a 32-bit value from the address in a2 into d5 and compares it with the value in d6.
- `store_and_increment_2`: Stores the byte from d0 at the address in a3 plus the offset in d5, then increments a value in a2 and returns.
- `frag_link_movem_movea_move_moveq_bra_2`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies the memory at an offset from a5 to a3, then copies the memory at an offset from a5 to d7, then copies the memory at an offset from a5 to a2, then loads 0 into d6, then jumps to another point in the code.
- `check_byte_via_subroutine`: Reads a single byte from the address formed by adding d6 to a3, saves registers d7, a2, and that byte along with a global value on the stack, then calls another routine.
- `scan_null_terminated_string_length`: Scans forward from the address in a3, incrementing a counter in d6 for each byte until a null terminator is found, then computes the string length as the difference between the current pointer and the start in a3.
- `execute_callback_pair_3`: Extracts a pointer from offset 4 of a structure, calls a routine at an offset within that pointer, and then calls a second routine using the original structure and a pointer located at offset 16.
- `execute_callback_pair_4`: Extracts a pointer from a structure and calls several different routines through pointers found at various offsets within that structure.
- `frag_movem_movea_jsr_move_moveq_rts_2`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to a3, then copies a3 to a6, then calls another routine, then copies d0 to d1, then loads 0 into d2, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movea_movem_move_moveq_rts_2`: Short code fragment that copies the memory at an offset from a7 to a0, then copies several registers to or from memory, then copies the memory at an offset from a7 to the memory at an offset from a0, then loads 0 into d0, then returns.
- `frag_move_bne_addq_movea_movem_rts_2`: Short code fragment that copies the memory at an offset from a7 to d0, then branches if the last result was not zero, then adds 1 to d0, then copies the memory at an offset from a7 to a0, then copies several registers to or from memory, then copies the memory at an offset from a0 to the memory at an offset from a7, then returns.
- `divide_signed_fixed_point_pair`: Tests the signs of the dividend in d0 and divisor in d1, negating either or both as needed so that the normalized fixed-point division routine receives positive operands.
- `normalize_fixed_point_divide_2`: The routine divides a 32-bit dividend in d0 by a 32-bit divisor in d1 using a normalized fixed-point method.

### Diamond Fever v1.81 (1999)(Brainwave Dezign)[WB].adf:IconX

- `run_command_with_template_options_2`: Program entry of 243 instructions that calls about eighteen Amiga library functions from the dos and icon libraries.
- `call_library_entry_point_2`: Calls one Amiga library function through the library base passed in as its only argument, then returns.
- `build_linked_entry_list_2`: Allocates a memory block through an Amiga library call, stores a count derived from register D0 in it, and walks a linked list of entries, allocating a node for each entry with a non-zero field and copying a value into it.
- `icon_library_format_string_via_rawdofmt_3`: Saves a2-a4/a6, loads format string and argument pointer from the stack, loads a format template from pc-relative memory, calls exec RawDoFmt through a6, then restores registers and returns.
- `tiny_move_rts_7`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `copy_bytes_with_termination_2`: Copies bytes from one pointer to another until a zero byte is copied, then writes zero bytes to fill the rest of a count of positions.
- `append_zero_terminated_string_2`: Moves a0 forward to the terminating zero of the string it points to, then copies the bytes from a1 over that point, including the zero terminator, and returns.
- `compute_fixed_point_product_2`: The routine takes two 32-bit fixed-point values from registers and returns their product as a 32-bit fixed-point value.

### Diamond Fever v1.81 (1999)(Brainwave Dezign)[WB].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
