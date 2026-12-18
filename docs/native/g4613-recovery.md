# Game 4613 (oswald (1988)(starvision)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04613). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 26 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 14 of 14 units identical (bytes and relocations), 5 raw-word lines |
| Functions named and described | pass, 405 of 405 named (0 author symbols), 405 of 405 described (171 by rule, 196 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 117 of 117 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 40064 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 9711 of 9711 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 415470 |
| code | 32582 |
| data | 124588 |
| padding | 7456 |
| unused | 321024 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| run | 2 | 768 | 25 |
| stack | 2 | 117 | 2 |
| delete | 2 | 718 | 34 |
| type | 2 | 434 | 15 |
| assign | 2 | 410 | 7 |
| endcli | 2 | 182 | 3 |
| dir | 2 | 721 | 37 |
| echo | 2 | 154 | 4 |
| list | 2 | 424 | 16 |
| Oswald (1988)(Starvision).adf:usaload.bin | 2 | 149 | 13 |
| info.library | 25 | 2994 | 181 |
| Oswald (1988)(Starvision).adf:usaberry17.bin | 2 | 2630 | 67 |
| Oswald (1988)(Starvision).adf:bootblock | 1 | 10 | 1 |
| Oswald (1988)(Starvision).adf:loadscr.bin (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- reference run ref ends at a 68000 address error (odd PC an address after an address): the harness halted there, nothing after it ran (68000 HALTED: address error at odd PC an address after an address, vector 3 an address is not a handler in RAM (the 68000 double-faults and halts); run ended at frame 0)
- oswald (1988)(starvision)/Oswald (1988)(Starvision).adf:loadscr.bin: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- 1 never-loaded region(s), 40064 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### run

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `allocate_object_substructure`: Allocates multiple sub-structures via repeated calls to an allocation routine, storing the returned pointers at offsets 0, 4, 8, 32, 44, 52, 56, 60, 64, 68, and 72 of the structure in a1.
- `allocate_object_buffer_from_table`: Reads a type byte from a table indexed by the object index (shifted left by 2) stored at offset 0 of the structure in a1, stores it at offset 20 and computes a source pointer at offset 24 as index times 4 plus 1.
- `copy_bytes_to_object_buffer`: Computes a size by adding 11 to the value at offset 12 of the structure in a1 and stores the result at offset 16, then initializes a counter at offset 84 to zero.
- `initialize_object_and_spawn_children_2`: Initializes an object entry by setting its type field to 4, clearing a secondary field, and copying a parent reference from another slot in the structure pointed to by a1.
- `initialize_object_and_spawn_children`: Initializes an object entry by setting its type field to 4, clearing a secondary field, and copying a parent reference from another slot in the table indexed by the object's parent index.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_tst_bne_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_and_tst_beq_ori_moveq_cmp_blt`: Short code fragment that copies 128 to d1, then masks d1 with the memory at an offset from a1, then tests d1, then branches if the last result was zero, then merges an address into the memory at an offset from a1, then loads 133 into d1, then compares d1 with the memory at an offset from a1, then branches if the comparison was less, then jumps to another point in the code.
- `process_object_state_transition`: Copies the value at offset 64 of the object in a1 to offset 108, then calls a dispatch routine via function pointer with parameters including offset 48, offset 52, and constant 320.
- `reset_object_state_2`: Stores an object pointer into a table indexed by two summed values, invokes two dispatch routines via function pointers with parameters from offsets 92, 96, 100, and 104 of the object in a1, then clears multiple fields in a secondary array indexed by offset 12.
- `reset_object_state`: Calls a routine via a function pointer with parameters from offsets 92, 96, 100, and 104 of the object in a1, then stores the result at offset 128 and copies the first longword to offset 132.
- `initialize_linked_list_node_2`: Allocates memory via a dispatch table, links the new node into a doubly-linked list using indices from the structure in a0 and fields at offset 20 of the node, then initializes additional sub-lists for child nodes by allocating and linking them based on flags read from the parent structure.
- `initialize_linked_list_node`: Allocates memory via a dispatch table, links the new node into a doubly-linked list using indices from the structure in a0 and fields at offsets 24, 28, and 36 of the node in a1, sets flag bits in offset 32, and stores a computed mask value at offset 44 of a sibling entry.
- `frag_move_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then jumps to the address in a6.
- `frag_tst_bne_lea_move_lsr_bra`: Short code fragment that tests d3, then branches if the last result was not zero, then loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `load_parent_pointer_from_table`: Reads the index at offset 8 of the structure in a1, shifts it left by 2, loads the corresponding longword from offset 24 of the table in a0 into offset 12 of the node, and if that index was zero loads an address from offset 344 of a4 into d1 before branching onward.
- `frag_move_lsl_tst_bne_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d1, then copies d1 to the memory at an offset from a1, then tests the memory at an offset from a1, then branches if the last result was not zero, then copies 1000 to d1, then jumps to another point in the code.
- `frag_move_lsl_tst_bne_moveq_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d1, then copies d1 to the memory at an offset from a1, then tests the memory at an offset from a1, then branches if the last result was not zero, then loads 0 into d1, then jumps to another point in the code.
- `copy_sprite_data_between_buffers`: Reads a word pointer from offset 8 of the source structure in a1, calls another routine through a5 with function code 36 and a base address at offset 352 of a4, then stores the result at offset 24 of a1.
- `copy_byte_array_between_buffers`: Reads a count byte from the source buffer indexed by offset 16 of a1, stores it at offset 28 of a1, then loops copying that many bytes one at a time from the source region in a0 to a destination region computed via the pointer at offset 4 of a0, incrementing a counter at offset 32 each iteration.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.
- `frag_clr_moveq_add_lsr_move_bra`: Short code fragment that clears the memory at an offset from a1, then loads 4 into d2, then adds a1 to d2, then shifts d2 right by 2, then copies d2 to the memory at an offset from a1, then jumps to another point in the code.
- `unlink_node_from_circular_list`: Allocates a new node via a dispatch call, stores its index at offset 12 of a1, clears the corresponding table slot in a0, links it into a circular doubly-linked list by updating forward and backward pointers through the table in a0, then loops back if the next node pointer is nonzero before jumping to the address in a6.

### stack

- `find_max_and_prepare_buffer_2`: Walks a linked list of entries starting from a table at offset 356 of the structure in a2, tracking the maximum value found in each entry's indexed field.
- `frag_move_bra_2`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### delete

- `find_max_and_prepare_buffer_3`: Walks a linked list of entries starting from a table at offset 356 of the structure in a2, tracking the maximum value found at a field offset within each entry.
- `frag_move_bra_3`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_sprite_processor_state`: Computes a sprite count by dividing a value at offset 16 of the structure in a1 by 4, stores it at offsets 12 and 536, clears associated counters, then iterates through a sprite table reading type bytes and dispatching sub-operations based on type values (35, 37, 39, 40, 124) via function pointer calls.
- `resolve_script_token_operands`: Computes a base pointer into the script data table by adding two offset fields (at offsets 536 of a4 and a1) scaled by four, then reads two operand bytes from that table using index values stored at offsets 0 and 4 of the structure in a1.
- `allocate_and_initialize_struct`: Adds one to the value at offset 536 of the structure in a1, then calls through a5 with size 560 in d0 and advances a4 by 572 bytes.
- `process_dialogue_script_tokens`: Reads tokens from a script table indexed by offsets stored in a structure, dispatching on token type values (35, 37, 39, 40, 63, 124) to switch between dialogue segments via a called routine at offset 572 from the base pointer.
- `dispatch_script_token_type`: Reads a token type value from offset 544 of the structure in a1 and compares it against constants 35, 37, 40, and 124 to branch to one of several handler paths.
- `bounds_check_and_dispatch`: Increments a 32-bit counter at offset 536 of the structure in a1, compares it against a limit at offset 540 of the structure in a4, and if not exceeded reads a byte from a table indexed by a scaled long value at offset 8 of the structure in a1, comparing it against another field at offset 532 of the structure in a1.
- `frag_tst_bne_moveq_jmp`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `advance_bytecode_fetch_operands`: Increments a program counter stored at offset 532 of the structure in a1, fetches the next opcode byte from a table indexed by that counter through a base pointer in a0, and stores it at offset 556.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `check_next_byte_match`: Computes an index from a base offset stored at offset 548 of the structure in a1 plus one, adds the value at offset zero of that structure shifted left by two, reads a byte from the buffer in a0 at that combined index and stores it at offset 552 of the structure.
- `dispatch_opcode_from_table`: Reads a long value at offset 552 of the structure in a1 and compares it against constants 35, 37, 39, 40, 63, and 124, branching to different handler addresses for each match or falling through to a default path.
- `frag_moveq_add_bra_2`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_tst_bne_moveq_move_bra`: Short code fragment that tests d1, then branches if the last result was not zero, then loads 255 into d2, then copies d2 to the memory at an offset from a4, then jumps to another point in the code.
- `search_table_for_matching_entry`: Loads a count from offset -32 of the structure in a4 into offset 4 of the structure in a1, then loops with an index starting at 1 comparing the value at offset 0 of a1 against entries in a table indexed through a0 using a base offset from -36 of a4.
- `frag_addq_move_add_lsl_jmp`: Short code fragment that adds 1 to the memory at an offset from a4, then copies the memory at an offset from a4 to d1, then adds the memory at an offset from a4 to d1, then shifts d1 left by 2, then copies the memory at a1 to an indexed entry from a0, then jumps to the address in a6.
- `frag_move_cmp_bgt_moveq_bra`: Short code fragment that copies the memory at an offset from a4 to d1, then compares d1 with the memory at an offset from a4, then branches if the comparison was greater, then loads 255 into d2, then copies d2 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_addq_move_lsl_add_moveq_jmp`: Short code fragment that adds 1 to the memory at an offset from a4, then copies the memory at an offset from a4 to d1, then shifts d1 left by 2, then adds the memory at an offset from a4 to d1, then loads 0 into d2, then copies an indexed entry from a0 to d2, then copies d2 to the memory at an offset from a4, then jumps to the address in a6.
- `conditionally_call_handler_twice`: Compares the long at offset -144 of the structure in a4 against 39.
- `frag_move_moveq_lea_jsr_bra`: Short code fragment that copies the memory at an offset from a4 to the memory at a1, then copies the memory at an offset from a4 to the memory at an offset from a1, then loads 20 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_moveq_move_jmp`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a4, then copies the memory at a1 to d1, then jumps to the address in a6.
- `frag_moveq_lea_jsr_move_jmp`: Short code fragment that loads 32 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies the memory at a1 to d2, then loads 20 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies the memory at a1 to d1, then jumps to the address in a6.
- `save_value_and_conditionally_reset_field`: Saves the long at offset 0 of a1 into d1, calls through a5 with d0 set to 20 and a4 pointing 132 bytes ahead, then restores d1 back.
- `dispatch_on_type_code`: Reads a long from offset 4 of the structure in a1 and compares it against constants -1, 35, 40, 41, and 124, branching to different handler paths for each match.
- `initialize_type_and_load_resources`: Clears the long at offset 4 of a1, calls through a5 with d0 set to 20 after adjusting a4 by -132, and stores the returned d1 into offset 8 of a1.
- `store_byte_at_computed_table_index`: Loads the long at offset -308 of a4, shifts it left by 2, adds the value at offset 0 of a1 to form an index into the table in a0, then stores the low byte of the long at offset -300 of a4 into that table position.
- `frag_move_moveq_lea_jsr_bra_2`: Short code fragment that copies the memory at an offset from a4 to d2, then copies the memory at an offset from a1 to d1, then loads 24 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `allocate_and_initialize_object_entry`: Copies a long from a table in a0 indexed by d3 (shifted left by 2) into offset 12 of the structure in a1, sets offset 16 to -1, reads a byte from a0 at the computed index into offset 20, and calls through a5 with d0 set to 36 to store a result at offset 24.
- `allocate_and_retry_on_failure`: Calls through a5 with d0 set to 40 using the value at offset 8 of a1 as input, storing the result into offset 16 of a1.
- `initialize_structure_fields_and_allocate`: Stores -1 into offset 8 of the structure in a1, computes a pointer-based value by adding 20 to a1 then shifting right by 2, and stores it at offset 16.
- `frag_moveq_add_move_lea_jsr_tst_bne_jmp`: Short code fragment that loads 2 into d1, then adds the memory at an offset from a1 to d1, then copies 264 to d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `process_structure_with_multiple`: A large routine that reads fields at offsets 16, 248, 324, 328, and others from the structure in a1.

### type

- `find_max_and_prepare_buffer_4`: Walks a linked list of entries starting from a table at offset 356 of the structure in a2, tracking the maximum value found across all entries.
- `frag_move_bra_4`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `allocate_level_resources_2`: Allocates graphics and sound resources for a level by indexing into a resource descriptor table in a0 using the level number stored at offset 0 of the structure in a1, loading bitmaps, palettes, and sample data through a dispatch function pointer in a5.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `compute_byte_offset_and_call`: Computes a byte offset by shifting the long at offset 220 of the structure in a1 left by two, adding the long at offset 224, then reads a byte from a table in a0 at that offset.
- `compute_offset_dispatch_event`: Computes a byte offset from fields at offsets 220 and 224 of the structure in a1, reads a byte from that offset in the table pointed to by a0, calls a routine via a5 with function code 240, then compares the returned value against 72 and 78 to branch to different handlers.
- `advance_counter_and_allocate_buffers`: Increments the long at offset 224 of a1 and compares it against a byte read from a table in a0 indexed by the value at offset 220.
- `allocate_level_resources`: Sets a global flag at offset 616 of the structure in a2, then repeatedly calls a routine via a5 with size 232 to allocate or load resources from pointers stored at offsets 216, 220, and 148 of the structure in a2.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_move_movea_jsr_jmp`: Short code fragment that copies 232 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `read_input_with_menu_check`: Tests a flag at offset 612 of the global structure in a2, branching away if zero.
- `read_input_until_confirm_key`: Calls another routine through a5 with function code 16 to read an input value, then compares it against 13 (return), 10 (line feed), and 12 (form feed).
- `free_conditional_resources_via_dispatch`: Tests two global variables at offsets 604 and 608 of a2; if either is nonzero it passes that value as an argument with command code 12 to two different dispatch handlers, then unconditionally frees the resource at offset 632 through another handler before jumping to the address in a6.

### assign

- `find_max_and_prepare_buffer_5`: Walks a linked list of entries starting from a table at offset 356 of the structure in a2, tracking the maximum value found (initialized to 149) by comparing field values indexed through each node's count.
- `frag_move_bra_5`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_track_entry`: Initializes a track entry structure pointed to by a1 by storing its index, computing linked offsets at fields 208 and 244, clearing fields 472 and 476, and calling a memory allocation routine via a5 with size 492 bytes.
- `resolve_track_entry_collisions_2`: Resolves collisions between track entries by copying an entry at one index over another, then follows a chain of linked entries via offsets 0 and 12 in the table.
- `process_track_entry`: Reads a track entry index from offset 492 of the structure in a1, looks up fields at offsets 0, 40, and 12 in a table pointed to by a0, and stores results into offsets 496 and 500.
- `resolve_track_entry_collisions`: Copies a table entry at index offset 496 over the entry at index offset 492, then follows a chain of linked entries via offsets 0 and 12 in the table pointed to by a0 until reaching an entry whose type field at offset 4 is zero.
- `swap_entry_and_check_collisions`: Swaps two entries in a table indexed by values at offsets 472 and 492 of the structure in a1, setting a type field to one and clearing offset 472.

### endcli

- `find_max_and_prepare_buffer_6`: Walks a linked list of entries starting from a table at offset 356 of the structure in a2, tracking the maximum value found by comparing field values indexed through each node's second word.
- `frag_move_bra_6`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `allocate_and_initialize_resource`: Sets bits in the word at a1, stores a computed size there, then makes several dispatch calls via a5 to allocate resources of different types (opcodes 76, 60, 68), storing results into offsets 48 and 52 of the structure at a1.

### dir

- `find_max_and_prepare_buffer_7`: Walks a linked list of entries starting from a table at offset 356 of the structure in a2, tracking the maximum value found (initialized to 149) by reading each entry's next-pointer and an indexed field.
- `frag_move_bra_7`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_frame_and_build_display_list`: Computes a display-list length as one quarter of the structure size at offset 16, stores it at offsets 12, 536 and 540 of two structures, clears counters at offsets 532, 540, 544, then calls a dispatcher routine with command code 548 to allocate display-list memory.
- `read_two_script_tokens`: Computes a script data pointer by adding offset 536 of the structure in a4 to offset 536 of the structure in a1, scaling by four, and storing the result at offset 540 of a1.
- `allocate_script_subroutine_slots`: Calls bounds_check_and_dispatch twice with size 564, first passing the value at offset 540 of the structure in a1 plus one as the count and then passing the value at offset 564 of that same structure.
- `execute_script_byte_loop`: Reads bytes sequentially from a script table indexed by a counter at offset 536 of the structure in a1, dispatching on token values (decimal 35, 37, 39, 40, 63, 124) to either call bounds_check_and_dispatch or switch to an alternate script context at offset 580.
- `dispatch_dialogue_token_type`: Reads the token type at offset 544 of the structure in a1 and compares it against constants 35, 37, 40, and 124, branching to one of several handler paths based on the match.
- `check_bounds_and_dispatch`: Increments a counter at offset 536 of the structure in a1, compares it against a limit at offset 540 of the structure in a4, and if not exceeded reads a byte from a buffer indexed by a scaled value at offset 8 of a1, comparing it to a threshold at offset 528.
- `frag_tst_bne_moveq_jmp_2`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `advance_byte_stream_and_dispatch`: Increments a byte counter at offset 532 of the structure in a1, reads a byte from a table indexed by that counter plus a base from offset 8, and stores it at offset 556 of the context in a4.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `check_trigger_byte_match`: Reads a byte from a data table indexed by a computed offset (base index plus one, scaled by four) and stores it at offset 552 of the structure in a1.
- `dispatch_opcode_from_structure`: Reads a 32-bit value at offset 552 of the structure in a1 and compares it against constants 35, 37, 39, 40, 63, and 124, branching to one of several handler routines based on which constant matches.
- `frag_moveq_add_bra_3`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_tst_bne_moveq_move_bra_2`: Short code fragment that tests d1, then branches if the last result was not zero, then loads 255 into d2, then copies d2 to the memory at an offset from a4, then jumps to another point in the code.
- `search_and_advance_index`: Loads a global index from offset -32 of a4 into the structure at a1, then loops comparing the value at (a1) against entries in a table pointed to by a0 indexed by the counter.
- `frag_addq_move_add_lsl_jmp_2`: Short code fragment that adds 1 to the memory at an offset from a4, then copies the memory at an offset from a4 to d1, then adds the memory at an offset from a4 to d1, then shifts d1 left by 2, then copies the memory at a1 to an indexed entry from a0, then jumps to the address in a6.
- `frag_move_cmp_bgt_moveq_bra_2`: Short code fragment that copies the memory at an offset from a4 to d1, then compares d1 with the memory at an offset from a4, then branches if the comparison was greater, then loads 255 into d2, then copies d2 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_addq_move_lsl_add_moveq_jmp_2`: Short code fragment that adds 1 to the memory at an offset from a4, then copies the memory at an offset from a4 to d1, then shifts d1 left by 2, then adds the memory at an offset from a4 to d1, then loads 0 into d2, then copies an indexed entry from a0 to d2, then copies d2 to the memory at an offset from a4, then jumps to the address in a6.
- `check_value_call_twice`: Compares a global variable at offset -144 of a4 against 39.
- `frag_move_moveq_lea_jsr_bra_3`: Short code fragment that copies the memory at an offset from a4 to the memory at a1, then copies the memory at an offset from a4 to the memory at an offset from a1, then loads 20 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_moveq_move_jmp_2`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a4, then copies the memory at a1 to d1, then jumps to the address in a6.
- `call_twice_store_results`: Calls through a5 twice: first with command 32 and pointer at offset 0 from a4, storing the result in d2; then with command 20 and pointer at offset 164 from a4, storing the result in d1.
- `call_save_compare_reset_field`: Calls through a5 with command 20 and pointer at offset 132 from a4, saving the returned value in d1 and writing it back to (a1).
- `dispatch_on_type_field_value`: Reads the long at offset 4 of the structure in a1 and compares it against the constants -1, 35, 40, 41, and 124, branching to different handler paths for each match.
- `initialize_fields_and_query_type`: Clears the long at offset 4 of the structure in a1, then calls through a5 with d0 set to 20 after adjusting a4 by -132, storing the returned d1 into offset 8.
- `store_byte_computed_index`: Loads a global value from offset -308 of a4, shifts it left by 2, adds the address in a1 to form an index into the buffer at a0.
- `frag_move_moveq_lea_jsr_bra_4`: Short code fragment that copies the memory at an offset from a4 to d2, then copies the memory at an offset from a1 to d1, then loads 24 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `initialize_entity_from_type_entry`: Initializes an entity structure by storing type-table data into fields at offsets 332 through 364, conditionally allocating bitmap blocks via two sub-calls, then loops over animation frames setting per-frame visibility and duration fields while checking global flags to optionally set a frame counter to 20.
- `allocate_entity_bitmaps_conditionally`: Tests a long word at offset 332 of the structure in a1 and branches away if zero; otherwise it loads values from offsets 8, 30, and 56 of the structure into d1, d2, and d3, sets d0 to 368, adjusts a4 by subtracting 4064, calls through a5, stores the result at offset 320 of the structure in a1, then branches forward.
- `frag_tst_beq_clr_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was zero, then clears the memory at an offset from a1, then jumps to another point in the code.
- `allocate_entity_bitmaps_and_store`: Reads a value at offset 8 of the structure in a1, stores it at offset 320, then if nonzero calls the allocator three more times with size 368 and different table-derived pointers (offset by -3980, -3484, and -3880 from a base loaded from offset 432 of a2), passing the value at offset 88 as an additional argument in the second call.
- `update_entity_type_and_state`: Updates an entity's type field at offset 356 by reading from a table indexed by the entity index, then checks whether the corresponding entry in a secondary table has value 90 and decrements a byte counter if so.
- `initialize_entity_from_type_table`: Checks whether a type field at offset 120 of a table indexed by a value at offset 88 of the entity structure in a1 equals 2, and if so calls a dispatch routine multiple times to allocate resources, store results into fields at offsets 356, 360, 340, 328, and 363 of the entity, write values back into the type table entries, and copy data from a buffer near offset 980 of a work area.
- `allocate_blocks_for_entry`: Checks three global flags in a2 and a field at offset 344 of the structure in a1 before proceeding.
- `allocate_two_blocks_check_result`: Calls through a5 twice to allocate or query memory blocks: first with size derived from offset 88 of a1 plus 2, using pointer at offset 992 from a4 and command 368; second with size from offset 4 of a1 minus 1, using data from offset 344 of a1 and pointer at offset -2920 from a4.

### echo

- `find_max_and_prepare_buffer_8`: Walks a linked list of entries starting from a global pointer at offset 356 of the structure in a2, tracking the maximum value found via field at offset 4 of each node.
- `frag_move_bra_8`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `lookup_and_check_sound_entry`: Stores the value in d1 shifted right by 2 into the pointer in a1, then calls through a5 to look up a table entry.
- `check_table_entry_play_sound`: Reads an index from the pointer in a1, shifts it left by 2 for word indexing into the table in a0, and if the entry at offset 0 is nonzero loads it as a value and calls routine (a5) with constant 340 in d0 and the object at offset 292 of a2 in a4.

### list

- `find_max_and_prepare_buffer_9`: Walks a linked list of entries starting from a table at offset 356 of the structure in a2, tracking the maximum value found across all entries.
- `frag_move_bra_9`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `frag_tst_bne_moveq_move_bra_3`: Short code fragment that tests d1, then branches if the last result was not zero, then loads 255 into d2, then copies d2 to the memory at an offset from a4, then jumps to another point in the code.
- `search_table_for_matching_entry_2`: Loops from index one up to a count stored at offset four of the structure in a1, computing an address as the base in a0 plus a stride from offset negative thirty-six of a4 times four plus the index times four.
- `frag_addq_move_add_lsl_jmp_3`: Short code fragment that adds 1 to the memory at an offset from a4, then copies the memory at an offset from a4 to d1, then adds the memory at an offset from a4 to d1, then shifts d1 left by 2, then copies the memory at a1 to an indexed entry from a0, then jumps to the address in a6.
- `frag_move_cmp_bgt_moveq_bra_3`: Short code fragment that copies the memory at an offset from a4 to d1, then compares d1 with the memory at an offset from a4, then branches if the comparison was greater, then loads 255 into d2, then copies d2 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_addq_move_lsl_add_moveq_jmp_3`: Short code fragment that adds 1 to the memory at an offset from a4, then copies the memory at an offset from a4 to d1, then shifts d1 left by 2, then adds the memory at an offset from a4 to d1, then loads 0 into d2, then copies an indexed entry from a0 to d2, then copies d2 to the memory at an offset from a4, then jumps to the address in a6.
- `conditionally_call_handler_twice_2`: Compares a global variable at offset negative one hundred forty-four from a4 against thirty-nine; if equal, it loads command twelve into d0, adjusts a4 by negative forty-eight, and calls through a5.
- `frag_move_moveq_lea_jsr_bra_5`: Short code fragment that copies the memory at an offset from a4 to the memory at a1, then copies the memory at an offset from a4 to the memory at an offset from a1, then loads 20 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_moveq_move_jmp_3`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a4, then copies the memory at a1 to d1, then jumps to the address in a6.
- `invoke_two_handlers_sequentially`: Calls through a5 with command thirty-two in d0 and a4 unchanged, then saves the long at offset zero of the structure pointed to by a1 into d2.
- `call_handler_and_conditionally_reset`: Calls through a5 with command twenty in d0 and a4 offset by one hundred thirty-two, then restores d1 into the structure at a1.
- `dispatch_on_type_field_2`: Reads the long at offset 4 of the structure in a1 and compares it against values -1, 35, 40, 41, and 124.
- `initialize_entry_and_resolve_parent`: Clears the long at offset 4 of a1, then calls through a5 with d0 set to 20 and a4 adjusted by -132 to retrieve a value stored into offset 8 of a1.
- `store_byte_into_indexed_buffer`: Reads a global value at offset negative three hundred eight from a4, shifts it left by two, adds the long at offset zero of a1 to form an index, then reads a byte from offset negative one hundred nine from a4 and stores it into the buffer in a0 at that computed index.
- `frag_move_moveq_lea_jsr_bra_6`: Short code fragment that copies the memory at an offset from a4 to d2, then copies the memory at an offset from a1 to d1, then loads 24 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to another point in the code.

### Oswald (1988)(Starvision).adf:usaload.bin

- `open_library_and_run_init_sequence`: Loads the exec base from the system variable at absolute address 4, opens dos.library by calling OldOpenLibrary through the exec library with a name string from a PC-relative address, and stores the returned handle into a global variable.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC and strobing COPJMP1 so it starts at once, then returns.
- `start_copper_list_2`: Points the copper at a new copper list by writing its address to COP1LC and strobing COPJMP1 so it starts at once, then returns.
- `frag_movea_move_moveq_jsr_lea_addi_rts`: Short code fragment that copies a fixed memory address to a6, then copies 57200 to d0, then loads 2 into d1, then calls another routine, then loads the address of a location in the code into a2, then copies d0 to the memory at a2 (advancing a2), then adds 28600 to d0, then copies d0 to the memory at a2, then returns.
- `frag_move_nop_subq_bne_rts`: Short code fragment that copies an address to d0, then pauses for one no-operation step (4 times in a row), then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `load_centaur_logo_file`: Opens the file named in a string table using a global graphics library pointer with access mode 1005, reads its entire contents into a buffer pointed to by a global variable at size 40064 bytes, then closes the file and returns.
- `load_and_close_loadscr_file`: Opens the file named loadscr.bin in mode 1005 (read) using a global library base pointer, reads its contents into a buffer at the address stored in a global variable with a size of 40064 bytes, then closes the file and returns.
- `frag_move_nop_dbra_rts`: Short code fragment that copies 384 to a fixed memory address, then copies 200 to d0, then pauses for one no-operation step, then loops back while counting down d0, then copies 256 to a fixed memory address, then returns.
- `initialize_copper_display_registers`: Sets DMACON to enable DMA channels, calls a subroutine, then writes BPLCON0 to thirty-three thousand twenty-eight, clears BPLCON1, BPL1MOD, and BPL2MOD to zero.
- `frag_movem_move_movea_moveq_addq_dbra_r`: Short code fragment that saves registers on the stack, then copies 32 to a fixed memory address, then copies an address to a0, then loads 7 into d0, then copies 0 to the memory at a0, then adds 8 to a0, then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `frag_movea_moveq_move_dbra_rts`: Short code fragment that copies a location in the code to a0, then copies an address to a1, then loads 31 into d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `fill_bitplane_pointers_and_copy_data`: Loops four times writing a running address into a table of bitplane pointer entries at eight-byte intervals, incrementing the address by eight thousand each iteration.
- `alloc_load_view_and_copy`: Allocates 2 units of memory tagged with a custom identifier, then opens a library and calls its function at offset negative 30 to load a view of 1005 bytes from a filename table into a buffer.

### info.library

- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (illegal) and then falls through into the code that follows, with no return of its own.
- `store_library_state`: Stores the a6 register and the d0 register into two global variables, writes the a0 pointer into the field at offset 34 of the structure pointed to by d0, and then stores the a0 pointer into a third global variable and returns.
- `frag_move_jsr_addq_rts`: Short code fragment that copies a6 to the stack, then calls another routine, then adds 4 to a7, then returns.
- `frag_move_jsr_addq_rts_2`: Short code fragment that copies a6 to the stack, then calls another routine, then adds 4 to a7, then returns.
- `frag_move_jsr_addq`: Short code fragment that copies a6 to the stack, then calls another routine, then adds 4 to a7.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_jsr_addq_rts_3`: Short code fragment that copies a1 to the stack, then copies a6 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `clear_flag_and_increment_counter`: Clears bit 3 of the byte at offset 14 of the structure whose pointer is passed on the stack, adds 1 to the 16-bit word at offset 32 of that structure, and returns the pointer in d0.
- `frag_movem_movea_jsr_tst_bls_ori_moveq`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to a2, then calls another routine, then tests the memory at an offset from a2, then branches if the comparison was lower or same (unsigned), then merges 8 into the memory at an offset from a2, then calls another routine, then loads 0 into d0, then jumps to another point in the code.
- `info_library_span_rect_call`: Saves d2 and a2, calls a library routine with a2, then pushes a2 minus its word at offset 16 and that word plus the word at offset 18, calls two more library routines, restores d2/a2 and returns the saved global in d0.
- `frag_movea_subq_bne_btst_beq_move_jsr_a`: Short code fragment that copies the memory at an offset from a7 to a0, then subtracts 1 from the memory at an offset from a0, then branches if the last result was not zero, then tests bit 3 of the memory at an offset from a0, then branches if the last result was zero, then copies a0 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `info_lib_release_queued_resources`: Saves d2 and a2, then conditionally calls cleanup routines for the argument pointers and for global pointers at offsets 124, 80, 72, 76 and 84, freeing each non-null resource before returning.
- `allocate_and_initialize_info_data`: Allocates a fixed address bytes of memory with type 960 via a memory allocation call, then initializes numerous pointer fields in a global table by computing offsets from the allocated base address.
- `initialize_info_library_struct`: Initializes a structure or table by calculating and storing several offsets or pointers derived from a base address.
- `allocate_graphics_resources_sequentially`: Calls a library function through a stub to open a graphics resource, storing the result at offset 84 of a global structure.
- `frag_clr_pea_jsr_move_addq_bne_bra`: Short code fragment that clears the stack, then pushes the address of a fixed memory address onto the stack, then calls the routine whose address is in a2, then copies d0 to a fixed memory address, then adds 8 to a7, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_clr_pea_jsr_move_addq_bne_bra_2`: Short code fragment that clears the stack, then pushes the address of a fixed memory address onto the stack, then calls the routine whose address is in a2, then copies d0 to a fixed memory address, then adds 8 to a7, then branches if the last result was not zero, then clears the stack (2 times in a row), then pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `open_graphics_resource_and_allocate`: Calls a function through the vector at offset 42 of a global structure and stores the result at offset 76 of that same structure; if the result is zero, it calls another function with arguments 0, 0, and 5, then returns zero in d0.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `frag_move_movea_tst_bne_bra`: Short code fragment that copies a2 to the stack, then copies 88 to a1, then tests the memory at a1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_movea_cmpi_bne_bra`: Short code fragment that copies the memory at a1 to a0, then compares the memory at an offset from a0 with 7, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_movea_tst_beq_move_bra`: Short code fragment that copies the memory at a1 to a0, then copies the memory at an offset from a0 to a2, then tests the memory at an offset from a0, then branches if the last result was zero, then copies the memory at a1 to a0, then copies the memory at an offset from a0 to d0, then jumps to another point in the code.
- `frag_movea_cmpi_bne_move_bra`: Short code fragment that copies the memory at a1 to a0, then compares the memory at an offset from a0 with 1, then branches if the last result was not zero, then copies the memory at a1 to a0, then copies the memory at an offset from a0 to a0, then copies the memory at an offset from a0 to d0, then jumps to another point in the code.
- `frag_move_beq_movea_bra`: Short code fragment that copies a2 to d0, then branches if the last result was zero, then copies the memory at an offset from a2 to a0, then jumps to another point in the code.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `query_disk_info_and_store_result`: Calls a routine to obtain a value, allocates memory via a library stub, stores the value at offset 152 of the allocated block, then checks byte 61 of a global structure; if that byte equals 1 it pushes an address from a global variable, otherwise it uses a pointer stored at offset 64 of the same structure.
- `info_library_query_disk_info`: Library code that copies a field into a local buffer, calls two library routines with that buffer, clears a global word and returns a value from offset 442 when the flag matches.
- `allocate_and_copy_font_data`: Allocates a buffer of 65536 bytes via a library call and stores the pointer at offset 96 of a global structure.
- `frag_move_pea_jsr_lea_bne_bra`: Short code fragment that copies 65536 to the stack, then pushes the address of a fixed memory address onto the stack, then copies d3 to the stack, then calls another routine, then copies d0 to the memory at a4, then loads the address of the memory at an offset from a7 into a7, then branches if the last result was not zero, then jumps to another point in the code.
- `copy_string_into_allocated_buffer`: Loads a global pointer into a1, dereferences it into a0, then checks byte at offset 61 for value 1.
- `frag_tst_beq_move_jsr_addq_bne_bra`: Short code fragment that tests d2, then branches if the last result was zero, then copies the memory at a4 to the stack, then copies d2 to the stack, then calls another routine, then copies d0 to d0, then adds 8 to a7, then branches if the last result was not zero, then jumps to another point in the code.
- `copy_strings_and_allocate_buffer`: Copies a string from one structure to another using a copy routine, counts bytes in a source string and stores the count plus one at offset 100 of the destination, clamps that value to 256 if it exceeds 255, then allocates a buffer of 65536 bytes via another routine and stores the result at offset 96; returns zero if allocation fails.
- `copy_library_strings_and_data`: This library routine copies a string using a library function and then copies certain dwords or even dwords from one structure to another.
- `initialize_library_open_routine`: Sets up a stack frame, saves registers d2 and a2 through a4, clears five global fields at offsets 292, 84, 72, 76, and 80, stores the second argument into offset 88 of a global structure, calls an initialization routine, and branches to either an error handler or a success path based on the return value.
- `allocate_buffer_and_dispatch_entry`: Pushes the constant value 65538 and a pointer to a field at offset minus 4 from a6 onto the stack, then calls a library function via a stub.
- `frag_pea_jsr_tst_addq_bne_move_bra`: Short code fragment that pushes the address of the memory at an offset from a6 onto the stack, then calls another routine, then tests d0, then adds 4 to a7, then branches if the last result was not zero, then copies a3 to the stack, then pushes the address of the memory at an offset from a6 onto the stack, then pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `frag_jsr_movea_move_bne_bra`: Short code fragment that calls another routine, then copies d0 to a3, then copies a3 to d2, then branches if the last result was not zero, then jumps to another point in the code.
- `allocate_buffer_and_store_result`: Pushes the constant 68 onto the stack and calls a library function via a stub, then stores the returned value into the memory location pointed to by a4.
- `process_info_entry_with_callback`: Calls a helper routine passing the value at offset 50 of the structure in a3 and the data pointed to by a4, then checks the result; if nonzero it calls two more subroutines before testing a global flag.
- `frag_jsr_move_beq_pea_tst_addq_bne_bra`: Short code fragment that calls another routine, then copies d0 to d2, then branches if the last result was zero, then copies d2 to the stack, then pushes the address of the memory at an offset from a6 onto the stack, then calls another routine, then tests d0, then adds 8 to a7, then branches if the last result was not zero, then jumps to another point in the code.
- `close_info_library_and_release_resources`: Checks a global flag and d2, then calls several library routines to release resources, finally calling through a2 and restoring d2 and a2-a4 before returning.
- `call_library_vector_132`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `call_library_vector_138`: Library stub: loads a library base from a global variable and calls the library function at offset minus 138 of that base, returning its result to the caller.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_234`: Library stub: loads a library base from a global variable and calls the library function at offset minus 234 of that base, returning its result to the caller.
- `call_library_vector_246`: Library stub: loads a library base from a global variable and calls the library function at offset minus 246 of that base, returning its result to the caller.
- `call_library_vector_252`: Library stub: loads a library base from a global variable and calls the library function at offset minus 252 of that base, returning its result to the caller.
- `call_library_vector_294`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_318`: Library stub: loads a library base from a global variable and calls the library function at offset minus 318 of that base, returning its result to the caller.
- `call_library_vector_372`: Library stub: loads a library base from a global variable and calls the library function at offset minus 372 of that base, returning its result to the caller.
- `call_library_vector_378`: Library stub: loads a library base from a global variable and calls the library function at offset minus 378 of that base, returning its result to the caller.
- `call_library_vector_414`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_552`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_42`: Library stub: loads a library base from a global variable and calls the library function at offset minus 42 of that base, returning its result to the caller.
- `call_library_vector_72`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.
- `call_library_vector_96`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_library_vector_204`: Library stub: loads a library base from a global variable and calls the library function at offset minus 204 of that base, returning its result to the caller.
- `call_library_vector_222`: Library stub: loads a library base from a global variable and calls the library function at offset minus 222 of that base, returning its result to the caller.
- `call_library_vector_228`: Library stub: loads a library base from a global variable and calls the library function at offset minus 228 of that base, returning its result to the caller.
- `call_library_vector_270`: Library stub: loads a library base from a global variable and calls the library function at offset minus 270 of that base, returning its result to the caller.
- `call_library_vector_276`: Library stub: loads a library base from a global variable and calls the library function at offset minus 276 of that base, returning its result to the caller.
- `call_library_vector_354`: Library stub: loads a library base from a global variable and calls the library function at offset minus 354 of that base, returning its result to the caller.
- `call_library_vector_366`: Library stub: loads a library base from a global variable and calls the library function at offset minus 366 of that base, returning its result to the caller.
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
- `allocate_and_initialize_port_structure`: Builds a structure on the stack with fixed constants including width 604, height 190, depth 8, and a pointer from a global variable, then calls a creation routine with it; if successful, calls another routine passing the result, a value of negative one, and a global address, then returns the handle in d0.
- `dispatch_info_node_command`: Reads a 16-bit command word at offset 38 of the structure pointed to by offset 28 of its first argument, then dispatches through a jump table for values 0 through 17.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `toggle_bitmask_and_notify_routine`: Reads a word at offset 38 of the structure pointed to by a2, maps it through a jump table for values 6 through 9 and 17 through 19 to produce a bitmask, exclusive-ORs that mask with a longword at offset 112 of a global structure, stores the result back, then calls another routine with a pointer from offset 44 of the first argument.
- `frag_ori_moveq_bra`: Short code fragment that merges 32 into the memory at a4 (advancing a4), then merges 40 into the memory just below a4 (moving a4 down), then merges 56 into a fixed memory address (2 times in a row), then merges 44 into a fixed memory address, then merges 8 into an indexed entry from a4, then loads 4 into d0, then jumps to another point in the code.
- `frag_moveq_bra`: Short code fragment that loads 2 into d0, then jumps to another point in the code.
- `frag_moveq_bra_2`: Short code fragment that loads 1 into d0, then jumps to another point in the code.
- `frag_moveq_bra_3`: Short code fragment that loads 16 into d0, then jumps to another point in the code.
- `frag_moveq_bra_4`: Short code fragment that loads 32 into d0, then jumps to another point in the code.
- `xor_store_and_call_template`: Library code that exclusive-ORs d0 with d1, stores the result at offset 112 of a global structure, and calls another routine with a longword read from offset 44 of the structure in a1, then returns.
- `validate_info_file_entry`: Validates an entry in an info file by checking its type field at offset 61 of a global record structure, copying fields from a parameter structure into the record for types 3 and 4, allocating memory via library calls when needed, and comparing filename strings against expected values using format strings containing '%s%s' and '.info'. Returns false if any validation step fails or if the type is unrecognized.
- `frag_movea_cmpi_bne_pea_bra`: Short code fragment that copies the memory at a3 to a0, then compares the memory at an offset from a0 with 1, then branches if the last result was not zero, then pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `build_filename_and_validate_info_file`: Copies a filename field from offset 64 of a structure into a stack buffer, appends an extension string, then performs several checks: if byte 61 is not 1 it calls routines to compare the name against global values and a pointer at offset 112 of another structure, returning zero in d2 if any check fails.
- `invoke_dispatch_with_negative_one`: Saves registers d2-d3 and a2, retrieves a parameter from the stack into d2, loads a dispatch pointer into a2, then pushes negative one, a value from a global variable, and d2 onto the stack before calling through that pointer.
- `frag_moveq_move_jsr_cmp_lea_bne_bra`: Short code fragment that loads 255 into d3, then copies d3 to the stack, then copies a fixed memory address to the stack, then copies d2 to the stack, then calls the routine whose address is in a2, then loads 255 into d1, then compares d1 with d0, then loads the address of the memory at an offset from a7 into a7, then branches if the last result was not zero, then jumps to another point in the code.
- `invoke_vector_with_negative_one`: Pushes negative one in d3, a value from a global variable at offset 316, and d2 onto the stack, then calls through the function pointer in a2.
- `call_vector_and_check_negative_result`: Pushes negative one and a value from address 320 onto the stack along with d2, calls through the pointer in a2, then compares the result to negative one; if they differ it branches forward, otherwise it sets d0 to zero.
- `call_114_vector_return_one`: Pushes d2, calls the routine whose vector is at address 276, sets d0 to one, discards the pushed d2, restores d2, d3 and a2 and returns.
- `draw_info_library_icon_shapes`: Pushes many coordinate and colour arguments and calls the drawing helper repeatedly to render the library's icon shapes, then restores a2-a3 and returns.
- `draw_vertical_bar_segments`: Calls the drawing helper seven times with coordinate pairs to render vertical bar segments in the library icon, then restores d2/a2 and returns.
- `initialize_display_palette_entries`: Loads a pointer from the input parameter into d2, then calls another routine eight times passing that pointer with varying sets of integer constants for color coordinates and values, pushing an extra zero longword on the stack for the last three calls.
- `register_info_table_entries`: Loads a pointer from the input structure into d2, then calls another routine ten times passing that pointer with a fixed set of integer constants that vary each time, zeroing the stack for some of the calls, and returns.
- `set_info_table_entries`: Loads a pointer from the input structure into d2, then calls another routine ten times passing that pointer with a fixed set of six integer constants that vary each time, zeroing the stack for some of the calls, and returns.
- `frag_movem_movea_move_cmpi_beq_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to a2, then copies the memory at an offset from a7 to d2, then copies 100 to a3, then copies a fixed memory address to a0, then compares the memory at an offset from a0 with 4, then branches if the last result was zero, then copies 131 to d1, then jumps to another point in the code.
- `initialize_and_register_node_entry`: Loads a constant 154 into d1, reads a pointer from offset 234 of the structure pointed to by a3, and compares it advanced by 4 against its own first element.
- `execute_multiple_library_calls`: Library code that calls a library function or routine multiple times using a pointer from a structure.
- `allocate_and_initialize_entry_block`: Saves registers d2-d3 and a2-a4, retrieves an argument from offset 24 on the stack, loads a global structure pointer into a2, then calls another routine to allocate 65536 bytes with tag value 14 and stores the returned pointer at offset 234 of that structure.
- `initialize_linked_list_entries`: Advances a pointer at offset 234 of the structure pointed to by a3 by 4, stores the incremented pointer into offset 0 and the original into offset 8 of the entry.
- `frag_move_pea_jsr_movea_lea_bne_bra`: Short code fragment that copies 65536 to the stack, then pushes the address of a fixed memory address onto the stack, then copies d2 to the stack, then calls another routine, then copies d0 to a2, then copies a2 to d3, then loads the address of the memory at an offset from a7 into a7, then branches if the last result was not zero, then jumps to another point in the code.
- `allocate_and_link_entries_loop`: Loops by allocating memory of 65536 bytes via a library call, stores the result at offset 10 of a2, calls a copy routine with that pointer and an entry from a4 table, then calls another routine with a value from offset 234 of a structure.
- `update_structure_from_global`: Saves a2-a3, loads a2 from the stack and reads a global pointer.
- `update_pointer_from_structure`: Library code that calls a routine with a pointer from a structure, then updates that structure member with a value from another pointer.
- `dispatch_node_callbacks`: Reads a global pointer to a structure and compares the value at offset 8 of a sub-structure (reached via offset 234) against a value stored at offset 238; if they match, or if the address at offset 4 of that sub-structure equals the first word it points to, it calls another routine then invokes two callbacks with fields from offsets 46 and 62 of the argument structure.
- `update_pointer_dereference`: Library code that calls a routine and then replaces a structure member with a value retrieved by dereferencing a pointer.
- `insert_info_node_after_current`: Marks the info list busy, allocates two nodes with the given sizes, links them after the current node, updates the current pointer and notifies the caller.
- `process_node_with_callbacks`: Sets a flag at offset 242 of the library base to 1, then compares the pointer at offset 234 plus 4 against the value stored there.
- `advance_linked_list_node`: Reads a global pointer, dereferences offset 238 to obtain a node, loads its first word into d2, and calls another routine with that node.
- `execute_sequential_callbacks`: Calls one routine, then calls two more routines with fields read from the structure at offsets 46 and 62.
- `frag_movem_move_movea_tst_bne_bra`: Short code fragment that saves registers on the stack, then copies 100 to d3, then copies 88 to a4, then copies d3 to a1, then copies the memory at a1 to a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then jumps to another point in the code.
- `clear_field_at_offset_92`: Loads a pointer from the structure in d3, dereferences it twice (through offset 234) to reach a sub-structure, then compares the value at offset 4 of that sub-structure with itself.
- `copy_string_and_count_list_entries`: Pushes a value from offset 272 onto the stack, loads a pointer from the structure pointed to by d3, reads a field at offset 238 of that structure into a0, pushes a value from offset 10 of a0, calls a routine through address 22, sets d4 to 1, reloads the structure pointer, reads a linked list head from offset 234, loads the first node into a3, restores the stack, and branches forward.
- `count_linked_list_entries_and_allocate`: Increments a counter in d4 while walking forward through a linked list via a3 until it reaches a null terminator, then shifts the count left by 2 bits.
- `copy_strings_into_linked_list_entries_2`: Saves d4, loads a structure pointer from a4 into a2, pushes the value at offset 92 of that structure and a pointer to offset 140 of the same structure onto the stack, then calls a helper routine.
- `allocate_and_store_entry_pointers`: Loops over a linked list of nodes, calling a helper routine with a pointer from offset 10 of each node and defaulting to 4 if it returns zero, then allocates memory of 65536 bytes by that size via another helper routine and stores the returned pointer into a table at offset 92 of a structure pointed to by a4.
- `copy_strings_into_linked_list_entries`: Iterates over a linked list starting from a global node, copying a string from offset 140 of a structure into a buffer indexed by a counter in d4, then copies another string from offset 10 of the current node.
- `call_library_vector_84`: Library stub: loads a library base from a global variable and calls the library function at offset minus 84 of that base, returning its result to the caller.
- `call_library_vector_90`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_102`: Library stub: loads a library base from a global variable and calls the library function at offset minus 102 of that base, returning its result to the caller.
- `call_library_vector_114`: Library stub: loads a library base from a global variable and calls the library function at offset minus 114 of that base, returning its result to the caller.
- `call_library_vector_180`: Library stub: loads a library base from a global variable and calls the library function at offset minus 180 of that base, returning its result to the caller.
- `call_library_vector_186`: Library stub: loads a library base from a global variable and calls the library function at offset minus 186 of that base, returning its result to the caller.
- `dispatch_info_layout_by_type`: Reads a one-byte type field at offset 61 of a global structure, validates it as between 1 and 6, and uses a jump table to branch to one of six layout cases.
- `register_info_table_entries_2`: Calls a function pointer in a3 ten times with fixed integer constants and string addresses to register info table entries, then calls a4 four more times reading fields at offsets 8, 12, 16, and 20 from a structure pointed to by d2.
- `frag_movea_bra`: Short code fragment that copies 96 to a0, then jumps to another point in the code.
- `frag_movea_bra_2`: Short code fragment that copies 106 to a0, then jumps to another point in the code.
- `frag_movea_bra_3`: Short code fragment that copies 118 to a0, then jumps to another point in the code.
- `frag_movea_move_pea_bra`: Short code fragment that copies 130 to a0, then copies a0 to the stack, then pushes the address of a fixed memory address onto the stack (2 times in a row), then jumps to another point in the code.
- `register_comment_tool_entries`: Calls a function pointer in a3 four times with fixed string addresses and integer constants to register tool entries related to comments and drawers.
- `register_tool_type_entries`: Pushes seven sets of four arguments (string addresses from a data table, coordinate constants, and flag values) onto the stack and calls through the function pointer in a3 for each set.
- `register_extended_tool_entries`: Pushes eight sets of four arguments (string addresses from a data table, coordinate constants, and flag values) onto the stack and calls through the function pointer in a3 for each set.
- `register_comment_tool_entries_2`: Pushes two sets of four arguments (string addresses from a data table, coordinate constants, and flag values) onto the stack and calls through the function pointer in a3 for each.
- `frag_pea_move_jsr_lea_movem_rts`: Short code fragment that pushes the address of a fixed memory address onto the stack, then copies a2 to the stack, then calls the routine whose address is in a3, then loads the address of the memory at an offset from a7 into a7, then restores saved registers from the stack, then returns.
- `allocate_info_resources`: Allocates four resource objects by calling a function pointer with type codes 44, 36, and two instances of a value loaded from offset 100 of a structure pointed to by a global variable, all with flag a fixed address, storing the results into consecutive global variables.
- `allocate_and_validate_resources`: Calls through the function pointer in a3 four times with constant type codes (44, 36, 116) and d3 as arguments, storing each result into global variables at offsets 248, 252, 256, and into the pointer in a4.
- `frag_movea_moveq_move_cmpi_blt_bgt_add`: Short code fragment that copies a fixed memory address to a0, then loads 0 into d0, then copies the memory at an offset from a0 to d0, then compares d0 with 1, then branches if the comparison was less, then compares d0 with 5, then branches if the comparison was greater, then adds d0 to d0, then copies a location in the code to d0, then jumps to another point in the code.
- `frag_movem_unlk_rts`: Short code fragment that copies several registers to or from memory, then removes the stack frame held in a6, then returns.
- `frag_movem_move_movea_tst_bne_clr_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to d2, then copies a fixed memory address to a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies a fixed memory address to a0, then clears the memory at a0, then jumps to another point in the code.
- `query_and_check_result`: Loads a pointer from a global variable at offset 104 into a structure, pushes it along with a string address and another global value onto the stack, and calls a routine.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `dispatch_event_to_multiple_targets`: Saves registers d2-d3 and a2, retrieves an argument from offset 16 on the stack into d2, then checks byte at offset 61 of a global structure; if not equal to four it writes word values 118, 125, 119, and 119 into offsets 6 of four separate global structures.
- `dispatch_with_negative_one`: Pushes negative one, a longword from offset 158 of a global variable, and the value in d2 onto the stack, then calls through the function pointer in a2.
- `invoke_dispatch_with_global_arg`: Pushes negative one in d3, a value from a global variable at offset 340, and d2 onto the stack, then calls through the function pointer in a2.
- `push_args_call_dispatch`: Pushes negative one in d3, a longword from a global variable at offset 158, and d2 onto the stack, then calls through the function pointer in a2.
- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `iterate_and_process_child_nodes`: Saves registers d2-d4 and a2, reads a structure pointer from offset 86 of the object in a2, and extracts a byte at offset 15 to compute a bitmask via left shift.
- `function_epilogue_6`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `dispatch_on_type_field`: Saves registers d2-d3 and a2, loads a structure pointer from offset 16 on the stack and an argument from offset 20.
- `frag_move_jsr_addq_bra`: Short code fragment that copies d2 to the stack, then copies a2 to the stack, then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `frag_move_jsr_moveq_bra`: Short code fragment that copies a2 to the stack, then calls another routine, then loads 0 into d0, then jumps to another point in the code.
- `call_b8_then_d4_return_one`: Pushes d3, calls the routine at offset b8, discards the argument, pushes a2, calls the routine at offset d4, sets d0 to one, restores d2-d3/a2 and returns.
- `execute_multiple_callbacks`: Library code that calls another routine or a global function pointer multiple times based on a condition checked against a global variable, then calls another routine with a specific pointer and constant, and finally calls another routine with a certain pointer and a constant.
- `format_attribute_flag_strings`: Reads a longword from offset 112 of a global structure, masks it with 31, XORs with 240 to produce a bitmask in d3.
- `format_string_with_prefix`: Links a stack frame of 65504 bytes, saves registers d2-d6, and reads parameters from the frame.
- `format_string_arguments`: prepares a pointer-based argument list or a temporary buffer for a string-formatting routine that uses a pattern or template string and multiple string arguments.
- `frag_move_moveq_movea_bra`: Short code fragment that copies the memory at an offset from a7 to d0, then loads 0 into d1, then copies d1 to a1, then jumps to another point in the code.
- `advance_pointer_to_null_byte`: Increments a1 until the byte at the address formed by a1 plus d0 is zero, then returns the final value of a1 in d0.
- `copy_cstring_to_buffer`: Copies bytes from the source pointer at offset 8 on the stack to the destination pointer at offset 4, advancing both, until a zero byte has been copied.
- `frag_movea_move_moveq_bra`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to d0, then loads 0 into d1, then jumps to another point in the code.
- `copy_byte_block`: Copies bytes one at a time from the pointer in a0 to the pointer in a1, advancing both and incrementing d1, and repeats while d1 is below d0, then returns.
- `frag_movea_bra_4`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to a1, then jumps to another point in the code.
- `compare_strings`: Library code that compares two null-terminated strings and returns true if they are equal.
- `count_string_bytes`: Reads the string pointer from the stack at offset 4 and counts bytes from its start until a zero byte is found, returning the count, which includes the terminator, in d0.
- `execute_library_operations`: Library code that calls several other library functions, including a routine that initializes a structure array and routines that use conditional logic or call library vectors.
- `call_string_formatter`: Library code that calls another routine using a pointer to a global variable and a local buffer.
- `copy_bytes_with_terminator_2`: Saves registers d2 and a2-a3, loads a destination pointer from offset 16 on the stack and an offset from offset 20.
- `copy_bytes_with_terminator`: Copies bytes from the source pointed to by a2 (offset by a3) to the destination pointed to by a0 (offset by d0), looping while the source pointer is at or below the limit in d1.
- `initialize_and_register_node`: Saves registers d2-d3 and a2-a3, reads multiple parameters from the stack, and populates two structures: one pointed to by a0 with fields at offsets 0, 4, 8, 10, and 12, and another pointed to by a2 with numerous word and longword fields including defaults of 10, 1, and 4.
- `call_library_function_fixed`: Pushes a zero longword and the library base in a3, then pushes a pointer loaded from a global structure at offset 62 and calls the library vector at offset minus 168.
- `execute_library_calls`: Library code that calls a library function or another routine multiple times using a pointer retrieved from a structure member.
- `frag_movem_movea_lea_jsr_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to a3, then copies the memory at an offset from a7 to a0, then loads the address of the memory at an offset from a7 into a1, then loads the address of a location in the code into a2, then copies a fixed memory address to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `tiny_move_rts`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `call_library_vector_36`: Library stub: loads a library base from a global variable and calls the library function at offset minus 36 of that base, returning its result to the caller.
- `call_library_vector_72_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.

### Oswald (1988)(Starvision).adf:usaberry17.bin

- `initialize_system_and_hardware`: Opens dos.library, saves the original stack pointer, switches to a new stack, then calls a series of subroutines to allocate memory, initialize sprite tables, configure audio channels, and set up DMA.
- `frag_move_lea_btst_beq_movea_rts`: Short code fragment that copies a0 to the stack, then loads the address of a location in the code into a0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was zero, then copies the top of the stack to a0, then returns.
- `frag_move_nop_subq_bne_rts_2`: Short code fragment that copies an address to d0, then pauses for one no-operation step (2 times in a row), then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `retry_with_alternate_buffer_count`: Clears a word counter at a global location, loads a retry count of 106 into d7 (or 32768 if bit 0 of a flag byte is set), then loops calling a hardware-check routine.
- `frag_bsr_btst_bne_rts`: Short code fragment that calls another routine, then tests bit 4 of d0, then branches if the last result was not zero, then returns.
- `frag_bsr_move_bne_rts`: Short code fragment that calls another routine, then copies a location in the code to d0, then branches if the last result was not zero, then returns.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies 20992 to a fixed memory address, then copies 0 to a fixed memory address, then returns.
- `reinitialize_coprocessor_dma_first`: Calls another routine, then reads DMACONR and tests bit 7; if clear it writes a global address to COP1LCH, computes an end address by adding a second global value minus 4 and writes it to COP2LCH, reads COPJMP2 to trigger the coprocessor jump, and writes 32896 to DMACON to enable DMA. If bit 7 is set it only writes the first global address to COP1LCH before returning.
- `reinitialize_coprocessor_dma_second`: Calls another routine, then reads DMACONR and tests bit 7; if clear it writes a different global address to COP1LCH, computes an end address by adding its own associated length global minus 4 and writes it to COP2LCH, reads COPJMP2 to trigger the coprocessor jump, and writes 32896 to DMACON to enable DMA. If bit 7 is set it only writes the first global address to COP1LCH before returning.
- `frag_movem_move_movea_moveq_addq_dbra_r_2`: Short code fragment that saves registers on the stack, then copies 32 to a fixed memory address, then copies an address to a0, then loads 7 into d0, then copies 0 to the memory at a0, then adds 8 to a0, then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `load_credits_screen_and_fill_palette`: Tests a flag byte and exits if already set; otherwise saves the current task's interrupt mask, sets a new one, calls graphics library LoadRGB4 with a palette from a global pointer (32 entries starting at index 384), then calls another routine.
- `initialize_sprite_coordinate_tables`: Populates multiple global arrays with 32-bit coordinates derived from a base pointer, using fixed increments of 40 for several loops and an increment of 384 for a loop iterating 32 times.
- `copy_buffer_and_init_pointers`: Stores the sum of a global pointer and 1416 into another global, then copies 1416 bytes from one global buffer to a second global buffer using a byte loop.
- `allocate_load_and_read_intuition`: Allocates two memory blocks via exec.AllocMem (sizes an address and 28230 bytes), stores their pointers and derived sub-pointers into globals, then loads three data files from disk through the graphics library using load-file calls.
- `allocate_and_load_cold_data`: Allocates 4472 bytes of chip memory via exec.AllocMem, stores the returned pointer in a global, then computes a second pointer at offset 3056 from the first and stores it in another global.
- `frag_movea_move_clr_dbra_lea_rts`: Short code fragment that copies a location in the code to a0, then copies a location in the code to a1, then copies 7149 to d0, then clears the memory at a0 (advancing a0), then clears the memory at a1 (advancing a1), then loops back while counting down d0, then loads the address of a location in the code into a0, then copies 1 to the memory at a0, then returns.
- `clear_counters_and_enable_dma`: Clears two longs at a global table address, clears two separate 16-bit globals, then writes 1088 to the DMACON register followed by 32832 to the same register to configure and enable DMA channels.
- `initialize_sprite_pointer_tables`: Loops 8 times, each iteration clearing a long in one global table and another long in a second table, while storing the value of a global pointer into three other tables including the hardware sprite position registers starting at address a fixed address.
- `initialize_sprite_data_block`: Initializes a structure at a global address by writing zero, 25, and 96 to its first fields, then computes a pointer from a table indexed by the first word and stores it at offset 22.
- `clear_word_entries_and_set_pointer`: Loops 4 times clearing a 16-bit word at successive addresses spaced 36 bytes apart in a global table.
- `frag_lea_moveq_clr_adda_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 3 into d0, then clears the memory at a0, then adds 12 to a0, then loops back while counting down d0, then returns.
- `init_audio_channels_and_dma`: Sets all four audio channel volumes to 64, writes 255 to ADKCON and 1920 to INTREQ, then loops 3 times configuring each audio channel by storing a global pointer into the length register, setting period to 180, and length to 1.
- `frag_move_lea_rts`: Short code fragment that copies 20369 to a fixed memory address, then loads the address of a location in the code into a1, then copies a1 to a fixed memory address, then copies 32864 to a fixed memory address, then returns.
- `relink_sprite_pointers_and_dma`: Checks a global flag; if nonzero, loops 8 times relinking sprite pointer entries by reading the previous pointer from one table, writing a global pointer into it, clearing the old entry, and storing the result into the hardware sprite position registers.
- `frag_lea_move_bclr_bsr_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a location in the code to the memory at a0, then loads the address of a location in the code into a0, then copies a location in the code to the memory at a0, then loads the address of a location in the code into a0, then clears bit 0 of the memory at an offset from a0, then calls another routine, then returns.
- `frag_move_btst_bne_rts`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then tests bit 14 of d0, then branches if the last result was not zero, then copies 32832 to a fixed memory address, then copies the top of the stack to d0, then returns.
- `set_cop1_and_increment_counter`: Computes a chip memory address by adding half of a global stride to a base pointer, conditionally subtracting it back if a direction flag is nonzero and substituting an alternate pointer.
- `frag_movem_movea_adda_move_lsr_clr_rts`: Short code fragment that saves registers on the stack, then copies a location in the code to a0, then adds a location in the code to a0, then copies a location in the code to d0, then shifts d0 right by 1, then clears the memory at an offset from a0, then clears an indexed entry from a0, then restores saved registers from the stack, then returns.
- `dispatch_entity_state_machine`: Dispatches on a state word at offset 4 of the entity structure in a0, running per-state logic that updates position from velocity tables, decrements frame counters, and transitions to new states by writing offsets 4, 6, 17, 18, 26, and 28.
- `update_animation_frame_counters`: Returns immediately if a global flag is nonzero.
- `copy_sprite_frame_data`: Copies 16 blocks of five longwords each from a source table indexed by a word at offset 52 of the structure in a0 (multiplied by 344) into a destination buffer, advancing the destination pointer by 200 bytes per block.
- `check_entity_active_flags`: Scans three entries of a global table at 36-byte stride, checking whether each entry's word at offset 0 is nonzero and its word at offset 26 equals 1 or 2; returns 1 in d1 if any match is found, otherwise returns 0.
- `match_entity_type_and_position`: Iterates over three global table entries comparing a word from the structure in a0 against offset 2 of each entry; on a match with state 0 and equal longword at offset 22, it sets fields at offsets 4 and 28 of the structure, updates the table entry's state to 4, and calls another routine; on a match with state 1 or 2 and an adjacent longword value, it sets offset 4 to 16.
- `check_and_reset_audio_channel`: Reads a word at offset 10 of the structure in a0, adds 60, and compares against 250.
- `check_entity_range_overlap`: Loops over three global table entries of 12-byte stride, comparing a word from the structure in a0 against offset 2 and checking whether the entry's value at offset 6 falls within a range derived from offsets 10 and 32 of the structure; on match it sets fields at offsets 4 and 28 of the structure, clears the table entry, and calls another routine.
- `select_nearest_sprite_candidate`: Saves registers d0-d7 and a1-a6, writes value 31 to offset 6 of the structure in a0, then calls a helper three times storing pairs of word results and pointer values into a local buffer at eight-byte intervals.
- `compute_tile_column_offset`: Reads two indices from the structure in a0 to look up values from a word table, computes a difference involving multiplications by 11 with right-shift of 2, adds constants 60 and 11, subtracts another table value, then divides the signed result by 62 to produce a column index in d0 and adjusts a pointer accordingly.
- `process_sprite_batch_and_find_nearest`: Reads a byte from the pointer in a1; if zero it computes an absolute distance from d0 to thresholds ten or fifty-two, otherwise it looks up a six-byte range entry in a table indexed by the low nibble of that byte minus one and returns the negated difference from offset four when d0 falls within the stored range.
- `process_sprite_batch_with_cop_sync`: Saves all registers, writes a word from d6 into a computed table entry and copies a global value to COP1LCH. If a counter in d5 is nonzero it calls a setup routine; if d3 is nonzero it loops over items pointed to by a5, calling sprite-processing subroutines for each item, then calls an audio DMA service routine before restoring registers.
- `copy_first_data_block_array`: Copies 184 records of 14 bytes each (three longwords followed by one word) from a source area at offset 2e900 into a destination area at offset 2cec0, advancing the destination by 22 bytes and the source by 14 bytes per iteration.
- `copy_second_data_block_array`: Copies 184 records of 14 bytes each (three longwords followed by one word) from a source area at offset 2dee2 into the same destination area at offset 2cec0 used by another routine, advancing the destination by 22 bytes and the source by 14 bytes per iteration.
- `copy_first_sparse_record_array`: Copies 34 records from a source area at offset 2f4c2 into a destination at offset 2bede, transferring a longword to offset 0, a word to offset 4, a longword to offset 22, and a word to offset 26 of each record, with the destination advancing by 44 bytes and the source by 12 bytes per iteration.
- `copy_alternate_sparse_record_array`: Copies 34 records from a source area at offset 2f31e into the same destination at offset 2bede, transferring a longword to offset 0, a word to offset 4, a longword to offset 22, and a word to offset 26 of each record, with the destination advancing by 44 bytes and the source by 12 bytes per iteration.
- `update_sprite_state_machine`: Loops over four 36-byte sprite entries starting from a global table, dispatching on a state word at offset 26 to handle movement, scrolling via delta offsets from pointer tables, boundary checks against vertical thresholds of 234 and 278, and spawning new sprites with preset screen positions and descriptor data before advancing to the next entry.
- `increment_counters_on_condition`: Checks that a global flag is zero, then looks up a value from a table indexed by offset 2 of the structure in a0; if the value is not 4 and a second global variable's low bits are nonzero (bit 0 only when the value is 2), it increments the word at offset 10 of the structure and also increments the word at offset 32 if offset 26 equals 1 or 2.
- `check_free_slot_table`: Scans three consecutive 12-byte entries starting at a global table, checking whether each entry's first word is zero.
- `update_sprite_timers_and_spawn_entries`: Loops over four 12-byte entries starting at a global table, decrementing a countdown word at offset 10 of each active entry and toggling the state flag at offset 8 when it reaches zero (resetting to 30 or 100).
- `update_entry_offset_field`: When a global flag is zero, reads a 16-bit index from offset 2 of the structure in a0, looks up a value from a table indexed by that value doubled, and adds either 2, 1, or the lowest bit of another global to the word at offset 6 of the structure.
- `spawn_berry_sprites_from_table`: Loops twice, each iteration selecting a row of 62-byte sprite entries from a table via a global offset counter, then reads each entry's type nibble and calls helper routines to allocate sprite slots and emit one or two sprites at computed positions with hardcoded screen coordinates.
- `initialize_sprite_entry_from_position`: Clears bit 7 of a byte at address a2+d2.w, then scans up to four 36-byte entries in a global table for an inactive one (offset 0 is zero).
- `cycle_and_copy_table_word`: Increments a global counter and when it reaches 20 resets it to zero and reloads a pointer from a different table base.
- `initialize_free_table_entry`: Clears bit 5 of a byte at an address formed from a2 plus d2, then scans three 12-byte table entries for a zero word.
- `rotate_buffer_slot_index`: Reads a global index, uses it doubled to fetch a word from one table into another global and clears that source word to zero.
- `handle_blt_interrupt_request`: Reads the interrupt request register, masks bits 4 through 6 into the interrupt request clear register, and if bit 0 of a flag byte is clear and bit 6 is set and a global count is non-zero, programs the blitter registers from a data block (mask, paths, modulos, control, size), advances the pointer past that block, decrements the count, and optionally sets the flag byte's bit 0 if bit 5 of the interrupt word was set.
- `service_audio_dma_channels`: Reads the interrupt request register and loops over four audio DMA channels (indices 7 through 10).
- `allocate_sprite_slot_from_descriptor`: Validates that d6 is non-negative and below 227, then reads a descriptor record pointed to by a global table plus d7 to extract a type byte at offset 1 and a count word at offset 2.
- `allocate_sprite_entry`: Validates that d6 is non-negative and below 227, computes a clamped horizontal position from d5 and d7 with wrapping at boundaries 84 and 227, then selects a free slot from a four-entry round-robin table indexed by a global counter.
- `build_sprite_strip_entries`: Reads sprite metadata (count, width, height) from a global source pointer offset by d7, computes two 16-bit attribute words per sprite encoding pixel dimensions and flags derived from registers d5 and d6, then writes pairs of attribute words and source pointers into two output tables in a loop.
- `frag_movem_moveq_bra`: Short code fragment that saves registers on the stack, then loads 1 into d6, then jumps to another point in the code.
- `queue_audio_dma_channels`: Loops through up to eleven audio channel slots, checking each DMA audio interrupt bit in the interrupt request register and skipping slots already marked active.
- `frag_bsr_tst_bne_rts`: Short code fragment that calls another routine, then tests d0, then branches if the last result was not zero, then calls another routine, then returns.
- `frag_movem_lea_moveq_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then loads 7 into d2, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_moveq_bsr_rts_2`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then loads 6 into d2, then calls another routine, then restores saved registers from the stack, then returns.
- `read_joystick_direction_bits`: Reads CIAA_PRA and tests a bit selected by d2, setting bit 4 of the result if that bit is clear.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a fixed memory address to the memory at a0, then returns.
- `free_memory_and_shut_down`: Calls Permit then frees six memory blocks by calling FreeMem with addresses and sizes from global variables.
- `open_graphics_library_save_state`: Stores the current stack pointer plus four into a global variable, then calls OldOpenLibrary with the string "graphics.library".

### Oswald (1988)(Starvision).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
