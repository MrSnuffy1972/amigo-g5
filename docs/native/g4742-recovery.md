# Game 4742 (Street Fighter (1988)(GO!)[h Enema of the Sun]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04742). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 52 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 12 of 12 units identical (bytes and relocations), 7 raw-word lines |
| Functions named and described | pass, 372 of 372 named (0 author symbols), 372 of 372 described (134 by rule, 185 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 80 of 80 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 8016 of 8016 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 589369 |
| code | 29286 |
| data | 130639 |
| padding | 12050 |
| unused | 139776 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Type | 2 | 117 | 2 |
| endcli | 2 | 117 | 2 |
| Execute | 2 | 117 | 2 |
| loadwb | 11 | 261 | 15 |
| Port-Handler | 1 | 306 | 1 |
| disk-validator | 1 | 242 | 4 |
| Ram-Handler | 2 | 493 | 33 |
| icon.library | 16 | 1490 | 111 |
| Street Fighter (1988)(GO!)[h Enema of the Sun].adf:GAME | 1 | 4317 | 173 |
| Street Fighter (1988)(GO!)[h Enema of the Sun].adf:SlowMemLast | 8 | 219 | 10 |
| Street Fighter (1988)(GO!)[h Enema of the Sun].adf:NoFastMem | 9 | 319 | 18 |
| Street Fighter (1988)(GO!)[h Enema of the Sun].adf:bootblock | 1 | 18 | 1 |

## Cases handled

- Street Fighter (1988)(GO!)[h Enema of the Sun]/Street Fighter (1988)(GO!)[h Enema of the Sun].adf:g/joe.pc1: The Champ data cruncher (xfd)-packed, unpacked with ancient (18015 -> 833 bytes)
- Street Fighter (1988)(GO!)[h Enema of the Sun]/Street Fighter (1988)(GO!)[h Enema of the Sun].adf:g/overlay.pc1: looks code-like by opcode density but its bytes are proven data: UNITFIX: file g/overlay.pc1 (19800 bytes) proven by fmtread atari st degas elite compressed picture: fmtread fmtread-47 whole file proven: Atari ST DEGAS Elite compressed picture (.PC1): resolution word an address, 16 palette words of 12 bits, 200 lines x 4 planes of PackBits rows of exactly 40 bytes (1

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### endcli

- `find_max_and_prepare_buffer_2`: Walks a linked list of entries starting from a table at offset 356 of the structure in a2, tracking the maximum value found at a field indexed by each entry's count, then allocates a buffer via a dispatch call and writes that maximum followed by sequential words incrementing by two.
- `frag_move_bra_2`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Execute

- `find_max_and_prepare_buffer_3`: Walks a linked list of entries starting from a table at offset 356 of the structure in a2, tracking the maximum value found at an indexed field across all nodes.
- `frag_move_bra_3`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### loadwb

- `parse_tool_arguments_and_launch`: Saves the stack pointer, argument count, and argument string, then finds the current task via FindTask.
- `close_library_and_reply_message`: Switches to a saved stack frame, then closes the library handle stored in a global variable if it is non-null.
- `frag_lea_jsr_rts`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then calls another routine, then loads the address of the memory at an offset from a4 into a0, then calls another routine, then returns.
- `frag_clr_lea_move_jsr_beq_rts`: Short code fragment that clears a fixed memory address, then loads the address of a fixed memory address into a1, then copies 30 to d0, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `call_write`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `call_input`: Library stub: loads its arguments and the dos library base, calls Input and returns its result to the caller.
- `call_output`: Library stub: loads its arguments and the dos library base, calls Output and returns its result to the caller.
- `call_io_err`: Library stub: loads its arguments and the dos library base, calls IoErr and returns its result to the caller.
- `call_create_proc`: Library stub: loads its arguments and the dos library base, calls CreateProc and returns its result to the caller.
- `start_workbench_tool_with_error_report`: Saves d2-d5, checks the argument count, optionally compares a string, loads a resident tag, starts a tool, and on failure prints error messages with a delay before restoring registers and returning.
- `compare_null_terminated_strings`: It compares two null-terminated strings character by character and returns zero when they are equal, or a positive or negative value depending on which string is larger.
- `call_find_resident`: Library stub: loads its arguments and the exec library base, calls FindResident and returns its result to the caller.
- `frag_move_pea_jsr_lea_rts`: Short code fragment that copies d2 to the stack, then copies the memory at an offset from a7 to d2, then pushes the address of the memory at an offset from a7 onto the stack, then copies d2 to the stack, then copies a fixed memory address to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then copies the top of the stack to d2, then returns.
- `format_buffer_checksum_and_write`: Calls RawDoFmt to format a string into a 140-byte stack buffer using a format string and argument list from its parameters, then scans the buffer byte-by-byte computing a rolling checksum until a null terminator is found.
- `tiny_move_rts`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.

### Port-Handler

- `process_hunk_relocation_table`: Processes Amiga hunk relocation entries by reading type codes (HUNK_CODE=257, HUNK_DATA=256, HUNK_RELOC32=2601) and destination indices from a table, then iterates over 31 relocation slots per entry to patch target addresses in the loaded memory.

### disk-validator

- `process_hunk_relocation_table_3`: Processes Amiga hunk relocation entries by reading type codes (HUNK_CODE=257, HUNK_DATA=256, HUNK_RELOC32=2601) and destination indices from a relocation table, then applies 32-bit relocations to target memory.
- `frag_bne_move_lea`: Short code fragment that branches if the last result was not zero, then copies the memory at a1 to d2, then loads the address of the memory at an offset from a4 into a3.
- `frag_move_lsr_moveq_movea`: Short code fragment that copies a3 to d1, then shifts d1 right by 2, then loads 28 into d0, then copies the memory at an offset from a2 to a4.
- `process_hunk_relocation_table_2`: Processes Amiga hunk relocation entries by reading type codes (HUNK_CODE=257, HUNK_DATA=256, HUNK_RELOC32=2601) and destination indices from the relocation table, then calls a memory-copy routine via a function pointer to copy data between source and destination buffers at offsets stored in a context structure.

### Ram-Handler

- `frag_ori_movem_movea_move_jsr_suba_jmp`: Short code fragment that merges 12 into d0, then saves registers on the stack, then copies d1 to a0, then copies d2 to a1, then copies d3 to d0, then copies a fixed memory address to a6, then calls another routine, then restores saved registers from the stack, then subtracts a0 from a0, then jumps to the address in a6.
- `dispatch_dos_command_packet`: Clears a 46-entry table of four-byte values starting at an offset stored in a structure, writes a type-2 marker into a packet slot, then enters a dispatch loop that reads a command code from the packet and branches to handle commands two through nineteen, calling sub-routines for each case including initializing RAM handler entries and reading or writing fields at offsets 200, 204, and 208 of the packet structure.
- `initialize_ram_handler_entry`: Initializes a RAM handler entry by writing type 2 into a table slot indexed by a value at offset 604 of the structure in a2, sets a flag at offset 616 to 1, then calls through a5 with size 212.
- `allocate_ram_handler_entry`: Allocates an entry by dividing a size value at offset 1672 of a structure by four, stores the result at offset 192 of the descriptor in a1, writes a type code of two and a signature constant into the table pointed to by a0 at that index, then calls a dispatch routine twice more to obtain an opcode index stored at offset 200 of the descriptor before branching to another routine.
- `copy_two_fields_via_dispatch`: Reads a 32-bit value from offset 200 of the structure in a1, stores it into d1, then loads constant 232 into d0 and sets a4 to offset 1928 of a4 before calling through a5.
- `copy_two_fields_via_dispatch_2`: Reads a longword from offset 200 of the structure in a1, stores it into d1 then copies it to d2, and separately calls through a5 twice with d0 set to 232 and 216 respectively, loading an address from offset 196 of the structure in a2 into a4 before the second call.
- `frag_moveq_move_movea_jsr_bra`: Short code fragment that loads 0 into d3, then copies the memory at an offset from a1 to d2, then copies the memory at an offset from a1 to d1, then copies 216 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `dispatch_event_and_spawn_effects`: Reads an event index from offset 200 of the structure in a1, looks up two associated values from tables at offsets 20 and 24 of the structure in a0 (indexed by four times the event number), then calls through a5 twice: first with function code 232 using a pointer to offset 3304 of a4, then with function code 216 using a value from offset 620 of a2 and a pointer to offset 196 of a2.
- `process_event_type_dispatch`: Reads an event type index from offset 200 of the structure in a1, looks up two values from tables at offsets 20 and 24 of a0 using that scaled index, then makes two dispatch calls via a5 with command codes 232 and 216 and pointers derived from a4 and a2.
- `copy_sprite_frames_and_dispatch`: Reads a frame index from offset 200 of the structure in a1, shifts it left by two, then copies four consecutive longwords from offsets 20 through 32 of the table at a0 into registers d1 through d4.
- `allocate_two_memory_blocks`: Reads an index from offset 200 of the structure in a1, uses it to look up two pointers from a table in a0 (at offsets 20 and 24 scaled by four), calls through a5 with function codes 216 and 236 to allocate memory blocks of those sizes, stores the first result at offset 204 of the structure in a1, and if non-zero calls a third time with function code 220 passing the two block pointers and the index as arguments.
- `frag_move_moveq_movea_jsr_bra`: Short code fragment that copies the memory at an offset from a2 to d3, then loads 0 into d2, then copies the memory at an offset from a1 to d1, then copies 220 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `dispatch_event_handler`: Reads an event type code from offset 8 of a table indexed by a value at offset 200 of a structure in a1, then dispatches through a function pointer in a5 via a large switch statement handling codes up to 1007.
- `dispatch_object_type_handler`: Reads an object type index from offset 200 of the structure in a1, uses it to fetch three related values from a table in a0 at offsets 20, 24, and 28 scaled by four, then calls two handler routines via a function pointer in a5 with type codes 232 and 216 before branching to another routine.
- `dispatch_sprite_command_handler`: Reads a command index from offset 200 of the structure in a1, shifts it left by two for word addressing, loads three words from offsets 20, 24 and 28 of a table in a0, then calls through a5 with function code 232 and a data pointer at offset 3464 of a4.
- `process_command_dispatch_loop`: Reads a command index from offset 200 of the structure in a1, uses it as an index into three parallel tables via a0 (offsets 20, 24, and 28), then calls two dispatch functions through a function pointer in a5 with different parameters.
- `draw_sprite_pair_via_dispatch`: Reads an index from offset 200 of the structure in a1, shifts it left by two, and loads three consecutive longwords at offsets 20, 24, and 28 of the table in a0 into d1, d2, and d3.
- `dispatch_sprite_animation_frames`: Reads an animation index from offset 200 of the structure in a1, shifts it left by two for a table lookup into three consecutive entries at offsets 20, 24, and 28 of the table in a0, then calls through a5 with command 232 and a data pointer at offset 4276 of a4.
- `process_opcode_dispatch_loop`: Reads an opcode index from offset 200 of a structure in a1, looks up a handler type from a table indexed by that value through a pointer in a0, and dispatches through a function pointer in a5 using command code 216.
- `load_resource_via_handle_table`: Reads a 32-bit index from offset 200 of the structure in a1, shifts it left by two, and uses the result as an offset into a table pointed to by a0 to load a resource pointer.
- `copy_two_resource_handles`: Calls through a5 twice to copy two resource handles: first with type constant 236 and source offset 22 from a1 into destination offset 408 of the structure in a2, then with type constant 220 and source offset 220 from a1 into destination offset 196 of the same structure.
- `draw_two_sprites_and_fall_through`: Reads an index from offset 200 of the structure in a1, uses it to look up a pointer entry (scaled by 4) from a table at offset 20 of the structure in a0, then calls through a5 with function code 232 and a source address derived from offset 5996 of a4.
- `allocate_two_d8_blocks`: Tests a flag at offset 600 of the structure in a2, branching away if nonzero; otherwise sets d3 to zero and d2 to negative one, loads a pointer from offset 200 of a1 into d1, sets d0 to 216 and a4 from offset 196 of a2, then calls through a5 twice (second time with a4 loaded from offset 336).
- `dispatch_two_subroutine_calls`: Reads a value from offset 200 of the structure in a1, passes it with constant 232 as arguments to a subroutine via a5 using a table pointer at offset 5312 of a4, then reads a value from offset 620 of the structure in a2 and passes it with constant 216 to the same subroutine via a5 using a pointer loaded from offset 580 of a2, before branching out.
- `load_object_data_check_result`: Reads an index from offset 200 of the structure in a1, uses it as a scaled offset into a table at offset 20 of the structure in a0 to load a data pointer into d1, then calls through a5 with size 216 and source address at offset 5732 from a4.
- `frag_move_lea_jsr_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then copies 216 to d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_moveq_move_movea_jsr_bra_2`: Short code fragment that loads 0 into d3, then loads 255 into d2, then copies the memory at an offset from a1 to d1, then copies 216 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_move_moveq_movea_jsr_bra_2`: Short code fragment that copies 209 to d3, then loads 0 into d2, then copies the memory at an offset from a1 to d1, then copies 216 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `dispatch_opcode_type_codes_2`: Reads an opcode index from offset 200 of the structure in a1, scales it by four, and looks up a type code from a table at offset 8 of the structure in a0.
- `dispatch_high_event_type_indices`: Compares d1 against event type indices 17 through 23 (skipping 20) and branches to the corresponding handler for each match, falling through to a default handler when no value matches.
- `dispatch_opcode_type_codes`: Compares the opcode value in d1 against constants 25 through 34, 82, 87, and 1005 through 1008, branching to a corresponding handler for each match.
- `dispatch_opcode_type_switch`: Compares the opcode value in d1 against constants 82, 87, 1005 through 1008 and branches to a corresponding handler for each match, falling through to a default handler when none match.
- `frag_bra`: Short code fragment that jumps to another point in the code.

### icon.library

- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `increment_counter_clear_bit`: Library code that increments a 16-bit value at a specific offset from a base pointer and clears a single bit in a byte at another offset from the same pointer.
- `decrement_library_refcount`: The library code decrements a reference counter in a global structure.
- `remove_node_from_list`: Tests the word at offset 32 of the structure in a6; if zero, it calls a library function via a pointer stored at offset 34, then unlinks the node by patching forward and backward pointers through offsets 0 and 4.
- `frag_bset_moveq_rts`: Short code fragment that sets bit 3 of the memory at an offset from a6, then loads 0 into d0, then returns.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `initialize_icon_structure_fields`: Stores the input pointer from a0 into offset 42 and the library base from a6 into offset 34 of the structure in d0, then calls a library function at negative offset 552 with a string table address and value 31.
- `copy_two_pointers_from_table`: Library code that copies two 32-bit values from an address derived from a register into two global variables.
- `frag_move_jsr_addq_rts`: Short code fragment that copies a0 to the stack, then copies a6 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_movem_move_jsr_lea_rts`: Short code fragment that saves registers on the stack, then copies a6 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then returns.
- `frag_movem_move_jsr_lea_rts_2`: Short code fragment that saves registers on the stack, then copies a6 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then returns.
- `frag_movem_move_jsr_lea_rts_3`: Short code fragment that saves registers on the stack, then copies a6 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then returns.
- `frag_move_jsr_addq_rts_2`: Short code fragment that copies a0 to the stack, then copies a6 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_move_jsr_addq_rts_3`: Short code fragment that copies a0 to the stack, then copies a6 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_move_jsr_addq_rts_4`: Short code fragment that copies a6 to the stack, then calls another routine, then adds 4 to a7, then returns.
- `frag_movem_move_jsr_lea_rts_4`: Short code fragment that saves registers on the stack, then copies a6 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then returns.
- `icon_library_call_782_with_a0_a6`: Pushes a0 and a6 onto the stack, calls the library routine at offset 782, then discards both saved registers and returns.
- `icon_lib_push_a0_a6_call_second_helper`: Pushes a0 and a6 onto the stack, calls a different library helper, adds eight to the stack pointer to drop them and returns.
- `frag_movem_jsr_addq_rts`: Short code fragment that saves registers on the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_movem_jsr_addq_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_movem_jsr_addq_rts_3`: Short code fragment that saves registers on the stack, then calls another routine, then adds 8 to a7, then returns.
- `update_data_field`: Library code that calls another routine via a function pointer table using a passed parameter, then stores a second parameter into a memory location at an offset from the returned pointer.
- `create_icon_from_node_3`: Allocates an icon structure by looking up a node pointer, and if allocation fails returns null.
- `copy_fields_to_structure`: Copies 44 bytes from a source buffer at negative offsets from a6 into a structure at offset 96 in a2 using a byte loop, then stores individual bytes and longwords from the stack frame into specific offsets of the structure.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `copy_icon_data_to_stack`: The routine copies a fixed number of bytes from a structure pointed to by the third argument into a local stack buffer, then copies several fields from the same structure into local stack slots and calls another routine with the first two arguments and a pointer to a two-word stack header.
- `create_icon_from_node_2`: Handles an icon creation request by validating the node class tag (12528) and version (1), then allocating a 446-byte structure via a setup routine.
- `create_icon_from_node`: Handles an icon creation request (class tag 58128, version 1) by calling a setup routine via a4, then allocating a 446-byte structure via d4 if offset 66 of the node in a2 is zero, registering it with size 56, and storing the result at offset 66.
- `initialize_icon_node_fields`: Allocates two memory blocks via a sub-routine and stores them at offsets 18 and 22 of the structure in a3, then conditionally allocates and populates linked-node chains into fields at offsets 50, 54, and 66 of the structure in a2 using callback function pointers from a4 and d4, returning success or failure.
- `iterate_and_process_entries`: Loops through entries by calling two function pointers from a4 and d4 repeatedly, storing results into a3 with increments of 4, decrementing a counter at negative offset 4 from a6 until it drops below 4.
- `frag_moveq_bra`: Short code fragment that loads 0 into d6, then jumps to another point in the code.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `serialize_icon_to_stream`: Allocates a 260-byte output buffer via a memory allocation call, then validates the icon structure pointed to by the third argument.
- `validate_icon_structure_fields`: Validates fields of an icon structure pointed to by a2, checking the attribute flags at offset 16 for type 1 (clearing the checksum field at offset 26), then conditionally validating string pointers at offsets 34, 38, and 50 via checksum routines, and iterating over a pointer list at offset 54 to validate each entry, returning zero on any validation failure or a non-zero result from a final routine call on success.
- `process_icon_attribute_fields`: Processes fields of an icon structure in a2 by calling a checksum routine on the strings at offsets 22 and 26, then iterating over a string list at offset 50 and a pointer array at offset 54 through a dispatch function in a3, storing results into a local counter area relative to a6.
- `advance_pointer_and_call_handler`: Advances pointer a4 by 4 and decrements a counter at negative offset 8 from a6 in a loop until the value at a4 is zero, then calls a function via a3.
- `process_string_list`: This library routine iterates through a list of pointers, calling dispatch functions for each entry.
- `traverse_and_free_linked_chain`: Saves d2 and d3, reads an argument from the stack, adds 2 to a pointer in a0, then calls a library stub at negative offset 228.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `call_icon_cleanup_with_offset`: Saves d2, loads the second stack argument into d2 and the third into a0, then calls the routine at offset 140 of that structure with d2 pushed, restores the stack and d2, and returns.
- `allocate_and_validate_icon_structure`: Saves registers d2 through d4 and a2, reads an argument from offset 20 on the stack, then allocates 65536 bytes with tag constant 168 via another routine.
- `validate_and_dispatch_icon_entry`: Pushes a tag constant and an offset from the icon structure in a2 onto the stack along with a value from d2, then calls another routine to perform validation or dispatch.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `decrement_counter_store_pair`: Decrements a short counter through a pointer and, if it reaches zero or was already non-positive, calls another routine to replenish it; on failure returns zero.
- `decrement_counter_and_store_pair`: The routine decrements a short counter through a pointer, computes an address from a table base and the counter, and stores two 32-bit values from registers and the stack into consecutive slots of that table.
- `allocate_and_initialize_icon_entry`: Saves registers d2 through d6 and a2, reads two arguments from the stack at offsets 28 and 32, then allocates 65536 bytes of memory with tag constant 94 via another routine.
- `frag_move_bra_4`: Short code fragment that copies d6 to d0, then jumps to another point in the code.
- `call_hook_and_return_zero`: Pushes a small constant and d6 onto the stack, calls a library hook through a jump table, then returns zero in d0 after restoring d2-d6 and a2.
- `icon_call_with_offset_4e`: Saves d2-d4, loads two arguments from the stack, adds 78 to the second argument, pushes both and calls a library routine, then restores registers and returns.
- `find_equals_sign_in_string_list`: Computes a string length via a helper routine, then iterates through a null-terminated array of string pointers.
- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `search_string_in_list_entries`: Searches for a target string among fixed-size entries by computing the string length via a helper, then iterating through entries spaced 124 bytes apart, comparing each entry's content against the target using a checksum routine; returns zero if no match is found or one on success.
- `match_string_against_target_length`: Computes the length of a string in d2 via a helper routine and compares it to a target length in d5.
- `frag_tst_beq_move_addq_bra`: Short code fragment that tests d4, then branches if the last result was zero, then copies d4 to d0, then adds 1 to d0, then copies d0 to d2, then jumps to another point in the code.
- `frag_moveq_bra_2`: Short code fragment that loads 0 into d2, then jumps to another point in the code.
- `function_epilogue_6`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `parse_icon_image_field`: Library routine that clears a byte at offset 30 of the structure in d3, then calls another routine to parse a numeric field from the source pointer in d4.
- `parse_numeric_field_from_structure`: Advances pointer a2 by 5 bytes, then calls a decimal-digit parsing routine with parameters pushed on the stack; if the parse succeeds it sets d5 to 1 and advances a2 by an additional 3 bytes before branching onward.
- `frag_moveq_bra_3`: Short code fragment that loads 0 into d5, then jumps to another point in the code.
- `parse_decimal_digits_into_value`: Loops reading bytes from a pointer in a2, converting each byte through a digit-to-numeric helper; while the result is non-negative it accumulates the value by multiplying the running total by 10 and adding the digit.
- `convert_digit_to_numeric_value`: Reads a longword from offset 4 of the stack into d1, checks whether it is between 48 and 57 inclusive (ASCII digit range), and if so subtracts 48 to convert it to its numeric value in d0.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_228`: Library stub: loads a library base from a global variable and calls the library function at offset minus 228 of that base, returning its result to the caller.
- `call_library_vector_246`: Library stub: loads a library base from a global variable and calls the library function at offset minus 246 of that base, returning its result to the caller.
- `call_library_vector_264`: Library stub: loads a library base from a global variable and calls the library function at offset minus 264 of that base, returning its result to the caller.
- `call_library_vector_30`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `call_library_vector_36`: Library stub: loads a library base from a global variable and calls the library function at offset minus 36 of that base, returning its result to the caller.
- `call_library_vector_42`: Library stub: loads a library base from a global variable and calls the library function at offset minus 42 of that base, returning its result to the caller.
- `call_library_vector_48`: Library stub: loads a library base from a global variable and calls the library function at offset minus 48 of that base, returning its result to the caller.
- `run_two_step_setup`: In the Icon.Library shared library, runs a first routine on the last two arguments and, when it returns a value, runs a second routine with that value.
- `allocate_and_copy_icon_data`: Allocates 65536 bytes of memory for a 96-byte icon structure, stores the value 10 at offset 14 of the allocated block and at the caller-supplied output pointer, then copies 10 bytes from offset 2 of that pointer into the allocated block via another routine.
- `function_epilogue_7`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `compare_result_with_expected_value`: Saves registers d2 and d3, pushes three stack arguments onto the stack, calls a library stub at negative offset 42 from a global base, then compares the returned value in d0 with the fourth original argument at offset 36 of the stack frame.
- `function_epilogue_8`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `compare_result_with_expected_value_alt`: Saves registers d2 and d3, pushes three stack arguments onto the stack, calls a library stub at negative offset 48 from a global base, then compares the returned value in d0 with the fourth original argument at offset 36 of the stack frame.
- `function_epilogue_9`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `compute_weighted_sum_wrapper`: This library routine calls another routine to compute a binary weighted sum of two parameters.
- `dispatch_library_function`: This library routine retrieves a function pointer from a global table and invokes it with a single parameter.
- `divide_packed_32_bit_pair`: Divides two unsigned 16-bit values packed in d1 by the divisor in d2 using divu, placing each quotient and remainder into separate word halves of d0 and d1.
- `rotate_32bit_value`: The library code rotates a 32-bit value left by one bit per iteration for sixteen iterations, using a carry flag to move bits between the high and low halves.
- `multiply_32_bit_integers`: The library code computes the 32-bit product of two 32-bit registers using 16-bit partial products.
- `frag_move_bsr_rts`: Short code fragment that copies d2 to the stack, then copies d1 to d2, then copies d0 to d1, then calls another routine, then copies the top of the stack to d2, then returns.
- `frag_move_bsr_rts_2`: Short code fragment that copies d2 to the stack, then copies d1 to d2, then copies d0 to d1, then calls another routine, then copies d1 to d0, then copies the top of the stack to d2, then returns.
- `negate_result_on_flag`: Calls a helper for a value and negates that value when the flag the helper leaves in an address register is nonzero.
- `call_and_negate_on_flag`: Calls a helper, then returns its first result, or the negation of that result when the second result left in an address register is nonzero.
- `compute_string_checksum`: The library code iterates through a null-terminated byte string, updating a 32-bit accumulator with a decrementing 1s-complement-style pattern for each character.
- `frag_movea_move_beq_cmp_bne_subq_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d0, then copies the memory at a0 (advancing a0) to d1, then branches if the last result was zero, then compares d1 with d0, then branches if the last result was not zero, then subtracts 1 from a0, then copies a0 to d0, then returns.
- `frag_moveq_bra_4`: Short code fragment that loads 0 into d0, then jumps to another point in the code.
- `frag_movem_move_bne_rts`: Short code fragment that copies several registers to or from memory, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then branches if the last result was not zero, then returns.
- `frag_movem_tst_bne_subq_bra`: Short code fragment that copies several registers to or from memory, then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then subtracts 1 from a0, then jumps to another point in the code.
- `compare_strings_byte_by_byte`: Reads two pointers from the stack into a0 and a1, decrements a count at offset 12 of the stack by 1, then compares bytes pointed to by a0 and a1 in sequence.
- `frag_moveq_bgt_rts`: Short code fragment that loads 1 into d0, then branches if the comparison was greater, then loads 255 into d0, then returns.
- `frag_movem_move_tst_beq_subq_bgt_bra`: Short code fragment that copies several registers to or from memory, then copies the memory at an offset from a7 to d0, then tests the memory at a0 (advancing a0), then branches if the last result was zero, then subtracts 1 from d0, then branches if the comparison was greater, then jumps to another point in the code.
- `frag_subq_bsr_rts`: Short code fragment that subtracts 1 from a0, then calls another routine, then returns.
- `frag_subq_blt_move_bne_ble_clr_bra`: Short code fragment that subtracts 1 from d0, then branches if the comparison was less, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then branches if the last result was not zero, then subtracts 1 from d0, then branches if the comparison was less or equal, then clears the memory at a0 (advancing a0), then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movea_move_addq_clr_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to the memory at a0, then adds 4 to the memory at a0, then clears the memory at an offset from a0, then copies a0 to the memory at an offset from a0, then returns.
- `conditional_library_branching`: The library code checks a parameter and, if non-zero, calls another routine and potentially calls a third routine using a value from a pointer offset.
- `search_linked_node_list`: Walks a linked list of nodes, calling a comparison routine on each node with a fixed size of 16 bytes and then on the node's data pointer at offset 8 with a byte count derived from the signed byte at offset 7 multiplied by 4.
- `frag_moveq_bra_5`: Short code fragment that loads 1 into d0, then jumps to another point in the code.
- `function_epilogue_10`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `allocate_and_register_icon_entry`: Allocates a block of size a fixed address with tag 20 through a setup routine, registers it with another handler using tag 20, then computes an aligned byte count from the word at offset 4 of the input structure by adding 15, shifting right 3, and masking to clear bit 0.
- `function_epilogue_11`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `allocate_linked_node_chain`: Allocates a chain of linked nodes by repeatedly calling an allocation routine with size parameters, linking each new node into the previous one via offset 12, and allocating auxiliary data blocks sized from a byte at offset 7 of each node; returns zero on any allocation failure.
- `allocate_node_data_from_byte_count`: Stores a pointer into offset 12 of the structure in a2, then calls a registration routine with tag 16 on the node.
- `frag_move_bra_5`: Short code fragment that copies a3 to d0, then jumps to another point in the code.
- `function_epilogue_12`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `frag_movem_movea_lea_jsr_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to a3, then copies the memory at an offset from a7 to a0, then loads the address of the memory at an offset from a7 into a1, then loads the address of a location in the code into a2, then copies a fixed memory address to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `tiny_move_rts_2`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.

### Street Fighter (1988)(GO!)[h Enema of the Sun].adf:GAME

- `allocate_memory_open_dos_output`: Allocates an address bytes and two blocks of 16384 bytes each via AllocMem, opens dos.library, prints diagnostic strings showing start/finish addresses and memory pointers in hex using a helper routine, then calls Output to obtain the standard output stream.
- `convert_binary_to_hex_string`: Loops 8 times, extracting each nibble from the 32-bit value in a1 starting from the most significant, converting it to an ASCII character (digits for values 0 through 9, letters A through F for values 10 through 15), and storing each byte backwards into the buffer pointed to by a0.
- `initialize_display_hardware`: Clears 100 words starting at a chip-memory address, calls several subroutines to load graphics data, then programs Amiga custom registers including DMACON (disabling and re-enabling DMA), BPLCON0, BPLCON1, BPL1MOD, DDFSTRT, DDFSTOP, DIWSTRT, DIWSTOP, and sets all eight sprite position pointers to a common address while clearing their control words.
- `frag_movem_bsr_move_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then copies a fixed memory address to the stack, then returns.
- `deinterleave_and_copy_graphics_data`: Calls a decompression routine to load data into chip memory at address sixty thousand, then deinterleaves four-word groups from that buffer into a destination table via a global pointer, copying 4000 interleaved groups followed by 8000 longword copies, and finally sets a global flag word to 1.
- `initialize_display_and_clear_state`: Calls a setup routine, masks a global selection value to two bits, clears several global state words at offsets from sixty thousand, computes a doubled count into another global, conditionally calls display and blit routines with chip memory addresses, and fills eight bytes of a local buffer with the ASCII character zero.
- `initialize_display_and_clear_state_2`: Calls several subroutines in sequence to load display and sprite data, then stores the value 3 at a fixed global byte.
- `initialize_game_state_and_load_resources`: Loads two resource tables via a helper, clears four hardware registers at addresses ending in f0, f2, f4, and f8, stores three ASCII digit bytes (30, 36, 30) into a global buffer, calls five subroutines for display and state setup, loads another resource table, sets a global word to one, then reads a value from a helper routine, masks it with one, adds one, and stores the result as a byte in a global variable.
- `process_frame_and_check_round_state`: Calls multiple subroutines to update character states, timers, and scroll positions, then compares a word at offset 70 of a PC-relative structure against two global words, calling another routine with a flag when either differs.
- `advance_sequence_table_index`: Checks a flag at offset 2 of a global structure; if set, it indexes a byte table by the current counter and sets the flag to 255 when the entry is nonzero.
- `mute_audio_on_cutscene`: Checks two flags at offsets 88 and 89 of a global data structure; if both are set, writes one to the CIA2 interrupt control register at a fixed address and clears all four Amiga audio channel volume registers (AUD0VOL through AUD3VOL) via the custom chip base.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then copies 50 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `poll_keyboard_serial_data`: Checks bit 3 of the CIAA interrupt request register and, if set, reads a byte from the keyboard serial data register.
- `reset_cia_timer_keyboard`: Clears a byte in memory at a0 offset by d0, then programs CIAA Timer A high byte to 255 and sets CIAA Control Register A to 65 to start the timer.
- `frag_move_dbra_rts`: Short code fragment that copies 799 to d7, then loops back while counting down d7, then loops back while counting down d0, then returns.
- `frag_lea_move_cmp_beq_rts`: Short code fragment that loads the address of a location in the code into a4, then copies the memory at a4 to d0, then compares d0 with the memory at a4, then branches if the last result was zero, then returns.
- `frag_move_lea_andi_movea_rts`: Short code fragment that copies a0 to the stack, then loads the address of a location in the code into a0, then masks d0 with 255, then copies an indexed entry from a0 to d0, then copies the top of the stack to a0, then masks d0 with 255, then returns.
- `expand_run_length_encoded_data`: Reads bytes from a buffer at chip memory address sixty thousand and expands run-length encoded data into a destination buffer at eighty thousand.
- `frag_move_movea_mulu_lea_bsr_bra`: Short code fragment that copies a0 to the stack, then copies a0 to a1, then multiplies d0 by 16 (unsigned), then loads the address of a location in the code into a0, then loads the address of an indexed entry from a0 into a0, then calls another routine, then copies the top of the stack to a0, then jumps to another point in the code.
- `decompress_and_interleave_graphics`: Reads compressed data from a file into a buffer, then decompresses run-length encoded segments into an intermediate table.
- `open_read_close_file`: Stores a buffer pointer and length into a global structure, calls dos library Open with mode 1005 (read), then Read from the returned file handle into the stored buffer for the stored length, then Close.
- `select_country_and_load_display`: Reads joystick port bits from a global variable to select between country options by adjusting an offset into a data table.
- `poll_joystick_fire_buttons`: Reads Custom joypad data registers at offsets 12 and 10 of the Custom chip base, passes each through a bit-processing subroutine, and stores results into two global words.
- `calculate_bit_mask`: Performs bitwise operations on a word value including bit testing, setting, shifting, and XOR calculation, then applies masking based on specific bit conditions to produce a result in a register.
- `load_country_selection_screen`: Calls a setup routine, then uses a global selection value multiplied by twenty-four as an offset into a sprite data table at address one hundred eight thousand.
- `run_main_game_loop_frame`: Calls a sequence-table advance routine, stores the result masked to one bit plus one into a global byte, then clears and initializes several global state variables.
- `copy_graphics_to_display_buffer`: Calls a subroutine, checks a global word flag, and if zero calls another routine that decompresses data.
- `load_character_select_graphics`: Calls a setup routine, then loops four times copying sprite pattern data from two source tables into chip memory at addresses three thousand eight hundred forty and five thousand six hundred sixty four with interleaved word planes.
- `load_initial_display_and_sprite_data`: Loads two resource tables via helpers, copies three blocks of data into chip memory at addresses around 5b60, 5d48, and 5d78 using indexed offsets from a global word through a lookup table.
- `sort_adjacent_table_entries`: Iterates over a table of 9-byte records comparing up to 8 bytes between consecutive entries.
- `frag_move_bra_6`: Short code fragment that copies 6 to d1, then jumps to another point in the code.
- `fill_blank_digits_with_zeros`: Scans a seven-character ASCII digit buffer starting at index five, replacing space characters with the character zero.
- `increment_bcd_digit_string`: Increments a single ASCII digit in a buffer pointed to by a2 at index d1.
- `frag_tst_bne_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not zero, then returns.
- `frag_add_cmpi_bcc_rts`: Short code fragment that adds d0 to the memory at an offset from a0, then compares the memory at an offset from a0 with 58, then branches if the carry flag is clear, then returns.
- `frag_move_subq_moveq_bra`: Short code fragment that copies 48 to the memory at an offset from a0, then subtracts 1 from a0, then loads 1 into d0, then jumps to another point in the code.
- `decrement_bcd_digit_string`: Decrements an ASCII digit at the address in a0 by the value in d0.
- `animate_digit_display_frames`: Increments a global frame counter masked to four bits; when it wraps to zero it decrements an ASCII digit string and then updates a display buffer.
- `frag_move_lsr_roxl_dbra_exg_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies 15 to d5, then shifts d0 right by d2, then rotates d1 left through the extend flag by d2, then loops back while counting down d5, then exchanges d0 and d1, then returns.
- `decrement_bonus_counter_and_display`: Tests the input word in d0; if below two it clears or sets a global mode word, then either decrements a countdown word at offset 5ffd8 or 5ffda by five (clamping to zero) and refreshes display layers with sprite blits, or sums three ASCII bytes from a global buffer and compares against the value 90 in decimal.
- `display_strength_message_with_delay`: Stores the input word d0 into a global variable at address 5ffa0, loads two resource tables, sets up a sprite structure by clearing offset 8 and writing seven to offset 4 with a data pointer, then conditionally selects between two chip memory destinations (40000 or 30000) based on whether the stored global is zero.
- `display_achievement_message_with_delay`: Loads two resource tables via helpers, sets up a sprite structure by clearing offset 8 and writing nine to offset 4 with a data pointer loaded from a global table entry, then calls a blit routine targeting chip memory at address 30000.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (nop) and then falls through into the code that follows, with no return of its own.
- `toggle_coppper_jump_list`: Checks a global longword pair; if the second value equals an address it swaps the two values and selects one of two COPPER jump-list addresses, otherwise it does the reverse swap and selects the other address.
- `frag_lea_move_lsl_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads the address of the memory at an offset from a1 into a2, then copies 15 to d0, then copies the memory at a0 (advancing a0) to d7, then shifts d7 left by 1, then copies d7 to the memory at a2 (advancing a2), then loops back while counting down d0, then returns.
- `frag_lea_movea_move_clr_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at a0 to a0, then copies 1999 to d0, then clears the memory at a0 (advancing a0) (4 times in a row), then loops back while counting down d0, then returns.
- `supervisor_call_make_dos`: Pushes four arguments onto the supervisor stack (function word 5, two longword parameters of negative one each, and a function word of zero) then executes trap 14 to invoke the Exec MakeDos dispatch vector.
- `copy_interleaved_word_planes`: Copies words from a source buffer in a1 into four interleaved destination planes at byte offsets 0, 32768, 65536, and 98304 from a base computed by adding a global pointer to the value in a0 shifted right by 2.
- `frag_nop_bsr_rts`: Short code fragment that pauses for one no-operation step, then calls another routine (3 times in a row), then returns.
- `frag_move_lea_bsr_adda_dbra_rts`: Short code fragment that copies 99 to d7, then loads the address of a fixed memory address into a0, then calls another routine (4 times in a row), then adds 152 to a0, then loops back while counting down d7, then returns.
- `shift_word_array_left`: Shifts a chain of twenty-one 16-bit words at offsets 0 through 152 from a0 left by one bit, propagating the carry from each word into the next.
- `copy_chip_data_to_vram`: Copies eight words per iteration from chip memory at address a fixed address into four interleaved video planes in the destination pointed to by a global pointer.
- `copy_offset_chip_data_to_vram`: Copies eight words per iteration from a chip memory source at a fixed address adjusted by a global variable masked to even and shifted left by 2, into four interleaved video planes starting at offset 4000 from a global pointer.
- `blend_chip_words_into_vram`: Reads four words from chip memory at a fixed address adjusted by a global variable masked to even and shifted left by 2, ORs them together, and if the result is nonzero inverts it to form a mask that ANDs with and then ORs new data into four interleaved video planes at offsets 0, 32768, 65536, and 98304 from a global pointer.
- `blend_fixed_chip_words_into_vram`: Reads four words from chip memory at fixed address a fixed address, ORs them together, and if nonzero inverts the result to form a mask that ANDs with and then ORs new data into four interleaved video planes at offsets 0, 32768, 65536, and 98304 from a global pointer.
- `refresh_all_bitplane_layers`: Calls two setup subroutines, then invokes four helper routines with parameters 0 and 1 to configure blending or plane selection, followed by four calls that fill interleaved word planes at fixed memory addresses using global counter values from offsets sixty thousand plus twenty-two through thirty-six.
- `frag_lea_move_bra`: Short code fragment that loads the address of a fixed memory address into a0, then copies 65280 to d7, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `setup_digit_blend_parameters`: Tests whether a parameter in d0 is nonzero; if zero it selects chip memory address one hundred sixty-three thousand eight hundred forty with mask value two fifty-five and a text pointer, otherwise it selects address one hundred sixty three thousand nine hundred sixty-eight with mask value two fifty-five and an alternate text pointer.
- `frag_lea_move_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies 65280 to d7, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_movea_bsr_adda`: Short code fragment that copies a0 to a6, then calls another routine, then copies a6 to a0, then adds 8 to a0.
- `copy_longword_pairs_to_planes`: Copies two longwords (8 bytes) per iteration from one of two fixed source addresses (a fixed address or a fixed address, selected by whether d0 is zero) into the destination in a0.
- `copy_longword_octets_to_planes`: Copies eight longwords (32 bytes) per iteration from one of three fixed source addresses (a fixed address, a fixed address, or a fixed address, selected by decrementing d0 and testing for negative) into the destination in a0.
- `scale_and_fill_word_planes`: Fills four interleaved word planes with values derived from a global variable shifted right by a count in d0.
- `mask_and_blend_word_planes`: Applies a bitmask derived from d0 (shifted right when less than 16) to AND with four interleaved word planes at offsets 0, 32768, 65536, and 98304, then ORs a second shifted value into the plane at offset 32768.
- `write_sprite_pattern_data`: Reads command bytes from a buffer in a1 until a zero terminator, decoding each byte into a source table index and row count.
- `write_sprite_pattern_inverted`: Reads command bytes from a buffer in a1 until a zero terminator, decoding each byte similarly to another routine but additionally computes an OR of all four source words at the current table entry, shifts and complements that combined value, then AND-s it with d7 into the four destination bitplane words before writing the individual pattern words.
- `write_alternate_sprite_patterns`: Reads command bytes from a buffer in a1 until a zero terminator, decoding each byte using two different source tables selected by whether the byte is below or above 80 rather than 65.
- `frag_move_tst_beq_bsr_movea_adda_bra_rt`: Short code fragment that copies 65280 to d7, then tests the memory at a1, then branches if the last result was zero, then copies a0 to the stack, then calls another routine, then copies the top of the stack to a0, then adds 360 to a0, then jumps to another point in the code, then returns.
- `clear_bitplane_memory_region`: Clears a large rectangular region of four bitplanes by AND-ing each word with zero.
- `frag_addi_move_eor_rts`: Short code fragment that adds 37799 to a fixed memory address, then copies a fixed memory address to d0, then exclusive-ors d0 into a fixed memory address, then copies a fixed memory address to d0, then returns.
- `frag_lea_clr_bsr_rts`: Short code fragment that loads the address of a location in the code into a6, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then clears a fixed memory address, then calls another routine, then returns.
- `decrement_animation_frame_counter`: Checks that a global mode word equals 3 and a frame counter at another global address is nonzero.
- `update_sprite_animation_timers`: Tests a global mode word; if zero it calls two sub-routines in one order, otherwise in the reverse order.
- `dispatch_masked_bitplane_blit`: Reads a sprite index from offset 4 of the structure in a6, looks up its descriptor by multiplying the index by 8 and adding to a table pointer, selects one of thirteen blit subroutines based on a type field at offset 2 and a flag bit at offset 0, computes source and destination addresses with optional scrolling offsets from global variables, sets mask and plane registers, then jumps to the selected blit routine.
- `apply_mask_to_bitplanes`: Reads four 16-bit words from the source table pointed to by a1, ORs them together, XORs with d2, then applies the result as a mask-and-OR operation across four bitplane memory regions (offset apart by 32768 bytes each) in the destination buffer pointed to by a0.
- `apply_xor_mask_to_bitplanes`: For each group of four 16-bit words read from the source table pointed to by a1, computes their bitwise OR, XORs it with d2, then AND-masks and OR-writes the result into four separate bitplane buffers at offsets 0, 32768, 65536, and 98304 bytes from a0.
- `apply_bitmask_to_bitplanes`: For each group of four consecutive 16-bit words read from the source table pointed to by a1, computes their bitwise OR, XORs it with d2, then ANDs the result into and ORs the individual words across four bitplane memory regions in a0 spaced at offsets 0, 32768, 65536, and 98304 bytes.
- `blit_masked_planes_with_tail`: ORs four consecutive source words from a1 into d0, XORs with d2 to form a mask, then for each of four bit planes (at offsets 0, 32768, 65536, 98304 in a0) ANDs the mask and ORs the corresponding source word into the destination.
- `blit_masked_planes_clear_and_jump`: Performs the same four-plane masked blit as the preceding routine, ORing four source words from a1 into d0, XORing with d2 for a mask, and applying AND/OR to destination planes at offsets 0, 32768, 65536, and 98304 in a0.
- `blit_masked_planes_conditional_exit`: Executes the same four-plane masked blit: ORs four source words from a1, XORs with d2 to produce a mask, and applies AND/OR masking across destination planes at offsets 0, 32768, 65536, and 98304 in a0.
- `apply_transparency_mask_to_bitplanes`: Reads four words from the pointer in a1, ORs them together, XORs with d2 to form a mask word, then ANDs that mask against the first bitplane word at a0 and ORs the first source word into it.
- `apply_xor_mask_to_bitplanes_2`: For each group of four words read from the source table pointed to by a1, ORs them together, XORs with a mask in d2, and ANDs the result into four bitplane memory locations spaced 32768 bytes apart via a0.
- `blit_xor_masked_tile_row`: For each pair of 8-byte source rows, ORs them together, XORs with a mask register in d2, then AND-masks the result into four bitplane destinations at offsets 0, 16384, 32768 and 49152 bytes from a0 while merging new pixel data from a secondary buffer pointed to by a6.
- `apply_masked_xor_bitmaps`: For each 8-byte block read from the source table pointed to by a1, ORs all four words together, XORs with a mask in d2, byte-swaps and merges with the previous block's result in d1, then ANDs the resulting word into four planar bitmaps at offsets 0, 32768, 65536 and 98304 from a0.
- `apply_bitmask_to_planar_planes`: Reads 8-byte mask blocks from a source buffer pointed to by a1, OR-combines them with an XOR key in d2 and a carry word in d1, then AND-masks the result into four planar bitplane buffers at offsets 0, 32768, 65536 and 98304 from a0.
- `apply_xor_mask_to_bitplanes_3`: Reads four 16-bit mask words from a source buffer, XORs them with a key in d2, then AND-masks the result into four bitplane memory regions spaced 32768 bytes apart.
- `apply_xor_mask_to_bitplanes_4`: Reads four 16-bit XOR mask words from the source table in a1, combines them with an OR reduction, XORs with d2, and applies the result as an AND mask to four bitplane data buffers pointed to by a0 at offsets 0, 32768, 65536, and 98304.
- `blend_four_bitmask_word_planes`: Reads four words from a source buffer, combines them with XOR against a control word, then applies the result as a bitmask to AND across four interleaved chip memory planes at offsets zero, thirty-two thousand seven hundred sixty-eight, sixty-five thousand five hundred thirty-six, and ninety-eight thousand three hundred four.
- `copy_two_words_from_table`: Reads a global word at chip RAM address a fixed address, uses it as an index scaled by four into a table pointed to by a0, and copies that longword to the buffer in a1.
- `dispatch_masked_sprite_blit`: Reads a sprite index from offset 4 of the structure in a6, returns if it is below 18, then multiplies it by 8 to index into a descriptor table.
- `manage_timed_state_flag`: Reads bit 4 of the word at offset 6 in the structure pointed to by a6 and clears it.
- `clear_tables_and_initialize_state`: Clears two byte tables of lengths 160 and 240 bytes respectively using dbra loops.
- `frag_clr_lea_move_cmp_bcs_rts`: Short code fragment that clears a fixed memory address, then loads the address of a location in the code into a6, then copies the memory at an offset from a6 to d0, then compares d0 with the memory at an offset from a6, then branches if the carry flag is set, then copies 1 to a fixed memory address, then returns.
- `frag_eori_rts`: Short code fragment that exclusive-ors 1 into a fixed memory address, then returns.
- `update_both_character_states`: Calls two setup subroutines, then processes two character structures in sequence.
- `frag_lea_move_sub_rts`: Short code fragment that loads the address of a location in the code into a6, then copies the memory at an offset from a6 to d0, then subtracts a fixed memory address from d0, then copies d0 to the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then subtracts a fixed memory address from d0, then copies d0 to the memory at an offset from a6, then returns.
- `update_character_state_machine`: Steps through character animation states using countdown timers at various offsets in the structure pointed to by a6, setting state values at offset 4 and dispatching to sub-handlers via branches on the low nibble of offset 6.
- `set_action_counters_from_flags`: Checks that the word at offset 4 in the structure pointed to by a6 is neither zero nor one, then tests bit 4 of the word at offset 6.
- `set_animation_state_from_direction`: A jump-table dispatcher that toggles a flag at offset 8 of the structure in a6, or sets animation-related fields at offsets 4, 26, 28, 32, 36, 38, 40, 42, and 44 to specific constants based on a direction index.
- `adjust_index_by_direction_flag`: Branches on the word at offset 28 in the structure pointed to by a6 being one or two.
- `frag_cmpi_bcs_subq_rts`: Short code fragment that compares the memory at an offset from a6 with 8, then branches if the carry flag is set, then subtracts 8 from the memory at an offset from a6, then returns.
- `frag_cmpi_beq_addi_rts`: Short code fragment that compares the memory at an offset from a6 with 188, then branches if the last result was zero, then adds 8 to the memory at an offset from a6, then returns.
- `frag_subq_tst_bne_move_rts`: Short code fragment that subtracts 1 from the memory at an offset from a6, then tests the memory at an offset from a6, then branches if the last result was not zero, then copies 3 to the memory at an offset from a6, then copies 6 to the memory at an offset from a6, then returns.
- `decrement_timer_and_adjust_scroll`: If the global word at a fixed address is nonzero, it decrements it and calls another routine; on carry-out it clears both a fixed address and a fixed address.
- `frag_lea_move_sub_bcc_clr_cmpi_rts`: Short code fragment that loads the address of a location in the code into a4, then copies the memory at an offset from a4 to d0, then subtracts the memory at an offset from a4 from d0, then branches if the carry flag is clear, then clears d1, then subtracts d0 from d1, then copies d1 to d0, then compares d0 with 28, then returns.
- `check_sprite_boundary_collision`: Tests two words at offsets 62 and 58 of the structure in a5, returning if either is nonzero.
- `match_id_and_build_entry`: Searches a table of word entries starting at a PC-relative address for a match against the word at offset 4 in the structure pointed to by a6, stopping on a sentinel value of negative one.
- `frag_ori`: Short code fragment that merges 60 into the condition codes, then merges 0 into the memory at a6 (advancing a6), then merges 70 into d6, then merges 0 into d0, then merges 255 into d0.
- `frag_ori_2`: Short code fragment that merges 99 into the memory just below a3 (moving a3 down), then merges 2 into d1, then merges 3 into d2, then merges 1 into d3, then merges 3 into d2, then merges 3 into d3.
- `iterate_blit_count_with_mode_check`: Tests whether d0 is zero and exits if so.
- `check_mode_and_update_timer`: Compares a6 against a known table address; if it matches, checks two global mode flags at offsets 8354 and 8356 to set a state variable at offset 8312 to zero or two, calling a sound routine with parameter one and another routine with parameter zero or two accordingly.
- `update_object_state_machine`: Reads two position structures via PC-relative pointers, checks a global state value of 14 and another global equal to 11 to initialize a third structure with direction-dependent offsets.
- `process_state_machine_transitions`: A large dispatch routine that repeatedly calls a helper to test entries in multiple tables indexed by a global counter at a fixed address.
- `advance_scrolling_background_position`: Loads a structure from a PC-relative address and returns if its word at offset 6 is zero.
- `select_round_result_message_text`: Calls four display-refresh subroutines, then tests a global word at 5fffe to select one of several message text addresses.
- `initialize_bonus_stage_display`: Loads three compressed graphics files (referenced by text labels BONUS1, BONUS2, BONUS3) into chip memory at addresses an address, an address, and an address via a decompression routine.
- `load_sprite_patterns_for_modes`: Loads sprite pattern data for up to four modes by calling a shared decoder routine three times, each time with a different text label string ("MIN", "MAX", "PLAYER 1", "PLAYER 2") and a pointer into a global structure at offsets 326 or 726 bytes respectively.
- `deinterleave_chip_memory_blocks`: Loads a pointer from a global longword at address 462, then loops 3999 times copying four consecutive words from chip RAM at a fixed address into four separate destination regions spaced 4000 bytes apart from the loaded base pointer.
- `setup_double_blit_descriptors`: Clears two global words, then fills a descriptor structure at a fixed address with width 14 and height 171.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (btst.l) and then falls through into the code that follows, with no return of its own.
- `frag_bsr_move_bne_bra`: Short code fragment that calls another routine, then copies a fixed memory address to d0, then branches if the last result was not zero, then copies d0 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `reset_slot_and_copy_table_entry`: If the index in d0 is less than 7, decrements it by one, scales it by 16, copies four longwords from a source table into a destination buffer at 21686, then clears three bytes (offsets 12, 20, and 24) for each of three entries in a slot structure starting at 21468, calling a subroutine for each entry.
- `traverse_linked_byte_list`: Loads a pointer from a table indexed by d1 (scaled by four) into a global, then enters a loop that reads a byte index from offset 12 in the structure pointed to by a0, increments that index, and fetches a byte from the loaded data at that offset.
- `frag_addi_andi_move_bra`: Short code fragment that adds 64 to d0, then masks d0 with 255, then copies d0 to the memory at an offset from a0, then jumps to another point in the code.
- `oky`: Short code fragment that shifts d0 left by 2, then loads the address of a fixed memory address into a1, then adds d0 to a1, then loads the address of a fixed memory address into a2, then adds d2 to a2, then copies the memory at a1 to the memory at a2, then copies the memory at a1 to a fixed memory address, then returns.
- `select_active_slot_and_check_state`: Checks a global flag; if zero it branches away, otherwise stores 3 into a global slot index, computes an offset from a base table pointer using that index (index plus index times three), loads a byte from the computed address into another global variable, and decrements a counter at offset 20 of the table entry.
- `frag_bset_bra`: Short code fragment that sets bit d1 of a fixed memory address, then jumps to another point in the code.
- `frag_tst_bmi_bne_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was negative, then tests the memory at an offset from a0, then branches if the last result was not zero, then tests the memory at an offset from a0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_subq_bsr_bra`: Short code fragment that subtracts 1 from the memory at an offset from a0, then calls another routine, then jumps to another point in the code.
- `frag_addq_bra`: Short code fragment that adds 1 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_tst_beq_clr_subq_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then clears the memory at an offset from a0, then subtracts 1 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `reset_animation_and_load_frame`: Clears multiple bytes at offsets 24, 28, 36, 44, 48, and 108 of the structure in a0 and resets a global frame index to zero, then loads a pointer from a table indexed by d2 into another global.
- `frag_cmp_bne_clr_bra`: Short code fragment that compares d0 with 254, then branches if the last result was not zero, then clears a fixed memory address, then clears d0, then jumps to another point in the code.
- `parse_sprite_command_stream_2`: Reads command bytes sequentially from the data stream pointed to by a3, dispatching on their value: bytes above 191 store a masked index at a global variable, bytes above 159 store a shifted value at offset 76 of the structure in a0, bytes above 127 store a low-bits value at offset 16, and specific values set flags or offsets within the structure.
- `parse_sprite_command_stream`: Reads command bytes sequentially from a data stream pointed to by a3, dispatching on their value: bytes above 191 store a shifted index at offset 80 of the structure in a0, bytes above 127 store a masked frame number at offset 16, and special codes (125, 124, 123, 126, 127) set flags or load parameters at offsets 24, 28, 36, 44, 48, and 28 of the structure.
- `parse_sprite_command_byte`: Reads a command byte in d0; if it exceeds 127, masks it with 63 and stores the result at offset 16 of the structure in a0, then fetches the next data byte from a3.
- `frag_cmp_bne_move_clr_bra`: Short code fragment that compares d0 with 126, then branches if the last result was not zero, then copies 1 to the memory at an offset from a0, then clears the memory at an offset from a0, then jumps to another point in the code.
- `frag_cmp_bne_move_addq_bsr_bra`: Short code fragment that compares d0 with 125, then branches if the last result was not zero, then copies 1 to d0, then copies d0 to the memory at an offset from a0, then copies the memory at a3 (advancing a3) to d0, then adds 1 to d4, then copies d0 to the memory at an offset from a0, then copies d0 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `frag_cmp_bne_move_bra`: Short code fragment that compares d0 with 124, then branches if the last result was not zero, then copies 2 to d0, then jumps to another point in the code.
- `handle_sprite_event_123`: If the command byte in d0 equals 123, clears the byte at offset 28 of the structure in a0, sets the byte at offset 24 to one, reads two bytes from the data pointer in a3 into offsets 36 and 40 (the second byte is added to the value already at offset 36), advances the data offset by two, and branches back into the caller's loop.
- `process_sprite_event_command`: When the command byte in d0 equals 122, reads two bytes from the data pointer in a3 into the structure at offset 68 and advances the data pointer, clears a bit in a global flag byte, writes the byte at offset 100 of the structure to the DMACON register, then calls two sub-routines with all registers saved.
- `frag_tst_beq_bne_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then tests the memory at an offset from a0, then branches if the last result was not zero, then tests the memory at an offset from a0, then branches if the last result was not zero, then jumps to another point in the code.
- `init_animation_frame_and_speed`: Saves the low nibble of byte 104 of the structure in a0 as an animation frame counter and the high nibble as a speed value, then computes a difference between two consecutive 16-bit entries from a word table indexed by byte 8 of the structure and stores it in a global variable.
- `update_sprite_frame_counter`: Manages a two-byte frame counter at offsets 60 and 64 of the structure in a0, decrementing offset 64 and propagating a borrow into offset 60 when it wraps, then comparing the result against a global byte at address 545F to clamp or reverse the counter.
- `update_sprite_frame_offset`: Reads a 16-bit value from a table indexed by d3 into a global variable, then computes a frame index from a global byte at offset 5460 by masking with 255 and shifting right by 1; if the result is zero it branches away, otherwise it adds a signed velocity word from another global to the stored value and loops back.
- `frag_move_andi_subq_tst_bmi_sub_bra`: Short code fragment that copies the memory at an offset from a0 to d4, then masks d4 with 255, then subtracts 1 from d4, then tests d4, then branches if the last result was negative, then copies a fixed memory address to d0, then subtracts a fixed memory address from d0, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `frag_move_lea_adda_movem_bra`: Short code fragment that copies a fixed memory address to d0, then loads the address of a fixed memory address into a1, then adds d3 to a1, then copies d0 to the memory at a1, then restores saved registers from the stack, then jumps to another point in the code.
- `update_sprite_frame_offset_5`: If the flag at offset 28 of the structure in a0 is nonzero, reads a byte at offset 56 as an index into a word-sized lookup table (doubled for word addressing), fetches the entry, and if it equals -1 replaces the index with the byte at offset 4; otherwise branches to another routine.
- `store_frame_offset_and_advance_counter`: Reads a byte at offset 8 of the structure in a0, doubles it, uses it as an index into a word-sized lookup table to fetch a value, then stores that value as a word into a global buffer indexed by d3.
- `update_sprite_frame_offset_4`: Reads a flag at offset 36 of the structure in a0, extracts a low-nibble frame index from offset 40 and a high-nibble value added to offset 20, bounds-checks both against offset 16, then calls another routine with offset 8 as an argument.
- `update_sprite_frame_offset_3`: Updates a sprite animation frame offset by reading the frame index at offset 112 of the structure in a0, extracting the corresponding bit from the bitmask at offset 16 to compute a subtraction value, and storing the result.
- `update_sprite_frame_offset_2`: If the frame index in d4 is not 255, extracts the corresponding bit from the bitmask at offset 16 of the structure in a0 and subtracts a value in d7; if the result is zero it branches to another routine.
- `clamp_byte_decremental`: Stores the value 1 at offset 108 of the structure in a0, then subtracts the byte at offset 92 from the byte at offset 96.
- `frag_clr_bset_subq_bmi_bra`: Short code fragment that clears the memory at an offset from a0, then sets bit d1 of a fixed memory address, then subtracts 1 from a fixed memory address, then branches if the last result was negative, then jumps to another point in the code.
- `update_audio_dma_channels`: Saves registers, calls a helper routine, then for each indexed entry writes a word from a table into the audio DMA length register and a computed value (a masked word plus an offset from another table) into the audio DMA high-word register.
- `clear_audio_volume_registers`: Clears four audio volume registers for channels zero through three by writing a zero word to each at offsets 0, 16, 32, and 48 from the audio base address.
- `frag_bsr_clr_rts`: Short code fragment that calls another routine, then clears a fixed memory address (2 times in a row), then returns.
- `shift_and_copy_bitmask_bytes`: Loops eight times, testing bit 0 of a global byte and copying a byte from one table to another at successive offsets when that bit is set.
- `compute_table_entry_difference`: Compares two byte indices from d4 and d5 against a global byte, then reads two word values from a table at offsets derived by doubling each index.
- `compute_division_remainder_loop`: Computes the difference between two word values indexed from a table using d4 and d5 as indices, stores it in a global variable, then loops twelve times rotating both a 16-bit accumulator and an 8-bit remainder.
- `copy_table_bytes_to_structure`: Reads a byte index from offset 80 of the structure in a0, uses it to address a table entry, and copies six bytes from that entry to offsets 96, 84, 88, 92, 112, and 104 of the structure.
- `load_audio_channel_parameters`: Reads a byte at offset 76 of the structure in a0 to index into a data table, then copies length, period, and control bytes from that entry into offsets 116, 120, and 124 of the same structure.
- `copy_table_word_to_slot`: Reads a word from a global table at an index derived from a record byte and stores it into a global slot, with two identical stores.
- `configure_audio_dma_registers`: Writes four word values from a table to the audio period registers for channels zero through three.
- `frag_clr_rts`: Short code fragment that clears d0, then clears d1, then clears d2, then clears d3, then clears d4, then clears d5, then clears d6, then clears d7, then returns.
- `load_file_entries_in_loop`: Loops nine times using an index in d7, reading a word from a table at each iteration to compute a buffer size, advancing through a descriptor table and a data area by ten bytes per entry.
- `frag_move_rts`: Short code fragment that copies a fixed memory address to a fixed memory address, then copies 23452 to a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies a fixed memory address to a fixed memory address, then returns.
- `handle_interrupt_request_bit5`: Saves all registers, increments a global counter, then checks whether bit 5 is set in both INTENAR and INTREQR. If that bit is active and a global word at an absolute address is zero, it calls another routine before restoring registers and returning.
- `frag_move_ror_andi_eori_rts`: Short code fragment that copies a fixed memory address to d0, then rotates d0 right by 6, then masks d0 with 3, then exclusive-ors 3 into d0, then copies d0 to a fixed memory address, then returns.
- `frag_movem_lea_addq_move_andi_bne_bsr_j`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then adds 1 to the memory at a0, then copies the memory at a0 to d0, then masks d0 with 3, then branches if the last result was not zero, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.

### Street Fighter (1988)(GO!)[h Enema of the Sun].adf:SlowMemLast

- `parse_cli_command_line`: Parses a command-line string passed in a0/d0, handling quoted substrings with escape sequences for newline and escape characters, and builds an argument vector.
- `frag_lea_jsr_rts_2`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then calls another routine, then loads the address of the memory at an offset from a4 into a0, then calls another routine, then returns.
- `frag_lea_moveq_jsr_move_beq_rts`: Short code fragment that loads the address of a location in the code into a1, then loads 0 into d0, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `find_and_copy_fastmem_block`: Walks a linked list of memory blocks starting from a global variable, storing the first block whose type tag at offset 14 equals 5 and whose value is between an address and an address in d2, and the next block after the first whose type tag equals 3 and whose value is below an address in d3, then returns.
- `call_input_2`: Library stub: loads its arguments and the dos library base, calls Input and returns its result to the caller.
- `call_output_2`: Library stub: loads its arguments and the dos library base, calls Output and returns its result to the caller.
- `call_forbid`: Library stub: loads its arguments and the exec library base, calls Forbid and returns its result to the caller.
- `call_permit`: Library stub: loads its arguments and the exec library base, calls Permit and returns its result to the caller.
- `call_insert`: Library stub: loads its arguments and the exec library base, calls Insert and returns its result to the caller.
- `call_remove`: Library stub: loads its arguments and the exec library base, calls Remove and returns its result to the caller.

### Street Fighter (1988)(GO!)[h Enema of the Sun].adf:NoFastMem

- `parse_cli_arguments`: Parses command-line arguments by stripping trailing whitespace, splitting on spaces and tabs into an argument vector, handling double-quoted strings with embedded escape sequences for newline and escape characters, then either opens a file from the first argument or replies to a Workbench tool-start message by opening the named file in read mode.
- `frag_lea_jsr_rts_3`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then calls another routine, then loads the address of the memory at an offset from a4 into a0, then calls another routine, then returns.
- `frag_lea_moveq_jsr_move_beq_rts_2`: Short code fragment that loads the address of a location in the code into a1, then loads 0 into d0, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `call_open`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_close`: Library stub: loads its arguments and the dos library base, calls Close and returns its result to the caller.
- `call_write_2`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `call_input_3`: Library stub: loads its arguments and the dos library base, calls Input and returns its result to the caller.
- `call_output_3`: Library stub: loads its arguments and the dos library base, calls Output and returns its result to the caller.
- `call_delay`: Library stub: loads its arguments and the dos library base, calls Delay and returns its result to the caller.
- `wait_for_alloc_vector_release`: Hooks the memory allocation vectors and repeatedly delays while checking whether they are still in use.
- `call_forbid_2`: Library stub: loads its arguments and the exec library base, calls Forbid and returns its result to the caller.
- `call_permit_2`: Library stub: loads its arguments and the exec library base, calls Permit and returns its result to the caller.
- `call_find_task`: Library stub: loads its arguments and the exec library base, calls FindTask and returns its result to the caller.
- `call_wait`: Library stub: loads its arguments and the exec library base, calls Wait and returns its result to the caller.
- `call_signal`: Library stub: loads its arguments and the exec library base, calls Signal and returns its result to the caller.
- `call_set_function`: Library stub: loads its arguments and the exec library base, calls SetFunction and returns its result to the caller.
- `frag_bset_movea_jmp`: Short code fragment that sets bit 1 of d1, then copies a fixed memory address to a0, then jumps to the address in a0.
- `frag_bset_movea_jmp_2`: Short code fragment that sets bit 1 of d1, then copies a fixed memory address to a0, then jumps to the address in a0.

### Street Fighter (1988)(GO!)[h Enema of the Sun].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
