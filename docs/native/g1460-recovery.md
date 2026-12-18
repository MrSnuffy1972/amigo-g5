# Game 1460 (bill's tomato game (1992)(psygnosis)[cr skr][t +4 atx]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01460). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (909174 top-level bytes in 6 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 116 raw-word lines |
| Functions named and described | pass, 505 of 505 named (0 author symbols), 505 of 505 described (162 by rule, 252 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1269 of 1269 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2541 of 2541 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 150860 |
| code | 41618 |
| data | 509322 |
| padding | 14 |
| unused | 207360 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Bill's Tomato Game (1992)(Psygnosis)[cr SKR][t +4 ATX].adf:bootblock | 1 | 65 | 3 |
| logged disk load from Bill's Tomato Game (1992)(Psygnosis)[cr SKR][t +4 ATX].adf boot-block load | 1 | 131 | 4 |
| logged disk load from Bill's Tomato Game (1992)(Psygnosis)[cr SKR][t +4 ATX].adf boot-block load | 1 | 155 | 2 |
| logged disk load from Bill's Tomato Game (1992)(Psygnosis)[cr SKR][t +4 ATX].adf boot-block load | 1 | 9630 | 398 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 607 | 29 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1126 | 66 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |

## Cases handled

- bill's tomato game (1992)(psygnosis)[cr skr][t +4 atx]/Bill's Tomato Game (1992)(Psygnosis)[cr SKR][t +4 ATX].adf: custom-format (non-DOS) disk, 1339 non-empty blocks: matched against track-loaded segments
- bill's tomato game (1992)(psygnosis)[cr skr][t +4 atx]/Bill's Tomato Game (1992)(Psygnosis)[cr SKR][t +4 ATX].adf: the boot block reads 16384 bytes from disk offset 878592 to an address (found statically); recovered as a unit
- bill's tomato game (1992)(psygnosis)[cr skr][t +4 atx]/Bill's Tomato Game (1992)(Psygnosis)[cr SKR][t +4 ATX].adf: the boot block reads 25600 bytes from disk offset 844800 to an address (found statically); recovered as a unit
- bill's tomato game (1992)(psygnosis)[cr skr][t +4 atx]/Bill's Tomato Game (1992)(Psygnosis)[cr SKR][t +4 ATX].adf: the boot block reads 161792 bytes from disk offset 11264 to an address (found statically); recovered as a unit
- runtime segment an address: 528 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 616 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- bill's tomato game (1992)(psygnosis)[cr skr][t +4 atx]/Bill's Tomato Game (1992)(Psygnosis)[cr SKR][t +4 ATX].adf: 3 logged loads cover 203776 bytes of the image
- bill's tomato game (1992)(psygnosis)[cr skr][t +4 atx]/Bill's Tomato Game (1992)(Psygnosis)[cr SKR][t +4 ATX].adf: blocks 13-14 (bytes 6656-7680) outside the filesystem hold data, not code (opcode density 0.002, entropy 2.60)
- RAMSCAN: 3 confirmed routine segment(s) from the run-end RAM image, 230 bytes, added as run-time units
- 2 packed track region(s), 487936 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Bill's Tomato Game (1992)(Psygnosis)[cr SKR][t +4 ATX].adf:bootblock

- `probe_memory_types_then_start`: Sends two device requests through the system library, checks memory types three times and stores a flag for the first match in a global, then starts the program through its entry routine.
- `setup_interrupts`: Initializes the interrupt system by clearing pending interrupts and enabling the blitter and copper interrupts, then sets up the interrupt vector table and enables CPU interrupts before returning.
- `call_start_routine`: Calls the start routine and returns.

### logged disk load from Bill's Tomato Game (1992)(Psygnosis)[cr SKR][t +4 ATX].adf boot-block load

- `initialize_boot_structure`: Copies 75 longwords from a routine address to a global variable location, then jumps to that global variable.
- `stub_undecoded_boot_routine`: The decompiler produced no pseudo-code for this 89-instruction routine, so only its three calls are known.
- `select_half_or_input_word`: Returns half of one register word when a second register holds one, otherwise returns the first word unchanged.
- `mask_table_word_by_index`: Looks up a word in a fixed table using an index register, then returns it ANDed with a second register value.

### logged disk load from Bill's Tomato Game (1992)(Psygnosis)[cr SKR][t +4 ATX].adf boot-block load

- `store_byte_return_shifted_long`: Reads a longword just before an argument pointer, stores its low byte into a target, and returns the longword shifted right by one with its top bit set.
- `shift_bits_with_refill_call`: Shifts a bit register right by one place per iteration for a counted number of iterations, calling a routine to refill it whenever it becomes zero.

### logged disk load from Bill's Tomato Game (1992)(Psygnosis)[cr SKR][t +4 ATX].adf boot-block load

- `call_single_unnamed_routine`: Calls one unnamed routine and returns.
- `stub_undecoded_two_call_block`: The decompiler produced no pseudo-code for this nine-instruction routine.
- `relocate_block_and_jump`: Copies a block of words from the argument address to a fixed destination, choosing forward or backward order by comparing addresses.
- `relocate_words_then_jump`: Copies a counted run of word pairs from the argument address to the destination, backward or forward according to comparison flags, then copies 75 longwords into a global and calls it.
- `copy_words_forward_and_jump`: Copies a counted run of word pairs forward from the argument address to the destination, then copies 75 longwords into a global and calls it.
- `clear_memory_and_set_display`: If a global variable does not equal a specific value, it calls another routine, then loops to zero out 15000 words starting at a global pointer, and finally sets the BPLCON0 register to 25088.
- `accumulate_vertical_position`: Performs a series of additions using values from three memory locations, then adds the current VPOS register value to the result and returns it.
- `calculate_checksum_from_memory`: Updates three memory locations using a sequence of additions, then returns a value calculated by XORing the high byte of the result with its low byte.
- `update_memory_locations`: Updates three memory locations by adding the value of the second location to the first, and then adding that result to the third.
- `perform_bit_shifts`: Performs a series of bit shifts and arithmetic operations on data in registers, including swapping word halves and adding values with carry propagation.
- `perform_complex_arithmetic_loop`: Executes a loop performing various bitwise shifts, multiplications, and subtractions on register values, with the loop controlled by a decrementing counter.
- `process_unknown_data`: Processes data through a series of operations involving memory access and conditional branching without clear functional context.
- `configure_audio_dma`: Clears a global variable, enables DMA, loops to perform a delay, then sets AUD3LCH, AUD3LEN, and AUD3VOL using values from a pointer in d0, enables DMA with 32776, and potentially resets audio registers if a value at an offset is zero.
- `copy_and_clear_data`: If a condition is met, it copies a longword from a source to a destination and increments the destination pointer, then clears a longword at a location calculated from a register and a pointer.
- `initialize_game_state_2`: Initializes game state variables and video registers, then performs conditional bit setting based on input and hardware status before return.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `execute_function_and_clear_bit_2`: Calls multiple functions, manages memory locations, handles conditional logic based on input values, and sets or clears specific bits in memory.
- `frag_jsr_bclr_bra`: Short code fragment that calls another routine, then clears bit 7 of a fixed memory address, then jumps to another point in the code.
- `read_mouse_delta_accumulate`: Reads JOY0DAT at chip RAM address a fixed address, masks a stored previous value with 57568, computes horizontal and vertical deltas by subtracting old from new in both byte halves, shifts each delta right by 5 bits arithmetically, stores them into two global variables, and adds them to two accumulator globals that are then clamped between 0 and 199 horizontally and 0 and 304 vertically.
- `unknown_processing_routine`: A 56-instruction routine called by one other routine; its disassembly was not available for analysis.
- `frag_move_btst_beq_rts`: Short code fragment that copies 16 to a fixed memory address, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then returns.
- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `frag_move_cmp_beq_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then returns.
- `frag_move_bne_rts`: Short code fragment that copies a fixed memory address to d0, then branches if the last result was not zero, then returns.
- `wait_for_raster_line_2`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `convert_word_to_decimal_string`: Converts a 16-bit value in d7 to its decimal ASCII representation by repeatedly calling another routine with divisors 10000, 1000, 100, and 10, then adds 48 to the final remainder digit and stores each resulting byte into the buffer pointed to by a0.
- `frag_moveq_sub_bcs_addq_bra`: Short code fragment that loads 48 into d0, then subtracts d1 from d7, then branches if the carry flag is set, then adds 1 to d0, then jumps to another point in the code.
- `tiny_add_move_rts`: Small routine of 3 instructions that adds d1 to d7, then copies d0 to (a0)+, then returns.
- `convert_longword_to_decimal_string`: Converts a 32-bit value in d7 to its decimal ASCII representation by repeatedly calling another routine with divisors an address, 10000, 1000, 100, and 10, then adds 48 to the final remainder digit and stores each resulting byte into the buffer pointed to by a0.
- `frag_moveq_sub_bcs_addq_bra_2`: Short code fragment that loads 48 into d0, then subtracts d1 from d7, then branches if the carry flag is set, then adds 1 to d0, then jumps to another point in the code.
- `tiny_add_move_rts_2`: Small routine of 3 instructions that adds d1 to d7, then copies d0 to (a0)+, then returns.
- `format_longword_as_hex_digits`: Loops 8 times extracting each nibble from d7 via rotate-left-4, converting values 10 or above by adding 39 and values below 10 by adding 48 to produce ASCII hex characters, storing each byte into the buffer at a0.
- `format_word_as_hex_digits`: Loops 4 times extracting each nibble from d7 via rotate-left-4 on the word, converting values 10 or above by adding 39 and values below 10 by adding 48 to produce ASCII hex characters, storing each byte into the buffer at a0.
- `format_byte_as_hex_digit`: Loops 2 times extracting each nibble from d7 via rotate-left-4 on the byte, converting values 10 or above by adding 39 and values below 10 by adding 48 to produce ASCII hex characters, storing each byte into the buffer at a0.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads 31 into d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_move_clr_rts`: Short code fragment that copies a0 to the memory at an offset from a6, then clears the memory at an offset from a6, then returns.
- `apply_bitmask_to_graphics`: Calculates source and destination addresses based on d0, d1, and d2, then loops 18 times to perform bitwise operations, shifts, and swaps to modify pixel data in a buffer.
- `apply_shifted_bitmask`: Calculates source and destination addresses using d0, d1, and d2, then loops 18 times to perform bitwise OR, AND, and NOT operations on a buffer using values shifted by a bit count in d0.
- `apply_masked_graphics_with_function`: Calculates source and destination addresses, then loops 18 times to perform bitwise operations and calls another routine twice per iteration to modify pixel data in a buffer using both 32-bit and 16-bit logic.
- `manage_scroll_bounds_collisions`: Clamps a horizontal scroll position at global offset 5326 between -5 and a computed limit, checks a vertical position at 5330 against thresholds of 1024 and 1536, clamps another value at 5334 to 152, and calls a function pointer at 6024 with argument 6140 to reset camera state when bounds are exceeded.
- `scan_table_for_max_value`: Counts leading zero words from a global table at address 28956 to select a 16-byte entry in another table, then loops over 16 bytes finding the maximum unsigned byte value; subtracts that value from a global counter and, if a flag is unset and conditions on the value and a timer are met, calls another routine and resets several globals.
- `scan_second_table_max_value`: Counts trailing zero words from a global table at address 28896 to select a 16-byte entry in another table, then loops over 16 bytes finding the maximum unsigned byte value; adds that value to a global counter and, if a flag is unset and conditions on the value and a timer are met, calls another routine, sets flags, clears globals, and conditionally clears a timer.
- `scan_bitmask_table_max_value`: Reads a word from a global table at address 28892, masks it with 1024, then iterates over 16 entries using a priority lookup table to find the highest-priority matching index; adds that index to a global counter and, if a flag is unset and conditions on the value and a timer are met, calls another routine, sets flags, clears globals, and conditionally clears a timer.
- `scan_third_bitmask_max_value`: Reads a word from a global table at address 28882, masks it with 16, then iterates over 21 entries using a priority lookup table to find the highest-priority matching index; subtracts that index from a global counter and, if a flag is unset and conditions on the value and a timer are met, calls another routine, sets flags, clears globals, and conditionally clears a timer.
- `frag_lea_moveq_move_and_beq_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a2, then loads 21 into d7, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d1, then masks d1 with the memory at a1 (advancing a1), then copies d1 to the memory at a2 (advancing a2), then branches if the last result was zero, then loads 255 into d0, then loops back while counting down d7, then returns.
- `extract_bitfield_words_to_buffer`: Loops 21 times reading five longwords at offsets 0, 60, 120, 180, and 240 from a structure pointed to by a1, applying bitwise masking with complemented values to produce a combined result.
- `mask_word_array_with_bitmask`: Calls a helper routine to extract data into a buffer at 28882 using scroll coordinates from globals 5326 and 5334.
- `unreferenced_code_block`: A block of 15 instructions in memory that is never reached by any call or branch from other code in the loaded program.
- `unreferenced_small_routine`: A small routine of fifteen instructions located in an unreferenced gap between other code blocks, with no callers reaching it.
- `frag_btst_ori_cmp_beq_sgt_rts`: Short code fragment that tests bit d2 of the memory at a2, then merges 0 into an indexed entry from a0, then compares d0 with the memory at an offset from a5, then branches if the last result was zero, then sets the memory at an offset from a5 if the comparison was greater, then returns.
- `frag_cmp_beq_slt_rts`: Short code fragment that compares d0 with the memory at an offset from a5, then branches if the last result was zero, then sets the memory at an offset from a5 if the comparison was less, then returns.
- `initialize_scroll_and_map_state`: Clears multiple chip-RAM word variables, sets initial values for scroll position and map-related globals including a target value of 320 at offset 14CE and 1214 at offset 14D6, zeroes eight longwords starting at a chip-RAM address via a loop, and stores two base addresses into global pointer variables at offsets 89A and 89E.
- `compute_directional_scroll_velocity`: Computes horizontal and vertical scroll deltas by subtracting camera position globals from target positions, takes absolute values, compares them against a threshold derived from their difference halved, then selects one of several preset velocity pairs and sound-effect addresses to store into global variables at offsets 152E, 1530, 1D38, and 153A based on the sign and magnitude comparison.
- `frag_moveq_bra`: Short code fragment that loads 15 into d0, then jumps to another point in the code.
- `frag_moveq_move_addq_dbra_rts`: Short code fragment that loads 31 into d0, then copies 384 to d1, then copies d1 to the memory at a1 (advancing a1), then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then adds 2 to d1, then loops back while counting down d0, then returns.
- `build_scroll_offset_word_table`: Computes a scroll offset from a global position variable by negating it, adding 476, shifting left by 8, and storing the result plus a fixed value into a chip-RAM buffer.
- `frag_move_rts_4`: Short code fragment that copies an address to the memory at a0, then returns.
- `update_scroll_position_with_clamping`: Adjusts a horizontal scroll position global by comparing it against a target minus 32, applying graduated step sizes of 8, 4, or 1 depending on the distance threshold.
- `frag_tst_bpl_bchg_move`: Short code fragment that tests a fixed memory address, then branches if the last result was not negative, then flips bit 0 of a fixed memory address, then copies a fixed memory address to d1, then copies a fixed memory address to d3, then copies d3 to a fixed memory address, then copies d1 to a fixed memory address.
- `populate_map_column_offset_tables`: Computes two sets of column-offset tables in chip RAM. For each table it stores 10 pairs of word values derived by repeatedly adding a stride of 40 to a base address, writing the high and low words at successive offsets.
- `render_map_row_via_blitter_call`: Reads a byte from a tile-index table indexed by scroll position divided by 16, then loops over an inner count of 19 and outer count of 11 to call a blitting routine through a function pointer at offset 11B12.
- `render_two_map_rows_via_blitter`: Checks that the scroll position is aligned to a 16-pixel boundary and differs from a previous value, then processes two rows of map data.
- `frag_move_cmp_ble_moveq_bra`: Short code fragment that copies the memory at a0 (advancing a0) to d1, then compares d7 with d0, then branches if the comparison was less or equal, then loads 0 into d2, then copies d2 to an indexed entry from a1 (4 times in a row), then jumps to another point in the code.
- `encode_sprite_tile_indices`: Loops up to ten times, computing an index from a counter shifted left by two plus 79, and stores four derived bytes at offsets 0, 1, 20, and 21 of the structure pointed to by a1 indexed by d1.
- `frag_jsr_bsr_rts`: Short code fragment that calls another routine (4 times in a row), then returns.
- `advance_cyclic_table_entry`: Reads an index from a global variable and increments it, wrapping to negative one when it reaches the count stored at the front of a table pointed to by another global.
- `update_camera_scroll_state_machine`: Checks multiple global flags and timers to manage a state machine: it clamps scroll coordinates at offsets 14ce and 14d6, triggers sound effects via a jump to an address in a register, sets timer values like b0e4 and 90e4 into a global counter, and updates velocity variables based on directional flags.
- `check_seven_words_bitmask`: Calls a helper to extract data into the buffer at 28882 using scroll coordinates adjusted by a constant from a PC-relative table.
- `extract_bitmapped_sprite_words`: Reads a row boundary from a global variable, computes how many 200-byte rows to process, then loops over those rows extracting nibble-indexed 16-bit words from four interleaved 32-bit planar planes at offsets zero, forty, eighty, and one hundred twenty within each row.
- `clamp_vertical_scroll_position`: Copies two global values into working variables, subtracts a global offset and another constant from sixty-four, then adds the result to the second working value.
- `validate_display_word_ranges`: Loops sixteen times, calling a copper-wait routine each iteration.
- `frag_lea_jsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `process_copper_list_with_range_check`: Copies entries from a source list in a0 to a destination in a1, clearing words whose high half falls between three hundred eighty-four and four hundred forty-six.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 7499 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1) (2 times in a row), then loops back while counting down d0, then returns.
- `clear_two_longs_via_offset_call`: Saves registers d0 and a0 on the stack, advances a0 by sixty-six bytes, calls another routine at offset forty-two from the original a0, then clears the long at that address.
- `blend_planar_data_with_mask`: Calls a routine to obtain an output buffer pointer, then uses nested loops to read five words from a source structure and OR them together to form a mask.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_lea_movea_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies a0 to a2, then loads the address of a fixed memory address into a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1) (2 times in a row), then copies a location in the code to the memory at a2 (advancing a2) (3 times in a row), then returns.
- `check_proximity_to_target_position`: Loops up to ten times reading word pairs from a fixed table, subtracting two global coordinates from each pair.
- `frag_dbra_rts`: Short code fragment that loops back while counting down d7, then returns.
- `empty_unreached_routine`: Empty; no instructions are available for this routine.
- `initialize_game_display_system`: Initializes display hardware by calling several library routines to set up blitter, copper list, and bitmap structures.
- `frag_jsr_tst_beq_cmpi_blt_move_clr_rts`: Short code fragment that calls another routine, then tests a fixed memory address, then branches if the last result was zero, then compares a fixed memory address with 320, then branches if the comparison was less, then copies 32784 to a fixed memory address, then clears a fixed memory address, then returns.
- `run_frame_update_subroutines`: Calls a setup routine, then checks a global flag at 41578; if set it stores 7842 into a global at 7480, clears two words at offsets 5422 and 5424, then calls five sub-routines in sequence for animation or game logic updates before calling one final routine and returning.
- `frag_lea_jsr_cmpi_beq_sf_rts`: Short code fragment that loads the address of a location in the code into a0, then calls another routine, then compares a fixed memory address with 32784, then branches if the last result was zero, then calls another routine, then clears a fixed memory address, then returns.
- `advance_object_state_counter`: Checks that a word at offset 10 of the structure in a5 equals 9 and that a global vertical position at 5334 exceeds d1.
- `initialize_state_and_load_data`: Stores eight thousand into a global word, calls a delay routine with argument negative fifteen, then stores sixty-five thousand twenty-eight into another global, sets a flag byte to one, resets an index to negative one, and finally loads a0 with the address of a data table before calling another routine.
- `initialize_game_state_variables`: Stores initial values into a block of global word variables starting at offset 40206, setting scroll positions, velocities, and flags to defaults.
- `load_sprite_animation_data`: Writes color or attribute bytes into a structure pointed to by a6, then iterates over a table of byte entries using nested loops (12 outer by 20 inner).
- `frag_cmpi_bge_move_addq_bra`: Short code fragment that compares a fixed memory address with 288, then branches if the comparison was greater or equal, then copies 304 to a fixed memory address, then copies 193 to a fixed memory address, then adds 2 to a fixed memory address, then jumps to another point in the code.
- `advance_scroll_position_with_bounds`: Adds 42 to a horizontal scroll accumulator, shifts it left by 8 bits, and adds the result to a pixel scroll value stored in a global.
- `process_joystick_input_directions`: Tests bits 0 and 1 of two global bytes and writes values to a hardware register at offset 2160 if both are clear.
- `initialize_game_state`: Resets global flags, configures Amiga chipset display registers, loads two chunky-to-planar conversion tables, initializes sprite and entity subsystems via multiple calls, sets up a double-buffered pointer pair at a global address, and advances a level or scene counter stored in a global word.
- `check_fire_button_and_load_data`: Calls another routine with a pointer, then tests bit 6 of the CIAA_PRA register for a joystick fire button.
- `update_camera_scroll_position`: Checks multiple global flags to decide whether to adjust a horizontal scroll offset.
- `set_display_window_positions`: Stores 17 into a global word, sets up parameters in registers d0 through d3, and conditionally adds 160 to the third parameter if a global flag is set.
- `apply_velocity_to_scroll_position`: Copies current scroll positions into backup variables, then adds velocity values from one pair of globals into another pair.
- `update_scroll_position`: Updates global scroll coordinates by subtracting velocity values, clamps them within bounds if a flag is set, and calls a blitter routine four times to draw tiles at the calculated position.
- `check_scroll_boundary_and_reset`: Compares scroll coordinates at offsets 14ce and 14d6 against target values at 150e and 1510; if they match and a counter at 14e6 reaches zero, it resets the scroll position, clears velocity variables at offsets 14d2 through 14da, sets a flag at 14dc to 42, and calls several subroutines including one that plays a sound effect.
- `dispatch_queued_event_handler`: Contains two code paths: the first stores 10 into a global at 5350 and saves d0 into 5352 then returns.
- `test_value_within_range_bounds`: Loads two global word variables as lower and upper bounds, then compares them against four register arguments d0 through d3.
- `reset_full_game_state_block`: Clears or sets to default a large block of global word and long variables covering scroll positions, velocities, flags, counters, and pointers.
- `emit_four_coordinate_pairs`: Saves registers d0 through d3 on the stack, then computes four pairs of 16-bit values from those registers by adding, subtracting, and negating them in sequence.
- `execute_frame_update_sequence`: Calls five subroutines in sequence: one for scroll bounds management, one conditional on a global flag at 14fe, one for table advancement, and two final update routines.
- `check_flags_and_draw_sprite`: Tests three global flag bytes at offsets 5364, 5376, and 5510, branching out early if any is nonzero.
- `frag_tst_bmi_lea_jsr_st_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was negative, then tests a fixed memory address, then branches if the last result was negative, then loads the address of a fixed memory address into a0, then calls another routine, then sets a fixed memory address to all ones, then jumps to another point in the code.
- `frag_tst_bgt_lea_jsr_move_bra`: Short code fragment that tests a fixed memory address, then branches if the comparison was greater, then loads the address of a fixed memory address into a0, then calls another routine, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_cmpi_beq_tst_subq_lea_jsr_bra`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was zero, then tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then loads the address of a fixed memory address into a0, then calls another routine, then jumps to another point in the code.
- `frag_subq_lea_jsr_bra`: Short code fragment that subtracts 1 from a fixed memory address, then loads the address of a fixed memory address into a0, then calls another routine (2 times in a row), then jumps to another point in the code.
- `frag_subq_tst_bmi_bgt_lea_jsr_clr_bra`: Short code fragment that subtracts 1 from a fixed memory address, then tests a fixed memory address, then branches if the last result was negative, then branches if the comparison was greater, then loads the address of a fixed memory address into a0, then calls another routine, then clears a fixed memory address, then jumps to another point in the code.
- `frag_clr_jsr_cmpi_bhi_lea_move_rts`: Short code fragment that clears a fixed memory address, then calls another routine, then compares d0 with 768, then branches if the comparison was higher (unsigned), then compares d0 with 640, then branches if the comparison was higher (unsigned), then loads the address of a fixed memory address into a0, then calls another routine, then copies 5 to a fixed memory address, then returns.
- `frag_lea_jsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_lea_jsr_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then copies 40 to a fixed memory address, then returns.
- `iterate_and_call_sprite_handler`: Loops up to 48 times over a table of 90-byte entries starting at a fixed address.
- `unreachable_code_fragment`: A short unreachable code fragment of 34 instructions that branches into other routines for address loading, subtraction, and unsigned multiplication; no standalone purpose is evident from its entry conditions.
- `frag_lea_subi_mulu_adda_add_addq_bra`: Short code fragment that loads the address of a fixed memory address into a1, then subtracts 33 from d4, then multiplies d4 by 160 (unsigned), then adds d4 to a1, then adds the memory at an offset from a1 to d3, then adds 1 to d3, then jumps to another point in the code.
- `copy_and_scroll_sprite_data`: Computes a row index from d3, allocates a buffer via a call, then copies word data from a source array indexed through a global pointer using nested loops over rows and columns with stride 60 words.
- `frag_move_add_btst_beq_cmp_bgt_rts`: Short code fragment that copies a fixed memory address to d1, then adds d0 to d1, then tests bit 6 of a fixed memory address, then branches if the last result was zero, then compares d1 with a fixed memory address, then branches if the comparison was greater, then returns.
- `rotate_word_ring_buffer`: Calls another routine, then loads the address of a global table of 10 words.
- `adjust_scroll_position_flags`: Tests a global flag byte and returns if zero, then conditionally adds or subtracts 8 from two global word variables controlling scroll offsets based on several other flag bytes.
- `process_string_entry_flags`: Checks a global flag byte; if zero it returns.
- `process_level_transition_state`: Checks a global flag and exits if zero, then clears a status byte, stores a timer constant, resolves a pointer through a global table, calls an external routine, and writes 32800 to a hardware register.
- `frag_cmpi_bne_move_bra`: Short code fragment that compares a fixed memory address with 6, then branches if the last result was not zero, then copies 32880 to a fixed memory address, then jumps to another point in the code.
- `reset_state_and_call_handler`: Stores 32816 into a global word, then compares another global word against 10; if equal it increments a counter and stores 32768 into the same global word.
- `frag_jsr_lea_moveq_move_beq_cmpi_bne_ad`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a2, then loads 0 into d3, then loads 0 into d4, then copies the memory at a2 (advancing a2) to d4, then branches if the last result was zero, then compares d4 with 32, then branches if the last result was not zero, then adds 8 to d3, then jumps to another point in the code.
- `frag_lea_subi_mulu_adda_add_addq_bra_2`: Short code fragment that loads the address of a fixed memory address into a1, then subtracts 33 from d4, then multiplies d4 by 160 (unsigned), then adds d4 to a1, then adds the memory at an offset from a1 to d3, then adds 1 to d3, then jumps to another point in the code.
- `blit_two_screen_regions`: Computes a width value from d3 by halving it and subtracting from 156, pushes it on the stack.
- `copy_table_to_strided_buffer`: Calls another routine with a source address and a global pointer, then copies data from a global pointer into a destination buffer offset by 52800 bytes.
- `fill_word_pair_table_entries`: Loads two PC-relative table addresses and runs two identical loops of 8 iterations each.
- `decrement_timer_and_check_table`: Tests a global flag at offset 20558; if zero, calls a routine with code -6, decrements a word counter at offset 20554, and resets it to 4 when it goes negative.
- `increment_timer_and_check_table`: Tests a global flag at offset 20558; if zero, calls a routine with code -6, increments a word counter at offset 20554, and clears it to 0 when it reaches 5.
- `reset_game_state_flags`: Checks three global flags in sequence: if the first is nonzero or the second is zero it exits; if the third flag is set it clears several global bytes and words at offsets 5430, 5450, 5396, 5392, 5378, 5368, and a chip-memory location, then sets two other globals to one and negative one respectively.
- `reset_scroll_and_clear_timers`: Copies two global coordinates at offsets 5390 and 5392 into working variables, adding 17 to the first and subtracting 22 from the second, then stores them at offsets 5356 and 5364.
- `frag_movea_jsr_moveq_move_dbra_rts`: Short code fragment that copies a0 to a5, then calls another routine, then loads 44 into d7, then copies a5 to a2, then copies a0 to a1, then copies the memory at a2 (advancing a2) to the memory at a1 (advancing a1), then loops back while counting down d7, then copies 1 to the memory at an offset from a5, then returns.
- `frag_movea_lea_moveq_tst_beq_dbra_bra`: Short code fragment that copies a0 to a5, then loads the address of a fixed memory address into a0, then loads 47 into d0, then tests the memory at a0, then branches if the last result was zero, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then jumps to another point in the code.
- `frag_movea_move_bra`: Short code fragment that copies a0 to a1, then copies d0 to d1, then jumps to another point in the code.
- `frag_tst_bne_lea_dbra_bra`: Short code fragment that tests the memory at a1, then branches if the last result was not zero, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d1, then jumps to another point in the code.
- `frag_movea_moveq_cmpa_bne_move_dbra_clr`: Short code fragment that copies a1 to a2, then loads 44 into d2, then compares a1 with a fixed memory address, then branches if the last result was not zero, then copies a0 to a fixed memory address, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d2, then clears the memory at an offset from a2, then loops back while counting down d0, then returns.
- `allocate_entity_from_free_slot`: Scans an array of 48 entity slots starting at chip memory for one with a negative type field, then decrements a free-slot counter in a table and initializes the chosen entity by copying fields from a template table at offset 19 times the slot index.
- `clear_entity_slot_pointers`: Loops with dbra over d7 advancing a4 by 90 bytes each iteration, then decrements d1 and computes an address from a global word multiplied by 64 added to a base table.
- `frag_moveq_jsr_rts`: Short code fragment that loads 244 into d0, then calls another routine, then returns.
- `initialize_object_and_increment_counter`: Moves d0 into a0, sets a word to 1 at offset 2 of the structure, clears a global long at offset 20558, reads a word from offset 84 of the structure, decrements it, increments the corresponding entry in a table at address bd7e, calls a routine with code -11, stores 2 into a global variable at offset 20546, and writes a long constant to offset 23984.
- `clamp_horizontal_scroll_value`: Loads a pointer from a global variable into a1, reads two global words as d0 and d1, adds a PC-relative table value to d0, then resolves a secondary pointer through offset 4 of a0.
- `clamp_value_and_store_minimum`: Compares d0 with d2 and replaces d0 with d2 if d0 is greater, then stores the result as a word at offset 6 of the structure in a1.
- `frag_cmp_ble_move_rts`: Short code fragment that compares d1 with d3, then branches if the comparison was less or equal, then copies d3 to d1, then copies d1 to the memory at an offset from a1, then returns.
- `load_pointers_from_table_entries`: Loads four long-word pointers from a table starting at bd88, calling a routine at each pointer via jsr.
- `initialize_blocks_and_draw_sprites`: Decrements a global word at offset 20546 if nonzero, then initializes 18 structures of 300 bytes each with sentinel values (maximum long, -1, -2, 1) at fixed offsets.
- `initialize_display_and_check_beam`: Calls another routine to initialize the display system, then checks a global flag at offset 5488 and reads the vertical beam position register masked to the high byte for comparison; also calls a routine that compares d7 against 10 and a stored global value before updating sprite animation entries.
- `check_beam_position_and_reset`: Tests a global flag at offset 5488 and exits if clear, then reads the vertical beam position register masked to the high byte and compares it against 27648.
- `update_sprite_animation_entries`: Compares d7 against 10 and a stored global value, returning early if either condition fails.
- `adjust_value_based_on_range_comparison`: Reads a byte from a0, subtracts 47, shifts left by 4, and clamps the result to a range around 176.
- `frag_lea_add_adda_moveq_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a3, then adds d0 to d0, then adds d0 to a3, then loads 15 into d7, then copies the memory at a3 (advancing a3) to the memory at an offset from a1 (2 times in a row), then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d7, then returns.
- `copy_bytes_to_structure_fields`: Uses d0 as an index into a table at 222c8 (doubled for word offset), then copies four bytes from that table entry into offsets 180, 181, 240, and 241 of the structure in a1.
- `frag_move_cmp_beq_tst_bne_bsr_bra`: Short code fragment that copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then copies d0 to a fixed memory address, then tests d0, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_move_cmp_beq_bsr_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then calls another routine, then returns.
- `handle_countdown_and_display_state`: Decrements a global counter and calls a routine with a source table address.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (lea.l) and then falls through into the code that follows, with no return of its own.
- `copy_words_to_two_structures`: Copies five consecutive words from the buffer in a0 into two parallel structures: one at address 3518a and another at a second data area.
- `frag_move_lea_jsr_rts`: Short code fragment that copies a fixed memory address to d7, then copies d7 to a fixed memory address, then loads the address of a location in the code into a0, then calls another routine, then loads the address of a location in the code into a0, then copies 54616 to d0, then calls another routine, then returns.
- `push_word_and_set_pointers`: Pushes a 16-bit value from the address in a2 indexed by d3 times 2 onto the stack, then loads two fixed chip memory addresses into a1 and a2.
- `fill_paired_structure_byte_fields`: Loops over d7 four times, reading four consecutive bytes from a table at chip memory address a fixed address and storing each byte at offsets 0, 60, 120, and 240 of two parallel structures pointed to by a1 and a2.
- `fill_structure_fields_with_values`: Stores byte d1 at offsets 0, 60, and 120 of two structures pointed to by a1 and a2, and stores byte d0 at offset 240 of both.
- `initialize_sprite_data_blocks`: Loads three absolute addresses into a0 and calls subroutines at offsets 44872, 45904, and 44832 to initialize each block, then loads a fourth address and performs the same two operations.
- `check_positive_horizontal_threshold`: Reads a word at offset 8 of the structure in a5, subtracts a global variable at offset 5334, and if the result is negative with absolute value at most 12, adds 25 to a global counter at offset 5330.
- `check_negative_horizontal_threshold`: Reads a word at offset 8 of the structure in a5, subtracts a global variable at offset 5334, and if the result is negative with absolute value at most 12, subtracts 25 from a global counter at offset 5330.
- `trigger_action_on_boundary_flag`: Tests a byte at offset 86 of the structure in a5; if zero and a global flag at offset 5370 is set, it calls another routine with argument -5, sets the global flag and the byte at offset 86 to nonzero, writes 2 to offset 74, clears offset 10, stores -1 at offset 12, and writes 1 to offset 78.
- `reset_state_on_phase_match`: Compares a word at offset 10 of the structure in a5 against 2; if equal it clears bytes at offsets 86 and 5368, zeroes a global at offset 5368, then computes the absolute difference between a word at offset 6 of a5 and a global at offset 5326.
- `check_score_threshold_trigger`: Checks if a global counter at offset 86 of the structure in a5 is zero and another global value exceeds 384, then sets the counter, updates several fields in the structure, calls another routine with argument -4, and computes a derived value from the global counter by subtracting one-eighth of it, storing the negated result to a global variable.
- `frag_cmpi_bne_sf_rts`: Short code fragment that compares the memory at an offset from a5 with 2, then branches if the last result was not zero, then clears the memory at an offset from a5, then returns.
- `validate_entity_and_store_pointer`: Compares a long constant at offset 58 of the structure in a5 against a fixed value and exits if they match.
- `swap_active_entity_pointer`: Compares a5 against a global pointer and exits if they differ, then calls an external routine with argument -2.
- `init_tomato_level_state`: Checks that a field at offset 84 of the structure in a5 equals 3 and another field at offset 10 is nonzero, then clears a global flag, calls a routine with argument -7, sets the field at offset 2 to 1, increments an entry in a word table indexed by the value at offset 84 minus 1, sets two more globals, and conditionally writes a pointer value.
- `scan_tile_map_for_match`: Reads a pointer from offset 70 of the structure in a5 and exits with zero if null; otherwise selects between two pointers based on a global flag, loads a descriptor into a3 and a pixel buffer into a1, computes row and column counts from fields in a3, then uses nested dbra loops to test each word against a bitmask derived from offsets 180 and 240 of the data structure.
- `initialize_game_system_2`: Configures display hardware registers, loads copper list data, initializes memory regions via helper routines, allocates a 264-byte buffer, sets up sprite or entity tables, and checks a global flag to conditionally set additional state variables before returning.
- `set_joypad_refresh_register`: Sets bits 0 and 1 in a global byte at offset 2617, then tests the result; if both bits are clear it writes 32800 to a hardware register at offset 2160.
- `frag_bsr_jsr_rts`: Short code fragment that calls another routine (3 times in a row), then returns.
- `frag_jsr_sf_lea_rts`: Short code fragment that calls another routine, then clears a fixed memory address (2 times in a row), then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_movea_adda_move_bmi_lea_jsr_bra`: Short code fragment that copies a fixed memory address to a3, then adds 96 to a3, then adds the memory at a3 to a3, then copies the memory at a3 (advancing a3) to d1, then branches if the last result was negative, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to a0, then calls the routine whose address is in a0, then jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `toggle_flag_and_copy_buffer`: Tests a global byte at offset 2210 and inverts it with seq, then calls another routine.
- `initialize_level_display_resources`: Clears a status byte, calls several external routines including one that checks for a four-character identifier string.
- `check_flags_and_call_handler`: Sets bits 0 and 1 at two consecutive word-sized global variables, writing value 32912 to another global if the first pair was previously clear, then writes value 32928 if the second pair was previously clear.
- `frag_tst_bne_bsr_jsr_beq_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then calls another routine (3 times in a row), then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `call_stub`: Call stub: calls a routine at a fixed address outside this code unit, then returns to its own caller.
- `frag_jsr_sf_lea_rts_2`: Short code fragment that calls another routine, then clears a fixed memory address (2 times in a row), then loads the address of a location in the code into a0, then calls another routine, then returns.
- `frag_movea_adda_move_bmi_lea_jsr_bra_2`: Short code fragment that copies a fixed memory address to a3, then adds 0 to a3, then adds the memory at a3 to a3, then copies the memory at a3 (advancing a3) to d0, then branches if the last result was negative, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to a0, then calls the routine whose address is in a0, then jumps to another point in the code.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_game_state_and_display`: Checks the chip revision from custom register 6 and configures DMA and display registers accordingly.
- `cycle_audio_volume_and_display`: Sets an audio volume register to a fixed value, then checks the chip revision from custom register 6.
- `frag_suba_adda_move_addi_moveq_rts`: Short code fragment that subtracts a2 from a2, then adds 128 to a2, then copies 16545 to d2, then adds 1000 to d2, then loads 85 into d3, then copies 959 to d6, then returns.
- `frag_beq_dbra_rts`: Short code fragment that branches if the last result was zero, then loops back while counting down d6, then returns.
- `frag_cmp_bne_lea_move_lsr_rts`: Short code fragment that compares d3 with the memory at a2, then branches if the last result was not zero, then loads the address of a location in the code into a2, then copies 20153 to the memory at a2 (advancing a2), then copies an address to d0, then shifts d0 right by 1, then copies d0 to the memory at a2, then returns.
- `frag_tst_bne_move_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies 32768 to a fixed memory address, then jumps to another point in the code.
- `frag_move_rts_5`: Short code fragment that copies 32800 to a fixed memory address, then returns.
- `frag_move_bpl_addi_bra`: Short code fragment that copies a fixed memory address to d1, then copies a fixed memory address to d0, then branches if the last result was not negative, then adds 320 to d1, then jumps to another point in the code.
- `populate_stride_table_entries`: Loads a global table address into a0 and sets a stride of 80 in d0.
- `copy_three_data_blocks`: Reads a base pointer from a global variable and copies three separate regions into fixed destination buffers.
- `copy_block_to_buffer_reverse`: Reads a base pointer from a global variable, adds an offset, and copies 176 words from a fixed source buffer into the computed destination in rows of 16 words with a row stride of 46 bytes.
- `wait_vpos_then_copy_tiles`: Waits until the high byte of the vertical beam position register reaches 180, then copies a block of 352 bytes (175 words across 16 rows with a stride of 46 bytes per row) from a chip-memory source table into a destination buffer at an offset from a global pointer, using nested loops.
- `copy_block_with_source_skip`: Reads a base pointer from a global variable and copies 84 words from a fixed source buffer into the computed destination in rows of 14 words.
- `frag_movea_adda_lea_move_dbra_rts`: Short code fragment that copies a fixed memory address to a0, then adds 76160 to a0, then loads the address of a fixed memory address into a1, then copies 15999 to d7, then copies the memory just below a1 (moving a1 down) to the memory just below a0 (moving a0 down), then loops back while counting down d7, then returns.
- `detect_display_scanline_stability`: Reads the vertical beam position register at chip memory offset 6 up to 1000 times, comparing consecutive high-byte values and counting mismatches.
- `initialize_credits_screen_layout`: Sets the color register to a fixed value, then uses nested loops (139 outer, 17 inner) to fill a large structure at an offset from a global base pointer with alternating zero and minus-one longwords.
- `initialize_high_score_screen_layout`: Uses nested loops (49 outer, 17 inner) to fill a structure at an offset from a global base pointer with alternating zero and minus-one longwords.
- `initialize_options_screen_layout`: Uses nested loops (69 outer, 17 inner) to fill a structure at an offset from a global base pointer with alternating zero and minus-one longwords.
- `fill_border_pattern_and_load_logo`: Fills a large structure with alternating rows of zero and minus-one longwords using nested loops of 109 outer and 18 inner iterations, then calls a drawing routine and loads two words from a data table.
- `initialize_scroll_table_and_draw_2`: Pushes a byte from d6 onto the stack, zeroes a large block of chip memory at offsets 0 through 236 in a structure pointed to by a global pointer using nested dbra loops (17 inner iterations over 69 outer), sets a hardware register to 15, calls a drawing routine with four coordinate values, then draws two text strings from chip-memory tables.
- `parse_byte_stream_with_space_skip`: Stores a byte from d0 into a buffer at index d2 if d2 is not yet 4, then increments d2 and clears the next byte.
- `frag_lea_subi_mulu_adda_add_addq_bra_3`: Short code fragment that loads the address of a fixed memory address into a1, then subtracts 33 from d4, then multiplies d4 by 160 (unsigned), then adds d4 to a1, then adds the memory at an offset from a1 to d3, then adds 1 to d3, then jumps to another point in the code.
- `initialize_scroll_table_and_draw`: Computes a horizontal offset by halving d3 and subtracting it from 312.
- `parse_four_digit_bcd_number`: Reads four ASCII digit bytes from a table at chip memory offset 56616, subtracting 48 from each and multiplying by decreasing powers of ten (1000, 100, 10, 1) to build a decimal value in d2.
- `configure_disk_and_display_hardware`: Calls several short code fragments and sub-routines to set up disk control parameters including DDFSTRT, DDFSTOP, and DIWSTOP. It populates a stride table with a value of 80, processes a copper list with range checking, copies data blocks, and reads the CIAA fire-button bit.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_and_render_text_display`: Calls a sub-routine to load a display list, then initializes six rows of text data by calling a system routine in a loop with decreasing offsets.
- `wait_for_beam_and_dispatch_update`: Reads the vertical beam position register at chip memory offset 6, masking to the high byte, and branches within itself until the beam is in the expected range.
- `frag_jsr_move_rts`: Short code fragment that calls another routine, then copies 0 to a fixed memory address, then returns.
- `allocate_buffers_compute_table`: Calls an allocation routine twice to create two buffers of sizes 8192 and 16384 bytes.
- `initialize_three_coordinate_tables`: Calls an allocation routine three times for buffers of 720 bytes each.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `populate_display_list_buffer`: Allocates a buffer of 41680 bytes via a system call, then calls a sub-routine to initialize it.
- `lookup_entry_via_ring_index`: Reads a base pointer from a global variable, adds an offset of 96, then dereferences to get a sub-table pointer.
- `register_data_block_pointers`: Loads a destination pointer from a global variable and calls a helper routine ten times with different source addresses and an incrementing offset counter.
- `frag_move_addq_swap_rts`: Short code fragment that copies d0 to the memory at a0, then copies d1 to the memory at an offset from a0, then adds 2 to d0, then copies d0 to the memory at an offset from a0, then swaps the halves of d1, then copies d1 to the memory at an offset from a0, then adds 2 to d0, then adds 8 to a0, then swaps the halves of d1, then returns.
- `configure_blitter_for_scrolling`: Accumulates three scroll offsets from global variables, then loops 50 times to set up Blitter A and B source pointers by indexing into a table of row offsets, computing wrapped addresses with a mask of 16383.
- `copy_scroll_data_and_initialize_display`: Reads a global offset, adds it to another global, then copies 199 bytes from a source table into a destination buffer at stride 208 using a masked index.
- `initialize_copper_display_lists`: Calls a system routine twice with different addresses to load two display list segments.
- `set_up_blitter_copy_dimensions`: Stores width, height, and count parameters into global variables, then loops to compute source and destination coordinates on the stack and calls a sub-routine for each tile.
- `initialize_game_system`: Sets up the game by configuring custom chip registers for BPL1MOD, BPL2MOD, and DDFSTRT, then calls multiple initialization subroutines to load copper lists, allocate memory via a system call, set global pointers for data tables, and initialize hardware state flags before returning.
- `check_ciaa_fire_button`: Sets bits zero and one of a global byte, then checks whether both were previously clear; if so, writes the value 32800 to a global word.
- `frag_jsr_bsr_rts_2`: Short code fragment that calls another routine (4 times in a row), then returns.
- `frag_jsr_sf_rts`: Short code fragment that calls another routine, then clears a fixed memory address (2 times in a row), then returns.
- `read_joystick_data_into_buffer`: Calls a routine with size 600 for a buffer, then loops 100 times reading three words via repeated calls to another routine.
- `process_buffered_joystick_samples`: Loops 100 times over a buffer of three-word entries.
- `resolve_sprite_dispatch_entry`: Computes an entry pointer by indexing a global base at 5474 with a value from 5398 shifted left 3, stores the result and a derived pointer into globals at 63458/63462, copies eight registers from a data block to 44148-44179, calls a subroutine at 63652, then reads a word from the stored pointer; if non-negative it indexes a jump table at 63490 and calls through it, otherwise branches to an error path.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_object_from_descriptor`: Calls a setup routine, stores a value at offset 88 of the structure pointed to by a0, then reads width and height fields along with a table index used to look up a function pointer for further processing.
- `initialize_object_from_data_stream`: Calls a setup routine, stores a value at offset 88 of the structure in a0, then reads width, height, a table index for a function pointer at offset 62, and other fields sequentially from the data stream pointed to by a3.
- `frag_movea_adda_jsr_rts`: Short code fragment that copies a3 to a0, then adds the memory at a3 (advancing a3) to a0, then calls another routine, then returns.
- `invoke_object_method_via_jump`: Advances a3 past a word offset to reach an object structure, saves the pointer at offset 16 on the stack, calls a routine, reads two words from the data stream and calls another routine with them.
- `invoke_object_method_with_copy`: Advances a3 past a word offset to locate an object, copies four bytes from it onto the stack, calls a routine on the copy, then calls another routine with two words read from the data stream.
- `frag_movea_move_adda_rts`: Short code fragment that copies a3 to a0, then copies the memory at a3 (advancing a3) to d0, then adds d0 to a0, then copies a0 to a fixed memory address, then returns.
- `create_object_and_set_position`: Reads three words from the data stream into globals, calls a routine to allocate an object at a fixed address, then calls another routine with the first two globals plus 10.
- `initialize_sprite_entry_table`: Reads a count from a data source pointed to by a3, stores it into a global variable, then loops over 10 outer iterations and up to 29 inner entries.
- `frag_lea_moveq_clr_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 47 into d7, then clears the memory at a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d7, then returns.
- `frag_movea_move_bsr_bne_rts`: Short code fragment that copies a0 to a2, then copies d0 to d2, then calls another routine, then branches if the last result was not zero, then copies d2 to the memory at an offset from a0, then copies d1 to the memory at an offset from a0, then copies a2 to the memory at an offset from a0, then returns.
- `frag_lea_moveq_tst_beq_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 47 into d0, then tests the memory at a0, then branches if the last result was zero, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then loads 255 into d0, then returns.
- `initialize_structure_at_fixed_address`: Tests a word at a fixed chip-memory address; if nonzero it returns minus one immediately.
- `frag_lea_moveq_tst_beq_jsr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a5, then loads 47 into d7, then tests the memory at an offset from a5, then branches if the last result was zero, then calls another routine, then loads the address of the memory at an offset from a5 into a5, then loops back while counting down d7, then returns.
- `decrement_entity_countdown_timer`: Loads a pointer to an entity structure into a5, clears a global longword, sets d7 to 47, then tests the word at offset 0 of the entity; if nonzero it checks the sign of the word at offset 2, decrements that word by 1, and branches forward if still positive.
- `update_entity_animation_frame`: Loads coordinates from offsets 6 and 8 of the entity in a5 into d0 and d1, then calls a function pointer at offset 58 if nonzero.
- `frag_move_bra`: Short code fragment that copies d3 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_cmp_bge_cmpi_bne_neg_subq_move_bra`: Short code fragment that compares d3 with the memory at an offset from a5, then branches if the comparison was greater or equal, then compares the memory at an offset from a5 with 3, then branches if the last result was not zero, then negates the memory at an offset from a5, then subtracts 1 from d3, then copies d3 to the memory at an offset from a5, then jumps to another point in the code.
- `advance_entity_frame_counter`: Clears a word at offset 10 of the entity in a5, stores -1 at offset 12, then adds words from offsets 8 and 10 of a0 into d0 and d1 respectively.
- `update_entity_list_and_dispatch`: Calls two external routines, then copies position fields from offsets 18 through 24 of the entity in a5 into offsets 26 through 32.
- `check_bounds_then_call_handler`: Reads a pointer from offset 80 of the structure in a5 and exits if it is null.
- `check_extended_bounds_call_handler`: Computes horizontal and vertical distances using global coordinates adjusted by values from a structure in a0 (offsets 2, 4, 6) and additional globals including one halved via arithmetic shift.
- `copy_or_combined_pixel_blocks`: Reads a block width from offset 0 of a0 (divided by 8 to get column count) and a row count from offset 2.
- `allocate_and_copy_bitplane_block`: Tests the long word at offset 16 of the structure in a0; if zero, computes a block size from the width at offset 0 divided by 8 multiplied by the row count at offset 2, allocates that many bytes via a system call using the pointer at offset 16 as destination, then calls another routine to copy pixel data into the allocated block.
- `iterate_structure_sub_entries`: Reads a count from offset 0 of the structure in a0 into d7, then loops that many times; each iteration advances past a sub-entry using a length word at offset 2 and calls another routine to process it, also checking a pointer at offset 4 for a second call.
- `frag_move_subq_lea_clr_dbra_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d7, then subtracts 1 from d7, then copies the memory at an offset from a0 to d0, then loads the address of an indexed entry from a0 into a1, then clears the memory at an offset from a1, then clears the memory at an offset from a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d7, then returns.
- `find_max_dimensions_allocate_buffers`: Loops over a count read from the first word at a0, scanning sub-entries at 12-byte intervals to find the maximum width (at offset 0) and height (at offset 2) of each entry.
- `find_max_dimensions_allocate_alt_buffers`: Identical scanning logic to R6: reads a count from a0, loops over sub-entries at 12-byte stride to find maximum width and height.
- `set_blitter_registers_from_descriptor`: Returns immediately if d0 or d1 is negative.
- `set_blitter_registers_extended_mode`: Returns if d0 or d1 is negative.
- `set_blitter_registers_direct_params`: Computes a chip-memory address by multiplying d1 by 300 and adding d0 shifted right by 3.
- `set_blitter_registers_direct_params_2`: Reads parameters from a structure pointed to by a2, clamps a coordinate against a limit of 176 and computes a blitter offset as (clamped value times 5 plus the value) shifted left by 6 bits.
- `frag_sub_movea_jmp`: Short code fragment that subtracts a location in the code from d0, then copies a fixed memory address to a2, then jumps to another point in the code.
- `setup_blt_from_descriptor_clipped`: Computes a clipped blit region from a descriptor structure in a0, checking that the y-coordinate plus height exceeds 2 and the y-coordinate is below 174, then adjusts for partial clipping at both edges.
- `setup_blt_from_descriptor_fixed_stride`: Computes a source pointer by multiplying d1 by 200 and adding an eighth of d0, then writes blit pointers, modulo values from the descriptor at offset 12 of a0, control word with a fixed ORA value of 250, and size into the custom chip registers in a6.
- `setup_blt_from_register_params`: Computes a source pointer by multiplying d1 by 200 and adding an eighth of d0, then writes blit pointers from registers a0, a1, and the computed address, modulo values from d3, control word with ORA value 250, and size from d4 into custom chip registers.
- `setup_blt_with_ora_value_bfa`: Computes a source pointer by multiplying d1 by 300 and adding an eighth of d0, then writes blit pointers from the computed address and offset 20 of a0, modulo values from offset 12 of a0, control word with ORA value 190, clears BLTCON1, and writes size from offset 14.
- `setup_blt_with_ora_value_9f0`: Computes a source pointer by multiplying d1 by 240 and adding an eighth of d0, then writes blit pointers from the computed address and offset 20 of a0, modulo value from offset 12 of a0, control word with ORA value 2544, clears BLTCON1, and writes size from offset 14.
- `setup_copper_move_blit_registers`: Writes a0 to the copper move pointer at offset 72, a1 to the next line pointer at offset 84, clears the modulo at offset 96, sets control word to 38 at offset 102, writes a combined blit control and size value to offset 64, and sets BLTSIZE to 5121 at offset 88.
- `setup_two_copper_move_blits`: Performs two sequential blit setups: the first writes a0 to offset 72, a1 to offset 84, clears modulo at offset 96, sets control to 38 at offset 102, and writes size 5121; the second checks DMACONR again, then writes a0 to offset 72, a1 plus 60000 to offset 84, and size 5121.
- `copy_descriptor_block_single_dest`: Loops 16 times copying four words from the source at a0 to offsets 0, 58, and 118 of each destination block pointed to by a1, then fills offsets 178 and 238 with -1.
- `copy_descriptor_block_dual_dest`: Loops 16 times copying four words from the source at a0 to offsets 0, 58, and 118 of two destination blocks (a1 and a1 plus 60000), then fills offsets 178 and 238 of both blocks with -1.
- `build_blt_control_size_bytes`: Builds four bytes at the buffer in a0: byte 0 is d1 plus 44, byte 1 is half of d0 plus 64, byte 2 is d1 plus d2, and byte 3 is a flags byte assembled by testing bits 8 and 16 of d1 and d3 to set bits 1, 2, and 7 respectively, combined with bit 0 of d2.
- `frag_move_subq_dbra_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then subtracts 1 from d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1) (2 times in a row), then copies the memory at a0 (advancing a0) to the memory at a2 (advancing a2) (2 times in a row), then loops back while counting down d0, then returns.
- `select_unpack_mode_by_flag`: Reads a word from a global variable, masks the low nibble to zero, then branches based on whether the result is positive or negative; if positive it loads 160 into d0 and checks a byte flag at a chip-RAM address to possibly change it to 480, otherwise compares against another global word before branching to one of two exit paths.
- `unpack_word_pairs_to_four_tables`: Reads a word count from the source buffer in a0, stores it to a global variable at offset 5352, then loops that many minus one times copying pairs of words alternately into two chip-RAM tables via pointers in a1 and a3.
- `unpack_byte_indices_to_four_tables`: Reads a word count from the source buffer in a0, stores it to a global variable at offset 5352, then loops that many minus one times reading four byte indices per iteration and using each as an offset into a lookup table to fetch and store bytes into two chip-RAM tables via pointers in a1 and a3.
- `allocate_and_fill_sprite_block`: Computes a block size from width and height fields in the source descriptor, calls an allocation routine through a jump table at offset 6152, copies header words (width, height, stride, two longwords) into the allocated block, then fills pixel data by reading byte indices from the source and storing them via a lookup table into the destination buffer using nested loops over rows and columns.
- `allocate_and_copy_word_sprite_block`: Computes a block size from width and height fields in the source descriptor, calls an allocation routine through a jump table at offset 6152, copies header words into the allocated block, then uses nested loops to copy word-sized pixel data from the source buffer into the destination, advancing by row stride between rows.
- `iterate_sprite_frames_and_build_bitmask`: Reads a frame count from the structure in a0, decrements it, then loops that many times advancing by the stride at offset 2 and calling another routine for each frame; after the loop completes, a second code path builds a 256-byte bitmask table by iterating 256 times, extracting alternating bits from a counter and shifting them into position before storing each byte.
- `setup_blt_registers_for_sprite_copy`: Checks a type field at offset 4 of the structure in a5 against 2, reads a pointer from offset 70 or 66 depending on a global flag, computes chip-RAM source address by multiplying row offset by 300 and adding column divided by 8, handles horizontal clipping against 176 pixels, then writes BLTAPTH, BLTDPTH, BLTSIZE, BLTCON0, BLTCON1, and BLFDMOD registers after polling bit 6 of DMACONR.
- `set_bltcon_for_bitplane_copy`: Computes a chip-RAM source address from a base pointer and offset values, polls bit 6 of DMACONR at custom offset 2 until clear, then writes BLTAPTH, BLTAFWM, BLTSIZE, BLTCON0, BLTCON1, and BLTDPTH registers to configure a blit operation with a mask value of all-ones and a control word of 2544.
- `apply_mask_to_bitplane_rows`: Reads a pointer from offset 70 or 66 of the structure in a5 depending on a global flag, then applies two mask bytes to each of twenty rows spaced 60 bytes apart in a destination bitmap using AND and OR operations at offsets 0, 1, 60, 61, up to 1140 and 1141.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `execute_queued_blt_operations`: Checks a type field at offset 4 of the structure in a5 against 2, reads a pointer from offset 70 or 66 depending on a global flag, loads two entries from that pointer as a descriptor and destination address, computes chip-RAM source addresses with horizontal clipping against 176 pixels, then writes BLTAPTH, BLTDPTH, BLTSIZE, BLTCON0, BLTCON1 registers after polling bit 6 of DMACONR.
- `set_bltcon_for_reverse_bitplane_copy`: Computes a chip-RAM source address from a base pointer using values at offsets 30 and 32 of the structure in a5, polls bit 6 of DMACONR until clear, then writes BLTAPTH, BLTAFWM, BLTSIZE, BLTCON0, BLTCON1, and BLTDPTH registers with a mask value of all-ones and control word 2544 for a blit operation.
- `set_bltcon_for_single_bitplane_copy`: Reads a pointer from offset 26 of the structure in a5, branches to return if zero, computes a chip-RAM address using offsets 30 and 32, polls bit 6 of DMACONR until clear, then writes BLTAPTH, BLTSIZE, BLTCON0, and BLTDPTH with control word an address for a blit operation.
- `draw_tile_grid_from_pointer`: Reads a pointer from offset 26 of the structure in a5 and exits if null; otherwise loads pixel coordinates from offsets 30 and 32, adds sub-tile offsets masked to 4 bits from the input words d0 and d1, then calls another routine to draw each tile in a grid stepping by 16 pixels horizontally and vertically.
- `draw_tile_sprite_copper`: Validates tile coordinates, checks an occupancy flag at a lookup table to avoid redrawing, computes a sprite source pointer from a base and tile index, then calls the copper blit routine with the computed destination.
- `zero_fill_chip_memory_block`: Loads a chip-RAM address into a0, clears registers d0 through d4 to zero, then pushes five zeroed longwords onto the stack fourteen times in succession, writing 280 bytes of zeros starting at that address and growing downward.
- `frag_move_moveq_bra`: Short code fragment that copies 75654 to the memory at an offset from a5, then loads 255 into d5, then jumps to another point in the code.
- `compute_scroll_offset_blit_region`: Subtracts a global scroll value from d1 and adds 32, then checks whether the result is below 192; if so it computes a blitter source offset by scaling the coordinate through shifts and multiplies, adjusts a pointer at offsets 12 and 14 of the structure in a0, and calls another routine to perform the blit.
- `compute_scroll_offset_and_blit`: Computes a blitter offset from signed coordinates in d1 and d3 by multiplying through factors of 5, 100, and 200, then adjusts pointer registers a0 and a1 accordingly.
- `frag_move_subi_sub_movea_jmp`: Short code fragment that copies a fixed memory address to d2, then subtracts 44 from d2, then subtracts d2 from d1, then copies a fixed memory address to a2, then jumps to another point in the code.
- `frag_movea_jmp`: Short code fragment that copies a fixed memory address to a2, then jumps to another point in the code.
- `frag_andi_add_move_lea_muls_swap_asr_rt`: Short code fragment that masks d2 with 1023, then adds d2 to d2, then copies d3 to d4, then loads the address of a fixed memory address into a0, then multiplies d4 by an indexed entry from a0 (signed), then swaps the halves of d4, then adds d4 to d4, then shifts d2 right by 1, then returns.
- `frag_andi_add_move_lea_muls_swap_asr_rt_2`: Short code fragment that masks d2 with 1023, then adds d2 to d2, then copies d3 to d5, then loads the address of a fixed memory address into a0, then multiplies d5 by an indexed entry from a0 (signed), then swaps the halves of d5, then adds d5 to d5, then shifts d2 right by 1, then returns.
- `copy_code_block_and_jump`: Copies a block of 243 bytes from a source table to a destination buffer pointed to by a0 using a pre-decrement loop controlled by d7.
- `install_copper_list_and_enable_dma`: Raises the interrupt priority level to 7 via a supervisor state write, disables DMA by writing 32767 to DMACON, loads two coprocessor list addresses from nearby code, stores them into fields of a structure at offset 32, writes the list head to BPL1PTH at custom offset 128, then re-enables DMA with value 33664 and branches back to the second list address.
- `decompress_and_load_resource_data`: Calls an allocation routine, copies a block from a global resource table using a size field, then enters a bitstream decompression loop that reads control bytes, shifts bits into a count register, and either copies literal bytes or performs back-referenced copies from previously written output; later sections compare a four-character tag at offset 512 against a constant to select different loading paths.
- `search_linked_node_by_key`: Loads the head pointer from a global variable and walks a linked list of nodes, each having a count at offset 0, a key at offset 2, a stride at offset 6, and data starting at offset 10.
- `find_node_and_copy_words`: Walks a linked list using the same structure as the previous routine to find a node whose key at offset 2 matches d0.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `search_and_process_record_table`: Sets up five pointers in a local structure at offsets 30 through 46, each offset 512 bytes apart from a0, then calls two sub-routines.
- `decompress_block_with_lookup_calls`: Divides d1 by 512 to obtain a page number in d5 and an offset within that page in d4, then computes the destination pointer from a0 plus the offset times 512.
- `process_record_entry_pipeline`: Saves registers d3 and a5, stores input parameters into offsets 10, 14, 18, and 24 of a local structure pointed to by a5, then calls a sequence of sub-routines in order: one to validate or prepare the entry, one to look up a value by key, one to find a matching node, and others to store fields and finalize; each call is checked for a negative result that branches to an error exit.
- `frag_moveq_bra_2`: Short code fragment that loads 241 into d7, then jumps to another point in the code.
- `frag_cmpi_bne_moveq_bra`: Short code fragment that compares d7 with 65531, then branches if the last result was not zero, then loads 242 into d7, then jumps to another point in the code.
- `frag_moveq_lea_tst_beq_jsr_bra`: Short code fragment that loads 240 into d7, then loads the address of a location in the code into a0, then tests the memory at an offset from a5, then branches if the last result was zero, then loads the address of a location in the code into a0, then calls the routine whose address is in a0, then jumps to another point in the code.
- `frag_moveq_movem_rts`: Short code fragment that loads 0 into d7, then restores saved registers from the stack, then returns.
- `compress_block_with_lookup_calls`: Divides d1 by 512 to obtain a page number in d5 and an offset in d4, then computes a source pointer from a0 plus the offset times 512.
- `frag_move_lea_tst_bne_bra`: Short code fragment that copies a5 to the stack, then loads the address of a location in the code into a5, then copies d0 to the memory at an offset from a5, then copies d1 to the memory at an offset from a5, then tests d0, then branches if the last result was not zero, then copies the memory at an offset from a5 to the memory at an offset from a5 (2 times in a row), then jumps to another point in the code.
- `run_multi_step_update_sequence`: Copies the longword at offset 42 of the structure in a5 to offset 6, and the longword at offset 34 to offset 2.
- `frag_cmpi_bne_moveq_bra_2`: Short code fragment that compares d7 with 65531, then branches if the last result was not zero, then loads 242 into d7, then jumps to another point in the code.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 243 into d7, then returns.
- `validate_linked_list_node_pair`: Compares a value at offset 14 of the structure in a5 against nodes pointed to by offsets 38 and 42, calling a validation routine for each match.
- `frag_movem_movea_moveq_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a5 to a1, then copies the memory at an offset from a5 to a2, then loads 0 into d3, then jumps to another point in the code.
- `query_two_linked_list_entries`: Saves registers d0-d3, d7, and a0-a2 on the stack, then loads pointers from offsets 42 and 34 of the structure in a5 into a1 and a2.
- `frag_move_movea_clr_dbra_rts`: Short code fragment that copies a0 to the stack, then copies d1 to the stack, then copies the memory at an offset from a5 to a0, then copies d0 to the memory at a0 (advancing a0), then copies 126 to d1, then clears the memory at a0 (advancing a0), then loops back while counting down d1, then copies the top of the stack to d1, then copies the top of the stack to a0, then returns.
- `scan_list_for_nonzero_entry`: Loads a linked-list head from offset 6 of the structure in a5, skips the first longword, then loops up to 50 times checking whether each node's leading longword is zero.
- `clear_entry_by_index`: Loads a linked-list head from offset 6 of the structure in a5, skips the first longword, then multiplies the index in d0 by 10 and adds that byte offset to the pointer.
- `find_entry_matching_value`: Loads a linked-list head from offset 6 of the structure in a5, skips the first longword, then loops up to 50 times comparing each node's leading longword against d0.
- `store_entry_fields_by_index`: Loads a linked-list head from offset 6 of the structure in a5, skips the first longword, then multiplies the index in d0 by 10 and adds that byte offset to the pointer.
- `read_record_from_table_entry`: Reads a pointer from offset 6 of the structure in a5, tests its first long word for sign, and if negative sets d1 to -1; otherwise multiplies an index in d0 by 10, advances the pointer by that many bytes, and reads three fields (long, word, long) into d1, d2, and d3.
- `frag_movem_movea_move_moveq_bsr_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a5 to a0, then copies the memory at an offset from a5 to d0, then loads 24 into d1, then loads 1 into d2, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_move_movea_clr_dbra_rts_2`: Short code fragment that copies a0 to the stack, then copies d0 to the stack, then copies the memory at an offset from a5 to a0, then copies 127 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then copies the top of the stack to d0, then copies the top of the stack to a0, then returns.
- `divide_and_call_repeatedly`: Divides d1 unsigned by 512, checks whether the upper 16 bits of the quotient are zero, and if so enters a loop that swaps d0 into d2, calls another routine with d1 as a counter, and decrements d1 until it reaches zero.
- `find_free_block_in_range`: Divides an input value in d0 by 512 to determine a starting index and count, then loops upward from index 26 up to 768 calling a search routine for each candidate.
- `test_bit_in_bitmap_byte`: Computes a byte index by shifting d0 right by 3 and a bit offset by masking d0 with 7, then tests that bit in the bitmap pointed to by offset 2 of the structure in a5, returning -1 in d0 if set or 0 if clear.
- `frag_move_lsr_andi_movea_bclr_rts`: Short code fragment that copies a0 to the stack, then copies d1 to the stack, then copies d0 to d1, then shifts d1 right by 3, then masks d0 with 7, then copies the memory at an offset from a5 to a0, then clears bit d0 of an indexed entry from a0, then copies the top of the stack to d1, then copies the top of the stack to a0, then returns.
- `frag_move_lsr_andi_movea_bset_rts`: Short code fragment that copies a0 to the stack, then copies d1 to the stack, then copies d0 to d1, then shifts d1 right by 3, then masks d0 with 7, then copies the memory at an offset from a5 to a0, then sets bit d0 of an indexed entry from a0, then copies the top of the stack to d1, then copies the top of the stack to a0, then returns.
- `frag_movem_movea_move_moveq_bsr_rts_2`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a5 to a0, then copies the memory at an offset from a5 to d0, then loads 25 into d1, then loads 1 into d2, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `set_disk_buffer_pointer`: Stores the address passed in a0 into a global variable, then returns immediately.
- `load_disk_sector_into_buffer`: Saves registers d1 through d7 and a0 through a5, then stores parameters from d0 through d3 and a0 through a1 into local frame offsets -36 through -24.
- `load_disk_track_data_to_chipmem`: Loops up to 5 times (d4 initialized to 4), clearing three local words each iteration.
- `initialize_disk_drive_hardware`: Clears a word at offset -6 from a6, calls two subroutines with values 100 and 28, tests bit 3 of CIAA_PRA, and if set configures DMA control registers (DMACON, DSKLEN, DSKPTH) in a retry loop of 4 iterations, writing disk parameters and calling another routine to check status each time.
- `allocate_resource_from_pool`: Loops 10 times attempting to allocate an item of size 64 from a pool at offset 6 of the structure in a5.
- `process_blitter_sprite_entries`: Loops up to 11 times, each iteration advancing a frame counter by one and indexing into a sprite table at stride 1088 bytes.
- `frag_move_sub_mulu_rts`: Short code fragment that copies d3 to d1, then subtracts the memory at an offset from a6 from d1, then copies 512 to d0, then multiplies d1 by d0 (unsigned), then returns.
- `frag_move_bset_addq_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then sets bit d3 of d0, then copies d0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then returns.
- `frag_movea_moveq_lea_move_dbra_rts`: Short code fragment that copies a5 to a0, then loads 10 into d1, then loads 0 into d0, then loads the address of the memory at an offset from a0 into a0, then copies d0 to the memory at a0, then loops back while counting down d1, then returns.
- `read_four_bytes_and_compare`: Loads the address at offset 8 of a5 into a0, calls another routine, then unpacks the returned long word in d0 into four bytes stored in d3, d2, d1, and d0 (low to high), and compares the highest byte against 255.
- `frag_move_andi_add_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with an address, then masks d1 with an address, then adds d0 to d0, then merges d1 into d0, then returns.
- `frag_bsr_move_lea_cmp_rts`: Short code fragment that calls another routine, then copies d0 to the stack, then loads the address of the memory at an offset from a5 into a0, then calls another routine, then compares d0 with the top of the stack, then returns.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_lsr_subq_moveq_eor_dbra_andi`: Short code fragment that copies d2 to the stack, then shifts d1 right by 2, then subtracts 1 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then copies the top of the stack to d2, then masks d0 with an address, then returns.
- `fill_chip_memory_with_pattern`: Loads a chip memory pointer from offset -24 of a6 into a0, computes an address 1024 bytes ahead as a1, fills registers d0 through d7 with the value a fixed address, and stores all eight registers to the stack below a1; then compares a0 to a1 and returns if equal.
- `set_blt_wait_and_control_registers`: Calls another routine to get a size in d0, then computes end pointers by adding that size to a0 and a1 (minus 1), stores them at offsets 80, 76, and 84 of the structure in a2, writes blt*wait and blt*con values (7640 and 2) at offsets 64 and 66, and stores a control word at offset 88 formed by shifting d0 left 2 and ORing with 8.
- `configure_blt_registers_for_four`: Calls another routine to get a size in d0, computes a blt*con control word from it, then performs four separate blt*setup-and-start sequences by writing blt*apt, blt*dpt, blt*len, blt*mod, and blt*con registers at offsets 80, 76, 84, 64, 66, and 88 of the structure in a2, calling another routine after each setup; finally calls another routine three times while advancing a0 by the size.
- `wait_for_blitter_2`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `frag_lea_bsr_move_clr_rts`: Short code fragment that loads the address of a fixed memory address into a2, then calls another routine, then copies 32832 to the memory at an offset from a2, then copies an address to the memory at an offset from a2, then copies 21845 to the memory at an offset from a2, then clears the memory at an offset from a2 (3 times in a row), then returns.
- `frag_move_lsr_bsr`: Short code fragment that copies d0 to the stack, then shifts d0 right by 1, then calls another routine, then copies the top of the stack to d0, then calls another routine.
- `frag_move_btst_bne_bset_bra_bclr_rts`: Short code fragment that copies the memory at a0 to d0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of d0, then branches if the last result was not zero, then sets bit 7 of d0, then jumps to another point in the code, then clears bit 7 of d0, then copies d0 to the memory at a0, then returns.
- `spread_bits_and_store_longword`: Masks d0 with a fixed address, computes its complement shifted to spread bits into odd positions, ORs them together to produce a fully spread pattern, tests bit 0 of the byte before a0 and clears bit 31 if set, then stores the result as a long word through a0 with post-increment.
- `start_blt_concurrent_transfer`: Loads the chip base address into a1, disables blt* DMA by writing to DMACON at offset 36, sets blt*dpt at offset 150 and blt*con at offsets 158 (writing two values), stores a0 as the blt*dpt source at offset 32, enables DMA with bit 1 set at offset 156, then shifts d0 right by 1, ORs with 32768, and writes the result twice to DMACON at offset 36.
- `frag_lea_move_bsr_btst_bne_moveq_bra`: Short code fragment that loads the address of a fixed memory address into a1, then copies 6000 to d0, then calls another routine, then tests bit 1 of the memory at an offset from a1, then branches if the last result was not zero, then calls another routine, then branches if the last result was not zero, then loads 255 into d0, then jumps to another point in the code, then loads 0 into d0.
- `frag_move_tst_rts`: Short code fragment that copies 2 to a fixed memory address, then copies 16384 to a fixed memory address, then tests d0, then returns.
- `frag_move_tst_bpl_moveq`: Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a6, then branches if the last result was not negative, then loads 255 into d1.
- `frag_move_addq_bclr_bset_rts`: Short code fragment that copies d1 to a fixed memory address, then copies the memory at an offset from a6 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns.
- `frag_moveq_move_bclr_bsr_rts`: Short code fragment that loads 255 into d1, then copies d1 to a fixed memory address, then clears bit 7 of d1, then calls another routine, then copies 200 to d0, then calls another routine, then returns.
- `step_disk_drive_head_position`: Saves d2 and d3, copies d2 into d3, then calls a sub-routine.
- `poll_disk_drive_ready_signal`: Tests bit 4 of CIAA_PRA; if clear it loops 86 times calling another routine with port value 3 and -1, then returns a delay count of 30; if set it reads a word from offset -36 of the frame in a6, doubles it, clears a word in a local table at that index, and returns zero.
- `pulse_ciab_port_bit`: Calls another routine, then if the returned byte in d1 is non-negative, clears bits one and zero of d0 and writes the result to the CIAB port B data register, then sets bit zero of d0 and writes that value back.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `toggle_ciab_port_bit`: Reads a 16-bit value from a global variable at offset -36 of a6 and uses it as a bit index to clear one bit in the CIAB peripheral data register.
- `frag_bsr_btst_bne_subq_rts`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `initialize_audio_dma_channels`: Sets up four audio DMA channels by computing source addresses from a size value in d0 and storing them at offsets 76, 80, and 84 of a structure in a6, along with period values at offsets 64 and 66.
- `search_audio_chunk_markers`: Scans through data blocks pointed to by a0, comparing 16-bit words against the constant 17492 after repeated right rotations of a bitmask in d1, looping over all entries indexed by d3.
- `frag_addq_move_cmp_bcs_clr_tst_beq_bsr`: Short code fragment that adds 1 to a fixed memory address, then copies a location in the code to d0, then compares d0 with a location in the code, then branches if the carry flag is set, then clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `load_audio_channel_descriptors`: Calls another routine up to four times, each time passing a different audio hardware register address in a5 (offsets 160, 176, 192, and 208 from the custom base) paired with a corresponding descriptor table pointer in a6.
- `initialize_audio_channels_for_level`: Computes an offset from a byte index into a table at offset 952 of a structure in a0, shifts it left by 10, and adds a base address to form a data pointer.
- `initialize_and_play_audio_sample`: Tests whether the audio channel structure at a6 is allocated; if not, calls a setup routine and loads a longword from a table indexed by d1.
- `advance_audio_playback_position`: Delays via two counted loops, then enables DMA and writes to DMACON. It copies audio length and control fields from four descriptor tables into the corresponding custom chip audio registers at offsets 160 through 212.
- `frag_bsr_move_andi_beq_lsl_movea_jmp`: Short code fragment that calls another routine, then copies the memory at an offset from a6 to d0, then masks d0 with 4095, then branches if the last result was zero, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then shifts d0 left by 2, then copies a location in the code to a0, then jumps to the address in a0.
- `compute_audio_period_from_table`: Selects a nibble from byte 3 of the structure in a6 based on a mode value, then searches a sorted table of 16-bit period entries (indexed by byte 18 of a6) for the closest match to the current position at offset 16.
- `find_next_period_threshold`: Searches a table of 16-bit entries (indexed by byte 18 of a6, with up to 37 entries) for the first entry greater than or equal to the masked position at offset 0 of a6.
- `apply_period_delta_and_clamp`: If a nonzero delta exists at offset 24 of a6, adds or subtracts it from the position at offset 16 depending on a direction flag at offset 22, clamping to zero or the delta value.
- `adjust_position_by_volume_curve`: Reads a curve index from byte 27 of a6, looks up a value from a table in a4, scales it by a factor from byte 26 masked to four bits via multiply and shift right by seven, then adds or subtracts the result from the position at offset 16 depending on the sign of byte 27.
- `frag_bsr_bra_3`: Short code fragment that calls another routine, then jumps to another point in the code.
- `process_input_and_adjust_volume`: Reads a byte from offset 3 of the structure in a6 and dispatches to different handlers based on its value: one path updates a volume level at offset 19 using a lookup table and curve factor, another adjusts scroll position fields, and others write control values to global variables at offsets 1509c through 150a0.
- `dispatch_audio_channel_command_2`: Calls a setup sub-routine, then reads the low nibble of byte 2 in the structure at a6 and dispatches through a jump table covering values 9 through 15.
- `dispatch_audio_channel_command`: Reads the low nibble of offset 3 from the structure in a6 as a command index and branches to one of many handlers, each guarded by a global flag at a shared address.
- `cycle_audio_sample_pointer`: Reads a high nibble from byte 31 of a6, looks up a delta from a small table, and adds it to a counter at offset 35.
- `copy_word_blocks_nested`: Loads a descriptor table into a0 containing five groups of source pointer, destination pointer, and word count.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_ten_setup_routines`: Calls four setup routines and then six further routines, and returns the register values unchanged.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC and strobing COPJMP1 so it starts at once, then returns.
- `open_library_and_store_field`: Calls a library-opening routine through the system library, stores a field from the returned structure into a global, then clears another global and sets a third to a constant.
- `store_interrupt_mask_constants`: Stores a few constant words into globals, one of them an interrupt mask value, and returns.
- `disable_all_interrupt_sources`: Sets the top bit of a shared word, then writes the mask that, with the top bit clear, clears every interrupt enable bit.
- `initialise_bitplane_pointer_tables`: Clears a large block of memory and several tables, fills two tables with bitplane addresses stepping 40 bytes apart, calls a routine for each nonzero entry of a ten-entry table, then scans a zero-terminated list.
- `call_routine_over_grid_cells`: Calls a routine once per cell of a grid, ten rows of forty cells each.
- `copy_character_glyph_to_plane`: Maps a character code to one of two glyph tables according to its range, then copies that glyph's 32 rows, one byte per row, into a bitplane with a 40-byte row stride.
- `pulse_global_and_call`: Clears a global, checks one of its bits, pulses the global to one and back to zero, then calls a routine.
- `call_nine_routines_then_set`: Calls nine routines in sequence, calls one more, sets a global to 32 and returns the register values.
- `advance_step_counter_and_call`: Decrements a counter and returns while it stays non-negative.
- `tiny_eori_eori_eori`: Small routine of 3 instructions that exclusive-ors 18 into (a1), then exclusive-ors 20 into (a3), then exclusive-ors 18 into (a3).
- `update_direction_counter_on_timeout`: Shifts a global right by eight and decrements it.
- `advance_slot_state_machine`: Updates a timing counter from a global, then, when it has expired and the slot's state is set, moves that state between fixed values, updates a stored byte with a bounded sum on one transition, and calls routines for each transition.
- `call_routines_for_slot_state`: Scans forward through a 40-byte record until it finds a terminator character, then calls a routine a number of times that depends on the state stored for the slot.
- `unpack_iff_body_chunk`: Locates the header, colour map and body chunks by their four-character tags, then unpacks the body into a buffer, either copying bytes or expanding run-length packed bytes according to a flag.
- `increment_nonzero_counter_to_limit`: Calls three routines, then increments a global while it is nonzero and below 192.
- `call_routine_and_pass_registers`: Calls one routine and returns the register values unchanged.
- `generate_shaded_palette_row`: Builds a row of colour words from a level value: for low levels it writes solid values, for middle levels a graded value, and for higher levels a blend of table entries weighted by the level.
- `reset_timer_and_advance_pointer`: Decrements a counter and returns while it is nonzero.
- `setup_blitter_copy_registers`: Waits for the blitter, then stores constant masks, a control value, a size value and pointer values into globals that describe a blit operation.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `call_two_routines`: Calls two routines and returns.
- `set_blitter_mask_and_size`: Waits for the blitter, then stores a set of constant words and an address into globals that describe the blit mask and size.
- `set_blitter_destination_and_start`: Waits for the blitter, then writes constant values into globals for the destination modulo and size of an operation.
- `store_offset_pair_values`: Stores a value and the same value plus 160 into globals, both as a word and as a split longword.
- `compute_rotated_points_and_clamp`: Advances a table index, then for forty points multiplies coordinate pairs by table values to rotate them, clamps each result to a 320 by 120 area and stores it in an output array.
- `call_routine_if_values_differ`: Calls a routine when two word arguments are not equal, otherwise returns.
- `build_pointer_table_from_offsets`: Fills seven pointer globals from a base address and table values, then builds a running list of pointers from a count-prefixed offset table.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_pointers_and_link_list`: Populates a table of global pointers with computed addresses and then walks a linked list of integers, copying each entry into a global array until the count is exhausted.
- `open_handle_and_report_result`: Increments a counter and obtains a handle through a routine.
- `run_three_library_calls`: Calls three routines through pointers and one further routine, then returns the register value unchanged.
- `bracket_call_flag_clear_set`: Clears a global to zero, calls a routine, then sets the same global to the all-ones value.
- `clear_block_and_call`: Clears a 776-byte block of globals, sets one global to zero beforehand, then calls a routine.
- `reset_audio_state_from_table`: Sets a few audio volume registers and globals to zero, copies twelve bytes of channel settings from a table entry into globals, clears a 776-byte block of globals and calls two routines.
- `return_doubled_global_byte`: Returns a word made of the same global byte in both halves.
- `compute_and_write_timer_count`: Divides a fixed large constant by a global divisor, using a fixed default when the divisor is zero, writes the two count bytes and a control byte to the timer block, then calls a routine and stores its result.
- `silence_audio_and_clear_block`: Clears a 776-byte block of globals, sets a global control byte, and zeroes the volume of audio channel zero, then returns its input value unchanged.
- `store_pair_and_set_flag`: Copies one stored word into another slot, stores the input word into a third slot, and sets a flag word to one.
- `reset_flag_and_clear_block`: Clears a flag word, zeroes a 776-byte block of globals, then calls a routine and returns.
- `service_tick_slots_with_dma`: Advances a tick counter and, when it reaches its limit, resets it and runs a further step.
- `select_channel_data_pointer`: Reads the parameter record for the current channel.
- `service_four_audio_channels`: Calls two unnamed routines, then calls another routine for each of four audio channel pointers that is non-zero.
- `advance_sequence_step`: Advances a step counter, and at its limit resets it, moves the sequence index forward with a loop point, and loads four longword values for the next step from a table.
- `load_channel_values_from_table`: For each of four enabled channels, loads a longword from a table, indexed by a stored index and the current step, into that channel's output slot.
- `dispatch_channel_command_by_nibble`: Switches on the command's high bits: some values return immediately, some store a channel value, and others adjust a playback counter and volume-like value before calling a routine.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a0, so the target is only known at run time.
- `store_word_into_channel_field`: Stores a word from a register into a field of a structure addressed through a register.
- `frag_move_rts`: Short code fragment that copies d1 to the memory at an offset from a4, then returns.
- `update_structure_fields`: Clears a word at offset 148 of the structure in a4, calculates a value from d1 by masking and shifting to store at offset 150, and calculates another value from d1 to store at offset 152.
- `frag_move_rts_2`: Short code fragment that copies d1 to the memory at an offset from a4 (2 times in a row), then returns.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a4 (2 times in a row), then returns.
- `frag_tst_ble_cmp_bhi_lea_move_rts`: Short code fragment that tests d1, then branches if the comparison was less or equal, then compares d1 with 64, then branches if the comparison was higher (unsigned), then loads the address of a location in the code into a6, then copies d1 to the memory at a6, then returns.
- `frag_move_rts_3`: Short code fragment that copies d0 to the memory at an offset from a4, then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a6, then copies d1 to the memory at a6, then loads the address of a location in the code into a6, then copies a location in the code to the memory at a6, then returns.
- `clamp_and_store_word`: Clamps a 16-bit value to a maximum of sixty-four, stores it in one location, and stores a bit-shifted version of it in another.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a location in the code into a6, then copies a location in the code to the memory at a6, then returns.
- `frag_tst_bne_bclr_rts`: Short code fragment that tests d0, then branches if the last result was not zero, then clears bit 1 of a fixed memory address, then returns.
- `frag_bset_rts`: Short code fragment that sets bit 1 of a fixed memory address, then returns.
- `frag_tst_ble_cmp_bgt_lea_move_rts`: Short code fragment that tests d1, then branches if the comparison was less or equal, then compares d1 with 16, then branches if the comparison was greater, then loads the address of a location in the code into a6, then copies d1 to the memory at a6, then returns.
- `decode_channel_command_byte`: Decodes the top byte of a channel command.
- `bind_channel_table_entry`: Looks up a table entry for the channel's index.
- `copy_channel_block_into_buffer`: Copies a block of table data for the channel's index into a destination buffer in 16-byte groups, records the destination and length in the channel state, then clears a status byte.
- `load_channel_parameters_from_table`: Stores a channel index and copies a set of timing, volume and position fields from the indexed table record into the channel state, clearing several counters.
- `copy_channel_timing_fields`: Copies timing, scaling and volume fields from a table record into the channel state and clears the related counters.
- `clear_channel_playback_state`: Zeroes several position, length and index fields of a channel state block and clears a status byte.
- `call_four_channel_routines`: Calls another routine four times in a row, once for each of four audio channels, and returns.
- `update_channel_tick_state`: Advances one channel by a tick: applies table-driven offsets to its level, interpolates toward a target, updates the playback counters and calls a routine when a sample table entry is set.
- `run_channel_effect_on_tick`: Counts down a channel's tick counter and, when it expires, reloads it and runs an effect chosen by a mode value.
- `dispatch_effect_via_jumptable`: Dispatches control to one of many routines selected by a runtime value using an unrecovered jump table.
- `negate_sample_byte_and_advance`: Negates one byte at a channel's stored offset, advances the offset and wraps it back to the start value when it passes the end.
- `copy_and_negate_sample_block`: Copies a block of sample bytes from a table into the channel buffer, negating the values as it goes, then advances the stored offset and wraps it at the end of the block.
- `copy_block_backward_then_advance`: Copies a block backward in longword steps, then advances the channel's stored offset and wraps it at the end of the range.
- `negate_block_backward_and_advance`: Writes negated longword values backward through a buffer, then advances the stored offset and wraps it at the end of the block.
- `add_constant_to_sample_range`: Adds a channel constant to each byte in a range of the channel buffer, in longword steps where aligned, then advances and wraps the stored offset.
- `shift_sample_range_one_byte`: Shifts a range of channel bytes one place toward the start by copying each byte from the next, then advances and wraps the stored offset.
- `add_bytes_with_alignment_check`: Adds bytes from two aligned memory regions, handling odd alignment cases by processing one byte at a time before switching to word-aligned processing.
- `process_memory_blocks`: Processes memory blocks by rotating and adding bytes from two pointers, then performs additional byte-wise additions with a loop counter.
- `frag_move_add_subq_bpl_bra`: Short code fragment that copies the memory at a1 (advancing a1) to d2, then adds d2 to the memory at a0 (advancing a0), then subtracts 1 from d1, then branches if the last result was not negative, then jumps to another point in the code.
- `copy_sample_byte_and_negate`: Copies one sample byte from a table into the channel buffer at the current offset, negates a byte at a computed position, then advances and wraps the stored offset.
- `call_routine_and_advance_offset`: Calls one routine, then advances the channel's stored offset and wraps it at the end of the range.
- `add_table_byte_across_range`: Adds one table byte to every byte in a range of the channel buffer, from a start index to an end index inclusive.
- `negate_and_accumulate`: Performs a series of operations including calling another routine, loading word values from memory locations, calculating an address offset, negating a byte at that address, and updating counters with conditional branching based on comparisons.
- `compare_and_adjust_bytes`: Compares bytes at indexed locations in two structures, adjusts the first structure's byte based on comparison results, and continues until reaching a specified limit.
- `frag_addq_move_cmp_bls_bra`: Short code fragment that adds 1 to d1, then copies d1 to an indexed entry from a0, then adds 1 to d0, then compares d0 with the memory at an offset from a5, then branches if the comparison was lower or same (unsigned), then jumps to another point in the code.
- `add_bias_and_advance_counter`: If the channel's counter is below its limit, adds a channel constant to a state value and increments the counter.
- `accumulate_and_compare`: Accumulates values from memory locations, compares them with a reference value, and updates a counter based on the comparison results.
- `frag_sub_move_cmpa_bls_bra`: Short code fragment that subtracts d0 from d1, then copies d1 to the memory at a0 (advancing a0), then compares a0 with a1, then branches if the comparison was lower or same (unsigned), then jumps to another point in the code.
- `frag_lea_move_eor_bra`: Short code fragment that loads the address of the memory at a4 into a0, then copies the memory at an offset from a4 to d1, then copies a fixed memory address to d0, then exclusive-ors d0 into an indexed entry from a0, then jumps to another point in the code.
- `process_byte_sequence_with_threshold`: Processes a sequence of bytes by comparing adjacent values, adjusting current bytes based on threshold comparisons, and updating a counter until reaching an end marker.
- `adjust_byte_based_on_comparison`: Compares bytes at adjacent memory locations, adjusts a byte value based on the comparison result, and modifies another byte based on a threshold condition.
- `frag_addq_cmpa_bge_bra`: Short code fragment that adds 2 to the memory at a0, then adds 1 to a0, then compares a1 with a0, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `process_bytes_with_table_lookup`: Processes a sequence of bytes by comparing adjacent values, adjusting current bytes based on table lookup values, and updating a counter until reaching an end marker.
- `adjust_bytes_based_on_table_values`: Compares bytes with table values from a pointer, adjusts byte values based on comparison results, and modifies another byte based on a threshold condition.
- `advance_and_compare`: Increments a byte value at a memory location and advances a pointer, then compares the pointer with another address and branches if the first is greater than or equal to the second.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_tst_move_rte`: Short code fragment that tests a fixed memory address (2 times in a row), then copies 16271 to a fixed memory address, then returns from the exception.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_key_code_actions`: Compares the byte in d0 against five distinct character codes (underscore, F, P, Q, R) and conditionally writes a corresponding value to one of several global variables: setting a byte at offset 5430 to all-ones for underscore, a word at offset 2160 to two different constants for F or P, and a byte at offset 48580 to two different constants for Q or R.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_or_move_movea_jsr_movem_rts`: Short code fragment that merges 32768 into d5, then copies d5 to a fixed memory address, then copies a fixed memory address to a6, then calls another routine, then restores saved registers from the stack, then returns.
