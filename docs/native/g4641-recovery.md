# Game 4641 (Paperboy 2): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04641). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (902944 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 14 raw-word lines |
| Functions named and described | pass, 171 of 171 named (0 author symbols), 171 of 171 described (58 by rule, 40 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 11 of 11 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 62464 bytes, 146 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2090 of 2090 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 29602 |
| code | 7828 |
| data | 859060 |
| padding | 310 |
| unused | 6144 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Paperboy 2.adf:bootblock | 1 | 37 | 1 |
| logged disk load from Paperboy 2.adf boot-block load | 1 | 99 | 2 |
| logged disk load from Paperboy 2.adf boot-block load | 1 | 107 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 226 | 20 |
| Paperboy 2.adf bytes 11264-12800 (code never loaded by a reference run) | 1 | 272 | 15 |
| Paperboy 2.adf bytes 14336-75264 (code never loaded by a reference run) | 1 | 1349 | 131 |

## Cases handled

- Paperboy 2/Paperboy 2.adf: custom-format (non-DOS) disk, 1744 non-empty blocks: matched against track-loaded segments
- Paperboy 2/Paperboy 2.adf: the boot block reads 5632 bytes from disk offset 5632 to an address (found statically); recovered as a unit
- Paperboy 2/Paperboy 2.adf: the boot block reads 24064 bytes from disk offset 877056 to an address (found statically); recovered as a unit
- runtime segment an address: 11 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Paperboy 2/Paperboy 2.adf: bytes 11264-12800 look like code no run loaded: recovered position-independently (load address unknown)
- Paperboy 2/Paperboy 2.adf: bytes 14336-75264 look like code no run loaded: recovered position-independently (load address unknown)
- Paperboy 2/Paperboy 2.adf: 4 logged loads cover 92160 bytes of the image
- Paperboy 2/Paperboy 2.adf: 3 track-loaded blocks found in recovered runtime segments and classified through them
- Paperboy 2/Paperboy 2.adf: blocks 159-1712 (bytes 81408-877056) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.66)
- 1 packed track region(s), 4608 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Paperboy 2.adf:bootblock

- `initialize_io_request`: Sets up an I/O request structure with command code 2 and various data values, then calls the OS I/O handler twice with different parameters before returning.

### logged disk load from Paperboy 2.adf boot-block load

- `bit_rotation_and_store`: Rotates bits in a value and stores the result to a memory location while updating a status register.
- `bit_shift_loop`: Performs bit shifting operations in a loop that processes input values and calls another routine when a condition is met.

### logged disk load from Paperboy 2.adf boot-block load

- `bit_rotation_and_store_v2`: Performs bit rotation operations on data and stores results to memory locations with status updates.
- `bit_shift_loop_v2`: Processes data through bit manipulation and looping operations, calling another routine under specific conditions.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `compare_and_advance`: Compares a value from memory with a parameter, advances a pointer when they don't match, and recursively calls another routine when the value equals -1.
- `setup_linked_list_node`: Initializes a linked list node structure by copying data between pointers, setting various fields including a timestamp, and calling library functions to manage the node.
- `update_animation_state`: Updates animation state variables based on input parameters, performs bit manipulation operations, and modifies global flags related to animation processing.
- `call_library_vector_270`: Library stub: loads a library base from a global variable and calls the library function at offset minus 270 of that base, returning its result to the caller.
- `configure_render_target`: Sets up rendering target parameters including a command byte, memory addresses, and various data fields, then calls library functions based on a comparison result.
- `frag_movea_jsr_move_adda_rts`: Short code fragment that copies the memory at an offset from a4 to a6, then calls another routine, then copies the memory at an offset from a7 to d0, then adds 8 to a7, then returns.
- `frag_cmpi_beq_clr_move_movea_jsr_rts`: Short code fragment that compares the memory at an offset from a7 with 0, then branches if the last result was zero, then clears d0, then copies the memory at an offset from a7 to d0, then copies the memory at an offset from a7 to a1, then copies the memory at an offset from a4 to a6, then calls another routine, then returns.
- `frag_movea_move_lsl_or_jsr_rts`: Short code fragment that copies the memory at an offset from a4 to a6, then copies an address to d1, then copies the memory at an offset from a7 to d2, then shifts d2 left by 1, then merges d2 into d1, then calls another routine, then returns.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `frag_movea_move_clr_lsl_jsr_rts`: Short code fragment that copies the memory at an offset from a4 to a6, then copies the memory at an offset from a7 to d0, then clears d1, then copies the memory at an offset from a7 to d1, then shifts d1 left by 1, then calls another routine, then returns.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `frag_movea_cmpi_beq_jsr_tst_moveq_rts`: Short code fragment that copies the memory at an offset from a4 to a0, then compares the memory at an offset from a0 with 0, then branches if the last result was zero, then copies the memory at an offset from a4 to a1, then copies the memory at an offset from a4 to a6, then calls another routine, then tests d0, then branches if the last result was zero, then loads 1 into d0, then returns.
- `tiny_move_rts`: Small routine of 2 instructions that copies 1 to d0, then returns.
- `clear_flag_and_call`: Checks a byte at offset 56 of a structure, and if it is non-zero, calls two library routines and then clears that byte.
- `frag_move_bne_bra`: Short code fragment that copies the memory at an offset from a1 to d0, then branches if the last result was not zero, then copies 8 to a fixed memory address, then copies 1024 to a fixed memory address, then jumps to another point in the code.
- `frag_subq_move_bne_rts`: Short code fragment that subtracts 1 from d0, then copies d0 to the memory at an offset from a1, then branches if the last result was not zero, then copies 1 to a fixed memory address, then copies 1024 to a fixed memory address, then returns.
- `frag_suba_cmpi_bne_beq_adda_rts`: Short code fragment that subtracts 6 from a7, then compares the memory at an offset from a7 with 3, then branches if the last result was not zero, then compares the memory at an offset from a4 with 0, then branches if the last result was zero, then adds 6 to a7, then returns.
- `setup_audio_dma`: Configures audio DMA settings by writing values to hardware registers, updates a table entry, waits for a period, and enables specific interrupt and DMA channels.
- `frag_clr_move_lsl_rts`: Short code fragment that clears d0, then copies the memory at an offset from a7 to d0, then copies 1 to d1, then shifts d1 left by d0, then copies d1 to a fixed memory address, then returns.
- `call_library_vector_114`: Library stub: loads a library base from a global variable and calls the library function at offset minus 114 of that base, returning its result to the caller.

### Paperboy 2.adf bytes 11264-12800 (code never loaded by a reference run)

- `copy_pattern_data`: Copies byte data from source to multiple destination locations using indexed addressing, performs boundary checks, and advances pointers in a loop.
- `validate_and_copy_data`: Validates a value against a threshold, calls the debug function when exceeded, then copies byte data to multiple destinations using indexed addressing in a loop.
- `coordinate_validation`: Validates coordinate boundaries and performs memory copying operations when coordinates exceed certain limits.
- `swap_pattern_data`: Swaps byte values between two memory locations using indexed addressing, performs boundary checks, and advances pointers in nested loops to process multiple rows.
- `update_flag_byte`: Updates a byte value in memory and sets two other bytes to one when the input does not match the current value, then returns.
- `decode_packed_palette_indices`: Allocates stack space, iterates over packed byte pairs, combines selected bit fields into output indices, updates source count and destination index, then branches onward.
- `release_twelve_stack_bytes`: Adds twelve bytes to the stack pointer and returns, completing the stack cleanup for the preceding decoder.
- `draw_indexed_pixels_five_planes`: Calculates a destination bit position, reads indexed source bytes, clears then conditionally sets corresponding bits across five bitplane pointers, advances positions, restores a4, and returns.
- `frag_cmpi_bcs_subi_move_andi_rts`: Short code fragment that compares the memory at an offset from a7 with 7680, then branches if the carry flag is set, then subtracts 7680 from the memory at an offset from a7, then copies the memory at an offset from a7 to d0, then copies d0 to the memory at an offset from a4, then copies the memory at an offset from a7 to d0, then masks d0 with 7, then copies d0 to the memory at an offset from a4, then returns.
- `boundary_check_and_copy`: Checks boundary conditions and performs memory copying operations when specific thresholds are exceeded.
- `frag_bchg_movea_move_jsr_rts`: Short code fragment that flips bit d3 of the memory at an offset from a2, then copies the memory at an offset from a4 to a6, then copies the memory at an offset from a7 to d1, then calls another routine, then returns.
- `call_library_vector_42`: Library stub: loads a library base from a global variable and calls the library function at offset minus 42 of that base, returning its result to the caller.
- `call_library_vector_30`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `call_library_vector_66`: Library stub: loads a library base from a global variable and calls the library function at offset minus 66 of that base, returning its result to the caller.
- `call_library_with_mode_one`: Leaves d4 unchanged, loads one into d3, calls the library vector through a6, and returns.

### Paperboy 2.adf bytes 14336-75264 (code never loaded by a reference run)

- `initialize_structure_fields`: Sets up various fields in a data structure including width, pointers, and coordinates, then makes two operating system calls before returning.
- `setup_and_call_os_function`: Configures fields in a data structure with width, pointers, and coordinates, then calls an operating system function before returning.
- `call_library_vector_570`: Library stub: loads a library base from a global variable and calls the library function at offset minus 570 of that base, returning its result to the caller.
- `call_library_vector_492`: Library stub: loads a library base from a global variable and calls the library function at offset minus 492 of that base, returning its result to the caller.
- `call_library_vector_552`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `frag_movea_lea_move_clr_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then loads the address of the memory at an offset from a0 into a1, then copies a1 to the memory at a0, then clears the memory at an offset from a0, then copies a0 to the memory at an offset from a0, then returns.
- `conditional_os_calls`: Calls one operating system function with parameters, checks the result, and if non-zero calls another operating system function before returning.
- `clear_d0_byte_and_pop_word`: Clears the low byte of d0, removes two bytes from the stack, and returns zero in that byte.
- `frag_move_clr_adda_rts`: Short code fragment that copies d6 to the memory at an offset from a1, then clears the memory at an offset from a4, then adds 2 to a7, then returns.
- `copy_increment_local_value`: Pushes the address of local storage relative to a4, calls copy_and_increment, removes the argument, and returns.
- `copy_and_increment`: Copies bytes from a source location to a destination table, increments an index, and resets it when reaching a limit.
- `fill_and_copy_bytes`: Fills a memory region with spaces, then copies six bytes from a parameter to a specific offset in the same region.
- `byte_comparison`: Compares bytes from two memory locations and returns a value based on the comparison results.
- `compare_and_branch`: Loads a byte from memory, compares it with another value from a different memory location, and branches based on the comparison result.
- `frag_cmpi_beq_addq_bra`: Short code fragment that compares the memory at an offset from a7 with 5, then branches if the last result was zero, then adds 1 to the memory at an offset from a7, then jumps to another point in the code.
- `tiny_move_adda_rts`: Small routine of 3 instructions that copies 1 to d0, then adds 2 to a7, then returns.
- `frag_movea_move_clr_adda_rts`: Short code fragment that copies the memory at an offset from a4 to a0, then copies 208 to the memory at an offset from a0, then copies the memory at an offset from a4 to a0, then clears the memory at an offset from a0, then adds 2 to a7, then returns.
- `coordinate_normalization`: Calculates coordinate differences, applies negation when needed, and scales values while setting flags in a structure.
- `negate_and_store_coordinates`: Negates two word values if corresponding flags are non-zero, then stores the negated values to specific offsets in a structure.
- `load_and_process_coordinates`: Loads coordinate values from a global structure, processes them based on conditional flags, and prepares parameters for subsequent routine calls.
- `extract_nibble_and_clear_output`: Allocates four stack bytes, extracts a four-bit field from a stack byte, stores it locally, and clears the pointed output when the field is zero.
- `store_shifted_byte_for_mode_eight`: When the local mode byte equals eight, shifts another stack byte right twice, stores it through the output pointer, and branches onward.
- `calculate_signed_pair_outputs`: Uses a table byte and multiplication fragment to derive one output, negates it for negative input, derives a second mode field, and clears its destination when zero.
- `store_second_shifted_mode_byte`: When the local mode byte equals eight, shifts a stack byte right twice, stores it through the second output pointer, and branches onward.
- `calculate_signed_primary_output`: Uses an indexed table value and multiplication fragment, shifts the result right twice, stores it through a stack pointer, optionally negates it, cleans the stack, and returns.
- `add_vertical_offset_or_return_zero`: Allocates eighteen stack bytes, adds an a4 word to a stack coordinate, and if the result is negative clears d0, releases the space, and returns.
- `scan_backward_coordinate_band`: Loads a table pointer, compares a stack coordinate with each record boundary, moves backward by six bytes while below it, and continues at the next stage.
- `scan_forward_coordinate_band`: Compares a stack coordinate with the upper boundary of six-byte records, advances the pointer while not below it, stores the pointer, and repeats.
- `derive_wrapped_tile_coordinates`: Subtracts record offsets, scales coordinates, maps a record byte through a fragment, adds a global horizontal offset, and wraps a negative coordinate by 640.
- `wrap_coordinate_below_640`: Repeatedly compares a stack word with 640 and subtracts 640 while it is not lower, leaving the normalized coordinate for following code.
- `apply_directional_coordinate_adjustment`: Scales a stack coordinate, looks up a direction byte, and when it equals 32 adds another local byte to the scaled result before branching onward.
- `find_matching_region_entry`: Adjusts a coordinate for one direction, selects a region list, compares horizontal and vertical bounds, records the entry type, and returns after clearing globals for unsupported entries.
- `compute_region_dimensions`: Adds each pair of boundary bytes, doubles both sums into two a4 words, and for direction 32 subtracts the vertical dimension from the horizontal value.
- `adjust_mirrored_region_position`: For direction 224, combines stored dimensions, adds record offsets, and for entry types at least sixteen subtracts global offsets from the two result words.
- `compute_region_midpoint_flag`: Averages two horizontal boundary bytes into an a4 word, compares a local coordinate with its low byte, and clears the word when the coordinate is smaller.
- `frag_move_adda_rts`: Short code fragment that copies 1 to the memory at an offset from a4, then copies the memory at an offset from a7 to d0, then adds 18 to a7, then returns.
- `advance_region_entry_pointer`: Adds six to the region pointer stored on the stack and branches back to continue scanning entries.
- `return_zero_after_frame_cleanup`: Clears the low byte of d0, removes eighteen bytes from the stack, and returns zero.
- `select_vertical_band_pointer`: Allocates four stack bytes, adds a global vertical offset with a floor of zero, then walks backward through six-byte records while below their lower boundary.
- `advance_to_matching_vertical_band`: Compares the stack coordinate against each record upper boundary, advances the stored pointer by six bytes until lower, then continues onward.
- `return_selected_band_pointer`: Moves the selected pointer from the stack into d0, releases four stack bytes, and returns it.
- `initialize_scroll_band_lookup`: Allocates stack storage, copies a global word and table pointer, and walks backward through six-byte records while a positive coordinate is below their boundary.
- `advance_scroll_band_and_toggle`: Advances through six-byte records until the coordinate is below the upper bound, toggling a global word between zero and 256 after each advance.
- `clear_scroll_toggle_and_rescan`: Clears the global scroll toggle word and branches back to repeat the current band comparison.
- `calculate_band_scroll_values`: Subtracts the selected band origin, scales the result, calls multiplication, stores the next boundary globally, adjusts a second coordinate, and wraps negative values by 640.
- `wrap_scroll_value_below_640`: Repeatedly compares a stack word against 640 and subtracts 640 until it is lower, then continues with following scroll calculations.
- `finalize_scroll_data_pointers`: Scales and stores the wrapped coordinate, maps a record byte, selects a longword table entry, writes two adjusted global pointers, releases twelve stack bytes, and returns.
- `frag_cmpi_bcc_clr_move_lea_andi_rts`: Short code fragment that compares the memory at an offset from a7 with 52, then branches if the carry flag is clear, then clears d0, then copies the memory at an offset from a7 to d0, then loads the address of the memory at an offset from a4 into a0, then copies an indexed entry from a0 to d0, then masks d0 with 63, then returns.
- `frag_move_subi_rts`: Short code fragment that copies the memory at an offset from a7 to d0, then subtracts 52 from d0, then returns.
- `initialize_table_entries`: Initializes a table with zero values and sets an initial value at a specific offset before returning.
- `choose_default_text_code`: Allocates six stack bytes, tests an input byte, stores decimal 14 as the local code when it is zero, and branches onward.
- `load_text_code_width`: Stores decimal 52 as a local code, clears an index byte, loads a width from an a4 table, substitutes decimal 32 when zero, and branches onward.
- `build_six_byte_text_buffer`: Generates table-based character bytes into a six-byte buffer, handles trailing spaces by shifting earlier bytes right, and continues until the buffer is populated.
- `insert_leading_space_byte`: Loads the output pointer from the stack, writes decimal 32 to its first byte, and branches back into the shifting logic.
- `release_six_stack_bytes`: Adds six bytes to the stack pointer and returns after the text-buffer construction path.
- `dispatch_global_word_value`: Pushes a global word from a4, calls another operation with it, removes the argument, and returns.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `update_status_flags`: Sets a word value at a calculated offset in memory and performs bitwise OR operation on a byte pointer, then clears two bytes in a table starting at an offset from a global variable.
- `frag_movea_move_rts`: Short code fragment that copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to a2, then copies the memory at an offset from a1 to a3, then copies a1 to the memory at a2, then copies a3 to the memory at an offset from a2, then copies a2 to the memory at a3, then copies a2 to the memory at an offset from a1, then returns.
- `insert_node_and_release_owner`: Links a node between two neighboring list nodes by updating forward and backward pointers, then calls a release operation for the owner and returns.
- `test_self_linked_list_node`: Loads a node pointer and its forward link, compares that link with the node, returns one in d0 when equal, otherwise branches to the false result.
- `return_false_byte`: Clears the low byte of d0 and returns false.
- `frag_movea_move_rts_2`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to the memory at a0, then copies the memory at an offset from a7 to a0, then copies a0 to the memory at an offset from a0, then returns.
- `frag_movea_cmpa_beq_move_rts`: Short code fragment that copies the memory at an offset from a7 to a1, then copies the memory at a1 to a2, then compares a2 with a1, then branches if the last result was zero, then copies the memory at an offset from a1 to a0, then copies a2 to the memory at a0, then copies a0 to the memory at an offset from a2, then copies a1 to the memory at a1, then returns.
- `rearrange_linked_list`: Reorganizes elements in a linked list structure by updating pointers and swapping node positions based on comparison of short integer values.
- `frag_ori_move_adda_rts`: Short code fragment that merges 14 into d4, then copies the memory at an offset from a7 to d0, then copies d0 to the memory at an offset from a4, then adds 16 to a7, then returns.
- `update_memory_pointer`: Calculates a memory address by adding a word value to a pointer, compares it with another address, and updates the first pointer if they match.
- `frag_movea_move_adda_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to a1, then copies a0 to the memory at a1, then adds 16 to a7, then returns.
- `clear_pointed_longword`: Loads a pointer from a4 storage, clears the longword at that pointer, and returns.
- `frag_ori_movea_clr_adda_rts`: Short code fragment that merges 14 into d2, then copies the memory at an offset from a7 to a0, then clears the memory at a0, then clears d0, then adds 10 to a7, then returns.
- `store_word_and_update_pointers`: Copies a word from one memory location to another offset, then updates several pointers in a data structure based on values from the stack.
- `frag_move_ext_asl_movea_add_rts`: Short code fragment that copies the memory at an offset from a7 to d0, then sign-extends d0, then shifts d0 left by 8, then copies the memory at an offset from a7 to a0, then adds d0 to the memory at a0, then returns.
- `return_extend_flag_in_d0`: Clears d0, rotates the extend flag into its low bit, and returns either zero or one.
- `frag_clr_move_mulu_rts`: Short code fragment that clears d0, then clears d1, then copies the memory at an offset from a7 to d0, then copies the memory at an offset from a7 to d1, then multiplies d0 by d1 (unsigned), then returns.
- `modify_byte_array`: Updates a byte array by setting specific bits and modifying elements based on index calculations from global variables.
- `initialize_and_increment_counter`: Initializes two bytes in memory to specific values, then increments a counter in a loop until it reaches a maximum threshold.
- `check_or_append_byte_array_entry`: Checks an enable byte and indexed array entry, combines three bytes into a word, compares it with an argument, and otherwise branches to update array state.
- `clear_and_update_byte_array`: Clears and updates elements in a byte array using calculated indices from stack values and global variables.
- `frag_move_adda_rts_2`: Short code fragment that copies the memory at an offset from a7 to d0, then copies d0 to the memory at an offset from a4, then adds 4 to a7, then returns.
- `frag_sub_adda_addq_rts`: Short code fragment that subtracts the memory just below a0 (moving a0 down) from d1, then adds 8 to a7, then adds 1 to the memory at an offset from a4, then adds 8 to a7, then returns.
- `frag_adda_clr_rts`: Short code fragment that adds 2 to a7, then clears the memory at an offset from a4 (3 times in a row), then returns.
- `frag_ori_move_adda_rts_2`: Short code fragment that merges 252 into d1, then merges 117 into d2, then copies 1 to d0, then adds 2 to a7, then returns.
- `unlink_supplied_list_node`: Pushes the supplied node pointer, calls the list unlink operation, removes the argument, and returns.
- `release_supplied_list_node`: Pushes the supplied node pointer, calls the node release operation, removes the argument, and returns.
- `expire_counted_list_nodes`: Walks a linked list, decrements each node byte counter, and when it reaches zero unlinks the node and moves it to another list.
- `release_eight_stack_bytes`: Adds eight bytes to the stack pointer and returns after the counted-list traversal finishes.
- `set_flag_and_call_routine`: Sets a flag byte to one if it's zero, stores a value in memory, then calls another routine with parameters from the stack.
- `flag_increment_and_call`: Increments a counter and calls another routine if the counter is non-zero, otherwise returns immediately.
- `setup_data_structure`: Initializes fields in a data structure including a word value and pointers to function addresses, then sets up a jump table entry.
- `frag_move_lea_movea_bsr_adda_rts`: Short code fragment that copies a0 to the memory at an offset from a1, then loads the address of the memory at an offset from a4 into a0, then copies a0 to the stack, then copies the memory at an offset from a7 to a0, then copies a0 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_movea_clr_adda_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then clears the memory at a0, then clears d0, then adds 4 to a7, then returns.
- `set_global_flag_one`: Passes the address of a global flag and the byte value one to set_flag_and_call_routine, removes six argument bytes, and returns.
- `set_global_flag_from_argument`: Passes the address of a global flag and a caller-supplied byte to set_flag_and_call_routine, removes six argument bytes, and returns.
- `validate_and_copy_pointer`: Compares an address with a stored value, updates a pointer if they match, then calls another routine with the updated pointer as parameter.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_movea_rts`: Short code fragment that copies the memory at an offset from a4 to a7, then returns.
- `frag_move_clr_lea_adda_rts`: Short code fragment that copies the memory at an offset from a7 to d0, then clears d1, then copies the memory at an offset from a7 to d1, then loads the address of the memory at an offset from a4 into a0, then copies d0 to an indexed entry from a0, then adds 32 to a7, then returns.
- `frag_clr_move_lea_adda_rts`: Short code fragment that clears d0, then copies the memory at an offset from a7 to d0, then loads the address of the memory at an offset from a4 into a0, then clears an indexed entry from a0, then adds 10 to a7, then returns.
- `set_pending_object_flag`: If the global flag is clear and the object has links and data, calls a predicate and sets the flag to one when d0 is nonzero.
- `release_and_clear_object_fields`: Calls the node release operation for the supplied object, then clears its words, bytes, longword pointer, and status fields before returning.
- `release_object_and_clear_state`: Pushes the object address, calls the release operation, clears two long state fields and one byte field, then returns.
- `return_zero_byte`: Clears the low byte of d0 and returns it as zero.
- `prepare_bounds_from_object`: Reserves four stack bytes, loads an object through a0, compares its self pointer, then branches according to a signed word field.
- `calculate_clamped_object_bounds`: Reads object position and extent words, clamps calculated bounds to 304, 176, and zero, then branches according to their ordering.
- `test_incremented_lower_bound`: Loads an object word, increments it, stores the result on the stack, compares bounds, and returns one when the lower bound is smaller.
- `return_zero_and_drop_local`: Clears the low byte of d0, removes four local stack bytes, and returns.
- `update_key_and_rearrange_list`: Compares an input word with an object field, updates it when different, then passes the object and list address to a rearrangement call.
- `reserve_and_release_four_bytes`: Subtracts four bytes from a7, immediately adds those four bytes back, and returns without changing other registers or memory.
- `return_zero_if_equal_flag`: Branches away when the condition flags indicate inequality; otherwise it clears the low byte of d0 and returns.
- `return_one_byte`: Writes one into the low byte of d0 and returns.
- `compare_object_long_fields`: Loads two long fields from an object, compares them, and returns one in d0 only when they are equal.
- `return_false_byte_2`: Clears the low byte of d0 and returns a false value.
- `initialize_structure`: Sets up a data structure with maximum values, flags, and copies input parameters to specific offsets while clearing a counter.
- `get_object_first_long_field`: Loads the object pointer from the stack, reads its first long field into d0, and returns.
- `update_minimum_and_dirty_flag`: Compares an input long with an object limit, replaces the limit when appropriate, and sets a state byte when the values differ.
- `frag_move_movea_rts`: Short code fragment that copies the memory at an offset from a7 to d0, then copies the memory at an offset from a7 to a0, then copies d0 to the memory at an offset from a0, then returns.
- `get_object_second_long_field`: Loads the object pointer from the stack, reads its second long field into d0, and returns.
- `frag_move_swap_clr_lsr_add_rts`: Short code fragment that copies the memory at an offset from a7 to d0, then swaps the halves of d0, then clears d0, then shifts d0 right by 2, then adds the memory at an offset from a7 to d0, then returns.
- `store_global_control_byte`: Loads an argument byte from the stack into d0, stores it in an a4-relative control byte, and returns.
- `frag_movea_clr_adda_rts_2`: Short code fragment that copies the memory at an offset from a7 to a0, then clears the memory at an offset from a0, then adds 10 to a7, then returns.
- `frag_or_adda_movea_clr_rts`: Short code fragment that merges d3 into the memory at a4 (advancing a4), then adds 12 to a7, then copies the memory at an offset from a7 to a0, then clears the memory at an offset from a0, then adds 4 to a7, then returns.
- `clear_pending_state_byte`: Clears one a4-relative state byte and returns without modifying any data register.
- `frag_ori_adda_rts`: Short code fragment that merges 0 into an indexed entry from a0, then adds 12 to a7, then adds 4 to a7, then returns.
- `clear_pending_state_and_pointer`: Reserves stack space, tests and clears a state byte, calls its clearing entry, and conditionally clears an a4-relative long pointer.
- `frag_move_add_clr_adda_rts`: Short code fragment that copies the memory at an offset from a4 to d0, then adds the memory at an offset from a7 to d0, then copies d0 to the memory at an offset from a4, then copies the memory at an offset from a4 to d0, then copies d0 to the memory at an offset from a4, then copies 1 to the memory at an offset from a4, then clears the memory at an offset from a4, then adds 4 to a7, then returns.
- `frag_cmpi_beq_subq_adda_rts`: Short code fragment that compares the memory at an offset from a4 with 0, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a4, then adds 20 to a7, then returns.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `emit_carriage_return_line_feed`: Pushes decimal 13 and calls an output entry, then pushes decimal 10, calls it again, restores a7, and returns.
- `emit_zero_terminated_bytes`: Indexes bytes from the supplied pointer, calls an output entry for each nonzero byte, increments the byte index, and repeats until zero.
- `drop_two_bytes_and_return`: Adds two bytes to a7 and returns without changing registers or memory.
- `frag_movea_clr_adda_rts_3`: Short code fragment that copies the memory at an offset from a7 to a0, then clears the memory at a0, then clears d0, then adds 14 to a7, then returns.
