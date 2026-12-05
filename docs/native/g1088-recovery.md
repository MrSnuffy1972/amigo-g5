# Game 1088 (operation stealth (demo) (1990)(u. s. gold)[rolling demo]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01088). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (902000 top-level bytes in 28 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 22 of 22 units identical (bytes and relocations), 6 raw-word lines |
| Functions named and described | pass, 792 of 792 named (0 author symbols), 792 of 792 described (227 by rule, 148 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 4528 of 4528 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 21371 of 21371 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 352663 |
| code | 70490 |
| data | 93507 |
| padding | 5948 |
| unused | 379392 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Operation Stealth (demo) (1990)(U. S. Gold)[rolling demo].adf:demo | 3 | 14545 | 501 |
| run | 2 | 458 | 12 |
| else | 2 | 192 | 2 |
| Binddrivers | 11 | 652 | 35 |
| delete | 2 | 841 | 42 |
| dir | 2 | 672 | 11 |
| echo | 2 | 241 | 10 |
| failat | 2 | 297 | 11 |
| copy | 2 | 855 | 42 |
| cd | 2 | 282 | 5 |
| endif | 1 | 2 | 1 |
| if | 2 | 413 | 15 |
| wait | 2 | 395 | 13 |
| ram-handler | 2 | 10 | 1 |
| Operation Stealth (demo) (1990)(U. S. Gold)[rolling demo].adf:endcli | 2 | 182 | 3 |
| Operation Stealth (demo) (1990)(U. S. Gold)[rolling demo].adf:startram | 3 | 667 | 41 |
| Operation Stealth (demo) (1990)(U. S. Gold)[rolling demo].adf:add21k | 3 | 639 | 40 |
| Operation Stealth (demo) (1990)(U. S. Gold)[rolling demo].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |

## Cases handled

- 6 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying code at an address (17 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 8 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 7 immediate, 1 jump target

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Operation Stealth (demo) (1990)(U. S. Gold)[rolling demo].adf:demo

- `jump_to_main_entry`: Jumps directly to the main program entry point at a fixed absolute address, transferring control without saving any registers or setting up a stack frame.
- `init_display_and_audio_registers`: Copies a longword from one global structure into another, then clears a word at offset 136 and writes a fixed word value to offset 150 of the destination structure.
- `allocate_memory_with_retry_and_report`: Allocates memory in a loop, retries on failure, formats allocation and free totals into a buffer, prints them, waits for a key, and returns the remaining byte count.
- `check_alloc_delta_and_report`: Samples the free-memory counter before and after a call, subtracts the delta from a global allocation total, and prints a French warning if the total goes negative or the delta differs from the expected size.
- `show_pause_message_wait_fire`: Clears the screen, draws the French return-to-game prompt, then polls the fire button byte until it is pressed and released before restoring the display and returning.
- `read_fire_and_right_buttons`: Returns a bitmask in d0 built from the CIA fire button and the POTGOR right button, setting bit zero for fire and bit one for the right button.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `enable_intena_4f_and_return`: Writes the value 79 to the custom chip interrupt enable register at the fixed hardware address, then returns to the caller.
- `frag_move_rts`: Short code fragment that copies 32879 to a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies 8 to a fixed memory address, then returns.
- `frag_move_rts_3`: Short code fragment that copies 32776 to a fixed memory address, then returns.
- `xorshift_seeded_divide_by_argument`: Loads a 32-bit seed from a4-relative memory, doubles it with xor fallback, stores it back, then divides the low word by the stack argument and returns quotient and remainder packed in d0.
- `handle_keyboard_serial`: Polls the CIA-A interrupt control register for the serial-ready bit, reads the keyboard serial data register, inverts and rotates the byte, delays, clears the handshake bit and returns the byte in d0.
- `lookup_byte_in_scan_code_table`: Calls a routine to read a byte, rejects it if bit 7 is set or it is zero, otherwise scans 49 word entries comparing against the byte and returns the matching word value, or zero.
- `fill_copper_list_from_offsets`: Copies 180 words from a table into the copper list pointer, then writes high and low words of five offset values plus two global values into copper registers.
- `write_memory_constants`: The routine writes a series of 16-bit constants to multiple offsets of a structure pointed to by a global variable, initializing fields at various positions.
- `set_audio_period_and_pointer`: Calls a subroutine, then stores the word 480 and later 34784 into offset 150 of the structure pointed to by the a4-relative global, writes the caller's argument to offset 128 and clears the word at offset 136.
- `get_global_long_value`: Returns in d0 the longword stored at the a4-relative global offset, reading that memory location and leaving it unchanged.
- `configure_five_channel_periods`: Optionally stores the first argument to a global, then writes five successive period pairs (base plus 8000, 16000, 24000 and 32000) into the channel structure after calling a setup subroutine.
- `copy_16_words_to_sprite_buffer`: Copies sixteen words from the caller's buffer at offset 8 of the frame into the sprite structure at offset 112, using d4 as the loop counter and a2 as the destination pointer.
- `store_sprite_control_block_fields`: Calls a setup routine, then writes the caller's long and word arguments into the sprite control block at offsets 64 through 116, and stores the combined vertical position at offset 88.
- `empty_c_function`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `empty_c_function_2`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `unreached_sprite_setup_stub`: Empty unreached code path that pushes a pointer and two -1 words, calls the sprite copy and setup routines, then returns without using any result.
- `perform_file_operations`: Opens a file, seeks to offset 4, reads 32 bytes, seeks to offset 92, reads 32000 bytes, and calls a handler to close the file.
- `load_vol_cnf_entries`: Clears twenty 20-byte records in a4-relative arrays, opens VOL.CNF, reads a count and two words, then reads each record and its data into memory, closing the file.
- `open_vol_cnf_and_get_handle`: Opens VOL.CNF with mode -2, stores the returned file handle, and if valid assigns it to the global handle and returns the value at offset 4 of that handle.
- `copy_d0_to_d5`: Copies the low word of d0 into d5 and falls through to the following code.
- `open_dh0_file_and_read_length`: Opens the DH0: file via the dos library, stores the handle, reads a longword at offset 4 of the file structure, sign-extends it into d0 and closes the handle.
- `check_and_append_byte_to_file`: Looks up a file by name, and if found compares a stored word with the argument, otherwise appends a byte from the argument to the file buffer and returns a status code.
- `negate_d6_word_data_stub`: Negates the low word of d6 and copies d0 into itself; these two instructions are data reached through a pea address, not a real routine.
- `compute_screen_coords_from_slot`: Calls a helper, stores its word result at the first pointer argument, then reads a slot index, scales it by 74, adds table offsets and bias values, and writes two computed coordinates to the second and third pointer arguments.
- `init_demo_resources_and_tables`: Allocates memory blocks and loads files, sets up graphics and text pointers, clears several arrays of counters and records, and initializes the demo state before the main loop runs.
- `empty_c_function_3`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `swap_buffers_and_update_palette`: Swaps two buffer pointers, calls a blit routine, copies sixteen palette words from a selected source into the active palette, submits it, and sets the display hardware color register.
- `set_display_control_word`: Calls a subroutine, loads a pointer from offset minus thirty-two thousand seven hundred and thirty in a4, then writes the immediate value twenty-five thousand and eighty-eight to offset two hundred and fifty-six of that structure.
- `reset_all_slot_records`: Loops over two hundred and fifty-five records of thirty bytes, and for each non-empty record calls a routine with its pointer and a scaled word product, then clears the pointer and sets two words to minus one.
- `scan_slot_records_for_nonempty`: Loops a counter from zero while below two hundred and fifty-five, computing a thirty-byte stride into the a4 table and branching out when a longword entry is nonzero.
- `check_slot_marker_return_ff`: Compares the word at offset minus two from a5 with 255; if equal, sets d0 to 255, releases the a5 frame and returns, otherwise branches to the next routine.
- `store_sprite_slot_fields`: Multiplies the words at offsets eight and ten from a5, calls a routine with the product, then writes the result and several a5 words into a thirty-byte record indexed by the word at minus two from a5, sets two fields to 65535 and increments a counter.
- `allocate_sprite_slot_or_fail`: Calls a routine with the word at offset twelve from a5, multiplies the words at offsets eight and ten, calls another routine with the product, stores the result in a thirty-byte record and returns minus one if that result is zero.
- `store_sprite_entry_fields`: Uses the index at offset minus two of a5 to scale by thirty and writes four words from the a5 frame into the sprite table at a4, then increments the active sprite counter and returns zero in d0.
- `check_sprite_slot_allocated`: Reads the index argument at offset eight of a5, scales it by thirty and tests the longword in the sprite table at a4; returns minus one in d0 if empty, otherwise falls through to the allocation path.
- `free_sprite_slot_and_reinit`: Computes a sprite's width times height, frees its bitmap, clears the table entry fields, marks two words as minus one, queues a callback with the entry address and decrements the active sprite counter.
- `frag_link_move_moveq_bra`: Short code fragment that creates a stack frame in a5, then copies d4 to the stack, then loads 0 into d4, then jumps to another point in the code.
- `emit_words_from_a5_offsets_loop`: Loops d4 from zero while below the word at offset 10 of a5, passing the word at offset 8 plus d4 to a called routine, then restores d4 and returns.
- `clear_two_a4_relative_longs`: Sets up an a5 frame, clears two longwords at fixed negative offsets from a4, then releases the frame and returns.
- `free_all_list_nodes`: Walks the linked list at the a4-relative global head, saves each node's next pointer, calls the free routine with size 22 on each node, then calls the empty cleanup routine and returns.
- `insert_node_sorted_by_priority`: Scans the a4-relative list for the first node whose priority word is not less than the requested one and whose type is not 2 or 3, then allocates a 22-byte node and links it before that node.
- `check_node_matches_key`: Compares the node at -4(a5) against the key words at 8(a5) and 10(a5); returns -1 when both match, otherwise falls through to the insertion path.
- `allocate_and_link_list_node`: Calls an allocator with size 22, stores the returned pointer, copies the previous node pointer into it, writes two word fields from the stack frame, and links the new node into the list at offset -30532 of a4.
- `find_and_unlink_matching_node`: Walks the linked list at offset -30532 of a4 comparing word fields at offsets 8 and 10 against the caller's arguments, unlinks the matching node, frees it with size 22, and returns zero on success or minus one if not found.
- `reorder_list_by_priority_field`: Scans the list at offset -30532 of a4, detaches nodes matching the given word except types 2, 3 and 20, then reinserts them ordered by a priority word read from a table at offset -21930 of a4.
- `clear_two_global_longwords`: Pushes a5 frame, writes zero to two longword globals at offsets from a4, then releases the frame and returns.
- `walk_list_and_call_free`: Saves a5 frame, loads a list head from a4 offset, loops while non-null, reads next pointer, calls a routine with the node and a constant, then advances.
- `clear_globals_then_return`: Calls the routine that zeroes the two a4-relative longwords, then releases the a5 frame and returns to its caller.
- `walk_linked_list_until_null`: Walks a linked list starting from a global pointer, loading each node's next pointer into a local until a null pointer is found, then falls through to the following code.
- `allocate_and_init_list_node`: Allocates a 22-byte block, copies the caller's node pointer and two word fields into it, fills four word fields from tables indexed by a word argument, and links the new node into a global list.
- `traverse_linked_list_5`: Traverses a linked list by following pointers starting from a global variable and calls another routine if a longword at offset 20 of a structure matches a value at offset 8 of the stack frame.
- `frag_tst_bne_moveq_unlk_rts`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was not zero, then loads 0 into d0, then removes the stack frame held in a5, then returns.
- `update_structure_with_one`: Compares a 16-bit word from a structure pointed to by a5 with a value in a5, and if they match, updates a pointer and a long word in a5 and calls another routine, returning 1 if successful.
- `frag_moveq_bra`: Short code fragment that loads 0 into d0, then jumps to another point in the code.
- `execute_conditional_subroutine`: Pushes a 16-bit value from an offset of 8 relative to the frame pointer onto the stack, calls another routine, and then either branches back to the start of this routine or returns based on the status of a register.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `clear_global_list_pointer`: Sets the longword global at the a4-relative offset to zero, clearing the list head pointer, then releases the a5 frame and returns.
- `walk_list_free_nodes_loop`: Walks a linked list from a global pointer, saving each node's next pointer, calling a routine with the node and size 32, then advancing until the pointer is null.
- `call_cleanup_then_unlink_frame`: Calls a cleanup routine, then releases the a5 stack frame and returns to the caller.
- `initialize_structure_fields_2`: Traverses a linked list to find a certain node, then initializes a new node with several words from a source structure, clearing certain trailing fields to zero and swapping a pointer.
- `initialize_structure_fields`: Populates a destination structure with several words from a source structure, clearing certain trailing fields to zero and swapping a pointer.
- `search_linked_list_triple`: Iterates through a linked list to find an entry where three specific 16-bit values at offsets 6, 4, and 14 match the provided parameters, then sets a 16-bit word at offset 2 of the found structure to 65535 if a match is found.
- `frag_tst_bne_moveq_unlk_rts_2`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was not zero, then loads 255 into d0, then removes the stack frame held in a5, then returns.
- `verify_and_set_word`: Compares three 16-bit words from a structure pointed to by a5 against values in a5, and if all match, writes 65535 to an offset of that structure.
- `frag_moveq_bra_2`: Short code fragment that loads 255 into d0, then jumps to another point in the code.
- `check_collision_conditions`: Tests memory at an offset from a5, then branches if the result was not zero, loads 255 into d0, and performs several comparisons between word values from different memory locations before returning.
- `frag_tst_bne_moveq_unlk_rts_3`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was not zero, then loads 255 into d0, then removes the stack frame held in a5, then returns.
- `verify_and_check_sum`: Compares three 16-bit words from a structure pointed to by a5 against values in a5, and if they match, checks if the sum of two 16-bit words at specific offsets in that structure is non-zero.
- `frag_moveq_bra_3`: Short code fragment that loads 255 into d0, then jumps to another point in the code.
- `update_linked_list_entry`: Searches a linked list for an entry matching two 16-bit parameters at offsets 6 and 1, then writes five 16-bit values from the stack into offsets 3, 6, 26, 4, and 18 of the matching structure.
- `frag_tst_bne_moveq_unlk_rts_4`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was not zero, then loads 255 into d0, then removes the stack frame held in a5, then returns.
- `compare_and_update_structure`: Compares two words from a structure pointed to by a value at offset minus 4 of a5 with two other words at offsets 8 and 10 of a5; if they match, it copies several words from a5 to the structure in a0, then returns.
- `frag_moveq_bra_4`: Short code fragment that loads 255 into d0, then jumps to another point in the code.
- `reset_two_globals_and_return`: Clears a longword global to zero and sets a word global to minus one, then releases the a5 frame and returns.
- `free_all_list_nodes_via_dealloc`: Walks the linked list at the a4-relative global, saving each next pointer, calls the deallocation routine with tag 214 on each node, then calls the no-argument cleanup routine and returns.
- `allocate_and_init_entity_node`: Checks the entity table entry for the index argument; if free sets a flag, otherwise allocates a node, appends it to the list, copies 50 words of table data, clears 50 words and two fields, stores the table pointer and index, then returns.
- `find_and_remove_entity_by_index`: Scans the a4-relative linked list for a node whose index field matches the argument, marks its index as -1 and returns 0, or returns -1 if no match is found.
- `check_a5_minus4_flag_return_ff`: Tests the longword at offset minus four from a5; if it is zero, sets d0 to 255, then releases the a5 frame and returns.
- `compare_a5_object_word_to_arg`: Loads the pointer at a5 minus four, compares the word at its offset 212 with the word at a5 plus eight, and if equal writes 65535 there and returns zero.
- `return_ff_after_failed_word_compare`: Sets d0 to 255 and branches back to the shared exit that releases the a5 frame and returns to the caller.
- `purge_dead_212_offset_nodes`: Walks the linked list at a4-30488, and for each node whose word at offset 212 equals minus one, unlinks it and calls the cleanup routine with argument 214.
- `purge_dead_4_offset_nodes`: Walks the linked list at a4-30060, and for each node whose word at offset 4 equals minus one, unlinks it and calls the cleanup routine with argument 32.
- `reset_list_and_flag_state`: Clears the longword at a4-30274 to zero and sets the word at a4-30062 to minus one, then returns.
- `free_list_entries_with_id`: Walks the linked list at the global pointer, calling the free routine with id 214 on each node, then calls the no-argument free routine and returns.
- `append_zeroed_node_to_list`: Allocates a node with id 214, links it at the tail of the global list, zeroes two 50-word arrays and two words, then copies a table entry and increments its counter.
- `allocate_and_init_list_node_2`: Allocates a node with id 214, links it into the global list, zeroes two 50-word arrays and two words, copies a table entry, calls the init routine and increments the table counter.
- `validate_and_mark_entry`: Walks through a linked list starting at an offset from a4, compares a word value with a parameter, and marks the entry as invalid if it matches.
- `frag_tst_bne_moveq_unlk_rts_5`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was not zero, then loads 255 into d0, then removes the stack frame held in a5, then returns.
- `compare_a5_object_word_to_arg_2`: Loads the pointer at a5 minus four, compares the word at its offset 212 with the word at a5 plus eight, and if equal writes 65535 there and returns zero.
- `frag_moveq_bra_5`: Short code fragment that loads 255 into d0, then jumps to another point in the code.
- `purge_dead_entity_list`: Walks the linked list at the base pointer, and for each node whose word at offset 212 equals minus one, unlinks it and calls the removal routine with reason 214, then continues with the next node.
- `dispatch_entity_render_by_slot`: Reads the current slot index and a passed slot number to fetch entity fields from several tables, then if the entity's flag word is zero calls the render routine with its parameters, otherwise calls the alternate render path.
- `render_entity_with_flag_bits`: Pushes the entity's flag bits, coordinates and table entry onto the stack, calls the sprite draw routine, then calls the slot update routine with the current index and slot number.
- `render_sprite_with_priority`: Loads several word values from tables based on an index, performs arithmetic operations on them, and calls a blitting routine with the results when a condition is met.
- `store_screen_rect_and_derived_offsets`: Copies four word parameters into globals at offsets from a4, then computes a row-major offset from the first two and a mirrored offset from the third, storing both.
- `blit_scroll_split_screen_rows`: Reads two row pointers from a table indexed by globals, then calls the blit routine to copy split screen bands around a 200-line scroll position using a4 globals.
- `setup_blitter_parameters`: Pushes three words from a4 and a long from a5 onto the stack to call another routine, then pushes a long from a4 and a long from a5 onto the stack to call that same routine again.
- `empty_c_function_5`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `frag_link_move_ext_bra`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to d0, then sign-extends d0, then jumps to another point in the code.
- `update_table_entry_offset_4742`: Calculates an offset by shifting a word from a5 by five bits, then stores a word from a5 at that offset relative to a base address in a4 and branches to another routine.
- `write_scaled_word_to_offset`: Calculates an offset by taking a 16-bit value from a structure, extending it, and shifting it left by five, then uses this value to write a 16-bit word from another location in the same structure to a destination calculated from a base address and the scaled offset, before branching to another routine.
- `write_word_to_offset`: Calculates an offset by multiplying a word from offset 8 of a structure in a5 by 32 and adding it to a base address in a4, then stores a word from offset 12 of the structure at that location and calls another routine.
- `write_scaled_word_to_offset_2`: Calculates an offset by taking a 16-bit value from a structure, extending it, and shifting it left by five, then uses this value to write a 16-bit word from another location in the same structure to a destination calculated from a base address and the scaled offset, before branching to another routine.
- `frag_move_ext_asl_lea_bra`: Short code fragment that copies the memory at an offset from a5 to d0, then sign-extends d0, then shifts d0 left by 5, then loads the address of the memory at an offset from a4 into a0, then copies the memory at an offset from a5 to an indexed entry from a0, then jumps to another point in the code.
- `frag_move_ext_asl_lea_bra_2`: Short code fragment that copies the memory at an offset from a5 to d0, then sign-extends d0, then shifts d0 left by 5, then loads the address of the memory at an offset from a4 into a0, then copies the memory at an offset from a5 to an indexed entry from a0, then jumps to another point in the code.
- `frag_cmp_bcc_asl_move_jmp`: Short code fragment that compares d0 with 7, then branches if the carry flag is clear, then shifts d0 left by 1, then copies a location in the code to d0, then jumps to another point in the code.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `frag_link_clr_move_ext_bra`: Short code fragment that creates a stack frame in a5, then clears the memory at an offset from a5, then copies the memory at an offset from a5 to d0, then sign-extends d0, then jumps to another point in the code.
- `fetch_and_store_word`: Loads a word from offset 8 of a structure into d0, extends it to a long, shifts it left by 5, and uses the result to fetch a word from a table relative to a4, storing that word at offset -2 of the structure in a5 before branching.
- `fetch_and_store_word_alt`: Loads a word from offset 8 of a structure into d0, extends it to a long, shifts it left by 5, and uses the result to fetch a word from a table relative to a4 with a different base offset, storing that word at offset -2 of the structure in a5 before branching.
- `fetch_and_store_word_alt_2`: Loads a word from offset 8 of a structure into d0, extends it to a long, shifts it left by 5, and uses the result to fetch a word from a table relative to a4 with a different base offset, storing that word at offset -2 of the structure in a5 before branching.
- `frag_move_ext_asl_lea_bra_3`: Short code fragment that copies the memory at an offset from a5 to d0, then sign-extends d0, then shifts d0 left by 5, then loads the address of the memory at an offset from a4 into a0, then copies an indexed entry from a0 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_ext_asl_lea_bra_4`: Short code fragment that copies the memory at an offset from a5 to d0, then sign-extends d0, then shifts d0 left by 5, then loads the address of the memory at an offset from a4 into a0, then copies an indexed entry from a0 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_ext_asl_lea_bra_5`: Short code fragment that copies the memory at an offset from a5 to d0, then sign-extends d0, then shifts d0 left by 5, then loads the address of the memory at an offset from a4 into a0, then copies an indexed entry from a0 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_cmp_bcc_asl_move_jmp_2`: Short code fragment that compares d0 with 7, then branches if the carry flag is clear, then shifts d0 left by 1, then copies a location in the code to d0, then jumps to another point in the code.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `frag_link_move_ext_bra_2`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to d0, then sign-extends d0, then jumps to another point in the code.
- `add_to_table_entry`: Calculates a pointer by scaling a word from offset 8 of a structure and adding it to a base address in a4, then adds a word from offset 12 of the structure to the word at that pointer.
- `add_to_table_entry_2`: Calculates a pointer by scaling a word from offset 8 of a structure and adding it to a base address in a4, then adds a word from offset 12 of the structure to the word at that pointer.
- `add_word_to_offset`: Calculates an offset by multiplying a word from offset 8 of a structure in a5 by 32 and adding it to a base address in a4, then adds a word from offset 12 of the structure to the word at that location and calls another routine.
- `add_value_to_table_entry`: Calculates an address by scaling a 16-bit value from offset 8 of a structure in a5 and adding it to a base address in a4 minus 18236, then adds a 16-bit value from offset 12 of the structure in a5 to the memory at that address and branches.
- `add_value_to_table_entry_2`: Calculates an address by scaling a 16-bit value from offset 8 of a structure in a5 and adding it to a base address in a4 minus 18236, then adds a 16-bit value from offset 12 of the structure in a5 to the memory at that address and branches.
- `frag_move_ext_asl_lea_adda_add_bra`: Short code fragment that copies the memory at an offset from a5 to d0, then sign-extends d0, then shifts d0 left by 5, then loads the address of the memory at an offset from a4 into a0, then adds d0 to a0, then copies the memory at an offset from a5 to d0, then adds d0 to the memory at a0, then jumps to another point in the code.
- `frag_cmp_bcc_asl_move_jmp_3`: Short code fragment that compares d0 with 7, then branches if the carry flag is clear, then shifts d0 left by 1, then copies a location in the code to d0, then jumps to another point in the code.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `frag_link_move_ext_bra_3`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to d0, then sign-extends d0, then jumps to another point in the code.
- `subtract_value_from_table_entry_offset`: Calculates an address by scaling a 16-bit value from offset 8 of a structure in a5 and adding it to a base address in a4 minus 18754, then subtracts a 16-bit value from offset 12 of the structure in a5 from the memory at that address and branches.
- `subtract_value_from_table_entry_offset_2`: Calculates an address by scaling a 16-bit value from offset 8 of a structure in a5 and adding it to a base address in a4 minus 18754, then subtracts a 16-bit value from offset 12 of the structure in a5 from the memory at that address and branches.
- `subtract_word_from_offset`: Calculates an offset by multiplying a word from offset 8 of a structure in a5 by 32 and adding it to a base address in a4, then subtracts a word from offset 12 of the structure from the word at that location and calls another routine.
- `subtract_value_from_table_entry_offset_3`: Calculates an address by scaling a 16-bit value from offset 8 of a structure in a5 and adding it to a base address in a4 minus 18236, then subtracts a 16-bit value from offset 12 of the structure in a5 from the memory at that address and branches.
- `subtract_value_from_table_entry_offset_4`: Calculates an address by scaling a 16-bit value from offset 8 of a structure in a5 and adding it to a base address in a4 minus 18236, then subtracts a 16-bit value from offset 12 of the structure in a5 from the memory at that address and branches.
- `frag_move_ext_asl_lea_adda_sub_bra`: Short code fragment that copies the memory at an offset from a5 to d0, then sign-extends d0, then shifts d0 left by 5, then loads the address of the memory at an offset from a4 into a0, then adds d0 to a0, then copies the memory at an offset from a5 to d0, then subtracts d0 from the memory at a0, then jumps to another point in the code.
- `frag_cmp_bcc_asl_move_jmp_4`: Short code fragment that compares d0 with 7, then branches if the carry flag is clear, then shifts d0 left by 1, then copies a location in the code to d0, then jumps to another point in the code.
- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `frag_link_move_ext_bra_4`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to d0, then sign-extends d0, then jumps to another point in the code.
- `multiply_table_value_4742`: Calculates an offset using a 16-bit value from offset 8 of a structure in a5 and a base address in a4, then multiplies the 16-bit word at that offset by a 16-bit value from offset 12 of the structure in a5 before branching.
- `multiply_table_value_4742_2`: Calculates an offset using a 16-bit value from offset 8 of a structure in a5 and a base address in a4, then multiplies the 16-bit word at that offset by a 16-bit value from offset 12 of the structure in a5 before branching.
- `multiply_word_at_offset`: Calculates an offset by multiplying a word from offset 8 of a structure in a5 by 32 and adding it to a base address in a4, then multiplies the word at that location by a word from offset 12 of the structure and calls another routine.
- `multiply_value_in_table`: Calculates an offset by shifting a 16-bit value from a structure at offset 8 by 5 bits and adding it to a base address, then multiplies the 16-bit word at that calculated address by a 16-bit value from offset 12 of the same structure and stores the result back at that address.
- `multiply_value_in_table_2`: Calculates an offset by shifting a 16-bit value from a structure at offset 8 by 5 bits and adding it to a base address, then multiplies the 16-bit word at that calculated address by a 16-bit value from offset 12 of the same structure and stores the result back at that address.
- `frag_move_ext_asl_lea_adda_muls_bra`: Short code fragment that copies the memory at an offset from a5 to d0, then sign-extends d0, then shifts d0 left by 5, then loads the address of the memory at an offset from a4 into a0, then adds d0 to a0, then copies the memory at a0 to d0, then multiplies d0 by the memory at an offset from a5 (signed), then copies d0 to the memory at a0, then jumps to another point in the code.
- `frag_cmp_bcc_asl_move_jmp_5`: Short code fragment that compares d0 with 7, then branches if the carry flag is clear, then shifts d0 left by 1, then copies a location in the code to d0, then jumps to another point in the code.
- `function_epilogue_6`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `frag_link_move_ext_bra_5`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to d0, then sign-extends d0, then jumps to another point in the code.
- `divide_table_value_4742`: Calculates an offset using a 16-bit value from offset 8 of a structure in a5 and a base address in a4, then divides the 16-bit word at that offset by a 16-bit value from offset 12 of the structure in a5 before branching.
- `divide_table_value_4742_2`: Calculates an offset using a 16-bit value from offset 8 of a structure in a5 and a base address in a4, then divides the 16-bit word at that offset by a 16-bit value from offset 12 of the structure in a5 before branching.
- `divide_word_at_offset`: Calculates an offset by multiplying a word from offset 8 of a structure in a5 by 32 and adding it to a base address in a4, then divides the word at that location by a word from offset 12 of the structure and calls another routine.
- `divide_table_entry`: Calculates an offset by shifting a 16-bit value from a structure at offset 8 by 5 bits and adding it to a base address, then divides the 16-bit value at that calculated address by a 16-bit value from the structure at offset 12 and stores the result back at the same address before branching to a previous instruction.
- `divide_table_entry_2`: Calculates an offset by shifting a 16-bit value from a structure at offset 8 by 5 bits and adding it to a base address, then divides the 16-bit value at that calculated address by a 16-bit value from the structure at offset 12 and stores the result back at the same address before branching to a previous instruction.
- `frag_move_ext_asl_lea_adda_divs_bra`: Short code fragment that copies the memory at an offset from a5 to d0, then sign-extends d0, then shifts d0 left by 5, then loads the address of the memory at an offset from a4 into a0, then adds d0 to a0, then copies the memory at a0 to d0, then sign-extends d0, then divides d0 by the memory at an offset from a5 (signed), then copies d0 to the memory at a0, then jumps to another point in the code.
- `frag_cmp_bcc_asl_move_jmp_6`: Short code fragment that compares d0 with 7, then branches if the carry flag is clear, then shifts d0 left by 1, then copies a location in the code to d0, then jumps to another point in the code.
- `function_epilogue_7`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `update_priority_table`: Writes word values to a table at an offset from a4 using an index, then calls another routine to reorder a list by priority field.
- `frag_link_clr_move_ext_bra_2`: Short code fragment that creates a stack frame in a5, then clears the memory at an offset from a5, then copies the memory at an offset from a5 to d0, then sign-extends d0, then jumps to another point in the code.
- `update_status_flags_via_table_lookup`: Calculates an index into a table using a 16-bit value from an offset in a structure, then compares the table entry to a value at offset 12 of that structure to set bit 0, bit 1, or bit 2 of a status byte at offset -1 of the structure.
- `compare_and_set_flags_1`: Compares a word value from a table with a parameter, sets bits in a byte based on comparison results, and branches to a common exit point.
- `update_condition_flags`: Reads a value from a table using an index from a global structure, compares it with another value from the same structure, and sets specific bits in a byte flag field based on the comparison results.
- `check_conditions_and_set_bits`: Reads a value from a table using an index from a global structure, compares it with another value from the same structure, and sets specific bits in a byte field of the structure based on the comparison results.
- `frag_cmp_bcc_asl_move_jmp_7`: Short code fragment that compares d0 with 7, then branches if the carry flag is clear, then shifts d0 left by 1, then copies a location in the code to d0, then jumps to another point in the code.
- `function_epilogue_8`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `check_coordinate_overlap`: Loads several words from a table using offsets derived from a5, performs arithmetic on them, and compares the results against various bounds to return 1 or 0.
- `frag_moveq_bra_6`: Short code fragment that loads 0 into d0, then jumps to another point in the code.
- `scan_columns_for_target_tile`: Adds per-column offsets to a base position, scans a width of columns calling the tile lookup, increments a hit counter per tile and returns 1 if the target tile is found.
- `read_4bitplane_pixel_sequential`: Reads four consecutive words from a bitplane buffer at an offset computed from x, y and row stride, tests one bit per word and returns a 4-bit pixel value in d0.
- `test_bit_in_table`: Computes an index from the low word of the first parameter, a second parameter and the high word of the third parameter, then reads a 16-bit value from a table at that index.
- `read_4bitplane_pixel_strided`: Reads four words spaced 8000 bytes apart from a bitplane buffer at an offset computed from x, y and row stride, tests one bit per word and returns a 4-bit pixel value in d0.
- `demo_main_loop_setup_and_run`: Initializes many game state variables and text buffers, then runs the main demo loop calling setup, input, update and rendering routines until exit.
- `zero_word_data_at_35f6`: This single zero word decodes as ori.b #0,d0 but is zero-filled data referenced by address, not executable code.
- `zero_filled_data_word_at_35fa`: Contains a single zero word that decodes as an ori.b immediate instruction; it is zero-filled data referenced by address, not executable code.
- `wait_for_byte_33_and_call_sequence`: Polls the byte pointed to by the a4-relative pointer until it equals and then differs from 51, calling several subroutines, then returns the word at -2(a5) in d0.
- `update_entity_list_by_type`: Walks the linked entity list at the a4 base, dispatching type 0, 2, 3 and 4 entries to sprite, sound and animation calls while pushing their position and frame fields as arguments.
- `draw_entity_sprites_with_flags`: Iterates the entity list, allocates a sprite buffer for type 5 and matching type 21 entries, then draws each with position offsets and releases the buffer.
- `draw_entity_sprites_with_bit_flags`: Iterates the entity list, allocates a sprite buffer for type 5 and matching type 21 entries, then draws each with position offsets and four low flag bits.
- `walk_entity_list_and_dispatch`: Walks a linked list of entity records starting from a global pointer, calling the per-entity update routine for each record whose word field is not minus one.
- `process_text_display_loop`: Walks through a linked list of text entries, calls functions to set up display text, render it, wait for mouse input, and play intro sequence for each entry.
- `function_epilogue_9`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `update_entity_animation_and_collision`: Advances an entity's animation frame, looks up sprite offsets and movement data, issues draw calls, and tests directional collision flags, clearing global input flags on hits.
- `compute_entity_direction_code`: Reads the entity's two direction words at offsets 22 and 20 and returns a code from zero to four selecting the facing direction.
- `apply_sprite_frame_offsets_to_entity`: Reads a sprite frame index and entity pointer from the stack frame, computes a frame record, calls a collision check, and adds frame deltas to entity position and velocity fields, returning zero or one.
- `set_entity_direction_from_offsets`: Clears two direction words in the entity structure, then compares signed offset arguments against thresholds to set each direction word to one or two.
- `walk_entity_list_and_process_active`: Iterates a linked list from a global pointer, saving the next link, and calls the processing routine for each node whose field at offset 212 is not minus one.
- `walk_object_list_and_dispatch_active`: Walks a linked list from a global pointer, saving each next pointer, and calls the dispatch routine for every node whose word at offset 212 is not minus one.
- `read_script_byte_and_dispatch_opcode`: Reads a byte from the script pointer at offset 208 of the object, advances the script index, and jumps through a word table to handle the opcode, setting a flag when a global word is nonzero.
- `decode_script_data`: Reads four bytes from a buffer and stores them as three 16-bit values in a local structure, then calls another routine with one of the values and returns.
- `read_script_bytes`: Reads three bytes from a buffer and stores them at specific offsets in a local structure, then performs a lookup operation using the second byte as an index.
- `read_script_bytes_2`: Reads three bytes from a buffer at a specified offset, stores them into global variables, then calls another routine with a value from those variables.
- `read_script_bytes_3`: Reads three bytes from a buffer and stores them at specific offsets in a local structure, then calls another routine with values from the structure and updates a global variable with a result.
- `load_script_values`: Reads four bytes from a buffer and stores them as three 16-bit values in a local structure, then calls another routine with one of the values and returns.
- `unpack_script_data`: Reads four bytes from a buffer and unpacks them into three 16-bit values stored at specific offsets in a local structure.
- `load_script_data`: Reads four bytes from a buffer and stores them as three 16-bit values in a local structure.
- `load_script_values_2`: Reads four bytes from a buffer and stores them as three 16-bit values in a local structure.
- `load_script_values_3`: Reads four bytes from a buffer and stores them as three 16-bit values in local memory, then calls another routine with one of the values and stores the result in a global structure.
- `decode_script_values`: Reads multiple bytes from a buffer using an index, combines them into word values, stores the results at specific offsets in a data structure, and then calls another routine with some of those values.
- `load_script_values_4`: Loads multiple script values from a buffer into global variables, processing bytes in sequence to construct word-sized values and then calling another routine with some of those values.
- `read_script_data`: Reads multiple bytes from a buffer and organizes them into word-sized values stored at specific offsets in a global structure.
- `process_script_opcode_2`: Reads script bytes from a buffer, processes opcodes based on their values, and manages a global counter and status flag.
- `frag_addq_moveq_move_jsr_bra`: Short code fragment that adds 1 to d4, then loads 0 into d1, then copies an indexed entry from a2 to d1, then copies d1 to the memory at an offset from a5, then copies the memory at an offset from a5 to the stack, then calls find_and_remove_entity_by_index, then adds 2 to a7, then jumps to another point in the code.
- `process_script_opcode`: Reads script bytes from a buffer, processes opcodes based on their values, and manages a global counter and status flag.
- `scan_script_for_bytecode_offsets`: Clears fifty words in the output buffer to minus one, then walks the script bytes, advancing by each opcode's length and recording offsets for opcode 30 entries.
- `decode_script_command`: Reads and interprets script command bytes from a buffer, extracting word-sized values and storing them in a global structure at specific offsets.
- `decode_script_command_2`: Reads bytes from a buffer and stores them as words in a global structure, advancing a counter through the buffer.
- `decode_script_header`: Reads and interprets script data from a buffer, storing decoded values into a global structure at specific offsets.
- `decode_script_words`: Reads bytes from a buffer and assembles them into words stored in a global structure, advancing a counter through the buffer.
- `decode_buffer_entries`: Reads bytes from a buffer and stores them as words in global variables, with conditional logic based on the values read.
- `load_and_store_word`: Reads two bytes from a buffer through indexed addressing, combines them into a word with the high byte shifted left by eight bits, adds the low byte to it, and stores the resulting word at a fixed offset from a register.
- `decode_buffer_entry`: Reads bytes from a buffer using an index, stores them as words in global variables, and handles different data formats based on the first byte's value.
- `load_and_store_word_2`: Reads two bytes from a buffer through indexed addressing, combines them into a word with the high byte shifted left by eight bits, adds the low byte to it, and stores the resulting word at a fixed offset from a register.
- `decode_script_words_2`: Reads pairs of bytes from a buffer and stores them as words in a global structure, advancing a counter through the buffer.
- `decode_script_words_3`: Reads pairs of bytes from a buffer and stores them as words in a global structure, advancing a counter through the buffer.
- `frag_move_addq_moveq_bra`: Short code fragment that copies d4 to d0, then adds 1 to d4, then loads 0 into d1, then copies an indexed entry from a2 to d1, then copies d1 to the memory at an offset from a5, then jumps to another point in the code.
- `update_script_pointer`: Reads a byte from a buffer using an index from a global variable, stores it in another global variable, then writes the index back to a table.
- `frag_move_addq_moveq_bra_2`: Short code fragment that copies d4 to d0, then adds 1 to d4, then loads 0 into d1, then copies an indexed entry from a2 to d1, then copies d1 to the memory at an offset from a5, then jumps to another point in the code.
- `decode_script_bytes`: Reads bytes from a buffer and stores them as words in a global structure, advancing a counter through the buffer.
- `parse_command_sequence`: Reads bytes from a buffer using an index, updates the index based on command values, and handles special cases like string termination and conditional jumps.
- `decode_data_fragment`: Reads and decodes bytes from a buffer using a counter, stores decoded values into global variables at specific offsets, and updates the counter for subsequent operations.
- `decode_pattern_data`: Reads bytes from a buffer using an index, stores them as 16-bit values at specific offsets in a structure, then increments the index and branches to another routine.
- `decode_data_fragment_2`: Reads and decodes bytes from a buffer using a counter, stores decoded values into a structure at offset -94 from a pointer, then branches to another routine.
- `decode_sprite_data`: Reads and decodes sprite-related data from a buffer, storing 16-bit values at specific offsets in a global structure based on a lookup table.
- `decode_command_sequence`: Reads bytes from a buffer and stores them as 16-bit words at specific offsets in a structure, handling different command types based on initial values.
- `load_word_pair`: Reads two bytes from a buffer, combines them into a 16-bit word in big-endian order, and stores the result at a specific offset in a structure.
- `decode_coordinate_pair_2`: Reads two bytes from a buffer, combines them into a 16-bit value, and stores the result at a specific offset in a structure.
- `decode_coordinate_pair`: Reads two bytes from a buffer, combines them into a 16-bit value, and stores the result at a specific offset in a structure.
- `decode_word_pair`: Reads two bytes from a buffer, combines them into a 16-bit word with the second byte as the high byte, and stores the result at a fixed offset from a pointer.
- `load_word_pairs`: Reads pairs of bytes from a buffer and stores them as 16-bit words in a global structure, incrementing an index register through each operation.
- `frag_move_addq_moveq_bra_3`: Short code fragment that copies d4 to d0, then adds 1 to d4, then loads 0 into d1, then copies an indexed entry from a2 to d1, then copies d1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_addq_moveq_bra_4`: Short code fragment that copies d4 to d0, then adds 1 to d4, then loads 0 into d1, then copies an indexed entry from a2 to d1, then copies d1 to the memory at an offset from a5, then jumps to another point in the code.
- `decode_instruction`: Reads bytes from a buffer and writes 16-bit values to specific offsets in a data structure based on a control byte.
- `function_epilogue_10`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `dispatch_jump_table_entry`: Compares a longword in d0 to a constant, and if it is not equal, shifts d0 left by one, fetches a word from a table using the modified d0 as an index, and jumps to the resulting address.
- `frag_cmp_ble_move_bra`: Short code fragment that compares d4 with the memory at an offset from a5, then branches if the comparison was less or equal, then copies 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_moveq_bra_7`: Short code fragment that loads 255 into d0, then jumps to another point in the code.
- `compare_word_fields`: Compares two 16-bit values from a structure in a6 and sets bits in a local byte based on whether the values are equal, or if one is less than or greater than the other.
- `empty_c_function_6`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `blit_masked_span_with_plane_masks`: Clips a horizontal span against the 160-pixel playfield, builds rotated plane masks from four source words and the four plane-enable flags, then merges them into the destination bitplanes at a1.
- `restore_all_registers_and_unlink_frame`: Skips a zero word, adds four to the stack pointer, restores d0-d7 and a0-a6 from the stack, releases the a5 frame and returns to the caller.
- `blit_span_planes_loop`: Clips a span to the playfield, then loops over rows writing rotated plane masks and source words into four interleaved bitplanes at a1, advancing a0 and a1 each row.
- `restore_registers_skip_word_and_return`: Discards a zero word, advances the stack pointer by four, pops d0-d7 and a0-a6, releases the a5 frame and returns to the caller.
- `blit_masked_sprite_columns_to_bitplanes`: Clips a sprite rectangle against screen bounds, then for each column reads source words, rotates them by a bit offset and merges masked bits into four interleaved bitplane rows at offsets 8000, 16000 and 24000 from the destination pointers.
- `restore_all_regs_and_unlink_frame`: Adds four to the stack pointer, pops d0 through d7 and a0 through a6 from the stack, releases the a5 frame and returns to the caller.
- `blit_masked_sprite_columns_to_bitplanes_2`: Clips a sprite rectangle against the 160-pixel screen, then for each row reads source words, rotates and inverts them by the low nibble of the flags, and ANDs the mask into four interleaved bitplanes at offsets 8000, 16000 and 24000.
- `pop_saved_registers_and_return`: Skips four bytes on the stack, restores d0 through d7 and a0 through a6 from the stack, then releases the a5 frame and returns.
- `push_blit_params_and_call_blitter_setup`: Builds a fourteen-word parameter block on the stack with fixed blitter values, the two long arguments from the caller's frame, then calls the blitter setup routine and discards the arguments.
- `init_four_plane_blit_offsets`: Clears fields in the object pointed to by the a4 global, stores two long parameters at offsets 80 and 84, sets plane size and control words, then calls the blit routine four times with source offsets 0, 8000, 16000 and 24000.
- `draw_four_plane_rectangles`: Pushes identical rectangle parameters and four destination pointers spaced 8000 bytes apart onto the stack, calling the drawing routine four times to cover all four bitplanes.
- `empty_c_function_4`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `blit_four_planes_if_moved`: Gets a base pointer, builds four plane masks from flag bits, and if the two coordinate pairs differ calls the blit routine four times at offsets 0, 8000, 16000 and 24000.
- `draw_four_band_rect_with_flags`: Computes tile-aligned rectangle bounds from four word arguments, builds four blitter fill records at offsets 0, 8000, 16000 and 24000 with colors chosen by flag bits, then calls the rectangle drawer and a final helper.
- `draw_single_band_rect_at_base`: Computes tile-aligned rectangle bounds, adds the base pointer from a4-relative memory plus 32000, selects one fill color from a flag word and calls the rectangle drawer once.
- `draw_single_band_rect_at_offset`: Computes tile-aligned rectangle bounds, adds the caller-supplied long offset plus 32000, selects one fill color from a flag word and calls the rectangle drawer once.
- `render_text_block_with_kerning`: Reads a text string from a font table, computes line spacing and character widths, then draws each glyph into the bitplane buffers at the given screen coordinates.
- `measure_text_line_max_width`: Scans the string at a2 until a null byte, summing per-character widths from the font table and returning the widest space- or pipe-delimited segment in d0.
- `mask_glyph_rows_into_bitplanes`: For eight rows, reads words from the glyph source at a0, rotates by the low nibble of d0, inverts and ANDs them into the destination bitplane at a1.
- `parse_text_into_wrapped_lines`: Reads characters from the string pointer at 8(a5), tracks line width in d5 and line count in d4, uses the byte table at a4-32201 for character widths, wraps at spaces or the pipe character, and stores the resulting column and row values through the three output pointers.
- `find_or_insert_sorted_list_node`: Walks the linked list at a4-30532 comparing each node's priority word against the priority of the entry indexed by the argument, stops at nodes of type 2 or 3, and returns the matching node or inserts a new type-20 node.
- `match_list_node_by_id_and_type`: Checks the node pointer at -4(a5) for a matching id word at offset 8, type 20 at offset 10 and value at offset 12, returning minus one when all match, otherwise falling through to the insertion path.
- `allocate_and_link_16_byte_node`: Calls the allocator with size 22, stores the returned pointer, copies the caller's pointer into the new node, fills fields at offsets 8 to 18 from arguments and constants, then links the node into the list at a4-relative base.
- `traverse_linked_list_match_20`: Traverses a linked list starting from a pointer derived from a4, comparing values at offsets 8 and 12 of the list elements with values in a5, and updates the list if a match with the constant 20 is found.
- `frag_tst_bne_moveq_unlk_rts_6`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was not zero, then loads 255 into d0, then removes the stack frame held in a5, then returns.
- `validate_and_update_structure`: Compares two words from a structure pointed to by a5 with values in a5, and if they match and a third word is 20, copies the structure to a new location, updates a pointer, and calls another routine.
- `frag_moveq_bra_8`: Short code fragment that loads 255 into d0, then jumps to another point in the code.
- `process_structure_data`: Reads a word value from a table using a scaled index, stores it at offset -14 of a structure in a5, then initializes a pointer chain by setting the pointer at offset -4 to point to a table entry and the pointer at offset -8 to point to the same table entry.
- `validate_structure_data`: Checks if a pointer at offset -4 of a structure in a5 is non-zero, then compares word values at offsets 8 and 12 of the pointed-to structure with word values at offsets 8 and 10 of the structure in a5, and verifies that the word at offset 10 of the pointed-to structure is 21; if all conditions are met, it returns -1, otherwise it returns.
- `update_structure_data`: Calls another routine, stores the result in a structure, swaps two pointers, and writes word values from a table into offsets 8, 10, 12, 14, 16, and 18 of the structure, specifically setting offset 10 to 21 and clearing offsets 14, 16, and 18.
- `traverse_linked_list_match_21`: Traverses a linked list starting from a pointer derived from a4, comparing values at offsets 8 and 12 of the list elements with values in a5, and updates the list if a match with the constant 21 is found.
- `frag_tst_bne_moveq_unlk_rts_7`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was not zero, then loads 255 into d0, then removes the stack frame held in a5, then returns.
- `validate_and_update_structure_alt`: Compares two words from a structure pointed to by a5 with values in a5, and if they match and a third word is 21, copies the structure to a new location, updates a pointer, and calls another routine.
- `frag_moveq_bra_9`: Short code fragment that loads 255 into d0, then jumps to another point in the code.
- `walk_linked_list_until_null_2`: Walks a linked list starting from a global pointer, loading each node's next pointer into a local until a null pointer is found, then falls through to the following code.
- `update_structure_extended`: Calls another routine, stores the result in a structure, swaps two pointers, and writes word values from a table into offsets 8, 10, 12, 14, 16, and 18 of the structure, specifically setting offset 10 to 2.
- `initialize_pointer_chain`: Sets up a pointer chain by loading an address from a table into a5's offset -4, then copying that value to offset -8.
- `update_structure_minimal`: Calls another routine, stores the result in a structure, swaps two pointers, and writes word values from a table into offsets 8 and 10 of the structure, specifically setting offset 10 to 3.
- `render_wrapped_text_block`: Measures a null-terminated string using a character width table, computes a centered box height capped at 300, draws the box and each wrapped line of glyphs into the screen buffers, and returns when the string ends.
- `scale_and_clamp_fields`: The routine doubles several fields of the two 32-bit parameters and then computes three derived values from the first parameter using nibble extraction and clamping logic with the second parameter, updating intermediate variables accordingly.
- `fill_sprite_table_with_ff_and_clear_flag`: Calls a routine sixteen times per row for sixteen rows to fill the sprite table at offset -2350 from a4 with returned words, then frees two pointers, sets the flag at -32224 to one and returns.
- `animate_sprite_rows_from_frame_table`: Loops sixteen rows, reading words from either the base table or a frame-selected table at -2834 from a4, passing them with negated row values to a routine, storing results at -2350, then clears the flag at -32224.
- `copy_sprite_range_from_table`: Reads start and end indices from the stack frame, loops over that range, fetches words from the table at -2382 from a4, passes them with three stack arguments to a routine and stores results at -2350.
- `load_word_from_table_at_index_c`: Compares the word at offset twelve of the a5 frame with one, and if equal loads d5 from the word table at a4 minus 2350 indexed by the word at offset ten, then copies that index into d4 and branches away.
- `shift_word_table_down_and_store_d5`: Copies each word of the a4-relative table down one slot while d4 stays above the frame word at offset eight, then stores d5 at that index and branches to the caller's continuation.
- `load_word_from_table_at_index_eight`: Compares the word at offset twelve of the a5 frame with two, and if equal loads d5 from the word table at a4 minus 2350 indexed by the word at offset eight, then copies that index into d4 and branches away.
- `shift_word_array_left_by_one`: Copies each word from the array at offset -2350 in a4 one slot lower, incrementing d4 until it reaches the count at offset 10 in a5, then stores d5 at the end slot and branches onward.
- `load_count_word_into_d4`: Loads the word at offset 8 in a5 into d4 and branches to the shared loop tail, setting up the counter for the following array copy.
- `copy_counted_words_then_call`: Copies words from the array at offset -2382 in a4 into the array at offset -2350 while d4 is at most the count at offset 10 in a5, then pushes the destination, calls a routine, restores d4-d5 and returns.
- `reset_entity_table_and_open_database`: Clears 255 entity records of 30 bytes each in the table pointed to by a4-relative memory, resets two counters, then closes any open database file and opens the named database, reading width and height and allocating the record buffer.
- `clear_entity_table_and_close_database`: Clears 255 entity records of 30 bytes each in the table pointed to by a4-relative memory, then if a database file handle is open, closes it and marks the handle invalid.
- `scatter_word_streams`: Calculates offsets based on a word from a5, then uses a loop to copy four 16-bit words from a source pointer to four different destination pointers in a structure in a4.
- `scatter_four_word_streams`: Reads four consecutive 16-bit words from a source pointer and writes each to the next slot of four separate destination pointers, repeating for the count held in the stack frame.
- `find_entity_by_name_string`: If no database is open returns minus one; otherwise uppercases the caller's string in place, then scans up to 255 entity records comparing each against the string and returns the matching index or minus one.
- `find_object_by_excluding_type`: Scans the object table for an entry whose type field differs from the argument, then tests each of its sub-entries via a helper and returns the matching index or minus one.
- `find_object_by_matching_type`: Scans the object table for an entry whose type field equals the argument, then tests each of its sub-entries via a helper and returns the matching index or minus one.
- `lookup_object_with_config_fallback`: Looks up an object by name, tries matching and excluding type searches, and on failure formats a not-found message, sets up display colors and returns minus one.
- `validate_pointer_and_clamp_value`: Checks the sign of a value retrieved from a pointer and, if certain conditions are met, calculates a new address or returns a maximum unsigned value.
- `resolve_pointer_value`: Retrieves a value from a pointer and stores it in a memory location.
- `frag_moveq_bra_10`: Short code fragment that loads 255 into d0, then jumps to another point in the code.
- `retrieve_and_clamp_value`: Retrieves a value from a pointer, updates a memory location, and clamps the result to a maximum value if it is negative.
- `frag_moveq_bra_11`: Short code fragment that loads 255 into d0, then jumps to another point in the code.
- `frag_moveq_bra_12`: Short code fragment that loads 255 into d0, then jumps to another point in the code.
- `set_sprite_xy_from_entity`: Looks up an entity record by index times thirty bytes, then calls the graphics routines to set its horizontal and vertical screen coordinates from the two arguments.
- `copy_bytes_and_advance_source`: The routine copies a specified number of bytes from a source buffer whose address is stored in a global variable to a destination buffer, then updates the stored source pointer to the next byte after the copied data.
- `fetch_table_entry_data_2`: Retrieves two 16-bit values from a table using an index multiplied by 30 and stores the result in a structure at offset 8 of a5, otherwise it returns.
- `fetch_table_entry_data`: Calculates an offset into a table using a value in d4 multiplied by 30, retrieves two 16-bit values from that table entry, and stores them into a structure pointed to by a5.
- `process_structure_entry`: Updates structure data by adding table values and performs conditional operations based on string comparisons, including sprite position updates and buffer decompression.
- `update_structure_loop_2`: Processes a structure by adding values from a table, storing results at specific offsets, and performing conditional updates based on string comparisons.
- `calculate_and_store_product_2`: Calculates a 16-bit product of two values from memory, extends it to 32 bits, and stores the result at an offset in a5.
- `update_structure_loop`: Adds two values from the structure in a5 and stores the result at offset 38, then enters a loop that performs several table updates using a multiplier of 30 and calls two different routines before incrementing d4 and comparing it to a value at offset 44 of the structure in a5.
- `calculate_and_store_product`: Multiplies two words from a table at a4, sign-extends the result, stores it at offset 4 of the structure in a5, clears d4, and branches to another routine.
- `check_and_report_allocation`: Checks for allocation delta and reports it when a specific condition is met, then returns a value based on the check result.
- `update_table_entries`: Calculates an offset using d5, pushes a long word from a table at a4 onto the stack, calls another routine, then updates two words in the table at a4 using values from a5, and finally calls another routine with a calculated address and the pointer from a5.
- `load_iff_palette_and_set_colors`: Opens a file with mode value, reads two words as width and height, multiplies them, reads that many bytes into the given buffer, then closes the file.
- `lzss_decompress_to_buffer`: Reads compressed data from the stream at a0 and writes decompressed bytes backwards into the buffer ending at a1, using bit flags from d0 and a checksum in d5, then restores all registers and returns.
- `refill_bit_buffer_with_checksum`: Pops the next longword from a0, xors it into d5, and rotates it right through the carry to supply fresh bits in d0, returning with carry set if the stream is exhausted.
- `shift_bits_across_words`: The routine shifts a 32-bit value right by one bit repeatedly for a given count, refilling from the next word in a pointer when the value becomes zero.
- `clear_50_slot_object_table`: Loops over 50 entries of 106-byte records, freeing each non-null object pointer and clearing its pointer and word fields, then opens a file and processes its records.
- `load_and_apply_32byte_record_table`: Opens a file, reads a count and 32-byte records, skips entries marked as terminator, writes each record to the file, then processes the loaded records.
- `clear_255_slot_14byte_table`: Loops over 255 entries of 14-byte records, freeing each non-null pointer and clearing its pointer and word fields, then opens a file and reads records.
- `load_and_play_sound_slots`: Clears the 255-entry sound slot table, then loads a sound bank from the resource named by the caller, plays each slot's sample through the audio routines and frees the bank.
- `update_four_channel_sound_slots`: Checks four channel-active flags in a4-relative memory and for each active one stops the old sample, rebuilds its slot entry and restarts playback with the channel's volume.
- `zero_fill_data_table`: This is a single zero word that decodes as ori.b #0,d0; it is a zero-filled data byte referenced by address, not executable code.
- `build_and_show_volume_prompt`: Stores the passed volume value, formats the volume and drive text into stack buffers, then loops calling the input and display routines until the user confirms or cancels.
- `poll_mouse_until_button_release`: Repeatedly calls the input polling routine with stack result words, checking the button flag and waiting until the mouse button is released before returning.
- `setup_screen_and_play_intro`: Calls display setup routines, copies screen pointers, configures a large copper or blit list with dimensions and pointers, then restores the display and returns.
- `apply_weapon_slot_and_update_offsets`: Saves d4, compares the requested slot with the cached one, adjusts two global offsets by the difference of the slot's stored values, copies sixteen pairs of words into the object at the pointer, clears two words and calls two helpers.
- `reset_weapon_slot_to_first_entry`: Copies the first slot's two words into the cached values, writes two marker words into the object, fills sixteen pairs of words from the first slot, clears two words and resets the cached slot index to zero.
- `install_vblank_interrupt_handler`: Saves all registers, stores a4 in a global, disables the vertical blank interrupt, saves the old level 3 vector and installs a new handler, then re-enables the interrupt.
- `install_vblank_handler_and_enable_dma`: Saves all registers, enables the vertical blank interrupt via INTENA, stores the address of the routine at the program counter offset into the level 3 vector, then enables DMA and returns.
- `zero_filled_data_area`: A single zero word that decodes as ori.b #0,d0; this is zero-filled data referenced by address, not executable code.
- `level3_interrupt_dispatch`: Saves d0 and status, reads INTREQR, and if the vertical blank bit is set it swaps in a4, calls the handler pointed to by the stored vector, restores state and jumps to the old vector.
- `read_joy0dat_mouse_delta`: Saves registers, reads JOY0DAT mouse counters, extracts vertical and horizontal bytes, subtracts previous values stored in a4-relative memory, wraps deltas past 128, and accumulates them into the mouse position words.
- `blitter_line_draw_setup`: Reads line endpoints and color from the stack, computes blitter line registers including octant table lookup, writes BLTCON0/1, BLTAMOD/BMOD/CMOD/DMOD, BLTAPTH/DPTH, BLTSIZE and BLTADAT, then waits for DMACONR blitter busy to clear.
- `copy_cstring`: Copies a null-terminated byte string from a source pointer to a destination pointer, byte by certainly, and terminates the destination with a zero byte.
- `match_string_against_list`: Walks a linked list of entries from a global structure, copies each entry's string via the string copy routine and compares it with the argument, returning one when a match is found or zero otherwise.
- `find_trackdisk_device`: Calls the exec library to locate the trackdisk.device and extracts a value from a device structure, returning it combined with an input register.
- `open_trackdisk_device_and_init`: Calls a routine with the string at offset 10 of the frame and a constant, stores the result, and if non-null passes it to another routine, returning zero on success or -1 on failure.
- `traverse_and_increment_counter`: Traverses a linked list while checking a bitmask and increments a local counter until it reaches a certain value.
- `update_state_and_counter`: Updates a memory location with a value from a routine and checks a bitmask to either store a high-word or a constant.
- `update_screen_and_counter`: Updates a screen state and increments a counter until it reaches a threshold, then performs rendering and input handling operations.
- `traverse_linked_list_and_extract`: Traverses a linked list while checking a condition and extracting a high-word or a value from a register into a local variable.
- `update_pointer_and_extract_high_word`: Stores a value from another routine into a memory location and updates a nearby or related memory location with either a high-word or a constant value based on a bitmask check, repeating until a certain condition is met.
- `extract_high_word_and_update_pointer`: Extracts the high word from a memory location and updates a pointer or a global variable based on a bitmask check.
- `extract_and_process_device_data`: Extracts high word data from memory, processes it through a device function, and updates flags based on the results.
- `extract_and_verify_bits`: Extracts a high-word value from a memory location and repeatedly calls another routine, updating a memory location with a new value and checking certain bits.
- `frag_link_movem_tst_beq_jsr_bra`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then tests the memory at an offset from a4, then branches if the last result was zero, then calls another routine, then tests the memory at an offset from a4, then branches if the last result was zero, then jumps to another point in the code.
- `load_entity_config`: Loads entity configuration data using a lookup table index, updates global variables with decompression parameters, and manages memory allocation for sprite data based on the loaded configuration.
- `update_entity_data`: Loads entity properties from a table using an index, updates a global counter with a calculated value, and conditionally allocates memory based on that counter.
- `frag_move_addq_jsr_tst_bne_bra`: Short code fragment that copies the memory at an offset from a4 to d0, then adds 8 to d0, then copies d0 to the stack, then calls allocate_memory_with_retry_and_report, then adds 4 to a7, then copies d0 to the memory at an offset from a4, then tests the memory at an offset from a4, then branches if the last result was not zero, then jumps to another point in the code.
- `decompress_and_render_sprite`: Checks a condition and if true, calls sprite rendering functions with specific parameters, then performs decompression operations.
- `frag_move_jsr_addq_add_clr_moveq_bra`: Short code fragment that copies the memory at an offset from a4 to the stack, then copies d4 to the stack, then calls set_sprite_xy_from_entity, then adds 6 to a7, then copies the memory at an offset from a4 to d0, then adds 20 to d0, then copies d0 to the memory at an offset from a5, then clears the memory at an offset from a5, then loads 0 into d4, then jumps to another point in the code.
- `manage_memory_and_report`: Manages memory allocation for multiple entries, processes string data, and reports allocation deltas when conditions are met.
- `frag_move_bra`: Short code fragment that copies 1 to the memory at an offset from a4, then jumps to another point in the code.
- `validate_and_fetch_pointer_2`: Calls a routine, stores the result in a structure, and if the result is not zero, sets the register to a negative one; otherwise it returns.
- `execute_indirect_call`: Calls a routine with a value from offset 8 of a structure in a5, and if the result is zero, calls another routine with a value from offset -4 and a constant, otherwise it calls another routine using the result and the value from offset -4.
- `update_pointer_from_table`: Passes two values from a structure or array to another routine, then updates a pointer in a structure using a value loaded from a table offset.
- `frag_link_move_pea_jsr_addq_clr_bra`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to the stack, then pushes the address of the memory at an offset from a5 onto the stack, then calls copy_string_return_destination, then adds 8 to a7, then clears the memory at an offset from a5, then jumps to another point in the code.
- `process_data_buffer`: Processes a data buffer by updating its contents based on index values, calculating string lengths, and managing memory allocation for data reading operations.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `calculate_and_allocate`: Calculates a memory size based on a table lookup and offset, allocates that memory, and stores the result pointers to two locations.
- `frag_moveq_bra_13`: Short code fragment that loads 0 into d0, then jumps to another point in the code.
- `read_and_seek_file_data`: Performs file seeking and reading operations using calculated offsets and parameters from the stack.
- `copy_and_update_scroll_state`: The routine copies a block of 32-bit words from a source pointer into a destination word buffer when a flag is clear, then updates several global variables that hold scroll-related state, including a base offset, a pointer to a word table, a pointer to a word buffer and a signed index.
- `load_and_play_stealth_demo_files`: Opens the demo file, allocates buffers, reads and plays fifteen chunked data blocks through the dos file handle, then marks the load-complete flag and returns.
- `examine_and_lock_file`: Allocates two hundred bytes of memory, uses a library to examine a file, and if successful, uses another library to lock the file, read an attribute from the file info, and unlock it before freeing the memory.
- `save_regs_set_flag_and_return`: Pushes d1 through d7 and a0 through a6 onto the stack, writes the value one to the word at address 1310, restores the registers and returns.
- `wait_for_sync_flag_64`: Saves registers, sets the word at address 1310 to 1 if it is zero, then spins until that word equals 64 before restoring registers and returning.
- `open_ciaa_and_start_audio`: If the enable word at 1248 is set, clears two state words, reads chip data into 1433 and 1436, opens the ciaa resource if needed, calls four setup routines and returns nonzero on failure.
- `close_ciaa_resource_if_active`: If the active word at 1250 is set, closes the resource through the saved base pointer, calls the teardown routine, clears that word and returns zero in d0.
- `free_tracked_buffers_and_reset_flags`: Saves all registers, then if the active flag is set frees the main buffer and fourteen paired buffers through exec FreeMem, clearing each pointer and the two flag words.
- `compute_max_indexed_value`: The routine scans a block of bytes starting from a table located via a global variable and a fixed offset, keeping the largest byte value seen.
- `set_cia_timer_and_audio_registers`: Reads CIAA control register, masks to top two bits, sets bit zero, writes it back, then copies two bytes from a table to the audio and CIAA timer registers.
- `clear_fifteen_audio_channel_pointers`: Loads the address of a fifteen-entry pointer table into a0, then for each entry loads the pointed-to longword address into a1 and clears that longword to zero, counting down d7 from fourteen to zero.
- `silence_all_four_audio_volumes`: Writes all ones to the audio interrupt enable register, then clears the volume registers of audio channels zero through three and clears three audio control words near the custom chip base.
- `reset_audio_channels_to_silent_sample`: Clears the audio interrupt enable word and all four channel volumes, sets each channel length to one, points all four channel pointers at a shared silent sample, and enables audio DMA.
- `return_zero_after_audio_tick`: Calls the audio tick routine, then sets d0 to zero and returns to the caller.
- `six_frame_audio_and_volume_step`: Saves all registers, counts frames modulo six, steps the volume counter up to sixty-four and calls the audio update routine.
- `restore_registers_after_audio_tick`: Calls the audio tick routine, then pops d0-d7 and a0-a6 from the stack and returns to the caller.
- `init_four_audio_channels`: Loads four into d7, points a4, a6 and a5 at table and audio register bases, then calls the channel setup routine four times while advancing the pointers.
- `step_audio_channel_forward`: Reads a word from a4; if zero returns, if negative branches away, otherwise adds it to the word at offset two, clamps against the word at offset four, and writes the result to a5 and a4.
- `step_audio_channel_backward`: Adds d0 to the word at offset two of a4, reads the limit at offset four, and if the new value is below it copies the limit into d0 before branching to the shared store code.
- `dispatch_command_nibble_to_actions`: Reads the low nibble of byte at offset 2 from a6 and branches to one of six action routines for values 1, 2, 3, 4, 7 or 8, otherwise returns.
- `set_ciaa_pra_bit1`: Sets bit 1 of the CIAA port A register at the fixed hardware address, then returns to the caller.
- `clear_ciaa_pra_bit1`: Clears bit 1 of the CIAA port A register at the fixed hardware address, then returns to the caller.
- `lookup_pair_index_by_first_word`: Reads a word and nibble fields from the record at a6, stores them into the output at a4, and searches a word table for a matching key to store the paired value.
- `store_indexed_word_to_a4_offset4`: Doubles d2, negates it when d4 is nonzero, loads the word at a0 plus that offset into d0 and stores it at offset four of a4 before returning.
- `store_d0_word_to_a4_offset4`: Copies the low word of d0 into the word at offset four of a4 and returns to the caller.
- `store_d4_byte_then_branch`: Stores the low byte of d4 to memory at the address in a4, then branches unconditionally to another routine's code.
- `jump_table_dispatch_by_counter`: Loads a table base into a0, reads a word counter from memory, decrements it, scales by four and jumps through the selected table entry.
- `scan_word_table_for_match`: Doubles d0, loads a word from offset sixteen of a6, then walks a word table comparing entries until one equals it, leaving a0 at the match.
- `lookup_high_nibble_indexed_value`: Clears d0, loads the byte at offset 3 of a6, shifts it right by four bits, then branches to a shared table lookup that stores the indexed word at offset 6 of a5.
- `lookup_low_nibble_indexed_value`: Clears d0, loads the byte at offset 3 of a6, masks it with fifteen, then branches to a shared table lookup that stores the indexed word at offset 6 of a5.
- `copy_word_from_a6_to_a5`: Reads the word at offset 16 of a6 into d2 and writes that same word to offset 6 of a5, then returns to the caller.
- `add_high_nibble_to_word_at_a6`: Clears d0, loads the byte at offset 3 of a6, shifts it right by four bits, and if the result is nonzero adds it to the word at (a6) and stores that word at offset 6 of a5.
- `subtract_low_nibble_from_word_at_a6`: Clears d0, loads the byte at offset 3 of a6, masks it with fifteen, and if nonzero subtracts it from the word at (a6) and copies that word to offset 6 of a5.
- `update_audio_channels_and_advance_sample`: Writes four channel sample pointers and lengths to the audio hardware, enables DMA, then advances the sample offset and frame index, wrapping when the frame count is reached.
- `build_sprite_record_from_table`: Clears the record at a6, reads a table entry indexed by d1, copies its pointer and position fields into the record, and computes the sprite address from a3 plus a scaled index.
- `apply_vertical_offset_to_sprite`: Adds d3 to the record's base pointer, stores the result at offset 10, copies a table word to offset 14, then adjusts the vertical value by the byte at offset 3 depending on the type nibble.
- `clamp_vertical_position_to_screen`: Adds the byte at offset 3 to d3, caps it at 64, subtracts the global scroll value, stores the clamped result at a5 offset 8, and clears the record type when it equals minus three.
- `audio_channel_dma_restart`: Checks the channel structure word, clears a flag, copies the period and DMA control word to the custom chip register, busy-waits on a counter, then reloads the channel pointer and sets the active bit.
- `copy_channel_pointer_and_set_active`: Copies the sample pointer, length and period from the channel structure into the active slot, doubles the period word, and ORs the DMA control value into the shared audio mask.
- `setup_audio_channel_and_start_dma`: Builds the channel register base from the channel index, clears the volume, writes period, length and pointer, sets the DMA enable bit, waits a fixed count, then installs the interrupt vector and starts playback.
- `check_param_against_ten`: Sets up an a5 frame, saves d4-d6, compares the word parameter at offset 8 with ten and branches away if greater or equal, otherwise tests it for zero.
- `clear_buffer_and_draw_two_spans`: Clears the first word of the buffer and the word before the indexed offset, then calls the span routine twice with different color and mode arguments.
- `reset_channel_volume_and_clear_buffer`: Subtracts ten from the channel volume, clears the first and last words of the sample buffer, clamps the length to sixty-three, then calls the mixer with the channel parameters.
- `test_stack_arg_10_and_return`: Opens an a5 stack frame, tests the 16-bit word at offset 16 in the frame, and if zero unlinks the frame and returns to the caller.
- `test_stack_arg_14_branch_to_common_exit`: Tests the 16-bit word at offset 14 in the a5 frame and branches to the shared exit path when it is zero, otherwise falls through.
- `clear_buffer_and_draw_digit_pair`: Clears the first word of the buffer at frame offset 10 and the word before the indexed entry, then pushes draw arguments including a value divided by ten and calls the drawing routine.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `open_ciaa_and_audio_resources`: Saves registers, checks the init flag, opens the ciaa resource and a second library, stores both bases, calls three setup routines, sets the init flag and returns nonzero on failure.
- `close_ciaa_and_audio_resources`: Saves registers, and if the init flag is set closes the library at the stored base, calls the teardown routine, clears the init flag and restores registers.
- `start_ciaa_timers_and_set_ports`: Reads the CIAA control register, forces the low bits to one, writes it back, then copies two bytes from a local table to the CIAA port registers.
- `clear_audio_pointers_and_counters`: Clears four audio channel volume registers, sets four audio channel pointer registers to a specific table, and zeroes four longwords in a RAM area.
- `silence_audio_and_enable_dma_channels`: Clears all four audio channel volumes, points their location registers at a shared sample, enables DMA channels via DMACON, then zeroes four voice structure fields and returns.
- `save_registers_call_ed60_clear_d0`: Pushes all data and address registers, calls the routine at the next address, restores the registers, sets d0 to zero and returns.
- `increment_channel_counter_and_init_audio`: Compares the word at memory offset 714 with 6, increments it if below, then loops four times calling the audio init routine with a5 stepping through AUD registers and a6 through a table.
- `reset_audio_channels_and_enable_dma`: Clears two counters, initializes four audio channels via a call, sets DMACON bit 15 to enable DMA, delays, then programs four AUD pointers from a table when their entries are empty.
- `initialize_sound_channel_state`: Computes an offset by multiplying a word from a structure by twenty-two, zeroes a longword in a RAM area, and stores several words from a structure into that RAM area at the calculated offset.
- `decrement_timer_at_a6_offset_e`: Tests the word at offset 14 of a6; if non-zero, subtracts one from it and returns, otherwise returns without changing it.
- `clamp_and_store_vertical_position`: Copies the word at offset 12 of a6 to offset 14, adds offset 10 to offset 18, clamps the sum to 0 through 63, then stores it at a6 offset 18 and a5 offset 8.
- `copy_sprite_record_and_set_scroll_bits`: If the longword at a6 offset 4 is set, copies it to a5, fills a5 offsets 4, 6 and 8 from a6 fields, clears a6 offset 4 when a6 offset 16 is zero, and ORs a6 offset 20 into the hardware register at 1814.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `open_manx_file_and_start_playback`: Allocates a MANX-tagged buffer, opens the module file, initialises the player structure fields, starts the replay via the audio hook and returns after restoring a2 and the frame.
- `copy_d0_to_d5_2`: Copies the longword in d0 into d5 and falls through into the following code; it is used as a small callback address.
- `load_module_and_install_replay`: Reads the module header, allocates and copies sample and pattern data, sets up the replay tables and clears the module pointer before returning zero in d0.
- `build_and_install_display_list`: Compares a string against a table, walks a linked list counting nodes, allocates a block, fills node entries with pointers and counts, then calls two routines and stores results into caller-supplied pointers.
- `save_d0_into_d5`: Copies the longword in d0 into d5 and falls through into the following routine without returning.
- `copy_string_return_destination`: Loads destination and source pointers from the stack, copies bytes from source to destination until a zero byte, and returns the destination pointer in d0.
- `strlen_return_length_in_d0`: Loads the return address from the stack into a0, scans bytes until a null terminator, then returns the string length in d0.
- `to_lowercase_ascii_in_d0`: Reads the byte argument from the stack into d0 and, if it is between lowercase a and z, subtracts 32 to produce an uppercase value.
- `to_uppercase_ascii_in_d0`: Reads the byte argument from the stack into d0 and, if it is between uppercase A and Z, adds 32 to produce a lowercase value.
- `compare_two_byte_strings`: The routine compares two byte strings byte by byte.
- `safe_memory_copy`: The routine copies a specified number of bytes from a source to a destination, handling overlapping memory regions by copying backwards if the destination address is higher than the source.
- `clear_bss_open_dos_and_start_demo`: Clears a large data area, saves the stack and exec base, opens dos.library, alerts on failure, then jumps to the demo entry routine.
- `open_dos_library`: Opens the DOS library by calling a system function with a specific string reference, then returns immediately.
- `set_a4_to_high_memory_pointer`: Loads the absolute address 32766 into address register a4 and returns immediately to the caller.
- `tokenize_text_into_argument_vector`: Allocates a buffer, copies a string, splits it on whitespace and quotes into null-terminated tokens, builds a pointer array, and stores the token count in a4-relative globals.
- `no_operation_move_d0_to_d0`: Copies d0 onto itself, an empty no-operation instruction that leaves all registers unchanged and falls through to the following code.
- `return_7fff_in_d0`: Loads the immediate value 32767 into d0 and branches to another routine, providing that constant as an argument.
- `copy_string_with_limit`: Copies bytes from a source pointer to a destination pointer, stopping at a null terminator or when a counter reaches negative one, and ensures a null terminator is written at the next destination byte if the counter expires first.
- `copy_string_then_pad_zeros`: Copies bytes from a1 to a0 until a null or the count in d1 is reached, then fills the remaining count with zero bytes and returns the destination in d0.
- `open_window_and_load_icon_objects`: Opens a window via a library call, stores the handle, then fetches an object and its sub-objects, saving icon data pointers into the a2 structure and freeing the temporary handles.
- `copy_d0_to_d5_3`: Copies the longword in d0 into d5 and then falls through into the following routine, so it only moves that register value.
- `set_global_and_clear_first_byte`: Stores the first argument in a global pointer, calls a routine with the second argument and a callback, then clears the first byte of the stored pointer and returns the call result in d0.
- `store_byte_to_output_pointer`: Reads the byte argument from the stack, writes it through the pointer stored at offset -7806 in a4, increments that pointer, and returns the byte sign-extended in d0.
- `format_number_into_buffer_backwards`: Converts a number from the argument block into digits using the radix and width given, writing characters backwards from a2 and calling the divide and remainder helpers, then prepends a minus sign when negative.
- `format_string_with_percent_directives`: Parses a format string, handling percent flags, width, precision and conversion letters, calling the character output function and the number formatter to build the result and returning the count or minus one.
- `perform_signed_division`: Checks the signs of d0 and d1, calls another routine, and optionally negates the result before combining it with d1 into a 32-bit value.
- `signed_divide_returning_remainder`: Saves d1 and d4, makes d0 and d1 positive while recording signs in d4, calls the unsigned divide helper, then moves the remainder from d1 into d0 and branches into the shared sign-fixup tail.
- `divide_d1_by_d0_keep_d1`: Pushes d1, calls the unsigned divide helper with d0 and d1, moves the quotient from d1 into d0, restores the original d1 from the stack and returns with the result in d0.
- `call_divmod_preserve_d1`: Saves d1 on the stack, calls the division routine at the next address, restores d1, tests the longword result in d0 and returns.
- `perform_32bit_division`: Calculates the quotient and remainder of a 32-bit integer division using inputs in registers d0 and d1, returning the result in a concatenated 64-bit value.
- `invoke_optional_callback_then_word_call`: If the longword at offset minus 1028 from a4 is nonzero, calls the code it points to, then pushes the word argument from the stack frame and calls the routine at the following address.
- `shutdown_demo_and_free_resources`: Saves the argument, frees each of the six-byte entries via the free routine, calls optional callbacks and cleanup routines, invokes Supervisor when the exec flag is set, then restores the stack and returns the saved value in d0.
- `free_resources_and_cleanup`: Checks for and frees allocated resources, performs cleanup operations, and returns after processing memory pointers.
- `restore_d4_unlink_and_return`: Pops d4 from the stack, releases the a5 frame with unlk and returns to the caller; it is an empty epilogue reached only by fallthrough.
- `free_sound_entry_by_index`: Looks up the six-byte entry at the given index in the sound table, validates the index and pointer, frees the entry unless flagged, clears the pointer and returns zero, or sets an error and returns minus one.
- `jump_via_a4_vector_minus_36`: Loads a pointer from the table at offset minus 1194 from a4, then jumps through the entry 36 bytes before that pointer.
- `call_close`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `call_create_proc`: Library stub: loads its arguments and the dos library base, calls CreateProc and returns its result to the caller.
- `jump_via_a4_vector_minus_126`: Loads a pointer from the table at offset minus 1194 from a4, then jumps through the entry 126 bytes before that pointer.
- `call_current_dir`: Wrapper that calls the dos library function CurrentDir and returns its result to the caller.
- `call_dup_lock`: Wrapper that calls the dos library function DupLock and returns its result to the caller.
- `jump_via_a4_vector_minus_102`: Loads a pointer from the table at offset minus 1194 from a4, then jumps through the entry 102 bytes before that pointer.
- `call_examine`: Wrapper that calls the dos library function Examine and returns its result to the caller.
- `call_info`: Wrapper that calls the dos library function Info and returns its result to the caller.
- `call_input`: Wrapper that calls the dos library function Input and returns its result to the caller.
- `call_lock`: Wrapper that calls the dos library function Lock and returns its result to the caller.
- `jump_via_a4_table_offset_1e`: Loads a pointer from the table at offset minus one thousand one hundred ninety-four from a4, then jumps to the entry at offset minus thirty within that table.
- `call_open`: Wrapper that calls the dos library function Open and returns its result to the caller.
- `call_output`: Wrapper that calls the dos library function Output and returns its result to the caller.
- `call_read`: Wrapper that calls the dos library function Read and returns its result to the caller.
- `call_seek`: Wrapper that calls the dos library function Seek and returns its result to the caller.
- `call_un_lock`: Wrapper that calls the dos library function UnLock and returns its result to the caller.
- `call_library_vector_246`: Library stub: loads a library base from a global variable and calls the library function at offset minus 246 of that base, returning its result to the caller.
- `call_library_vector_108`: Library stub: loads a library base from a global variable and calls the library function at offset minus 108 of that base, returning its result to the caller.
- `call_library_vector_216`: Library stub: loads a library base from a global variable and calls the library function at offset minus 216 of that base, returning its result to the caller.
- `jump_via_a4_table_offset_19e`: Loads a pointer from the table at offset minus one thousand two hundred twelve from a4, then jumps to the entry at offset minus four hundred fourteen within that table.
- `call_library_vector_414`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `jump_via_a4_table_offset_c6`: Loads a pointer from the table at offset minus one thousand two hundred twelve from a4, then jumps to the entry at offset minus one hundred ninety-eight within that table.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_120`: Library stub: loads a library base from a global variable and calls the library function at offset minus 120 of that base, returning its result to the caller.
- `call_library_vector_126`: Library stub: loads a library base from a global variable and calls the library function at offset minus 126 of that base, returning its result to the caller.
- `call_library_vector_294`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `jump_via_a4_offset_minus_132`: Loads a pointer from the structure at a4 minus 1212, then jumps to the routine at offset minus 132 in that table.
- `call_library_vector_132`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `jump_via_a4_offset_minus_210`: Loads a pointer from the structure at a4 minus 1212, then jumps to the routine at offset minus 210 in that table.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_372`: Library stub: loads a library base from a global variable and calls the library function at offset minus 372 of that base, returning its result to the caller.
- `jump_via_a4_offset_minus_552`: Loads a pointer from the structure at a4 minus 1212, then jumps to the routine at offset minus 552 in that table.
- `call_library_vector_552`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_138`: Library stub: loads a library base from a global variable and calls the library function at offset minus 138 of that base, returning its result to the caller.
- `call_library_vector_378`: Library stub: loads a library base from a global variable and calls the library function at offset minus 378 of that base, returning its result to the caller.
- `call_library_vector_384`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.
- `call_library_vector_96`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_library_vector_90`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_78`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.

### run

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_d1_to_d0_and_branch`: Moves d1 into d0 and branches forward into another routine, so it only forwards the value as the return code.
- `initialize_object_data`: Loads a byte from a table using a value from the structure as index, stores it in the structure, then performs bit shifts and additions on a.
- `load_object_data`: Loads a byte from a table using a value from the structure as index, stores it in the structure, then performs bit shifts and additions on another value before storing it in the structure.
- `update_object_data_3`: Loads values from memory locations, performs bit shifts and additions, stores bytes and longwords at specific offsets, and updates object data structures based on calculated indices.
- `update_object_data`: Updates object data structures by loading values from memory locations, performing bit shifts and additions, storing bytes and longwords at calculated offsets, and modifying counters and flags based on conditional tests.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_tst_bne_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_and_tst_beq_ori_moveq_cmp_blt`: Short code fragment that copies 128 to d1, then masks d1 with the memory at an offset from a1, then tests d1, then branches if the last result was zero, then merges an address into the memory at an offset from a1, then loads 133 into d1, then compares d1 with the memory at an offset from a1, then branches if the comparison was less, then jumps to another point in the code.
- `copy_and_initialize`: Copies a value from one structure field to another and initializes multiple fields in a data structure.
- `initialize_structure_2`: Initializes multiple fields in a data structure pointed to by a1, including clearing counters and setting default values for various offsets.
- `initialize_structure`: Initializes multiple fields in a data structure pointed to by a1, including clearing counters and setting default values for various offsets.

### else

- `allocate_and_init_else_task`: Same allocation and initialization sequence as the run routine but entered from the else file, filling a task block and returning zero or minus one.
- `copy_d1_to_d0_and_branch_2`: Moves the longword in d1 into d0 as the return value, then branches to another routine instead of returning here.

### Binddrivers

- `initialize_fast_memory_and_parse_args`: The routine attempts to locate a fast memory block and then retrieves the command line arguments from the operating system.
- `bind_expansion_drivers`: Opens expansion.library and icon.library to obtain a list of expansion devices.
- `find_driver_entry`: Scans a table of short values starting from an offset derived from a parameter, decrementing a counter and advancing a pointer until it finds an entry whose first short equals a constant and whose second short points back to the entry itself, then returns the pointer to that entry; otherwise it returns null.
- `iterate_driver_data`: Iterates through a buffer or list, performing arithmetic on a counter and updating a value via another routine.
- `calculate_string_index`: Uses a series of calls to determine an index and a value, then performs conditional logic to return a result or zero.
- `traverse_handler_chain`: Iterates through a linked list of handlers and updates a pointer in a structure if a certain bit is set in a memory location.
- `follow_parent_chain`: The routine receives two pointers and walks a linked list by repeatedly following a field located at a fixed offset from the current node.
- `skip_non_slash_colon`: The routine checks a character string for a leading slash or colon.
- `parse_decimal_integer`: The routine reads a null-terminated string through a pointer and accumulates a decimal integer from consecutive ASCII digit characters, stopping at the first non-digit or null byte.
- `clamp_value_by_offset`: The routine calls another routine with the first two arguments and receives a result.
- `call_library_vector_102`: Library stub: loads a library base from a global variable and calls the library function at offset minus 102 of that base, returning its result to the caller.
- `call_library_vector_198_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_414_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_552_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_72`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.
- `call_library_vector_120_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 120 of that base, returning its result to the caller.
- `call_library_vector_126_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 126 of that base, returning its result to the caller.
- `call_library_vector_132_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `call_make_library`: Library stub: loads its arguments and the exec library base, calls MakeLibrary and returns its result to the caller.
- `call_make_functions`: Library stub: loads its arguments and the exec library base, calls MakeFunctions and returns its result to the caller.
- `call_init_resident`: Library stub: loads its arguments and the exec library base, calls InitResident and returns its result to the caller.
- `call_alert`: Library stub: loads its arguments and the exec library base, calls Alert and returns its result to the caller.
- `call_enable`: Library stub: loads its arguments and the exec library base, calls Enable and returns its result to the caller.
- `call_super_state`: Library stub: loads its arguments and the exec library base, calls SuperState and returns its result to the caller.
- `call_user_state`: Library stub: loads its arguments and the exec library base, calls UserState and returns its result to the caller.
- `compare_two_strings`: The routine compares the byte strings pointed to by two registers byte by byte until a zero byte is found.
- `load_first_arg_pointer`: Loads the longword at offset 4 from the stack pointer into a0, fetching the first argument pointer for the following code.
- `measure_string_length_up_to_255`: Scans bytes at a0 until a zero byte or 255 bytes counted, advancing a0, then returns the bitwise complement of the count in d0.
- `find_character_in_string`: Reads a character argument from the stack into d0 and scans the string at a0 for it, returning a pointer to the match or zero if the terminator is reached.
- `copy_string_until_nul`: Loads two pointers from the stack, copies bytes from the second pointer to the first until a zero byte is copied, then returns.
- `find_common_prefix_length`: Measures the lengths of two strings, compares them, and if the first is not shorter, checks whether the second is a prefix of the first, returning the remaining length or zero.
- `call_library_vector_78_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_90_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_96_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.

### delete

- `find_max_and_prepare_buffer_2`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_d1_to_d0_then_branch`: Moves the longword in d1 into d0 and then branches unconditionally to another part of the same routine.
- `initialize_structure_3`: Initializes multiple fields in a data structure starting at a1, including a counter and pointers, then performs a series of conditional operations based on byte values read from a buffer.
- `load_character_data`: Reads character codes from a table using indices from a structure, updates counters and pointers based on the character value, and handles specific control flow conditions.
- `initialize_and_process`: Initializes a counter and processes data through a series of operations involving global variables and memory offsets, updating values based on conditional checks and loop iterations.
- `update_display_buffer`: Updates a display buffer by reading character data from memory, modifying counters and pointers based on character values, and handling specific control characters to manage rendering state.
- `process_character_code`: Processes a character code from a global structure, updating counters and pointers based on the character value, and handles specific control codes like hash, percent, parenthesis, and pipe.
- `increment_counter`: Increments a 32-bit value at offset 536 of the structure in a1, then compares it with another 32-bit value at offset 672 of the structure in a2, and branches to a specific location if the first value is greater than or equal to the second.
- `frag_tst_bne_moveq_jmp`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `update_character_data`: Updates character-related data by reading values from memory locations calculated using offsets and shift operations, then stores results at specific addresses while managing counters and conditional jumps based on comparison results.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `update_tile_reference`: Loads a byte from a calculated offset in a0 using values from a1 and a2, stores it in a global variable, then compares it with another value from a2 before branching.
- `check_character_codes`: Reads a long integer from a calculated offset in a1, compares it with several constant values, and branches to different points based on the comparison results.
- `frag_moveq_add_bra_2`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_nop_tst_bne_moveq_move_bra`: Short code fragment that pauses for one no-operation step, then tests d1, then branches if the last result was not zero, then loads 255 into d2, then copies d2 to the memory at an offset from a2, then jumps to another point in the code.
- `update_counter_and_compare`: Updates a counter in memory and compares it with another value, branching based on the comparison result.
- `frag_addq_move_add_lsl_jmp`: Short code fragment that adds 1 to the memory at an offset from a2, then copies the memory at an offset from a2 to d1, then adds the memory at an offset from a2 to d1, then shifts d1 left by 2, then copies the memory at a1 to an indexed entry from a0, then jumps to the address in a6.
- `frag_move_cmp_bgt_moveq_bra`: Short code fragment that copies the memory at an offset from a2 to d1, then compares d1 with the memory at an offset from a2, then branches if the comparison was greater, then loads 255 into d2, then copies d2 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_addq_move_lsl_add_moveq_jmp`: Short code fragment that adds 1 to the memory at an offset from a2, then copies the memory at an offset from a2 to d1, then shifts d1 left by 2, then adds the memory at an offset from a2 to d1, then loads 0 into d2, then copies an indexed entry from a0 to d2, then copies d2 to the memory at an offset from a2, then jumps to the address in a6.
- `conditional_execute_and_jump`: Checks a condition against a constant value and executes a function call if the condition is met, then performs another function call before jumping to an address.
- `frag_move_moveq_lea_jsr_bra`: Short code fragment that copies the memory at an offset from a2 to the memory at a1, then copies the memory at an offset from a2 to the memory at an offset from a1, then loads 20 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_moveq_move_jmp`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then copies the memory at a1 to d1, then jumps to the address in a6.
- `frag_moveq_lea_jsr_move_jmp`: Short code fragment that loads 32 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies the memory at a1 to d2, then loads 20 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies the memory at a1 to d1, then jumps to the address in a6.
- `execute_function_and_store_value`: Executes a function call, stores a value from memory to a pointer, and conditionally sets a value in memory based on a comparison result.
- `check_and_branch`: Compares a value from memory with several constants and branches to different locations based on the comparison results, with a default branch for unmatched cases.
- `clear_and_compare`: Clears a memory location, performs several comparisons against a value from another memory location, and conditionally executes function calls based on those comparisons.
- `copy_and_store_byte_with_offset`: Calculates an offset using memory values, copies a byte from one location to another with that offset, and stores a value at a specific memory address.
- `frag_move_moveq_lea_jsr_bra_2`: Short code fragment that copies the memory at an offset from a2 to d2, then copies the memory at an offset from a1 to d1, then loads 24 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_nop_bra`: Short code fragment that pauses for one no-operation step, then jumps to another point in the code.
- `copy_and_update_memory_values`: Copies bytes from memory locations based on calculated offsets, updates memory values, and continues looping until a zero value is encountered.
- `frag_nop_move_tst_bne_jmp`: Short code fragment that pauses for one no-operation step, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then copies d2 to d1, then jumps to the address in a6.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `copy_and_check_zero_value`: Copies bytes from memory locations based on calculated offsets, checks for zero values, and continues looping while the value is not zero before storing a byte at an offset.
- `initialize_and_loop_2`: Initializes multiple memory locations with zero values, copies data from one memory area to another using shift operations, and then executes a loop that fills memory with zeros based on comparison results.
- `execute_multiple_functions_and_invert`: Executes multiple function calls with different parameters, stores results in memory, and inverts a value from memory before jumping to an address.
- `copy_and_update_byte_values`: Copies byte values from memory locations based on calculated offsets, updates memory with these values, and performs a loop that continues until a condition is met.
- `frag_move_add_lsl_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then adds the memory at an offset from a1 to d1, then copies the memory at a1 to d2, then shifts d2 left by 2, then copies d1 to an indexed entry from a0, then jumps to the address in a6.
- `copy_and_execute`: Copies data between memory locations using shift operations, updates memory values based on comparisons, and executes function calls while maintaining a loop counter for iterative processing.
- `jump_and_execute_functions`: Jumps to an address, executes function calls with different parameters, stores results in memory, and continues execution based on conditional checks.
- `update_and_conditionally_execute`: Updates memory values from source locations, performs bit testing, executes function calls with parameters, and conditionally branches based on comparison results to control execution flow.
- `execute_complex_operations_and_update`: Executes multiple function calls with various parameters, updates memory values based on conditions, and performs complex operations including comparisons and arithmetic.

### dir

- `find_max_and_prepare_buffer_3`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_d1_to_d0_and_branch_forward`: Moves the value in d1 into d0 and branches forward to another routine, acting as a small argument-passing trampoline.
- `initialize_object_state`: Initializes various fields in a data structure referenced by a1, including counters and pointers, and updates related global variables based on conditions.
- `validate_and_update`: Tests if a 32-bit value at offset 332 of the structure in a1 is zero, and if so, branches to a specific location; otherwise, it loads several values from different offsets of the structure in a1 into registers, performs a jump through a function pointer in a5.
- `frag_tst_beq_clr_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was zero, then clears the memory at an offset from a1, then jumps to another point in the code.
- `update_object_state_3`: Updates object state variables including position, flags, and pointers based on conditional checks and table lookups.
- `update_object_state_2`: Updates object state variables including position, flags, and pointers based on conditional checks and table lookups.
- `update_object_state`: Updates object state variables including position, flags, and pointers based on conditional checks and table lookups.
- `check_and_update_counter`: Tests multiple conditions using values from memory locations relative to a2 and a1, updates a counter at offset 356 of the structure in a1, and calls another routine through a5 when certain conditions are met.
- `frag_moveq_add_move_lea_lsr_movea_jsr_b`: Short code fragment that loads 2 into d1, then adds the memory at an offset from a1 to d1, then copies d1 to d2, then loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then copies 368 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `update_counter_and_jump`: Decrements a counter at offset 4 of the structure in a1, stores the result to d2, then calls a routine through a5.

### echo

- `find_max_and_prepare_buffer_4`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `return_d1_in_d0_and_branch`: Copies d1 into d0 as the return value and branches to another routine, transferring control without touching memory or the stack.
- `update_object_counter_2`: Updates a 32-bit counter at offset 328 of a structure, adds another value from offset 332, compares the sum with a value at offset 336, and conditionally executes a routine based on the comparison result.
- `update_object_counter`: Updates a 32-bit counter at offset 328 of a structure, adds another value from offset 332, compares the sum with a value at offset 336, and modifies the counter based on the comparison results.
- `frag_move_bra_2`: Short code fragment that copies the memory at an offset from a1 to d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `update_counter`: Updates a 32-bit counter at offset 328 of a structure, adds another value from offset 332, compares the sum with a value at offset 336, and sets the counter to the sum if it's less than or equal to the comparison value.
- `frag_move_bra_3`: Short code fragment that copies the memory at an offset from a1 to d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `copy_and_compare_values`: Copies data from offset 336 of the structure in a1 to offset 332, then copies data from offset 328 to offset 344.
- `frag_move_lsl_tst_bne_moveq_movea_jsr_b`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was not zero, then loads 10 into d1, then copies 352 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `conditional_execute_and_jump_2`: Tests a global variable at offset 584 of the structure in a2 and branches if zero.

### failat

- `find_max_and_prepare_buffer_5`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_d1_to_d0_then_branch_2`: Copies d1 into d0 and branches to another routine, so the value in d1 becomes the return value passed along.
- `initialize_character_data_2`: Initializes fields in a structure pointed to by a1, copies a byte from a buffer to offset 12 of the structure, and sets multiple fields to zero or specific values before calling another routine.
- `process_character_data_3`: Increments a value at offset 8 of a structure in a1, reads bytes from memory using calculated offsets, compares them against specific character values, and updates the structure based on these comparisons.
- `process_character_data_2`: Loads a value from offset 4 of the structure in a1 into d2, then performs several operations including bit shifts, memory reads, arithmetic calculations, and comparisons to process character data.
- `frag_moveq_movea_jsr_tst_beq_move_neg_b`: Short code fragment that loads 20 into d2, then loads 255 into d1, then loads 32 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then tests the memory at an offset from a1, then branches if the last result was zero, then copies the memory at an offset from a1 to d1, then negates d1, then jumps to another point in the code.
- `frag_move_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then jumps to the address in a6.
- `calculate_and_store_value`: Calculates a value by adding 8 to the address in a1, right shifts it by 2, and stores the result at offset 4 of the structure in a1.
- `validate_and_execute`: Loads a value from offset 4 of a structure in a1, shifts it left by two bits, tests a memory location using this value as an index, and calls another routine through a5 if the test passes.
- `process_and_conditionally_store`: Loads a value from offset 4 of the structure in a1, shifts it left by 2, reads another value from memory using that index, and stores it to offset 212 of the structure.
- `frag_move_moveq_movea_jsr_jmp`: Short code fragment that copies the memory at an offset from a1 to the memory at an offset from a2, then loads 0 into d2, then loads 255 into d1, then copies 228 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.

### copy

- `find_max_and_prepare_buffer_6`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_d1_to_d0_and_branch_5`: Moves the longword in d1 into d0, then branches to another routine without returning here.
- `initialize_and_process_2`: Initializes several 32-bit values in a structure and processes data based on byte comparisons, updating counters and pointers throughout the execution.
- `load_character_data_2`: Loads character data from a table using offsets calculated from global and local variables, then stores the retrieved values into structure fields at specific offsets.
- `increment_and_compare`: Increments a 32-bit value at offset 536 of a structure and compares it with another 32-bit value at offset 672 of the same structure, then branches based on the comparison result.
- `increment_and_compare_2`: Increments a 32-bit value at offset 536 of a structure and compares it with another 32-bit value at offset 672 of the same structure, branching if they are equal.
- `process_character_code_2`: Reads a character code from a global structure, compares it against specific values, and branches to different handlers based on the comparison results.
- `compare_and_branch`: Increments a 32-bit value at offset 536 of the structure in a1, then compares it with another 32-bit value at offset 716 of the structure in a2, and branches to a specific location if the first value is greater than or equal to the second.
- `frag_tst_bne_moveq_jmp_2`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `update_character_state`: Updates character state data by reading bytes from a buffer based on calculated offsets, storing results at specific memory locations, and performing comparisons with constant values to control execution flow.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `update_tile_reference_2`: Loads a byte from a calculated offset in a0 using values from a1 and a2, stores it in a global variable, and compares it with another value from a2 before branching.
- `check_character_codes_2`: Loads a long integer from a calculated offset in a1, compares it with several constant values, and branches to different points based on the comparison results.
- `frag_moveq_add_bra_3`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_nop_tst_bne_moveq_move_bra_2`: Short code fragment that pauses for one no-operation step, then tests d1, then branches if the last result was not zero, then loads 255 into d2, then copies d2 to the memory at an offset from a2, then jumps to another point in the code.
- `update_counter_and_compare_2`: Updates a counter in memory and compares it with a value, branching if the counter is greater than the comparison value.
- `frag_addq_move_add_lsl_jmp_2`: Short code fragment that adds 1 to the memory at an offset from a2, then copies the memory at an offset from a2 to d1, then adds the memory at an offset from a2 to d1, then shifts d1 left by 2, then copies the memory at a1 to an indexed entry from a0, then jumps to the address in a6.
- `frag_move_cmp_bgt_moveq_bra_2`: Short code fragment that copies the memory at an offset from a2 to d1, then compares d1 with the memory at an offset from a2, then branches if the comparison was greater, then loads 255 into d2, then copies d2 to the memory at an offset from a2, then jumps to another point in the code.
- `load_byte_from_offset`: Increments a counter and uses it to calculate an offset into a buffer, then loads a byte from that location into a global variable.
- `conditional_execute_and_jump_3`: Checks if a value matches a specific constant and executes a function call if true, then performs another function call regardless of the condition.
- `load_and_process`: Loads data from a structure at offset 700 into another structure, then processes based on a value at offset 704, updating a global variable and calling additional routines.
- `frag_moveq_move_jmp_2`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then copies the memory at a1 to d1, then jumps to the address in a6.
- `execute_function_calls_with_stack`: Executes two function calls with different stack adjustments, passing specific parameters to each call.
- `update_and_conditional_call`: Updates a value in memory and conditionally sets another value based on a comparison, then executes a function call.
- `check_condition_codes`: Compares a value from memory with several constants and branches to different locations based on the comparison results, then jumps to another routine.
- `reset_and_compare`: Clears a memory location, sets up loop conditions based on comparisons with specific values, and executes function calls before jumping to another routine.
- `copy_and_store_byte_with_offset_2`: Calculates an offset using two memory locations, copies a byte from one location to another, and stores it at the calculated address.
- `frag_move_moveq_lea_jsr_bra_3`: Short code fragment that copies the memory at an offset from a2 to d2, then copies the memory at an offset from a1 to d1, then loads 24 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_nop_bra_2`: Short code fragment that pauses for one no-operation step, then jumps to another point in the code.
- `copy_and_update_loop`: Copies bytes between memory locations in a loop until a null terminator is encountered, updating values during each iteration.
- `frag_nop_move_tst_bne_jmp_2`: Short code fragment that pauses for one no-operation step, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then copies d2 to d1, then jumps to the address in a6.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `conditional_copy_with_loop`: Copies bytes from one location to another in a loop, continuing until a zero value is found at the destination address.
- `initialize_memory_values`: Clears multiple memory locations, calculates an offset using input values, copies a byte from one location to another, and initializes loop counters based on the copied value.
- `execute_multiple_function_calls`: Executes three function calls with different parameters and stack adjustments, then performs a bitwise NOT operation on a global variable.
- `copy_and_update_with_loop`: Copies values from memory locations, performs calculations to determine an offset, and updates memory locations in a loop until a condition is met.
- `frag_move_add_lsl_jmp_2`: Short code fragment that copies the memory at an offset from a1 to d1, then adds the memory at an offset from a1 to d1, then copies the memory at a1 to d2, then shifts d2 left by 2, then copies d1 to an indexed entry from a0, then jumps to the address in a6.
- `update_array_elements`: Copies data between arrays at calculated offsets, updates loop counters, and executes function calls with parameters based on array indices.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.
- `store_and_update_data`: Executes function calls to load values into memory, tests the loaded value for zero, and conditionally stores data from one structure to another before jumping to a routine.
- `update_object_data_2`: Reads values from a structure at a1, performs several memory operations including storing and loading data to/from arrays, and updates various fields in the structure based on calculations and conditional checks.

### cd

- `find_max_and_prepare_buffer_7`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_d1_to_d0_and_branch_3`: Moves d1 into d0 and branches forward into another routine, so it returns d1 as the result via that shared tail.
- `update_collision_flags`: Updates collision detection flags and related data structures based on input values, then performs several conditional checks and updates to global variables and memory locations.
- `process_collision_check`: Tests if a value at a0 indexed by a1 is non-zero, and if so, calls several routines to handle collision detection and updates a global variable with the result of one of those calls.
- `handle_collision_result`: Processes a value from a global variable, performs conditional checks on array elements, and calls multiple routines to update state variables and handle collision outcomes.

### endif

- `return_zero_clear_d0`: Clears d0 to zero with eor and returns immediately to the caller.

### if

- `find_max_and_prepare_buffer_8`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `move_d1_to_d0_and_branch`: Copies d1 into d0 and branches to a fixed target inside another routine, so it only forwards the value and transfers control.
- `initialize_object_flags`: Initializes multiple flags in a data structure to zero, then conditionally updates them based on table lookups and game state checks before returning.
- `frag_move_lsl_tst_beq_moveq_cmp_bgt_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then loads 10 into d2, then compares d2 with the memory at an offset from a2, then branches if the comparison was greater, then loads 255 into d1, then jumps to another point in the code.
- `frag_move_lsl_tst_beq_moveq_cmp_bgt_bra_2`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then loads 20 into d2, then compares d2 with the memory at an offset from a2, then branches if the comparison was greater, then loads 255 into d1, then jumps to another point in the code.
- `update_tile_reference_3`: Loads a byte from a calculated offset in a0 using values from a1 and a2, stores it in a global variable, then compares it with another value.
- `validate_tile_reference`: Checks tile reference values against a threshold and updates flags based on comparisons, then performs conditional operations depending on the results.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_move_lsl_tst_beq_moveq_cmp_bne_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then loads 1 into d2, then compares d2 with the memory at an offset from a1, then branches if the last result was not zero, then loads 255 into d1, then jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_moveq_cmp_beq_tst_bne_bra`: Short code fragment that loads 1 into d1, then compares d1 with the memory at an offset from a1, then branches if the last result was zero, then tests the memory at an offset from a1, then branches if the last result was not zero, then loads 255 into d1, then jumps to another point in the code.
- `update_object_flag`: Reads a value from a table using a pointer from a structure, stores it in another structure field, and updates a flag based on the read value.
- `initialize_object_flag`: Initializes a flag in a data structure to zero, then checks a table entry and sets the flag to its bitwise NOT if the table entry is non-zero.
- `initialize_and_loop`: Initializes a global variable with a result from a function call, then enters a loop that continues until a condition is met.
- `update_global_variable`: Reads a value from a table through a pointer, stores it in a global variable, then compares the value with constants 10 and -1 to control execution flow.

### wait

- `find_max_and_prepare_buffer_9`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `return_d1_in_d0_then_branch`: Copies d1 into d0 as the return value, then branches to another routine instead of returning here.
- `initialize_character_data`: Reads a character value from a table using a pointer offset, stores it in a structure, and performs conditional checks based on the character value.
- `process_character_data`: Processes character data through multiple memory locations, performs comparisons and calculations based on indexed values, handles conditional branches for character validation and updates.
- `frag_move_lsl_tst_beq_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then copies the memory at an offset from a1 to the memory at an offset from a1, then jumps to another point in the code.
- `update_position_counters_2`: Updates position-related counters in a data structure by performing bit shifts, calling library routines, and calculating differences between values.
- `initialize_character_state`: Reads a character value from a table using a pointer offset, stores it in a structure, and performs conditional checks based on the character's numeric range.
- `validate_character_range`: Checks if a character from a buffer falls within specific numeric ranges and updates flags accordingly.
- `update_position_counters_3`: Updates position-related counters in a data structure based on byte values from memory, performs conditional comparisons, and handles loop iterations.
- `update_position_counters`: Updates position-related counters in a data structure based on byte values from memory, performs conditional comparisons, and handles loop iterations with incrementing values.
- `frag_moveq_add_bra_2_2`: Initializes counter values in memory locations, performs conditional comparisons with stored values, and executes a loop that increments counters and calls functions based on conditions.
- `frag_moveq_add_bra_4`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `indirect_jump_stub_2`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.

### ram-handler

- `copy_mem_then_jump_to_a6`: Saves a1 and a6, moves d1 and d2 into a0 and a1, calls exec CopyMem via a6, restores registers, clears a0 and jumps through a6.

### Operation Stealth (demo) (1990)(U. S. Gold)[rolling demo].adf:endcli

- `find_max_and_prepare_buffer_10`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_d1_to_d0_and_branch_4`: Moves the longword in d1 into d0 and branches to another routine, passing d0 as its argument.
- `process_and_jump_table`: Performs several calls to routines via a pointer in a5 using various offsets, modifies values in a structure in a1 and a2, and ends with an indirect jump using a6.

### Operation Stealth (demo) (1990)(U. S. Gold)[rolling demo].adf:startram

- `startram_entry_jump`: Program entry point that immediately jumps to the startup routine at a fixed program-counter-relative offset.
- `open_libraries_and_run_demo`: Opens dos, graphics and intuition libraries, reads display and copper structures, sets up bitplanes and copper list, runs the demo, then closes libraries and returns.
- `setup_file_request`: Loads a string address into register a1, calls a library function to allocate a file request structure, stores the returned pointer to a global variable, and branches based on whether the result is zero.
- `load_a4_scratch_pointer`: Loads the immediate long value 32766 into address register a4 and returns to the caller.
- `allocate_tagged_file_request`: Allocates a file request block, stamps it with a four-character tag, and opens the named file through the DOS library wrappers, recording the handle and buffer.
- `copy_d0_to_d5_4`: Copies the long value in data register d0 into data register d5, then falls through into the following routine.
- `parse_command_line_into_argv`: Allocates a buffer, copies the command-line template, splits it into whitespace-separated tokens handling quoted strings, builds a pointer array and stores the token count in globals.
- `load_7fff_immediate_and_branch`: Moves d0 to itself, loads the immediate value 32767 into d0 and branches forward into the following routine.
- `copy_string_with_limit_2`: Copies bytes from a source pointer to a destination pointer, stopping at a null terminator or when a counter reaches negative one, and ensures a null terminator is written at the next destination byte if the counter expires first.
- `copy_string_pad_zeros`: Copies bytes from a source to a destination up to a specified count or until a null terminator is found, then fills any remaining bytes in the count with zeros.
- `open_window_and_load_icon_resources`: Opens a WINDOW via a library call, then fetches icon.library structures and stores icon data pointers and counts into fields of the a2 structure.
- `copy_d0_to_d5_5`: Moves the longword in d0 into d5, used as a small callback that returns the value in d5.
- `call_optional_hook_then_dispatch_arg`: Tests the longword hook pointer at offset -32704 from a4; if nonzero calls it through a0, then pushes the word argument at offset 8 of the frame and calls the following routine.
- `release_program_resources_on_exit`: Releases resources the program allocated: frees the list of entries, runs a stored cleanup pointer if one is set, and frees the remaining blocks.
- `cleanup_resource_handles`: Checks for valid resource handles in global memory, performs conditional operations on counters and coordinates, and calls library functions with parameters from global variables.
- `restore_d4_unlink_and_return_2`: Pops d4 from the stack, releases the a5 frame and returns to the caller; it is a small epilogue fragment reached only by fallthrough.
- `free_sound_slot_by_index`: Looks up a six-byte sound slot by index, validates the index and slot pointer, optionally calls the slot's release routine, clears the slot pointer and returns zero, or sets an error flag and returns minus one.
- `call_close_2`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `call_current_dir_2`: Wrapper that calls the dos library function CurrentDir and returns its result to the caller.
- `call_input_2`: Wrapper that calls the dos library function Input and returns its result to the caller.
- `call_open_2`: Wrapper that calls the dos library function Open and returns its result to the caller.
- `call_output_2`: Wrapper that calls the dos library function Output and returns its result to the caller.
- `call_un_lock_2`: Wrapper that calls the dos library function UnLock and returns its result to the caller.
- `call_library_vector_108_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 108 of that base, returning its result to the caller.
- `call_library_vector_216_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 216 of that base, returning its result to the caller.
- `jump_through_library_offset_19e`: Loads a library base pointer from the a4-relative global and jumps to the code entry at offset minus 414 from that base.
- `call_library_vector_414_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_198_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_294_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_132_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `call_library_vector_210_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_372_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 372 of that base, returning its result to the caller.
- `jump_through_library_offset_228`: Loads a library base pointer from the a4-relative global and jumps to the code entry at offset minus 552 from that base.
- `call_library_vector_552_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_378_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 378 of that base, returning its result to the caller.
- `call_library_vector_384_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.
- `call_library_vector_498`: Library stub: loads a library base from a global variable and calls the library function at offset minus 498 of that base, returning its result to the caller.
- `call_library_vector_96_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_library_vector_90_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_78_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_384_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.

### Operation Stealth (demo) (1990)(U. S. Gold)[rolling demo].adf:add21k

- `jump_to_startup_code`: Jumps via a program-counter relative displacement to the startup code that follows, transferring execution without returning.
- `open_system_libraries_and_setup`: Opens the system libraries named in its text (dos, graphics and intuition), raising an alert if an open fails.
- `setup_file_request_2`: Loads a string address into register a1, calls a library function to allocate a file request structure, stores the returned pointer to a global variable, and branches based on whether the result is zero.
- `load_a4_with_absolute_base`: Loads the absolute address seven thousand seven hundred ninety-eight into address register a4 and returns to the caller.
- `allocate_and_init_manx_structure_2`: Allocates a MANX-tagged memory block sized from a table entry, initialises its fields, opens a resource, and stores pointers in the a4 globals before returning.
- `copy_d0_to_d5_6`: Copies the longword in d0 into d5 and falls through into the following routine; it does not return on its own.
- `tokenize_text_into_argument_array`: Allocates a buffer, copies a source string, splits it into whitespace-separated tokens handling quoted strings, and builds a null-terminated pointer array in a4 globals.
- `set_d0_to_32767_and_branch`: Copies d0 to itself, loads the immediate value 32767 into the low word of d0, then branches to another routine.
- `copy_string_with_limit_3`: Copies bytes from a source pointer to a destination pointer, stopping at a null terminator or when a counter reaches negative one, and ensures a null terminator is written at the next destination byte if the counter expires first.
- `copy_string_pad_with_zeros`: Copies bytes from a1 to a0 until a null byte or the word count in d1 is reached, then fills the remaining count with zero bytes and returns a0 in d0.
- `open_window_and_load_icon_objects_2`: Opens a window via a library call, stores the handle in a global, then fetches an object, its child and two icon objects, saving their pointers into fields of the passed structure and freeing the temporaries.
- `copy_d0_to_d5_7`: Copies the longword in d0 into d5 and falls through into the following routine; it is a single move instruction used as a callback address.
- `call_stored_callback_then_forward_word`: If the global function pointer at the a4-relative slot is nonzero, calls it, then pushes the word argument from the stack frame and calls a following routine before returning.
- `shutdown_audio_and_free_resources_2`: Runs each voice cleanup, frees the sample buffer, calls optional hooks, releases four sound buffers, checks the CIA interrupt bit, then frees the remaining sound memory and returns the saved argument in d0.
- `cleanup_resource_handles_2`: Checks for valid resource handles in global memory, performs conditional operations on counters and coordinates, calls library functions with parameters from global variables, and restores stack pointer and program counter before returning.
- `restore_d4_unlink_a5_and_return`: Pops d4 from the stack, releases the a5 stack frame with unlk, and returns to the caller.
- `stop_voice_and_clear_slot`: Indexes the six-byte voice table by the argument, validates the range and slot, stops the sample via the stop routine, clears the slot pointer and returns zero, or sets an error flag and returns minus one.
- `call_close_3`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `call_current_dir_3`: Wrapper that calls the dos library function CurrentDir and returns its result to the caller.
- `call_input_3`: Wrapper that calls the dos library function Input and returns its result to the caller.
- `call_open_3`: Wrapper that calls the dos library function Open and returns its result to the caller.
- `call_output_3`: Wrapper that calls the dos library function Output and returns its result to the caller.
- `call_un_lock_3`: Wrapper that calls the dos library function UnLock and returns its result to the caller.
- `call_library_vector_108_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 108 of that base, returning its result to the caller.
- `jump_via_a4_offset_table_entry`: Loads a pointer from the table at offset minus 32726 from a4, then jumps to the routine at offset minus 414 within that table.
- `call_library_vector_414_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_198_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_294_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_132_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `call_library_vector_210_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_372_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 372 of that base, returning its result to the caller.
- `jump_via_a4_offset_table_entry_alt`: Loads a pointer from the table at offset minus 32726 from a4, then jumps to the routine at offset minus 552 within that table.
- `call_library_vector_552_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_378_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 378 of that base, returning its result to the caller.
- `call_library_vector_384_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.
- `call_library_vector_498_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 498 of that base, returning its result to the caller.
- `call_library_vector_96_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_library_vector_90_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_78_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_384_5`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.

### Operation Stealth (demo) (1990)(U. S. Gold)[rolling demo].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_moveq_ori_jmp`: Short code fragment that loads 36 into d6, then merges 175 into d0, then jumps to another point in the code.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant`: Returns the constant -1 in d0 to the caller without any other effect.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_addq_move_movem_rts`: Short code fragment that adds 4 to a7, then copies an address to a fixed memory address, then copies several registers to or from memory, then returns.
- `call_library_vector_144`: Library stub: loads a library base from a global variable and calls the library function at offset minus 144 of that base, returning its result to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_moveq_movea_jsr_jmp`: Short code fragment that loads 0 into d2, then loads 0 into d3, then copies 5120 to a6, then calls another routine, then jumps to another point in the code.
