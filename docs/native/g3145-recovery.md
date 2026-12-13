# Game 3145 (classic arcadia (1994)(alternative software)[cr dlm]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03145). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (948096 top-level bytes in 12 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 12 of 12 units identical (bytes and relocations), 164 raw-word lines |
| Functions named and described | pass, 211 of 211 named (0 author symbols), 211 of 211 described (49 by rule, 159 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 4748 of 4748 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 7612 of 7612 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 16275 |
| code | 28326 |
| data | 6661 |
| padding | 322 |
| unused | 896512 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Classic Arcadia (1994)(Alternative Software)[cr DLM].adf:bootblock | 1 | 103 | 3 |
| logged disk load from Classic Arcadia (1994)(Alternative Software)[cr DLM].adf boot-block load | 1 | 672 | 17 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3976 | 106 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2473 | 66 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 305 | 8 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 32 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 3 |

## Cases handled

- classic arcadia (1994)(alternative software)[cr dlm]/Classic Arcadia (1994)(Alternative Software)[cr DLM].adf: the boot block reads 9216 bytes from disk offset 878592 to an address (found statically); recovered as a unit
- runtime segment an address: 2995 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 1491 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 262 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-k3r1s0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 5 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 4 immediate, 1 displacement
- classic arcadia (1994)(alternative software)[cr dlm]/Classic Arcadia (1994)(Alternative Software)[cr DLM].adf: 1 logged loads cover 0 bytes of the image
- RAMSCAN: 7 confirmed routine segment(s) from the run-end RAM image, 1296 bytes, added as run-time units

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Classic Arcadia (1994)(Alternative Software)[cr DLM].adf:bootblock

- `initialize_boot_io`: Initializes an I/O request structure with specific command and memory parameters, then performs a hardware I/O operation using a global pointer.
- `validate_memory_regions`: Validates memory region parameters against thresholds and returns specific values based on comparison results.
- `clear_and_copy_structure_fields`: Clears a 40-word buffer and then copies data from a linked list structure into the buffer, repeating this process up to ten times.

### logged disk load from Classic Arcadia (1994)(Alternative Software)[cr DLM].adf boot-block load

- `swap_and_store_words`: Swaps the order of four consecutive 32-bit values in a global variable, then waits in a loop until a 16-bit field in a structure pointed to by a6 matches a fixed value.
- `process_pixel_data`: Processes pixel data by performing arithmetic operations on coordinates and storing results in a table, then reads and combines byte values from multiple memory locations based on calculated offsets.
- `process_input_byte`: Reads a byte from a buffer and processes it based on its value, updating various memory locations accordingly.
- `frag_addq_bra`: Short code fragment that adds 1 to a1, then adds 1 to a fixed memory address, then jumps to another point in the code.
- `frag_addq_clr_move_st_rts`: Short code fragment that adds 1 to a fixed memory address, then clears a fixed memory address, then copies an address to a fixed memory address, then sets a fixed memory address to all ones, then copies 300 to a fixed memory address, then returns.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.
- `frag_addq_move_lsl_add_lea_adda_rts`: Short code fragment that adds 1 to a fixed memory address, then copies a location in the code to d0, then shifts d0 left by 8, then adds d0 to d0, then loads the address of a fixed memory address into a0, then adds d0 to a0, then copies a0 to a fixed memory address, then returns.
- `frag_lea_moveq_move_addq_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then loads 31 into d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then adds 2 to a1, then loops back while counting down d0, then returns.
- `update_color_values`: Processes color data from two memory locations by extracting nibble values, comparing them, and adjusting the values through increment or decrement operations before storing the results back to memory.
- `frag_addq_cmp_beq_bmi_subq_bra`: Short code fragment that adds 1 to d0, then compares d1 with d4, then branches if the last result was zero, then branches if the last result was negative, then subtracts 1 from d1, then jumps to another point in the code.
- `frag_addq_cmp_beq_bmi_subq_bra_2`: Short code fragment that adds 1 to d1, then compares d2 with d5, then branches if the last result was zero, then branches if the last result was negative, then subtracts 1 from d2, then jumps to another point in the code.
- `frag_addq_lsl_or_move_dbra_rts`: Short code fragment that adds 1 to d2, then shifts d0 left by 8, then shifts d1 left by 4, then merges d2 into d0, then merges d1 into d0, then copies d0 to the memory at a1 (advancing a1), then adds 2 to a1, then loops back while counting down d7, then returns.
- `frag_btst_bne_move_clr_rts`: Short code fragment that tests bit 14 of the memory at an offset from a6, then branches if the last result was not zero, then copies an address to the memory at an offset from a6, then copies an address to the memory at an offset from a6, then clears the memory at an offset from a6, then copies 12304 to the memory at an offset from a6, then returns.
- `process_input_and_update_state`: Saves register contents to stack, initializes a hardware register, then processes input bytes while checking multiple status flags.
- `frag_subq_bgt_clr_st_bra`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the comparison was greater, then clears a fixed memory address, then sets a fixed memory address to all ones, then clears a fixed memory address, then jumps to another point in the code.
- `frag_bsr_addq_cmpi_ble_clr_st_bra`: Short code fragment that calls another routine, then adds 1 to a fixed memory address, then compares a fixed memory address with 17, then branches if the comparison was less or equal, then clears a fixed memory address, then calls another routine, then sets a fixed memory address to all ones, then jumps to another point in the code.
- `frag_bsr_clr_move_movem_rte`: Short code fragment that calls another routine, then clears a fixed memory address, then copies 32 to the memory at an offset from a6, then restores saved registers from the stack, then returns from the exception.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `run_joystick_attract_demo`: Initializes copper list pointer to a display list at address 17170, sets up a cursor position variable to 10, then enters a main loop polling joystick port data.
- `initialize_blitter_display_table`: Writes six pairs of values into consecutive global variables: addresses at offsets 7680, 7720, 7760, 7800, 7840 each paired with the constant 6, then stores two input register values.
- `run_frame_update_pipeline`: Calls four subroutines in sequence to perform initialization, display table setup, sprite blitting, and another update step.
- `wrap_counter_and_convert_digit`: Subtracts 100 from a global variable if it exceeds 99, calls another routine, then adds the ASCII character for zero twice to the global variable to convert it into an ASCII digit representation.
- `initialize_coppper_and_blitter`: Sets the COPPER second instruction fetch address, initializes multiple global variables with fixed constants and stride-based values, copies a 31-entry word table from chip memory to a local buffer, then calls subroutines to configure blitter transfers, poll input handlers, fill character buffers, and reset game state variables.
- `frag_lea_moveq_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 16 into d0, then calls another routine, then returns.
- `configure_blitter_single_transfer`: Waits for the blitter bit in DMACONR to clear, computes a source address from a table indexed by d0 and a destination address at chip memory offset a fixed address plus row and column offsets derived from d1 and d2.
- `blit_sprite_to_chip_memory`: Waits for the blitter idle bit in DMACONR, then sets up a blt-from-masked transfer: source path is computed from d0 minus 48 times 160 plus a fixed chip address, destination is at offset a fixed address scaled by d2 and d1.
- `blit_alternate_sprite_to_memory`: Waits for the blitter idle bit in DMACONR, then sets up a blit with source path from d0 minus 48 shifted left by 6 plus a chip-work RAM address.
- `frag_move_addq_subq_bne_rts`: Short code fragment that copies d1 to the memory at a0, then adds 8 to a0, then adds 1 to d1, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `copy_words_from_font_table`: Loops d0 times, reading a word from a table at chip address 57154 using an index derived from a global variable (wrapping to offset 178 if negative), writing each word to the buffer in a0 and advancing by 8 bytes.
- `poll_input_with_first_handler`: Runs an outer loop of 14 iterations, each calling another routine once to check a global variable against a bitmask of 19 and returning early if the condition is met.
- `poll_input_with_second_handler`: Runs an outer loop of 14 iterations, each calling another routine once to check a global variable against a bitmask of 19 and returning early if the condition is met.
- `fill_buffer_with_incrementing_characters`: Loops a number of times given by d0.w, storing an incrementing character starting from the value in d1.b plus '(' (40) into successive 8-byte-strided positions through the pointer in a0, then returns.
- `run_extended_input_poll_sequence`: Runs an outer loop of 14 iterations, each calling another routine three times then calling a second routine in seven separate inner loops of counts 3, 3, 3, 3, 3, 9, and 15 respectively.
- `build_quad_coordinate_table`: Reads four rows from the buffer in a0, each containing an x-coordinate, y-coordinate, and index.
- `frag_tst_beq_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then calls another routine (2 times in a row), then returns.
- `update_scroll_with_clamp`: Reads a word from a hardware register into d0, then if bit 3 of a global flag is set, adds it to two scroll-offset globals at offsets 4ed0 and 4ed2; if the second offset exceeds 319 it wraps both to 303 and 319.
- `spawn_object_from_pool`: Decrements a global countdown by 4 unless it equals 120, then checks bit 4 of a flag; if clear it zeroes the spawn index and returns.
- `process_entity_list_entries`: Loops through a count of entries in a 14-byte entity table starting at a fixed address.
- `find_object_at_point`: Loops up to 60 times through a table starting at offset 4eda in 14-byte entries, checking each entry's type field against 96 and testing whether d1 falls between the x-coordinates at offsets 4 and 6 and d2 falls between the y-coordinates at offsets 10 and 12.
- `update_projectile_positions_and`: Toggles a direction flag by XOR-ing with 2, reads a velocity delta from a table indexed by that flag, accumulates it into a global position offset, and decrements a countdown timer; when the timer reaches zero it resets velocities to zero and increments five separate byte counters.
- `scan_entity_table_for_match`: Clears a global flag, then iterates over 60 entries of a 14-byte-stride table starting from a base address.
- `spawn_entity_into_free_slot`: Checks a global condition and calls a random-number routine, then scans backward through up to 5 entries of a 14-byte table looking for one whose field at offset 0 is below 144.
- `check_entity_boundary_collision`: Loops over 8 entries of a 14-byte entity table.
- `process_four_entity_slots`: Loops four times through consecutive 14-byte entries starting at a fixed address.
- `mask_sprite_pixels_against_layer`: Iterates over 16 entries of a 14-byte entity table.
- `fill_display_buffer_with_pattern`: Reads a base address from a global pointer at offset 224, then loops over 4 rows of source data (each 32 bytes apart starting from a global table) and for each longword writes it four times consecutively into the destination buffer, advancing by 32 bytes per inner iteration across 24 inner iterations.
- `update_speed_from_timer_thresholds`: Checks whether a global mode flag equals 2; if so, saves bit 1 of a speed variable, clears the variable, then compares a global timer against thresholds 12, 24, 36, 48, 57, 58, and 59 to assign progressively larger values (4, 8, 12, 16, 20, 24, 28).
- `map_timer_to_speed_value`: Saves bit 1 of a global variable, clears that variable, then compares another global timer against thresholds 16, 32, 48, 57, 58, and 59 to select one of seven values (0, 4, 8, 12, 16, 20, or 24).
- `update_scrolling_position`: If a global value is below 3 it returns immediately.
- `set_scrolling_position_constants`: Assigns the constant values -14, 2, and 8 to three consecutive global variables in sequence, then returns.
- `test_entity_against_screen_bounds`: If a global counter exceeds 272, it loops over entries of a 14-byte entity table.
- `check_entity_overlap_with_region`: Tests a global flag and another counter before reading two coordinate values from globals and computing a bounding region by adding offsets.
- `dispatch_command_by_code_value`: Compares the word at the address in a0 against four constants (304, 312, 320, 328) and branches to different handlers for each.
- `frag_move_rts`: Short code fragment that copies 4 to a fixed memory address, then returns.
- `frag_addq_rts`: Short code fragment that adds 1 to a fixed memory address, then returns.
- `frag_addi_rts`: Short code fragment that adds 5000 to a fixed memory address, then returns.
- `frag_cmpi_beq_lsl_rts`: Short code fragment that compares a fixed memory address with 4, then branches if the last result was zero, then shifts  left by a fixed memory address, then returns.
- `frag_lea_moveq_addq_move_cmpi_blt_clr_a`: Short code fragment that loads the address of a fixed memory address into a0, then loads 1 into d0, then adds 1 to the memory at an offset from a0, then copies the memory at an offset from a0 to d1, then compares the memory at an offset from a0 with 200, then branches if the comparison was less, then clears the memory at a0, then adds 14 to a0, then loops back while counting down d0, then returns.
- `initialize_first_free_entity_slot`: If a global mode flag equals 1, it scans two entries of a 14-byte table for an inactive slot.
- `spawn_entity_with_bounds_check`: Checks a global slot pointer; if empty and a mode flag is set, calls a random-number routine and accumulates two global offsets into position variables.
- `initialize_sprite_block_data`: Calls a random-number routine and if the result is zero, adds constants to a global offset, calls another routine, then writes values including 4, 300, and 32 into several global variables and stores 112 through a pointer in a0.
- `set_parameters_from_mode`: Reads a word from a global variable at offset 4e02 and branches on its value; for each case it writes a mode number (2, 3, or 4) to a global at offset 256e and sets three other globals at offsets 6390, 60a4, and 5d76 to specific constant pairs.
- `initialize_game_state_globals`: Clears and sets numerous global variables to initial values, including writing constants like 3, 120, 2, and -56 to specific addresses.
- `scan_tables_copy_defaults`: Scans five separate tables of 12 entries each, spaced 14 bytes apart, checking whether the first word of each entry is zero.
- `check_bitfield_collision`: Tests a global flag and exits if zero, then checks whether a counter equals 4.
- `frag_adda_dbra_bra`: Short code fragment that adds 128 to a0, then adds 14 to a1, then loops back while counting down d1, then jumps to another point in the code.
- `frag_clr_rts_2`: Short code fragment that clears a fixed memory address (2 times in a row), then returns.
- `clamp_counter_and_run_frame_update`: Clamps a global variable to a maximum of 99, then calls a subroutine that performs frame update operations including display table setup, sprite blitting, entity processing, and scrolling.
- `build_sprite_layout_table`: Reads a frame index from a global counter, selects a source descriptor via a jump table, then loops over 3 rows and 4 columns writing sprite entries (type, x-offset, y-offset computed from a lookup table) into a buffer at offset 4eda, followed by clearing padding slots and an additional block of 11 zeroed entries.
- `update_scroll_position_with_clamping`: If a global flag at offset 56858 is nonzero, adds or subtracts 2 from two 16-bit scroll position values depending on bits 3 and 2 of a flags byte at offset 56425.
- `compute_direction_flag_from_timer`: Reads bit 1 from a global word at offset 5bc4, clears that word, then compares a timer value at offset de04 against thresholds 6, 12, 18, and 23 to set the global to 4, 8, 12, or 16 respectively, ORs back the saved bit 1, and clears the global entirely if the timer equals 60.
- `initialize_level_and_entity_data`: Sets multiple global variables to fixed constants, then loops 13 times writing zero at a stride of 14 bytes starting from a base address to clear an entity table; after the loop it sets additional globals to default values and calls several subroutines for audio stoppage, display setup, tile map expansion, sprite positioning, collision processing, and input handling.
- `expand_tile_map_planes_2`: Expands a compacted tile-index map into three separate bitplane buffers by iterating over 24 rows of 39 entries, reading each index byte and copying an 8-row-by-4-byte glyph pattern from a lookup table at offset a fixed address into the destination planes with plane strides of 44, 88, and 132 bytes respectively.
- `expand_tile_map_planes`: Expands a compacted tile-index map into three separate bitplane buffers by iterating over 24 rows of 39 entries, reading each index byte (clamped to zero if greater than four), looking up a 32-byte pattern from a table at offset a fixed address, and scattering the four bytes of that pattern across eight output positions with plane-stride offsets.
- `update_player_direction_and_velocity`: Reads a joystick or input byte, masks it against a global enable mask, and updates a direction state byte at offset 7990 if the new value differs from the old.
- `process_event_dispatch_table`: Reads a byte from a table indexed by a cycling counter, then loops over entries checking each for a negative sign; when active it calls a random routine and other sub-routines, tests bits against a global mask, and writes a computed result back into the table entry before continuing.
- `process_tile_collision_responses`: Loops over entities using a global index, reads a tile type byte from a map array, and for each non-zero tile performs collision testing via a called routine.
- `test_collision_at_four_offsets`: Computes a byte-map address from coordinates in a1 and d2, then tests four positions (center, above, left, right) by ANDing map bytes with a bitmask from a table at offset 3c48; sets bits 0 through 3 in a global at offset 6f32 for each occupied position.
- `compute_relative_direction_flags`: Clears a direction byte at offset 6f33, then compares two globals (at offsets 6e6a and 6e70) against coordinates at offsets 4 and 10 of the structure in a1; sets directional bits based on sign, and XOR-flips certain bits if a global at offset 3f3c is nonzero.
- `adjust_coordinates_by_direction_mask`: Tests bits 0 through 3 of d0; for each set bit it either subtracts or adds the value in d1 to word fields at offsets 4, 6, 10, and 12 of the structure pointed to by a1, allowing simultaneous horizontal and vertical coordinate adjustment.
- `clamp_and_display_digits`: Clamps two global values to a maximum of 99 each, calling a digit-conversion routine and another subroutine after each clamp, then clamps a third global value to an address and calls the conversion routine once more.
- `xor_decompress_map_block`: Checks if a byte at a computed offset in a bitmap at 76800 is nonzero; if so, computes a destination pointer into a chunky buffer from a global base, calls a random routine to select an XOR key from a table at 3bb6e, then loops 16 times XORing 8 bytes per iteration across rows spaced 176 bytes apart.
- `clear_object_data_slots`: Checks a byte at a computed offset in a table at absolute address a fixed address using row index d2 and column index d1; if nonzero, it computes a pointer into a structure pointed to by a global variable and clears eight bytes (at offsets 0, 1, 44, 45, 88, 89, 132, 133) across 16 consecutive entries of stride 176 in a loop.
- `clear_matching_entity_slots_and_effects`: Computes a combined coordinate key from offsets 4 and 10 of an entity structure in a0 (adding 15 to each word), stores it globally, then loops over four entity slots at stride 14 comparing their packed coordinates against that key.
- `update_sprite_positions_and_colors`: Updates four sprite entries by copying position words from a source table, applying boundary clamping to values 328 or 336 based on a global flag and a countdown timer, then writes computed positions into a sprite data structure using a lookup offset derived from a frame counter.
- `check_entity_screen_bounds`: Reads a position from a global variable, adds offsets of 8 and 16 to compute bounding coordinates, then loops up to 4 times comparing those against boundary values in a table at offset 28276.
- `initialize_entity_positions_from_grid`: Loops four times over an entity table at stride 14 starting from a fixed address.
- `set_flags_from_offsets`: Clears a global byte, then compares the signed word at offset 4 of the structure in a1 against 148: if greater it sets bit 3 of the global byte, if less it sets bit 4.
- `shift_entity_coordinates_by_delta`: Reads three global words (a lower bound, an upper bound, and a delta), then loops over entities in the structure pointed to by a1 (stride 14); for each entity it subtracts the delta from coordinates at offsets 10 and 12 if the value exceeds the lower bound, or adds the delta if the value is below the upper bound.
- `frag_tst_beq_clr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then returns.
- `set_mode_from_global_selector`: Reads a global word at 28186 and branches on its value: zero sets a mode variable to 2, a sub-variable to 1, and another to 7; one sets mode to 2, sub-variable to 4, and the other to 3; any other value sets mode to 1, sub-variable to 7, and the other to 3.
- `conditionally_reset_position_value`: Reads a global variable and compares it to 416.
- `reset_game_state_variables_2`: Initializes numerous global variables to fixed constants, selects a pair of values based on a mode selector at offset 2E18 (choosing among three sets), copies 27 words from one memory region to another in a loop, calls a helper function whose result is masked and added to 400 before storing, then clears additional globals and sets final default values.
- `stop_all_audio_channels`: Writes the value 57394 to all four Amiga AUD0LCH through AUD3LCH registers (setting period and control bits) and writes 1 to all four AUD0LEN through AUD3LEN length registers, then calls a hardware polling routine in a loop until it returns zero, effectively silencing and waiting for all audio DMA to complete.
- `update_camera_frame_state`: Checks an active flag, then based on a direction state (zero, one, or two) steps through frames from a lookup table at 18324, updating camera position variables and sprite coordinates while incrementing or decrementing a frame counter until it reaches a boundary value.
- `misidentified_data_block`: This region is not executable code; it is a block of data words misinterpreted as instructions by the disassembler.
- `run_main_game_loop`: Initializes hardware registers including COP2LCH and global variables, then enters a persistent loop that processes input, updates entity positions via helper routines, and checks for state changes to reconfigure boundary limits or reset game parameters.
- `clamp_and_update_displays`: Clamps three global values to maximums of 99, 99, and a large constant respectively, calling a display-update routine for each when the value exceeds its limit, then calls another routine to redraw the corresponding screen area with specific dimensions.
- `decompress_tilemap_and_blit_2`: Selects one of four tile-map banks by calling a random-number routine, copies 1159 bytes from a source table to a working buffer, then selects a second bank via repeated random calls until it differs from the first.
- `decompress_tilemap_and_blit`: Reads compressed tile indices from two source tables, expands them into a 28-row by 40-column planar bitmap and a 23-row by 19-column word-map in chip memory using self-modifying base pointers selected by a global mode flag, then waits for the blitter to finish and starts a full-screen blit of width 400 pixels and height 240.
- `frag_bsr_rts`: Short code fragment that calls another routine (2 times in a row), then returns.
- `process_scrolling_boundary`: Checks joystick or input flags in a global variable to adjust horizontal and vertical scroll offsets stored across several global variables, clamping positions when they exceed boundaries of 8 or 310 pixels, and updates a timer counter that triggers a reset when it reaches zero.
- `initialize_entity_slots`: When a mode byte equals 2 and a flag is set, scans a table of 14-byte entity structures for an empty slot (first word zero), fills it with type 136, position data derived from a global coordinate plus 12, color 204, and another parameter, then sets three global variables to 11, 300, and 40 before incrementing the active entity count.
- `check_tile_collisions_and_clear_entries`: Loops once over a single 14-byte entry at a global table, reading two coordinate words at offsets 4 and 10.
- `normalize_direction_byte`: Checks byte at offset 11 of the structure in a0 against four specific values (0, 64, -128, -64) and replaces each with a different constant (32, 96, -96, -32), effectively remapping certain direction or state codes to alternate values.
- `process_three_entity_lists`: Loads the address of three separate entity list structures into a0 in sequence, calling a boundary-check subroutine on each.
- `handle_entity_boundary_collision_response`: Reads coordinates from offsets 2 and 6 of the structure in a0, adds 7 to each, and checks them against four global boundary values.
- `update_pair_position_bounds`: Loops twice over two parallel arrays, copying a word from offset 2 of each source entry to offset 4 of the corresponding destination entry and storing that value plus 7 at offset 6.
- `frag_moveq_move_lsr_andi_movea_jmp`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a0 to d0, then shifts d0 right by 4, then masks d0 with 65532, then copies a location in the code to a2, then jumps to the address in a2.
- `compute_angle_from_adjacent_positive`: When the low 3 bits of d2 equal 7 and bytes at offsets 1 and 20 of a1 are both negative, stores 128 minus the word at offset 10 of a0 into byte 11 of a0; similarly when the low 4 bits of d1 equal 15 and those same bytes have specific signs, stores 256 minus that word instead.
- `compute_angle_from_prev_positive`: When the low 3 bits of d2 equal 7 and bytes at offsets -1 and 20 of a1 are both negative, stores 128 minus the word at offset 10 of a0 into byte 11 of a0; when the low 4 bits of d1 equal 0 with similar sign conditions on those bytes, stores 256 minus that word instead.
- `compute_angle_from_next_positive`: When the low 3 bits of d2 equal 0 and bytes at offsets 1 and -20 of a1 are both negative, stores 128 minus the word at offset 10 of a0 into byte 11 of a0; when the low 4 bits of d1 equal 15 with matching sign conditions on those two bytes, stores 256 minus that word instead.
- `compute_angle_from_prev_next_positive`: When the low 3 bits of d2 equal 0 and bytes at offsets -1 and -20 of a1 are both negative, stores 128 minus the word at offset 10 of a0 into byte 11 of a0; when the low 4 bits of d1 equal 0 with matching sign conditions on those two bytes, stores 256 minus that word instead.
- `adjust_tile_map_coordinates`: Calls another routine to compute source and destination addresses, then tests bit 3 of the returned word in d2.
- `copy_tile_map_block`: When bit 3 of the byte at a1 is clear, sets three global variables to constants and returns; otherwise it computes source and destination addresses from coordinate registers d1 and d2 into two tile-map buffers, then copies 8 rows of interleaved tile bytes (4 bytes per row from each of two source strips) into two destination blocks spaced 176 bytes apart using a loop.
- `allocate_entity_from_table`: When a global flag is nonzero and the byte at a1 is less than 8, scans up to 4 entries of a 14-byte entity table for an empty slot (first word zero), then fills it by looking up a tile type from a small indexed table, computing screen coordinates from d1 and d2 with offsets from a pointer table, and zeroing the last field.
- `fill_buffer_and_count_active_slots`: Fills a 531-byte buffer starting at a global address with 255, then scans a separate 455-byte table counting entries whose byte is non-negative and has bit 3 clear.
- `increment_counters_and_reset_overflowed`: Checks a global word for nonzero and another global for not equal to 2, toggles a third global word, then loops over 3 entries spaced 14 bytes apart in a table.
- `process_trigger_table_entries`: Decrements a global countdown counter if nonzero, then loops over three 14-byte table entries checking each for an active flag, a type in range 220 to 227, and position bounds against two global coordinates.
- `update_positions_from_velocity_table`: When a global state word equals 1, loops over entries spaced 12 bytes apart in a table.
- `bounce_positions_within_bounds`: When a global state equals 1, increments a global counter masked to 63 and loops over table entries spaced 12 bytes apart.
- `check_overlap_and_spawn_object`: When a global state equals 1, iterates over 3 entries spaced 12 bytes in one table and for each nonzero entry checks whether its position (offsets 2 and 6 plus 2) falls within the bounding box of any active entry in a second table.
- `initialize_game_state_variables`: Writes a sequence of constant values to numerous global variables including boundary limits, counters, and configuration words.
- `configure_level_parameters_by_mode`: Tests a global mode variable and branches into one of three paths.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_tst_bne_adda_dbra_jsr_subq_bpl_jmp`: Short code fragment that tests the memory at a0, then branches if the last result was not zero, then adds 14 to a0, then loops back while counting down d0, then calls another routine (2 times in a row), then subtracts 1 from a fixed memory address, then branches if the last result was not negative, then jumps to another point in the code.
- `initialize_grid_from_byte_map`: Clears 48 entries spaced 14 bytes apart starting at a fixed address, then reads bytes from an input pointer in a0 arranged as a 5-by-12 grid.
- `scroll_grid_and_toggle_direction`: Increments a global frame counter, then scans 48 entries spaced 14 bytes checking if any active entry has a negative value at offset 4 or exceeds 320 at offset 6.
- `manage_camera_scroll_and_spawning`: Clears a global word, then if another global is zero increments a frame counter and every fourth frame toggles bit 3 of a status byte.
- `check_object_screen_bounds`: Advances a timer field at offset 10 of the structure in a0 by the value at offset 8, resets both fields if the accumulated value goes negative, then scans two tables of 14-byte and 16-byte entries respectively for an object whose bounding box overlaps the screen-adjusted position.
- `check_camera_bounds_collision`: If a global flag is zero, reads two global coordinates, offsets them by small constants to form a bounding box, then loops over 15 entries in a table at stride 14 checking each entry's type and rectangular bounds against the box.
- `decrement_timer_and_spawn_entity`: Decrements a global countdown variable and returns if it is still positive.
- `frag_mulu_lea_adda_cmpi_blt`: Short code fragment that multiplies d0 by 14 (unsigned), then loads the address of a fixed memory address into a0, then adds d0 to a0, then compares the memory at a0 with 80, then branches if the comparison was less.
- `find_free_entity_slot_spawn`: Loops over 15 entries in a table at stride 14 looking for one whose type field is zero.
- `update_entity_positions_chase`: Loops over 15 entries in a table at stride 14.
- `spawn_entity_in_range`: If a global flag is zero and a countdown variable is nonzero, decrements the countdown and returns.
- `move_projectiles_check_bounds`: Loops over 15 entries in a table at stride 14.
- `decrement_timers_spawn_wave`: Loops over 4 entries at stride 14 decrementing each type field by 4 (treating type 8 as 4).
- `initialize_star_field_positions`: Calls a random-number routine 32 times in a loop, each time adding 32 to the result and storing it into consecutive words of a table at stride 8 starting at one address.
- `apply_bitmask_flags_to_sprite_cells_2`: Checks a global flag and if not equal to 1, loops 32 times reading pairs of words from a buffer.
- `apply_bitmask_flags_to_sprite_cells`: Loops d7 times, reading three words per iteration from a source buffer in a0: an index used to look up a base pointer from a table in a1, a value whose low 3 bits select a byte from a small lookup table and whose upper bits give a sub-offset added to the base pointer, and a bitmask word.
- `clamp_display_counters_draw`: Clamps three global values to maximums: two 16-bit values are capped at 99 and one 32-bit value is capped at a fixed address.
- `run_frame_update_and_reset_entities`: Calls three subroutines for object bounds checking, camera collision, projectile movement, timer decrementing, and position subtraction, then draws a rectangle of width 100 and height 64 at coordinates (99, 100) with color 8.
- `advance_scroll_offset`: Processes two entries at stride 14 starting from a table address.
- `set_difficulty_parameters`: Reads a global selector word and branches on its value: zero, one, or other.
- `decrement_four_counters_with_thresholds`: Checks four consecutive 16-bit global words starting at offset 0B90; for each one, if it equals a specific threshold (5, 5, 60, and 50 respectively) the branch skips the subtraction, otherwise it subtracts a constant (5, 1, 2, and 5) from that word.
- `decrement_timer_and_check_entity_overlap`: Tests a global countdown variable; if nonzero it decrements it and when it reaches zero writes seven constant values to hardware-adjacent globals controlling display or game parameters.
- `dispatch_sprite_type`: Compares the word at the address in a0 against five constant values (256, 264, 272, 280, and 288) and branches to one of five handlers on a match; if none match, it increments a global counter at offset 56864 by one before returning.
- `frag_addi_rts_2`: Short code fragment that adds 10000 to a fixed memory address, then returns.
- `frag_cmpi_beq_addq_rts`: Short code fragment that compares a fixed memory address with 8, then branches if the last result was zero, then adds 2 to a fixed memory address, then returns.
- `initialize_state_with_computed_speed`: Computes a value as (3 minus a global at offset AF1C) multiplied by 250 and stores it at offset BDA2; writes constants 3, 400, and 15 to three consecutive words starting at offset 003A, sets offsets BD98 to 16 and BD9A to 7, clears BD9C, then if the word at BD96 equals 240 and a counter at offset 1E40 is not 8, increments that counter; finally stores 240 into BD96 and -16 into BD9E.
- `initialize_state_with_computed_speed_2`: Computes (3 minus a global at offset AF1C) times 250 into offset BDA2; writes constants 5, 373, and 39 to three words starting at offset 003A, sets BD98 to 16 and BD9A to 7, clears BD9C, then if the word at BD96 equals 248 and a counter at offset 1E40 is not 8, increments that counter; finally stores 248 into BD96 and -8 into BD9E.
- `initialize_state_with_fixed_speed`: Stores the constant 100 at offset BDA2; writes constants 11, 600, and 39 to three words starting at offset 003A, sets BD98 to 2, BD9A to 7, and BD9C to 7, then if the word at BD96 equals 232 and a counter at offset 1E40 is not 8, increments that counter; finally stores 232 into BD96 and -8 into BD9E.
- `reset_game_state_variables`: Sets several global word variables to fixed constants, clears two arrays of 20 and 23 entries (14 bytes each) by zeroing their first word, copies a value from one global into another, then sets additional globals including timer and dimension parameters before returning.
- `reset_audio_and_clear_pointers`: Scans 128 bytes at offset 952 of a global structure to find the highest value, then clears 30 pointer entries in a table and resets audio volume registers AUD0VOL through AUD3VOL to zero along with several global state variables.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then clears a fixed memory address (3 times in a row), then copies 64 to a fixed memory address, then returns.
- `update_audio_and_display_state`: Checks two global words for zero and returns early if either is zero, then decrements a global counter by a value from another global word.
- `process_display_command_list`: Iterates a command list pointed to by a0 with index in d1, loading each 4-byte entry into a6 and decoding a command type from the high nibbles of bytes zero and one.
- `update_structure_value_and_status`: Masks a 16-bit value from the stack pointer, stores it at offset 24 of the structure in a6, and compares it to the value at offset 16; sets a byte at offset 22 to 1 if the masked value is less, otherwise clears offset 24.
- `dispatch_structure_command_type`: Reads a 12-bit value at offset 2 of the structure in a6; if zero, copies the word at offset 16 to output offset 6 and returns.
- `update_amiga_audio_channels`: Checks four channel state words for negative values to build a bitmask, then writes AUD0LCH through AUD3VOL registers from per-channel data and a lookup table, marks each consumed entry as used, and enables DMA and interrupts via DMACON and INTENA.
- `handle_audio_interrupt_request`: Reads the current interrupt request register (INTREQR), writes it back to INTREQ to acknowledge pending interrupts, masks it with two global words, stores the result into INTENA, shifts it right by 7 and writes to DMACON, then calls another routine; restores d0 from the stack and returns via rte.
- `build_bitmask_from_flag_bytes`: Clears a global byte at offset 1C99, then tests five separate flag bytes at offsets 169C, 16AC, 16A4, 16A5, and 16CC; for each non-zero flag it sets the corresponding bit (0 through 4) in the global byte.
- `frag_move_rts_2`: Short code fragment that copies a fixed memory address to a fixed memory address, then returns.
- `frag_bsr_move_andi_or_rts`: Short code fragment that calls another routine, then copies a fixed memory address to d0, then masks d0 with 31, then merges d0 into a fixed memory address, then returns.
- `apply_velocity_to_positions`: Loops twice over a table pointed to by a global variable, advancing the pointer by 7 words per entry.
- `subtract_delta_from_positions`: Loops over a table in a0 advancing by 7 words per entry, checking each entry's word at offset 0.
- `frag_tst_beq_bne_jsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then tests a fixed memory address, then branches if the last result was zero, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_sub_rts`: Short code fragment that copies a1 to a fixed memory address, then copies an address to d0, then subtracts a1 from d0, then copies d0 to a fixed memory address, then returns.
- `decompress_bcp_block`: Checks for a four-byte magic header at the address in a0, copies the uncompressed literal bytes described by the count at offset 4 from after the header into the output buffer, then enters a decompression loop that reads control bits and either copies literal bytes or emits back-references using an offset read via the bit reader and a length determined by further bit reads.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.
- `frag_move_rts_3`: Short code fragment that copies a fixed memory address to d0, then copies d0 to a fixed memory address, then returns.
- `frag_bsr_rts_2`: Short code fragment that calls another routine, then returns.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies a fixed memory address to d0, then copies d0 to a fixed memory address, then returns.
- `frag_bsr_move_rts_2`: Short code fragment that calls another routine, then copies 0 to a fixed memory address, then returns.
- `initialize_level_data_and_audio`: Stores a base address into a global variable, then scans 128 bytes starting at offset 952 of that block to find the largest signed byte value.
- `frag_movem_moveq_lea_move_rts`: Short code fragment that saves registers on the stack, then loads 0 into d0, then loads the address of a fixed memory address into a0, then copies d0 to the memory at an offset from a0 (4 times in a row), then copies 15 to a fixed memory address, then restores saved registers from the stack, then returns.
- `increment_frame_counter_check_audio`: Increments a global frame counter and compares it against a threshold; if the counter has not yet reached the threshold, it calls a sub-routine and branches onward.
- `init_audio_channels`: Initializes four audio channels by calling a setup routine for each with data from a table, then computes an address into a global variable and writes volume bytes to the custom chip registers for each channel.
- `validate_and_set_command_flags`: Compares a byte in d2 against two global bytes at addresses f3bf and f3be, returning early if either comparison fails; on match it right-shifts a global word by 4 bits, divides the result by the byte value, checks that the remainder is zero, and if so masks the low 12 bits of the word pointed to by a6 and ORs in the constant a fixed address before returning.
- `process_display_command_entry`: Processes a display command structure pointed to by a6, extracting high nibbles from offsets 0 and 2 into a combined command byte, looking up a descriptor table entry (30 bytes per record) to populate sprite dimensions, source address, and scroll offset fields within the structure.
- `frag_bsr_moveq_move_rts`: Short code fragment that calls another routine, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then copies d0 to the memory at an offset from a5, then returns.
- `dispatch_command_nibble_handlers`: Calls another routine, then checks that the low 12 bits of the word at offset 2 of the structure in a6 are nonzero and branches on the low nibble of that byte to one of several inline handlers (values 0 through 7, 10, and 14).
- `adjust_horizontal_position_with_clamping`: Reads a direction byte from offset 3 of the structure in a6 and, when a global flag at another address is zero, subtracts or adds the masked value to the 16-bit position word at offset 16, then clamps it between 113 and 856 by replacing the upper bits with the nearest bound.
- `search_table_and_set_scroll_target`: Reads the low 12 bits of the word at offset 0 of the structure in a6, then searches a lookup table indexed by the byte at offset 18 multiplied by 74 for the first entry greater than or equal to that value.
- `update_scroll_position_and_output`: Tests the word at offset 24 of the structure in a6 and returns if zero, otherwise adds or subtracts the byte at offset 23 from the word at offset 16 depending on the sign bit of the byte at offset 22, clamping the result to the value at offset 24.
- `update_scroll_and_vertical_position`: Computes a horizontal scroll delta by reading a sub-offset byte from offset 27, indexing a lookup table via bits shifted right by 2 and masked to 31, scaling the result by a nibble from offset 26 with a right shift of 7, adding or subtracting it from the position at offset 16 into offset 6 of the structure in a5, then advancing the sub-offset byte.
- `dispatch_command_nibble_handler_2`: Reads the low nibble of the command byte at offset 2 of the structure in a6 and branches to one of several handlers for values 9, 11, 12, 13, 14, and 15, falling through to another routine for unrecognised values.
- `dispatch_command_nibble_handler`: Extracts the low nibble from the byte at offset 3 of the structure in a6 and stores it into offset 18, then returns.
- `advance_object_frame_counter`: Reads the upper nibble of a byte at offset 31 of the structure in a6 as an index into a small lookup table, adds the retrieved value to a frame counter at offset 35, and if bit 7 becomes set, clears the counter.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_color_entry`: Updates a color entry in a table and manages associated counters and indices, while performing bit manipulation on color values.
- `frag_move_addq_bra`: Short code fragment that copies 9984 to the status register, then copies d0 to a fixed memory address, then adds 1 to d0, then jumps to another point in the code.
- `populate_table`: Fills three different memory locations with sequential values based on a loop counter, updating multiple tables with calculated offsets.
- `populate_lookup_table`: Fills a lookup table with sequential values and calculates sums of adjacent entries while updating multiple memory locations.
- `frag_move_rts_4`: Short code fragment that copies 32767 to a fixed memory address, then copies 0 to a fixed memory address, then returns.
- `sort_and_rearrange_data`: Sorts data in two arrays using insertion sort algorithm, then rearranges elements based on comparison results and updates memory locations.
- `update_color_table`: Updates color values in a table based on comparisons and rearranges entries using insertion sort logic, while managing a global counter and writing to a hardware color register.
- `process_color_data`: Processes color values by shifting bits, reading from lookup tables, and updating hardware color registers while modifying a global variable.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts_5`: Short code fragment that copies a fixed memory address to a fixed memory address (2 times in a row), then copies 51220 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `wait_for_five_vblank_lines`: Raises the interrupt priority level to 7, then repeatedly reads the VHPOSR register five times in succession, each time waiting until the high byte (vertical position) changes from the previous reading.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts_6`: Short code fragment that copies 0 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_block_to_chip_memory`: Saves all registers, reads a length value from offset 4 of a global pointer, then copies that many bytes plus eight from the pointed-to source into chip memory at address a fixed address using a byte-by-byte loop.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_bytes_with_stride_adjustment`: Copies 21 bytes from a source buffer pointed to by a2 into a destination buffer pointed to by a3, repeating this operation for a count in d6 while rewinding each pointer by 42 and 21 bytes respectively after each iteration.
- `frag_move_rts_7`: Short code fragment that copies 65535 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_cmpi_bne_tst_beq_move_subq_rts`: Short code fragment that compares the memory at a5 with 58, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was zero, then copies 91 to the memory at a5, then copies 58 to the memory at an offset from a5, then subtracts 1 from a fixed memory address, then returns.
- `frag_addq_cmpi_beq_move_rts`: Short code fragment that adds 1 to a fixed memory address, then compares a fixed memory address with 8, then branches if the last result was zero, then copies 63 to the memory at an offset from a5, then returns.
- `frag_move_rts_8`: Short code fragment that copies 65535 to a fixed memory address, then returns.
