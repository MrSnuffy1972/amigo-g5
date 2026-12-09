# Game 6272 (icerunner (1991)(magic soft)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06272). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (926176 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 21 raw-word lines |
| Functions named and described | pass, 198 of 198 named (0 author symbols), 198 of 198 described (84 by rule, 103 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3164 of 3164 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 4356 of 4356 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 5939 |
| code | 17504 |
| data | 4158 |
| padding | 15 |
| unused | 898560 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Icerunner (1991)(Magic Soft).adf:bootblock | 1 | 8 | 1 |
| logged disk load from Icerunner (1991)(Magic Soft).adf boot-block load | 1 | 89 | 9 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4259 | 188 |

## Cases handled

- icerunner (1991)(magic soft)/Icerunner (1991)(Magic Soft).adf: the boot block reads 5632 bytes from disk offset 0 to an address (found statically); recovered as a unit
- runtime segment an address: 3164 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 6 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 5 immediate, 1 displacement
- icerunner (1991)(magic soft)/Icerunner (1991)(Magic Soft).adf: 1 logged loads cover 0 bytes of the image

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Icerunner (1991)(Magic Soft).adf:bootblock

- `frag_lea_move_jsr_jmp`: Short code fragment that loads the address of a fixed memory address into a7, then copies a1 to the stack, then copies 2 to the memory at an offset from a1, then copies 5632 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies 0 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.

### logged disk load from Icerunner (1991)(Magic Soft).adf boot-block load

- `frag_ori_jmp`: Short code fragment that merges 174 into the memory at an offset from a4, then jumps to another point in the code.
- `configure_cop1_and_jump`: Pops a return address into a1, writes four fields into the structure at that address (a type value of 2, a size of 33280, and two load addresses), then calls through a library offset to load a program.
- `frag_lea_jsr_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then loads the address of a fixed memory address into a6, then copies 42992 to the memory at an offset from a6, then copies an address to the memory at an offset from a6, then copies 0 to the memory at an offset from a6, then returns.
- `frag_movea_cmpi_bne_bsr_rts`: Short code fragment that copies a0 to a5, then compares the memory at a0 with an address, then branches if the last result was not zero, then calls another routine, then copies a5 to a0, then calls another routine, then returns.
- `unpack_chunked_hex_data`: Walks a linked list of chunks starting at offset 12 in the structure pointed to by a0, following each chunk's size field until it finds a four-byte tag matching the ASCII string 'CMAP'. Once found, it decodes (count / 3 - 1) three-byte groups into seven-bit values using nibble-shifting and stores them as consecutive words into a table at offset 2048.
- `decompress_body_chunk_data`: Walks a linked list of chunks from the structure in a0 to find one tagged with the fourcc 'BODY', then decodes RLE-compressed data into the buffer at a1.
- `frag_neg_ext_move_dbra_bra`: Short code fragment that negates d0, then sign-extends d0, then copies the memory at a0 (advancing a0) to d1, then copies d1 to the memory at a1 (advancing a1), then loops back while counting down d0, then jumps to another point in the code.
- `frag_cmpa_beq_move_bra`: Short code fragment that compares a2 with a0, then branches if the last result was zero, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_and_render_display_2`: Sets up the stack pointer, clears a global word at offset 384 of the structure in a6 and another global word, stores an absolute address into offset 128 of the structure in a6, then calls numerous subroutines to initialize display pointers, load graphics tables, and reset game state.
- `decode_compressed_text_to_buffer`: Loops 307 times reading bytes from a source table at a fixed address.
- `advance_pseudo_random_number`: Multiplies the signed 16-bit value at offset 6 of the structure in a6 by a global 16-bit variable, adds 18707 to the product, and stores the result back into that global variable.
- `wait_for_fire_button_press`: Checks that a global byte is negative, then tests bit 7 of the CIAA_PRA register at address a fixed address.
- `poll_cia_fire_button_state`: Reads bit 7 of the CIAA_PRA register and calls two subroutines to check joystick fire buttons on ports 1 and 2.
- `frag_btst_beq_bsr_bra`: Short code fragment that tests bit 7 of a fixed memory address, then branches if the last result was zero, then calls another routine, then branches if the last result was zero, then jumps to another point in the code.
- `frag_btst_beq_bsr_bra_2`: Short code fragment that tests bit 6 of a fixed memory address, then branches if the last result was zero, then calls another routine, then branches if the last result was zero, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then jumps to another point in the code.
- `dispatch_event_and_update_screen`: Extracts bits 8 and 9 plus bit 0 from a word at offset 12 of the structure in a6, computes a jump-table index by adding the shifted value to the masked result, and returns the corresponding table entry.
- `initialize_game_and_render_display`: Calls three sub-routines in sequence, then tests a global word and returns early if it is nonzero or clears it to zero.
- `format_text_into_record`: Searches a table of 10 entries for a non-space character via an index lookup, then copies that entry's characters into a 16-byte record starting at offset 4, padding with spaces before and after the text to center it within the field.
- `initialize_level_state_variables`: Stores a pointer to a global variable into another global, clears a word at offset 4 of that structure, then fills a buffer starting at a fixed address with the word value 8224 (two ASCII spaces) until it encounters a sentinel value of negative one.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 10 to d0, then copies 45 to the memory at an offset from a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then returns.
- `initialize_level_and_render_scene`: Calls several sub-routines in sequence, clears a 16-bit global field to zero, loads a table address into a pointer variable, then calls further sub-routines for sprite spawning, tile-map building, and display initialization.
- `reset_global_state_and_process_list`: Calls another routine then zeroes approximately twenty-six word and long fields across two global variable regions, setting a few to specific constants like 2 and 16.
- `reset_game_state_globals`: Clears multiple global variables by storing zero into words at offsets 5AC8, 0494, 13CE, 22E4, and 22E6, stores negative one as a long into two consecutive words, writes the value 24 to four hardware register addresses, stores 4 as a byte into two global bytes, and clears two longs to zero.
- `initialize_structure_at_a5`: Clears or sets specific fields of the structure pointed to by a5: stores 2 at offset 4, 32 at offset 20, 50 at offset 28, and zeros at offsets 6, 14, 16, 18, 30, 32, 34, 38, 40 (long), and 44 (byte).
- `copy_bytes_to_display_buffer`: Loads a pointer from a global variable into a0, loads the address of a fixed buffer at offset 285F8 into a1, then copies six bytes one at a time from the source through a0 to the destination through a1.
- `frag_lea_bsr_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a5, then calls another routine (3 times in a row), then loads the address of a fixed memory address into a0, then copies 351 to d0, then copies 65535 to the memory at a0 (advancing a0), then loops back while counting down d0, then calls another routine, then returns.
- `duplicate_word_table_pair`: Calls another routine with two table addresses in a1 and a4, then copies 351 words from the source table at one address into two separate destination tables using a dbra loop that increments all three pointers each iteration.
- `frag_move_cmp_beq_dbra_rts`: Short code fragment that copies the memory at an offset from a6 to d1, then compares d1 with the memory at an offset from a6, then branches if the last result was zero, then loops back while counting down d0, then returns.
- `frag_move_andi_cmpi_bne_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with an address, then compares d0 with 16384, then branches if the last result was not zero, then returns.
- `frag_bsr_bchg_beq`: Short code fragment that calls another routine, then flips bit 1 of a fixed memory address, then branches if the last result was zero.
- `set_display_pointer_table`: Stores an absolute address into offset 128 of the structure in a6, then writes that address plus three additional long constants (3a6c0, 5e55e, 5f286) to four consecutive global long variables at offsets 25280, 28476, 28472, and 2846e.
- `frag_move_bra_2`: Short code fragment that copies 0 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bsr_rts`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address, then calls another routine, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then calls another routine (2 times in a row), then returns.
- `initialize_level_data_and_display`: Copies a global word between two addresses, then checks whether a pointer at a global address exceeds a threshold before proceeding.
- `frag_movea_bsr_lea_rts`: Short code fragment that copies a fixed memory address to a1, then copies a fixed memory address to a4, then calls another routine, then loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a4, then calls another routine, then returns.
- `update_object_timers_and_states`: Calls six sub-routines, clears registers d0 through d7 to zero, then processes seven object structures at fixed addresses spaced 64 bytes apart.
- `process_active_structure_slots`: Tests the word at offset 38 of seven structures spaced 64 bytes apart starting from a global base address.
- `frag_bsr_movea_lea_moveq_rts`: Short code fragment that calls another routine, then copies a fixed memory address to a1, then copies a fixed memory address to a3, then loads the address of a fixed memory address into a0, then loads 0 into d0, then loads 17 into d1, then calls another routine, then returns.
- `frag_movea_lea_moveq_bsr_rts`: Short code fragment that copies a fixed memory address to a1, then copies a fixed memory address to a3, then loads the address of a fixed memory address into a0, then loads 0 into d0, then loads 28 into d1, then calls another routine, then returns.
- `frag_lea_move_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 255 to d0, then calls another routine, then loads the address of a fixed memory address into a0, then copies 255 to d0, then calls another routine, then loads the address of a fixed memory address into a0, then copies 255 to d0, then calls another routine, then returns.
- `frag_lea_move_bsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies 329 to d0, then calls another routine, then loads the address of a fixed memory address into a0, then copies 329 to d0, then calls another routine, then returns.
- `frag_move_dbra_rts`: Short code fragment that copies an address to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `spawn_sprites_from_level_data`: Calls a routine with argument 6, then loops 393 times checking whether bits masked by a fixed address at offset 4 of the structure in a6 equal 16384.
- `run_timed_sprite_animation_sequence`: Loops 393 times, each iteration polling a status word at offset 4 of the structure in a6 masked with a fixed bit pattern until it equals a target value, then calling a routine to check conditions.
- `run_alternate_timed_sprite_animation`: Loops 132 times using the same polling pattern as another similar routine, waiting on a masked status word at offset 4 of the structure in a6 to match a target value.
- `run_third_timed_sprite_animation_sequence`: Loops 261 times, polling a masked status word at offset 4 of the structure in a6 until it matches a target value.
- `frag_move_subq_bne_rts`: Short code fragment that copies 4096 to d1, then subtracts 1 from d1, then branches if the last result was not zero, then returns.
- `allocate_sprite_entry_from_pool`: Scans a linked list of eight-byte entries starting at a global pointer for one whose first word is negative, then marks it with type 5 and stores d0 at offset 2 and zero at offset 6.
- `process_sprite_event_flags`: Walks a linked list of eight-byte entries starting at a global pointer to find one whose first word is negative, then branches on bits 2 and 3 of the byte at offset 1 of the structure in a1.
- `compute_screen_position_offset`: Sets bit 10 in the byte at a1, adds 8 to a word at a5 then masks it with fff0 to align it.
- `frag_tst_beq_movea_btst_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies a fixed memory address to a4, then tests bit 6 of the memory at a4, then jumps to another point in the code, then tests bit 7 of a fixed memory address, then jumps to another point in the code.
- `dispatch_object_movement_by_type`: Tests bit 6 of the CIAA_PRA register and three nonzero word fields at offsets 14, 20, and 24 of the structure in a5, returning early if any are set.
- `update_sprite_animation_states`: Loops over an array of 16-byte sprite entries, each with a state field at offset 10, advancing animation by incrementing or decrementing the frame counter at offset 0 and the sub-tick counter at offset 2 based on the current state.
- `iterate_entries_calling_render_routines`: Loops over a table of entries starting at a fixed global address, reading three consecutive words (offsets 0, 1, and 2) into d0, d1, and d7 respectively, incrementing d7 by 1 each iteration, then calls two subroutines with those values.
- `calculate_memory_address_from_coordinates`: Sign-extends d2 into d4, multiplies by 180, and adds a constant.
- `frag_movea_move_rts`: Short code fragment that copies a fixed memory address to a5, then copies d0 to the memory at a5 (advancing a5), then copies d2 to the memory at a5 (advancing a5), then copies d3 to the memory at a5 (advancing a5), then copies a5 to a fixed memory address, then copies an address to the memory at a5, then returns.
- `write_copper_list_display_registers`: Waits in a loop until bit 14 of the word at offset 2 of the structure in a6 is clear, then writes a series of long and word values to offsets 64 through 100 of that structure.
- `process_display_list_queue_entries`: Reads a pointer from a global variable into a5 and iterates through a queue starting at a fixed table.
- `frag_lea_move_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies 43 to d0, then copies an address to the memory at a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then returns.
- `process_sprite_animation_frame`: Processes sprite animation state by reading a type byte from a control structure, selecting a tile graphic offset based on that type (with special handling for types 0-3 using lookup tables and collision flags), decrementing a frame-delay counter, and when it reaches zero advancing to the next animation frame.
- `count_set_bits_and_scale_value`: Tests bits 15, 14, 13, and 12 of the word at offset 1024 of a2; for each bit that is set, adds 32 to d0.
- `compute_tile_pixel_offset`: Reads a word from the address in a2, masks it to 6 bits, and compares against constants 30, 32, 37, and 48 to select a branch.
- `update_hud_digit_displays`: Converts several single-byte global values into two-digit ASCII decimal strings (via divide by 10 and adding '0') and writes them into fixed display buffer locations, with a sign check that clamps negative values to zero before formatting.
- `format_number_into_buffer`: Converts the unsigned value in d0 to decimal digits by repeated division by 100 and 10, writing each digit character from a lookup table into a buffer at a0 starting at offset 5 and working backwards.
- `advance_scrolling_text_ticker`: Decrements a global delay counter; when it reaches zero, copies one byte from the current source data into a destination buffer at a global index offset.
- `build_sprite_tile_map_from_data`: Reads 16-bit entries from a source table pointed to by a0 until it encounters a sentinel value of -1.
- `initialize_object_with_color_tables`: Computes an offset by multiplying d1 by 2070 and adding d0, then if bit 14 of the word at offset 2 in a6 is clear, writes four color-related constants to offsets 64 through 103 of the structure in a6.
- `initialize_object_alternate_colors`: Computes an offset by multiplying d1 by 2070 and adding d0, then if bit 14 of the word at offset 2 in a6 is clear, writes a different set of four color constants to offsets 64 through 103 of the structure in a6.
- `frag_lea_moveq_move_cmpi_beq_addq_bra`: Short code fragment that loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a3, then loads 0 into d0, then loads 0 into d1, then copies the memory at a2 (advancing a2) to d0, then compares d0 with 255, then branches if the last result was zero, then copies d1 to an indexed entry from a3, then adds 1 to d1, then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_display_tile_array`: Iterates over a 21-row by 14-column grid of 16-bit words starting at a fixed memory address.
- `decode_tile_edge_flags`: Iterates over a 21-by-14 grid of 16-bit entries starting at a fixed address, reading each entry's source value from one kilobyte earlier in memory.
- `set_sprite_attribute_flags`: Iterates over a grid of 21 rows by 14 entries at a fixed memory address, testing bits in the current word and neighboring bytes to conditionally set bits 15, 14, 13, or 12 in a temporary register.
- `parse_command_stream_grid`: Reads bytes from a buffer in a5 across nested loops of 21 and 14 iterations, dispatching on byte values: 124 stores remaining loop counts into a pointer table, 48 loads an object pointer from a table in a0, 49 and 50 use fixed addresses, and 97 through 101 increment a global counter then call a helper routine.
- `frag_lea_move_bmi_cmp_bne_suba_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies the memory at a1 (advancing a1) to d1, then branches if the last result was negative, then compares d1 with d0, then branches if the last result was not zero, then subtracts an address from a1, then copies a1 to d0, then returns, then copies 31 to d0, then returns.
- `load_object_from_spawn_queue`: Reads a pointer from a global variable and loads a record containing a long signed value, a word, and another word.
- `emit_sprite_tile_entry`: Reads a type code at offset 4 of the structure in a5, adjusts it through several range checks against constants 15, 55, 65 and 67, then looks up two chip-memory pointers from a table at an absolute address scaled by the adjusted type.
- `update_sprite_animation_frame`: Compares the new direction value in d0 against the current direction at offset 6 of the structure in a5.
- `process_object_state_machine`: Decrements a countdown at offset 16 of the structure in a5, resetting it to 1 on underflow, then dispatches through a jump table indexed by the word at offset 32 to handle state transitions.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `write_four_smc_operands`: Contains four blocks each writing immediate values (8, 9, 13, or 17) into four fixed global memory locations followed by a return.
- `frag_move_rts`: Short code fragment that copies 8 to a fixed memory address (2 times in a row), then copies 18 to a fixed memory address, then copies 0 to a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies 16 to a fixed memory address (2 times in a row), then copies 0 to a fixed memory address, then copies 20 to a fixed memory address, then returns.
- `frag_move_lsl_lea_jsr`: Short code fragment that copies the memory at an offset from a5 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a3, then calls another routine.
- `find_nearby_active_object`: Walks a linked list from a global pointer, skipping entries that match the object in a5 or whose word at offset 38 is zero, and checks whether each candidate's x and y coordinates (offsets 0 and 2) are within 16 and 18 units of the reference object; returns -1 if the list ends with sentinel value -1, otherwise returns 0 when both axes are in range.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `frag_bra_15`: Short code fragment that jumps to another point in the code.
- `frag_bra_16`: Short code fragment that jumps to another point in the code.
- `frag_bra_btst_bne_moveq_rts`: Short code fragment that jumps to another point in the code, then tests bit 11 of the memory at an offset from a0, then branches if the last result was not zero, then loads 255 into d0, then returns, then tests bit 11 of the memory at an offset from a0, then branches if the last result was not zero, then loads 255 into d0, then returns.
- `check_bit_and_set_flags`: Tests bit 3 of byte at offset 2 of the structure in a0 and of byte at offset -32; if either is set it returns 0, otherwise returns -1; when both are clear it stores 1 into word offset 30 and 2 into word offset 4 of the structure in a5, sets bits 4 and 1 of byte 1 in a0, and writes 70 into word offset 32 of the structure in a5.
- `manage_sprite_tile_flip_state`: Checks a word at offset 18 of the structure in a5.
- `restore_sprite_tile_after_flip`: Sets bit 8 in the byte at a0, clears bit 2 of the next byte, writes the saved tile value from offset 18 of the structure in a5 into the word 1024 bytes before a0, zeroes offset 18, calls a helper routine to compute a new tile value, masks it to 6 bits, and ORs it into the hardware register word.
- `select_nearest_target_coordinates`: Reads two coordinate pairs from global variables at offsets 18552 and 18616, subtracts the object's coordinates from a5 to get deltas, then selects which pair to output into d4 and d5 based on flags at global offsets 18590 and 18654; when neither flag is set it compares squared distances using muls and addl, choosing the closer pair.
- `resolve_sprite_grid_direction`: Divides signed d4 by 16 and d5 by 18, then walks through a grid of 32-byte sprite entries starting from the pointer in a0, testing bits 4, 5, 6, and 7 of each entry's flag byte to find adjacent occupied slots.
- `scan_adjacent_sprite_slots_for_collision`: Decrements a counter in d2 and iterates over pairs of 32-byte sprite entries.
- `frag_lea_addi_bmi_moveq_rts`: Short code fragment that loads the address of the memory at an offset from a3 into a3, then adds 1 to d2, then branches if the last result was negative, then loads 0 into d0, then returns, then loads 255 into d0, then returns.
- `frag_move_rts_3`: Short code fragment that copies 0 to the memory at an offset from a5, then returns.
- `check_object_collision_and_expire`: Reads a word from offset -1024 of the structure in a0, masks it with 63, and compares against 31; based on that result and bit flags at offsets 1, -31, 33, -1, and 3 of the structure along with range checks on d1 (against 10 and 6) and d2 (against 11 and 7), it decides whether to branch to a collision handler or return.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `process_object_state_dispatch`: Calls another routine twice (the second only if a global variable is nonzero), masks the result with 60, and stores it at offset 32 of the structure in a5.
- `frag_bra_17`: Short code fragment that jumps to another point in the code.
- `frag_bra_18`: Short code fragment that jumps to another point in the code.
- `frag_bra_19`: Short code fragment that jumps to another point in the code.
- `frag_bra_20`: Short code fragment that jumps to another point in the code.
- `frag_bra_21`: Short code fragment that jumps to another point in the code.
- `frag_bra_22`: Short code fragment that jumps to another point in the code.
- `frag_bra_23`: Short code fragment that jumps to another point in the code.
- `frag_bra_24`: Short code fragment that jumps to another point in the code.
- `frag_bra_25`: Short code fragment that jumps to another point in the code.
- `update_object_animation_state_machine`: Computes a tile-grid position from the object's coordinates at offsets 0 and 2 of the structure in a5 using division by 18, then runs a large state machine on the type code at offset 4.
- `decrement_object_state_counter`: Decrements a global word at offset 16114 and resets it to 21 when negative, then checks bits 4 and 11 of the byte at offset -1 from a0; if either is clear it sets fields at offsets 4 and 2 of the object in a5.
- `process_object_type_nine_state`: When d2 equals 9 and bit 0 of offset 3 in the structure at a0 is set, it reads a word from offset -1022 masked with 63 to index into a byte array at offset 3 of the structure in a5, decrements that byte, calls another routine with d0 equal to 9, then sets multiple bits across the object's flag bytes.
- `reset_object_type_and_fields`: Sets the word at offset 4 of the structure in a5 to 4, copies the word at offset 36 into offset 2, and zeroes the word at offset 14.
- `handle_object_direction_transition_2`: Dispatches on a direction code in d2 (values 8, 9, or 10) and reads multiple flag bits from the object structure in a0 to determine whether an object can transition.
- `handle_object_direction_transition`: Dispatches on a direction code in d2 (values 8, 9, or 10), reading multiple flag bits from the object structure in a0 to determine whether a transition condition is met.
- `advance_linked_list_entry`: Loads a pointer from a global variable at a fixed address into a4, reads the byte it points to, decrements a global counter at a fixed address, and if that counter is non-negative returns.
- `initialize_tile_map_entries`: Checks that a global flag is zero; if not it returns immediately.
- `refresh_tile_map_attributes`: Iterates over a 21-by-16 grid of words starting at address a fixed address using nested dbra loops.
- `patch_code_and_check_object_state`: Writes 12 into two 16-bit operands at fixed addresses and 14 into two other 16-bit operands at fixed addresses, then calls a routine whose boolean result controls flow: if false the routine returns.
- `decrement_object_life_and_reset`: Tests bit 2 of a global variable; if clear it decrements a byte at offset 45 of the structure in a5 and calls another routine with d0 equal to 3.
- `process_collision_tile_effects`: Validates that d1 is between 5 and 11, d2 is between 6 and 12, and bits 7 and 8 are set in the bytes at offsets 0 and 1 from a0.
- `frag_addi_cmpi_ble_subi_rts`: Short code fragment that adds 1 to the memory at an offset from a5, then compares the memory at an offset from a5 with 336, then branches if the comparison was less or equal, then subtracts 1 from the memory at an offset from a5, then returns.
- `frag_subi_bpl_addi_rts`: Short code fragment that subtracts 1 from the memory at an offset from a5, then branches if the last result was not negative, then adds 1 to the memory at an offset from a5, then returns.
- `frag_addi_cmpi_ble_subi_rts_2`: Short code fragment that adds 1 to the memory at an offset from a5, then compares the memory at an offset from a5 with 252, then branches if the comparison was less or equal, then subtracts 1 from the memory at an offset from a5, then returns.
- `frag_subi_bpl_addi_rts_2`: Short code fragment that subtracts 1 from the memory at an offset from a5, then branches if the last result was not negative, then adds 1 to the memory at an offset from a5, then returns.
- `frag_move_dbra_rts_2`: Short code fragment that copies 31 to d0, then copies the memory at a2 (advancing a2) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_move_bsr_rts_2`: Short code fragment that copies 255 to a fixed memory address, then calls another routine, then copies 247 to a fixed memory address, then calls another routine, then copies 255 to a fixed memory address, then returns.
- `frag_lea_bsr_move_rts`: Short code fragment that loads the address of a fixed memory address into a6, then calls another routine (3 times in a row), then copies 0 to a fixed memory address, then returns.
- `frag_btst_beq_bset_bclr_bsr_bra_rts`: Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was zero, then sets bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then calls another routine, then sets bit 0 of a fixed memory address, then calls another routine, then jumps to another point in the code, then returns.
- `compare_masked_chip_addresses`: Reads a longword from offset 4 of the structure in a6, masks it with a fixed address, adds 24576 (wrapping by subtracting a fixed address if the result exceeds that value), then compares the computed address against the same masked field; returns without effect if they differ.
- `toggle_cia_bits_and_step_counter`: Begins with sixteen NOP instructions followed by an RTS. The code after the RTS clears bit 1 of the CIA PRB register, calls another routine, clears bit 0, calls a third routine, sets bit 0, calls the third routine again, then increments a word at a fixed global address and branches to yet another routine.
- `handle_joystick_direction_input`: Reads d0 as a bitmask, shifts it right by 1 to get a direction index, and compares it against a global variable at 19066.
- `frag_move_bclr_bsr_rts`: Short code fragment that copies 0 to a fixed memory address, then clears bit 2 of a fixed memory address, then calls another routine, then returns.
- `frag_bsr_tst_bmi_addq_adda_cmpa_blt_rts`: Short code fragment that calls another routine (2 times in a row), then tests d1, then branches if the last result was negative, then adds 1 to d0, then adds 5632 to a0, then compares a0 with a1, then branches if the comparison was less, then returns.
- `frag_bsr_addq_cmpa_blt_rts`: Short code fragment that calls another routine (2 times in a row), then adds 1 to d0, then compares a0 with a1, then branches if the comparison was less, then returns.
- `frag_btst_bne_move_bsr_rts`: Short code fragment that tests bit 14 of the memory at an offset from a6, then branches if the last result was not zero, then copies 127 to a fixed memory address, then calls another routine, then copies 119 to a fixed memory address, then calls another routine, then tests bit 14 of the memory at an offset from a6, then branches if the last result was not zero, then returns.
- `initialize_hardware_display_registers`: Writes a series of fixed values to the structure in a6 at offsets 150, 158, 126, 36, and 32, configuring display or coprocessor parameters.
- `initialize_copper_and_check_fire`: Sets register d4 to ten, loads an address into a3, compares it against a threshold and branches if below.
- `decompress_chunked_data_blocks`: Scans through a data stream pointed to by a3 looking for two consecutive words equal to 17545 as a block marker.
- `frag_andi_asl_or_rts`: Short code fragment that masks d1 with an address, then masks d2 with an address, then shifts d1 left by 1, then merges d1 into d2, then returns.
- `frag_move_lsr_bsr_rts`: Short code fragment that copies d4 to d3, then shifts d4 right by 1, then calls another routine, then copies d3 to d4, then calls another routine, then returns.
- `swap_adjacent_bit_pairs`: Masks d4 with a fixed address to preserve even-bit positions, then swaps adjacent bit pairs of the odd-bit portion by shifting left and right with sign extension at bit 31, recombines them into d4.
- `initialize_bitplane_display_lists`: Fills 3345 longwords starting at chip address a fixed address with the pattern a fixed address, then advances to offset 1536 and loops 10 times writing a fixed address followed by a fixed address.
- `configure_display_and_wait_input`: Calls another routine, then stores a default value of 32767 at offset 158 of the structure in a6 and overwrites it with either 36864 or 45312 depending on whether a global variable is less than 40.
- `set_global_values_and_call_subroutine`: Stores an address into a global longword, calls another routine, then writes 128 to three consecutive word-sized globals (at offsets two apart), 255 to a fourth, followed by writing 0 to the first three and 1 to the last of those same four globals.
- `set_audio_volumes_alternate_config`: Stores the value an address into a global longword at address 27BE0, calls another routine, then writes 160 to each of four audio channel period registers and 0 to all four corresponding volume registers.
- `frag_tst_bne_move_add_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies d0 to a fixed memory address, then adds d0 to d0 (2 times in a row), then copies a location in the code to a fixed memory address, then returns.
- `initialize_audio_and_object_tables`: Sets bit 1 of the CIAA PRA register, zeroes all four audio channel volume registers in custom chips, and writes a DMA control value of 15.
- `add_byte_word_or_immediates`: Adds a byte from a global variable to d0, then adds a word pointed to by a6 to d0, then sequentially ORs immediate values 90, 10, 186, 106, 170, 106, 170, 202, 202, and 46 into d1.
- `update_sprites_and_audio_voices`: Checks a global initialization flag and a countdown byte; when the countdown reaches zero it writes display data and vertical position registers for 3 sprite entries from a table.
- `update_scrolling_tile_map_entries`: Saves registers d0 through d4 and a0 through a3, then loops over four entries indexed from a global pointer table.
- `update_object_scroll_offset_and_wrap`: Copies the word at offset 14 of the structure in a0 to offset 24, loads the word at offset 16 into d4, and returns if it is zero.
- `frag_cmpi_bne_move_bra`: Short code fragment that compares d4 with 2, then branches if the last result was not zero, then copies d2 to the memory at an offset from a0, then jumps to another point in the code.
- `clear_object_field_and_reset_pointers`: Negates the value in d3 and adds it to a longword at offset 20 of the structure pointed by a0, then negates the word at offset 18.
- `load_object_data_from_tables`: Reads a byte index from offset 2 of the structure in a0, uses it to look up values from several PC-relative base tables (offset by the pointer stored at offset 0 of a2), stores a word at offset 74 and a longword at offset 64 of the structure in a2, copies two more bytes into offsets 71 and 57, and clears byte offset 69.
- `advance_timer_and_update_counter`: If word offset 78 of the structure in a2 is nonzero and word offset 46 is also nonzero, it adds word offset 14 to the value at a5 and returns; otherwise it calls another routine to advance a pointer stored at offset 64, then if offset 46 is still nonzero adds offset 14 to a5, adds byte offset 71 to the low byte of offset 46, and stores the result back.
- `select_highest_byte`: Compares bytes within a list and stores the largest byte found into a structure, while decrementing a counter.
- `initialise_voice_and_write_entry`: When word offset 46 of the structure in a2 is nonzero, it clears multiple counter fields (offsets 12, 34, 38, 40, 44, 54, 62), sets state to 4 at offset 18, looks up an entry from a sequence table indexed by offset 48 and a value from a second table, then writes a longword and two words into the output buffer at a6 using the index at offset 16, and clears offset 46.
- `update_voice_and_clamp_output`: Calls seven subroutines to advance internal state, adds the slide value at word offset 58 to the pitch at offset 10, clamps the result between 95 (95) and 5760 (5760), and writes the final pitch as a word into the output buffer at a6 using the index stored at offset 16.
- `step_repeat_counter`: While a table count is non-zero, it increments the record's counter until it reaches the table's limit, then adds the table count to the record's offset field.
- `update_entity_state_attributes`: Extracts a command index from a word at offset 50 of a structure in a2 and performs conditional operations based on that index.
- `update_value_with_clamping`: Updates a value by adding a signed offset and clamps the result between a minimum and maximum range.
- `set_pitch_from_command_table`: Computes a table index from the command word and a byte in the caller's data, then loads the pitch value at that index into the record.
- `frag_move_neg_rts`: Short code fragment that copies the memory at an offset from a2 to d0, then negates d0, then copies d0 to the memory at an offset from a2, then returns.
- `frag_move_rts_4`: Short code fragment that copies the memory at an offset from a2 to d0, then copies d0 to the memory at an offset from a2, then returns.
- `update_scroll_offset_with_clamp`: Checks a word at offset 18 of the structure in a2 and exits if nonzero, then copies a byte from offset 17 of the pointer at offset 22 to offset 13.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `copy_byte_to_two_locations`: Copies a single byte from a table into two consecutive byte locations in another structure.
- `frag_move_rts_5`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a0, then returns.
- `compute_scaled_scroll_value`: Reads a word at offset 52 of the structure in a2, multiplies by four, and clamps to 255 before storing back at offset 12.
- `frag_move_andi_beq_rts`: Short code fragment that copies the memory at an offset from a2 to d0, then masks d0 with 15, then branches if the last result was zero, then copies d0 to the memory at an offset from a0, then returns.
- `frag_movea_tst_beq_move_cmp_addq_rts`: Short code fragment that copies the memory at an offset from a2 to a4, then tests the memory at an offset from a4, then branches if the last result was zero, then copies the memory at an offset from a4 to d6, then compares d6 with the memory at an offset from a2, then branches if the last result was zero, then adds 1 to the memory at an offset from a2, then returns.
- `step_primary_envelope_pitch`: Advances the primary envelope counter using its own record fields, reloading the counter and adding a lookup-table value to the pitch when the segment ends, otherwise incrementing the counter.
- `advance_sample_envelope_segment`: Steps a sample envelope: when its counter reaches the limit it reloads the counter and, if the table rate byte is non-negative, writes a longword and word for the new sample into the output buffer; a negative rate just backs the counter off by one.
- `frag_bsr_move_mulu_lsr_rts`: Short code fragment that calls another routine, then copies the memory at an offset from a2 to d0, then multiplies d0 by the memory at an offset from a2 (unsigned), then shifts d0 right by 8, then shifts d0 right by 2, then copies d0 to an indexed entry from a6, then returns.
- `run_envelope_state_machine`: Advances the record's level envelope one step according to its state: a ramp up, a ramp down, a counted pause, or a timed hold, moving to the next state when each one finishes.
- `decompress_iff_body_chunk`: Validates an IFF FORM header and locates a BODY chunk, then decodes run-length compressed data from the source in a0 into the destination buffer in a1.
- `acknowledge_raster_interrupt`: Reads the interrupt request register, writes the same value back to acknowledge pending interrupts, and if bit 5 is set calls a sub-routine three times.
- `dispatch_four_byte_code_word`: Compares a global four-character code and an adjacent word against three known pairs, toggling bit 0, bit 2, or bit 1 of a status byte respectively when matched.
- `initialize_sprite_block_from_table`: Loads two address tables into a2 and a3, then iterates over 21 rows of 14 entries reading word values from the first table.
- `compute_sprite_graphics_pointers`: Loops over d0 sprite entries, checking bit 14 of a status byte at offset 2 of the structure in a6.
- `frag_btst_bne_move_rts`: Short code fragment that tests bit 14 of the memory at an offset from a6, then branches if the last result was not zero, then copies 0 to the memory at an offset from a6, then copies 256 to the memory at an offset from a6, then copies an address to the memory at an offset from a6, then copies a1 to the memory at an offset from a6, then copies 43246 to the memory at an offset from a6, then returns.
- `set_single_sprite_parameters`: Checks bit 14 of a status byte at offset 2 of the structure in a6 and exits if set.
