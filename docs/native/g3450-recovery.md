# Game 3450 (DragonTiles v1.0): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03450). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (711038 top-level bytes in 13 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 34 raw-word lines |
| Functions named and described | pass, 153 of 153 named (0 author symbols), 153 of 153 described (55 by rule, 91 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1424 of 1424 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3875 of 3877 instructions identical in start and length, 2 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 278521 |
| code | 16800 |
| data | 415635 |
| padding | 82 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| DragonTiles | 4 | 2401 | 71 |
| game.slave | 1 | 121 | 10 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1299 | 42 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 56 | 30 |

## Cases handled

- DragonTiles_v1.0/DragonTiles_v1.0.hdf: hard-disk image (AmigaDOS OFS, 768 blocks): its filesystem parses and all 9 files in it are byte-identical to the extracted tree DragonTiles_v1.0_hdf, which is recovered file by file; no block outside the filesystem holds data
- 13 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 8 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### DragonTiles

- `check_startup_message`: Initializes a global variable to zero, retrieves the current task pointer, and checks if the task has a CLI. If not, it waits for and gets a message from the task's port, then calls another routine before optionally replying to the received message.
- `wait_for_fire_button`: Waits for the fire button to be pressed and released, then checks a global variable and clears it before returning.
- `process_input_loop`: Reads joystick/mouse fire button status from CIAA_PRA in a loop until the button is pressed, then calls wait_for_input and processes coordinates.
- `setup_blitter_parameters_2`: Configures blitter parameters by setting up multiple hardware registers with specific values, then calls another routine to process these settings for graphics operations.
- `wait_for_input`: Waits for a specific hardware input bit to clear, then waits for it to set, performs a delay loop, and checks two global variables before returning.
- `process_coordinates`: Processes coordinate values by dividing them with specific constants, performs arithmetic operations, and stores the result in global variables.
- `setup_and_process_data`: Sets up loop counters and calls multiple routines to process data, performs iterative operations with incrementing values, and returns after completing all iterations.
- `process_tile_data`: Processes tile data by loading bytes from a buffer, performing bit shifts and calculations, and configuring blitter parameters for each tile in a grid layout.
- `unpack_nibbles`: Extracts high and low nibbles from a sequence of bytes and stores them as separate bytes in another location.
- `initialize_game_state`: Initializes multiple global variables with specific values, sets up blitter parameters, and configures coordinate data for rendering.
- `configure_blitter_loop`: Sets up blitter parameters in a loop, processes data from a buffer by shifting bits and storing values, then calls another routine to execute the blitter configuration.
- `initialize_video_system`: Initializes video registers by writing specific values to multiple hardware registers.
- `read_joystick_input`: Checks joystick button states and updates a global variable with a value based on the input state, then waits for specific button conditions to be met.
- `read_mouse_input`: Checks mouse button states and updates a global variable with a value based on the input state, then waits for specific button conditions to be met.
- `initialize_data_blocks`: Clears several memory locations to zero, copies data from one area to another, and sets specific values in multiple memory locations.
- `configure_video_registers`: Writes various values to video-related registers and performs a delay loop before writing additional values to different registers.
- `clear_structure_data`: Clears multiple memory locations in a structure and resets a flag when a condition is met, then increments a counter in the structure.
- `update_tile_coordinates`: Updates tile position coordinates in global variables based on comparison results from input values, and performs conditional blitter configuration setup.
- `setup_sprite_data`: Calls a polling routine, then sets up sprite-related parameters in a structure with specific values for multiple fields.
- `setup_sprite_data_v2`: Calls a polling routine, then sets up sprite-related parameters in a structure with specific values for multiple fields, using different values than the previous routine.
- `copy_game_data`: Copies game data from multiple source locations to a destination buffer and clears the original source locations.
- `calculate_coordinates`: Calculates coordinate values based on input parameters and performs boundary checks before storing results.
- `calculate_byte_offset`: Performs arithmetic operations on input values to calculate an address offset and returns the byte value at that location.
- `frag_ori_adda_mulu_add_moveq_move_movem`: Short code fragment that merges 8 into d0, then adds d2 to a0, then multiplies d1 by 14 (unsigned), then adds d0 to d1, then adds d1 to a0, then loads 0 into d0, then copies the memory at a0 to d0, then restores saved registers from the stack, then returns.
- `clear_byte_at_offset`: Calculates an address based on input parameters and clears the byte at that location to zero.
- `calculate_and_store_byte`: Calculates an address using three input parameters and stores a byte value at that calculated address.
- `initialize_game_tables`: Clears multiple global memory regions and populates data from a lookup table, then performs iterative updates on game state variables based on comparisons with stored values.
- `update_random_table`: Updates a random table entry and stores computed values to multiple memory locations.
- `setup_blitter_config`: Initializes blitter configuration parameters with specific values for hardware registers.
- `configure_blitter_operations`: Sets up multiple blitter operations by configuring register values and calling the blitter setup routine.
- `clear_and_update_counters`: Clears and updates multiple counters in a nested loop structure, writing zero to specific global variables before incrementing them.
- `set_tile_flag`: Reads coordinate values from global variables, performs boundary checks on the coordinates, and writes the value 1 to a memory location when conditions are met.
- `initialize_blitter_parameters`: Calculates and sets up blitter parameters based on input coordinates and performs conditional configuration.
- `frag_movem_movea_move_bsr_tst_bne_jsr_r`: Short code fragment that saves registers on the stack, then copies an address to a6, then copies 16 to the memory at an offset from a6, then copies 0 to a fixed memory address, then calls another routine, then tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `process_input_buffer`: Copies bytes from an input buffer to a global variable while decrementing a counter, and continues until the counter reaches zero or a specific condition is met.
- `process_input_and_render`: Processes input data, configures rendering parameters, and updates game state based on input conditions.
- `frag_movem_moveq_mulu_add_move_rts`: Short code fragment that saves registers on the stack, then loads 14 into d2, then multiplies d2 by d1 (unsigned), then adds d0 to d2, then loads 0 into d0, then copies an indexed entry from a0 to d0, then copies d0 to a fixed memory address, then restores saved registers from the stack, then returns.
- `frag_movem_moveq_mulu_add_move_rts_2`: Short code fragment that saves registers on the stack, then loads 14 into d3, then multiplies d3 by d1 (unsigned), then adds d0 to d3, then copies d2 to an indexed entry from a0, then restores saved registers from the stack, then returns.
- `frag_bsr_dbra_rts`: Short code fragment that calls another routine, then loops back while counting down d0, then returns.
- `frag_cmpi_bne_rts`: Short code fragment that compares the memory at an offset from a6 with 241, then branches if the last result was not zero, then returns.
- `frag_btst_bne_move_rts`: Short code fragment that tests bit 14 of the memory at an offset from a6 (2 times in a row), then branches if the last result was not zero, then copies a0 to the memory at an offset from a6, then copies 256 to the memory at an offset from a6, then copies 0 to the memory at an offset from a6 (2 times in a row), then copies 41000 to the memory at an offset from a6, then returns.
- `update_random_data`: Reads hardware timer values from CIA and custom registers, performs bitwise operations on them, and stores the results in two memory locations repeatedly.
- `generate_pseudo_random`: Shifts bits through multiple memory locations using logical and arithmetic operations, then multiplies the result by a constant and scales it to a byte value.
- `frag_movem_lea_divu_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then divides d1 by 100 (unsigned), then calls another routine, then divides d1 by 10 (unsigned), then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_addi_move_clr_swap_rts`: Short code fragment that adds 48 to d1, then copies d1 to the memory at a0 (advancing a0), then clears d1, then swaps the halves of d1, then returns.
- `check_coordinate_range`: Compares two coordinate values against boundary limits and returns a boolean result indicating whether both coordinates fall within the specified range.
- `adjust_mouse_coordinates`: Reads mouse movement data from a hardware register, calculates differences between current and previous coordinates, clamps the adjusted values within specific ranges, and updates global variables with the new coordinates.
- `setup_blitter_parameters`: Calculates memory addresses for blitter operations, sets up various hardware registers with specific values, and configures blitter parameters in a loop.
- `wait_while_flag_bit_set`: Polls a byte in a structure until bit 6 is clear, then returns.
- `compute_shifted_values`: Shifts and rotates register values through multiple operations, combines results into byte values, and returns the final computed value.
- `frag_movem_lea_adda_moveq_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then adds 95000 to a1, then loads the address of a fixed memory address into a0, then loads 31 into d0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_move_addq_dbra_rts`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at a0, then adds 4 to a0, then loops back while counting down d0, then returns.
- `initialize_graphics_data`: Writes predefined constant values to various memory locations, performs swap operations on data, and sets up graphics-related parameters.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `frag_movea_move_rts`: Short code fragment that copies an address to a6, then copies 49168 to the memory at an offset from a6, then copies a0 to a fixed memory address, then returns.
- `wait_for_input_release`: Waits for a specific hardware bit to clear, then waits for it to set, reads input values, and performs a delay loop before returning.
- `setup_system_libraries`: Opens system libraries, reads data from library structures, configures interrupt and DMA registers, and stores various hardware register values.
- `restore_system_state`: Restores saved system register values, updates coprocessor addresses, configures interrupt and DMA settings, and releases system permits.
- `initialize_game_data`: Initializes game data structures by copying a buffer pointer to a global variable, then processes a sequence of bytes from that buffer to build a lookup table and set up hardware registers.
- `mt_end`: Stops the ProTracker music replay by silencing all four audio channels and switching audio DMA off.
- `frag_movem_addq_move_cmp_bcs_clr_tst_be`: Short code fragment that saves registers on the stack, then adds 1 to a fixed memory address, then copies a location in the code to d0, then compares d0 with a location in the code, then branches if the carry flag is set, then clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `update_audio_registers`: Updates audio period registers based on command data and global state, with conditional logic affecting different audio channels.
- `update_sprite_data_2`: Loads sprite configuration data from a lookup table based on indexed values, updates position and status fields, and configures DMA settings accordingly.
- `process_movement_command`: Reads a command byte from a structure, masks it to extract a lower nibble, and branches to different handling routines based on the value.
- `frag_move_rts`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `update_movement_data`: Reads a command byte from a structure, masks it to extract a lower nibble, and branches to different handling routines based on the value.
- `adjust_movement_speed`: Checks if a movement value is zero and returns early if so.
- `calculate_and_store_offset`: Calculates an offset based on input parameters, performs bit manipulation operations, and stores the final calculated value in a global structure.
- `process_instruction`: Reads a byte from a structure, extracts its lower nibble, and uses it as an index to dispatch to different handling routines based on the value.
- `store_masked_byte`: The routine reads a byte from an offset in a structure pointed to by a register, masks it with a constant, and stores the result into a different offset in the same structure.
- `clear_sprite_entry`: The routine reads a nibble from a byte in a structure, uses it as an index into a global table and adds the result to another byte in the same structure.

### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `initialize_system`: Sets up system memory pointers, initializes stack and user stack pointers, performs several library calls with specific parameters, and handles conditional jumps based on comparison results with predefined constants.
- `frag_andi_bne_addq_rts`: Short code fragment that masks d2 with 65535, then branches if the last result was not zero, then adds 2 to the top of the stack, then returns.
- `frag_addq_movem_moveq_move_cmp_beq_dbra`: Short code fragment that adds 2 to the top of the stack, then saves registers on the stack, then loads 9 into d1, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then loops back while counting down d1, then restores saved registers from the stack, then returns.
- `frag_addq_movem_moveq_move_cmp_beq_dbra_2`: Short code fragment that adds 2 to the top of the stack, then saves registers on the stack, then loads 5 into d1, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then loops back while counting down d1, then restores saved registers from the stack, then returns.
- `frag_move_tst_rte`: Short code fragment that copies 32 to a fixed memory address, then tests a fixed memory address, then returns from the exception.
- `handle_interrupts`: Checks interrupt status registers and handles specific conditions based on comparison results with global variables.
- `wait_vsync_cycle`: Waits for vertical blanking by polling the VHPOSR register until it changes twice, then returns a bitwise operation result on data from memory offset 3072.
- `frag_pea_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `empty_routine`: the routine performs no observable work and ends without modifying registers or memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `wait_for_button_and_cycle_state`: Calls three initialization routines in sequence, then enters an infinite loop that waits for CIAA_PRA bit 6 to become set, calls a routine, checks a global variable against zero and two; if the variable equals two it resets it to zero, otherwise it calls another routine and resets the variable.
- `initialize_display_parameters_and_call`: Sets a global flag to one, calls another routine, then writes five groups of six word-sized values (position coordinates, dimensions, and color or attribute fields) into a global parameter block starting at a fixed address.
- `initialize_game_and_wait_input`: Waits for CIAA_PRA bit 6 to clear, runs a delay loop, initializes two blocks of configuration values into global memory via another routine, then enters a countdown loop that repeatedly polls CIAA_PRA for a fire-button press; when the button is detected and two state words are zero it sets a flag and calls a final routine before returning.
- `setup_level_and_await_button`: Calls a tile-grid population routine, writes a block of configuration constants into global memory starting at offset a fixed address, then loops calling two routines until one returns nonzero; after the loop it adjusts two coordinate values by subtracting 5 each, divides them to compute a combined index, and zeroes a counter before returning.
- `populate_tile_grid_via_nested_loops`: Saves registers d0-d7 and a0-a6 on the stack, loads an address into a0 and calls another routine, then uses two nested dbra loops (outer counter 5, inner counter 4) to iterate over a table at a fixed memory address, calling a tile-spawning routine for each cell with incrementing offsets.
- `spawn_tiles_from_map_data`: Initializes a display structure with default parameters, then iterates over an 8-by-13 byte map table.
- `unpack_nibbles_from_source_bytes`: Reads 6 consecutive bytes from a source buffer pointed to by a0 and splits each byte into two 4-bit nibbles, storing the high nibble first then the low nibble into a destination buffer at a1, producing 12 output bytes.
- `run_tile_matching_puzzle_loop`: Initializes two sets of tile coordinate and color parameters by writing pairs of position and attribute values into a global table, then enters a main loop that polls for directional input to increment or decrement one of thirteen nibble-packed tile type values in a local array with wraparound at 0 and 15.
- `spawn_tiles_with_vertical_spacing`: Loops reading bytes from a global table, shifts each byte left by 4 bits to form a coordinate stored at offset a fixed address of the structure, sets fixed tile properties including a height of 8 and width of 5, increments a Y-position counter by 11 each iteration, calls another routine to process each entry, and continues until the source byte is zero.
- `reset_pending_tile_state_2`: Checks whether a global flag is nonzero; if so it calls several routines including a tile-grid store routine and a fire-button wait routine, then enters a loop that polls bit 6 of the CIA parallel register via another routine to detect a button press, sets the global flag to one, calls additional setup routines, and returns.
- `wait_for_fire_button_release`: Checks CIAA_PRA bit 6 and POTGOR bit 2 to detect whether a joystick fire button or mouse button is currently held.
- `wait_for_fire_button_press`: Checks CIAA_PRA bit 6 and POTGOR bit 2 to detect whether a joystick fire button or mouse button is currently held.
- `initialize_level_data_buffers`: Clears four longwords at offsets a fixed address through a fixed address, copies 111 bytes from one source table to a destination starting at a fixed address, copies 447 bytes from another source table to a destination starting at a fixed address, then stores the value 120 as a word at offset a fixed address and zeroes two other global words.
- `configure_display_structure_fields`: Writes specific values into fields of the structure pointed to by a6: a longword at offset 160, words at offsets 164, 166, 168, and 24.
- `reset_pending_tile_state`: Checks whether a global flag is nonzero; if so it calls several routines including a tile-grid store routine and a fire-button wait routine, then zeroes four consecutive words in a structure pointed to by a1, clears the flag, and increments a counter by 2 before returning.
- `check_grid_boundaries_and_update`: Reads three coordinate words from global variables at offsets a fixed address, a fixed address, and a fixed address, then probes adjacent grid cells by decrementing and incrementing the first coordinate through a lookup routine.
- `allocate_structure_with_type_0x3214`: Loops calling an allocation routine that returns pointers in a0 and a1, stores those pointers at offsets 84 and 80 of the structure in a6, initializes several word fields including setting offsets 68 and 70 to -1, offset 64 to 2544, and offset 88 to 12820, and repeats until the allocation routine returns zero.
- `allocate_structure_with_type_0x4014`: Loops calling an allocation routine that returns pointers in a0 and a1, stores those pointers at offsets 84 and 80 of the structure in a6, initializes several word fields including setting offsets 68 and 70 to -1, offset 64 to 2544, and offset 88 to 16404, and repeats until the allocation routine returns zero.
- `clear_pending_tile_coordinates`: Processes two sets of three-word coordinates from global variables through a grid lookup routine and a secondary handler, then copies four words from those globals into a buffer at a fixed address, zeroes the source globals, decrements a counter by 2, and returns.
- `find_matching_tile_position`: Clears three result globals, then divides two coordinate globals by 24 and 30 to get tile indices, bounds-checking them against 12 and 6.
- `index_into_row_based_table`: Calls another routine that returns a value in d0, multiplies the low word of that result by 14 to compute a byte offset, then uses that offset together with a register-derived index and a base pointer from the callee to read and return a single byte from the computed address.
- `clear_tile_grid_byte`: Calls another routine to obtain a pointer and index, computes an offset as the low word of the result times 14, adds it to the returned base pointer plus an index derived from a register in d2 minus 1, and stores a zero byte at that address.
- `store_byte_in_tile_grid`: Masks three registers to 16 bits, computes a row offset by subtracting 1 from the third value and multiplying by 112, adds it to a base table address, then adds a column offset formed by multiplying the second register by 14 and adding the first register, and stores the byte in d3 at that computed address.
- `initialize_board_layout`: Clears two tile-related buffers, copies 112 bytes of level data selected by a global index into working arrays, then iterates over rows and columns calling a placement routine for each cell or zeroing the cell when no placement occurs, and finally stores 120 into a counter.
- `select_next_matching_tile_index`: Calls a pseudo-random number generator to obtain an index, checks whether the byte at that index in a table is greater than 3, and if not compares it against the previously stored value; when 20 consecutive matches are found it increments the table entry, stores the final index into two output pointers, and returns.
- `initialize_sprite_descriptor_block`: Writes a fixed set of values into a block of global memory starting at one address: two zero words, several constant words including 303, 201, 40, 46, 5, and 40, followed by three long-word constants and two timing values, then calls another routine to process the descriptor.
- `spawn_sprites_from_global_data`: Loops 7 times, each iteration reading a byte from successive addresses of a global table, extracting its high and low nibbles, filling a sprite descriptor block in global memory with position and appearance parameters, calling another routine to process it, and advancing through the table.
- `initialize_grid_from_tile_data`: Calls a setup routine, then loads a byte from a global table at address a fixed address and passes it to another routine in a triple-nested loop of 4 iterations (d3), 8 inner iterations (d1), and 13 innermost iterations (d0), incrementing word counters at offsets a fixed address, a fixed address, and a fixed address respectively.
- `validate_and_draw_tile_marker`: Looks up a grid cell from two global coordinates via a tile-grid routine, compares the returned value against a counter at offset a fixed address, validates that both coordinates are nonzero and the column is at most 12, computes pixel offsets by subtracting scaled row and column values with constants 10 and 19, sets a flag word to 1, and calls another routine to draw.
- `draw_digit_pair_at_position`: Computes a screen position from a counter using modulo 10 and division by 10 scaled by pixel dimensions, fills a sprite descriptor with size and color parameters (choosing one of two background colors based on a global flag), calls another routine to render each digit, then repeats for the second digit at an offset position.
- `read_string_with_line_wrap`: Copies bytes from the buffer in a0 into a global variable one at a time, calling a processing routine after each byte; if that routine sets a nonzero flag the copy stops early, otherwise it increments through up to 32 characters per line and advances to the next line for a total of d2 lines before returning.
- `read_joystick_direction_input`: Loops up to 5 times reading characters from a global string pointer, converts each character by subtracting 32, calls another routine to process it, and checks the CIAA fire button register; exits early if a non-space character is found with the fire button not pressed, otherwise sets a global variable to 1 or 2 depending on two other global flags.
- `frag_movem_moveq_mulu_add_move_rts_3`: Short code fragment that saves registers on the stack, then loads 14 into d2, then multiplies d2 by d1 (unsigned), then adds d0 to d2, then loads 0 into d0, then copies an indexed entry from a0 to d0, then copies d0 to a fixed memory address, then restores saved registers from the stack, then returns.
- `frag_movem_moveq_mulu_add_move_rts_4`: Short code fragment that saves registers on the stack, then loads 14 into d3, then multiplies d3 by d1 (unsigned), then adds d0 to d3, then copies d2 to an indexed entry from a0, then restores saved registers from the stack, then returns.
- `frag_bsr_dbra_rts_2`: Short code fragment that calls another routine, then loops back while counting down d0, then returns.
- `frag_cmpi_bne_rts_2`: Short code fragment that compares the memory at an offset from a6 with 241, then branches if the last result was not zero, then returns.
- `wait_and_reset_state_fields`: Tests bit 6 of a byte at offset 2 from a6 in a loop until it is clear, then stores the value of a0 into offset 84 of the structure pointed to by a6 and writes several fixed word values (256, 0, 0, and 41000) to offsets 64, 66, 102, and 88 respectively.
- `xor_vposr_ciabuffer`: Loops six times, each iteration reading the vertical beam position register and a CIA parallel register, XORing them together, and storing the resulting byte into two separate five-byte global buffers via post-increment pointers.
- `compute_pseudo_random_shifted_value`: Loops 32 times shifting a multi-word global value left by one bit each iteration, feeding in a feedback bit derived from XORing shifted bytes of the state; after the loop, multiplies the resulting word by 30, shifts right by 8 twice, adds 1, and clamps the result to a maximum of 30.
- `frag_movem_lea_divu_bsr_rts_2`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then divides d1 by 100 (unsigned), then calls another routine, then divides d1 by 10 (unsigned), then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_addi_move_clr_swap_rts_2`: Short code fragment that adds 48 to d1, then copies d1 to the memory at a0 (advancing a0), then clears d1, then swaps the halves of d1, then returns.
- `check_point_in_bounds`: Reads two word values from a global coordinate pair, compares them against four boundary values passed in registers d0 through d3, and returns 1 in d0 if the point lies within all bounds or 0 otherwise.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_20`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_21`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_22`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_23`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_move_rte_bra`: Short code fragment that copies 32767 to a fixed memory address, then returns from the exception, then jumps to another point in the code (2 times in a row).
