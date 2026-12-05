# Game 3605 (fast food! (1990)(codemasters)[cr skr]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03605). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (938640 top-level bytes in 28 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 21 of 21 units identical (bytes and relocations), 67 raw-word lines |
| Functions named and described | pass, 296 of 296 named (0 author symbols), 296 of 296 described (65 by rule, 214 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3728 of 3728 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 818668 bytes, 69 functions |
| Independent decoder cross-check (Ghidra against capstone) | 8853 of 8875 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 16121 |
| code | 18264 |
| data | 780367 |
| padding | 3568 |
| unused | 120320 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| SKR1990 | 2 | 24 | 4 |
| Fast Food! (1990)(Codemasters)[cr SKR].adf:1 | 1 | 178 | 17 |
| Fast Food! (1990)(Codemasters)[cr SKR].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 668 | 22 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1369 | 48 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 114 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 367 | 13 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 775 | 38 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 531 | 12 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 153 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 425 | 27 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 85 | 3 |
| Fast Food! (1990)(Codemasters)[cr SKR].adf:1#unpacked | 1 | 802 | 32 |
| Fast Food! (1990)(Codemasters)[cr SKR].adf:Lev3.data (raw code file, load address unknown) | 1 | 2 | 1 |
| Fast Food! (1990)(Codemasters)[cr SKR].adf:Lev1.data (raw code file, load address unknown) | 1 | 2 | 1 |
| Fast Food! (1990)(Codemasters)[cr SKR].adf:Lev4.data (raw code file, load address unknown) | 1 | 2 | 1 |
| Fast Food! (1990)(Codemasters)[cr SKR].adf:Lev2.data (raw code file, load address unknown) | 1 | 2 | 1 |
| Fast Food! (1990)(Codemasters)[cr SKR].adf:FASTFOOD#unpacked (raw code file, load address unknown) | 1 | 3040 | 62 |
| Fast Food! (1990)(Codemasters)[cr SKR].adf:fx#unpacked (raw code file, load address unknown) | 1 | 2 | 1 |
| Fast Food! (1990)(Codemasters)[cr SKR].adf:music#unpacked (raw code file, load address unknown) | 1 | 2 | 1 |
| Fast Food! (1990)(Codemasters)[cr SKR].adf:PROTEC_CODE#unpacked (raw code file, load address unknown) | 1 | 322 | 1 |

## Cases handled

- fast food! (1990)(codemasters)[cr skr]/Fast Food! (1990)(Codemasters)[cr SKR].adf:FASTFOOD: Vice: Huffman compressor with RLE-packed, unpacked with ancient (315348 -> 421356 bytes)
- fast food! (1990)(codemasters)[cr skr]/Fast Food! (1990)(Codemasters)[cr SKR].adf:fx: (Vic2) Data Cruncher (xfd)-packed, unpacked with ancient (54420 -> 65536 bytes)
- fast food! (1990)(codemasters)[cr skr]/Fast Food! (1990)(Codemasters)[cr SKR].adf:music: (Vice) Data Cruncher (xfd)-packed, unpacked with ancient (55032 -> 65536 bytes)
- fast food! (1990)(codemasters)[cr skr]/Fast Food! (1990)(Codemasters)[cr SKR].adf:PROTEC_CODE: (Vice) Data Cruncher (xfd)-packed, unpacked with ancient (4260 -> 4096 bytes)
- runtime segment an address (play-k3r1s0): 438 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 1173 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 75 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 344 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 593 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 481 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 141 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 373 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 85 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- fast food! (1990)(codemasters)[cr skr]/Fast Food! (1990)(Codemasters)[cr SKR].adf:1: crunched executable decrunched by XFDMaster (DefJam Cruncher 3.2 Pro (xfd), 30256 -> 130304 bytes), 30 of 30 windows confirmed in reference RAM: recovered as a hunk executable
- fast food! (1990)(codemasters)[cr skr]/Fast Food! (1990)(Codemasters)[cr SKR].adf:Lev3.data: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- fast food! (1990)(codemasters)[cr skr]/Fast Food! (1990)(Codemasters)[cr SKR].adf:Lev1.data: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- fast food! (1990)(codemasters)[cr skr]/Fast Food! (1990)(Codemasters)[cr SKR].adf:Lev4.data: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- fast food! (1990)(codemasters)[cr skr]/Fast Food! (1990)(Codemasters)[cr SKR].adf:Lev2.data: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- fast food! (1990)(codemasters)[cr skr]/Fast Food! (1990)(Codemasters)[cr SKR].adf:FASTFOOD#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- fast food! (1990)(codemasters)[cr skr]/Fast Food! (1990)(Codemasters)[cr SKR].adf:fx#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- fast food! (1990)(codemasters)[cr skr]/Fast Food! (1990)(Codemasters)[cr SKR].adf:music#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- fast food! (1990)(codemasters)[cr skr]/Fast Food! (1990)(Codemasters)[cr SKR].adf:PROTEC_CODE#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 5 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 4 immediate, 1 displacement
- fast food! (1990)(codemasters)[cr skr]/Fast Food! (1990)(Codemasters)[cr SKR].adf:1: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 7 never-loaded region(s), 814572 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### SKR1990

- `frag_jsr_beq_movea_move_rts`: Short code fragment that calls another routine, then branches if the last result was zero, then calls another routine, then copies a fixed memory address to a6, then copies a fixed memory address to d1, then copies 140 to d2, then copies a fixed memory address to d3, then calls another routine (2 times in a row), then returns.
- `frag_movea_lea_jsr_move_tst_rts`: Short code fragment that copies a fixed memory address to a6, then loads the address of a fixed memory address into a1, then calls another routine, then copies d0 to a fixed memory address, then tests d0, then returns.
- `call_close_library`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `call_output`: Wrapper that calls the dos library function Output and returns its result to the caller.

### Fast Food! (1990)(Codemasters)[cr SKR].adf:1

- `frag_lea_moveq_move`: Short code fragment that loads the address of a fixed memory address into a6, then loads 0 into d7, then copies 32767 to d0, then copies d0 to the memory at an offset from a6 (4 times in a row), then copies 135 to a fixed memory address, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address.
- `copy_startup_block_and_jump`: Raises the interrupt mask to level 7, sets the stack pointer to a fixed address, then copies 645 bytes from a local code table into chip RAM at a fixed address using a byte-by-byte loop.
- `parse_byte_stream_to_buffer`: Reads bytes from a source buffer pointed to by a1, checking for a marker byte of -42 (decimal); when found, reads a count byte and fills a loop copying that many copies of the next data byte into chip memory at absolute address 768.
- `frag_adda_cmpa_bgt_movea_bra`: Short code fragment that adds 29460 to a0, then compares a1 with a4, then branches if the comparison was greater, then copies a1 to a0, then adds a location in the code to a0, then jumps to another point in the code.
- `decode_rle_compressed_tile_stream_2`: Decodes an RLE-compressed tile stream by reading bit-packed control codes from a packed data word, calling helper routines to extract additional bits when the current bit buffer is exhausted, and writing decoded pixel bytes into a destination buffer pointed to by a4.
- `frag_moveq_bsr_tst_beq_addi_bra`: Short code fragment that loads 8 into d1, then calls another routine, then tests d2, then branches if the last result was zero, then adds 10 to d2, then jumps to another point in the code.
- `frag_moveq_bsr_tst_beq_addi_bra_2`: Short code fragment that loads 12 into d1, then calls another routine, then tests d2, then branches if the last result was zero, then adds 265 to d2, then jumps to another point in the code.
- `initialize_tile_decode_parameters`: Loads 15 into d1, calls a subroutine, then computes a value by adding a large constant to d2 and subtracting one, storing the result in d3.
- `frag_lsr_bne_bsr_bcs_moveq_bra`: Short code fragment that shifts d0 right by 1, then branches if the last result was not zero, then calls another routine, then branches if the carry flag is set, then loads 0 into d5, then loads 3 into d1, then jumps to another point in the code.
- `frag_lsr_bne_bsr_bcs_moveq_bra_2`: Short code fragment that shifts d0 right by 1, then branches if the last result was not zero, then calls another routine, then branches if the carry flag is set, then loads 72 into d5, then loads 6 into d1, then jumps to another point in the code.
- `decode_rle_compressed_tile_stream`: Reads a bit-packed control stream from d0, extracting one bit at a time (shifting right) and calling a helper routine to read additional bits when needed.
- `frag_move_roxr_rts`: Short code fragment that copies the memory just below a0 (moving a0 down) to d0, then copies d0 to d7, then copies d3 to the memory at a5, then copies 16 to the condition codes, then rotates d0 right through the extend flag by 1, then returns.
- `frag_moveq_bsr_add_bra`: Short code fragment that loads 4 into d3, then loads 1 into d1, then calls another routine, then adds d2 to d3, then loads 6 into d1, then jumps to another point in the code.
- `frag_subq_moveq_lsr_bne_bsr_addx_dbra_r`: Short code fragment that subtracts 1 from d1, then loads 0 into d2, then shifts d0 right by 1, then branches if the last result was not zero, then calls another routine, then adds d2 and the extend flag to d2, then loops back while counting down d1, then returns.
- `frag_moveq_bsr_move_addi_bra`: Short code fragment that loads 8 into d1, then calls another routine, then copies d2 to d3, then adds 14 to d3, then loads 6 into d1, then jumps to another point in the code.
- `frag_lsr_bne_bsr_bcs_moveq_bra_3`: Short code fragment that shifts d0 right by 1, then branches if the last result was not zero, then calls another routine, then branches if the carry flag is set, then loads 2 into d3, then loads 6 into d1, then jumps to another point in the code.
- `frag_moveq_bsr_move_dbra_cmpa_blt_bra`: Short code fragment that loads 1 into d3, then loads 6 into d1, then calls another routine, then copies an indexed entry from a2 to the memory just below a2 (moving a2 down), then loops back while counting down d3, then compares a1 with a2, then branches if the comparison was less, then jumps to another point in the code.

### Fast Food! (1990)(Codemasters)[cr SKR].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_dbra_rts`: Short code fragment that copies 15 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_lea_move_asl_addq_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a2, then copies 15 to d0, then copies the memory at a0 (advancing a0) to d1, then shifts d1 left by 1, then copies d1 to the memory at a2, then adds 4 to a2, then adds 4 to a3, then loops back while counting down d0, then returns.
- `copy_and_transform_sprite_table`: Loads addresses of two global tables into a0 and a1, calls a copy fragment to transfer data, then loops 16 times calling a nibble-transform routine followed by two external calls.
- `transform_nibbles_with_offset`: Loops over 16 consecutive 16-bit words starting at a global table, extracting three 4-bit nibbles from each word.
- `compare_sprite_tables_for_differences`: Loads addresses of two different global tables into a0 and a1, calls a copy fragment, then loops 16 times calling a nibble-comparison routine followed by two external calls.
- `increment_differing_nibbles`: Loops over 16 pairs of corresponding words from two global tables, comparing three 4-bit nibbles (high, middle, low) between each pair.
- `copy_fields_between_structures`: Copies a 4-byte field at offset 2 to offset 6 across a variable number of 26-byte structures determined by a count in a global word, then repeats the same copy for 16 fixed 12-byte structures starting at another global address.
- `update_sprite_animation_frames`: Toggles a global flag, then loops over an array of 26-byte sprite structures counting down from a global count.
- `advance_sprite_positions_each_frame`: Loops over an array of 26-byte sprite structures counting down from a global count.
- `draw_four_bytes_via_helper`: Calls a drawing routine four times, each time passing a byte read from offsets 0, 1, 20, and 21 of the structure pointed to by a3.
- `frag_asr_andi_move_movea_asl_adda`: Short code fragment that shifts d1 right by 2, then shifts d2 right by 2, then masks d2 with 65520, then copies d2 to d5, then copies d2 to d4, then copies d1 to d3, then copies a fixed memory address to a0, then shifts d1 right by 4, then shifts d1 left by 1, then adds d1 to a0.
- `frag_lea_asr_adda_muls_move_rts`: Short code fragment that loads the address of a fixed memory address into a3, then shifts d3 right by 4, then adds d3 to a3, then shifts d4 right by 4, then multiplies d4 by 20 (signed), then adds d4 to a3, then copies d5 to d4, then returns.
- `frag_asr_move_andi_asl_rts`: Short code fragment that shifts d1 right by 2, then shifts d2 right by 2, then copies d1 to d4, then masks d4 with 15, then shifts d1 right by 4, then shifts d1 left by 1, then copies d1 to d5, then returns.
- `blend_sprite_rows_with_mask`: Loops 16 times to blend two sets of 32-bit pixel data using a shift-and-mask technique.
- `process_four_sprite_state_machines`: Loads a base address into a6 and processes four consecutive 12-byte structures.
- `draw_clamped_bytes_with_offset`: Reads an index from offset 2 and a value from offset 10 of the structure in a6, clamps the value between 0 and 167 inclusive, then calls another routine to compute a source address.
- `draw_six_bytes_with_offset`: Reads an index from offset 2 and a value from offset 10 of the structure in a6, calls another routine to compute a source address, then loads a chip memory base pointer and adds the index to form a destination in a5.
- `iterate_sprite_entries_with_bounds_check`: Loops three times over a table of twelve-byte entries starting at a fixed address, skipping entries whose first word is zero.
- `frag_move_addq_andi_cmp_bgt_rts_adda`: Short code fragment that copies a fixed memory address to d3, then adds 1 to d3, then masks d3 with 15, then copies d3 to a fixed memory address, then compares d3 with 7, then branches if the comparison was greater, then returns, then adds 768 to a0, then returns.
- `blit_masks_to_sprite_planes`: Loops 32 times, reading three groups of four 16-bit words from the source buffer in a0 (24 bytes per iteration), combining each group with OR and then inverting to form a mask, and applying that mask to blend source data into destination word planes at offsets 0, 40, 80, and 120 within a sprite structure looked up via a global pointer table indexed by d4.
- `check_bounds_and_set_flag`: Checks that the type field at offset 4 of the structure in a6 equals 4, then computes an index from offset 2 multiplied by 8.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_active_entity_entries`: Loops 16 times over a table of 12-byte entries starting at a global array, checking each entry's first word for a positive value.
- `update_entity_positions_and_clear`: Loops 16 times over a table of 12-byte entries starting at a global array.
- `run_frame_update_loop_3`: Copies a global word to another global location, stores 1 into two separate globals, then loops 100 times calling a sequence of subroutines each iteration, decrementing d7 and branching back until it reaches zero.
- `apply_offsets_to_position_entries`: Loops seven times over a twelve-byte structure array starting at a fixed address, reading x and y delta words from a parallel table.
- `validate_position_against_bounds`: Checks whether the x coordinate at offset 2 of the structure in a1 is greater than 64 and less than 1152, and whether the y coordinate at offset 4 is greater than 64 and less than 640.
- `spawn_entities_from_template`: Reads a source entry at a global address, clamps its x coordinate between 96 and 1120, adds 8 to its y coordinate, and computes a count from bytes at offsets 20 and 22 (defaulting to 1 if zero).
- `spawn_entity_with_grid_position`: Calls a random routine to derive two grid coordinates (clamped to maximum 9 and 18), checks four adjacent cells for occupancy to adjust the position, then writes x and y as values shifted left by 6 into offsets 2 and 4 of a structure in a6 and copies six words from a source table into the structure.
- `frag_lea_adda_muls_rts`: Short code fragment that loads the address of a fixed memory address into a3, then adds d1 to a3, then multiplies d2 by 20 (signed), then adds d2 to a3, then returns.
- `frag_lea_move_subq_cmpi_beq_adda_dbra_r`: Short code fragment that loads the address of a fixed memory address into a6, then copies a fixed memory address to d7, then copies 26 to d6, then subtracts 1 from d7, then compares the memory at a6 with 0, then branches if the last result was zero, then adds d6 to a6, then loops back while counting down d7, then loads the address of a fixed memory address into a6, then returns.
- `decrement_countdown_timers`: Calls two subroutines then decrements a global word if nonzero.
- `manage_alternate_state_transitions`: Tests two global countdown timers; if the first is zero it decrements the second timer and toggles a flag, otherwise it toggles a different flag, conditionally calls an entity-processing routine, and decrements the first timer.
- `manage_timed_state_transitions`: Tests two global countdown timers; if the first is zero it decrements the second timer and toggles a direction flag, otherwise it toggles a different flag, calls a direction-input handler, and decrements the first timer.
- `move_entities_diagonally_with_bounds`: Loops over 16 entries in a global table of 12-byte records.
- `toggle_direction_flags_from_input`: Reads a byte from a global variable into d7 and a direction byte from another global into d6, storing d6 as a word to a global.
- `update_direction_and_check_collisions`: Increments a global counter masked to two bits, toggles a direction flag each time it is zero, adjusts a position variable by plus 1 or minus 1 depending on whether another global equals 0 or 3, then tests four bits of d7 and conditionally calls one of four collision-check subroutines before storing d4 into a global byte.
- `check_downward_collision_and_scroll`: Reads global x and y coordinates, adds 60 to y, and calls a grid-cell lookup routine; if bit 0 of the byte at offset negative 20 of the returned pointer is set it exits.
- `check_upward_collision_and_scroll`: Reads global x and y coordinates and calls a grid-cell lookup routine; if bit 0 of the byte at offset 20 of the returned pointer is set it exits.
- `check_leftward_collision_and_scroll`: Reads global x and y coordinates, adds 60 to x, and calls a grid-cell lookup routine; if bit 0 of the byte at offset negative 1 of the returned pointer is set it exits.
- `check_rightward_collision_and_scroll`: Reads global x and y coordinates and calls a grid-cell lookup routine; if bit 0 of the byte at offset 1 of the returned pointer is set it exits.
- `advance_entity_animation_frame`: Checks whether the type field at offset 0 of the structure in a6 equals 2; if so it reads the value at offset 24, shifts it left by 2, and stores the result as a byte at offset 20.
- `process_entity_animation_frames`: Increments a global frame counter masked to two bits, then loops over a table of 26-byte entity structures checking whether the type byte at offset 1 is non-zero and the active flag at offset 0 is zero.
- `check_alignment_and_apply_movement`: Checks a word at offset 10 of the structure in a6 and returns immediately if it is zero.
- `select_sprite_corner_offset`: Calls two helper routines to compute a corner index; if the result is zero it stores 255 at offset 24 of the structure in a6, otherwise it tests whether the current corner is still valid via a bitmask and random value, then calls four more helpers and compares the final result against four global thresholds to store a corner index from 0 to 3 at offset 24.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `compute_sprite_corner_offsets`: Reads an index from offset 24 of the structure in a6, selects one of two global tables (offset by index times 8, or a default table if the index is -1), and loads four word values as corner coordinates.
- `accumulate_masked_random_values`: Calls a random-number subroutine four times in sequence.
- `conditionally_clear_corner_offsets`: Reads a mask word from a global variable and tests its bits 0 through 3.
- `find_maximum_corner_offset`: Compares four consecutive global words sequentially, keeping the largest positive value in d0.
- `count_set_bits_word`: Reads a 16-bit global variable into d7 and tests each of its lowest four bits with btst, incrementing d0 by one for each bit that is set, then returns the count in d0.
- `build_edge_proximity_bitmask`: Reads x and y coordinates from offsets 2 and 4 of the structure in a6, calls a grid-cell lookup routine, then tests four bytes at offsets negative 20, 20, negative 1, and 1 of the returned pointer.
- `apply_movement_to_structure`: Reads a direction code from offset 24 of the structure in a6 and a magnitude from offset 10; if the direction is zero it subtracts the magnitude from the value at offset 2, if one it adds to offset 2, if two it adds to offset 4, otherwise it subtracts from offset 4.
- `update_three_byte_checksum`: Reads three consecutive bytes starting at a global address, decrements the first, XORs it with the second, rotates left by one, then rotates right by the third byte's value and stores the result back into the first byte.
- `search_table_match_clear_entry`: Computes an offset from d0 added to a base address, then loops through a table of four-byte entries pointed to by a global address, comparing each entry's first word against the computed value.
- `frag_cmpi_bne_bsr_bra_rts`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code, then returns.
- `iterate_food_pickup_checks`: Loops over a table of word-sized entries starting at a fixed address, skipping zero entries and calling a collision-and-pickup subroutine for each non-zero entry.
- `process_cooked_food_pickup`: Checks if a food entity overlaps with a customer entity within a 40-pixel range; if so, it copies the food's coordinates into four sub-entries of a 48-byte slot in a global table selected by a cycling counter.
- `check_all_entity_pair_overlaps`: In its first branch it copies x and y coordinates from one structure into four sub-entries of a 48-byte slot selected by a cycling counter, then sets type bytes and calls a routine; otherwise it exhaustively compares all pairs among nine entity structures spaced 26 bytes apart by calling an overlap-check subroutine for each combination.
- `detect_overlap_and_set_direction`: Checks that both structures pointed to by a0 and a1 have nonzero first words and type bytes not equal to 3.
- `compare_positions_set_direction`: Compares the word at offset 2 and offset 4 of the structure in a0 against the corresponding offsets of the structure in a1, storing 0 or 1 at offset 24 based on which position is smaller for the first pair, or 2 or 3 for the second pair.
- `compute_grid_cell_address`: Takes two coordinate values in d0 and d1, divides each by 4 via arithmetic right shift, then further shifts d0 right by 4 more and d1 right by 4 more.
- `unreached_data_gap`: This region was not reached during execution and appears to be a gap between code blocks rather than an active routine; it decodes as a sequence of shift and arithmetic operations on d0 and d1 but has no callers.
- `copy_sprite_data_to_slot`: Reads a global index, multiplies it by 26 to compute a destination offset into a table, then calls a copy routine four times to transfer interleaved word data from two source buffers (at offsets zero and 800 decimal) into the destination slot, then calls two more subroutines and sets a global flag to 1.
- `shift_scroll_history_and_copy_tiles`: Stores the sum of two globals into the first word of a five-word buffer, then on alternating frames shifts the remaining four words down by one position.
- `copy_interleaved_word_pairs`: Loops a number of times loaded from a global variable, calling an interleaved-copy routine twice per iteration: once copying sixty words from a fixed source table to the buffer at chip address seventy-seven-three-hundred, and once to the buffer at chip address seventy-nine-three-hundred.
- `copy_interleaved_word_array`: Copies 60 words from the source buffer in a0 to the destination buffer in a1 using an interleaved layout: four consecutive words are written at offsets 0, 38, 78, and 118 of each 158-byte block, then a1 advances by 158 bytes.
- `check_flag_and_copy_buffers`: Checks whether a global flag equals one; if so it calls a subroutine with two global buffers as arguments, then copies 152 bytes from each of those two buffers to two separate chip memory destinations via another routine, and finally resets the global flag to zero.
- `add_bcd_numbers_in_place`: Sets a global flag to one, then performs four successive abcd.b additions of pairs of bytes from two descending-address buffers, propagating BCD carry between each byte pair.
- `convert_nibbles_to_ascii_digits`: Reads two bytes from the buffer in a0, extracts the high and low nibbles of each, adds 48 to convert them to ASCII digit characters, and writes the four resulting bytes sequentially into the buffer pointed to by a1.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decode_sprite_row_bytes_loop`: Loops reading bytes from a buffer pointed to by a2 until it encounters a zero byte; for each nonzero byte it subtracts 32, loads a table address into a1, and calls a subroutine that deinterleaves eight rows of sprite data, then increments the destination pointer in a0 and branches back.
- `deinterleave_sprite_byte_rows`: Masks a low byte from d0, shifts it left by five to compute an index into a source table pointed to by a1, then loops eight times copying four bytes per row into the destination buffer in a0 at offsets zero, forty, eighty, and one hundred twenty.
- `blend_sprite_with_mask`: Computes an inverted OR-mask from four words of a source table entry, then loops sixteen times blending each word by ANDing the destination with the mask and ORing in the source word, advancing both pointers through interleaved 160-byte blocks.
- `copy_sprite_rows_to_buffer`: Copies four consecutive words from a source table entry into four positions at offsets zero, thirty-eight, seventy-eight, and one hundred eighteen of each destination block, repeating for sixteen iterations with a stride of 158 bytes in the destination.
- `run_frame_update_sequence`: Clears a global word to zero, then calls a chain of routines including initialization, input handling, and rendering steps; conditionally calls an additional routine when a register is nonzero before finishing with two more calls and a final call with argument 150.
- `frag_move_jsr_rts`: Short code fragment that copies 1 to a fixed memory address, then copies an address to a fixed memory address, then calls another routine, then copies 0 to a fixed memory address, then calls another routine (2 times in a row), then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `render_sprite_overlay_frames`: Loads a pointer from a global variable into a2, then calls a sprite-overlay routine twice to render into chip buffers at seventy-eight-nine-ten and seventy-nine-three-ten.
- `overlay_sprite_onto_buffer`: Computes an inverted mask from four words of a global table, then for each of fifteen rows across nine columns blends source pixels into the destination by ORing source with the AND of destination and mask, writing to four interleaved offsets per block.
- `deinterleave_word_arrays_to_buffers`: Copies four words per row from a fixed source table into a chip buffer at seventy-seven-eighty in an interleaved pattern with offsets zero, thirty-eight, seventy-eight, and one hundred eighteen, repeating for nineteen rows.
- `fill_buffer_from_tile_data`: Copies four words from a fixed global table into four positions at offsets zero, thirty-eight, seventy-eight, and one hundred eighteen of each destination row, repeating nineteen times per block across three blocks with a stride of 160 bytes.
- `run_timed_animation_loop`: Calls two subroutines in an alternating pattern, checking a global byte for the value one after each pair to decide whether to break out of the main loop.
- `execute_timed_animation_loop`: Saves a global counter, sets it from a routine result masked to four bits, then runs a frame loop one hundred fifty times calling multiple routines each iteration; after the loop or an early exit it restores the saved counter and zeroes another global.
- `frag_move_addq_cmp_bne_moveq_addi_jsr_r`: Short code fragment that copies a fixed memory address to d0, then adds 1 to d0, then compares d0 with 4, then branches if the last result was not zero, then loads 0 into d0, then copies d0 to a fixed memory address, then adds 11 to d0, then copies d0 to a fixed memory address, then calls another routine, then returns.
- `run_world_selection_screen`: Initializes selection state variables including a difficulty index, a horizontal scroll offset of 128, and a vertical position of 600, then enters a loop that reads controller input to adjust the difficulty or scroll horizontally through four sprite columns in 79-step animation frames.
- `run_multi_phase_animation_sequence`: Branches on a global phase counter: if zero it jumps to the final phase, otherwise it decrements the counter and runs a loop of seventy-nine iterations reading sprite data from chip memory, blending via a library call, and writing back.
- `read_sprite_data_from_chip`: Computes a chip-memory address from two global coordinate variables using a lookup table, then copies eight words per row across sixteen rows into a local buffer, reading at offsets zero, forty, eighty, one hundred twenty and their plus-two counterparts.
- `write_sprite_data_to_chip`: Computes the same chip-memory address from two global coordinates as the read routine, then copies eight words per row across sixteen rows from a local buffer back into chip memory at matching interleaved offsets.
- `frag_move_jsr_lea_rts`: Short code fragment that copies a fixed memory address to d1, then copies a fixed memory address to d2, then calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `clear_large_region_from_buffer`: Copies four words from a global source table into four positions at offsets zero, thirty-eight, seventy-eight, and one hundred eighteen of each destination row, repeating nineteen times per block across seventy-three blocks writing to chip memory starting at address an address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_interleaved_display_buffers`: Calls an interleave-copy routine twice: first copying from a fixed source table into the chip buffer at seventy-eight-ten with ten rows of thirty-two words, then from another table into the buffer at seventy-nine-four-hundred.
- `blit_copper_list_to_screen`: Waits for the blitter by polling bit six of DMACONR, then configures BLTCON0 with mode 51696, sets both modulo registers to zero, writes all-ones to the mask register, and starts a blit from chip address an address to an address with size 4136.
- `start_blt_from_fixed_addresses`: Clears BLTCON1, waits for the bit-blt DMA to finish by polling DMACONR bit 6, then configures a blit with BLTCON0 set to copy mode and no masking.
- `interleave_word_data_into_strided_buffer`: Copies words from a source buffer in a0 into a destination buffer in a1 using an interleaved pattern: for each row of d1 iterations, it writes four words at offsets 0, 40, 80, and 120 bytes within the destination, advancing by 2 bytes per word copied across d0 columns.
- `frag_lea_jsr`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1.
- `start_blt_with_modulo_twenty`: Clears BLTCON1, waits for bit-blt DMA idle via DMACONR bit 6, then sets up a blit with BLTCON0 value 2544.
- `frag_move_jmp`: Short code fragment that copies an address to a fixed memory address, then jumps to another point in the code.
- `process_queued_display_commands`: Clears a word-sized global variable, then checks a byte counter; if nonzero it copies a block from chip memory to a destination buffer and decrements the counter.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (bclr.b) and then falls through into the code that follows, with no return of its own.
- `dispatch_byte_coded_command_stream`: Checks a global flag; if nonzero it returns immediately.
- `copy_strided_blocks_in_loop`: Increments a global counter masked to four bits, then copies data from a source region starting at chip address a fixed address to a destination at a fixed address.
- `execute_frame_update_cycle`: Checks a global flag for the value one and returns immediately if not set; otherwise it clears that flag, saves a pointer from a global variable, replaces it with a new address, and increments a counter if below six.
- `update_sprite_animation_states`: Increments a global frame counter masked to values zero through three, then loops nine times over an array of eighteen-byte sprite entries.
- `advance_sprite_animation_state_machine`: Operates on a structure pointed to by a6: if the word at offset 2 is nonzero it decrements it and sets bit 0 of the state word when it reaches zero.
- `increment_frame_counter_by_flags`: Tests bits five, six, and seven of d6 to select a branch.
- `toggle_direction_and_step_counter`: Toggles bit 0 of a global variable; if the result is zero it returns.
- `fill_tile_grid_via_subroutine_call`: Sets up a destination pointer at chip address a fixed address and reads bytes from a table in a global variable.
- `start_blt_between_fixed_chip_addresses`: Clears BLTCON1, waits for bit-blt DMA idle via DMACONR bit 6, then configures a blit with BLTCON0 set to 2544.
- `parse_and_copy_animation_descriptors`: Stores a constant into a global, then indexes into a pointer table using a global index shifted left by 2.
- `process_timer_entry_table`: Loops over nine entries of a global table, each six bytes wide.
- `copy_text_strings_to_display_buffer`: Copies four rows of four bytes each from a source block into a destination buffer with a stride of thirty bytes per row, then copies four rows of three bytes each from another source into a second destination with a stride of twenty-four bytes per row.
- `frag_move_ori`: Short code fragment that copies an indexed entry from a2 to d0, then merges 53 into an indexed entry from a0, then copies an indexed entry from a1 to d0, then merges 54 into an indexed entry from a0, then copies an indexed entry from a0 to d0, then merges 48 into an indexed entry from a0.
- `read_keyboard_input_into_buffer`: Fills a global buffer with period characters (ASCII 46), then enters a loop that calls a key-reading routine repeatedly until a character other than backspace or cancel is returned.
- `frag_bsr_cmpi_beq_move_bne_rts`: Short code fragment that calls another routine, then compares d0 with 0, then branches if the last result was zero, then copies d0 to the stack, then calls another routine, then compares d0 with 0, then branches if the last result was not zero, then copies the top of the stack to d0, then returns.
- `scan_string_for_null_terminator`: Scans forward through a global buffer starting at a fixed address, incrementing an index until it finds a zero byte or reaches a limit of seventy-five iterations.
- `compare_digit_pairs_for_ordering`: Copies four bytes from a global variable into a local buffer, then compares each of four digits against the digit five positions earlier in the same buffer.
- `frag_lea_move_bsr_cmpi_beq_suba_dbra_rt`: Short code fragment that loads the address of a fixed memory address into a5, then loads the address of a fixed memory address into a0, then copies 4 to d4, then calls another routine, then compares d7 with 1, then branches if the last result was zero, then subtracts 5 from a0, then subtracts 6 from a5, then loops back while counting down d4, then returns.
- `compare_and_swap_byte_pairs`: Loops four times comparing each byte at a0 against the byte five positions before it; if all are equal or greater it restores a0 from the stack, sets d7 to one, and returns.
- `swap_adjacent_byte_pairs_in_place`: Swaps bytes that are five positions apart across four iterations starting from a pointer on the stack, exchanging each byte with the one at offset minus five.
- `frag_move_rts`: Short code fragment that copies 0 to a fixed memory address (8 times in a row), then returns.
- `conditionally_copy_eight_data_blocks`: Tests eight consecutive global word flags; for each non-zero flag it loads a source address and calls another routine to perform a memory copy.
- `frag_bset_rts`: Short code fragment that sets bit 1 of a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies d0 to a fixed memory address, then returns.
- `frag_movea_move_rts`: Short code fragment that copies the memory at an offset from a0 to a6, then copies a0 to the memory at a6, then returns.
- `initialize_audio_channels`: For each of four audio channels (masks 1, 2, 4, 8), writes a configuration word from a table into the corresponding hardware register block starting at consecutive offsets in chip memory via one subroutine, then repeats the same four channels through a second subroutine that activates disk-backed playback from request blocks.
- `activate_disk_channel_from_request_block`: Checks a longword at offset sixteen of the structure in a1; if it is positive it copies fields from the pointed-to request packet into the output structure in a0, sets bit fifteen of the DMACON register to enable DMA channels, and clears the original pointer.
- `frag_tst_beq_clr_move_rts`: Short code fragment that tests the memory at a1, then branches if the last result was zero, then clears the memory at an offset from a0, then copies d0 to a fixed memory address, then copies the memory at a1 to the memory at an offset from a1, then clears the memory at a1, then returns.
- `set_bitmasks_and_store_register`: Copies the word at address a0 into a1, subtracts 300 from the longword at offset 64 of a7, ORs constants 156 and 5 into d5 and d0 respectively, then stores two words by decrementing a6 and a5 before each store, and writes the word in d2 to offset 284 of the structure pointed to by a6.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_jsr_clr_rts`: Short code fragment that copies d0 to a fixed memory address, then calls another routine, then copies d0 to a fixed memory address, then clears a fixed memory address, then returns.
- `install_interrupt_and_poll_fire_button`: Calls another routine to initialize, then installs an interrupt server of type 5 via exec.AddIntServer using a global variable as the node.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `setup_table_pointers`: Validates file headers by checking for a specific identifier and version byte, then scans an array of entries to find the maximum value.
- `compact_pointer_table`: Scans four entries of a table; for each non-null pointer, clears the entry and copies eight words from the pointed-to data into the table slot.
- `frag_ori_movem_bsr_moveq_rts`: Short code fragment that merges 196 into d5, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then loads 0 into d0, then returns.
- `process_object_graphics_display`: Calls an initialization routine, decrements a global phase counter, then loops four times over thirty-two-byte object entries in a global table.
- `process_object_command_records_2`: Loops over four object slots, reading command records from a table at a fixed offset and applying each record's type code (0 through 9) to update sprite word values, global counters, and CIAA_PRA bit 1 for disk drive motor control.
- `initialize_sprite_from_level_data`: Clears bit 15 of the flags byte at offset 0 of the structure in a2, then copies up to eight longwords from a pointer table into a destination buffer.
- `set_player_sprite_offset`: The routine writes a 16-bit value from a table indexed by a byte in D4 to the word at offset six from the pointer in A1.
- `update_animation_frame_channels`: Loops three times over animation channel structures spaced 32 bytes apart in a global table, with corresponding audio hardware registers at 16-byte spacing starting from the custom chip audio region and sprite data tables at 36-byte spacing.
- `process_order_animation_frames`: Processes up to three animation sequences for an order item by decrementing frame timers, computing display values from sprite data tables using pixel offsets and scaling factors, writing results to output fields at offsets 6 and 8 of the structure in a1, and performing a byte-array shift or negate operation on a buffer pointed to by a5 when the third sequence advances.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `parse_byte_stream_to_buffer_2`: Reads bytes from the source buffer in a1, checking for a marker byte of -42 (decimal); when found, reads a count byte and fills that many copies of the following data byte into the destination buffer at chip RAM address 768.
- `decode_compressed_tile_data`: Decodes compressed tile data from a source buffer into a destination buffer by reading a bitstream word, using it to select variable-length encoded tokens via repeated calls to a random-bit generator and a sub-routine that returns an index in d2.
- `extract_bitfield_and_dispatch`: Pops a long word from the stack into d0, copies its low byte to d7, stores d3 as a word into the address in a5, sets the interrupt priority level to 4 by writing 16 to the status register, rotates d0 right through extend by one bit, and returns.
- `extract_bits_from_bitstream`: Loops a number of times given in d1, shifting the bitstream word in d0 right by one each iteration and refilling it by calling another routine when it becomes zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_jsr_rts`: Short code fragment that calls another routine (4 times in a row), then returns.
- `frag_move_cmpi_ble_rts`: Short code fragment that copies 0 to a fixed memory address, then copies 2 to a fixed memory address, then copies an address to a fixed memory address, then copies 0 to a fixed memory address, then compares a fixed memory address with 19, then branches if the comparison was less or equal, then copies 19 to a fixed memory address, then returns.
- `initialize_game_state_and_dispatch`: Clears two chip-RAM words to zero, sets another word to 1, then calls several subroutines including one that copies fixed values to memory addresses, a routine at a fixed address with two address pointers loaded into a0 and a1, and routines in chip RAM. It finishes by jumping to an absolute address at a fixed address, acting as a startup or level-entry dispatcher.
- `reset_global_word_variables`: Stores zero into five consecutive 16-bit global variables starting near a fixed address and one additional word at a fixed address, then sets three separate global words to the values 1, 4, and 1 respectively before returning.
- `zero_out_data_structures`: Loops through a table starting at a fixed address, writing a zero longword into each entry spaced 26 bytes apart for a count read from the word at a fixed address.
- `run_repeated_frame_update_loop`: Sets a global word to 50 as a loop counter and writes 65281 into another global word, then executes seven subroutine calls in sequence per iteration.
- `validate_pointer_run_update_sequence`: Computes a pointer by adding a global word offset to a base table address, then checks whether the byte at that pointer equals 255 and whether a separate global word equals 1; if either check fails it returns.
- `set_pointer_and_run_update_sequence`: Stores the value an address into a global longword at a fixed address, then compares a separate global word against 1; if equal it overwrites that longword with an address.
- `load_data_by_level_threshold`: Compares a global word at a fixed address against thresholds of 9, 19, and 29 to select one of four branches.
- `unpack_level_data_from_table`: Uses a global index at a fixed address to look up a pointer from a table at a fixed address, then copies 59 longwords from the pointed data into a buffer at a fixed address and 4 longwords into a fixed address.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a2, then calls another routine, then loads the address of a fixed memory address into a2, then calls another routine (2 times in a row), then returns.
- `generate_grid_pattern_data`: Uses nested loops to fill an 11-by-19 grid: the outer loop runs 11 times incrementing a row offset in d4 by 16 each pass, and the inner loop runs 19 times.
- `frag_lea_bsr`: Short code fragment that loads the address of a fixed memory address into a1, then calls another routine, then loads the address of a fixed memory address into a1.
- `frag_move_dbra_rts_3`: Short code fragment that copies 639 to d0, then copies 0 to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `initialize_custom_chips_and_interrupts`: Raises the supervisor interrupt mask to level seven, disables all interrupts by writing to the CIA interrupt request register, saves the stack pointer, switches to a new stack, and copies twenty-three longwords from a table into the vector area starting at address eight.
- `patch_code_based_on_joystick_fire`: Reads CIAA_PRA twice: first checks bit 7 (fire button), and if clear sets bit 7 in a byte loaded from one global variable, storing the result into a self-modifying code operand.
- `frag_cmpi_beq_movem_jsr_rts`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was zero, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `read_joystick_direction_interrupt`: On an interrupt request with bit 5 set, reads JOY1DAT and JOY0DAT, decodes each into a directional byte (up, down, left, right) stored in separate globals, increments a frame counter, calls two subroutines, then clears all interrupt requests and returns from exception.
- `set_flag_bits_from_status_bytes`: Reads a byte from a global flag variable, then tests five separate bytes at offsets 39, 55, 49, 50, and 64 of a structure pointed to by a global pointer; for each zero byte it sets the corresponding bit (0, 1, 2, 3, or 7) in the flag byte.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (eori.b) and then falls through into the code that follows, with no return of its own.
- `handle_cia_keyboard_interrupt`: Checks bit 3 of the custom chip interrupt request register at a fixed address and exits early if clear.
- `frag_eori_ori_moveq_move_rts`: Short code fragment that exclusive-ors 0 into d0, then merges 0 into d0, then merges 6 into d0, then loads 20 into d5, then merges 12 into d6, then copies a fixed memory address to d0, then returns.
- `frag_move_rts_3`: Short code fragment that copies a fixed memory address to d0, then returns.
- `frag_btst_beq_move_rts`: Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was zero, then copies 16 to a fixed memory address, then returns.
- `poll_input_with_repeat_countdown`: Saves d0 on the stack, reads a global word into d0, and compares it against itself; if equal it falls through to call an input-checking routine that clears a mode flag and tests a byte at a fixed address.
- `check_input_and_set_mode_flag`: Clears a global word at a fixed address, then tests a byte at a fixed address; if it is zero the routine takes one path setting that word to 0 and another word at a fixed address to 1.
- `frag_lea_move_asl_addq_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 15 to d0, then copies the memory at a0 (advancing a0) to d1, then shifts d1 left by 1, then copies d1 to the memory at a1, then adds 4 to a1, then loops back while counting down d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_bsr_move_jmp`: Short code fragment that loads the address of a fixed memory address into a6, then loads the address of a fixed memory address into a3, then calls another routine, then copies 9984 to the status register, then jumps to another point in the code.
- `copy_and_transform_sprite_table_2`: Advances the pointer in a6 by 4 bytes, then copies 256 longwords (1024 bytes) from that source to a destination table at offset 212 relative to the program counter.
- `traverse_sprite_index_tree`: Traverses a two-level index tree using a bitstream from a4: reads 32-bit words, extracts bits one at a time via d6/d7 to select offsets into tables pointed to by a5 and a6, following negative-valued entries as terminal nodes.

### Fast Food! (1990)(Codemasters)[cr SKR].adf:1#unpacked

- `clear_registers_and_trap`: Sets bit 5 of d0, calls a subroutine to zero all general-purpose registers except a7, loads the address of a data block into a0, stores it at offset 128 of a global structure, and executes a software trap.
- `initialize_game_system`: Loads a data table pointer into a5, sets a6 to the custom chip base and a7 to a chip memory address, then calls seven sub-routines in sequence.
- `frag_bset_move_lea_moveq_clr_addq_dbra`: Short code fragment that sets bit 1 of a fixed memory address, then copies 32767 to the memory at an offset from a6 (2 times in a row), then copies 9984 to the status register, then loads the address of the memory at an offset from a6 into a0, then loads 7 into d0, then clears the memory at a0, then adds 8 to a0, then loops back while counting down d0, then returns.
- `emit_sprite_command_stream`: Calls a table-filling routine with two source tables and a count of 15, then writes eight hardcoded long constants sequentially into the buffer pointed to by a0.
- `fill_words_with_increments`: Writes a running sequence of word values into a table, four words per iteration: a counter, the high half of a 32-bit value, the counter plus two, and the low half of that value.
- `frag_move_addq_dbra_rts`: Short code fragment that copies 384 to d1, then copies d1 to the memory at a0 (advancing a0), then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then adds 2 to d1, then loops back while counting down d7, then returns.
- `frag_lea_bset_bclr_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then sets bit 7 of the memory at a0, then sets bit 3 of the memory at a0, then clears bit 3 of the memory at a0, then sets bit 3 of the memory at a0, then returns.
- `clear_all_general_registers`: Sets data registers d0 through d7 and address registers a0 through a6 to zero, leaving a7 unchanged, then returns.
- `initialize_hardware_control_structure`: Writes a series of immediate constants into fields at offsets 64 through 156 of the structure in a6, clearing several fields and setting others to specific values such as 256, -1, and 16385.
- `frag_lea_btst_beq_rts`: Short code fragment that loads the address of a fixed memory address into a6, then tests bit 5 of the memory at an offset from a6, then branches if the last result was zero, then returns.
- `load_sprite_data_by_state_index`: Checks whether the word at offset 12 of the structure in a5 equals 8 and exits if so.
- `update_multicolor_sprite_frame`: Updates a 16-entry multicolor sprite frame by either accumulating nibble planes from a source table into separate offset tables, or decrementing each of the 16 packed color values when a tick counter at offset 6 of the structure in a5 reaches 3.
- `frag_addq_cmpi_beq_rts_move`: Short code fragment that adds 1 to the memory at an offset from a5, then compares the memory at an offset from a5 with 200, then branches if the last result was zero, then compares the memory at an offset from a5 with 400, then branches if the last result was zero, then returns, then copies 1 to the memory at an offset from a5, then returns.
- `initialize_hardware_display_registers`: Writes a fixed value to a global variable, enables DMA via DMACON with bit 15 set, clears the background color register, then zeroes eight pairs of words starting at the sprite data hardware address.
- `clear_and_initialize_buffer`: Clears 32 consecutive bytes starting at a fixed memory location, then stores three register values (a0, a1, a2) into offsets 4, 12, and 0 of that same block.
- `validate_and_copy_disk_data`: Initializes CIA registers for disk I/O, loads a filename string and compares it case-insensitively against entries in a table of records indexed by a parameter.
- `validate_and_seek_disk_track`: Extends a word input in d0 to long, compares it against 1760, and returns error code 4 if greater or equal; otherwise it saves registers, divides the value by 11, compares the quotient with a word at offset 22 of the structure in a4, and if different stores the new quotient there.
- `read_disk_track_and_decode`: Configures the floppy disk controller registers (DSKSYNC, DSKPTH, DSKLEN, DMACON, ADKCON) to read a track from disk, waits for the DMA interrupt, then scans the raw data buffer for sync marks and decodes 16 sectors of MFM-encoded nibble data into a destination buffer using bit-unpacking with mask a fixed address and shift-left-1, accumulating an XOR checksum across all decoded words.
- `toggle_direction_on_fire_button`: Reads a 16-bit direction value from offset 30 of the structure in a4 and tests bit 1 of CIAA_PRA for the fire button.
- `step_motor_toward_target_position`: If the input value in d6 is at most 165, sets bit 2 of the CIAB port B register and conditionally clears it based on the least significant bit.
- `frag_lea_bset_bclr_rts`: Short code fragment that loads the address of a fixed memory address into a5, then sets bit 6 of the memory at a5, then sets bit 5 of the memory at a5, then sets bit 4 of the memory at a5, then sets bit 3 of the memory at a5, then clears bit 7 of the memory at a5, then clears bit 3 of the memory at a5, then returns.
- `frag_lea_bset_bclr_rts_3`: Short code fragment that loads the address of a fixed memory address into a5, then sets bit 7 of the memory at a5, then sets bit 3 of the memory at a5, then clears bit 3 of the memory at a5, then sets bit 3 of the memory at a5, then returns.
- `wait_for_disk_signal_then_reset`: Sets bit 1 of the CIAB port B register, then tests bit 4 of CIAA peripheral control A. While that bit is set, it pulses bit 0 of port B with a delay loop of 14000 iterations and re-checks.
- `decode_string_to_hardware_address`: Counts bytes from a null-terminated string, then iterates through characters multiplying by 13 with sign handling and adding lowercase letter offsets masked to 11 bits.
- `frag_lea_bsr_move_jmp_2`: Short code fragment that loads the address of a fixed memory address into a6, then loads the address of a fixed memory address into a3, then calls another routine, then copies 9984 to the status register, then jumps to another point in the code.
- `copy_run_length_encoded_bytes_2`: Clears d1 to zero, calls a bitfield traversal routine, then tests d5 for zero and exits if so.
- `traverse_bitfield_table_entries`: Uses d6 as a bit counter and shifts it right one bit per iteration, copying d4 into d5 as an index.
- `dispatch_via_bitfield_table`: Loads a 32-bit value from the address in a4 and post-increments a4, shifts it right by one bit, sets bit d7 into it, then branches based on the carry flag.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `copy_run_length_encoded_bytes`: Clears d1 to zero, calls a bitfield traversal routine, then tests d5 for zero and exits if so.
- `decode_huffman_tree_symbols_2`: Decodes Huffman-coded symbols by walking two binary decision trees indexed through tables at a5 and a6, reading bit-packed codes from the stream in a4 into a 32-bit register d6.
- `decode_huffman_tree_symbols`: Walks two Huffman-style binary decision trees using tables indexed by a5 and a6, reading bit-packed codes from the stream pointed to by a4 with d7 as the current bit.

### Fast Food! (1990)(Codemasters)[cr SKR].adf:Lev3.data (raw code file, load address unknown)

- `frag_move_jmp_2`: Short code fragment that copies the memory at a1 to the memory just below a0 (moving a0 down), then jumps to another point in the code.

### Fast Food! (1990)(Codemasters)[cr SKR].adf:Lev1.data (raw code file, load address unknown)

- `frag_move_jmp_3`: Short code fragment that copies the memory at a1 to the memory just below a0 (moving a0 down), then jumps to another point in the code.

### Fast Food! (1990)(Codemasters)[cr SKR].adf:Lev4.data (raw code file, load address unknown)

- `frag_move_jmp_4`: Short code fragment that copies the memory at a1 to the memory just below a0 (moving a0 down), then jumps to another point in the code.

### Fast Food! (1990)(Codemasters)[cr SKR].adf:Lev2.data (raw code file, load address unknown)

- `frag_move_jmp_5`: Short code fragment that copies the memory at a1 to the memory just below a0 (moving a0 down), then jumps to another point in the code.

### Fast Food! (1990)(Codemasters)[cr SKR].adf:FASTFOOD#unpacked (raw code file, load address unknown)

- `run_main_game_loop_dispatcher`: A large dispatch routine that decrements a countdown word at a global address and branches based on its value.
- `frag_move_dbra_rts_2`: Short code fragment that copies 15 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `copy_shifted_coordinates_to_output`: Loops 16 times reading packed words from a global coordinate table, shifts each word left by 1 bit, and writes the result to consecutive 4-byte-spaced slots in an output buffer at a fixed address.
- `decrement_packed_nibble_coordinates`: Loops over 16 packed words at a global address, extracting three nibbles from each word.
- `update_entity_positions_and_render`: First loops over 16 packed coordinate words, incrementing each nibble by 1 when its value is 8 or less.
- `draw_four_sprites_from_template`: Calls another routine four times in sequence, each time passing a different byte read from offsets 0, 1, 20, and 21 of the structure in a3 as d0.
- `compute_sprite_map_coordinates`: Divides d1 and d2 by 4 via arithmetic right shift, masks d2 to clear its low nibble, then computes a pointer into a global base address loaded from offset 2 of a work structure by shifting d1 right by 4 and left by 1.
- `frag_asr_move_andi_asl_rts_2`: Short code fragment that shifts d1 right by 2, then shifts d2 right by 2, then copies d1 to d4, then masks d4 with 15, then shifts d1 right by 4, then shifts d1 left by 1, then copies d1 to d5, then returns.
- `blit_sprite_with_bitmask_overlay`: Loops 16 times, each iteration computing a destination pointer from a base address plus an offset from a lookup table.
- `clamp_rectangle_within_bounds`: Compares the words at offsets 2 and 4 of the structure in a1 against boundary values: if offset 2 is less than 64 or offset 4 is not greater than 64, or if offset 2 is at least 1152 or offset 4 is at least 640, it writes -1 to offset 0 of the structure and zeroes d1.
- `spawn_entities_from_template_table`: Reads a count from a global table and clamps a speed value between 96 and 1120.
- `frag_lea_adda_muls_rts_2`: Short code fragment that loads the address of a fixed memory address into a3, then adds d1 to a3, then multiplies d2 by 20 (signed), then adds d2 to a3, then returns.
- `scan_entity_table_check_timers`: Loops through a table of 26-byte entity entries starting at a global address, checking each entry's first word for zero and exiting early if found.
- `manage_timers_update_entities`: Decrements a first countdown timer at offset a fixed address and toggles a flag at offset a fixed address, calling an entity update routine when the flag transitions; if that timer is zero, decrements a second countdown timer at offset a fixed address and toggles a separate flag at offset a fixed address.
- `dispatch_timed_entity_update_with`: Checks two global countdown timers; if both are zero it calls another routine directly.
- `apply_direction_bitmask_to_flags`: Reads a bitmask byte from one global variable and a flags word from another, then conditionally clears bits 0 through 3 of the flags word based on which bits are set in the mask.
- `update_movement_state_machine`: Increments a global counter modulo 4 and toggles a direction flag.
- `check_south_collision_boundary`: Checks two positions offset by 60 in the vertical direction using an identifier lookup routine.
- `check_north_collision_boundary`: Checks two positions offset by 60 in the vertical direction using an identifier lookup routine.
- `check_west_collision_boundary`: Checks two positions offset by 60 in the horizontal direction using an identifier lookup routine.
- `check_object_collisions_and_advance`: Calls an identifier lookup routine twice with two positions offset by 60 in one coordinate, exiting early if either result has bit 0 set in byte 1 of the returned structure.
- `advance_direction_counter`: When the word at offset 24 of the structure in a6 equals 2, it loads that word, shifts it left by 2, and stores the result as a byte at offset 20.
- `iterate_entity_array_update_eligible`: Increments a global counter modulo 4, then loops over an array of entities using a count from a global variable.
- `conditionally_trigger_direction`: Returns immediately if the word at offset 10 of the structure in a6 is zero.
- `select_direction_from_coordinate`: Calls two subroutines to compute adjacency and enabled-direction counts.
- `load_direction_coordinates`: Reads four consecutive words from a table indexed by the value at offset 24 of the structure in a6 (or from a default address when that value is 255) into four global coordinate variables.
- `accumulate_masked_random_deltas`: Calls a helper routine four times, each time masking the returned word with decimal 31 and adding it to one of four consecutive global words at offsets from a base address.
- `clear_disabled_coordinates`: Reads a global mask word and tests bits 0 through 3 individually; for each bit that is clear, it zeroes the corresponding one of four consecutive global coordinate words at offsets from a base address.
- `find_maximum_coordinate_value`: Compares four global coordinate words sequentially starting from zero and returns in d0 the largest signed value among them.
- `count_enabled_direction_bits`: Reads a global mask word into d7, tests bits 0 through 3, and increments d0 for each bit that is set, returning the total count of enabled directions in d0.
- `check_adjacent_cells_set_direction_mask`: Calls another routine with two words from offsets 2 and 4 of the structure in a6, then tests four byte values at offsets -20, +20, -1, and +1 relative to a0.
- `apply_direction_offset_to_position`: Reads a direction index from offset 24 of the structure in a6 and returns immediately if it equals 255.
- `update_byte_checksum_state`: Reads a byte from a global variable, decrements it, XORs with the next two bytes in memory, applies rotate-left and rotate-right operations, stores the result back, then computes a complement with an XOR of 48 against the second byte and returns the XOR of the third byte with the updated first byte.
- `match_object_identifier_table`: Computes an index from a base address and a word offset, then loops over a table of four-byte entries comparing each entry against the computed value.
- `iterate_food_collision_entries`: Loops over a table of word-sized entries starting at a fixed address, skipping entries whose first word is zero and calling a collision-checking subroutine for each non-zero entry.
- `process_food_object_collision`: Checks if two objects overlap within 40 pixels on both axes, then spawns a new object from a four-slot table at the second object's position with combined sprite data.
- `check_all_object_pairs`: Checks every unique pair of nine objects (spaced 26 bytes apart starting at a fixed table) for collision by calling a proximity-and-collision routine, then copies position and size data from one object into a rotating slot in a four-entry animation frame table and marks the source object as inactive before calling another routine.
- `check_pair_proximity_and_collide`: Validates two structures pointed to by a0 and a1 by checking that their type bytes are nonzero and not equal to 3, then tests whether the second structure's x and y coordinates fall within plus or minus 40 of the first structure's.
- `compare_pair_directions`: For each of two structures pointed to by a0 and a1, if the direction field at offset 24 is less than 2, it compares the x-coordinate at offset 2 and y-coordinate at offset 4 against the other structure's values and writes direction 0 or 1 (or 3 or 2) into offset 24 accordingly.
- `scatter_words_into_strided_structure_2`: Copies 152 consecutive words from a source buffer in a0 into a destination array in a1, distributing each group of four words at offsets 0, 4, 8, and 12 within successive 16-byte entries, then returns.
- `scatter_words_into_strided_structure`: Copies 152 consecutive words from a source buffer in a0 into a destination array in a1, distributing each group of four words at offsets 0, 38, 78, and 118 within each 158-byte structure element.
- `convert_binary_nibble_to_ascii_digits`: Reads two bytes from a source buffer pointed to by a0 and writes four ASCII digit characters to a destination buffer pointed to by a1.
- `run_frame_update_loop`: Calls a routine to get a value, masks it with 15, saves the old global and stores the new one, then calls several subroutines for initialization.
- `cycle_animation_frame_index`: Increments a global frame counter, wraps it to zero when it reaches 4, adds 11 to produce an offset, then calls another routine before returning.
- `run_frame_update_loop_2`: Stores a pointer into a global variable then enters a main loop that checks a byte counter, decrements it, calls several subroutines including one that processes game state, and branches based on a flag at a fixed address.
- `blt_copy_bitmapped_block`: Clears the Blt Con1 register, waits for the bit-blitter to become idle by polling the DMA configuration read register, then configures a single blit of 512 rows with a source and destination line modulus of 20 words each, an all-ones mask, and a combined control word selecting copy mode with no masking.
- `copy_sprite_data_and_dispatch`: Copies two blocks of bytes from source tables to destination arrays using nested loops with stride adjustments.
- `install_interrupt_server_node`: Stores the address in a0 into the pointer at offset 10 of the structure referenced by a0, linking it as a list node.
- `frag_clr_move_rts_2`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `compute_sprite_data_addresses`: Reads a configuration word and a character code from global variables, then loops over a table of 14 entries finding the maximum value among short integers spaced 4 bytes apart.
- `update_object_graphics_display`: Loops four times over entity structures spaced 32 bytes apart, reading position and size fields, writing sprite coordinates to hardware registers at the custom chip base address, and performing bit manipulation on coordinate nibbles based on a global phase counter.
- `process_object_command_records`: Loops over four object slots, reading 3-byte command records from a table at a fixed offset determined by a global index and slot number.
- `setup_sprite_from_level_table`: Clears bit 7 of the flag byte at offset 0 of the structure in a2, then copies eight longwords from a pointer table into a destination buffer if that pointer is non-null.
- `set_player_sprite_offset_2`: The routine writes a 16-bit value from a table indexed by a byte in D4 to the word at offset six from the pointer in A1.
- `update_entity_timed_animations_2`: Loops three times over entity structures spaced 32 bytes apart, testing a byte at offset 26 of each structure and calling another routine to process its animation when that byte is nonzero.
- `update_entity_timed_animations`: Updates three timed animation channels for an entity structure: each channel has an active flag, a countdown timer, a frame index, and a duration.
- `initialize_level_and_load_entities`: Selects a data pointer based on a global flag, calls multiple initialization subroutines, then branches on a level index to set chip memory addresses and copy tile data from one of four source tables.
- `initialize_grid_from_lookup_table`: Iterates an outer loop of 11 rows and an inner loop of 19 columns, reading a byte from a table at address a fixed address through a helper call whose result in d1 is stored into a buffer starting at a fixed address.
- `frag_lea_bsr_2`: Short code fragment that loads the address of a fixed memory address into a1, then calls another routine, then loads the address of a fixed memory address into a1.
- `clear_word_table_entries`: Loops 639 times writing a zero word through the pointer in a1, incrementing the pointer by one word each iteration, to clear a contiguous block of words starting at the address in a1.
- `poll_input_with_repeat_delay`: Saves d0, reads a global word twice to check if it has changed, and returns early if unchanged.
- `set_mode_flag_from_conditions`: Clears a global word at a fixed address to zero, then tests a byte at a fixed address; if nonzero it checks bit 7 of a byte at a fixed address, setting the global word to 1 and another global word at a fixed address to 0 when that bit is set, or setting the global word to 0 and the other global word to 1 otherwise.

### Fast Food! (1990)(Codemasters)[cr SKR].adf:fx#unpacked (raw code file, load address unknown)

- `frag_move_jmp_6`: Short code fragment that copies the memory at a1 to the memory just below a0 (moving a0 down), then jumps to another point in the code.

### Fast Food! (1990)(Codemasters)[cr SKR].adf:music#unpacked (raw code file, load address unknown)

- `frag_move_jmp_7`: Short code fragment that copies the memory at a1 to the memory just below a0 (moving a0 down), then jumps to another point in the code.

### Fast Food! (1990)(Codemasters)[cr SKR].adf:PROTEC_CODE#unpacked (raw code file, load address unknown)

- `compute_scroll_sprite_layout`: Loops computing scroll offsets, sprite Y-positions via a function call, and screen boundary checks for a scrolling display element, writing results into a structure at the pointer in a2.
