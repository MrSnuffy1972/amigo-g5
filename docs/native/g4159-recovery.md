# Game 4159 (king of the barbarians (19xx)(unicorns)[cr trilogy][t trilogy]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04159). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (922528 top-level bytes in 7 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 6 raw-word lines |
| Functions named and described | pass, 90 of 90 named (0 author symbols), 90 of 90 described (19 by rule, 55 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1649 of 1650 (99.94%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3088 of 3088 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 3098 |
| code | 13366 |
| data | 168121 |
| padding | 1175 |
| unused | 736768 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| King of the Barbarians (19xx)(Unicorns)[cr Trilogy][t Trilogy].adf:KOTB | 2 | 177 | 6 |
| King of the Barbarians (19xx)(Unicorns)[cr Trilogy][t Trilogy].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2802 | 73 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 92 | 9 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |

## Cases handled

- runtime segment an address: 1416 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 54 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- king of the barbarians (19xx)(unicorns)[cr trilogy][t trilogy]/King of the Barbarians (19xx)(Unicorns)[cr Trilogy][t Trilogy].adf:KOTB: emu (own depacker stub) stream found by ancient scan (148944 -> 19984 bytes) but only 2 of 2 sampled windows are in reference RAM: not used
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 3 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 3 address
- king of the barbarians (19xx)(unicorns)[cr trilogy][t trilogy]/King of the Barbarians (19xx)(Unicorns)[cr Trilogy][t Trilogy].adf:KOTB: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### King of the Barbarians (19xx)(Unicorns)[cr Trilogy][t Trilogy].adf:KOTB

- `decode_compressed_data`: Decompresses bitstream data using a recursive decoding process, writing output bytes through a pointer while managing internal state and checksums.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `decode_bitstream`: Processes compressed bit data using recursive manipulation and decoding routines, writing output bytes through a pointer while managing internal state and control flow based on bit values.
- `bit_manipulate_recursive`: Performs bit manipulation operations on input data using right shifts and rotates, recursively calling another routine based on certain conditions.
- `decode_bits_recursive`: Performs bit manipulation on input data using right shifts and rotates, recursively calling another routine when certain conditions are met, with a loop controlling the number of iterations.

### King of the Barbarians (19xx)(Unicorns)[cr Trilogy][t Trilogy].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_and_clear_memory`: Sets the stack pointer, enables interrupts via INTENA, clears chip memory at 61440 (1024 longwords), stores a handler address into a vector table entry, configures custom registers, calls an initialization routine, then clears a 8192-longword region starting at a fixed address and finally jumps to another routine.
- `handle_vblank_dma_countdown`: Increments a global frame counter, then checks for a vertical blank interrupt via the custom interrupt request register.
- `copy_block_and_clear_interrupts`: Copies 1024 longwords from the source in a0 to the destination in a1 using a dbra loop, then clears a global word at offset 740f2 and tests another global word at offset 75032.
- `reset_game_and_clear_buffers`: Sets the stack pointer, enables DMA via DMACON, clears two chip-memory regions (one longword at 48640 through 61440 and 3200 longwords starting at 61440), then loops incrementing a counter up to an address while calling subroutines and checking a status flag.
- `initialize_game_session_state`: Clears global state variables, copies four words between two tables, selects a data pointer based on a mode value, sets scroll offsets and tile parameters, then calls multiple subroutines to initialize the game session.
- `copy_sprite_data_to_display`: Copies word data from a source table at address 383e0 into a display buffer at c124 using an interleaved pattern with offsets of 2560, 5120, and 7680 bytes across 10 iterations per row for 3 rows.
- `copy_seven_data_blocks`: Saves all registers, then loops 7 times calling another routine that copies memory from a source in a0 to a destination in a1.
- `frag_move_lea_dbra_rts`: Short code fragment that copies 7 to d0, then copies the memory at an offset from a0 to the memory at an offset from a1 (4 times in a row), then copies the memory at a0 (advancing a0) to the memory at a1, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d0, then returns.
- `frag_move_lea_dbra_rts_2`: Short code fragment that copies 7 to d0, then copies the memory at an offset from a0 to the memory at an offset from a1 (4 times in a row), then copies the memory at a0 (advancing a0) to the memory at a1, then loads the address of the memory at an offset from a0 into a0, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d0, then returns.
- `check_entity_camera_collisions`: Computes camera center coordinates from global scroll offsets, then iterates through two entity tables (13 entries at one address with 32-byte stride, and up to 128 entries at another with 64-byte stride) performing axis-aligned bounding box overlap tests against the camera viewport.
- `dispatch_menu_input_state`: Computes a sprite position from a global index scaled by sixteen, stores it along with a second coordinate offset by twenty-four into two global words, then decrements a frame-delay counter and returns if it has not reached zero.
- `search_table_and_advance_counter`: Searches a table of words starting at address 2498 for a match with a global value at offset 4108, stopping at a sentinel of -1.
- `search_table_for_global_value`: Searches a table of words starting at address 72498 for a match with the global value at offset 4108, stopping at a sentinel of -1.
- `increment_counter_with_limit_check`: Checks a global word at offset 4104; if it is nonzero and its upper byte is clear, returns immediately.
- `decrement_counter_with_limit_check`: Checks a global word at offset 4100; if it is nonzero and its upper byte is clear, returns immediately.
- `check_entity_screen_proximity`: Scans up to 128 entity slots of 64 bytes each at address a fixed address, checking for valid type (1, 2, 4, or 6) and whether the entity's position overlaps a screen region defined by two global coordinate variables.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_movea_move_cmpi_beq_lea_dbra_rts`: Short code fragment that copies an address to a0, then copies 15 to d7, then compares the memory at a0 with 65535, then branches if the last result was zero, then copies 255 to the memory at a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d7, then returns.
- `update_entity_timers_and_dispatch`: Iterates over 128 entity slots of 64 bytes each starting at address a fixed address, decrementing a timer word at offset 12 in each active slot and reloading it from a random value (masked to 2 or 3, plus 2) when it reaches zero.
- `initialize_tile_entry_slots`: Sets the word at the pointer in a0 to -1, then loops up to 5 times over entries spaced 8 bytes apart starting 16 bytes into the structure.
- `spawn_entity_in_free_slot`: Decrements a global countdown at offset 343a and returns if still positive.
- `spawn_entity_with_random_position`: Decrements a global countdown at offset 3482 and returns if still positive.
- `update_entity_state_machine`: Iterates over an array of 32-byte entity structures starting at a fixed address, dispatching on a state word at offset 0 (values 1, 2, or 3) to run per-state logic: decrementing countdown timers at offsets 12, 20, and 22, advancing a frame counter at offset 6 with wrap-around thresholds, cycling through four sub-states masked by 3, and calling helper routines for direction lookup and collision checking.
- `frag_move_and_asl_add_movea_rts`: Short code fragment that copies d0 to the stack, then masks d0 with 15, then shifts d0 left by 2, then adds an address to d0, then copies d0 to a2, then adds the memory at a2 (advancing a2) to d2, then adds the memory at a2 to d3, then copies the top of the stack to d0, then returns.
- `initialize_tile_render_buffer`: Clears a block of memory starting at a fixed address up to a boundary, then calls a helper routine with an incremented parameter.
- `increment_digit_string_in_place`: Iterates through a string of characters starting at a global address, replacing space characters with the digit zero, then incrementing each character by one and resetting it to zero when it reaches the colon value, propagating carry to the previous character.
- `frag_movea_jsr_cmpa_bne_rts`: Short code fragment that copies an address to a0, then copies 49617 to a3, then calls another routine, then compares a0 with an address, then branches if the last result was not zero, then returns.
- `copy_tile_bytes_to_bitplane_buffer`: Reads two bytes from the buffer in a0, computes a source offset by shifting the first byte right by 2, multiplying by 160, and adjusting with bit tests on bits 1 and 0 of the second byte, then adds a base address.
- `manage_text_selection_cursor`: Reads 8 characters from a source string replacing spaces with semicolons, compares them against an 8-row by 7-column character grid to find a matching row or determine sort order, then enters a loop that reads a joystick state from a global word and moves a cursor character between values 59 and 64 within the selected row, calling helper routines to update display data after each move.
- `frag_jsr_rts`: Short code fragment that calls another routine (4 times in a row), then returns.
- `initialize_tile_data`: Clears a global variable, checks if it's zero, and if not, calls another routine with specific parameters before entering a loop that processes data elements.
- `iterate_and_copy_tile_entries`: Loops through entries pointed to by a0, computing a source address from d0 and d1 by multiplying d1 by 640, adding d0, and adding a base offset of an address.
- `copy_mapped_bitplane_rows`: Reads a byte from the buffer in a0, masks with 63, shifts right by 2, multiplies by 160, and adjusts by bit tests on bits 1 and 0 to compute an offset into the source table at a fixed address.
- `frag_move_dbra_rts_4`: Short code fragment that copies 65535 to d0, then loops back while counting down d0, then returns.
- `frag_move_sub_bne_rts`: Short code fragment that copies an address to d0, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `walk_linked_list_write_values`: Computes an index by shifting a global word right by 4 and adding another global word.
- `copy_word_tile_data_to_display`: Reads word values from a table at a global address and uses each to compute a source offset by multiplying by 160 and adding a base of an address.
- `copy_and_blend_sprite_planes`: Calls another routine, then iterates over 16 entries of a descriptor table at a fixed address (stride 32 bytes), skipping any whose first word is not -1.
- `copy_longword_blocks_to_chip_memory`: Iterates over 16 entries starting at a fixed address, checking each for sentinel values.
- `transform_track_data_blocks`: Processes up to sixteen entries from a descriptor table at a fixed address, computing a destination address from two global variables and an offset field, copying five interleaved word values from a source block into a working buffer with padding zeros, then applying a variable bit-rotation across the buffer rows using a carry-propagating shift loop.
- `calculate_direction_and_lookup`: Compares d1 against d3 and d0 against d2 to compute a direction value in d4 (bit 1 set when d1 exceeds d3, bit 0 set when d0 exceeds d2), using the absolute difference as the new coordinate.
- `frag_movem_clr_cmp_ble_or_sub_bra`: Short code fragment that saves registers on the stack, then clears d4, then compares d1 with d3, then branches if the comparison was less or equal, then merges 2 into d4, then subtracts d3 from d1, then jumps to another point in the code.
- `frag_sub_move_cmp_ble_or_bra`: Short code fragment that subtracts d1 from d3, then copies d3 to d1, then compares d0 with d2, then branches if the comparison was less or equal, then merges 1 into d4, then subtracts d2 from d0, then jumps to another point in the code.
- `compare_coordinates_with_bitmask`: Subtracts one coordinate from another to get a difference, then builds a bitmask by testing the upper nibble bits of that difference and shifting left accordingly.
- `adjust_index_via_shifted_comparisons`: Compares d1 shifted right by 1 against d0, incrementing d4 by 2 when less; then compares d1 shifted left by 1 against d0, adding another 2 if still less; finally compares d0 shifted right by 1 against d1, adding a last 2 if greater.
- `iterate_and_set_entry_flags`: Loops up to 64 times over a data structure starting at a fixed address, advancing by 16 bytes each iteration.
- `update_sprite_tile_animation`: Iterates over up to 64 sixteen-byte sprite descriptors starting at a fixed table, computing each sprite's screen column from its stored position relative to a global scroll value and marking it inactive if off-screen or too far ahead.
- `process_sprite_visibility_and_copy_tiles`: Computes a horizontal scroll offset from global variables, then iterates over up to 128 entries in a table at address a fixed address checking each entry's validity marker.
- `shift_and_blend_tile_rows`: Shifts a block of thirty-nine longwords in the structure pointed to by a6 upward by one slot, then iterates eight times over source data at a chip-RAM address computed from d0 multiplied by 192 plus an offset, combining each group of five longwords with AND and OR operations into the destination structure.
- `read_sprite_data_to_globals`: Computes a chip-RAM address from two input coordinates in d0 and d1 by shifting each right four bits, scaling one by 320 and doubling the other, then reads nine words at fixed offsets of 0, 320, and 640 bytes across three rows and stores them into consecutive global word variables.
- `fill_memory_regions_with_ones`: Fills a block of 64 entries of four longwords each at an absolute address with the value -1, then fills 2047 consecutive longwords at another absolute address with -1, and finally writes pairs of longwords at offsets 0 and 24 across sixteen 32-byte-strided slots at a third absolute address, all set to -1.
- `copy_word_list_to_display_buffer`: Indexes into a pointer table using d0 masked to 16 bits, dereferences to get a source list, then copies groups of six words terminated by -1 into a buffer at an absolute address in 64-byte-strided slots, writing zero as the first word of each slot and -1 as a terminator after each group.
- `frag_addq_ori`: Short code fragment that adds 2 to the memory just below a4 (moving a4 down), then merges 252 into d7, then merges 4 into d7 (2 times in a row).
- `prepare_display_bitplane_data`: Clears a global flag, then calls two subroutines three times to copy tile data from chip-RAM source addresses into destination buffers using computed offsets from global coordinate variables, and stores resulting word values at fixed offsets in a display buffer while setting bit 7 on certain stored values.
- `shift_and_combine_coordinates`: Shifts the value in d0 right by one bit, combines it with values from d1 through bit operations, and returns a 32-bit result in d2.
- `copy_tile_rows_to_buffers`: Computes two source addresses by multiplying d0 by 192 and adding fixed base offsets, then copies 16 rows of 4 words each from both sources into the buffers pointed to by a4 and a5.
- `adjust_coordinate_value`: Reads a value from a global memory location, modifies it by adding 2 and masking with 4094, then uses this adjusted value as an address to read another value.
- `update_sprite_positions`: Updates sprite positions by adding input values to coordinates, storing results in global variables and calling another routine to process the data.
- `deactivate_sprites_by_clearing`: Loops up to six times reading entries from a source list pointed to by a0, copying a word from a1 into each entry, then if the type field at offset 6 is not -1 it writes -1 into that field and also writes -1 into the first word of the corresponding structure in a table indexed by multiplying the type field by 16 and adding a base address.
- `copy_pattern_data_to_grid`: Indexes into a pointer table using d0 masked to four bits, dereferences to get source pattern data, then copies words from that source into a destination grid using nested loops with counters of 20, 12, and 8 iterations and fixed byte offsets between rows.
- `frag_cmp_ori`: Short code fragment that compares d0 with d0, then merges 0 into d7 (3 times in a row).
- `copy_tile_data_to_buffer`: Masks d0 to 4 bits, scales it by 4, and uses it to index into a table of pointers at a fixed address to load a source pointer.
- `load_background_data`: Loads background data by calculating memory addresses based on input parameters, copying tile data from source to destination addresses in a nested loop structure.
- `increment_and_reset_counters`: Increments a counter and checks if it reaches zero after masking with 15; if so, increments another counter and continues with a sequence of operations including resets and calls to other routines.
- `load_sprite_data`: Loads sprite data by calculating memory addresses based on input parameters, copying tile data from source to destination addresses in a nested loop structure.
- `poll_joystick_or_advance_frame`: If a global flag at offset 13642 is zero, reads joystick input into a global word at offset 18540 and returns.
- `read_joystick_input`: Reads the joystick port data register and extracts directional states using edge-detection via shift-and-XOR, setting individual bits in a result byte for each direction (up, down, left, right).
- `compute_bitmasks_copy_word_table`: Reads a global word value, shifts it right by 3 and masks off the low bits to form an offset added to five base addresses starting at a fixed address in steps of 16384, stores each result as a full 32-bit word into a structure, then copies 31 words from a global table to the hardware color register area.
- `init_display_hardware`: Waits for bit-five of the interrupt request register, runs a delay loop, clears that flag, then sets BPLCON0 to 20992, BPLCON1 to zero, BPL1MOD and BPL2MOD to 38, DDFSTRT to 48, DDFSTOP to 208, DIWSTRT and DIWSTOP for the display window.
- `frag_move_rts`: Short code fragment that copies 2 to a fixed memory address, then copies an address to a fixed memory address, then copies 22400 to a fixed memory address, then copies 64 to a fixed memory address, then copies 500 to a fixed memory address, then copies 33282 to a fixed memory address, then returns.
- `frag_move_dbra_rts`: Short code fragment that copies 2 to a fixed memory address, then copies 4096 to d0, then loops back while counting down d0, then copies an address to a fixed memory address, then copies 8960 to a fixed memory address, then copies 64 to a fixed memory address, then copies 600 to a fixed memory address, then copies 33282 to a fixed memory address, then returns.
- `frag_move_dbra_rts_2`: Short code fragment that copies 1 to a fixed memory address, then copies 4096 to d0, then loops back while counting down d0, then copies an address to a fixed memory address, then copies 10240 to a fixed memory address, then copies 64 to a fixed memory address, then copies 400 to a fixed memory address, then copies 33281 to a fixed memory address, then copies 32 to a fixed memory address, then returns.
- `frag_move_dbra_rts_3`: Short code fragment that copies 4 to a fixed memory address, then copies 4096 to d0, then loops back while counting down d0, then copies an address to a fixed memory address, then copies 22400 to a fixed memory address, then copies 64 to a fixed memory address, then copies 500 to a fixed memory address, then copies 33284 to a fixed memory address, then copies 32 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_input_state`: Updates input state variables including joystick and mouse button statuses, increments a counter in a global structure, and manages interrupt enable flags before returning.
- `frag_bsr_move`: Short code fragment that calls another routine, then copies an address to a fixed memory address, then copies an address to a fixed memory address.
- `update_counters`: Increments two global counters and processes data from a buffer until it encounters a zero byte, then calls another routine.
- `initialize_blitter`: Configures multiple blitter registers including address pointers, control words, and size parameters while waiting for a specific bit in a hardware status register to clear.
- `blitter_init_loop`: Increments a global counter and checks if it reaches a specific value, clearing the counter and setting up blitter registers when the condition is met.
- `frag_addq_bsr_bra`: Short code fragment that adds 1 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `process_data_block`: Processes data through multiple shift and rotate operations, writing transformed values to an output buffer while iterating through nested loops with decrementing counters.
- `frag_movea_cmpa_bne_move_bra`: Short code fragment that copies a fixed memory address to a2, then compares a2 with an address, then branches if the last result was not zero, then copies an address to a fixed memory address, then jumps to another point in the code.
- `frag_addq_lea_movea_moveq_move`: Short code fragment that adds 8 to a fixed memory address, then loads the address of a fixed memory address into a0, then copies a fixed memory address to a3, then loads the address of a fixed memory address into a5, then loads 24 into d3, then copies 256 to the memory at an offset from a5.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_jsr_tst_beq_jmp`: Short code fragment that copies 288 to a fixed memory address, then calls another routine, then tests a fixed memory address, then branches if the last result was zero, then copies 24580 to a fixed memory address, then copies 33056 to a fixed memory address, then jumps to another point in the code.
