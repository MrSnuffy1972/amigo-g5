# Game 2276 (star wars (1987)(domark)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02276). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (902880 top-level bytes in 51 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 25 of 25 units identical (bytes and relocations), 23 raw-word lines |
| Functions named and described | pass, 637 of 637 named (0 author symbols), 637 of 637 described (166 by rule, 80 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 10646 of 10646 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 20046 of 20048 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 191316 |
| code | 68544 |
| data | 89471 |
| padding | 7757 |
| unused | 545792 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Run | 2 | 673 | 16 |
| Stack | 2 | 242 | 2 |
| List | 2 | 286 | 18 |
| WB2 | 3 | 22 | 1 |
| Port-Handler | 1 | 306 | 1 |
| Disk-Validator | 1 | 386 | 1 |
| Ram-Handler | 2 | 1523 | 104 |
| Star Wars (1987)(Domark).adf:MFC | 2 | 70 | 3 |
| Star Wars (1987)(Domark).adf:starfix | 1 | 37 | 2 |
| Star Wars (1987)(Domark).adf:starwars | 3 | 17151 | 392 |
| Star Wars (1987)(Domark).adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 25 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 25 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 25 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 47 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 95 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 80 | 80 |

## Cases handled

- 14 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 9 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc07): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc07): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc07): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 61 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying code at an address (1 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-lgpc07)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address and runtime segment an address (play-lgpc07)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-lgpc07) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-lgpc07) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address and runtime segment an address (play-lgpc07)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-lgpc07)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address and runtime segment an address (play-lgpc07)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-lgpc07) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address (play-lgpc07)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address and runtime segment an address (play-lgpc07)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-lgpc07) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 displacement

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Run

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_sixteen_longs_and_call`: If the pointer passed on the stack is not null, copies sixteen longwords from a fixed offset in a block addressed by an address register into the buffer it points to.
- `initialize_entity_structure`: Sets various fields in a structure, including bitwise operations on a byte, clearing specific offsets, and copying data from a table into the structure.
- `update_entity_state_and_buffer`: Fetches a byte from a table using an index stored in a structure, stores it at offset 32 and increments the value at offset 36 of that structure, then calls another routine to update a value at offset 12 and performs a loop to copy bytes from a source buffer into a destination buffer based on a calculated offset.
- `copy_byte_to_indexed_buffer`: Calculates a destination offset by adding a value from a structure to a scaled index, then copies a single byte from a source buffer into that destination.
- `initialize_object_properties_and_call`: Sets specific byte and longword values in a structure pointed to by a0 using offsets derived from a1, calls a subroutine, and then updates a longword in the structure in a1 based on the return value.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_tst_bne_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then jumps to another point in the code.
- `modify_status_byte`: Tests a longword at offset 52 of a structure in a1 against a constant, and if the bitwise AND result is zero, sets bits 24 through 31 of that same memory location before branching to another routine.
- `update_entity_pointer_and_call_handler`: Copies a longword from offset 60 of a structure to offset 104 of the same structure, then calls a routine using parameters loaded from offset 132 of a second structure and offset 32 of the first structure.
- `reset_entity_state`: Updates an entry in a table using values from a structure in a1, clears several fields in that table entry, and updates multiple fields in the structure in a1 including a pointer and a status value.
- `update_game_state`: Calls several routines using parameters from a structure in a2, updates a 32-bit value in a1 from a register, and clears a byte in a memory buffer at an offset calculated from a1 and a4, before jumping to a location in a6.
- `initialize_object_entry`: Initializes an object entry by copying two fields from a global table into it, allocating two handles via memory manager calls, and setting up linked-list pointers.
- `frag_move_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then jumps to the address in a6.
- `frag_clr_moveq_add_lsr_move_bra`: Short code fragment that clears the memory at an offset from a1, then loads 4 into d2, then adds a1 to d2, then shifts d2 right by 2, then copies d2 to the memory at an offset from a1, then jumps to another point in the code.
- `unlink_node_from_linked_list`: Calls a function via a5 with type code 24 and stores the result at offset 12 of the node in a1, then calls again with type code 28 using the original next pointer.

### Stack

- `find_max_and_prepare_buffer_2`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_memory_block_and_call`: Copies sixteen bytes from a memory location to a stack address and then calls another routine.

### List

- `find_max_and_prepare_buffer_3`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_memory_block`: Copies sixteen bytes from a source address to a destination address via a loop.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `search_table_for_match`: Writes a value from a structure in a4 to a structure in a1, then enters a loop that compares a value in a1 with values in a table at a0 using an index calculated from a structure in a4.
- `copy_and_jump`: Increments a value at an offset of negative 40 from a4, calculates an index by adding the value at offset negative 44 from a4 to the incremented value and shifting it left by two, copies a longword from a1 to a destination at a0 plus that index, and performs an indirect jump using a6.
- `compare_and_set_constant`: Changes bit 3 of d3, moves a longword from a pointer in a0 to d0, and compares d0 with a value from a structure in a4, otherwise it sets d2 to negative 1 and stores it in a structure in a4.
- `store_byte_and_jump`: Increments a value at an offset of negative 108 from a4, calculates an index using the value at offset negative 120 from a4 and the incremented value shifted left by two, loads a byte from a0 plus that index into d2, stores d2 at an offset of negative 112 from a4, and performs an indirect jump using a6.
- `modify_bit_and_call`: Performs a bitwise change on a value at an offset of 25976 from a6, compares the value at offset negative 168 from a4 with 39, and if they are equal, calls a routine at a5 twice with d0 set to 12 and a4 pointing to an offset of negative 56 from its original value before performing an indirect jump using a6.
- `update_structure_fields`: Modifies a byte at an offset determined by adding a register to a0 and d7, then moves two longwords from offsets of negative 200 and negative 204 relative to a4 into offsets 0 and 4 of a structure in a1 before calling a routine at the address in a5.
- `frag_moveq_move_jmp`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a4, then copies the memory at a1 to d1, then jumps to the address in a6.
- `call_twice_and_jump`: Calls a routine at a5 with a4 at its current address and d0 set to 32, then calls the same routine with a4 at an offset of 276 from its original address and d0 set to 20, and finally performs an indirect jump using a6.
- `call_and_update_pointer`: Calls a routine at a5 with d0 set to 20 and a4 at an offset of 140, stores the returned value from d1 back into the location pointed to by a1, compares the value at offset negative 204 from a4 with 41, and if they are not equal, stores -1 at offset negative 192 from a4 before calling a5 again and performing an indirect jump using a6.
- `dispatch_by_id`: Loads a longword from a structure in a1 and compares it against several constant values, branching to different locations if the value matches -1, 35, 40, 41, or 124.
- `process_parameter_list`: Clears a longword at offset 4 of a structure in a1, calls a routine using a pointer from a0 and a modified address in a4, stores a longword in offset 8 of the structure in a1, and then performs a second call using values from the structure and a different offset in a4 before jumping to an address in a6.
- `write_byte_to_offset`: Calculates an offset by shifting a longword from a4 and adding a longword from a1, then writes a byte from a longword at offset negative 340 of a4 to the address in a0 plus that offset, stores that same longword into a1, and calls a routine at the address in a5.
- `call_subroutine_with_parameters`: Loads values from structures in a4 and a1 into d2 and d1, sets d0 to 24, updates a4, and calls a routine at the address in a5.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `permute_linked_list_bytes`: Iterates through a linked list, swapping a byte from a table into a memory location and updating the list pointer until a null pointer is encountered, then performs an indirect jump.

### WB2

- `open_graphics_intuition_libraries`: Opens the graphics and intuition libraries through library calls, using the library names referenced in the file.

### Port-Handler

- `dispatch_hunk_type_records`: Initialises a block descriptor from a table of values and clears 31 longwords of a buffer.

### Disk-Validator

- `check_bitmap_bit_consistency`: Writes two text characters that show a number into a display buffer, then scans a range of bitmap longwords.

### Ram-Handler

- `copy_memory_via_library`: Calls a library function through a global base at a fixed negative offset, then makes an indirect call whose target the decompiler could not recover.
- `process_object_event_data`: Retrieves an index from a structure in a1 to look up a value from a table in a0, then performs a series of conditional calls to anot based on the retrieved value.
- `update_object_event_data`: Retrieves an index from a structure in a1, uses it to look up a value from a table in a0, and performs a series of conditional calls to anot.
- `register_object_event_data`: Retrieves an index from a structure in a1, uses it to look up a value from a table in a0, and performs a series of conditional calls to anot.
- `execute_dual_io_requests`: Performs two sequential calls to a function using parameters loaded from structures in a1 and a2, passing specific command constants of 232 and 216 in d0.
- `update_ram_handler_state`: Fetches a value from an offset in a structure pointed to by a1, calls a routine with a parameter in d0, then fetches another value from a structure in a2 to call the same routine again with a different parameter before branching.
- `execute_parameterized_function_call`: Loads three values from a structure pointed to by a1 into registers d1, d2, and d0, where d0 is set to 216, then calls a function using a pointer from a5 and a target address from a4, before branching back to a previous location.
- `update_entity_state_via_table`: Retrieves an index from a structure in a1, uses it to look up a value in a table pointed to by a0, and then performs two calls to a function in a5 using different parameters and offsets derived from the retrieved value and a structure in a2.
- `dispatch_event_data`: Fetches an index from a structure in a1, uses it to retrieve a value from a table in a0, and performs two calls with different parameters based on that value.
- `update_object_state_via_table`: Fetches an index from a structure in a1, uses it to retrieve four related pointers from a table in a0, and performs two calls to a function in a5 using specific status codes.
- `process_ram_handler_request`: Fetches an index from a structure in a1, uses it to look up a value in a table pointed to by a0, and stores the result at offset 204 of the structure in a1.
- `execute_ram_handler_request`: Loads a value from an offset of 364 in a structure pointed to by a2 into d3, sets d2 to zero, loads a value from an offset of 200 in a structure pointed to by a1 into d1, sets d0 to 220, loads a pointer from an offset of 196 in the same structure into a4, and calls a function via a pointer in a5.
- `execute_dual_system_calls`: Loads a value from an offset in a1 into d1, sets d0 to 232, and calls a function via a pointer in a4.
- `dispatch_event_type_actions`: Fetches an index from a structure in a1, uses it to retrieve three values from tables in a0, and performs a series of conditional calls to a function in a5 based on the value retrieved from a table at offset 20 of the structure in a0.
- `dispatch_event_type_handler`: Fetches an index from a structure in a1, uses it to retrieve three values from tables in a0, and calls a function twice with different parameters.
- `update_resource_state`: Calculates an index from a value at offset 200 of a structure in a1, uses this index to fetch three pointers from a table in a0, and performs two calls to a function using specific constants in d0 and modified pointers in a4.
- `update_resource_table_entry`: Fetches an index from a structure in a1, uses it to retrieve three values from a table in a0, and calls a function twice with different parameters and offsets.
- `dispatch_event_type_handler_2`: Fetches an index from a structure in a1, uses it to retrieve three values from a table in a0, and performs a series of conditional calls to a function in a5 based on the value retrieved from the table.
- `dispatch_resource_request`: Calculates an index from a value at offset 200 of a structure in a1, uses it to fetch a pointer from a table in a0, and performs a series of conditional calls to a subroutine based on the value retrieved from that pointer.
- `update_structure_field_via_table`: Calculates an offset into a table using a value from a structure, retrieves a longword from that table, and calls a function pointer in a5.
- `update_ram_handler_state_2`: Performs two sequential calls to a function pointer in a5, using data from a1 and a2 to update specific fields in a structure.
- `update_resource_table_entry_2`: Fetches an index from a structure in a1, uses it to retrieve a value from a table in a0, and then calls two subroutines to update various fields in structures pointed to by a1 and a2 based on that value.
- `execute_conditional_resource_requests`: Checks a flag in a structure via a2; if zero, it performs three sequential calls to a function using parameters from a1 and a2, specifically setting d3 to zero or 202 and d2 to negative one or zero, before branching to another routine.
- `update_ram_handler_state_3`: Performs two consecutive calls to a function pointer using different parameters and structures.
- `dispatch_command_by_index`: Fetches an index from a structure in a1, uses it to look up a command type from a table in a0, and calls a function via a5.
- `frag_move_lea_jsr_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then copies 216 to d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `dispatch_resource_request_2`: Loads a value from a table using an index retrieved from a structure, then executes a large switch-case block that calls another routine multiple times based on the retrieved value and updates specific fields in a structure.
- `dispatch_event_handler`: Loads a value from an offset in a structure into a register, retrieves a function pointer from a table using that value, and calls the function via a pointer in a register.
- `dispatch_event_type_actions_4`: Retrieves an index from a structure in a1, uses it to look up a value from a table in a0, and performs a series of conditional calls to another routine based on that value.
- `dispatch_ram_handler_request_type`: Compares a value in register d1 against several constants and branches to specific subroutines based on the match.
- `dispatch_event_type_actions_3`: Compares a value in d1 against several constants and branches to specific routines based on the match; otherwise, it returns.
- `dispatch_event_type_actions_2`: Compares a value in d1 against several constants and branches to specific routines based on the match; otherwise, it performs a series of conditional calls to another routine.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `validate_code_and_call_handler`: Compares d1 against 123; if equal, loads a value from offset 24 of a1 into d2, sets d3 to an address and d1 to -216, then calls a routine via a5 with type code 20 using the pointer at offset 352 of a2.
- `call_routine_and_store_result`: Reads a long from offset 0 of the structure in a1, calls a function via a5 with type code 20 using a pointer at offset 116 of a2 as argument, and stores the return value at offset 4 of that structure.
- `allocate_two_fields_via_handler`: Sets d4 to 1, copies d2 into d3, sets d2 to 58, loads the long at offset 8 of a1 into d1, then calls a routine via a5 with type code 24 using the pointer at offset 428 of a2.
- `check_sum_and_load_table_entry`: Adds 1 to the long at offset 12 of a1 and compares the result with the long at offset 16; if they differ, it branches away.
- `frag_move_lsl_moveq_cmp_bne_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then loads 0 into d2, then copies an indexed entry from a0 to d2, then compares d2 with the memory at an offset from a1, then branches if the last result was not zero, then copies the memory at a1 to d1, then jumps to the address in a6.
- `frag_move_bra`: Short code fragment that copies the memory at an offset from a1 to the memory at an offset from a1, then jumps to another point in the code.
- `copy_fields_and_call_handler`: Copies the long at offset 16 of the structure in a1 to offset 12, reads the long at offset 8 into d2, and reads the long at offset 0 into d1.
- `frag_move_bra_2`: Short code fragment that copies the memory at an offset from a2 to the memory at a1, then jumps to another point in the code.
- `dispatch_on_table_byte_value`: Reads a byte from the table in a0 at an index computed as d1 shifted left by 2, stores it at offset 4 of the structure in a1 and writes that index to offset 620 of the global variable in a2.
- `read_characters_until_delimiter`: Copies the value at offset 4 to offset 8 of the structure in a1, then loops reading bytes from a table indexed by a counter.
- `frag_moveq_add_bra_2`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_moveq_jmp`: Short code fragment that loads 255 into d1, then jumps to the address in a6.
- `allocate_block_and_compute_entry_index`: Calls a routine via a5 with size 20 and base at offset 2428 from a4, storing the result at offset 8 of a1.
- `process_table_entries_with_calls`: Calls a subroutine via a5 three times with different parameters derived from offsets in a1 and a4.
- `frag_move_moveq_lea_jsr_jmp`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a1, then loads 254 into d2, then copies the memory at an offset from a1 to d1, then loads 68 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `allocate_block_from_table_index`: Moves d3 into d2, then loads offset 4 of a1 into d1 and calls via a5 with size 32 and base at offset -1068 from a4.
- `initialize_table_entry_fields`: Copies a long from offset 4 of the table in a0 (indexed by offset 12 of a1 shifted left by 2) to offset 16 of a1, then writes -3 at offset 8 of that indexed entry.
- `allocate_block_and_store_pointer`: Calls a subroutine via a5 with d0 equal to 24 using an a4 offset of -164, then stores the returned value at offset 12 of a1; if the result is zero it sets d1 to 0 and jumps through a6, otherwise it branches forward.
- `link_table_entries_and_allocate_block`: Loads offset 12 of a1 into d1, shifts left by 2, and copies the long at offset 4 of the indexed table entry in a0 into offset 16 of a1.
- `link_table_entries_and_set_fields`: Copies the long at offset 12 of the table in a0 (indexed by offset 16 of a1 shifted left by 2) into offset 20 of the entry indexed by offset 12 of a1 shifted left by 2.
- `copy_four_fields_from_table`: Copies four longs from offsets 4, 20, 24 and 28 of the table entry in a0 (indexed by d1 shifted left by 2) into offsets 16, 20, 24 and 28 of the structure in a1.
- `frag_tst_beq_move_lsl_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was zero, then copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d1, then jumps to another point in the code.
- `frag_move_clr_bra`: Short code fragment that copies 495 to d1, then copies d1 to the memory at an offset from a1, then clears the memory at an offset from a1, then clears the memory at an offset from a2, then jumps to another point in the code.
- `compute_bounds_and_check_positive`: Computes a size as offset 32 minus offset 24 plus 1 and stores it at offset 40 of a1, then computes another size as offset 8 minus offset 36 and stores it at offset 44.
- `allocate_entry_or_return_error`: Reads the index at offset 20 of a1, shifts left by 2, and stores the corresponding table entry from a0 into offset 52 of a1.
- `frag_cmpi_bge_move_bra`: Short code fragment that compares the memory at an offset from a1 with 488, then branches if the comparison was greater or equal, then copies the memory at an offset from a1 to d1, then jumps to another point in the code.
- `initialize_new_table_entry`: Stores 488 at offset 56 of a1, clears the long word in the table at a0 indexed by offset 52 of a1 shifted left by 2, and then stores 7 at offset 4 of that same table entry.
- `store_value_into_table_entry`: Reads the index at offset 20 of a1, shifts it left by 2, and stores the long from offset 52 of a1 into the table in a0 at that scaled index.
- `clamp_computed_value_to_minimum`: Stores 494 at offset 32 of the structure in a1 and 8 at offset 24, then computes 495 minus 8 (i.e.
- `copy_data_block_with_computed_bounds`: Copies the long at offset 44 of a1 into offset 48, then if offset 12 is nonzero computes an address from offsets 4 and 36 of a1 stored at offset 68, shifts offset 20 left by 2 and adds offset 24 as a source index, and calls a subroutine via a5 with d0 equal to 64 using the global pointer at offset 624 of a2 before branching forward.
- `copy_data_and_update_table_bounds`: Computes an address from offsets 4 and 36 of a1 into d1, another from offset 20 shifted left by 2 plus offset 24 into d2, loads offset 48 of a1 into d3, and calls via a5 with size 64 and base from offset 624 of a2.
- `copy_table_entry_fields_to_structure`: Copies longs from offset 4 of the indexed table entry in a0 into offsets 28, 16, and 20 of the structure in a1, then uses the value at offset 12 of a1 as an index to copy another long from the table into offset 24 of a1, clears offsets 28 and 32 of a1, and branches forward.
- `update_position_with_wrap_loop`: Loops by adding the long at offset 4 of the table entry in a0 (indexed by offset 24 of a1 shifted left by 2) plus 1 minus 8 to offset 28 of a1, then stores offset 0 of that table entry back into offset 24 of a1.
- `frag_move_lsl_cmp_bge_moveq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d2, then compares d2 with the memory at an offset from a1, then branches if the comparison was greater or equal, then copies 219 to the memory at an offset from a2, then loads 255 into d1, then jumps to the address in a6.
- `frag_tst_bne_move_lsl_moveq_jmp`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `frag_move_lsl_tst_bne_moveq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to the memory at an offset from a1, then tests the memory at an offset from a1, then branches if the last result was not zero, then copies 219 to the memory at an offset from a2, then loads 255 into d1, then jumps to the address in a6.
- `update_position_with_wrap_check`: Reads offset 24 of a1 as an index into the table in a0, adds the long at offset 4 of that entry to the value at offset 20 of a1 plus 1 minus 8, and stores the result back at offset 24; if the result is greater than or equal to the value at offset 4 of a1 it skips ahead, otherwise it stores the result at offset 20 and copies the table entry base into offset 24 of a1.
- `store_computed_difference_in_entry`: Stores offset 24 of a1 into offset 20 of the table entry in a0 indexed by offset 0 of a1 shifted left by 2.
- `allocate_block_via_subroutine`: Computes two values from offsets in a1 by adding constants 20 and 56 then shifting right by 2, storing them at offsets 16 and 52 of a1.
- `frag_move_moveq_lea_jsr_tst_bne_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then loads 120 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `allocate_two_blocks_via_subroutine`: Calls a subroutine through a5 with d0 equal to 120 twice, adjusting a4 by different negative offsets each time, storing the first result at offset 88 of a1; if the second call returns zero it sets d1 to 0 and jumps through a6, otherwise it branches forward.
- `allocate_block_from_global_pointer`: Copies the long at offset 640 of the global in a2 to offset 100 of a1, then calls a subroutine via a5 with d0 equal to 120 and a4 adjusted by -1756.
- `frag_moveq_move_lea_jsr_tst_bne_jmp`: Short code fragment that loads 255 into d2, then copies the memory at an offset from a1 to d1, then loads 120 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `allocate_two_blocks_sequentially`: Calls a subroutine via a5 with d0 equal to 120 and an a4 offset of -1440, then if the result is nonzero branches forward; otherwise it makes a second call with d0 equal to 120 and an a4 offset of 1384 using the value at offset 104 of a1, sets d1 to 0, and jumps through a6.
- `allocate_blocks_after_index_comparison`: Compares the long at offset 88 of a1 with the long at offset 92; if they differ it branches forward, otherwise it calls a subroutine via a5 with d0 equal to 120 using values from offsets 16 and 52 of a1, then if that call succeeds it makes another such call with the value at offset 104 and an a4 offset of 1384, and finally sets d1 to -1 and jumps through a6.
- `copy_entries_and_loop_over_bytes`: Calls a subroutine via a5 with d0 equal to 120, then copies longs between table entries in a0 using indices from offsets 100, 92 and the global at offset 612 of a2.
- `frag_move_moveq_lea_jsr_jmp_2`: Short code fragment that copies the memory at an offset from a1 to d1, then loads 120 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then loads 255 into d1, then jumps to the address in a6.
- `allocate_two_blocks_by_address_index`: Computes a quarter-word index from the sum of 20 and a1 shifted right by 2, stores it at offset 16 of a1, calls a subroutine via a5 with d0 equal to 64 using an a4 offset of -2180, stores the result at offset 0 of a1, then makes a second such call with d0 equal to 64 and a4 offset of -2008; if the second call returns zero it sets d1 to 0 and jumps through a6.
- `load_pointer_and_validate_table_entry`: Loads a long from offset 38 of the structure in a2 into offset 8 of a1, then loads that value into d1 and shifts it left by 2.
- `frag_move_lsl_moveq_and_tst_beq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then loads 1 into d2, then masks d2 with an indexed entry from a0, then tests d2, then branches if the last result was zero, then copies 222 to the memory at an offset from a2, then loads 0 into d1, then jumps to the address in a6.
- `frag_moveq_move_lea_jsr_tst_bne_jmp_2`: Short code fragment that loads 255 into d2, then copies the memory at an offset from a1 to d1, then loads 64 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `allocate_memory_and_copy_table_entries`: Reads offset 8 of a1 shifted left by 2 as an index into the table in a0, loads offset 16 of that entry, decrements it, and stores it at offsets 52 and 56 of a1.
- `initialize_entity_from_template`: Copies fields from a template entry indexed by d1 into an entity structure at a1, including pointer and flag setup.
- `check_byte_threshold_and_set_flag`: Tests whether the long at offset 8 of a1 is zero and branches forward if so, otherwise reads a byte from the table in a0 indexed by offset 12 of a1 shifted left by 2 into d2, compares it against 50, and if greater stores 220 at offset 620 of a global variable pointed to by a2 before setting d1 to 0 and jumping through a6.
- `copy_data_blocks_via_subroutine_calls`: Loads offset 0 of a1 into d1, shifts left by 2 as an index into the table in a0, and loads offset 28 of that entry into d2.
- `frag_move_cmp_bne_moveq_jmp`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a1, then copies the memory at an offset from a1 to d1, then compares d1 with the memory at an offset from a2, then branches if the last result was not zero, then copies 212 to the memory at an offset from a2, then loads 0 into d1, then jumps to the address in a6.
- `copy_data_between_two_table_regions`: Tests the long at offset 8 of a1, branching away if zero.
- `frag_move_lsl_moveq_cmp_bne_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then loads 21 into d2, then compares d2 with an indexed entry from a0, then branches if the last result was not zero, then copies the memory at an offset from a1 to d3, then shifts d3 left by 2, then copies the memory at an offset from a1 to an indexed entry from a0, then jumps to another point in the code.
- `validate_type_and_allocate_indexed_slot`: Loads offset 0 of a1 into d1, shifts left by 2, and compares the indexed long at offset 8 of the table in a0 against 34; if not equal it branches away.
- `frag_moveq_jmp_2`: Short code fragment that loads 255 into d1, then jumps to the address in a6.
- `allocate_block_and_store_result_pointer`: Shifts d1 left by 2 as an index into the table in a0, copies the long at offset 20 of that indexed entry into offset 4 of a1.
- `frag_move_lsl_clr_tst_bne_moveq_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to the memory at an offset from a1, then clears the memory at an offset from a2, then tests the memory at an offset from a1, then branches if the last result was not zero, then loads 0 into d1, then jumps to another point in the code.
- `frag_moveq_move_lea_jsr_jmp`: Short code fragment that loads 254 into d2, then copies the memory at an offset from a1 to d1, then loads 28 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `frag_nop_tst_bne_move_bra`: Short code fragment that pauses for one no-operation step, then tests d1, then branches if the last result was not zero, then copies the memory at an offset from a2 to d1, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a1, then jumps to another point in the code.
- `follow_linked_list_to_end`: Reads a long from offset 4 of the structure in a1, uses it as an index shifted left by 2 into a table at a0, and stores the result back at offset 4.
- `frag_move_lsl_jmp`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d1, then jumps to the address in a6.
- `frag_tst_bne_moveq_bra`: Short code fragment that tests d1, then branches if the last result was not zero, then loads 255 into d1, then jumps to another point in the code.
- `frag_move_add_lsr_bra`: Short code fragment that copies 600 to d1, then adds a2 to d1, then shifts d1 right by 2, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `follow_index_chain_until_match`: Reads the long at offset 4 of a1, shifts it left by 2, and loads the long from that indexed position in a0 back into offset 4 of a1.
- `copy_element_by_index_pair`: Reads two long indices from the structure in a1, shifts each left by 2, and copies the long at a0 indexed by the second index into the position indexed by the first.

### Star Wars (1987)(Domark).adf:MFC

- `unpack_backward_rle_stream`: Clears a counter by counting down a 16-bit loop, then decodes a packed byte stream backwards into a destination buffer, expanding two marker bytes into runs of repeated bytes.
- `frag_addi_clr_move_lea_rts`: Short code fragment that adds 1 to the memory at a2, then clears d0, then copies the memory at a0 to d0, then copies d0 to the memory at a1, then adds 128 to d0, then loads the address of a location in the code into a0, then copies d0 to the memory at a0, then returns.
- `frag_roxr_sub_addx_rts`: Short code fragment that rotates d2 right through the extend flag by 1, then subtracts an indexed entry from a6 from d0, then subtracts d3 from d1, then adds d2 and the extend flag to d5, then returns.

### Star Wars (1987)(Domark).adf:starfix

- `busy_loop_then_trap`: Runs a fixed-count busy loop that adds a constant to a global variable, then stores the address of the routine itself into that global and issues trap number zero.
- `swap_library_field_and_call`: Looks up a library base through a library call, saves a pointer field of the structure it returns and replaces that field with the address of a global.

### Star Wars (1987)(Domark).adf:starwars

- `setup_disk_dma`: Performs hardware timing loops, manipulates a status register, and configures DMA parameters and buffer pointers for a disk transfer.
- `forward_control_to_routine`: Makes a single call to one unnamed routine and then returns, with no arguments or other work.
- `copy_masked_flag_field`: When a byte field of the structure equals 1 and the high bit of another byte is set, writes the structure's word field, masked to its low seven bits, through the output pointer.
- `update_display_frame_state`: Swaps a pair of display buffer pointers when a flag is set and derives x and y deltas from a potentiometer-style input register.
- `read_and_clear_word_flag`: Returns the word stored at a fixed global offset and resets that word to zero when it was non-zero.
- `open_handle_read_buffer_field`: Asks a library routine for a handle using a fixed argument of minus two.
- `call_with_handle_or_fallback`: Requests a handle from a library routine using the code 1005 and the first argument.
- `call_with_handle_alternate_call`: Requests a handle using code 1005 from the first argument.
- `call_indirect_address`: Calls a routine through a pointer stored at a specific offset from a base address.
- `call_handle_by_code_pair`: Requests a handle using code 1005, and when that returns nothing requests one using code 1006 instead.
- `emit_mirrored_position_pairs`: Calls one library routine to start, then steps a counter down to zero.
- `program_blitter_for_planes`: Computes a byte address and a width from two pairs of coordinates, then for each of four bitplanes waits until the blitter is free and writes its size, modulo and address registers.
- `advance_seeded_counter`: On first use, seeds a longword from a 16-bit global counter in its upper and lower halves.
- `access_dma_register`: Calls another routine that accesses the DMA control register.
- `access_dma_control_register`: The decompiler timed out, so this description rests only on the listed facts: the routine accesses the DMA control register and is reached through a pointer in data and from unnamed routines.
- `wait_until_flag_clear`: Spins while a word in a global slot is non-zero and returns once it clears.
- `dispatch_pending_words_then_flag`: Calls one unnamed routine if a first pending word is non-zero and another if a second pending word is non-zero, then sets a global word to minus one.
- `call_two_routines_in_order`: Calls two unnamed routines one after the other and returns.
- `blit_five_plane_rows`: Computes a byte offset and two plane addresses from coordinate pairs, then runs five times: it waits until the blitter is free, writes two address registers and a control word, advances both addresses by 8000 and writes width and modulo values.
- `fill_fixed_length_region`: Calls a routine with a bitplane address offset from a stored base, a stored value, zero and a fixed length of 45.
- `configure_blitter`: Calls a routine with a pointer retrieved from a table and a value from a table plus an offset of 3720.
- `fill_row_span_from_coordinates`: Calls a routine with the bitplane address of a row, a stored value, zero, and the width between two stored coordinates.
- `fill_row_span_alt_order`: Calls a routine with a stored value, the bitplane address of a row, zero, and the width between two stored coordinates.
- `request_block_or_fallback`: Asks a library routine for a block using the argument and the fixed code 65539.
- `forward_two_args_to_library`: Passes its two arguments unchanged to a library function reached through a global base at a fixed negative offset.
- `empty_c_function`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `setup_interrupt_and_dma_state`: Calls two unnamed routines, a library function, and then two further unnamed routines with one library call between them.
- `store_library_result_slot`: Calls a library function with the constant 2 and stores its return value in a global slot.
- `setup_input_device_request`: Requests two values from a library routine using fixed codes and calls a fallback when either is zero.
- `pass_stored_blocks_with_sizes`: Walks a six-entry table, multiplying each entry by ten, and passes every non-null stored pointer with its size to one library function.
- `pass_stored_handles_to_library`: Passes a stored value to a library function, calls an unnamed routine, then passes two stored handles to a second library function.
- `copy_bytes_overlap_safe`: Copies a count of bytes between two buffers, walking backward when the source precedes the destination so overlapping regions copy correctly, and forward otherwise.
- `copy_words_overlap_safe`: Copies a count of 16-bit words between two buffers, walking backward when the source precedes the destination so overlapping regions copy correctly, and forward otherwise.
- `copy_words_forward`: Copies 16-bit words one at a time from a source to a destination for a count held in a data register, advancing both pointers forward until the count reaches minus one.
- `compute_absolute_value`: Returns the absolute value of a signed 16-bit argument by negating it when it is below zero and returning it unchanged otherwise.
- `compute_absolute_longword`: Returns the absolute value of a signed longword argument, negating it when it is below zero and returning it unchanged otherwise.
- `multiply_then_divide_packed`: Multiplies the two 16-bit halves of the first argument and divides the product by the low 16-bit half of the second.
- `sum_of_word_squares`: Returns the sum of the squares of the two 16-bit halves of its argument, computed as signed values.
- `multiply_two_words`: Returns the product of the two 16-bit halves of its argument, computed as signed values.
- `sample_three_slot_pairs`: Calls one unnamed routine twice for each of three global slots and stores each returned word in a neighbouring global word, six results in total.
- `shift_word_history_after_calls`: Calls an unnamed routine three times, then saves a word from one global slot, calls another routine and stores its returned word in a second global slot while moving the saved word into the first.
- `sample_into_pair_buffer`: Calls an unnamed routine twice with the same global slot, then calls a third routine, and stores the returned word and the first argument into the two words of the buffer passed in.
- `return_empty_routine`: This routine is empty and performs no operations before returning.
- `lookup_quarter_wave_table`: Adds 360 to an angle argument, reduces it modulo 1440 and folds the result into a quarter-wave using symmetry.
- `lookup_folded_table_value`: Reduces an angle argument modulo 1440 and folds it into a quarter-wave using symmetry.
- `scale_four_offsets_by_divisor`: Adds 600 to a divisor argument, then stores four values, each a sum or difference of global offsets and arguments shifted left by nine and divided by that divisor.
- `scale_two_offsets_by_divisor`: Stores two values, each a global offset plus an argument shifted into a high word and divided by a divisor formed from another argument plus 600.
- `add_packed_bcd_digits`: Adds a four-byte argument into a four-byte packed BCD number, one byte at a time from the lowest, adjusting each byte back to decimal after the addition.
- `add_bcd_counter_track_max`: Stores its argument in a global longword, adds four bytes of that value into a packed BCD counter with decimal adjustment, and raises a stored maximum to the counter when the counter is larger.
- `increment_bcd_byte_then_call`: Stores one in a global byte, adds it into a packed BCD byte with decimal adjustment, then calls an unnamed routine.
- `project_points_perspective`: Projects fifty three-dimensional points from a table onto the screen with a perspective divide by depth plus 600, adding a centre offset passed in as a parameter, and writes the resulting 2D coordinates into an output array.
- `store_two_words_from_globals`: Calls one other routine, then stores two 16-bit words taken from a global data area at the destination address held in an address register.
- `apply_linear_transformations`: Performs three separate loops to update elements in a table using different linear coefficients.
- `emit_stepped_coordinate_pairs`: Walks a pair of 16-bit tables, writing coordinate pairs offset by plus or minus 30 for each step, and continues while a called routine returns a nonzero value.
- `project_sixty_records_perspective`: Sets loop counts from a mode argument, optionally copies three-word entries through called routines, then either clears three flag bytes when a global value is below minus 469 or projects a table of sixty records to 2D coordinates by dividing by depth plus 600.
- `call_one_routine_undecoded`: The decompiler timed out and produced no pseudo-code, so the body cannot be read; from the listing alone it has 22 instructions, is reached through a handler pointer, and makes one call to another routine.
- `transform_and_project_vertex_groups`: Transforms groups of 3D vertices by adding and subtracting a scaled global value from their coordinates, then projects each vertex to 2D by dividing by depth plus 600, repeating over the list of groups until its counter expires.
- `copy_records_and_duplicate_entries`: Copies 16-bit coordinate records from a table into an output buffer, pairing each with a value from a called routine, then duplicates six earlier entries and, when the argument is nonzero, fills further entries with a global value offset by 300.
- `store_argument_low_word`: Stores the low 16-bit word of its argument into a fixed global variable and returns.
- `select_four_flag_offsets`: Tests four bits of its argument and, for each set bit, replaces a default constant with an alternative value; it writes the resulting values into several global locations and sets four flag bytes to match.
- `store_inputs_boundary_difference`: Saves two 16-bit inputs into global variables, then stores a value derived from their differences to four boundary globals, each difference doubled, into another global.
- `compute_boundary_difference_value`: Computes a value from the differences between two inputs and four boundary globals, each doubled, and stores it in a global variable.
- `clip_point_first_edges`: Tests the edge flag bits of a point and, for the flagged edges, computes the crossing coordinate by a scaled division; it returns the crossing when the result lies within the edge's boundary range and otherwise returns the original value.
- `draw_clipped_line_bitplanes`: Clips a line segment's endpoints with called routines, then draws it into four bitplanes spaced 8000 bytes apart, setting one pixel bit per step and filling horizontal spans with per-plane colour bytes.
- `draw_line_stored_endpoints`: Takes its endpoints from stored globals, clips them with called routines, and draws the resulting line into four bitplanes, setting pixel bits and filling horizontal spans with per-plane colour bytes.
- `set_pixel_column_from_pointer`: Sets one pixel bit in each of four bitplanes spaced 8000 bytes apart for a vertical run of rows, starting at a buffer address passed in an address register and stepping by a row pitch.
- `draw_slanted_line_at_pointer`: Draws a sloped line into four bitplanes spaced 8000 bytes apart, starting from a buffer address passed in an address register and advancing rows with an error term that tracks the minor axis.
- `fill_horizontal_span_at_pointer`: Sets pixel bits for a horizontal run across four bitplanes spaced 8000 bytes apart, starting at a buffer address passed in an address register, filling whole bytes with per-plane colour bytes and partial bits at the ends.
- `draw_sloped_span_at_pointer`: Draws a sloped line into four bitplanes spaced 8000 bytes apart by plotting short runs of pixels row by row, starting from a buffer address passed in an address register and using an error term to step across columns.
- `store_pair_then_call_routine`: Stores the two 16-bit halves of its argument into two global variables and then calls another routine.
- `store_pair_return_registers`: Stores the two 16-bit halves of its argument into two global variables, calls another routine, and returns the incoming data registers unchanged.
- `plot_pixel_if_in_bounds`: Plots one pixel into four bitplanes spaced 8000 bytes apart, but only when the point lies inside a rectangle given by four limit globals; the row address is computed at 40 bytes per row.
- `set_pixel_bit_four_planes`: Sets one pixel bit, selected by a bit number from a data register, at a buffer address in four bitplanes spaced 8000 bytes apart.
- `clear_display_longwords_backward`: Zeroes 32-bit words in display memory by writing backward from a row address computed from two globals, using an unrolled sequence inside a nested loop; the decompiled listing is truncated, so only the start of the clearing sequence is evident.
- `draw_fixed_offset_sequence`: Makes a long sequence of calls to a drawing vector with fixed coordinate offsets derived from a parameter and a stored value, and calls one subroutine.
- `project_strip_quads_and_plot`: Projects up to twenty-four 3D points by perspective division with depth plus 600, expands each into a strip of four coordinate pairs in a buffer, then calls another routine for each buffered point that lies within the horizontal bounds.
- `print_menu_labels_fixed_positions`: Calls a sequence of routines with fixed coordinate pairs, then indirect routines; the referenced text includes select a death star, easy, medium, hard, wave 1, wave 3, wave 5, bonus and no bonus, so it lays out labels at fixed positions.
- `update_countdown_select_mode`: Converts a timer global into a countdown digit character, draws the countdown text at fixed positions, then polls an input value to choose one of three modes, storing the choice and resetting a flag; if no choice is made it draws a fixed sequence of symbols instead.
- `run_prompt_state_loop`: Draws two positioned text items, then runs a three-state loop until the state reaches its end value, drawing the prompt text that tells the player to pull the trigger to start; the loop is preceded and followed by display-pointer swaps.
- `wait_frames_until_state_change`: Runs up to 500 frame iterations while a state variable stays zero, calling update routines on each pass; afterwards it returns minus one if the state is still zero, otherwise a flag showing whether the state is not four.
- `build_point_table_from_lookup`: Builds a table of 128 points by passing each source value through two indirect lookup calls, shifting the results right, adding offsets of 100 and 2000, and storing the pairs in an output buffer, then calls another routine.
- `draw_credit_text_lines`: Draws the publisher credit, the Amiga version credit, the title text and one further element at fixed positions, using the referenced text lines as the displayed strings.
- `draw_intro_crawl_lines`: Draws eight lines of the opening text at successive vertical offsets from a base row, using the referenced lines about the Empire, the rebel planet and Obi-Wan Kenobi, then draws one further element at a computed position.
- `stub_timeout_forty_seven`: The decompiler timed out and produced no pseudo-code, so the body cannot be read; the listing shows 47 instructions and two callers, and nothing more can be said of its behaviour.
- `offset_point_table_lookup`: Derives two offsets from a fixed-point lookup, adds them to each of 128 entries in a point table, and writes a pair of global words into an output buffer for each entry; it also increments a global when its argument exceeds ten and has its low two bits set.
- `run_unrecovered_routine_block`: Its pseudo-code could not be produced, so only its listed facts are known and its behaviour is not recovered.
- `draw_shape_vertex_pairs`: Passes many coordinate pairs from a shape table to indirect drawing routines, offsetting the second value of each pair by a global, so that the table is drawn as an outline; it is preceded by calls that set up the drawing state.
- `run_timed_scroll_sequence`: Runs three timed sequences of frames, each waiting for the frame counter to advance while calling update routines; one pass steps a value from 100 down to minus 200, another from minus 50 up to 200, and a third from 100 down past minus 370, returning early with a nonzero state code if one is raised.
- `classify_phase_from_counter`: Calls a routine with its argument, then returns a phase code: 1 when a counter is below 20 and the mode is not one, 0 or 3 depending on a flag when the counter is below 300 or the mode is two, and 2 otherwise.
- `update_particle_records_respawn`: Updates seventy three-word records by adding a velocity to each position, respawning a record with random values when it crosses a limit, and calls a drawing routine for each record; the argument selects whether the vertical or horizontal limits are tested.
- `randomize_seventy_particle_records`: Fills seventy three-word records with random values, storing the high byte of two random numbers as positions and a value from one to eight as a speed.
- `draw_briefing_text_by_mode`: Selects a display position from a mode number between zero and sixteen, then draws the matching briefing text line through a text routine; the referenced text covers the X-Wing shields, deflector strength, Trench Turrets, the Death Star and the flight instructions.
- `draw_scoring_table_labels`: Draws a scoring table of target names, including Tie Fighters, Laser Towers, Laser Bunkers, Trench Turrets, Exhaust Port and Darth Vader Ship, with their point values such as 1,000, 2,000, 25,000 and 50,000, at fixed row offsets, then draws one final element.
- `run_scene_frames_stepping`: Runs up to 768 frames of a scene, stepping a position parameter by 256 every five frames and calling update routines each frame; it stops early and returns a nonzero code if an input routine reports one.
- `run_scene_frames_stepping_copy`: Runs up to 768 frames of a scene with the same stepping loop as its sibling routine, stepping a position parameter by 256 every five frames and returning early with a nonzero code when an input routine reports one.
- `run_scene_frames_descending`: Runs a scene for frames while a position counter descends from 110 to just above minus 360, stepping a second parameter, calling update routines each frame, and returning early with a nonzero code when an input routine reports one.
- `store_word_in_slot_table`: Stores the second 16-bit word of its argument into one of sixteen word slots, the slot being chosen by the low four bits of the first word.
- `wait_until_frame_count`: Resets a frame counter global to zero, then loops until the counter reaches the value passed in the argument.
- `compute_integer_square_root`: Computes the integer square root of its 16-bit argument by Newton-style iteration, starting from the argument divided by 200 plus 2 and refining the estimate by division until it stops changing.
- `nop_padding`: This routine is empty and performs no operations.
- `set_default_small_bounds`: Sets three global values to 15, minus 15 and 15, which act as small limit values for later drawing or clipping.
- `set_default_screen_bounds`: Sets six global values to fixed limits: 160 and 115 as dimensions, horizontal bounds from minus 160 to 159, and vertical bounds from minus 84 to 84, which define the drawing area.
- `advance_depth_records_direction`: Moves thirty-one three-word records along depth by subtracting a speed argument, adding 14500 to any record that drops below minus 500 or whose depth passes the range in the other direction, and draws each record through called routines when a depth test passes.
- `advance_depth_records_counted`: Moves a counted run of three-word records along depth by a speed value, wrapping any record that leaves the lower depth range by adding 14500, and draws each record through called routines when a depth test passes.
- `advance_depth_records_positive`: Moves thirty-one three-word records along depth by subtracting a speed value, wrapping each record that exceeds 14000 by subtracting 14500, and draws each one through called routines when a depth test passes.
- `advance_depth_records_counted_wrap`: Moves a counted run of three-word records along depth by subtracting a speed value, wrapping any record above 14000 by subtracting 14500, and draws each record through called routines when a depth test passes.
- `advance_records_with_rotation`: Moves thirty-one three-word records along depth, flipping the sign of their two velocity words when they wrap; when the argument is positive it also adds a scaled global offset to the two position words, wrapping them within a 4096 range, and draws each record.
- `sync_frame_and_draw_pair`: Resets the frame counter, calls two routines with its argument and then two further routines, and waits until at least one frame has passed before returning.
- `call_single_table_routine`: Calls one routine through a jump table and returns, with no other work.
- `remove_expired_list_entries`: Walks backward through a list of six-byte entries, calling a routine for each entry whose key is at least the argument and reducing a count by six, then stores the new list end.
- `spawn_list_entry_when_ready`: Advances through a list of entries while their keys stay above a threshold; when a free entry and a random test allow, it initialises the entry from a fixed table, sets a flag and returns minus one, otherwise it returns zero.
- `insert_sorted_list_entry`: Finds the insertion point for a key in a sorted list of six-byte entries, increments the list count, moves the later entries with a block-move routine, and returns the address of the new slot.
- `build_entry_projection_buffer`: Converts each entry of a depth-sorted list into a three-word output record holding two global values and a perspective scale of 25600 divided by depth plus 600, and draws each record when the argument is nonzero.
- `update_particle_list_expire`: Moves each entry of a particle list by subtracting a speed, applying two velocity words to its coordinates with wrapping within a 4096 range, then removes entries that have passed the depth or vertical limits by calling a removal routine.
- `draw_six_point_ring_shape`: Derives three scaled offsets from a rotation-style table and draws a six-point ring of segments around a centre point, drawing each segment through called plotting routines; a negative argument selects a variant that sets a colour for each segment.
- `update_difficulty_parameters`: Derives three parameters from a level counter, capping them at fixed values once the counter reaches seven, then calls one routine and increments the counter up to 99.
- `stub_timeout_ten_instructions`: The decompiler timed out and produced no pseudo-code, so the body cannot be read; the listing shows 10 instructions, a pointer reference and a single caller, and nothing more can be said of its behaviour.
- `call_two_routines_with_arguments`: Passes its two arguments to two separate called routines, one each, and returns.
- `call_eleven_routines_in_sequence`: Calls one routine eleven times in succession, with no other work, and returns.
- `run_timed_main_loop`: Clears position and speed globals, then runs up to 1500 frames, drawing each frame through called routines and reducing a speed value by 250 while it exceeds 1000; it then waits for pending items to clear and finishes with a final call.
- `draw_zigzag_marks_scaled`: Draws a zigzag pattern of short segments whose length scales with its argument, moving between fixed offsets from a centre point through called plotting routines.
- `draw_shield_status_display`: Draws the shield status by choosing one of three bar settings from the shield value, drawing either the shield text or the shield gone text, decrementing a blink counter, and then drawing the remaining status element.
- `adjust_shield_value_state`: When the state is one, adds its argument to a shield value; a negative argument instead resets a set of counters and returns if the shield value is depleted, otherwise it loads a countdown from the shield value and sets a display step of ten.
- `dispatch_pause_and_flag_commands`: Handles four command codes: code 64 waits until a poll returns zero, calls an unnamed routine with the 'Game Paused' text pointer while swapping a stored long value, then waits for the poll to return nonzero before resetting a counter.
- `draw_status_overlay_shapes`: Draws status overlay symbols, choosing between two line shapes by a state value and toggling a small shape pattern on each frame, then draws two decrementing counter markers and a fixed outline at positions relative to a base row.
- `update_damped_motion_values`: Derives a display offset from a counter and a direction flag, then moves two motion values toward target inputs with damping, clamping them to fixed limits; when a flag is set it resets a countdown timer, toggles a byte and calls a routine.
- `update_damped_motion_setup`: Stores two derived values in a record, computes a scaled difference, sets three lookup values, damps two motion values with clamping, and when a flag is set resets a timer, toggles a byte and calls a routine.
- `damp_motion_values_clamped`: Clamps one motion value to at most 270, doubles and clamps another to within plus or minus 320, damps both toward target values, and when a flag is set resets a countdown and toggles a byte.
- `damp_motion_upper_clamp`: Clamps a motion value to at most 320, damps two motion values toward target values, and when a flag is set resets a countdown and toggles a byte.
- `reset_countdown_and_call`: Sets a countdown timer to seven and calls one routine with a zero argument.
- `draw_packed_digit_string`: Draws up to eight digits taken from successive four-bit groups of a 32-bit value, calling a digit routine for each one and placing a separator before every fourth digit.
- `tick_timer_flash_message`: Decrements a countdown timer and, when it reaches zero, draws a message at a fixed position twice with a display buffer swap in between, then calls another routine.
- `draw_timed_message_block`: Draws two fixed text items on a fixed row, starts a countdown of ten, then draws a further fixed-size block at a fixed position through a buffer copy routine.
- `draw_count_symbols_block`: Draws one or two copies of a symbol depending on a count byte, then draws a fixed-size block at a position in the display area.
- `draw_two_digit_count_symbols`: Draws one or two copies of a symbol depending on whether its argument is at least ten, then draws a fixed-size block at a fixed position.
- `draw_five_offset_markers`: Derives a scale and a centre offset from two position values, then draws five markers at offset positions taken from tables, placing each through a routine that draws it at the given coordinates.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `build_angle_lookup_tables`: Advances a base angle by 120 and fills several 16-bit tables from two indirect lookup calls: six entries at successive offsets of 120 plus a few fixed entries, with the second table taking the other lookup's results.
- `plot_points_decreasing_steps`: Plots points at a fixed height of 250 across the horizontal range, with the horizontal step shrinking through the sequence 46, 36, 25, 18, 11, 7 and 4, calling a plot routine for each point.
- `draw_glyph_by_code`: Draws a small glyph chosen by a code from zero to nine, plotting a fixed sequence of points relative to a position and updating two cursor values for each stroke.
- `execute_glyph_sequence_variant_a`: Stores two 16-bit values into a table at offsets -25346 and -25344 relative to a4, clears a word at offset -25338, then performs four calls to another routine with specific stack-based arguments, updates the table values, and performs a final call before branching.
- `execute_glyph_sequence_variant_b`: Stores two incremented 16-bit values into a table at offsets -25346 and -25344 relative to a4, clears a word at offset -25338, performs two calls to another routine with stack-based arguments, updates the table values, and performs a final call before branching.
- `execute_glyph_sequence_variant_c`: Stores two 16-bit values into a table at offsets -25346 and -25344 relative to a4, clears a word at offset -25338, performs five calls to another routine using various combinations of d4 and d5 as stack arguments, and then branches.
- `execute_glyph_sequence_variant_d`: Stores two 16-bit values into a table at offsets -25346 and -25344 relative to a4, clears a word at offset -25338, performs three calls to another routine, updates the table with incremented values, and performs a final call before branching.
- `execute_glyph_sequence_variant_e`: Stores two 16-bit values into a table at offsets -25346 and -25344 relative to a4, clears a word at offset -25338, and performs four calls to another routine using specific offsets of d5 and d4 as stack arguments before branching.
- `execute_glyph_sequence_variant_f`: Stores an incremented value into a table at offset -25346 relative to a4, stores d5 into offset -25344, clears a word at offset -25338, and performs five calls to another routine with various stack-based arguments before branching.
- `execute_glyph_sequence_2`: Stores two 16-bit values into a table at offsets -25346 and -25344 relative to a4, clears a word at offset -25338, and performs four calls to another routine using modified versions of the second stored value as arguments.
- `execute_glyph_sequence_variant_h`: Stores two 16-bit values into a table at offsets -25346 and -25344 relative to a4, clears a word at offset -25338, and performs two calls to another routine with stack-based arguments before branching.
- `execute_glyph_sequence_variant_i`: Stores two 16-bit values into a table at offsets -25346 and -25344 relative to a4, clears a word at offset -25338, performs four calls to another routine, updates the table with an incremented d5 value, and performs a final call before branching.
- `execute_glyph_sequence`: Stores two values into a table at offsets -25346 and -25344 relative to a4, then performs a sequence of four calls to another routine using values from d4 and d5, followed by a conditional jump based on a comparison.
- `draw_vector_text_string`: Draws a zero-terminated string one character at a time from a vector glyph table, advancing the cursor by a width for each space and plotting the strokes of each glyph through called routines.
- `render_glyph_control_sequence_2`: Updates a coordinate structure in a memory block by writing values from registers and then calls a drawing routine multiple times with varying offsets.
- `render_glyph_control_sequence_3`: Updates a coordinate structure in a memory block and calls a drawing routine multiple times based on specific offsets and values derived from a string of control bytes.
- `render_glyph_control_sequence_4`: Updates a coordinate structure in a memory block and calls a drawing routine for each glyph control byte in a string.
- `draw_three_right_side_segments_2`: Stores word values from registers d4 and d5 into global variables at offsets -25346 and -25344, clears a state word at offset -25338, then submits three pairs of coordinates using d4 and d5 with specific offsets and increments to draw line segments.
- `render_glyph_control_sequence_5`: Updates a coordinate structure in a memory block and calls a drawing routine for each glyph control byte in a string.
- `update_glyph_coordinates_and_draw`: Updates a coordinate structure in a memory block using values from registers and calls a drawing routine multiple times with varying offsets.
- `draw_three_right_side_segments_3`: Stores d4 plus five into a global variable at offset -25346(a4), stores d5 into a global variable at offset -25344(a4), clears a global state word at offset -25338(a4), then submits three pairs of values using d4 and d5 with specific offsets and increments, followed by a branch.
- `render_glyph_control_sequence_6`: Updates a coordinate structure in a memory block by adding offsets to values in d4 and d5, then calls a drawing routine multiple times with varying coordinate parameters.
- `render_glyph_control_sequence_7`: Updates a coordinate structure in a memory block and calls a drawing routine for each glyph control byte in a string.
- `render_glyph_control_sequence_8`: Updates a coordinate structure in a memory block by adding offsets to values in d4 and d5, then calls a drawing routine multiple times with varying parameters.
- `render_glyph_control_sequence_9`: Updates a coordinate structure in a memory block by adding various offsets to values stored in registers d4 and d5, then calls a drawing routine multiple times with these modified coordinates.
- `render_glyph_control_sequence`: Iterates through a string of glyph control bytes, updating a coordinate structure in a memory block and calling a drawing routine for each character or special stroke pattern.
- `draw_five_offset_segments`: Stores d4 and d5 plus five as drawing coordinates, clears a state word, makes five coordinate-pair calls, restores the stack, then branches onward.
- `draw_three_corner_segments`: Stores d4 and d5 plus five as coordinates, clears a state word, submits three coordinate pairs through the a4 call vector, then branches onward.
- `draw_four_box_edges`: Stores d4 and d5 as coordinates, clears a state word, submits four corner-related coordinate pairs through the a4 call vector, then branches onward.
- `draw_four_cross_segments`: Sets coordinates from d4 and d5 plus five, clears a state word, makes four drawing calls using zero, two, and five offsets, then branches onward.
- `draw_five_inset_segments`: Sets both stored coordinates five above d4 and d5, clears a state word, submits five pairs including zero, three, and five offsets, then branches onward.
- `draw_split_shape_segments`: Draws four pairs from the initial coordinates, resets stored coordinates to d4 and d5 plus three, draws one final pair, then branches onward.
- `execute_glyph_sequence_variant_f_2`: Stores an incremented value into a table at offset -25346 relative to a4, stores d5 into offset -25344, clears a word at offset -25338, and performs five calls to another routine with various stack-based arguments before branching.
- `draw_two_shifted_segments`: Draws one pair from d4 plus four and d5, shifts the stored x coordinate by two, draws a second pair, then branches onward.
- `draw_three_square_segments`: Stores d4 and d5, clears a state word, submits three coordinate pairs using d5 plus five and d4 zero or five, then branches onward.
- `draw_six_diagonal_segments`: Repeatedly updates stored coordinates from d4 and d5, clears the state word, submits six staggered pairs through the a4 call vector, then branches onward.
- `draw_five_centered_segments`: Stores d4 and d5, clears a state word, submits five pairs using vertical offsets zero, three, and five with matching horizontal offsets, then branches onward.
- `draw_two_opposed_segments`: Draws a pair at d4 plus five and d5 plus five, changes the stored vertical coordinate by five, draws the opposing pair, then branches onward.
- `draw_three_stepped_segments`: Draws two pairs from the base coordinates, shifts stored coordinates by two and three, draws a third pair at d4 plus two and d5 plus five, then branches onward.
- `draw_three_outer_segments`: Stores d4 and d5, clears a state word, submits three pairs spanning the base and five-offset coordinates through the a4 call vector, then branches onward.
- `draw_single_offset_two_five`: Stores d4 and d5 plus two, clears a state word, calls the a4 vector with d4 plus five and d5 plus two, then branches onward.
- `draw_single_offset_five_five`: Stores d4 and d5 plus five, clears a state word, calls the a4 vector once with both coordinates increased by five, then branches onward.
- `draw_single_offset_one_five`: Stores d4 plus one and d5 plus five, clears a state word, calls the a4 vector with those same offset coordinates, then branches onward.
- `draw_two_upper_offset_segments`: Stores d4 plus two and d5 plus four, clears a state word, submits pairs at offsets two and five, then one and six, before branching onward.
- `draw_single_offset_one_one`: Stores d4 plus one and d5, clears a state word, calls the a4 vector with d4 and d5 each increased by one, then branches onward.
- `draw_two_vertical_pairs`: Sets stored coordinates to d4 plus two and d5 plus four for one call, then changes d5 to plus two for a second call and branches onward.
- `draw_seven_complex_segments`: Updates stored coordinates several times, clears the state word before groups, submits seven coordinate pairs, increments d4 by one, then branches onward.
- `draw_seven_variant_segments`: Sets seven coordinate origins from d4 and d5, clears the state word for each group, makes seven drawing calls, increments d4, then branches onward.
- `draw_two_crossed_pairs`: Sets stored coordinates to offsets one and three for the first call, then three and one for the second call, clearing state before each.
- `draw_three_vertical_offsets`: Stores d4 plus two and d5, clears a state word, submits three pairs at d5 offsets two, four, and six, then branches onward.
- `draw_three_right_side_segments`: Stores d4 plus four and d5, clears a state word, submits three pairs using d4 offsets six, six, and four with rising d5 offsets, then branches onward.
- `pick_random_entry_and_draw`: Chooses a random entry from a table of three-byte records within up to thirty attempts, then draws it as a text string or a glyph depending on its code, using a buffer when a flag bit is set; it also draws a fixed entry when a counter exceeds two.
- `process_initials_key_input`: Handles one key code for an initials entry field of up to three characters: a letter or space is appended while there is room, code 3 removes the last character, code 2 adds a space, and other codes are rejected; it returns minus one while a frame counter is below 1501 and zero otherwise.
- `draw_counter_text_item`: Derives a horizontal position from a counter, draws a text item through a lookup call, then clears a flag and calls one routine when the state flag was set.
- `draw_high_score_table`: Draws a table of ten rows with rank numbers, initials and scores in formatted fields, highlighting the row of a new entry and drawing messages from the referenced text; when a new entry is pending it reads initials through a key-input routine, otherwise it waits for about 500 frames.
- `insert_random_total_into_table`: Sums nine values from a random-number routine, then inserts the total into a ten-entry sorted table by shifting lower entries down, and calls one routine after placing it.
- `open_system_libraries_setup`: Opens system libraries and creates device and timer request structures through library vector calls, setting their fields and issuing requests; it calls an error routine whenever an open or allocation returns zero.
- `clear_flag_and_call_library`: Clears a global variable to zero and calls one routine with a fixed 32-bit constant, which is a library vector call at a fixed offset from a loaded library base.
- `initialize_data_structure`: Modifies bits in global variables and populates a table with several constant values and a pointer.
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
- `call_single_routine_passthrough`: Calls one routine and returns with no other work.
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
- `advance_music_channel_tick`: Runs one music tick for two channels: when a channel's counter expires it reads the next two sequence bytes, sets the period and volume from the note table and starts a sample with a duration from a lookup table, otherwise it decrements the counter.
- `initialise_music_playback`: Resets both music sequence pointers to their starts, clears the timer and duration globals, enables the audio DMA channels and interrupts, and marks playback as active.
- `stop_music_playback`: Writes a value of three to an output global and clears the playback-active flag, which stops music output.
- `set_playback_active_flag`: Sets the playback-active flag to one, so that the music routines treat playback as running.
- `read_playback_active_flag`: Returns the current value of the playback-active flag.
- `map_code_to_routine_result`: Takes a code and calls one routine for the codes 0, 2, 4, 6, 8, 12 and 19, returning that routine's result; for any other code it returns the code minus 19 without calling anything.
- `initialise_round_state_and_layout`: Resets round state, derives scoring values from a level counter, fills 26 records with random positions, loads a level layout from a table, counts marker entries, and for later levels draws the tower-clearing bonus text and status shapes at fixed positions.
- `update_and_compact_entry_list`: Moves each entry in a list by a speed and an acceleration, adds a random jitter to some entries, then removes entries that fall below a threshold by compacting the list.
- `scroll_entry_ring_respawn`: Scrolls a ring of records by a random step, appends a fresh record when the leading record passes a threshold, rotates a five-entry group between two sets, and periodically refreshes a pattern table from a stored list.
- `generate_row_entries_both_sides`: Generates entries for five rows by scanning from each side of the screen and placing an entry wherever a random test passes, storing its position, type and a value derived from its depth.
- `draw_typed_object_pieces`: Draws an object according to its type code through a sequence of plotting calls, then for each of four sub-parts within depth range projects a point and draws that part at the computed scale.
- `spawn_marked_entries_from_list`: For each entry of a type below three that is not already marked, when a random test passes, marks it and creates a new entry at an offset position within the list's range.
- `check_entry_hits_and_draw`: Checks the entries of a list against a target position and type, and on a hit marks the entry, plays a sound effect through a call and sets a flag; it then draws the entries at their positions.
- `claim_nearby_entry_when_clear`: Walks the list of records and removes the first one ahead of a threshold that passes two random tests, starting a timer; when a flag is clear it also scans for a secondary condition on the remaining records.
- `update_scroll_offset_and_lookup`: Adjusts a scroll offset that eases toward a target or accelerates while a flag is active, then looks up two values at that offset and stores them as scaled offsets.
- `update_scroll_velocity_damped`: Sets motion globals from a level counter, damps a velocity value toward a target, and when a flag is set toggles a byte, resets a countdown and calls a routine.
- `draw_blinking_indicator`: Draws a blinking indicator at a fixed position: when a timer is not running it draws a symbol on alternate frames, otherwise it chooses one of two symbols from a status bit, and it advances the frame counter.
- `draw_frame_with_optional_overlay`: Draws the background and foreground layers through called routines, then draws two overlay items when the level is above two, a counter is below 500 and a flag is clear, and finishes with a final call.
- `run_wave_intro_sequence`: Returns zero on the first level; on later levels it runs a sweep of frames while a position value exceeds 5000, easing a scroll value and drawing each frame, then waits for a frame condition, draws two items, and returns the flag value.
- `project_two_depth_offsets`: Divides two stored 32-bit values by two depth-dependent denominators offset by 470 and 730 units, and stores the four 16-bit quotients in globals.
- `project_offset_pair_by_depth`: Divides the argument offset by 30720 above and below, using two depth-dependent denominators offset by 470 and 730 units, and stores the four quotients in globals.
- `project_triple_values_by_depth`: Divides three stored 32-bit values by two depth-dependent denominators offset by 450 and 750 units, storing the six quotients in globals.
- `project_offset_triple_wide`: Divides the argument by denominators derived from a depth value to compute two quotients offset by plus and minus 46080 and a third quotient, storing the three results in globals.
- `draw_tactical_hint_text`: Draws hint text lines chosen by the level, including Use the Force, Exhaust Port Ahead, Exhaust Port Missed and Avoid Catwalks, then draws a block of cells that cycles through three marker values.
- `initialise_column_positions`: Resets scroll and count state, points two list pointers at their buffers, and fills eleven column slots with increasing positions stepped by 1900, each paired with a second value 950 further on.
- `scroll_column_list_tick`: Scrolls eleven column positions and a set of records, recycling the first column off the left edge by shifting the list and appending a new column 1900 further along, updates two projection values from a rotation global, and compacts records that have left the screen.
- `draw_column_tile_pattern`: Draws a vertical column of tiles between two rows derived from a mode value, plotting sixteen-entry tile patterns through lookup and plot calls for each row.
- `show_bonus_score_screen`: Draws the end-of-wave bonus screen with the referenced lines about the Death Star being destroyed, starting bonus points, shield bonus and shield strength, builds a bonus line from the shield count, flashes the display over several timed frames, then clears it.
- `test_shot_hit_region`: Tests whether a shot lies within a target box for the flagged regions, and on a hit clears the active flag, toggles a status byte, calls a hit routine and starts a sound effect.
- `draw_shape_by_code`: Draws one of three marker shapes chosen by a code, plotting a fixed sequence of points around the stored marker coordinates: code twelve draws a longer pattern, code eight a short four-point box, and other codes a standard box.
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
- `compute_base_relative_address`: Returns an address formed by adding a fixed negative offset to the A4 base register, giving a pointer to a slot in the global data area.
- `call_library_vector_30`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `clear_table_and_open_libraries`: Zeroes a long block of longwords, records the exec library base in a global, and checks a flag bit in a library structure before calling a library vector.
- `initialize_file_operation`: Loads a memory address from a fixed location and passes it to a library function, then stores the result in another fixed location before branching based on the result.
- `stub_return_only`: Routine consisting only of a return, with no calls, memory access or hardware register use; it does no work.
- `allocate_and_fill_file_record`: Allocates a block sized from a stored index multiplied by six, sets its header fields and writes a four-character tag into it.
- `tiny_move`: Small routine of 1 instruction that copies d0 to d5.
- `split_command_line_arguments`: Splits a text buffer into whitespace-separated tokens, keeping spaces inside double quotes and treating a doubled quote as one quote character.
- `tiny_move_2`: Small routine of 1 instruction that copies d0 to d0.
- `copy_string_pad_zeros`: Copies bytes from a source string into a destination buffer until a zero byte is copied or the count runs out, then writes zero bytes over the rest of the count.
- `append_string_capped`: Moves to the end of the destination string and copies the source after it, stopping at a zero byte or after a fixed maximum length.
- `copy_string_with_limit`: Copies bytes from a source pointer to a destination pointer, stopping at a null terminator or when a counter reaches negative one, and ensures a null terminator is written at the next destination byte if the counter expires first.
- `copy_string_to_buffer`: Copies bytes from a source string to a destination buffer until a zero byte is copied, including the terminator.
- `multiply_32_bit_values`: Computes the full 64-bit product of two 32-bit values using the cross terms of their 16-bit halves.
- `load_icon_library_for_window`: Opens a library by a global name and, if that succeeds, uses a value from the caller's structure to open a second resource.
- `format_into_buffer`: Stores a destination pointer in a global, runs a formatting routine that emits characters through the byte-writing callback, then writes a terminating zero at the destination.
- `format_into_buffer_short`: Stores a destination pointer in a global, runs a formatting routine that emits characters through the byte-writing callback, then writes a terminating zero at the destination.
- `write_byte_advance_cursor`: Writes the low byte of its argument to the location held in a global cursor pointer, advances that cursor by one, and returns the byte.
- `forward_format_to_callback`: Passes a format string and its stack arguments to the formatter, using the byte-writing callback as the output routine.
- `invoke_two_subroutines`: Pseudo-code is unavailable because decompilation timed out.
- `format_string_to_output`: Walks a format string, sending literal characters through an output callback and handling conversion specifiers with flags, width, precision and length modifiers.
- `perform_signed_division`: Checks the signs of d0 and d1, calls another routine, and optionally negates the result before combining it with d1 into a 32-bit value.
- `negate_when_first_negative`: Calls another routine, then negates the value it leaves in the D1 register when the first operand is negative.
- `call_and_return_concatenated`: Calls another routine and returns a 64-bit value whose upper half is the value that routine left in the D1 register and whose lower half is the D1 value from before the call.
- `forward_call_and_return`: Calls one routine and then returns, with no other work in the body.
- `perform_32bit_division`: Divides the 32-bit dividend in D0 by the divisor in D1 and returns the quotient in the upper half and the remainder in the lower half of a 64-bit result.
- `compute_string_length`: Walks a zero-terminated byte string to its terminator and returns the number of bytes before it.
- `trampoline_call_and_return`: Calls one other routine and returns, passing its own stack arguments along.
- `invoke_three_subroutines`: Pseudo-code is unavailable because decompilation timed out.
- `sequence_two_subroutine_calls`: Pseudo-code is unavailable because decompilation timed out.
- `walk_record_array`: Walks an array of 22-byte records from a start address up to a fixed end address, calling another routine with each record's address.
- `release_record_resources`: Returns a minus-one value for a null pointer.
- `release_record_without_check`: Applies the same flag-driven calls and field clearing as the null-checked cleanup routine to the record in address register A2, without a null check.
- `put_byte_into_buffer`: Writes one byte into a buffered output record and returns it, or returns a minus-one failure value when the record's error flag is set.
- `find_free_record_slot`: Scans an array of 22-byte records for the first one whose flag byte is clear, zeroes its three words and returns its address.
- `find_free_record_from_pointer`: Starts from the record in address register A2 and checks one 22-byte record at a time for a clear flag byte.
- `clear_record_header_words`: Zeroes three consecutive longwords starting at the address held in A2.
- `initialize_record_buffer`: Calls another routine to obtain a buffer pointer.
- `process_all_list_records`: Walks a singly linked list of records from a global head pointer, calling another routine on each record with a size taken from the record's second longword plus eight.
- `process_record_list_from_pointer`: Walks a singly linked list of records starting at the address held in A2, calling another routine on each record with a size taken from its second longword plus eight.
- `allocate_record_and_link`: Requests a block of the argument plus eight bytes through a library call.
- `forward_low_word_argument`: Forwards the low 16-bit word of its 32-bit argument to another routine and then returns.
- `unlink_record_from_list`: Searches the global linked list for the record whose data address is the argument minus eight.
- `unlink_record_matching_global`: Searches a linked list starting at the address in A2 for the record whose data address matches a fixed global slot.
- `unlink_record_from_predecessor`: Removes the record at A2 from a linked list by pointing its predecessor at the record's next pointer, or updates the global head when the record is first.
- `remove_list_head_record`: Sets the global list head to the next pointer of the record in A2, calls another routine, and returns zero.
- `check_table_entry_active`: Checks a record index against a bound held in a global and returns minus one, with an error code of two stored in a global, when the index is negative, too large, or points at an empty table entry.
- `handle_file_deletion`: calls a routine to delete a file and, if unsuccessful, calls a routine to report an I/O error and stores a value in a global variable.
- `return_zero`: returns the value zero to the caller.
- `invoke_two_unnamed_routines`: Pseudo-code is unavailable because decompilation timed out.
- `check_signal_bit_flag`: Calls a library routine with a zero value and a single-bit mask, then tests that bit in the result.
- `execute_output_and_callback`: Performs an output operation and then calls a function through a pointer stored in a table.
- `conditionally_call_resource_release`: Compares a byte from a pointer in a2 to a value in d1, and if they are not equal, calls a routine via a pointer stored at a negative offset from a4 before calling release_table_and_resources.
- `release_table_and_resources`: Calls another routine on each six-byte table entry, releases the table block, and invokes an optional hook.
- `release_table_entries_supervised`: Calls another routine on each six-byte table entry, releases the table block, invokes an optional hook and releases three further stored pointers.
- `tiny_rte`: Small routine of 1 instruction that returns from the exception.
- `finish_buffer_release_sequence`: When the secondary pointer is clear and the primary pointer is set, calls another routine with the stored pointer and a size from the stored count, then again with the second stored pointer and a size of the count plus one, times four.
- `call_library_then_return_value`: Calls one library routine with no argument, then calls a second library routine with a stored pointer, and returns a longword taken from the A5 base.
- `tiny_move_unlk_rts`: Small routine of 3 instructions that copies (a7)+ to d4, then removes the stack frame held in a5, then returns.
- `clear_table_entry_by_index`: Validates a six-byte table index against a count held in a global.
- `clear_pointer_entry`: Checks a bit in a word at a pointer location, calls another routine if the bit is not set, and then zeroes the pointer.
- `call_close_handler`: Calls a function through a pointer retrieved from a table offset.
- `call_close`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `call_current_dir`: Wrapper that calls the dos library function CurrentDir and returns its result to the caller.
- `call_delay`: Wrapper that calls the dos library function Delay and returns its result to the caller.
- `call_delete_file`: Wrapper that calls the dos library function DeleteFile and returns its result to the caller.
- `execute_indirect_function_pointer`: Fetches a function pointer from a nested memory structure and executes it.
- `call_input`: Wrapper that calls the dos library function Input and returns its result to the caller.
- `call_io_err`: Wrapper that calls the dos library function IoErr and returns its result to the caller.
- `call_is_interactive`: Wrapper that calls the dos library function IsInteractive and returns its result to the caller.
- `execute_indirect_function_pointer_2`: Retrieves a function pointer from a nested table structure and executes it.
- `execute_indirect_function_pointer_3`: Retrieves a pointer from a nested memory structure and executes the function located at that address.
- `call_open`: Wrapper that calls the dos library function Open and returns its result to the caller.
- `call_output`: Wrapper that calls the dos library function Output and returns its result to the caller.
- `execute_indirect_function_pointer_4`: Retrieves a pointer from a nested table structure and executes the function located at that address.
- `execute_indirect_function_pointer_5`: Retrieves a function pointer from a nested table structure and executes it.
- `execute_indirect_function_pointer_6`: Retrieves a pointer from a nested structure within a data table and executes the function located at that address.
- `call_write`: Wrapper that calls the dos library function Write and returns its result to the caller.
- `call_library_vector_168`: Library stub: loads a library base from a global variable and calls the library function at offset minus 168 of that base, returning its result to the caller.
- `call_library_vector_108`: Library stub: loads a library base from a global variable and calls the library function at offset minus 108 of that base, returning its result to the caller.
- `call_library_vector_216`: Library stub: loads a library base from a global variable and calls the library function at offset minus 216 of that base, returning its result to the caller.
- `call_library_vector_450`: Library stub: loads a library base from a global variable and calls the library function at offset minus 450 of that base, returning its result to the caller.
- `forward_library_vector_call`: Jumps through a library vector at a fixed offset from a library base stored in a global slot.
- `call_library_vector_414`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `allocate_record_with_fields`: Calls a routine with a minus-one argument and returns zero when the result is minus one.
- `release_record_block`: Clears the record's marker byte and two longword sentinels, calls another routine on the record's byte field when its pointer field is set, and then frees the record block through a library call.
- `call_library_vector_354`: Library stub: loads a library base from a global variable and calls the library function at offset minus 354 of that base, returning its result to the caller.
- `call_library_vector_330`: Library stub: loads a library base from a global variable and calls the library function at offset minus 330 of that base, returning its result to the caller.
- `call_with_constant_48`: Calls another routine with the input parameter and the fixed value 48, then returns.
- `forward_pointer_argument`: Passes its pointer argument to another routine and returns without other work.
- `allocate_tagged_block`: Returns zero when the first argument is zero.
- `free_tagged_block`: Returns zero for a null pointer.
- `forward_library_vector_198`: Jumps through the library vector at a fixed offset from a library base stored in a global slot.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_456`: Library stub: loads a library base from a global variable and calls the library function at offset minus 456 of that base, returning its result to the caller.
- `forward_library_vector_294`: Jumps through the library vector at a fixed offset from a library base stored in a global slot.
- `call_library_vector_294`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `forward_library_vector_132`: Jumps through the library vector at a fixed offset from a library base stored in a global slot.
- `call_library_vector_132`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `forward_library_vector_210`: Jumps through the library vector at a fixed offset from a library base stored in a global slot.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_336`: Library stub: loads a library base from a global variable and calls the library function at offset minus 336 of that base, returning its result to the caller.
- `call_library_vector_372`: Library stub: loads a library base from a global variable and calls the library function at offset minus 372 of that base, returning its result to the caller.
- `setup_pointer_chain`: Stores the address of its pointer argument into the memory it points to, adds four to that stored value, clears the next longword in the block and stores the original pointer value in the longword after it.
- `call_library_vector_444`: Library stub: loads a library base from a global variable and calls the library function at offset minus 444 of that base, returning its result to the caller.
- `forward_library_vector_552`: Jumps through the library vector at a fixed offset from a library base stored in a global slot.
- `call_library_vector_552`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_138`: Library stub: loads a library base from a global variable and calls the library function at offset minus 138 of that base, returning its result to the caller.
- `call_library_vector_174`: Library stub: loads a library base from a global variable and calls the library function at offset minus 174 of that base, returning its result to the caller.
- `call_library_vector_360`: Library stub: loads a library base from a global variable and calls the library function at offset minus 360 of that base, returning its result to the caller.
- `call_library_vector_378`: Library stub: loads a library base from a global variable and calls the library function at offset minus 378 of that base, returning its result to the caller.
- `call_library_vector_306`: Library stub: loads a library base from a global variable and calls the library function at offset minus 306 of that base, returning its result to the caller.
- `call_library_vector_384`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.
- `call_library_vector_222`: Library stub: loads a library base from a global variable and calls the library function at offset minus 222 of that base, returning its result to the caller.
- `call_library_vector_270`: Library stub: loads a library base from a global variable and calls the library function at offset minus 270 of that base, returning its result to the caller.
- `call_library_vector_96`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_library_vector_90`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_78`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `setup_disk_track_dma`: Sets up the floppy disk controller for a track transfer: it disables interrupts around a timing loop, writes a sync word and the buffer address and length to the disk registers, and enables interrupts again.

### Star Wars (1987)(Domark).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_movea_jsr_moveq_rts`: Short code fragment that saves registers on the stack, then copies a1 to a2, then copies an address to a0, then copies the memory at an offset from a2 to a1, then copies the memory at an offset from a2 to a2, then calls the routine whose address is in a2, then restores saved registers from the stack, then loads 0 into d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_bit_across_four_bitplanes`: Loops over a pixel counter in d1, computing a bitplane address from a base pointer at offset -26244 of a4 and an offset in d2.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bset_adda_dbra_rts`: Short code fragment that sets bit d6 of the memory at an offset from a0 (3 times in a row), then adds d4 to a0, then loops back while counting down d1, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bclr_adda_dbra_rts`: Short code fragment that clears bit d6 of the memory at an offset from a0 (2 times in a row), then adds d4 to a0, then loops back while counting down d1, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_bclr_adda_dbra_rts`: Short code fragment that copies d0 to the memory at an offset from a7, then copies d0 to the top of the stack, then clears bit d6 of the memory at an offset from a0, then adds d4 to a0, then loops back while counting down d1, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_bits_across_four_bitplanes`: Identical code to R3: iterates over a pixel count in d5 and a bit index in d6, setting the masked bit in all four bitplane bytes at offsets 0, 8000, 16000, and 24000 from a0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_and_set_bits`: Clears and sets specific bits in four memory locations offset from a pointer, advancing the pointer and decrementing a counter in a loop until it reaches zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_bits_across_four_bitplanes`: Identical code to R3: iterates over a pixel count in d5 and a bit index in d6, setting the masked bit in all four bitplane bytes at offsets 0, 8000, 16000, and 24000 from a0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decrement_and_clear_bits`: Processes bits in two memory locations by clearing specific bit positions, advances a pointer, and decrements counters in a loop until the counter reaches zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `shift_and_clear_bits`: Shifts bits through a memory location while clearing specific bits in a loop, decrementing counters and advancing a pointer until the loop terminates.
- `clear_and_set_bits_2`: Clears and sets specific bits in multiple memory locations based on a counter and bit position, then performs a final bit operation before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_bits_across_four_bitplanes_2`: Loops over a column counter in d0 and a bit index derived from d6 masked to 0-7, setting that bit in all four bitplane bytes at offsets 0, 8000, 16000, and 24000 from pointer a0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_pixel_bits`: Updates pixel bit patterns in multiple memory locations based on a counter and bit position, then adjusts the counter and pointer before continuing the loop.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_bits_and_copy_bytes_across_planes`: Iterates over a pixel counter in d0 and a bit index in d6, clearing the masked bit at offsets 0 and 24000 while setting it at offsets 8000 and 16000.
- `bit_operations_with_loop`: Performs bit clearing and setting operations on memory locations based on calculated offsets, with nested loop control for multiple iterations.
- `conditional_bit_modify`: Checks coordinate boundaries and performs bit manipulation on a memory location if coordinates are within valid ranges.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_3`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_4`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_5`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_6`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_7`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_8`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_9`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_10`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_11`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_12`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_13`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_14`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_15`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_16`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_17`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_18`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_19`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_20`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_21`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_22`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_23`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_24`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_25`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_26`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_27`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_28`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_29`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_30`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_31`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_32`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_33`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_34`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_35`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_36`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_37`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_38`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_39`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_40`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_41`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_42`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_43`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_4`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_44`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_45`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_5`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_46`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_47`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_6`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_48`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_49`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_7`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_8`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_9`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_50`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_10`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_11`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_12`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_51`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_52`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_13`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_53`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_14`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_54`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_55`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_15`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_56`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_57`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_58`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_59`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_60`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_16`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_61`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_17`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_62`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_18`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_63`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_19`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
