# Game 4664 (pengo (1994)(martinsoft)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04664). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901184 top-level bytes in 18 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 13 of 13 units identical (bytes and relocations), 1 raw-word lines |
| Functions named and described | pass, 444 of 444 named (0 author symbols), 444 of 444 described (124 by rule, 258 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 6633 of 6633 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 17906 of 17906 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 688922 |
| code | 72182 |
| data | 118402 |
| padding | 4270 |
| unused | 17408 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| SetMap | 13 | 653 | 31 |
| bblank | 2 | 71 | 2 |
| 256 | 1 | 350 | 11 |
| MegaEcho | 2 | 192 | 11 |
| SETPATCH | 3 | 2168 | 136 |
| EIGHTY | 1 | 350 | 11 |
| Echo | 2 | 241 | 10 |
| cls | 3 | 19 | 1 |
| CENTREECHO | 2 | 177 | 11 |
| FASTEXEC | 1 | 136 | 3 |
| Pengo (1994)(MartinSoft).adf:MartinSoft_Pengo | 1 | 13535 | 214 |
| Pengo (1994)(MartinSoft).adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 2 |

## Cases handled

- 5 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 3 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 jump target, 1 immediate, 1 immediate+displacement

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### SetMap

- `parse_arguments_and_open_dos`: Allocates 412 bytes of clearable memory, opens dos.library (alerting with code 38007 on failure), then parses command-line arguments by stripping trailing whitespace, splitting on spaces and tabs, handling double-quoted strings with embedded escape sequences for newline (*N) and escape (*E), and building an argument vector.
- `restore_patch_state`: Retrieves a pointer from a global structure and saves a parameter into a slot within a structure pointed to by that pointer.
- `call_reschedule`: Library stub: loads its arguments and the exec library base, calls Reschedule and returns its result to the caller.
- `call_switch`: Library stub: loads its arguments and the exec library base, calls Switch and returns its result to the caller.
- `call_dispatch`: Library stub: loads its arguments and the exec library base, calls Dispatch and returns its result to the caller.
- `call_super_state`: Library stub: loads its arguments and the exec library base, calls SuperState and returns its result to the caller.
- `invoke_optional_handle_routines`: Calls a routine with each of several global handle values when they are set, passing one global by reference, then always calls it with a fixed handle and the incoming argument.
- `store_arguments_and_call_helpers`: Stores its two arguments into two global variables, then calls one helper with a fixed set of arguments that includes a global address and constants.
- `resolve_keymap_name_and_open`: Chooses a keymap name from the icon tool types, a command-line argument or the default, and converts it to lower case.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_240`: Library stub: loads a library base from a global variable and calls the library function at offset minus 240 of that base, returning its result to the caller.
- `call_library_vector_276`: Library stub: loads a library base from a global variable and calls the library function at offset minus 276 of that base, returning its result to the caller.
- `call_library_vector_294`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_330`: Library stub: loads a library base from a global variable and calls the library function at offset minus 330 of that base, returning its result to the caller.
- `call_library_vector_336`: Library stub: loads a library base from a global variable and calls the library function at offset minus 336 of that base, returning its result to the caller.
- `call_library_vector_366`: Library stub: loads a library base from a global variable and calls the library function at offset minus 366 of that base, returning its result to the caller.
- `call_library_vector_384`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.
- `call_library_vector_414`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_444`: Library stub: loads a library base from a global variable and calls the library function at offset minus 444 of that base, returning its result to the caller.
- `call_library_vector_450`: Library stub: loads a library base from a global variable and calls the library function at offset minus 450 of that base, returning its result to the caller.
- `call_library_vector_456`: Library stub: loads a library base from a global variable and calls the library function at offset minus 456 of that base, returning its result to the caller.
- `call_library_vector_498`: Library stub: loads a library base from a global variable and calls the library function at offset minus 498 of that base, returning its result to the caller.
- `call_library_vector_552`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_78`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_90`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_96`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `frag_move_pea_jsr_lea_rts`: Short code fragment that copies d2 to the stack, then copies the memory at an offset from a7 to d2, then pushes the address of the memory at an offset from a7 onto the stack, then copies d2 to the stack, then copies a fixed memory address to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then copies the top of the stack to d2, then returns.
- `call_global_library_function`: Calls one library function through a library base read from a global variable at a fixed offset, passing no arguments, and returns.
- `format_buffer_and_checksum`: Calls RawDoFmt to format a string into a 140-byte stack buffer, then computes a rolling checksum over the buffer until a null terminator is found.
- `tiny_move_rts`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.

### bblank

- `open_dos_library_initialize_globals`: Saves registers on the stack, zeroes six longwords starting at a global table offset 68, stores the current stack pointer at offset 72 and the system library base at offset 68 of that structure.
- `open_console_and_parse_args`: Opens dos.library, checks a flag at offset 172 of the system information structure and if clear opens the standard console device to get a file handle stored at offset 84.

### 256

- `close_libraries_and_restore_registers`: Saves registers d2-d7 and a2-a6 on the stack, calls two subroutines for initialization, then checks two global library pointers; if either is non-null it loads the system library base and calls CloseLibrary to close it.
- `dispatch_parsed_command_string`: Copies four bytes from a pointer in d7 into a global buffer, then compares the result against question-mark, 'on', '*off', and 'info' tokens after byte-swapping and OR-ing with spaces.
- `open_dos_and_intuition_libraries`: Calls FindTask to get the current task, checks a field at offset 172, then opens two libraries via OpenLibrary through the graphics base in a6.
- `send_message_and_wait_port`: Calls a library function with parameters from offsets 160, 0, and 0 of the structure in a5.
- `allocate_tagged_memory_node`: Reads a pointer at offset 120 of the structure in a2 and walks a linked list by checking for a magic tag at offset 4 and a flag at offset 96.
- `traverse_linked_list`: Traverses a linked list by following pointers until a specific value is found, then executes a function pointer from a global variable.
- `validate_and_traverse_device_node`: Loads a pointer from offset 120 of the structure in a2 into a4, checks that it is nonzero and that the long at offset 4 matches the identifier 'DAS\x00'. If the value at offset 96 equals 1 it returns the pointer; otherwise it follows the next-pointer at offset 0 and loops back to re-check.
- `copy_structured_data`: Copies several fields from a source structure into a destination buffer using multiple function calls.
- `call_library_vector_48`: Library stub: loads a library base from a global variable and calls the library function at offset minus 48 of that base, returning its result to the caller.
- `filter_and_rebuild_intuiwidgets`: Calls helper routines to prepare, then iterates through up to 7 linked-list nodes starting at offset 62 of the structure in a2.
- `close_window_and_cleanup`: Allocates window-related resources via library calls, clears specific flag bits and sets two bits at offset 24 of the structure in a2, then unlinks seven entries from a linked list starting at offset 96 of the structure in a4 by splicing out each node's pointers.

### MegaEcho

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `parse_command_line_arguments`: Parses a command-line string by matching tokens case-insensitively against patterns in a table, extracting numeric values with a decimal parser.
- `parse_decimal_from_text_pointer`: Advances past leading whitespace in a global text pointer until it finds a space or newline character, then scans backward over up to two characters converting valid ASCII digits into a decimal integer using positional weighting by powers of ten.
- `frag_movem_bsr_move_movea_jsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then copies a fixed memory address to d1, then copies a fixed memory address to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `delay_until_byte_matches_sentinel`: Loads a pointer from register d2 into a0, reads a byte from a global variable at offset 225 into d6, calls another routine via bsr, then enters a loop that delays using the value stored at offset 4 of a global structure and writes one byte to the stream pointed to by a0.
- `frag_movea_tst_bne_move_sub_subq_rts`: Short code fragment that copies d2 to a0, then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then copies a0 to d3, then subtracts d2 from d3, then subtracts 1 from d3, then returns.
- `call_write`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `open_dos_library_get_streams`: Opens the dos.library via exec.OpenLibrary using a name string from a global variable, storing the library base in another global.
- `call_close_library`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `match_case_insensitive_pattern`: Compares characters from a global text pointer against a pattern pointed to by a4, masking each text character with 95 for case-insensitive matching.
- `frag_tst_bne_addq_rts`: Short code fragment that tests the memory at a4 (advancing a4), then branches if the last result was not zero, then adds 1 to a4, then returns.

### SETPATCH

- `verify_kickstart_and_patch_dos`: Checks the Kickstart version and, if it is lower than version 2.0, displays an error message.
- `frag_lea_jsr_tst_bne_rts`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then tests d0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_moveq_rts`: Short code fragment that tests bit 3 of the memory at an offset from a6, then branches if the last result was not zero, then loads 0 into d0, then returns.
- `allocate_copy_stub_and_install`: Allocates a memory block and copies a 51-word code stub into it, then calls several library routines to install the stub.
- `probe_memory_size_and_mask`: Checks a low-memory byte and, if it is not a fixed value, probes memory downward from a fixed high address to find where the self-addressing test stops matching.
- `frag_moveq_and_rts`: Short code fragment that loads 8 into d0, then masks d0 with the memory at an offset from a6, then returns.
- `free_patch_slots_clear_fields`: Clears a pointer field at offset 372 in a record and frees it through the library routine at offset minus 210 if it was set.
- `frag_cmpi_beq_movea_jmp`: Short code fragment that compares the memory at an offset from a1 with 28, then branches if the last result was zero, then compares the memory at an offset from a1 with 11, then branches if the last result was zero, then copies a location in the code to a0, then jumps to the address in a0.
- `process_message_type_four`: Checks whether the first byte of a sub-structure reached through offset 40 of the message in a1 equals 4.
- `frag_tst_bne_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then jumps to another point in the code.
- `allocate_memory_via_library_call`: Saves registers, switches to a secondary library base from offset 416 of the current library, and calls a function at offset -30 with argument a fixed address.
- `frag_move_jsr_rts`: Short code fragment that copies d7 to the stack, then calls another routine, then copies the top of the stack to d7, then returns.
- `frag_cmpi_beq`: Short code fragment that compares the memory at an offset from a0 with 32860, then branches if the last result was zero.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `forward_record_fields_as_arguments`: Reads ten 32-bit fields from the record in the input address register, masks the upper word of the second field, and passes all ten values as arguments to one unnamed routine.
- `call_two_cia_routines`: Calls two other routines in turn and returns zero.
- `relink_flagged_list_entry`: Looks up an entry through a library routine at offset minus 276 and, if its top flag bit is set, unlinks it, clears the flag and relinks it between two library calls that disable and enable the system.
- `frag_cmpi_beq_2`: Short code fragment that compares the memory at an offset from a1 with 5, then branches if the last result was zero.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `call_jump_vector_stub`: Calls the routine reached through a jump-table entry, which passes control on to a fixed address, and returns with no result.
- `frag_link_movem_move_moveq_bra`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies d0 to d7, then copies several registers to or from memory, then loads 0 into d6, then jumps to another point in the code.
- `compare_two_indexed_byte_arrays`: Uses an index in d6 to access elements from two base pointers stored at offsets -20 and -16 of a5.
- `frag_addq_cmp_blt_moveq_movem_unlk_rts`: Short code fragment that adds 1 to d6, then compares d6 with d7, then branches if the comparison was less, then loads 0 into d0, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `frag_movem_movea_moveq_bra`: Short code fragment that saves registers on the stack, then copies a0 to a3, then loads 0 into d7, then jumps to another point in the code.
- `frag_addq_tst_bne_move_movem_rts`: Short code fragment that adds 1 to d7, then tests an indexed entry from a3, then branches if the last result was not zero, then copies d7 to d0, then restores saved registers from the stack, then returns.
- `probe_scsi_device_inquiry`: Opens the library resources and sends a six-byte SCSI command with opcode 18 (inquiry) through scsi.device, using a 256-byte reply buffer.
- `resolve_patch_target_value`: Reads a word from offset 32 of the structure in a0 and a pointer from offset 4, then walks through nested pointers at offsets 28 and 24 to load a replacement value into d0.
- `frag_move_andi_beq_bra`: Short code fragment that copies d0 to d1, then masks d1 with 4096, then branches if the last result was zero, then copies the memory at an offset from a0 to d1, then masks d1 with 1024, then branches if the last result was zero, then copies 35908 to d1, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies 35844 to d1, then jumps to another point in the code.
- `frag_move_andi_beq_and_movem_rts`: Short code fragment that copies the memory at an offset from a0 to d1, then masks d1 with 32, then branches if the last result was zero, then copies an address to d1, then masks d0 with d1, then restores saved registers from the stack, then returns.
- `frag_move_andi_beq_movea_cmpi_jmp`: Short code fragment that copies the memory at an offset from a0 to d0, then masks d0 with 2048, then branches if the last result was zero, then copies the memory at an offset from a0 to a1, then copies the memory at an offset from a1 to a1, then compares the memory at an offset from a1 with 8, then branches if the last result was zero, then jumps to another point in the code.
- `rotate_record_words_around_call`: Moves eight 32-bit words inside a record by one pair of words, calls a routine through a global pointer, moves the words back the other way, and then calls a library routine.
- `update_scroll_state_and_sync`: Calls a library routine via an offset-412 pointer, compares a global value at offset 472 against a field at offset 64 of the structure in a2, and if they differ scans two linked lists from the structure for sentinel values of -32 storing end pointers into fields at offsets 68, 72, and 76.
- `validate_sprite_and_scroll_list`: Loads a pointer chain from offsets 8 and 12 of the structure in a3, sets d1 to 3 and d3 to -1 as sentinel values, then checks whether the resolved pointer is null or whether a flag at offset 4 of the structure points to a record with bit 1 set at offset 19; if either condition holds it zeroes the pointer.
- `frag_move_and_bne_cmpi_beq_addq_bra`: Short code fragment that copies the memory at a0 to d0, then masks d0 with d1, then branches if the last result was not zero, then copies the memory at an offset from a0 to d2, then masks d2 with d3, then compares d2 with 224, then branches if the last result was zero, then adds 6 to a0, then jumps to another point in the code.
- `wait_vpos_sync_and_scroll`: Scans two linked lists for an end-of-list marker, stores the pointers into a structure, then computes horizontal and vertical scroll offsets from sprite data.
- `frag_movem_moveq_move_btst_beq_bra`: Short code fragment that copies several registers to or from memory, then loads 0 into d5, then copies the memory at an offset from a3 to d0, then tests bit 13 of d0, then branches if the last result was zero, then loads 0 into d2, then jumps to another point in the code.
- `advance_sprite_frame_and_update_positions`: Advances a linked list node by reading its next pointer at offset 4, stores the current entry as the new head, then loops over two sprite lists (8-byte entries in a5 and a4) and one filtered list (12-byte entries in a0), updating each entry's fixed-point position using a delta table indexed by a masked field.
- `apply_delta_to_sprite_positions`: Loops over two 8-byte sprite entries (pointers in a5 and a4), computing a masked table index from each entry's field at offset 4, then updating the 32-bit position stored across offsets 2 and 6 by subtracting an old value from one lookup table (a3) and adding a new value from another table (a1).
- `compare_and_call_library_function`: Copies a6 to a5, loads a new base pointer from offset 412 of the structure in a6, then tests a long at offset 22 of the structure in a2.
- `update_structure_and_interrupts`: Modifies a structure by updating several fields based on a value at offset 288 of another structure, decrements a byte in a global variable, and updates the INTENA register.
- `frag_lea_jsr_tst_beq_movea_move_rts`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then tests d0, then branches if the last result was zero, then copies d0 to a1, then copies a1 to a fixed memory address, then copies the memory at an offset from a1 to a fixed memory address, then copies a6 to a fixed memory address, then returns.
- `frag_move_cmp_bhi`: Short code fragment that copies the top of the stack to d0, then compares d0 with a location in the code, then branches if the comparison was higher (unsigned).
- `frag_movea_jmp`: Short code fragment that copies a location in the code to a1, then jumps to the address in a1.
- `invoke_paired_library_open_close`: Compares d0 against a global threshold and branches away if too large.
- `store_incoming_pointer_a1`: It saves the pointer value passed in register A1 into a global variable and then returns.
- `allocate_memory_for_window_items`: Checks a global variable for zero and exits early if so.
- `frag_exg_movea_jsr_movem_moveq_rts`: Short code fragment that exchanges a5 and a6, then copies the top of the stack to a0, then calls another routine (2 times in a row), then restores saved registers from the stack, then loads 1 into d0, then returns.
- `allocate_and_link_resource_entry`: Saves registers, reads a resource type constant into d2 and loads a pointer from a table indexed by the caller's frame value via an Exec library call.
- `frag_move_bra_2`: Short code fragment that copies a4 to the memory at an offset from a3, then copies 1033 to d2, then jumps to another point in the code.
- `allocate_and_link_resource_entries`: Saves registers on the stack, reads a parameter from the caller's frame into d6 and a size value from d0 into d5.
- `frag_moveq_cmp_blt_ble_bra`: Short code fragment that loads 1 into d0, then compares d6 with d0, then branches if the comparison was less, then loads 7 into d0, then compares d6 with d0, then branches if the comparison was less or equal, then loads 115 into d5, then jumps to another point in the code.
- `apply_patch_entries_from_list`: Iterates through a linked list of patch entries, calling a validation routine on each entry and an allocation routine via an OS library function when the entry is valid.
- `validate_and_apply_patch_entry`: Reads a long value at offset 8 of the structure in a5 and branches if it is zero.
- `allocate_and_initialize_resource`: Increments a counter at offset 0 of the structure in a5, then calls an OS library function via offset -108 from a6 with d5 and a2 as arguments.
- `compute_and_copy_level_fields`: Computes the total size of a level structure based on a difficulty index (0-7) by summing fixed overheads and the lengths of two null-terminated strings found at offsets 8 and 144 of the source structure.
- `adjust_and_copy_fields`: Adjusts a passed value to be even and subtracts it from a stored value, then copies several fields from one structure to another.
- `frag_movem_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies a7 to a2, then copies the memory at an offset from a0 to a0, then copies the memory at an offset from a0 to a3, then calls the routine whose address is in a3, then restores saved registers from the stack, then returns.
- `call_indirect_handler`: Invokes the routine stored at a fixed offset from a base pointer and returns.
- `store_offset_adjusted_lookup`: Chooses one of two constant offsets depending on whether a field equals 44, then calls the library routine at offset minus 96.
- `frag_movea_adda_move_cmp_bne_moveq_rts`: Short code fragment that copies d1 to a0, then adds a0 to a0 (2 times in a row), then copies the memory at an offset from a0 to d0, then compares d0 with a location in the code, then branches if the last result was not zero, then loads 255 into d0, then copies d0 to the memory at an offset from a0 (2 times in a row), then returns.
- `frag_movea_jmp_2`: Short code fragment that copies a location in the code to a0, then jumps to the address in a0.
- `patch_linked_list_entries_with_offsets`: If d0 is nonzero, stores the value 90 as a word at offset 22 of the structure in a1, computes PC-relative offsets to two code addresses relative to a data label, then walks a linked list starting from a pointer at offset 384 of the structure in a1.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `insert_record_into_hash_bucket`: Computes a bucket index from the record pointer in a0 via a helper, stores that pointer at offset 24 of the new node in a1, increments a global byte counter at offset 295 of the system base, then indexes into a table at offset 346 of a6 using the bucket index.
- `frag_move_movea_jsr_movem_unlk_rts`: Short code fragment that copies a2 to the memory at a3, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `sum_longword_bytes_masked`: Adds the four bytes of the 32-bit value in the data register together and returns the sum masked to its low three bits.
- `remove_record_from_bucket_head`: Loads a record pointer from offset 4 of the structure in a3 and increments a global byte counter at offset 127 of the system base.
- `set_bucket_head_record`: Calls an unnamed routine to get a bucket index and makes the given record the head of that bucket.
- `lookup_record_in_hash_bucket`: Calls a helper routine to compute a bucket index from the key in a0, increments a global byte counter at offset 295 of the system base, then indexes into a pointer table at offset 346 of a6 using that index (multiplied by four) to load the bucket head pointer into a2.
- `search_list_for_matching_record`: Walks a linked list starting at the node passed in and stops at the first node whose key field equals the search value.
- `process_result_record_if_present`: Calls a library routine that returns a record pointer.
- `dispatch_event_by_type_codes`: Reads byte values at offsets 8, 14, and 15 of the event structure in a0.
- `frag_move_bsr_addq_movea_moveq_jsr_bra`: Short code fragment that copies a3 to the stack, then calls another routine, then adds 4 to a7, then copies a6 to the stack, then copies a3 to a1, then loads 34 into d0, then copies the memory at an offset from a6 to a6, then calls another routine, then copies the top of the stack to a6, then jumps to another point in the code.
- `frag_move_bsr_addq_movea_moveq_jsr_bra_2`: Short code fragment that copies a3 to the stack, then calls another routine, then adds 4 to a7, then copies a6 to the stack, then copies a3 to a1, then loads 58 into d0, then copies the memory at an offset from a6 to a6, then calls another routine, then copies the top of the stack to a6, then jumps to another point in the code.
- `frag_movea_jsr_movem_rts`: Short code fragment that copies a location in the code to a0, then calls the routine whose address is in a0, then restores saved registers from the stack, then returns.
- `allocate_and_dispatch_io_request`: Clears local variables and tests bit 4 of the byte at offset 16 of the structure in a3.
- `frag_move_movea_jsr_cmpi_bne_lea_rts`: Short code fragment that copies d0 to the stack, then copies a location in the code to a0, then calls the routine whose address is in a0, then copies the top of the stack to d1, then compares d1 with 4, then branches if the last result was not zero, then copies d0 to a0, then loads the address of a location in the code into a1, then copies a1 to the memory at an offset from a0, then returns.
- `frag_move_movea_jsr_moveq_rts`: Short code fragment that copies a6 to the stack, then copies a1 to a6, then calls another routine (2 times in a row), then copies 64 to a fixed memory address, then calls another routine, then copies the top of the stack to a6, then loads 1 into d0, then returns.
- `store_argument_and_return_one`: Saves the address-register input into a global variable and returns one.
- `update_table_and_fill_data`: Calls a routine, compares the result with a value at an offset from a table, and if they match and a specific bit is set, fills a block of memory with the constant a fixed address using a loop.
- `frag_lea_jsr_tst_beq_add_rts`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then tests d0, then branches if the last result was zero, then loads the address of a location in the code into a1, then adds d0 to the memory at a1, then loads the address of a location in the code into a1, then adds d0 to the memory at a1, then returns.
- `frag_cmpi_beq_addq_rts`: Short code fragment that compares the top of the stack with 95970, then branches if the last result was zero, then adds 1 to the memory at an offset from a6, then returns.
- `frag_cmpi_bne_movea_moveq_and_beq_move`: Short code fragment that compares the memory at an offset from a7 with 21264, then branches if the last result was not zero, then copies d3 to a0, then loads 24 into d0, then masks d0 with the memory at an offset from a0, then branches if the last result was zero, then copies the memory at an offset from a0 to the memory at an offset from a0, then jumps to another point in the code.
- `clear_flag_bit_then_call`: Takes a flag word from a library lookup when a configuration bit is set, or from a fixed low-memory address otherwise.
- `frag_move_cmpa_bne_clr_bra`: Short code fragment that copies a location in the code to the stack, then compares a0 with 0, then branches if the last result was not zero, then clears the stack, then copies d2 to the stack, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies a location in the code to the stack, then jumps to another point in the code.
- `frag_move_cmpa_bne_clr_bra_2`: Short code fragment that copies a location in the code to the stack, then compares a1 with 0, then branches if the last result was not zero, then clears the stack, then copies d0 to the stack, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_bra_4`: Short code fragment that copies a location in the code to the stack, then copies 2 to the stack, then jumps to another point in the code.
- `frag_move_cmpi_beq_bra`: Short code fragment that copies a location in the code to the stack, then compares d0 with an address, then branches if the last result was zero, then copies an address to the stack, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies a location in the code to the stack, then jumps to another point in the code.
- `find_device_entry_by_unit_number`: Calls library function negative 132 (a device-finding call) with the unit number from offset 8 of the stack argument.
- `frag_move_exg_jsr_movem_beq_addq_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then exchanges d0 and a6, then calls another routine, then exchanges d0 and a6, then copies a0 to d0, then restores saved registers from the stack, then branches if the last result was zero, then adds 8 to a7, then returns.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `find_entry_in_disk_table`: Checks bit 0 of a flag at offset 297 in the data structure pointed to by a6; if set, opens a file via a library call using a filename from a global string, otherwise uses a default pointer.
- `call_library_vector_636`: Library stub: loads a library base from a global variable and calls the library function at offset minus 636 of that base, returning its result to the caller.
- `frag_movea_cmpi_beq_jmp`: Short code fragment that copies a location in the code to a0, then compares the memory at a0 with 24832, then branches if the last result was zero, then jumps to the address in a0.
- `forward_to_next_routine`: Calls one further routine and returns with no result, adding no other work.
- `allocate_and_reverse_string`: Allocates memory via an OS library call at offset -228 from a6 with size 15; if allocation fails it returns zero.
- `measure_string_and_copy_backward`: Counts the length of a null-terminated string pointed to by a3 by scanning forward byte-by-byte until a zero terminator is found.
- `copy_bytes_backward_and_clear_flag`: Copies d0 plus one bytes backward from the buffer at a0 to the buffer at a1 using pre-decrement addressing in a loop.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `store_argument_and_return_one_2`: Saves the address-register input into a global variable and returns one.
- `frag_pea_move_rts`: Short code fragment that pushes the address of a location in the code onto the stack, then copies a location in the code to the stack, then returns.
- `call_handler_on_bit_test`: Checks if bit 8 is set in a word at offset 20 of a structure pointed to by a register, and if so, calls a routine through a pointer at an offset from a global variable.
- `call_set_signal`: Library stub: loads its arguments and the exec library base, calls SetSignal and returns its result to the caller.
- `frag_addq_subq_bne_clr_bge_jmp`: Short code fragment that adds 1 to the memory at an offset from a6, then subtracts 1 from the memory at an offset from a0, then branches if the last result was not zero, then clears the memory at an offset from a0, then subtracts 1 from the memory at an offset from a0, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `frag_bmi_subq_bra`: Short code fragment that branches if the last result was negative, then subtracts 1 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_movem_movea_jsr_bra`: Short code fragment that copies a0 to the stack, then saves registers on the stack, then copies an address to d7, then copies a fixed memory address to a6, then calls another routine, then restores saved registers from the stack, then copies the top of the stack to a0, then calls another routine, then copies the top of the stack to a0, then jumps to another point in the code.
- `unlink_head_and_free_node`: Removes the first node from a doubly linked list at offset 16 of the structure in a0 by updating the head pointer and the back-pointer of the next node, then reads the flags word at offset 8 of that node.
- `unlink_node_from_doubly_linked_list`: Increments a 16-bit counter at offset 14 of the structure in a2, then calls an OS library function via offset -324 from a6 with a size of 16 bytes.
- `frag_addq_bne_jmp`: Short code fragment that adds 1 to the memory at an offset from a6, then adds 1 to the memory at an offset from a0, then branches if the last result was not zero, then adds 1 to the memory at an offset from a0, then jumps to another point in the code.
- `send_command_with_interrupt_disable`: Tests the longword at offset 40 of the structure in a0; if zero it branches away.
- `check_stack_bounds_and_call_handler`: Saves a2, loads the task control block from offset 420 of a6, and checks whether the current stack pointer in a7 falls within the bounds stored at offsets 54 and 58 of that block.
- `check_stack_bounds_call_handler`: Saves register a2 on the stack, then loads a pointer from offset 420 of the structure in a6 and checks whether the current stack pointer falls within the bounds stored at offsets 54 and 58 of that pointed-to structure.
- `store_library_base_globals`: Copies the second address register and the base register into two global slots and returns the value one.
- `frag_cmpi_beq_jmp`: Short code fragment that compares the memory at an offset from a1 with 2000, then branches if the last result was zero, then jumps to another point in the code.
- `compare_and_set_field_value`: Compares the 16-bit value at offset 28 of the structure in a1 with 9; if not equal it branches away.
- `release_semaphore_via_handler`: Loads a function pointer from a global address and calls it via jsr, then copies the result from a6 to a1.
- `tiny_movea_rts`: Small routine of 2 instructions that copies a1 to a6, then returns.
- `frag_tst_beq_lea_jsr_moveq_rts`: Short code fragment that tests d0, then branches if the last result was zero, then loads the address of the memory at an offset from a1 into a0, then calls another routine, then loads 1 into d0, then returns.
- `install_cd_audio_device_driver`: Allocates memory, copies an embedded driver template into it, opens cd.device with a 48-byte IORequest, validates the hardware type and revision from the unit structure, installs the interrupt server at priority 5, then closes the device.
- `release_resources_and_close_device`: Calls a routine at an offset from a pointer in a global variable, then calls a routine at an offset from a global variable three times to free memory using the address in a6.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `frag_subq_beq_moveq_rts`: Short code fragment that subtracts 1 from the memory at an offset from a1, then branches if the last result was zero, then loads 0 into d0, then returns.
- `copy_state_byte_and_clear_flag`: Stores the value 30 as a byte at offset 6 of the structure in a1, saves registers a4 and a6 on the stack, then reads a byte from offset 294 of the structure pointed to by the first pointer in a4.
- `frag_tst_bne_move_bra`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was not zero, then copies 1 to the memory at an offset from a4, then copies the memory at an offset from a6 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_cmpi_bne_move_cmp_bra`: Short code fragment that compares the memory at an offset from a4 with 1, then branches if the last result was not zero, then copies the memory at an offset from a6 to d0, then compares d0 with the memory at an offset from a4, then branches if the last result was not zero, then copies 2 to the memory at an offset from a4, then jumps to another point in the code.
- `validate_and_copy_data`: When the state byte at offset 7 of the structure in a4 equals 2, checks multiple conditions across two data tables (accessed via pointers at offsets 44 and 40 of a6): verifies nibble values equal 5 and 4, that a sum of three bytes equals -1, that certain bytes are zero, that bit 2 is set, and that another nibble equals 2.
- `frag_cmpi_beq_jmp_2`: Short code fragment that compares the memory at an offset from a1 with 10, then branches if the last result was zero, then jumps to another point in the code.
- `frag_clr_move_movea_jsr_rts`: Short code fragment that clears the memory at an offset from a1 (2 times in a row), then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then returns.
- `frag_movem_jsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `unlink_memory_node`: Validates two pointer arguments, traverses a linked list of memory nodes checking bounds, calls a library function via offset -192, then unlinks the target node from its doubly-linked list by patching forward and backward pointers of adjacent nodes.
- `frag_subq_move_movea_jmp`: Short code fragment that subtracts 4 from a1, then subtracts 8 from a1, then copies a1 to d0, then copies the memory at a1 (advancing a1) to a0, then copies the memory at a1 to a1, then copies a0 to the memory at a1, then copies a1 to the memory at an offset from a0, then copies d0 to a1, then jumps to another point in the code.
- `call_library_vector_108`: Library stub: loads a library base from a global variable and calls the library function at offset minus 108 of that base, returning its result to the caller.

### EIGHTY

- `close_libraries_and_restore_registers_2`: Saves registers d2-d7 and a2-a6 on the stack, calls two subroutines for initialization, then checks two global library pointers; if either is non-null it loads the system library base and calls CloseLibrary to close it.
- `dispatch_parsed_command_string_2`: Copies four bytes from a pointer in d7 into a global buffer, then compares the result against question-mark, 'on', '*off', and 'info' tokens after byte-swapping and OR-ing with spaces.
- `open_dos_and_intuition_libraries_2`: Calls FindTask with a null argument to get the current task, then checks a field at offset 172 of the returned task structure; if nonzero it opens intuition.library via OpenLibrary and stores the result in a global pointer, then opens dos.library via OpenLibrary and stores that result in another global pointer.
- `initialize_message_structures_and_send`: Calls an OS library function with a message port from offset 160 of a5, then builds linked message structures in global memory by setting forward/back pointers, a type field of 25, and a shifted address.
- `allocate_tagged_memory_node_2`: Loads a pointer from offset 120 of the structure in a2 into a4; if null it uses the address at offset 120 itself as the target.
- `traverse_linked_list_2`: Traverses a linked list by following pointers until a specific value is found, then executes a function pointer from a global variable.
- `find_das_node_in_list`: Walks a linked list starting from the pointer at offset 120 of the structure in a2, checking each node for the four-byte tag 'DAS\0' at offset 4 and following the next-pointer at offset 0 when not found.
- `copy_structured_data_2`: Copies several fields from a source structure into a destination buffer using multiple function calls.
- `call_library_vector_48_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 48 of that base, returning its result to the caller.
- `filter_and_rebuild_intuiwidgets_2`: Calls helper routines to prepare, then iterates through up to 7 linked-list nodes starting at offset 62 of the structure in a2.
- `configure_window_and_refresh_display`: Calls two subroutines, then retrieves a graphics resource via a library call and stores it in d5.

### Echo

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra_6`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_echo_buffer_and_invoke`: Stores an entry index divided by 4 into the pointer in a1, then makes two indirect calls via a5 with command 364 using source addresses at offsets 424 and 448 of a structure from offset 312 and 292 of a2.
- `compute_echo_buffer_bounds`: Reads an entry index from the structure in a1, looks up its properties via a table in a0, and stores start/end/count values at offsets 328 through 340 of the a1 structure.
- `frag_move_bra_7`: Short code fragment that copies the memory at an offset from a1 to d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `update_echo_buffer_index_bounds`: Sets the value at offset 328 of the structure in a1 to 1, then checks whether a longword at offset 12 plus four times the value at offset 0 of that structure (indexed into a0) is nonzero and whether the field at offset 332 is also nonzero.
- `frag_move_bra_8`: Short code fragment that copies the memory at an offset from a1 to d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `iterate_and_call_handler`: Copies values between fields at offsets 336, 332, 340, and 344 in a structure pointed to by a1, then loops while a counter is within bounds, indexing into a table via a0 with left-shifted indices, reading a byte, and calling a handler function through a5 with parameters set up in d0, d1, and a4.
- `frag_move_lsl_tst_bne_moveq_movea_jsr_b`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was not zero, then loads 10 into d1, then copies 352 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `check_flag_and_invoke_handlers`: Tests a longword at offset 584 of the structure in a2; if nonzero, calls a handler via a5 with command 364 and a4 from offset 264, then another call with command 352 and a4 from offset -104, and if the result is nonzero makes a third call with d1 cleared, command 352, and a4 from offset 224, before jumping through a6.

### cls

- `initialize_library_resources`: Compares a byte at a0 to 63, then if not equal, uses a library base pointer to call several functions with specific arguments and offsets.

### CENTREECHO

- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `parse_command_line_and_write_output`: Saves d0 and a0 into global variables, then calls a routine to parse input text.
- `parse_two_digit_decimal_value`: Advances past leading whitespace in a global text pointer until it finds a space or newline character, then scans backward over up to two characters converting valid ASCII digits into a decimal integer using positional weighting by powers of ten, and stores the resulting value into a global variable.
- `frag_movem_bsr_move_movea_jsr_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then copies a fixed memory address to d1, then copies a fixed memory address to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `delay_until_byte_matches`: Loads a pointer from register d2 into a0, reads a byte from a global variable into d6, calls another routine via bsr, then enters a loop that delays using the value stored at offset 4 of a global structure and writes one byte to the stream pointed to by a0, repeating until the next byte at the pointer matches the saved global byte.
- `frag_movea_tst_bne_move_sub_subq_rts_2`: Short code fragment that copies d2 to a0, then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then copies a0 to d3, then subtracts d2 from d3, then subtracts 1 from d3, then returns.
- `call_write_2`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `open_dos_and_get_streams`: Opens dos.library via exec.OpenLibrary using a name string from a global variable, storing the library base in another global; if successful, it calls dos.Input and dos.Output through that library to obtain standard input and output handles, saving them to two more globals.
- `call_close_library_2`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `match_case_insensitive_pattern_2`: Compares characters from a global text pointer against a pattern pointed to by a4, masking each text character with 95 for case-insensitive matching; if the pattern byte is 255 it branches to one exit path, if 0 then to another; on a full match it advances the text pointer and returns.
- `frag_tst_bne_addq_rts_2`: Short code fragment that tests the memory at a4 (advancing a4), then branches if the last result was not zero, then adds 1 to a4, then returns.

### FASTEXEC

- `install_fast_exec_handler_2`: Checks that the OS version is at least 37, opens the library named by a string containing 'FORCE24BIT/S' and 'RESET=REBOOT/S', calls an installation routine with the library base, then closes the library and returns the result.
- `install_fast_exec_handler`: Searches for an existing Fast_Exec entry, allocates 424 bytes of memory, copies a template into it, initializes linked-list pointers and node fields, links the new node into global handler lists in the Exec base, sums kicktag data, clears the CPU cache, and returns success or failure.
- `search_linked_list_for_string`: Walks a linked list starting from the node in a0, following pointers at offset 0, and for each node checks whether the string pointer at offset 10 is nonzero; if so it compares that string byte-by-byte against the input string in a1 using cmpm, returning the matching node or zero if no match is found.

### Pengo (1994)(MartinSoft).adf:MartinSoft_Pengo

- `run_with_conditional_task_setup`: Clears a flag byte, looks up a task structure through a table-indirect call, and if its field at offset 172 is zero runs two setup routines and records a flag.
- `initialize_game_engine`: Disables DMA and interrupts, checks for cache hardware via the exec library flags to select one of four timer periods (200, 500, 600, or 700), reads CIA-B timer values across a loop of 256 iterations to find the maximum, then calls a sub-routine.
- `frag_moveq_jsr_dbra_rts`: Short code fragment that loads 120 into d7, then calls another routine (2 times in a row), then loops back while counting down d7, then returns.
- `open_and_read_highscore_file`: Opens the dos.library, opens the file S:Pengo.hiscore in read mode (mode 1006), reads up to 800 bytes into a global buffer at a fixed address, then closes the file and library.
- `create_and_write_highscore_file`: Opens the dos.library, opens the file S:Pengo.hiscore in new/read-write mode (mode 1005), writes 800 bytes from a global buffer to the file, then closes the file and library.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 41139 to d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `frag_lea_move_ror_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 199 to d7, then copies the memory at a0 to d0, then rotates d0 right by 1, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `rotate_words_between_markers`: Scans a global memory region for two consecutive sentinel values of the same 32-bit constant, then rotates each long word between those markers left by one bit using a loop.
- `frag_lea_move_rol_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 199 to d7, then copies the memory at a0 to d0, then rotates d0 left by 1, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `frag_btst_beq_rts`: Short code fragment that tests bit 7 of a fixed memory address, then branches if the last result was zero, then tests bit 6 of a fixed memory address, then branches if the last result was zero, then returns.
- `zero_six_audio_buffers`: Clears six separate global buffers of 128 bytes each by writing zero to every byte position across all six pointers in a loop that counts down from 127.
- `play_audio_sample_period_208`: Stops DMA audio, sets AUD3LEN to 2 and points AUD3LCH to the first global buffer, then busy-waits 500 iterations.
- `play_audio_sample_period_7226_muted`: Calls a delay routine three times (each with argument 5) interleaved with audio register writes.
- `play_audio_sample_period_416`: Stops DMA audio, sets AUD3LEN to 2 and points AUD3LCH to the first global buffer, then busy-waits 500 iterations.
- `play_audio_sample_period_222`: Stops DMA audio, sets AUD3LEN to 2 and points AUD3LCH to the second global buffer, then busy-waits 500 iterations.
- `play_audio_sample_with_cooldown`: Decrements a global counter by one; if it goes negative, resets it to 15 and plays an audio sample from the third global buffer with AUD3LEN set to 981, AUD3PER to 222, AUD3VOL to 64, enabling DMA audio.
- `play_audio3_sample_first`: Stops DMA audio, sets AUD3LEN to 2 and points AUD3LCH at a sample in chip RAM, then waits 500 iterations.
- `play_audio3_sample_with_delay`: Disables DMA, sets audio channel 3 to play a sample from chip RAM with length 2, then busy-waits for 500 iterations.
- `play_audio3_with_cooldown`: Decrements a global counter by one; if it is still non-negative the routine returns immediately.
- `compare_byte_arrays_find_mismatch`: Iterates over rows indexed from 1 to 20, comparing 8 bytes at offset 24 of a base table against 8 bytes in a second table whose row stride is 40.
- `clear_buffer_and_format_digits`: Fills 40 bytes of a display buffer with spaces, then reads a global word, adds one, divides by ten, and writes the resulting two-digit decimal value into the buffer at offset 36.
- `read_keyboard_scan_codes`: Sets the COPPER high byte, calls a setup routine, then loops reading the CIAA keyboard serial data register while strobing it via bit 6 of CIAA_CRA.
- `insert_high_score_entry`: Shifts entries downward in a table of 40-byte records to make room at the position indicated by a global counter, then writes a name from a 16-byte buffer into the new entry; if the name buffer is all spaces it substitutes a default name, or an alternative if a flag register is nonzero.
- `compare_two_byte_arrays`: Compares two byte arrays of 21 rows by 8 columns, where the source starts at offset 24 of a global buffer and the destination is indexed with a stride of 40 bytes from another global table.
- `clear_buffer_and_display_numbers`: Fills 40 bytes of a global buffer with spaces, then reads a 16-bit global counter, increments it, divides by 10, and writes the resulting two-digit decimal value at offset 36 of that buffer.
- `frag_move_tst_bpl_rts`: Short code fragment that copies d0 to a fixed memory address, then tests a fixed memory address, then branches if the last result was not negative, then returns.
- `poll_cia_fire_buttons`: Stores its argument into a global variable, then polls CIAA_PRA for bits 7 and 6 (fire buttons).
- `copy_8_byte_sprite_rows`: Sets COP1JMP to a coprocessor address, then copies 415 rows of 8 bytes each from a source at chip memory address a fixed address to a destination at a fixed address, advancing both pointers by 32 bytes per row.
- `copy_16_byte_sprite_rows`: Sets COP1JMP to a coprocessor address, then copies 415 rows of 16 bytes each from a source at chip memory address a fixed address to a destination at a fixed address, advancing both pointers by 24 bytes per row.
- `copy_8_byte_wide_rows`: Sets COP1JMP to a coprocessor address, then copies 251 rows of 8 bytes each from a source at chip memory address a fixed address to a destination at a fixed address, advancing both pointers by 32 bytes per row.
- `copy_8_byte_rows_set_copjmp`: Copies 415 rows of 8 bytes each from a source at chip memory address a fixed address to a destination at a fixed address, advancing both pointers by 32 bytes per row.
- `copy_8_byte_rows_pre_copjmp`: Sets COP1JMP to a coprocessor address, then copies 415 rows of 8 bytes each from a source at chip memory address a fixed address to a destination at a fixed address, advancing both pointers by 31 bytes per row.
- `copy_8_byte_rows_set_copjmp_end`: Copies 415 rows of 8 bytes each from a source at chip memory address a fixed address to a destination at a fixed address, advancing both pointers by 32 bytes per row.
- `copy_15_byte_rows_pre_copjmp`: Sets COP1JMP to a coprocessor address, then copies 415 rows of 15 bytes each from a source at chip memory address a fixed address to a destination at a fixed address, advancing both pointers by 25 bytes per row.
- `copy_bitmap_rows_to_buffer`: Sets the COP1LC high register, then copies a block of data in two nested loops: an inner loop transfers 15 bytes from one global address to another using post-increment pointers, and after each row both source and destination pointers are advanced by 25 bytes.
- `poll_joystick_and_keyboard_input`: Sets the COP1LC high register and repeatedly reads the CIAA serial data register while toggling bit 6 of the CIAA control register to clock in a byte, rotating it right through carry.
- `reset_game_state_variables`: Reads two bytes from a table indexed by a global offset, multiplies each by 16, and stores the results as pixel-coordinate globals.
- `frag_jsr_lea_move_dbra_rts`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a0, then loads the address of the memory at an offset from a0 into a0, then copies 7979 to d7, then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `blit_single_sprite_row`: Reads a byte from the buffer in a0, subtracts 32, and multiplies by 2 to compute an offset into a source table for the blitter A pointer.
- `blit_sprite_grid_block`: Reads a byte from the buffer in a0, subtracts 32, and multiplies by 2 to compute a source-table offset.
- `blit_tile_rows_poll_ciaa_input`: Stores high D7 into two consecutive global words, adds 80 to D7 and stores it into two more global words, then loops over an outer counter (from D4) and an inner counter of 40 iterations, blitting word-wide tile data from a source table indexed by the byte at pointer a0 into chip memory via the blitter.
- `process_puzzle_game_logic`: Checks if a game mode flag is set and resets four grid values to 24, then branches based on whether the mode equals 2.
- `update_pengo_blt_animation`: Updates animation state by incrementing a frame counter, checking collision with global coordinates at offsets 10B8 and 10BE, and decrementing a countdown timer at offset 105E. When the timer expires it calls subroutines to trigger effects or sounds.
- `process_level_completion_triggers`: Checks whether all required grid cells have been cleared for the current level (selected by a global state variable), and if so triggers completion sequences including playing sounds, updating score counters, setting camera positions, and transitioning to the next level or ending the game.
- `process_screen_one_layout`: Checks that a global state variable equals 1, then copies 256 bytes from a source table to a destination buffer.
- `process_screen_two_layout`: Checks that a global state variable equals 2, then copies 256 bytes from a source table to a destination buffer.
- `process_screen_three_layout`: Checks that a global state variable equals 3, then copies 256 bytes from a source table to a destination buffer.
- `process_keyboard_scancode_dispatch`: Reads a byte from the CIAA keyboard serial data register by strobing bit 6 of the control register, rotates it right by one bit, then dispatches on the resulting scancode value through a chain of comparisons.
- `frag_bsr_lea_tst_beq_rts`: Short code fragment that calls another routine (3 times in a row), then loads the address of a fixed memory address into a0, then tests a fixed memory address, then branches if the last result was zero, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_bsr_lea_rts`: Short code fragment that calls another routine (3 times in a row), then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `wait_for_f_key_press`: Calls a setup routine, then loops reading the CIAA keyboard serial data register while strobing it through bit 6 of CIAA_CRA. It rotates the scanned byte right by one bit and compares against 102 (the scan code for the F key), repeating until that key is detected, at which point it returns.
- `blit_two_form_pairs`: Calls another routine twice to prepare blitter source pointers for two chip-memory addresses, then configures the Amiga custom blitter registers each time with BLTCON0 set to 4066, all four modulo registers set to 28, BLTA path from d1, BLTB path offset by a constant from d1, BLTC and BLTD paths to fixed chip-memory addresses, and BLTSIZE set to 4102 for a 256-by-256 pixel block.
- `blit_eight_tile_rows`: Loops eight times using d7 as the counter, computing an offset from the loop index shifted left by one, and calls another routine twice per iteration to prepare blitter sources before configuring the blitter with BLTCON0 set to 4066, all four modulo registers set to 38, BLTA path from a base address plus the computed offset, BLTB path offset by a constant, and BLTSIZE set to 4097 for a 256-by-1 pixel block.
- `blit_four_form_blocks`: Calls another routine four times in sequence without looping, configuring the blitter after each call: first two blocks use modulo 30 and BLTSIZE 4099 from source addresses near a common base, then two more blocks use modulo 26 and BLTSIZE 4103 from a different pair of source addresses, all with BLTCON0 set to 4066.
- `blit_six_form_blocks`: Calls another routine six times in sequence without looping, configuring the blitter after each call: first two blocks use modulo 30 and BLTSIZE 4099, next two use modulo 26 and BLTSIZE 4103 from a different source pair, then the final two use modulo 38 and BLTSIZE 4097 from yet another source pair, all with BLTCON0 set to 4066.
- `process_menu_input_selection`: Polls CIAA_PRA for fire button presses and reads CIAA_SDR for keyboard scancodes, dispatching actions based on decoded key values (61 toggles beam position via BEAMCON0, 47 resets counters and decrements a lives variable, others trigger screen-clearing sequences with specific tile data).
- `wait_for_fire_button`: Sets COP1LCH to one of two values depending on whether a global flag is nonzero, stores the value 1020 into a global variable, calls another routine, then loops polling CIAA_PRA until both bits 7 and 6 are set and the global variable at offset 6330 is non-negative, calling another routine each iteration.
- `poll_keyboard_set_direction`: Loops continuously: sets COP1 jump location based on whether a global word is zero, then polls the CIAA serial data register for keyboard scancodes by toggling bit 6 of the CIAA control register and rotating the byte right.
- `update_scroll_with_joyfire`: Initializes a global coordinate variable to 493 and enters a loop polling bit 7 of CIAA_PRA for the joystick fire button.
- `update_scroll_short_range`: Initializes a global variable at offset FA2 to 1340 and a coordinate variable to 147, then loops polling bit 7 of CIAA_PRA for the joystick fire button.
- `update_scroll_tiny_range`: Initializes a global variable at offset FA4 to 60 and a coordinate variable to 33, then loops polling bit 7 of CIAA_PRA for the joystick fire button.
- `increment_scroll_offset_loop`: Initializes a global coordinate variable to 6 and loops polling bit 7 of CIAA_PRA for the joystick fire button.
- `decrement_scroll_dual_offset`: Initializes a global coordinate variable to 42 and loops polling bit 7 of CIAA_PRA for the joystick fire button.
- `advance_pseudo_random_sequence`: Loops 252 times, each iteration reading three consecutive global words forming a state triple, adding the first two into the second slot, rotating the third right by one bit through carry, adding that result into the first slot, storing the updated triple back to the globals, and writing the first and second values into two separate longword arrays indexed by the loop counter.
- `advance_row_counter_and_update`: Increments a global index variable, wrapping it to zero when it reaches 144, then loops for a count read from a global variable at offset 1036.
- `check_counters_and_trigger_update`: Reads two global word variables at offsets 6338 and 6340, adds them, and if the sum equals 2 or both globals at offsets 4196 and 4198 equal 1000, calls four sub-routines in sequence to perform a screen update.
- `decrement_timer_trigger_audio`: Decrements a global countdown variable at offset 1038; when it reaches zero, calls an audio routine, then scans three pairs of word-sized entries in two adjacent tables.
- `check_matching_word_pairs`: Loops four times comparing a 16-bit word at one global array against the constant 3 and a corresponding word in another array for nonzero; if any pair matches both conditions it stores the value 4 into a global byte, otherwise after all iterations it stores the value 6 into that same global byte.
- `adjust_coordinate_with_bounds`: Checks whether a global variable at offset 103C is below 200; if so and another flag at offset 1078 is zero, it adds 2 to a coordinate variable at offset 1072, wrapping via a helper routine if the result reaches 224.
- `advance_grid_position_wrap`: Increments two coordinate counters, wrapping each at bounds of 18 and 50 respectively, then reads a word from a table indexed by the first counter and a byte from another table indexed by the second, storing both results into global variables.
- `cascade_decrement_byte_counters`: Cascadingly decrements eight consecutive word-sized global variables (at offsets 0FC8 through 0FD6) that each act as a countdown timer with threshold 10: when the highest counter reaches zero it subtracts 10 and increments the next lower counter, propagating upward.
- `cascade_decrement_word_counters`: Cascadingly decrements eight consecutive word-sized global variables (at offsets 0FD8 through 0FE6) that each act as a countdown timer with threshold 10: when the highest counter reaches zero it subtracts 10 and increments the next lower counter, propagating upward.
- `check_puzzle_completion_and_trigger`: Checks four pairs of 16-bit values starting at two global tables, returning early if any pair fails (second value not equal to three or first value less than sixteen); if all pass, it resets the first table entries to five thousand and decrements a countdown variable, or calls six sub-routines when that countdown is zero.
- `render_pengo_level_frame`: If a global flag is zero, selects a COP1 list based on another global variable, then loops 112 times blitting two screen regions per iteration using the Amiga blitter with BLTCON0 set to 2544 (fill mode), computing source addresses from a base table offset by the loop counter multiplied by 224.
- `run_frame_update_sequence`: Calls three sub-routines in sequence, passing constants 24 and 399 as arguments to the second and third.
- `load_level_data_and_init`: Checks a global level identifier against several constants; for each match it calls sub-routines to load bitmap data into chip memory at different offsets (such as an address, an address, an address, etc.) and then resets numerous game-state variables including scores, timers, and positions.
- `copy_words_to_global_table`: Copies four consecutive 16-bit words from the source buffer pointed to by a1 into a global table starting at offset 10A8 using post-increment addressing, then calls another routine before returning.
- `frag_lea_moveq_move_mulu_adda_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads 0 into d0, then copies a fixed memory address to d0, then multiplies d0 by 256 (unsigned), then adds d0 to a1, then copies 255 to d7, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `scan_grid_for_empty_cells`: Checks that a global flag at offset 4298 is nonzero and two other globals at offsets 4284 and 4290 are zero, then scans a 14-by-14 byte grid starting at a fixed address with row stride 16, exiting early if any cell is nonzero; if all cells are zero it calls four sub-routines in sequence.
- `detect_three_consecutive_tile_type`: Scans two interleaved 14-by-14 byte grids (one with stride 2, one with stride 16) starting at a fixed address, counting consecutive bytes equal to 2 in each row and triggering an update when the count reaches 3; if no match is found in either grid it returns without calling any sub-routine.
- `scan_grid_for_value_two`: Scans a byte array from a fixed base address in three sequential passes of up to 256 bytes each, recording the index where value 2 is first found in each pass into d0, d1, and d2.
- `check_neighbors_for_value_two`: Computes a pointer by adding d2 to a fixed base address plus one, then compares the byte at four offsets (plus 1, minus 1, plus 16, minus 16) against the value 2.
- `check_four_neighbors_for_value`: Computes an address by adding d3 to a base constant and advancing by two, then compares the byte at four offsets relative to that pointer (plus one, minus one, plus sixteen, minus sixteen) against the value 2, branching forward past all checks if any match, otherwise falling through with no action.
- `frag_bsr_rts`: Short code fragment that calls another routine (5 times in a row), then returns.
- `copy_and_initialize_grid`: Copies 256 bytes from a source table to a destination buffer, then loops four times reading two word entries from separate tables, computing a grid address by shifting one right by 4 and masking the other with fff0, clearing three bytes at offsets -16, 0, and +16 from that address, and filling eight longwords across the grid region with the pattern a fixed address.
- `select_nearest_x_boundary`: Reads a coordinate from a1 and subtracts it from two global x-boundary values, reads another coordinate from a2 and subtracts it from two global y-boundary values, takes the absolute value of each difference, sums the vertical distances into d1 and horizontal distances into d2, then returns in d6 whichever x-boundary is closer based on comparing d1 to d2.
- `select_nearest_y_boundary`: Performs the same boundary-distance computation as R2 but selects from the y-boundary globals instead: after computing absolute differences and summing vertical into d1 and horizontal into d2, it returns in d6 whichever y-boundary global is nearer based on comparing d1 to d2.
- `check_first_entity_proximity`: Checks that a global x-coordinate at offset 1064 is not equal to 1000 and that a flag at offset 104C is zero, then verifies the entity's position is within plus or minus 6 units of two boundary values in both x and y; if all conditions pass it stores 100 into a global at offset 10CC and 40 into the flag at offset 104C.
- `check_second_entity_proximity`: Mirrors R4 for a second entity: checks that a global x-coordinate at offset 1068 is not 1000 and a flag at offset 104E is zero, verifies the position is within plus or minus 6 of two boundary values in both axes, then stores 100 into a global at offset 10D2 and 40 into the flag at offset 104E.
- `run_level_tick_state_machine`: Decrements a global frame counter at offset 103A, resetting it to 800 on underflow, then advances a spawn index at offset 10B0 (wrapping at 50) and reads two coordinate bytes from a table at 10E4C, scaling them by 16 or 10 into pixel positions at offsets 106C and 106E.
- `update_lesser_timer_pair`: Compares two global timer values at offsets 0FB4 and 0FBC; if the second is smaller it stores d4, the constant 150, d2, and d3 into the four words starting at offset 0FBA, otherwise it stores the same values into the four words starting at offset 0FB2.
- `process_event_dispatch`: Decrements a global countdown timer at offset 103C, resetting it to 2400 on underflow; if the timer exceeds 200 and two camera coordinate pairs are within a threshold of six pixels of each other, calls a routine and resets the timer to 600.
- `process_level_event_dispatch`: Checks whether a global score has reached 1000 and whether a camera position is within bounds of a target, then resets a countdown timer to 600 and dispatches on an event-type variable using a jump table with cases from 0 through 20 in steps of 2.
- `check_pengo_collisions_and_update_state`: Checks if two coordinate pairs stored in global variables are within 6 units of each other, triggering collision logic that resets a timer to 800.
- `process_first_entity_collision_grid`: Loops over four entries in parallel arrays starting at offsets 1080, 1088, 10A0, and 10A8.
- `process_second_entity_collision_grid`: Mirrors the structure of R4 but reads its position globals from offsets 10BE and 10C0, writes aligned positions to offsets 1016 and 1018, increments a counter at offset 101A, and checks an enable flag at offset 10C2 instead of 10BC. The speed calculation and clamping logic are identical.
- `toggle_matching_pair_bit_one`: Iterates over four entries in two parallel tables of type codes and coordinates, skipping entries with type 3 or mismatched types; when two different entries share the same type, have zero at offset 24, and are within plus or minus 14 units in both x and y, it compares their type fields from a separate table and toggles bit 1 of byte 1 in the corresponding entry.
- `advance_first_player_state_machine`: Increments a global word at offset 1034 by 2, then checks a countdown at offset 101E. If nonzero it decrements the countdown, sets a mode flag at offset 101C to 2, calls two sub-routines, and stores 100 into offset 10CC and 400 into offset 104C.
- `advance_second_player_state_machine`: Increments the same global word at offset 1034 by 2, then checks a countdown at offset 1022.
- `update_first_player_collision`: Decrements a global cooldown counter at offset 104C, then loops four times over parallel arrays of coordinates, state flags, and type values starting at offsets 1080, 1088, 10A0, and 10A8.
- `update_second_player_collision`: Mirrors the first-player collision routine but uses a separate global position at offset 1068, a separate cooldown counter at offset 104E, and distinct globals for state (offsets 0FEE, 0FF2, 1020, 10D2).
- `check_tile_collision_flags`: Loops over three parallel arrays of four entries, checking each entry's type at offset 24 and state at offset 16 for specific values.
- `process_entity_directional_movement`: Checks a global mode variable and branches to directional logic; otherwise it iterates through an entity array, reading type and game-mode from each entry, then dispatches movement based on direction values 1 through 8.
- `check_tile_collision_set_direction_2`: Calls a shared routine, checks whether a global flag at offset 1044 is zero and whether a state variable in d5 is not equal to one; if both conditions hold, it computes a tile-map address from two coordinate values (dividing the first by 16 and masking the second with ffff0h), adds an offset of one row, and tests the byte at that tile-map position.
- `check_tile_and_set_direction`: Calls another routine, checks a global flag and compares a state variable against 2, then computes a tile-map address from two coordinate values using division by 16 and masks.
- `check_tile_collision_set_direction`: Checks whether a global flag is zero and a state variable differs from 3, then computes a tile-map address from two coordinate values (dividing one by 16 and masking the other to a multiple of 16) and tests a byte at that address.
- `compute_entity_direction_from_neighbors`: Computes a direction value (0 through 3) for an entity by examining four adjacent cells in a tile map at offsets minus one, plus one, minus sixteen, and plus sixteen from the entity's grid position.
- `process_entity_movement_direction`: Iterates over an array of entity structures (up to a count), reading each entity's type from offset 0 and game-mode from offset 8, then dispatches movement logic based on type values 0 through 3.
- `dispatch_game_state_machine`: Reads a global state variable at offset 4116 and dispatches on its value: states one through four each increment specific timer counters (at offsets 4050, 4052, 4070) by fixed amounts and call a spawn routine with coordinates from offsets 4280/4282 and a type constant.
- `dispatch_timer_event_type`: Reads a global event-type variable and dispatches on its value (1 through 4): each case increments one or two consecutive word-sized timer counters at offsets 0FE2, 0FE4, and 0FE6 by amounts of 1, 2, or 5, then calls a spawn routine with coordinates from globals at offsets 10BE/10C0 and a type code.
- `process_tile_movement_direction`: Reads a direction state variable and advances pixel coordinates by four units per step in the corresponding axis-aligned direction (up, right, down, left).
- `process_tile_movement_direction_2`: Reads a global direction variable (values 1 through 4) and advances a pair of pixel-coordinate globals by four pixels in the corresponding axis-aligned direction, then checks whether both coordinates are aligned to a 16-pixel boundary.
- `update_scroll_position`: Reads a direction value and adjusts two global coordinate variables by steps of 2, then checks if they align to 16-pixel boundaries; if aligned or reachable within one pixel step, it snaps the coordinates and clears a scroll flag.
- `move_second_entity_toward_target`: Performs the same directional movement logic as R9 but for a second entity using coordinates at offsets 1068 and 106A, direction from offset 10D0, an extra-step flag at offset 0FEE, and a movement-pending flag at offset 10D8; adjusts by plus or minus 2 per step and snaps to 16-aligned boundaries before clearing the pending flag.
- `blit_four_tile_pairs`: Reads a global counter, increments it, and computes row and column indices by dividing by 10.
- `blit_single_strip_201f`: Reads a global coordinate, divides by 16 to compute a vertical offset into a destination buffer, and performs a single blit of size 8223 pixels from a fixed source address using mode 18 for A and mode 98 for D, after calling the blitter-wait routine.
- `compute_blit_dest_and_configure`: Reads a 16-bit value from a global variable, divides it by 16 to compute an index, then derives two related values: one used as a blitter destination pointer offset into a data table, and another passed to a helper routine whose result is written to the blitter control registers.
- `blit_single_strip_2001`: Reads a global coordinate, subtracts 16 then divides by 16 to compute a vertical offset into a destination buffer, and performs a single blit of size 8193 pixels from a fixed source address using mode 78 for A and mode 158 for D, after calling the blitter-wait routine.
- `configure_blit_strip`: Computes source and destination addresses from a global variable by dividing it by 16 and scaling, then calls another routine to obtain blitter control values.
- `configure_blit_and_start`: Reads a global word value, computes a destination address by adding 490, dividing by 16, multiplying by 3, and adding to a base table address, then calls another routine to obtain blitter control values.
- `blit_strip_with_sign_check`: Reads a global coordinate, adds 490 then divides by 16 to compute a vertical offset into a destination buffer.
- `configure_blit_and_start_2`: Reads a 16-bit value from a global variable at offset FA2, adds 490 and divides by 16 to compute a destination address into a table.
- `blit_four_by_four_grid_1002`: Runs a nested loop of 4 by 4 iterations.
- `blit_four_by_four_grid_alt`: Runs a nested loop of 4 by 4 iterations similar to R9 but reads from a different global counter and uses a slightly different base address for the destination table.
- `blit_form_layer_one`: Loops three times, each iteration computing blitter control words from a counter derived from a global variable at offset 4094 and setting all four blitter modulo registers to 36.
- `blit_form_layer_two`: Identical in structure to the first layer routine but reads its loop counter from a global variable at offset 4130 instead of 4094, and uses a different base destination address for the chip memory pointer.
- `blit_pengo_sprite_frames`: Checks two one-shot flags in global variables and, if triggered, increments a frame counter and calls helper routines before proceeding.
- `setup_blt_sprite_copies`: Checks two global flags, optionally increments a global counter and calls subroutines, then repeatedly configures blitter registers to copy sprite data from a source table into destination buffers indexed by values read from consecutive global word variables at offsets 4056 through 4070.
- `blit_single_form_panel`: Checks a global flag at offset 4006; if zero it returns immediately, otherwise it computes a destination pointer by adding an offset derived from the flag value multiplied by 160 to a base address.
- `blit_form_pair_one`: Takes an index in d1, stores the value 1 into a word at offset 4086 plus that index, then computes a chip memory destination address by adding the index shifted right by one and multiplied by 2560 to a base.
- `blit_form_strip_one`: Loops five times (counter from 4 down to 0), each iteration computing a destination address by adding the loop counter plus 5 multiplied by 2560 to a base pointer.
- `blit_form_strip_two`: Same loop structure as the first strip routine with five iterations, but uses a different base destination pointer at offset 4130 and a different second blit destination computed by subtracting from and adding to a constant.
- `blit_form_pair_two`: Mirrors the first pair routine but reads its index from d1, stores 1 into a word at offset 4088 plus that index, and uses a different base destination pointer at offset 4130.
- `blit_form_sprite_one`: Reads a global value at offset 4164 and exits if it equals 1000.
- `blit_form_sprite_two`: Identical logic to the first sprite routine but reads its main value from offset 4168, type from offset 4178, and checks CIAA_PRA bit 6 instead of bit 7.
- `blit_form_multi_element`: Increments a global counter at offset 4042, wrapping it to 0 when it reaches 16.
- `blit_single_tile_from_grid_a`: Computes a blitter destination address from two global coordinate variables, selects one of two source bitmap addresses based on a flag in a global variable, waits for the blitter via a subroutine call, then sets BLTCON0/BLTCON1, all four BLTmod registers to 36, A and B pointers, C and D destination pointers, and triggers a blit of size 4098 by 2.
- `blit_single_tile_from_grid_b`: Identical in structure to the first routine but loads a different source bitmap address into d1 at entry; computes the same destination from global coordinates, selects between two alternate sources based on a flag, and triggers a blit of size 4098 by 2 with all four mod registers set to 36.
- `blit_single_tile_from_grid_c`: Reads its coordinate pair from different global variables than the first two routines, computes a destination address in a tile buffer using those coordinates, selects a source bitmap based on a flag, and triggers a blit of size 4098 by 2 with all four mod registers set to 36.
- `blit_single_tile_from_grid_d`: Uses the same coordinate globals as the third routine but loads a different source bitmap address at entry; computes the destination identically and triggers a blit of size 4098 by 2 with all four mod registers set to 36.
- `blit_grid_and_scroll_camera`: After checking two global flags, it iterates over a 14-by-14 grid reading tile-type bytes from a data table to select source bitmaps, then uses the blitter hardware to copy each tile into chip memory at computed offsets.
- `blit_grid_block_with_type_lookup`: Reads a type byte from a data table indexed by a global variable, selects one of eight source bitmaps via a comparison chain on that byte, then runs a nested loop of 14 by 14 iterations blitting each tile with BLTAMOD set to 38 and BLTDMOD set to 26, advancing the destination pointer by stride 1792 per outer row and size 4097 by 1 per inner iteration.
- `blit_column_pair_loop`: Loops 224 times from index 223 down to 0, calling a blitter-wait subroutine three times per iteration, then performs two blits of size 270 by 1 with BLTAMOD set to 0 and BLTDMOD set to 12; the first blit uses a destination offset by index times 160 from one base address and the second uses index times 160 from a different base, both sourcing from a buffer advanced by index times 112.
- `blit_bitmap_grid_from_type_table`: Reads type bytes from a table at offset 23 of a data structure, maps each value (1 through 7) to one of seven source bitmap addresses via a comparison chain, then computes destination coordinates and blit size for a 14-by-14 grid of tiles.
- `blit_form_element_by_index`: Computes a destination address from two input parameters d2 and d3 by shifting d2 right by 3 bits and multiplying d3 by 112, selects a source bitmap offset by 8 times d4 added to a base, waits for the blitter, then sets BLTCON0/BLTCON1, all four mod registers (A and B to 32, C and D to 20), A and B pointers with an offset difference, C and D destination pointers, and triggers a blit of size 16388 by 4.
- `start_blit_from_computed_address`: Subtracts 16 from both d1 and d2, divides d1 by 16 to compute a column offset (doubled), multiplies d2 by 112 for a row offset, sums them with base addresses to form source and destination pointers, calls another routine, then writes BltCon0 as 2544, BltAmod as 38, BltDmod as 26, sets the computed pointers in BltApth and Bltdpth, and triggers a blit of one word wide by one row tall via Bltsize.
- `blit_tile_at_pixel_offset_b`: Identical in structure to the previous routine but uses a source bitmap base offset of 180 instead of 184; subtracts 16 from d1 and d2, divides d1 by 16 for column index, multiplies d2 by 112 for row offset, computes the same destination address formula, waits for the blitter, then triggers a blit of size 4097 by 1 with BLTAMOD set to 38 and BLTDMOD set to 26.
- `set_blit_registers_from_coords`: Computes a source address by adding 188 to a base pointer and a destination address from a table using column d1 (divided by 16, doubled) and row d2 (multiplied by 112), both offset by negative 16.
- `blit_16x16_sprite_to_screen`: Computes source and destination addresses from sprite coordinates stored at offsets 4234, 4236 and 4238 of a structure pointed to by a0, calls another routine with the computed source pointer, then programs the Amiga blitter for a 16-by-16 pixel transfer using BLTCON0 value 2544, BLTAMOD 38, BLTDMOD 26 and BLTSIZE 4097 to copy from the computed source path to the computed destination path on screen.
- `blit_sprite_to_screen`: Computes source and destination addresses from sprite coordinates stored at offsets 190, 192, and 194 of a structure in a0, then calls a helper routine before configuring the Amiga blitter with control register value 2544, modulo lines of 38 for source and 26 for destination, and a size of one word by sixteen pixels to copy a sprite graphic from chip memory to a screen buffer.
- `update_blt_scroll_position`: Increments a global frame counter, cycling it modulo 16 and advancing a state selector through values 4, 6, 8, then wrapping back to 4.
- `blit_tile_from_source`: Reads two coordinate values and a source offset from global variables, computes a tile pixel address by scaling one coordinate by 160 and doubling another, selects between two base addresses depending on a flag, then calls a subroutine before configuring the blitter with control value 2530, all mod registers set to 38, computed source and destination pointers, and a size of 4097 pixels to perform a single block copy.
- `blit_form_background`: Validates a global flag, computes chip-memory source and destination addresses from stored row and column values scaled by 2560 and 160 respectively, then programs the blitter with BLTCON0 set to 4066, all modulo registers to 38, and triggers a single-line transfer of size 4097 pixels.
- `blit_furniture_sprite`: Reads sprite parameters (a type index, x-coordinate, and y-coordinate) from global variables, validates them, computes chip-memory source addresses for a furniture bitmap table and a destination address in a screen buffer, then calls a helper routine before configuring the blitter with specific control registers and pointer values to perform a 16-by-1 pixel copy operation.
- `update_blitter_display_config`: Increments a global frame counter that wraps at 46, uses it to index a lookup table for selecting a source data pointer, and adjusts two other counters (one wrapping at 3) to select from a set of four destination buffers spaced 3600 bytes apart.
- `blit_screen_rows_from_tiles`: Reads 36 bytes from the data pointer, converts each byte into a screen-row offset by subtracting 32, dividing by 20, and combining quotient and remainder scaled by 960, then uses the blitter to copy 38 rows of 16 pixels from chip memory to two different destination bitmaps in fast RAM.
- `frag_move_bsr_rts`: Short code fragment that copies an address to d4, then calls wait_for_blitter, then copies 0 to a fixed memory address, then copies 256 to a fixed memory address, then copies 0 to a fixed memory address, then copies d4 to a fixed memory address, then copies an address to a fixed memory address, then copies 3092 to a fixed memory address, then returns.
- `blit_16x16_tile_grid`: Reads a type byte from a table pointed to by a0; if zero it returns immediately, otherwise selects one of three source chip-memory addresses based on whether the type is 7 or not.
- `blit_16x16_tile_grid_2`: Reads a type byte from a table; if zero it returns immediately, otherwise selects one of two source chip-memory addresses based on whether the type equals 7.
- `blit_screen_tile_copy`: Calls another routine, then configures the blitter with control register 0 set to 2544 (fill mode) and control register 1 cleared, source modulo 0, destination modulo 12, and a source pointer selected from one of two tables based on a global flag.
- `clear_bitplane_via_blitter`: Waits for the blitter, sets BLTCON0 to 256 with BLTCON1 and BLTDMOD cleared, selects one of two chip-memory bitplane addresses based on a global flag, and sets BLTSIZE to 2748.
- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `wait_for_raster_line_2`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `frag_clr_tst_bpl_rts`: Short code fragment that clears a fixed memory address, then tests a fixed memory address, then branches if the last result was not negative, then returns.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `increment_wrapping_counter_and_load_word`: Increments a 16-bit global counter and resets it to zero when it reaches 116.
- `process_joystick_grid_movement`: Advances animation frame counters, decrements a delay timer, reads joystick direction from the Amiga joy port and cursor position from a lookup table, then attempts to move the selected grid cell in the chosen direction by validating the target cell value is between 3 and 7, clearing it, and triggering cascade removal.
- `process_pengo_directional_input`: Reads joystick port data and fire button from CIAA_PRA, determines one of four directional inputs for a cursor at grid coordinates stored in two global variables, checks the neighboring cell tile value (must be between 3 and 7 inclusive), increments a score counter, clears the neighbor tile to zero, calls a blit routine, and sets a movement flag if the target cell is empty.
- `process_cascade_removal_step`: Processes one step of a cascade removal by checking four directions (up, right, down, left) from a grid position for cells with values between 1 and 2 whose adjacent cell in that direction is empty.
- `set_bit_in_bitmap_row`: Computes an address in one of two bitmap tables based on a global flag, using d1 multiplied by 40 as the row offset and d0 shifted right by 3 as the byte offset.
- `process_directional_block_merge`: Reads a direction index from a global variable and selects one of four neighboring cells in a 16-pixel-per-cell grid relative to a cursor position.
- `copy_coordinates_by_state_selector`: Reads a global state selector word and, depending on whether it equals 1, 2, 3, or 4, copies a pair of 16-bit coordinate values from one of two source pairs into two destination globals.
- `init_game_tables_and_hardware`: Initializes multiple lookup tables: fills a 256-entry word table with values incrementing by 30, a 32-entry table with repeating remainders of division by 3, clears an 899-word table then populates it from a source index table, fills a 16-entry table with values incrementing by 72, and fills a 256-entry word table with (index divided by 16) multiplied by 10.
- `initialize_game_state`: Reads CIAA_PRA, sets bit 1 in it, stores mode value 6 and clears two adjacent bytes and a word in global variables, then calls an Exec Supervisor function with a handler loaded into a5.
- `reset_audio_and_interrupts`: Reads and acknowledges the CIAB interrupt flag, writes mask value 127 to the interrupt control register, then loads CIAA and CIAB configuration registers from a table.
- `frag_movem_moveq_movea_btst_beq_move_rt`: Short code fragment that saves registers on the stack, then loads 0 into d0, then copies a fixed memory address to a0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was zero, then copies d0 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `frag_tst_move_movem_bsr_rte`: Short code fragment that tests a fixed memory address, then copies 126 to a fixed memory address, then saves registers on the stack, then calls another routine, then copies 8192 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `increment_frame_tick_counter`: Increments a global byte counter and compares it against a threshold; when the counter exceeds the threshold it is cleared to zero.
- `update_audio_channel_volumes`: Calls a helper routine four times, each time reading a byte at offset 19 of the structure in a6, multiplying it by a global scaling factor, shifting right by 8, and storing the result as a word at offset 8 of successive 16-byte entries starting from the audio volume base in hardware.
- `process_sprite_frame_data`: Processes sprite frame data by looking up animation properties from indexed tables using a type index, calculating memory addresses for graphics, and conditionally calling subroutines based on specific type values before updating hardware registers and structure fields.
- `frag_tst_move_movea_rte`: Short code fragment that tests a fixed memory address, then copies a1 to the stack, then copies 125 to a fixed memory address, then copies a location in the code to a fixed memory address, then copies a location in the code to a1, then copies an address to the memory at an offset from a1, then copies 8192 to a fixed memory address, then copies the top of the stack to a1, then returns from the exception.
- `handle_audio_interrupt_request`: Saves registers a3-a4, acknowledges CIAB interrupts with mask 126, then copies audio sample length high-byte and period values from a table into the four custom chip audio channel registers at offsets 160 through 212.
- `dispatch_via_jump_table`: Reads a 16-bit word at offset 2 of the structure in a6, masks it to 12 bits, and branches if zero.
- `frag_move_jmp_rts`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then jumps to another point in the code, then copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `resolve_sprite_animation_frame`: Reads a mode byte from a global variable masked to 5 bits and dispatches through a jump table.
- `compare_scroll_with_target`: Looks up a 16-bit target value from two indexed tables using the position word at offset 0 and the direction byte at offset 18 of the structure in a6, stores it at offset 24, then compares it against the scroll value at offset 16; sets the flag byte at offset 22 to 1 when the target is less than the scroll value, or clears offset 24 to zero when they are equal.
- `update_scroll_and_find_threshold`: Adjusts a 16-bit value at offset 16 of the structure in a6 by adding or subtracting the signed byte at offset 23 depending on the flag at offset 22, clamping it between zero and the value at offset 24 (clearing offset 24 when clamped).
- `merge_direction_nibbles`: Reads the byte at offset 3 of the structure in a6 and conditionally merges its low and high nibbles into the corresponding nibbles of the byte at offset 26, storing the result back.
- `compute_scroll_offset_from_table`: Reads offset 27 of the structure in a6 as a signed index, shifts and masks it to select a byte from a table via a4, then scales that value by the low nibble of offset 26 with special handling based on bits 0-1 of offset 30.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `update_scroll_offset_and_direction`: Updates the direction nibbles at offset 28 of the structure in a6 from the corresponding nibbles of the byte at offset 3, then computes a scroll delta by indexing a table with the value at offset 29 (shifted left by 4 and masked to 31) scaled by a factor selected from bits 4-5 of the byte at offset 30.
- `frag_tst_bpl_move_sub_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies 255 to d2, then subtracts d0 from d2, then jumps to another point in the code.
- `frag_move_bra_9`: Short code fragment that copies d0 to d2, then jumps to another point in the code.
- `apply_scroll_offset_from_table`: Reads a byte from a table indexed by d0 in a4, multiplies it by the low nibble of the byte at offset 28 of the structure in a6, and shifts right by 6 to compute a signed delta.
- `clamp_and_apply_scroll_offset`: Clamps d0 to a maximum of 64 and stores the result as a byte at offset 19 of the structure in a6, then reads the byte at offset 28, shifts it right by 2, masks with 60, and adds it to the byte at offset 29.
- `adjust_scroll_by_input_nibble`: Reads byte at offset 3 of the structure in a6, shifts right by 4 to get the high nibble; if nonzero it adds that value to the signed byte at offset 19 and clamps it to a maximum of 64.
- `clamp_scroll_byte_to_maximum`: Reads the byte at offset 3 of the structure in a6 and compares it to 64; if greater, stores 64 into the byte at offset 19, otherwise stores the original value.
- `frag_moveq_move_beq_cmp_bgt_clr_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then branches if the last result was zero, then compares d0 with 31, then branches if the comparison was greater, then clears a fixed memory address, then copies d0 to a fixed memory address, then returns.
- `frag_move_divu_jsr_rts`: Short code fragment that copies d1 to the stack, then copies an address to d1, then divides d1 by d0 (unsigned), then copies d1 to a fixed memory address, then calls another routine, then copies the top of the stack to d1, then returns.
- `frag_move_andi_add_jmp`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 15, then adds d0 to d0, then copies a location in the code to d0, then jumps to another point in the code.
- `dispatch_object_command_handler`: Reads a command byte at offset 3 of the structure pointed to by a6, masks it with 240, and jumps through a word-offset table to one of several sub-handlers.
- `store_masked_byte_to_offset`: Reads the byte at offset 3 of the structure in a6, masks it with 15, and stores the result into offset 18 of the same structure, then returns.
- `install_interrupt_handler_and_enable_dma`: Saves registers, clears CIAB interrupts by writing 127 to its interrupt control register, then loops over a table of channel descriptors setting bit 15 in each DMA control word and writing it to the DMACON register.
- `install_handlers_and_copy_vectors`: Saves registers, clears CIAB interrupts by writing 127 to the CIAB ICR, stores a handler address at offset 120 of a global structure, then loops over a table copying two longwords from each entry into destination pointers.
- `configure_timer_interrupt_handler`: Clears all CIA-B interrupts by writing 127 to its interrupt control register, loads a 16-bit value into the timer A low/high compare registers, sets CIA-B control register A to 17 and re-enables interrupts with bit 7 of the control register set, then installs a handler pointer at offset 120 of a global structure and enables custom interrupts via DMACON.
- `update_tile_collision_state`: Checks a global flag and returns if nonzero.
- `handle_interrupt_request_bit_five`: Saves all registers, reads the CIAA INTREQR register, and tests bit 5.
- `frag_move_rte`: Short code fragment that copies 7 to a fixed memory address (2 times in a row), then returns from the exception.
- `frag_tst_move_rte`: Short code fragment that tests a fixed memory address, then copies 8 to a fixed memory address (2 times in a row), then returns from the exception.
- `frag_move_rte_2`: Short code fragment that copies 112 to a fixed memory address (2 times in a row), then returns from the exception.
- `frag_move_rte_3`: Short code fragment that copies 1920 to a fixed memory address (2 times in a row), then returns from the exception.
- `frag_move_rte_4`: Short code fragment that copies 6144 to a fixed memory address (2 times in a row), then returns from the exception.
- `frag_tst_move_rte_2`: Short code fragment that tests a fixed memory address, then copies 8192 to a fixed memory address (2 times in a row), then returns from the exception.
- `frag_suba_movea_btst_beq_rte`: Short code fragment that subtracts a1 from a1, then copies a fixed memory address to a0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was zero, then returns from the exception.

### Pengo (1994)(MartinSoft).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_move_rte_5`: Short code fragment that copies 7 to a fixed memory address (2 times in a row), then returns from the exception.
