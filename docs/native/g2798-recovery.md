# Game 2798 (bagitman (1992)(bignonia)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02798). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (922080 top-level bytes in 6 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 21 raw-word lines |
| Functions named and described | pass, 136 of 136 named (0 author symbols), 136 of 136 described (32 by rule, 101 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3482 of 3482 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 4775 of 4777 instructions identical in start and length, 1 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 660 |
| code | 19454 |
| data | 110639 |
| padding | 799 |
| unused | 790528 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Bagitman (1992)(Bignonia).adf:1 | 1 | 201 | 6 |
| Bagitman (1992)(Bignonia).adf:bootblock | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 778 | 15 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2828 | 94 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 952 | 20 |

## Cases handled

- runtime segment an address (play-lgpc02): 249 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 2285 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 753 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 6 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 3 immediate+address, 2 immediate, 1 immediate+displacement

## Cracktros (kept, not protection)

- none

## Copy protection found

- `initialize_hardware` (runtime segment an address): Initializes hardware registers including DMA control, interrupt enable, and coprocessor settings, then waits for vertical blanking interval before returning. Kind: disk hardware check. Pass path: The routine initializes hardware and performs a loop that checks for a specific condition (_DAT_00072cec == 0) before proceeding. If the check passes (i.e., the condition is met), it continues execution and restores interrupt and DMA states.

## Functions


### Bagitman (1992)(Bignonia).adf:1

- `frag_bra_bsr`: Short code fragment that jumps to another point in the code, then calls another routine, then jumps to another point in the code.
- `copy_and_process_data`: Copies data from a source table to a destination buffer while performing bit manipulation operations on values read from another table, then writes processed values to a hardware color register.
- `extract_byte_and_rotate_long`: Reads a longword from a table in a0, extracts the lowest byte into d7, stores this byte at the destination pointed to by a5, and performs a logical rotate right through the carry flag on the original longword in d0 before returning.
- `rotate_bits_right_2`: Performs bit rotation on a value stored in d0, using a counter in d1 to control the number of iterations.
- `unpack_data`: Reads a long word from memory, extracts a byte from it, stores that byte in memory, and rotates the original value right by one bit before returning.
- `rotate_bits_right`: Performs bit rotation on a value stored in d0, using a counter in d1 to control the number of iterations.

### Bagitman (1992)(Bignonia).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_lea`: Short code fragment that jumps to another point in the code, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `initialize_audio_and_entity_data`: Scans up to 127 entries in a table to find the first value exceeding a running maximum, then computes an offset into a data block.
- `update_music_channel_period`: Reads a music command byte and operand from a global state structure, then selects or adjusts an audio channel period value by scanning a note table indexed by the current channel counter, applies clamping bounds of 113 and 856 for certain command types, and writes the resulting period to the AUD0LCH hardware register.
- `process_entity_frame`: Processes an entity structure pointed to by a6: extracts a combined type index from high nibbles of bytes 0 and 1, loads sprite/animation data from lookup tables into offsets 4, 8, 18, 19, 36, 40, computes the display pointer at offset 10, then dispatches on the low nibble of byte 2 to call subroutines for sound effects, DMA configuration writes to the custom chip DMACON register, and background scroll updates.
- `compute_scroll_position_from_input`: Copies a 16-bit scroll position from offset 16 of the structure in a6 to offset 6 of the output structure in a5, then branches based on a lookup table value divided by 3 and nibbles at offset 3 of the state structure to adjust the position via a table search over 36 entries or by subtracting/adding a masked delta with boundary clamping against constants 113 and 856.
- `lookup_tile_boundary_threshold`: Searches a table of word entries indexed by a byte at offset 18 of the structure in a6 (multiplied by 74 for row stride) to find the first entry greater than the masked position word at offset zero.
- `update_scroll_position_and_lookup_tile`: Checks a word at offset 24 of the structure in a6 for zero and returns if so; otherwise it adds or subtracts a byte from offset 23 to a position word at offset 16 depending on a direction flag at offset 22, clamping against the value at offset 24.
- `update_scroll_offset`: Reads a position byte at offset 27 of the structure in a6, extracts an index via shift and mask, looks up a value from a table or computes one based on flags in offsets 30 and 27, multiplies by a speed nibble from offset 26, then adds or subtracts the result to a word at offset 16 and stores it into offset 6 of the structure in a5.
- `dispatch_low_nibble_command_2`: Calls another routine, then reads the low nibble of byte 2 of the structure in a6 as a command index and branches to one of several handlers for values 9 through 15, falling through to a default handler otherwise.
- `dispatch_low_nibble_command`: Extracts the low nibble of byte 3 from the structure in a6 as a command index and dispatches to one of many sub-handlers, most of which check a global flag before proceeding.
- `clear_sprite_entry`: The routine reads a nibble from a byte in a structure, uses it as an index into a global table and adds the result to another byte in the same structure.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (bchg.b) and then falls through into the code that follows, with no return of its own.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_level_and_wait_input_2`: Clears BLTCON1, enables DMA and interrupts via DMACON and INTENA, sets COP2 jump address, then calls several initialization subroutines.
- `frag_lea_move_addq_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 8315 to d7, then copies the memory at an offset from a0 to the memory at a0, then copies the memory at an offset from a0 to the memory at an offset from a0 (2 times in a row), then adds 6 to a0, then loops back while counting down d7, then returns.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 719 to d7, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `frag_lea_move_clr_addq_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 8315 to d7, then clears the memory at an offset from a0 (2 times in a row), then adds 6 to a0, then loops back while counting down d7, then returns.
- `copy_interleaved_quad_blocks`: Copies four source tables spaced 32768 bytes apart into a destination buffer in an interleaved pattern, writing one long from each table per iteration at offsets 0, 116, 236, and 356 within a 440-byte record.
- `copy_single_table_then_configure_state`: Copies 9 longs from a source table into a destination buffer with 440-byte stride over 199 blocks, then calls another routine with a pointer to a global data area.
- `advance_event_queue_pointer`: If a global word counter is zero, reads a 16-bit value from the address stored in a pointer variable into another global word, then advances the pointer by two and stores it back; otherwise skips to decrementing the global counter by one.
- `initialize_level_and_wait_input`: Initializes level data by copying sprite records and tile maps from static tables, sets up timers and game state variables, then polls CIAA_PRA for joystick fire button input in a loop before configuring player parameters and entering the main gameplay loop.
- `update_entity_timers_and_accumulate`: Advances three independent timer-pointer pairs: for each, if the countdown word reaches zero it reloads from a table (resetting the pointer to the table start when the first table entry is -1), then copies eight words of entity state data from the current table record and advances the pointer by one record.
- `adjust_counter_by_direction`: Reads a 16-bit global variable and compares it against 40; if equal, stores 2 into another global.
- `decrement_timer_reload_from_table`: Tests a global word counter; if zero and a pointer global points to data whose first word is -1, it resets the pointer to a static table.
- `load_and_initialize_level_data`: Calls several initialization subroutines, then copies 11 records of 6 bytes each from a static table into a sprite structure.
- `load_eight_words_from_record`: Loads a pointer from a global; if it equals -1, resets it to a static table.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (sbcd) and then falls through into the code that follows, with no return of its own.
- `handle_vblank_interrupt`: Saves all data and address registers, reads the INTREQR hardware register, acknowledges interrupt bits by writing 112 to INTREQ, tests bit 4 of the pending interrupt mask, and if set and a global flag is zero calls four subroutines in sequence before restoring registers and returning from exception.
- `frag_andi_lsl_move_cmp_bne_rts`: Short code fragment that masks d0 with 65535, then shifts d0 left by 8, then copies the memory at an offset from a6 to d1, then masks d1 with an address, then compares d0 with d1, then branches if the last result was not zero, then returns.
- `frag_move_ori_not_ror_andi_rts`: Short code fragment that copies a fixed memory address to d0, then merges 64 into a fixed memory address, then inverts d0, then rotates d0 right by 1, then masks a fixed memory address with 191, then copies d0 to a fixed memory address, then returns.
- `advance_first_waypoint_queue`: Checks a countdown word at a global variable; when zero it reloads the pointer from a table, reads two 16-bit values as a count and a type, decrements the count each call, optionally calls a coordinate comparison routine based on flags equal to 6, and increments a repeat counter up to 5 before resetting.
- `advance_second_waypoint_queue`: Mirrors the first waypoint queue logic using a separate set of globals: checks a countdown word, reloads from a shared table when exhausted, reads count and type pairs, decrements the count, calls a coordinate comparison routine based on flags equal to 6 selecting between two different coordinate tables, and tracks a repeat counter up to 5.
- `compare_two_coordinate_pairs`: Loads two 16-bit values from each of two structures pointed to by a1 and a2.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs two instructions (bchg.b, ori.l) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (ori.l) and then falls through into the code that follows, with no return of its own.
- `frag_move_bsr_rts`: Short code fragment that copies a fixed memory address to d0, then copies 7 to d2, then copies a fixed memory address to d3, then calls another routine, then copies d3 to a fixed memory address, then copies d4 to a fixed memory address, then returns.
- `read_mouse_or_joy0_input`: Tests a global mode flag; if nonzero it reads JOY0DAT into d0, passes it with a stored previous value in d3 and constant 6 in d2 to a decoding subroutine, stores the updated previous value and result; otherwise it calls a byte-swap comparison routine on JOY0DAT against a saved buffer and stores the resulting flags.
- `swap_bytes_check_joystick_fire`: Swaps two bytes between the buffer at a0 and the buffer at a1, then computes signed differences of each byte pair and sets bits 0-3 in d5 based on sign.
- `decode_nibbles_check_fire_button`: Splits a 16-bit value in d0 into two nibble-like fields by shifting and XORing, then tests individual bits to set flags in d4 (bits 0-3).
- `frag_move_bra`: Short code fragment that copies 11 to d7, then jumps to another point in the code.
- `copy_strided_records_conditionally`: Copies 33 records of 6 bytes each (a long followed by a word) from a source table at chip RAM address to a destination structure, using a stride of 6 for both.
- `initialize_multiple_game_variables`: Sets numerous global variables to fixed constants: stores 6, 50, 1, -1, 32843, and 51 into various offsets in a data block, sets two pointer globals to static addresses, stores 159 and 41 into separate globals, and clears five longs and one word at a table near the end of chip RAM.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies the memory at a0 (advancing a0) to the memory at an offset from a1 (7 times in a row), then returns.
- `initialize_coordinate_table_entries`: Loads the constant an address into d0 and stores its low word at offset 6 and high word at offset 2 of a global table.
- `frag_move_lea_moveq_swap_addq_dbra_rts`: Short code fragment that copies an address to d0, then loads the address of a fixed memory address into a0, then loads 7 into d7, then copies d0 to the memory at an offset from a0, then swaps the halves of d0, then copies d0 to the memory at an offset from a0, then swaps the halves of d0, then adds 8 to a0, then loops back while counting down d7, then returns.
- `unpack_sprite_tiles_and_copy_buffer`: Calls another routine with argument 244, then reads a byte index from a global table and uses it to select a record in a tile data table.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 53999 to d7, then clears the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `update_camera_scroll_and_layout`: When a mode flag equals 2 it averages two global position values, clamps the result between 159 and 799, snaps it within 2 units of a stored previous value, computes a parallax offset from the low nibble, and calls a layout routine; otherwise it selects one of three base addresses by comparing a position against thresholds 308 and 628 and writes eight word-sized fields at offsets spaced by 120 decimal.
- `frag_lea_bra`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a2, then jumps to another point in the code.
- `check_entity_position_alignment`: Checks if an entity's action state is between 1 and 3 and its type matches specific values, then verifies if its position coordinates align with a grid using bitwise masking; if aligned, it increments a counter by 100 and sets a global variable to 6.
- `replicate_byte_across_planes`: Reads a byte from a source pointer and writes it to three separate plane buffers at offsets a fixed address, a fixed address, and a fixed address across 20 rows spaced 360 bytes apart.
- `update_countdown_and_render_digits`: Decrements a delay counter at a global address; when it reaches zero, decrements a second countdown value.
- `render_two_digit_displays`: Sets up pointers for two digit displays, reads two global 16-bit values shifted right by 2, calls a decomposition subroutine to split each into four decimal digits, then loops over the digits writing character data from a font table into eight vertical rows spaced 90 bytes apart in two separate display buffers.
- `decompose_value_and_render_four_digits`: Takes a 16-bit value in d0 and decomposes it into four decimal digits by successive division by 1000, 100, and 10, storing each digit word at consecutive offsets through a0.
- `copy_twelve_longs_two_sources`: Copies nine 32-bit longs from the buffer pointed to by a0 into the buffer pointed to by a1, then copies three additional 32-bit longs from the buffer pointed to by a2 into the same destination buffer, advancing all pointers.
- `copy_twelve_longs_split_destinations`: Copies nine 32-bit longs from the source buffer in a0 to the destination in a1, then copies three more 32-bit longs from the same source in a0 to a separate destination buffer pointed to by a2.
- `process_two_entity_transfers`: Sets a global variable to 2 and a register to 12, then processes two entity transfers sequentially: for each, it copies twelve longs from one buffer to another via a shared destination using a table entry, runs position-alignment and action-state checks, then copies twelve longs back in the reverse direction.
- `process_dual_entity_action_states`: Checks two entity action states against value 51; for each match, increments a counter, copies nine longs between source and destination buffers using separate tables, saves a byte from one global offset to another, calls several subroutines including input reading and collision checks, conditionally sets a flag byte to -1, then swaps the saved byte back.
- `check_entity_action_timer`: Checks whether the entity action state at offset 478 of the structure pointed to by d0 equals 1, then compares a value at offset 482 against three constants (171, 27, 147) to select one of three global timer values; subtracts that global from the word at offset 480, adds 15, and masks with 65504, branching to another routine if the result is zero.
- `process_entity_state_transitions`: Checks an entity's current action state (at offset 2D0E) against sentinel value 51; if not idle, runs a shared update routine and then evaluates directional facing, collision proximity to other entities within a grid tolerance, and screen-edge alignment to determine whether the entity should transition to a different action state, writing new state values and coordinates into the entity's fields.
- `check_entity_state_flags`: Loops over sixteen six-byte descriptors, computing an entity pointer from packed coordinate words via a lookup table and base address.
- `initialize_four_state_pairs`: Loads pairs of address pointers for four entities and calls a shared alignment-checking subroutine three times with explicit lea/bsr sequences, then falls through into the next routine after setting up the fourth pair without an explicit call.
- `check_alignment_and_clear_state`: Checks whether a state word at a5 equals 1 or 2.
- `check_entity_grid_alignment`: Reads a 16-bit action state at offset 2D1E of the entity structure in d0 and returns if it is zero or greater than three.
- `check_grid_alignment_complement_flag`: Checks whether a state word at a3 equals 6; if not, it loads two words from the table at a2, subtracts d0 and d1 with an offset of 8 added to each difference, masks both results with 65520, and if both are zero it complements d5.
- `dispatch_entity_action_state`: Dispatches on an action-type value at offset 4622 of a state structure, branching to one of four handlers for values 50, 22, 23, and 25.
- `dispatch_entity_action_state_2`: Loads two words from an entity structure at offset 2D20, calls a coordinate-processing subroutine, then dispatches on the action state word at offset 2D1E through values 0 to 6 via branch table.
- `update_entity_action_state`: Reads the entity action state at offset 2D1E of the structure pointed to by d0; if it equals 1, 2, 4, or 5, sets a flag word at offset 2D02 to all-ones.
- `process_timed_event_and_advance`: Checks alignment conditions on two words from a1 against d0 and d1; if both pass, copies data from a1 to a0, stores 11 plus a value from d6 at offset 4 of a0, and sets two global state words to 5 and 1.
- `check_state_and_reset_timer`: Calls another routine, then checks a global state word: if it equals 3 or 1, calls a third routine.
- `dispatch_entity_action_by_state`: Reads a 16-bit state word at offset 22 of an entity structure and dispatches to one of three branches (state 0, 1, or 2).
- `initialize_forward_motion_state`: Compares a global flag against 257 and branches away if equal, otherwise stores 1 into one state word and 2 into another, then loads two words from a data table into the position accumulator and frame counter fields, adds a speed value from d6 to the accumulator, saves the advanced pointer, and branches into shared animation logic.
- `initialize_backward_motion_state`: Compares a different global flag against 257 and branches away if equal, otherwise stores 1 into one state word and 0 into another direction field, then loads two words from a data table into the position accumulator and frame counter fields, adds a speed value from d6 to the accumulator, saves the advanced pointer, and branches into shared animation logic.
- `advance_forward_animation_frame`: Checks a global flag for value 257 and if not set, adds a speed value from a global to a position accumulator and decrements a frame counter; when the counter reaches zero it loads the next duration and offset pair from a table pointed to by a global pointer, resetting the pointer to a second table start when the sentinel -1 is encountered.
- `advance_backward_animation_frame`: Mirrors R1 but subtracts the speed value from a global instead of adding it, moving a position accumulator in reverse; when the frame counter reaches zero it loads the next duration and offset pair from a table via a global pointer with sentinel reset.
- `frag_cmpi_bne_subq_bra_rts`: Short code fragment that compares a fixed memory address with 2, then branches if the last result was not zero, then subtracts 3 from a fixed memory address, then jumps to another point in the code, then returns.
- `initialize_animation_sequence`: Tests a global byte for value 2; if not equal it returns immediately.
- `process_entity_state_transitions_2`: Reads a global mode byte and selects an offset adjustment of 20 or 12, aligns a position accumulator at offset 32 of the entity structure to an 8-pixel boundary, stores a timer value from register d6 plus 10 into offset 36, clears bit 4 of a flag word in d7, then dispatches to one of four sub-handlers based on individual bits 0 through 3 of that flag word; if no flags remain set it clears a global byte and returns.
- `update_forward_motion_state`: Checks two global mode bytes to select between two movement paths.
- `update_backward_motion_state`: Mirrors the forward-motion routine but uses different global mode bytes and direction variables.
- `process_timed_event_direction`: Checks a global byte for value one; if set, it clears another global byte, stores one into two state words at offsets 30 and 22 of a structure, and conditionally sets a word at offset 36 to three plus a register value when a comparison word equals fifty.
- `process_timed_event_with_direction`: Checks a global byte for value 2, subtracts a speed value from a position accumulator, then tests a state word for values 22 or 23 to set a flag and decrement a countdown; when the countdown reaches zero it reloads a pointer from a table if the current entry is -1.
- `process_entity_state_transitions_3`: Initializes entity state fields (sets state word at offset 46 to 1, clears a flag at offset 30), then checks whether the position value at offset 32 falls within two specific ranges and compares a secondary value against a table entry plus three; if matched, sets the state word to 3.
- `align_position_with_flag_bits`: Reads a global word into d0 and tests three different global bytes for value 1; depending on which matches, it adds a specific constant (13, 21, or 29) to the position, masks off the low 3 bits, ORs in a byte from one of three global flag locations, subtracts 21, and stores the result back into the global word at offset 11554.
- `lookup_tile_graphic_indices`: Computes a base address from two input coordinates by dividing each by 8, scaling one by 120, and adding an offset to reach a map data area.
- `update_dual_timers_and_apply_bitmask`: Adds a speed value from one global to a position accumulator, decrements a countdown, and reloads the countdown and speed from a table when it reaches zero; then repeats the same pattern for a second independent timer pair.
- `apply_bitmask_at_tile_offsets`: Reads a 16-bit value from offset 2 of the structure in a0, multiplies it by 360, adds d1 to form an index, then ORs a mask from d2 into two longword planes at that index via pointers in a1 and a2, and ANDs a separate mask from d3 into two other planes via a3 and a4.
- `update_scroll_position_with_bounds`: Reads a direction bitmask from a global word, then for each of three axes adds or subtracts 3 to a corresponding global coordinate depending on whether the matching bit (0, 1, or 2) is set.
- `frag_btst_bne_rts`: Short code fragment that tests bit 14 of the memory at an offset from a6, then branches if the last result was not zero, then returns.
- `frag_lea_move_bsr_dbra`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 21 to d7, then calls another routine, then loops back while counting down d7.
- `conditionally_initialize_object_entries`: Loops 21 times over a flag byte array pointed to by a3; for each entry that is nonzero it advances a source pointer by 4 bytes and a destination pointer by 6 bytes without calling any routine, then decrements the loop counter.
- `batch_initialize_sprite_entries`: Stores the value 33792 into a word at offset 150 of the structure in a6, then calls a sprite initialization routine 12 times with a source pointer and a table address.
- `initialize_single_sprite_entry`: Reads a longword from the pointer in a0 into d3, copies it to d4 with 72000 added, calls another routine to process both values, then stores constants and computed addresses into fields of the structure at a6: offsets 64 through 102 receive values including 2544, 65535, the two address variants, and 1842.
- `initialize_sprite_from_packed_data`: Reads three words from a2 into d0-d2; extracts the low nibble of d0 as an index into a table at a1 to load two words into d5 and d4, shifts d0 right by 4 and left by 1 for a column value, multiplies d1 by 360 to compute a row offset, adds a base address, and stores the result into a0.
- `initialize_dual_sprite_entries`: Reads a longword from a0 into d3, copies it to d4 with an address added, calls another routine, then fills fields at offsets 64 through 102 of the structure in a6 with constants and addresses.
- `initialize_object_from_descriptor`: Reads three words from a descriptor pointed to by a2, computes two screen positions using multipliers of 360 and 376 with base offsets, stores the result into the output buffer at a0, calls another routine twice to process each position, and populates fields in the structure at a6 (offsets 64 through 102) including dimensions set to 114 decimal, a flag of 4035 decimal, and coordinate data.
- `frag_move_clr`: Short code fragment that copies the memory at a0 to d0, then clears a fixed memory address, then copies 56 to a fixed memory address, then copies 320 to a fixed memory address (2 times in a row).
- `store_four_vertical_positions`: Loads a base address into a0 and writes the upper and lower 16-bit halves of d0 plus values offset by 120 decimal into eight word-sized fields at offsets 2, 6, 10, 14, 18, 22, 26, and 30 of that structure, creating four pairs of vertically spaced positions.
- `frag_clr_jmp`: Short code fragment that clears a fixed memory address, then jumps to another point in the code.
- `frag_clr_jmp_2`: Short code fragment that clears a fixed memory address, then jumps to another point in the code.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_move_jmp`: Short code fragment that copies 65535 to a fixed memory address, then jumps to another point in the code.
- `frag_tst_bne_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address (3 times in a row), then returns.
- `update_audio_channel_periods`: Loops four times, reading period values from a table indexed by two bytes in a state structure, writing them to AUD3LCH and adjacent audio registers while disabling DMA via DMACON before each write, decrementing repeat counters, then waits briefly and restores the combined DMACON value.
- `update_digit_display_state`: Manages a state machine for digit display using a phase variable, decrementing 7 BCD-like counters at a table by subtracting 100, 10, or 1 per nibble when nonzero, then advancing the phase.
- `toggle_bit_via_hardware_register`: Reads a 16-bit value from hardware register offset 288 into d0, tests bit d0 of a global word at offset 336, then toggles bit d0 in the byte at offset 384 of a0 and clears bit d0 in the byte pointed to by a0 after post-increment.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_hardware`: Initializes hardware registers including DMA control, interrupt enable, and coprocessor settings, then waits for vertical blanking interval before returning.
- `copy_coordinates`: Copies 16-bit values from one memory location to another in a loop, updating multiple fields of a structure through pointer arithmetic.
- `frag_move_swap_add_adda_dbra_rts`: Short code fragment that copies a1 to d0, then copies d0 to the memory at an offset from a0, then swaps the halves of d0, then copies d0 to the memory at a0, then swaps the halves of d0, then adds d1 to d0, then adds d3 to a0, then loops back while counting down d2, then returns.
- `clamp_values`: Clamps 16-bit values between zero and maximum thresholds using conditional comparisons and assignments.
- `scale_pixels`: Performs fixed-point arithmetic operations on pixel data, combining multiplication and bit manipulation to produce scaled output values.
- `setup_graphics`: Calculates memory addresses for graphics rendering by performing arithmetic operations on coordinates and stores the results in a structure.
- `update_sprite_data`: Processes sprite animation data by reading byte values from three source pointers, using them as indices into a lookup table to update corresponding entries in a destination structure.
- `encode_coordinates_2`: Encodes coordinate values into a byte stream using bit manipulation and conditional increments based on carry flags, then stores the results in memory locations.
- `encode_coordinates`: Encodes coordinate values into a byte stream using bit manipulation and conditional increments based on carry flags, then stores the results in memory.
- `update_position_delta`: Calculates and updates position deltas by subtracting input values from stored coordinates, applying two's complement when negative, and updating global variables with the computed results.
- `check_game_conditions`: Evaluates multiple game state conditions including input from hardware registers, global variables, and timer values to determine the next course of action and update related state variables accordingly.
- `update_animation_state_2`: Updates animation state variables based on global conditions and performs conditional operations on counters, then returns.
- `frag_clr_move_rts`: Short code fragment that clears the memory at an offset from a6 (4 times in a row), then copies 15 to the memory at an offset from a6, then returns.
- `process_data_structure`: Processes a data structure by validating header fields, computing memory offsets through multiplication and addition operations, and populating an output array with calculated addresses based on input parameters.
- `update_audio_channels`: Updates audio channel parameters based on object data and global state, modifying hardware registers and processing audio envelopes.
- `process_game_objects`: Iterates through game object data, updates object properties based on stored instructions, and modifies global state variables accordingly.
- `initialize_object`: Initializes object properties based on a lookup table index, clears certain flags, and sets up position and state data.
- `store_channel_period_from_table`: Looks up a 16-bit value in a period table using a byte index and stores it in a field of the channel block.
- `process_audio_envelope`: Loops through audio channel data, checks a flag, and calls another routine when the flag is set, updating pointers and decrementing a counter.
- `update_animation_state`: Updates animation state variables based on frame counters and table lookups, then clears flags when counters reach zero.
